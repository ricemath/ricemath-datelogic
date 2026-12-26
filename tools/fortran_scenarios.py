"""Write the scenario file for the Fortran test: dates from spec/features/ with the Rust results.

Usage: fortran_scenarios.py OUTPUT_FILE
The first line is `families N count M`. Each next line is the six numbers of a date, then six pairs
`completed value` for: leap year, days in month, weekday, day number, epoch seconds, valid date-time.
The Rust results come from the adapter (target/debug/datelogic-adapter). Nothing is typed by hand.
"""

import json
import os
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
ADAPTER = ROOT / "target" / "debug" / "datelogic-adapter"
PER_FILE = 12
NAMES = ("leap-year", "days-in-month", "weekday", "day-number", "epoch-seconds", "validate-date")


def scenario_texts(text):
    """One text for each plain scenario and one for each examples row."""
    out, plain, examples, header = [], None, False, False
    for line in text.splitlines():
        t = line.strip()
        starts = t.startswith(("Scenario Outline", "Scenario Template", "Background", "Feature"))
        if starts or t.startswith(("Scenario", "Examples")):
            if plain is not None:
                out.append(plain)
            plain = "" if t.startswith("Scenario") and not starts else None
            examples, header = t.startswith("Examples"), False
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
    args = ([y], [y, mo], [[y, mo, d]], [[y, mo, d]], [[y, mo, d, h, mi, s]], [[y, mo, d, h, mi, s]])
    return [
        {"op": "calendar.call", "function": n, "profile": "calendar", "args": a}
        for n, a in zip(NAMES, args)
    ]


def main():
    dates, families = [], set()
    for path in sorted((ROOT / "spec" / "features").rglob("*.feature")):
        found = [f for f in map(first_date, scenario_texts(path.read_text(encoding="utf-8"))) if f]
        dates += found[:PER_FILE]
        if found:
            families.add(path.parent.name)
    body = json.dumps({"family": "calendar", "requests": [r for f in dates for r in requests(f)]})
    env = {"PATH": os.environ.get("PATH", ""), "TZ": "Etc/UTC", "LANG": "C.UTF-8", "LC_ALL": "C.UTF-8"}
    done = subprocess.run(
        [str(ADAPTER)], input=body, capture_output=True, text=True, env=env, timeout=50, check=False
    )
    if done.returncode != 0:
        print(done.stderr, file=sys.stderr)
        return 1
    results = json.loads(done.stdout)["results"]
    lines = [f"families {len(families)} count {len(dates)}"]
    for i, f in enumerate(dates):
        cells = []
        for r in results[6 * i : 6 * i + 6]:
            cells += ["1", str(int(r["value"]))] if r["completed"] else ["0", "0"]
        lines.append(" ".join(map(str, f + cells)))
    pathlib.Path(sys.argv[1]).write_text("\n".join(lines) + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
