"""Steps for numeric weekday requests (Monday 1 .. Sunday 7)."""
from pytest_bdd import given, parsers, then, when

from steps.calendar_common import *  # noqa: F401,F403
from steps.calendar_common import PROFILES, loads, number
from support import adapter

FAMILY = "weekdays"


@given("each case starts in a fresh process and temporary working directory")
@given("the timezone is UTC, the language is English, and the locale is C UTF-8")
@given("the text profile uses the fixed clock 2040-02-28 10:20:30 UTC")
@given("weekday 1 means Monday through weekday 7 meaning Sunday")
@given("a named civil date has fields year, month, and day")
def fixed_context():
    pass


@given(parsers.parse("I select profile {profile}"))
def profile_is(state, profile):
    state["profile"] = profile


def typed(field):
    """One typed field; 'omitted' fields are dropped by the caller."""
    return "" if field["type"] == "empty-text" else field.get("value")


def calls(profile, request):
    """Positional argument lists, one per call."""
    as_list = PROFILES[profile] == "calendar"

    def civil(year, month, day):
        return [[year, month, day]] if as_list else [month, day, year]

    if "civil_dates" in request:
        return [civil(d["year"], d["month"], d["day"]) for d in request["civil_dates"]]
    shape = request["shape"]
    if shape == "three named date fields":
        f = request["fields"]
        return [civil(*(typed(f[k]) for k in ("year", "month", "day")))]
    if shape in ("positional fields", "short-year positional fields"):
        provided = [typed(v) for v in request["provided"]]
        return [[provided] if as_list else provided]
    if shape == "date collection plus an extra argument":
        d = request["date_fields"]
        return [civil(*(typed(d[k]) for k in ("year", "month", "day")))
                + [typed(request["extra_argument"])]]
    arguments = {"omitted date argument": [], "absent date argument": [None],
               "text date argument": ["2040-02-29"],
               "mapping date argument": [{"year": 2040, "month": 2, "day": 29}]}
    return [arguments[shape]]


@when(parsers.re(r"I request weekdays with (?P<request>\{.*\})"))
def request_weekdays(state, request):
    request = loads(request)
    profile = PROFILES[state["profile"]]
    setting = request.get("short_year_rule", {}).get("value")
    batch = []
    for args in calls(state["profile"], request):
        item = {"op": "calendar.call", "function": "weekday", "profile": profile, "args": args}
        if setting is not None:
            item["short_year"] = setting
        batch.append(item)
    state["results"] = adapter.run(FAMILY, batch)


def outcome(result):
    if not result["completed"]:
        return {"status": "rejected"}
    return {"status": "completed", "weekday": number(result["value"])}


@then(parsers.re(r"the ordered outcomes are (?P<expected>\{.*\})"))
def outcomes_are(state, expected):
    assert [outcome(r) for r in state["results"]] == loads(expected)["calls"]
