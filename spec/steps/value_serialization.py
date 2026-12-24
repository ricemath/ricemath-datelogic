"""Steps for splitting, joining and reading serialized values."""
import json

import pytest
from pytest_bdd import given, parsers, then, when

from support import adapter

FAMILY = "value-serialization"


@pytest.fixture
def state():
    return {"settings": []}


def one(request):
    (result,) = adapter.run(FAMILY, [request])
    assert result["completed"], result
    return result["value"]


def shape(text):
    """Input notation: text "..", ordered fields [..] or an absent value."""
    if text == "an absent value":
        return None
    if text.startswith("text "):
        return json.loads(text[5:])
    assert text.startswith("ordered fields "), text
    return json.loads(text[len("ordered fields "):])


def options(text):
    """Option notation as request members."""
    if text == "no options":
        return {}
    if text.startswith("no options; SerializedForm="):
        return {"settings": [["serializedform", int(text.rsplit("=", 1)[1])]]}
    if text == "positional nonorm=true":
        return {"bare_flag": 1}
    assert text.startswith("options "), text
    return {"options": json.loads(text[8:])}


def result_value(text):
    if text == "an absent value":
        return None
    if text == "empty text":
        return ""
    return shape(text)


@given("the value serialization profile uses English and ASCII text")
def english():
    pass


@given(parsers.parse('its zone is "{zone}" and its fixed clock is "{clock}"'))
def zone_and_clock(zone, clock):
    assert (zone, clock) == ("Etc/UTC", "2040-02-28 10:20:30")


@given("its date order is US, its default SerializedForm mode is 0, and Monday starts the week")
def order_and_mode():
    pass


@given(parsers.parse('business days are Monday through Friday from "{start}" through "{end}"'))
def business_days(start, end):
    assert (start, end) == ("09:00", "17:00")


@given("date fields are ordered year, month, day, hour, minute, second")
@given("hms, offset and time fields are ordered hour, minute, second")
@given("delta and business fields are ordered year, month, week, day, hour, minute, second")
def field_order():
    pass


@when(parsers.re(r"I (?P<action>split|join) the (?P<kind>\w+) value (?P<input>.+?) "
                 r"with (?P<how>(no options|options|positional).*)"))
def serialize(state, action, kind, input, how):
    (state["out"],) = adapter.run(FAMILY, [{"op": f"value.{action}-fields", "kind": kind, "input": shape(input),
                                           **options(how)}])


@then(parsers.re(r"the (value\.(split|join)-fields|(split|join)) "
                 r"result is (?P<result>.+)"))
def serialized_result(state, result):
    if result == "rejected":
        assert not state["out"]["completed"], state["out"]
        return
    assert state["out"]["completed"], state["out"]
    assert state["out"]["value"] == result_value(result)


@given(parsers.parse("the SerializedForm mode is {mode:d}"))
def serialized_form(state, mode):
    state["settings"].append(["serializedform", mode])


def read(state, kind, text, selector=None):
    request = {"op": "value.read", "kind": kind, "settings": state["settings"]}
    if text is not None:
        request["text"] = text
    if selector is not None:
        request["selector"] = selector
    state["read"] = one(request)


@when(parsers.re(r'I read the (?P<kind>date|duration) parsed from (?P<text>".*?")'
                 r'( with selector (?P<selector>".*"))?$'))
def read_parsed(state, kind, text, selector):
    read(state, kind, json.loads(text), None if selector is None else json.loads(selector))


@when(parsers.re(r"I read an unset (?P<kind>date|duration)"))
def read_unset(state, kind):
    read(state, kind, None)


@then(parsers.parse("the read status is {status:d}"))
def read_status(state, status):
    assert state["read"]["status"] == status


@then(parsers.re(r'the read text is (?P<text>".*")'))
def read_text(state, text):
    assert state["read"]["text"] == json.loads(text)


@then(parsers.re(r"the read fields are (?P<fields>\[.*\])"))
def read_fields(state, fields):
    assert state["read"]["fields"] == json.loads(fields)


@then(parsers.re(r'the original input is (?P<text>".*")'))
def read_input(state, text):
    assert state["read"]["input"] == json.loads(text)


@then(parsers.re(r'the read error is (?P<text>".*")'))
def read_error(state, text):
    assert state["read"]["error"] == json.loads(text)


@when(parsers.re(r'the UTC reading of (?P<text>".*") is requested'))
def read_utc(state, text):
    (state["outcome"],) = adapter.run(FAMILY, [{"op": "value.read", "kind": "date",
                                               "text": json.loads(text), "selector": "gmt"}])


@then("the reading fails without a result")
def reading_fails(state):
    assert not state["outcome"]["completed"], state["outcome"]
