#!/usr/bin/env python3
"""Make tests/fixtures/zdump_zones.txt with `zic` and `zdump` from data/tzdb-2026c/.

Usage: python3 -I tools/gen_zone_fixtures.py

`zic` compiles the source files into a temporary folder, and `zdump -v` prints the changes of some
zones from 1800 to 2037. Each result line is: zone, UTC seconds, offset, isdst, abbreviation
(separated by a tab). The Rust tests read this file; they do not start `zic` or `zdump`.
"""
import calendar
import os
import re
import subprocess
import sys
import tempfile
from datetime import datetime

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DATA = os.path.join(ROOT, "data", "tzdb-2026c")
OUT = os.path.join(ROOT, "tests", "fixtures", "zdump_zones.txt")
SOURCES = ["africa", "antarctica", "asia", "australasia", "europe", "northamerica",
           "southamerica", "etcetera", "backward"]
# north, south, negative daylight saving, no rules, many changes, a link target, a half hour zone
ZONES = ["America/New_York", "Australia/Sydney", "Europe/Dublin", "Asia/Dubai", "Etc/GMT+5",
         "Europe/London", "Asia/Kolkata", "America/Sao_Paulo", "Africa/Casablanca"]
LINE = re.compile(r"^(\S+)\s+\w+ (\w+) +(\d+) (\d+):(\d+):(\d+) (-?\d+) UT = .* isdst=(\d) "
                  r"gmtoff=(-?\d+)$")


def main():
    lines = []
    with tempfile.TemporaryDirectory() as tmp:
        subprocess.run(["/usr/sbin/zic", "-b", "fat", "-d", tmp] + [os.path.join(DATA, s) for s in SOURCES],
                       check=True)
        env = dict(os.environ, TZDIR=tmp)
        for zone in ZONES:
            out = subprocess.run(["zdump", "-v", "-c", "1800,2037", zone], env=env, check=True,
                                 capture_output=True, text=True).stdout
            for raw in out.splitlines():
                m = LINE.match(raw)
                if not m:
                    continue
                if not 1800 <= int(m.group(7)) <= 2038:
                    continue
                mon = list(calendar.month_abbr).index(m.group(2))
                t = datetime(int(m.group(7)), mon, int(m.group(3)), int(m.group(4)),
                             int(m.group(5)), int(m.group(6)))
                epoch = calendar.timegm(t.timetuple())
                abbr = raw.split(" = ")[1].split()[-3]
                lines.append("%s\t%d\t%s\t%s\t%s" % (zone, epoch, m.group(9), m.group(8), abbr))
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    with open(OUT, "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(lines) + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
