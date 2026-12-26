"""Make the compact zone data file from the IANA release in data/tzdb-2026c/.

Usage: python3 -I tools/gen_zone_data.py [--check]

Without an option the program writes src/zone/generated/zones.txt. With --check it compares the
stored file with a new result and exits 1 when they differ. The result does not depend on the
computer: only the source files of the release are read. Standard library only.

Format of the result (one record per line, fields separated by a tab):
  #  comment line
  V  release
  S  sha256 of the source files (name, NUL, content, NUL; in the order of SOURCES)
  L  alias, target                  a link
  Z  name, footer, types, changes   a zone
types:   utoff,isdst,abbr;...     (the first type is in force before the first change)
changes: utc,type_index;...       (explicit changes up to the year LAST_YEAR)
footer:  POSIX TZ text for the time after the last change, or "-" if there is none.
"""
import calendar
import hashlib
import operator
import os
import sys
from datetime import date
from pathlib import Path

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DATA = os.path.join(ROOT, "data", "tzdb-2026c")
OUT = os.path.join(ROOT, "src", "zone", "generated", "zones.txt")
SOURCES = ["africa", "antarctica", "asia", "australasia", "europe", "northamerica",
           "southamerica", "etcetera", "backward"]
LAST_YEAR = 2037
FIRST_YEAR = 1800
MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"]
DAYS = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"]
INF = float("inf")


def month_of(word):
    for i, m in enumerate(MONTHS):
        if m.lower().startswith(word.lower()[:3]) and m.lower() == word.lower()[:3]:
            return i + 1
    raise ValueError("month " + word)


def day_of(word):
    for i, d in enumerate(DAYS):
        if d.lower() == word.lower()[:3]:
            return i
    raise ValueError("weekday " + word)


def hms(text):
    """Seconds of a time like -1:30:15; no suffix."""
    if text in ("-", ""):
        return 0
    sign = -1 if text.startswith("-") else 1
    parts = [int(p) for p in text.lstrip("-").split(":")]
    parts += [0] * (3 - len(parts))
    return sign * (parts[0] * 3600 + parts[1] * 60 + parts[2])


def split_kind(text):
    """Time text with an optional suffix w, s, u, g, z -> (seconds, kind)."""
    if text and text[-1] in "wsugz":
        kind = {"g": "u", "z": "u"}.get(text[-1], text[-1])
        return hms(text[:-1]), kind
    return hms(text), "w"


def epoch_day(y, m, d):
    return date(y, m, d).toordinal() - 719163


def resolve_day(year, month, spec):
    """Epoch day (days since 1970-01-01) for an ON field. It can leave the month."""
    base = epoch_day(year, month, 1)
    last = calendar.monthrange(year, month)[1]
    if spec.startswith("last"):
        wd = day_of(spec[4:])
        d = base + last - 1
        while (d + 4) % 7 != wd:
            d -= 1
        return d
    if ">=" in spec or "<=" in spec:
        op = ">=" if ">=" in spec else "<="
        name, num = spec.split(op)
        wd, d = day_of(name), base + int(num) - 1
        step = 1 if op == ">=" else -1
        while (d + 4) % 7 != wd:
            d += step
        return d
    return base + int(spec) - 1


class Rule:
    def __init__(self, f):
        self.first = FIRST_YEAR if f[0].startswith("min") else int(f[0])
        self.last = (LAST_YEAR if f[1] == "max" else self.first if f[1] == "only" else int(f[1]))
        self.is_max = f[1] == "max"
        self.month = month_of(f[3])
        self.on = f[4]
        self.at, self.kind = split_kind(f[5])
        self.save = hms(f[6].rstrip("sd") if f[6] not in ("s", "d") else "0")
        self.letter = "" if f[7] == "-" else f[7]


def parse():
    rules, zones, links = {}, {}, {}
    for name in SOURCES:
        with open(os.path.join(DATA, name), encoding="utf-8") as fh:
            cur = None
            for raw in fh:
                line = raw.split("#")[0].rstrip()
                if not line.strip():
                    continue
                f = line.split()
                if f[0] == "Rule":
                    rules.setdefault(f[1], []).append(Rule(f[2:]))
                    cur = None
                elif f[0] == "Zone":
                    cur = zones.setdefault(f[1], [])
                    cur.append(f[2:])
                elif f[0] == "Link":
                    links[f[2]] = f[1]
                    cur = None
                elif cur is not None and raw[0].isspace():
                    cur.append(f)
                else:
                    raise ValueError("line " + line)
    return rules, zones, links


def events_of(ruleset):
    """Rule changes in time order: (local seconds, rule)."""
    ev = []
    for r in ruleset:
        for y in range(r.first, r.last + 1):
            ev.append((resolve_day(y, r.month, r.on) * 86400 + r.at, r))
    ev.sort(key=operator.itemgetter(0))
    return ev


def until_local(f):
    """UNTIL fields -> (local seconds, kind) or None."""
    if not f:
        return None
    y = int(f[0])
    m = month_of(f[1]) if len(f) > 1 else 1
    d = resolve_day(y, m, f[2]) if len(f) > 2 else epoch_day(y, m, 1)
    secs, kind = split_kind(f[3]) if len(f) > 3 else (0, "w")
    return d * 86400 + secs, kind


def numeric_abbr(off):
    sign = "+" if off >= 0 else "-"
    off = abs(off)
    h, m, s = off // 3600, off // 60 % 60, off % 60
    return sign + f"{h:02d}" + (f"{m:02d}" if m or s else "") + (f"{s:02d}" if s else "")


def abbreviation(fmt, off, isdst, letter):
    if "/" in fmt:
        a, b = fmt.split("/", 1)
        return b if isdst else a
    if "%s" in fmt:
        return fmt.replace("%s", letter)
    if "%z" in fmt:
        return fmt.replace("%z", numeric_abbr(off))
    return fmt


def line_rules(f, rules):
    """Rule events of a zone line and the state before the first event."""
    rname = f[1]
    if rname == "-" or rname not in rules:
        return [], (0 if rname == "-" else hms(rname)), ""
    ev = events_of(rules[rname])
    return ev, 0, next((r.letter for _, r in ev if r.save == 0), "")


def to_utc(local, kind, std, save):
    return local - (std if kind != "u" else 0) - (save if kind == "w" else 0)


def scan_line(ev, std, start, until, state):
    """Changes inside a zone line and its end (UTC)."""
    save = state[0]
    end = INF
    pending = []
    broke = False
    for local, r in ev:
        u = to_utc(local, r.kind, std, save)
        if until is not None:
            end = to_utc(until[0], until[1], std, save)
            if u >= end:
                broke = True
                break
        if u > start:
            pending.append((u, r.save, r.letter))
        save = r.save
    if until is not None and not broke:
        end = to_utc(until[0], until[1], std, save)
    return pending, end


def start_state(ev, std, start, state, before=None):
    """Save and letter in force at the start of the line.

    A change that falls on the start itself counts as made. Its clock reading is taken in the
    time of the line before (`before` = standard and total offset there), because that clock
    is the one that was running when the line ended.
    """
    s_save, s_letter = state
    for local, r in ev:
        if before is None:
            u = to_utc(local, r.kind, std, s_save)
        else:
            u = local - (0 if r.kind == "u" else before[0] if r.kind == "s" else before[1])
        if u <= start:
            s_save, s_letter = r.save, r.letter
        else:
            break
    return s_save, s_letter


def add_steps(changes, first, steps, std, fmt):
    cur = changes[-1][1] if changes else first
    for u, sv, lt in steps:
        off = std + sv
        typ = (off, sv != 0, abbreviation(fmt, off, sv != 0, lt))
        if first is None:
            first = cur = typ
            continue
        if u == -INF:
            continue
        if changes and changes[-1][0] == u:
            changes.pop()
            cur = changes[-1][1] if changes else first
        if typ != cur:
            changes.append((u, typ))
            cur = typ
    return first


def compile_zone(lines, rules):
    changes = []  # (utc, type)
    first = None
    start = -INF
    prev_std = 0
    for f in lines:
        std = hms(f[0])
        until = until_local(f[3:])
        ev, save0, letter0 = line_rules(f, rules)
        pending, end = scan_line(ev, std, start, until, (save0, letter0))
        before = None
        if changes or first is not None:
            last = changes[-1][1] if changes else first
            before = (prev_std, last[0])
        s_save, s_letter = start_state(ev, std, start, (save0, letter0), before)
        steps = [(start, s_save, s_letter)] + pending
        first = add_steps(changes, first, steps, std, f[2])
        prev_std = std
        if until is None:
            break
        start = end
    return first, changes


def posix_name(abbr):
    return abbr if abbr.isalpha() else "<" + abbr + ">"


def posix_off(off):
    off = -off
    sign = "-" if off < 0 else ""
    off = abs(off)
    s = f"{sign}{off // 3600}"
    if off % 3600:
        s += f":{off // 60 % 60:02d}"
        if off % 60:
            s += f":{off % 60:02d}"
    return s


def posix_time(secs):
    sign = "-" if secs < 0 else ""
    secs = abs(secs)
    s = f"{sign}{secs // 3600}"
    if secs % 3600:
        s += f":{secs // 60 % 60:02d}"
        if secs % 60:
            s += f":{secs % 60:02d}"
    return s


def posix_day(r):
    on = r.on
    if on.startswith("last"):
        return f"M{r.month}.5.{day_of(on[4:])}"
    if ">=" in on:
        name, num = on.split(">=")
        n = int(num)
        if n % 7 == 1:
            return f"M{r.month}.{(n - 1) // 7 + 1}.{day_of(name)}"
        # Not a whole week: the first weekday on or after the day (own form, read by period.rs).
        return f"G{r.month}.{n}.{day_of(name)}"
    if "<=" in on:
        name, num = on.split("<=")
        return f"L{r.month}.{int(num)}.{day_of(name)}"
    return None


def footer_of(lines, rules, first, changes):
    f = lines[-1]
    std = hms(f[0])
    rname, fmt = f[1], f[2]
    last = changes[-1][1] if changes else first
    if rname == "-" or rname not in rules:
        return posix_name(last[2]) + posix_off(last[0])
    mx = [r for r in rules[rname] if r.is_max]
    if not mx:
        return posix_name(last[2]) + posix_off(last[0])
    if len(mx) != 2:
        return "-"
    on = [r for r in mx if r.save != 0]
    off_r = [r for r in mx if r.save == 0]
    if len(on) != 1 or len(off_r) != 1:
        return "-"
    on, off_r = on[0], off_r[0]
    d1, d2 = posix_day(on), posix_day(off_r)
    if d1 is None or d2 is None:
        return "-"
    stdtype = (std, False, abbreviation(fmt, std, False, off_r.letter))
    dst_off = std + on.save
    dsttype = (dst_off, True, abbreviation(fmt, dst_off, True, on.letter))

    def wall(r, save_before):
        if r.kind == "w":
            return r.at
        if r.kind == "s":
            return r.at + save_before
        return r.at + std + save_before

    t1 = wall(on, 0)
    t2 = wall(off_r, on.save)
    text = posix_name(stdtype[2]) + posix_off(std) + posix_name(dsttype[2])
    if dst_off != std + 3600:
        text += posix_off(dst_off)
    x1 = "" if t1 == 7200 else "/" + posix_time(t1)
    x2 = "" if t2 == 7200 else "/" + posix_time(t2)
    text += f",{d1}{x1},{d2}{x2}"
    return text


def generate():
    rules, zones, links = parse()
    h = hashlib.sha256()
    for name in SOURCES:
        h.update(name.encode() + b"\0")
        with open(os.path.join(DATA, name), "rb") as fh:
            h.update(fh.read())
        h.update(b"\0")
    with open(os.path.join(DATA, "version")) as fh:
        version = fh.read().strip()
    out = ["# Generated by tools/gen_zone_data.py. Do not edit.", "V\t" + version,
           "S\t" + h.hexdigest()]
    for alias in sorted(links):
        out.append(f"L\t{alias}\t{links[alias]}")
    for name in sorted(zones):
        first, changes = compile_zone(zones[name], rules)
        assert first is not None
        types = [first]
        for _, t in changes:
            if t not in types:
                types.append(t)
        foot = footer_of(zones[name], rules, first, changes)
        tt = ";".join(f"{t[0]},{1 if t[1] else 0},{t[2]}" for t in types)
        cc = ";".join(f"{u},{types.index(t)}" for u, t in changes)
        out.append(f"Z\t{name}\t{foot}\t{tt}\t{cc}")
    return "\n".join(out) + "\n"


def main():
    text = generate()
    if "--check" in sys.argv[1:]:
        try:
            with open(OUT, encoding="utf-8") as fh:
                same = fh.read() == text
        except OSError:
            same = False
        if not same:
            print("src/zone/generated/zones.txt differs from a new result")
            return 1
        print("zone data is current")
        return 0
    Path(OUT).parent.mkdir(parents=True, exist_ok=True)
    with open(OUT, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
