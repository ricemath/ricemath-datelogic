"""Steps for date-only, time-only and leading-token parsing."""
import json

import pytest
from pytest_bdd import given, parsers, then, when

from steps.parsing_common import Session, literal, words

FAMILY = "partial-parsing"


@pytest.fixture
def state():
    return {}


@pytest.fixture
def session():
    return Session(FAMILY)


@given(parsers.parse('the local time zone is "{zone}"'))
def local_zone(session, zone):
    session.config["zone"] = zone


@given(parsers.re(r'the fixed date-time is "(?P<clock>[0-9-]+ [0-9:]+)(?: (?P<zone>\S+))?"'))
def fixed_clock(session, clock, zone):
    session.config["clock"] = clock


@given("numeric dates use month/day/year order")
def month_day(session):
    session.config["date_order"] = "month-day"


@given("omitted clock fields default to midnight")
def midnight(session):
    session.config["default_time"] = "midnight"


@given(parsers.parse('a fresh English parsing context with local zone "{zone}"'))
def fresh_context(session, zone):
    session.config["zone"] = zone


@given(parsers.parse('the stored date-time is "{initial}"'))
def initial(session, initial):
    session.add("new", on="r")
    session.add("parse", on="r", text=initial)


@given("the stored date-time is unset")
def unset_value(session):
    session.add("new", on="r")


def request(session, state, kind, text, gates):
    record = session.run("parse-" + kind, on="r", text=literal(text), options=words(gates))
    state["status"] = record["ret"]


@when(parsers.parse('I request date-only parsing of "{text}" with no parser gates'))
def date_only(session, state, text):
    request(session, state, "date", text, "none")


@when(parsers.parse('I request date-only parsing of "{text}" with parser gates "{gates}"'))
def date_only_gated(session, state, text, gates):
    request(session, state, "date", text, gates)


@when(parsers.parse('I request time-only parsing of "{text}" with no parser gates'))
def time_only(session, state, text):
    request(session, state, "time", text, "none")


@when(parsers.parse('I request time-only parsing of "{text}" with parser gates "{gates}"'))
def time_only_gated(session, state, text, gates):
    request(session, state, "time", text, gates)


@then(parsers.parse("the numeric status is {status:d}"))
def status_is(state, status):
    assert state["status"] == status


def read_local(session):
    return session.run("read", on="r", zone="local")["ret"]


@then(parsers.parse('the value is local date-time "{expected}"'))
def start_is(session, expected):
    assert f"{read_local(session)} Etc/UTC" == expected


def error_of(session):
    return session.run("error", on="r")["ret"]


@then("the error text is empty")
def error_empty(session):
    assert error_of(session) == ""


@then(parsers.parse('the error text is "{code}"'))
def error_is(session, code):
    assert error_of(session) == code


@then("reading the value as date-time text returns empty text while that error is present")
def read_in_error(session):
    assert read_local(session) == ""


@then(parsers.parse('the error text after that read is "{code}"'))
def error_after_read(session, code):
    assert error_of(session) == code


@then("clearing the error returns no value")
def clear_error(session):
    assert session.run("clear-error", on="r")["ret"] is None


@then("the error text is empty after clearing")
def empty_after_clear(session):
    assert error_of(session) == ""


@then(parsers.parse('a new date-time text read returns "{expected}"'))
def new_read(session, expected):
    assert f"{read_local(session)} Etc/UTC" == expected


@then("the error text remains empty after that read")
def still_empty(session):
    assert error_of(session) == ""


# Leading-token parsing -----------------------------------------------------

SHAPES = {"plain text": "plain", "held": "held"}


@given(parsers.parse('the "{profile}" leading-date profile'))
def leading_profile(state, profile):
    state["profile"] = profile


@given(parsers.re(r'the input is "(?P<shape>[^"]+)" containing "(?P<value>[^"]*)"'))
def shape_is(state, shape, value):
    state["shape"], state["input"] = SHAPES[shape], value


@given("the input is plain text containing empty text")
def empty_shape(state):
    state["shape"], state["input"] = "plain", ""


@given(parsers.parse("the ordered input tokens are {tokens}"))
def input_tokens(state, tokens):
    state["shape"], state["input"] = "tokens", json.loads(tokens)


def leading(session, state, gates):
    state["record"] = session.run("prefix", profile=state["profile"],
                                  shape=state["shape"], value=state["input"],
                                  options=words(gates))


@when("I request a date from the input with no parser gates")
def request_leading(session, state):
    leading(session, state, "none")


@when(parsers.parse('I request a date from the input with parser gate "{gate}"'))
def request_leading_gated(session, state, gate):
    leading(session, state, gate)


def result_text(value):
    return "empty text" if value == "" else "absent value" if value is None else value


@then(parsers.parse('the result is text "{expected}"'))
def leading_text(state, expected):
    assert f'{state["record"]["ret"]["result"]} Etc/UTC' == expected


@then("the result is empty text")
def leading_empty(state):
    assert state["record"]["ret"]["result"] == ""


@then(parsers.parse('the result is "{expected}"'))
def leading_result(state, expected):
    assert result_text(state["record"]["ret"]["result"]) == expected


@then(parsers.parse('the input still contains "{value}"'))
def input_unchanged(state, value):
    assert state["record"]["ret"]["shape"] == value


@then(parsers.re(r"exactly (?P<count>\d+) input tokens? (?:is|are) consumed"), converters={"count": int})
def consumed(state, count):
    assert len(state["input"]) - len(state["record"]["ret"]["shape"]) == count


@then(parsers.parse("the remaining ordered tokens are {tokens}"))
def remaining(state, tokens):
    assert state["record"]["ret"]["shape"] == json.loads(tokens)


@given(parsers.parse('the parsing setting "{key}" is "{value}"'))
def setting_is(session, key, value):
    assert key in ("zone", "date_order", "default_time", "language",
                   "encoding", "two_digit_year")
    session.config[key] = value


@when("I request date-only parsing of an absent text")
def date_absent(session, state):
    state["status"] = session.run("parse-date", on="r", text=None)["ret"]


@when("I request time-only parsing of an absent text")
def time_absent(session, state):
    state["status"] = session.run("parse-time", on="r", text=None)["ret"]
