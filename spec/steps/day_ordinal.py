"""Steps for day-of-month ordinal text."""
from pytest_bdd import given, parsers, then, when

from steps.calendar_common import *  # noqa: F401,F403
from steps.calendar_common import call, loads

FAMILY = "day-ordinal"


@given("the text ordinal profile uses ASCII encoding")
@given("the text ordinal profile uses the selected canonical language and ASCII encoding")
@given('its zone is "Etc/UTC" and its fixed clock is "2040-02-28 10:20:30"')
@given("its date order is US")
def fixed_context():
    pass


@given(parsers.parse("the {profile} ordinal profile is configured in English"))
def english_profile(state, profile):
    state.update(profile=profile, language="English")


@given(parsers.parse("the selected language is {language}"))
def language_is(state, language):
    state.update(profile="text", language=language)


def ask(state, args):
    state["got"] = call(FAMILY, "ordinal-suffix", state["profile"], args,
                        language=state["language"])


@when(parsers.parse("I request localized ordinal text for day-of-month {day:d}"))
def for_day(state, day):
    ask(state, [day])


@when(parsers.re(r"I request localized ordinal text with arguments (?P<arguments>\[.*\])"))
def for_arguments(state, arguments):
    ask(state, loads(arguments))


@then(parsers.re(r"the date\.localized-day-ordinal result is "
                 r"(?P<literal>.+)"))
def ordinal_is(state, literal):
    got = state["got"]
    if literal == "rejected":
        assert not got["completed"], got
        return
    assert got["completed"], got
    if literal == "an absent value":
        assert got["value"] is None
    else:
        assert literal.startswith('text "') and literal.endswith('"'), literal
        assert got["value"] == literal[6:-1]
