"""Write the data file of the COBOL scenario replay: usage cobol_replay_data.py OUTFILE.

For each scenario of spec/features/ with a date (at most 12 for each feature file, the rule of the
Python package) one line: the six numbers of the date, then for each of six calendar functions the
flag "completed" and the value of the Rust adapter (target/debug/datelogic-adapter).
Line layout (fixed width): year 4, month 2, day 2, hour 2, minute 2, second 2, then 6 times
(flag 1, value sign + 15 digits).
"""

import json
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
ADAPTER = ROOT / "target" / "debug" / "datelogic-adapter"
PER_FILE = 12


def scenario_texts(text):
    """One text for each plain scenario and one for each examples row."""
    out, plain, examples, header = [], None, False, False
    for line in text.splitlines():
        t = line.strip()
        starts = t.startswith(("Scenario Outline", "Scenario Template", "Background", "Feature"))
        if starts or t.startswith(("Scenario", "Examples")):
            if plain is not None:
                out.append(plain)
            is_plain = t.startswith("Scenario") and not starts
            plain, examples, header = ("" if is_plain else None), t.startswith("Examples"), False
        elif examples and t.startswith("|"):
            if header:
                out.append(t)
            header = True
        elif plain is not None:
            plain += t + "\n"
    if plain is not None:
        out.append(plain)
    return out


def first_date(text):
    m = re.search(r"(?<!\d)(\d{4})-(\d\d)-(\d\d)(?: (\d\d):(\d\d):(\d\d))?", text)
    return None if m is None else [int(g or 0) for g in m.groups()]


def requests(f):
    y, mo, d, h, mi, s = f
    items = [
        ("leap-year", [y]),
        ("days-in-month", [y, mo]),
        ("weekday", [[y, mo, d]]),
        ("day-number", [[y, mo, d]]),
        ("epoch-seconds", [[y, mo, d, h, mi, s]]),
        ("validate-date", [[y, mo, d, h, mi, s]]),
    ]
    return [{"op": "calendar.call", "function": n, "profile": "calendar", "args": a} for n, a in items]


def main():
    dates = []
    for path in sorted((ROOT / "spec" / "features").rglob("*.feature")):
        found = [f for f in map(first_date, scenario_texts(path.read_text(encoding="utf-8"))) if f]
        dates += found[:PER_FILE]
    body = json.dumps({"family": "calendar", "requests": [r for f in dates for r in requests(f)]})
    env = {"PATH": "/usr/bin:/bin", "TZ": "Etc/UTC", "LANG": "C.UTF-8", "LC_ALL": "C.UTF-8"}
    done = subprocess.run(
        [str(ADAPTER)], input=body, capture_output=True, text=True, env=env, timeout=50, check=False
    )
    if done.returncode != 0:
        sys.exit(done.stderr)
    results = json.loads(done.stdout)["results"]
    lines = []
    for i, f in enumerate(dates):
        line = "{:04d}{:02d}{:02d}{:02d}{:02d}{:02d}".format(*f)
        for r in results[6 * i : 6 * i + 6]:
            value = int(r["value"]) if r["completed"] else 0
            line += "{}{:+016d}".format(1 if r["completed"] else 0, value)
        lines.append(line)
    pathlib.Path(sys.argv[1]).write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"cobol_replay_data: {len(lines)} scenarios")


if __name__ == "__main__":
    main()
