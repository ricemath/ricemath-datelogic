"""Steps for language selection, localized parsing and rendering."""
import json

import pytest
from pytest_bdd import given, parsers, then, when

from support import adapter

FAMILY = "languages"
FIXED_CLOCK = "2040-02-28-10:20:30,Etc/UTC"


@pytest.fixture
def state():
    return {"settings": [["RestoreDefaults", "1"], ["FixedClock", FIXED_CLOCK]],
            "parsed": []}


def run(request):
    (result,) = adapter.run(FAMILY, [request])
    assert result["completed"], result
    return result["value"]


def session(state, *actions):
    value = run({"op": "language.session", "settings": state["settings"],
                 "actions": [list(a) for a in actions]})
    return value["results"]


# --- every language ------------------------------------------------

@given(parsers.parse('the text profile language is "{language}" and the encoding is "{encoding}"'))
def language_and_encoding(state, language, encoding):
    state["settings"] += [["Language", language], ["Encoding", encoding]]


@given("named numeric dates use non-US date order")
def non_us(state):
    state["settings"].append(["NumericDateOrder", "non-US"])


@given("an accepted date without a clock uses midnight")
@given("each parse or render request starts with a fresh configured date value")
def fresh_values():
    pass


@when(parsers.parse('I parse the full date "{text}"'))
@when(parsers.parse('I parse the weekday-bearing date "{text}"'))
@when(parsers.parse('I parse the relative date "{text}"'))
@when(parsers.parse('I parse the language-preprocessing phrase "{text}"'))
def parse_phrase(state, text):
    state["parsed"] += session(state, ("parse", text))


@then(parsers.parse('the current date-time is "{value}"'))
def value_now(state, value):
    assert state["parsed"][-1] == {"status": 0, "value": value, "error": ""}


@then(parsers.parse('the three literal parse results are "{full}", "{weekday}", and "{tomorrow}"'))
def three_results(state, full, weekday, tomorrow):
    got = [r["value"] or "no date-time result" for r in state["parsed"][-3:]]
    assert got == [full, weekday, tomorrow]


@then(parsers.parse('their parse outcome is "{outcome}"'))
def parse_outcomes(state, outcome):
    got = ["rejected" if r["error"] else "accepted" for r in state["parsed"][-3:]]
    assert got == [outcome] * 3


@when(parsers.parse('I render "{date}" with pattern "{pattern}"'))
def render(state, date, pattern):
    (result,) = session(state, ("format", date, pattern))
    state["rendered"] = result["texts"][0].split("|", 1)


@then(parsers.parse('the weekday text is "{value}"'))
def weekday_text(state, value):
    assert state["rendered"][0] == value


@then(parsers.parse('the month text is "{value}"'))
def month_text(state, value):
    assert state["rendered"][1] == value


@then(parsers.parse('this is case "{case}"'))
def case_label(case):
    assert case.startswith("LANG-")


# --- selectors ---------------------------------------------------------------

@given(parsers.parse('a fresh date context with local zone "{zone}"'))
def fresh_context(zone):
    assert zone == "Etc/UTC"


@given(parsers.parse('the fixed date-time is "2040-02-28 10:20:30 Etc/UTC"'))
def fixed_clock():
    pass


@given(parsers.parse('the encoding is "{encoding}" and numeric dates use non-US order'))
def encoding_and_order(state, encoding):
    state["settings"] += [["Encoding", encoding], ["NumericDateOrder", "non-US"]]


@when(parsers.parse('I configure language selector "{selector}"'))
def configure_selector(state, selector):
    # The selector goes before the encoding and date order.
    state["settings"].insert(2, ["Language", selector])


@then(parsers.parse('the selected language setting is exactly "{selector}"'))
def selected_setting(state, selector):
    assert session(state, ("setting", "language")) == [{"value": selector}]


@when(parsers.parse('I parse the localized full date "{text}"'))
def parse_localized(state, text):
    state["text"] = text
    state["parsed"] = session(state, ("parse", text))


@then("parsing succeeds with an empty error")
def empty_error(state):
    assert state["parsed"][-1]["status"] == 0 and state["parsed"][-1]["error"] == ""


@then(parsers.parse('the parsed civil date-time is "{value}"'))
def civil_value(state, value):
    assert state["parsed"][-1]["value"] == value


@when(parsers.parse('I render that date with pattern "{pattern}"'))
def render_same(state, pattern):
    (result,) = session(state, ("format", state["text"], pattern))
    state["rendered"] = result["texts"][0].split("|", 1)


@then(parsers.parse('the weekday text is "{weekday}" and the month text is "{month}"'))
def both_texts(state, weekday, month):
    assert state["rendered"] == [weekday, month]


# --- table of added phrases (one language per scenario) ----------------------

@given(parsers.parse('the selected language is "{language}"'))
def selected_language(state, language):
    state["settings"] += [["Language", language], ["Encoding", "UTF-8"],
                          ["NumericDateOrder", "non-US"]]


def outcomes(state, verb, texts):
    return session(state, *[(verb, t) for t in texts])


@then("each phrase parses to its date-time:")
def phrase_table(state, datatable):
    rows = datatable[1:]
    got = outcomes(state, "parse", [r[0] for r in rows])
    assert [[r[0], g["value"] or "rejected"] for r, g in zip(rows, got)] == rows


@then("each phrase changes the time of day to:")
def time_table(state, datatable):
    rows = datatable[1:]
    got = outcomes(state, "parse-time", [r[0] for r in rows])
    assert [[r[0], g.get("value", "rejected")] for r, g in zip(rows, got)] == rows


@then("each duration phrase has its value:")
def duration_table(state, datatable):
    rows = datatable[1:]
    got = outcomes(state, "duration", [r[0] for r in rows])
    assert [[r[0], g.get("value", "rejected")] for r, g in zip(rows, got)] == rows


@then("each frequency phrase lists in 2040:")
def frequency_table(state, datatable):
    rows = datatable[1:]
    got = outcomes(state, "frequency", [r[0] for r in rows])
    seen = []
    for row, result in zip(rows, got):
        dates = result.get("values")
        text = "rejected" if dates is None else " ".join(
            [str(len(dates))] + [d[:10] for d in dates[:3]])
        seen.append([row[0], text])
    assert seen == rows


@then(parsers.parse('formatting "{date}" with each pattern gives:'))
def pattern_table(state, date, datatable):
    rows = datatable[1:]
    (result,) = session(state, ("format", date, *[r[0] for r in rows]))
    assert [[r[0], t] for r, t in zip(rows, result["texts"])] == rows
