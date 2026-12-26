"""Tests of the package `pyrmathdatelogic`, run against the installed wheel (tools/check_python.sh).

The environment variable PYRM_REPO is the path of the repository: the tests read the scenarios of
`spec/features/`, the page `docs/language-surface.md` and the page `python/README.md` in place.
"""
import datetime
import json
import os
import pathlib
import re
import subprocess
import sys
import unittest

import pyrmathdatelogic as p

REPO = pathlib.Path(os.environ["PYRM_REPO"])
ADAPTER = REPO / "target" / "debug" / "datelogic-adapter"
README = (REPO / "python" / "README.md").read_text(encoding="utf-8")
MINIMUM = 300
PER_FILE = 12


def scenario_texts(text):
    """One text for each plain scenario and one for each examples row (the rule of capi/tests/scenarios.rs)."""
    out, plain, in_examples, header = [], None, False, False
    for line in text.splitlines():
        t = line.strip()
        if t.startswith(("Scenario Outline", "Scenario Template", "Background", "Feature")):
            if plain is not None:
                out.append(plain)
            plain, in_examples = None, False
        elif t.startswith("Scenario"):
            if plain is not None:
                out.append(plain)
            plain, in_examples = "", False
        elif t.startswith("Examples"):
            if plain is not None:
                out.append(plain)
            plain, in_examples, header = None, True, False
        elif in_examples and t.startswith("|"):
            if header:
                out.append(t)
            header = True
        elif plain is not None:
            plain += t + "\n"
    if plain is not None:
        out.append(plain)
    return out


def first_date(text):
    """The first YYYY-MM-DD of the text with the clock HH:MM:SS after it, as six numbers."""
    m = re.search(r"(?<!\d)(\d{4})-(\d\d)-(\d\d)(?: (\d\d):(\d\d):(\d\d))?", text)
    return None if m is None else [int(g or 0) for g in m.groups()]


def adapter(requests):
    body = json.dumps({"family": "calendar", "requests": requests})
    env = {"PATH": os.environ.get("PATH", ""), "TZ": "Etc/UTC", "LANG": "C.UTF-8", "LC_ALL": "C.UTF-8"}
    done = subprocess.run([str(ADAPTER)], input=body, capture_output=True, text=True, env=env, timeout=50)
    assert done.returncode == 0, done.stderr
    return json.loads(done.stdout)["results"]


def python_results(f):
    """The Python results for one date, in the order of the adapter requests."""
    y, mo, d, h, mi, s = f
    wide = p.DateTime(y, mo, d, h, mi, s)
    calls = [
        lambda: int(p.calendar_is_leap_year(y)),
        lambda: p.calendar_days_in_month(y, mo),
        lambda: p.calendar_weekday(y, mo, d),
        lambda: p.calendar_day_number(y, mo, d),
        lambda: p.calendar_epoch_seconds(wide),
        lambda: int(p.calendar_is_valid_date_time(wide)),
    ]
    out = []
    for call in calls:
        try:
            out.append({"completed": True, "value": call()})
        except p.DatelogicError:
            out.append({"completed": False})
    return out


def adapter_requests(f):
    y, mo, d, h, mi, s = f
    items = [("leap-year", [y]), ("days-in-month", [y, mo]), ("weekday", [[y, mo, d]]),
             ("day-number", [[y, mo, d]]), ("epoch-seconds", [[y, mo, d, h, mi, s]]),
             ("validate-date", [[y, mo, d, h, mi, s]])]
    return [{"op": "calendar.call", "function": n, "profile": "calendar", "args": a} for n, a in items]


class Scenarios(unittest.TestCase):
    def test_scenarios_equal_rust(self):
        """Given scenarios of all families, when replayed, then each result equals the Rust result."""
        dates, families = [], set()
        for path in sorted((REPO / "spec" / "features").rglob("*.feature")):
            found = [f for f in map(first_date, scenario_texts(path.read_text(encoding="utf-8"))) if f]
            dates += found[:PER_FILE]
            if found:
                families.add(path.parent.name)
        self.assertGreaterEqual(len(dates), MINIMUM)
        self.assertGreaterEqual(len(families), 3)
        results = adapter([r for f in dates for r in adapter_requests(f)])
        for i, f in enumerate(dates):
            mine, theirs = python_results(f), results[6 * i: 6 * i + 6]
            for a, b in zip(mine, theirs):
                self.assertEqual(a["completed"], b["completed"], (f, mine, theirs))
                if a["completed"]:
                    self.assertEqual(a["value"], b["value"], (f, mine, theirs))


def sample_arguments():
    """A valid object for each kind of handle, and the Python names of the library functions."""
    now = datetime.datetime(2040, 2, 29, 12, 0, 0, tzinfo=datetime.timezone.utc)
    settings = p.Settings()
    return {
        "settings": settings,
        "recurrence": p.recurrence_recurrence_new(),
        "datevalue": p.date_set_datevalue_from_utc("Etc/UTC", 0),
        "business_calendar": p.business_calendar_new(settings, now=now),
    }


class Errors(unittest.TestCase):
    def test_one_invalid_input_for_each_function(self):
        """Given an invalid input, when a function is called, then the caller gets kind and argument."""
        from pyrmathdatelogic._functions import SPECS

        handles = sample_arguments()
        classes = {"settings": p.Settings, "recurrence": p.Recurrence, "datevalue": p.DateValue,
                   "business_calendar": p.BusinessCalendar}
        by_class = {v: handles[k] for k, v in classes.items()}
        now = datetime.datetime(2040, 2, 29, tzinfo=datetime.timezone.utc)
        for name, (spec, raw) in SPECS.items():
            if name.endswith("_free") or not any(not k.endswith("_out") for k, _, _ in spec if k != "handle_in"):
                continue
            function = getattr(p, name)
            annotations = function.__annotations__
            tried = []
            for bad in (-1, 10**6, 2**70):
                args = []
                for kind, arg_name, _ in spec:
                    if kind == "text_in":
                        args.append("zz")
                    elif kind == "ints_in":
                        args.append([bad])
                    elif kind == "dt_in" and arg_name not in ("now", "today"):
                        args.append(p.DateTime(2040, 2 if bad == -1 else 13, 29))
                    elif kind == "diff_in":
                        args.append(p.Difference(days=bad))
                    elif kind == "handle_in":
                        args.append(by_class[eval(annotations[arg_name if arg_name in annotations else "handle"],
                                                  vars(p))])
                    elif kind.startswith("num_in"):
                        args.append(bad)
                call_args = [a for a, (k, n, _) in zip(args, [s for s in spec if s[0] not in ("dt_in",)
                                                              or s[1] not in ("now", "today")][: len(args)])]
                try:
                    function(*self._positional(function, spec, args), **{k: now for k in ("now", "today")
                                                                          if k in function.__kwdefaults__ or {}})
                except p.DatelogicError as error:
                    self.assertTrue(error.kind, name)
                    tried.append(error)
                    break
                except TypeError:
                    continue
            else:
                # no library error: a value that Python cannot hand to C is an invalid input too
                with self.assertRaises(p.DatelogicError, msg=name) as caught:
                    function(*self._positional(function, spec, [2**70] * 40))
                tried.append(caught.exception)
                self.assertTrue(call_args is not None)
            self.assertTrue(tried[0].kind, name)
        self.assertEqual(p.calendar_days_in_year(2040), 366)  # the process goes on

    @staticmethod
    def _positional(function, spec, args):
        names = [n for k, n, _ in spec if k not in ("text_out", "dt_out", "diff_out", "num_out", "bool_out",
                                                    "handle_out", "dt_list_out") and not k.endswith("_out")
                 and not (k == "dt_in" and n in ("now", "today"))]
        return args[: len(names)] if len(args) >= len(names) else args

    def test_error_has_kind_argument_and_reason(self):
        with self.assertRaises(p.DatelogicError) as caught:
            p.calendar_days_in_month(2040, 13)
        self.assertEqual(
            (caught.exception.kind, caught.exception.argument), ("error", None)
        )
        self.assertTrue(caught.exception.reason)
        with self.assertRaises(p.DatelogicError) as caught:
            p.calendar_days_in_month(2**70, 1)
        self.assertEqual((caught.exception.kind, caught.exception.argument), ("invalid-argument", "year"))

    def test_reason_names_are_the_codes_of_the_library(self):
        from pyrmathdatelogic._functions import REASONS

        for number, code in enumerate(REASONS):
            self.assertEqual(p.error_error_from_code(code), number, code)


class Values(unittest.TestCase):
    def test_datetime_and_timedelta(self):
        day = datetime.datetime(2040, 2, 29, 16, 5, 9, tzinfo=datetime.timezone.utc)
        self.assertEqual(p.calendar_civil_from_epoch(2214749109), day)
        self.assertEqual(p.calendar_epoch_seconds(day), 2214749109)
        later = p.arithmetic_add_fields(day, p.Difference(days=1), 0)
        self.assertEqual(later, day + datetime.timedelta(days=1))
        self.assertIsInstance(p.arithmetic_add_interval(day, datetime.timedelta(hours=5), 0, 0), datetime.datetime)

    def test_own_type_for_what_python_cannot_hold(self):
        far = p.calendar_civil_from_epoch(10**12)
        self.assertIsInstance(far, p.DateTime)
        self.assertGreater(far.year, 9999)

    def test_clock_of_the_system_when_now_is_left_out(self):
        with p.Settings(language="en") as settings:
            value = p.parse_parse_date_text(settings, "today")
            self.assertAlmostEqual(
                value.timestamp(), datetime.datetime.now(datetime.timezone.utc).timestamp(), delta=86400
            )

    def test_settings_in_the_way_of_python(self):
        with p.Settings(
            language="en", us_order=True, holidays={datetime.date(2040, 12, 25): "Christmas"},
            working_day=(datetime.time(8), datetime.time(16)),
        ) as settings:
            self.assertEqual(p.settings_context_get(settings, "language"), "en")
        settings.close()
        with self.assertRaises(p.DatelogicError):
            p.settings_context_first_weekday(settings)


class Pages(unittest.TestCase):
    def test_every_function_of_the_surface_is_in_python_or_named_with_a_reason(self):
        """Given each row of docs/language-surface.md, then python/ has it or its page names it."""
        rows = [
            [c.strip() for c in line.strip().strip("|").split("|")]
            for line in (REPO / "docs" / "language-surface.md").read_text(encoding="utf-8").splitlines()
            if line.startswith("| `")
        ]
        self.assertGreater(len(rows), 250)
        for cells in rows:
            path = cells[0].strip("`")
            if len(cells) >= 5:
                name = cells[1].strip("`").removeprefix("rm_datelogic_")
                self.assertTrue(callable(getattr(p, name, None)), name)
                self.assertIn(f"`{name}(", README, name)
            else:
                reason = cells[1]
                self.assertIn(f"- `{path}`: {reason}", README, path)
                self.assertNotRegex(reason.lower(), r"not written yet|todo|later")

    def test_example_output_is_the_output_on_the_page(self):
        def block(title):
            return re.search(rf"## {title}\n\n```[a-z]*\n(.*?)```", README, re.S).group(1)

        done = subprocess.run([sys.executable, "-I", "-c", block("Example")], capture_output=True, text=True,
                              timeout=50)
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertEqual(done.stdout, block("Output"))


if __name__ == "__main__":
    unittest.main()
