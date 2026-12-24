"""Steps for ordinal-within-year conversions."""
from decimal import ROUND_HALF_EVEN, Decimal

from pytest_bdd import given, parsers, then, when

from steps.calendar_common import *  # noqa: F401,F403
from steps.calendar_common import PROFILES, call, loads, number

FAMILY = "year-day-conversions"


@given("three civil fields are ordered year, month, day")
@given("six civil fields are ordered year, month, day, hour, minute, second")
@given("fractional seconds in these examples are compared as exact decimal values "
       "at two decimal places")
def field_order():
    pass


@given(parsers.parse('the year-day profile "{name}" has:'))
def fixed_profile(name, datatable):
    assert name == "gregorian-2040"


@given(parsers.re(r'year-day profile "(?P<profile>[^"]+)"'))
def profile_is(state, profile):
    state["profile"] = profile


@given(parsers.re(r'year-day profile "(?P<profile>[^"]+)" has short-year setting '
                  r'"(?P<setting>[^"]+)"'))
def profile_setting(state, profile, setting):
    state.update(profile=profile, setting=setting)


def keep(state, got):
    state["got"], state["value"] = got, got.get("value")


def rejected(state, expected):
    """True for an expected rejection; every other result must have a value."""
    assert state["got"]["completed"] is (expected != "rejected"), state["got"]
    return expected == "rejected"


def forward(state, civil_fields):
    profile = state["profile"]
    if PROFILES[profile] == "calendar":
        args = [civil_fields]
    else:
        year, month, day = civil_fields
        args = [month, day, year]
    keep(state, call(FAMILY, "day-of-year", profile, args,
                     short_year=state.get("setting")))


@when(parsers.re(r"it requests the ordinal within the year for (?:civil fields )?(?P<civil>\[.*\])"))
def ordinal_of(state, civil):
    forward(state, loads(civil))


@when(parsers.parse('it requests the ordinal within the year for year text "{year}", '
                    'month {month:d}, and day {day:d}'))
def ordinal_of_text(state, year, month, day):
    forward(state, [year, month, day])


def inverse(state, args):
    keep(state, call(FAMILY, "date-of-ordinal", state["profile"], args))


@when(parsers.re(r"it requests civil (?:date-time )?fields for year (?P<year>\d+) and "
                 r"ordinal (?P<ordinal>-?[\d.]+)"))
def date_of(state, year, ordinal):
    inverse(state, [int(year), number(ordinal)])


@then(parsers.re(r"the numeric ordinal is (?:exactly )?(?P<ordinal>-?[\d.]+|rejected)"))
def ordinal_is(state, ordinal):
    if not rejected(state, ordinal):
        assert number(state["value"]) == number(ordinal)


@then(parsers.parse('the ordinal rounded to 12 decimal places with ties to even and trailing '
                    'zeros removed is "{ordinal}"'))
def ordinal_rounded(state, ordinal):
    exact = Decimal(str(state["value"])).quantize(Decimal("1e-12"), ROUND_HALF_EVEN)
    assert format(exact, "f").rstrip("0").rstrip(".") == ordinal


@then(parsers.re(r"the ordered (?:civil )?(?:date-time )?(?:civil )?fields are "
                 r"(?:exactly )?(?P<expected>\[.*\]|rejected)"))
def fields_are(state, expected):
    if rejected(state, expected):
        return
    got = [Decimal(str(v)) for v in state["value"]]
    assert got == [Decimal(str(v)) for v in loads(expected)]
