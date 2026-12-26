"""Write wasm/js/signatures.js, functions.js and index.d.ts from the C header.

Usage: gen_wasm.py [--check]
The JavaScript package has no date logic: it calls the functions of the C library in the module
`ricemath_datelogic_wasm.wasm`. This tool turns each C prototype into a JavaScript signature. With
--check it fails when the files on disk are not the output of this tool.
"""
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_datelogic.h"
OUT_JS = ROOT / "wasm/js/signatures.js"
OUT_DTS = ROOT / "wasm/js/index.d.ts"
OUT_FUNCS = ROOT / "wasm/js/functions.js"

SCALARS = {"int64_t": "i64", "int32_t": "i32", "uint32_t": "u32", "size_t": "size", "double": "f64"}
HANDLES = {"settings", "recurrence", "datevalue", "business_calendar"}


def camel(words):
    return words[0] + "".join(w.capitalize() for w in words[1:])


def js_name(c_name):
    return camel(c_name[len("rm_datelogic_"):].split("_"))


def camel_arg(name):
    parts = name.split("_")
    text = parts[0] + "".join(p.capitalize() for p in parts[1:])
    return text + "Name" if text in ("function", "default", "delete", "new") else text


def parse_param(text):
    """(is_const, base_type, pointer_depth, name)"""
    text = text.strip()
    const = text.startswith("const ")
    text = text.removeprefix("const ")
    m = re.fullmatch(r"([\w ]+?)\s*(\*+)?\s*(\w+)", text.replace("* *", "**"))
    if m is None:
        raise SystemExit(f"cannot read the parameter {text!r}")
    base, stars, name = m.group(1).strip(), m.group(2) or "", m.group(3)
    return const, base.replace("rm_datelogic_", ""), len(stars), name


def out_name(name):
    name = name.removeprefix("out_").removeprefix("out") or "value"
    return camel_arg(name)


def _out_pointer(c_name, params, i):
    const, base, depth, name = params[i]
    nxt = params[i + 1] if i + 1 < len(params) else None
    if base == "datetime" and nxt and nxt[3] == "capacity":
        return {"name": "dates", "kind": "o:datetimes"}, 3
    kind = {"int64_t": "i64", "int32_t": "i32", "uint32_t": "u32",
            "datetime": "datetime", "difference": "difference"}[base]
    if c_name == "rm_datelogic_calendar_days_in_all_months":
        kind = "u32x12"
    return {"name": out_name(name), "kind": "o:" + kind}, 1


def _pointer(c_name, params, i):
    const, base, depth, name = params[i]
    if base in HANDLES:
        return {"name": camel_arg(name), "kind": "handle", "handle": base}, 1
    if base in ("datetime", "difference") and const:
        return {"name": camel_arg(name), "kind": base}, 1
    return _out_pointer(c_name, params, i)


def _param(c_name, params, i):
    """Return (item, number of C parameters used)."""
    const, base, depth, name = params[i]
    if base == "uint8_t":  # text in (pointer, length) or buffer out (buffer, capacity, needed)
        if const:
            return {"name": camel_arg(name), "kind": "text"}, 2
        return {"name": "text", "kind": "o:text"}, 3
    if depth == 2:
        return {"name": "handle", "kind": "o:handle", "handle": base}, 1
    if depth == 0 and base in SCALARS:
        return {"name": camel_arg(name), "kind": SCALARS[base]}, 1
    if depth == 1 and base == "int64_t" and const:
        return {"name": camel_arg(name), "kind": "i64s"}, 2
    if depth == 1:
        return _pointer(c_name, params, i)
    raise SystemExit(f"{c_name}: cannot read parameter {params[i]}")


def signature(c_name, params):
    items, i = [], 0
    while i < len(params):
        item, used = _param(c_name, params, i)
        items.append(item)
        i += used
    return items


def read_header():
    text = HEADER.read_text(encoding="utf-8")
    funcs = []
    for m in re.finditer(r"int32_t (rm_datelogic_\w+)\(([^)]*)\);", text):
        c_name = m.group(1)
        params = [parse_param(p) for p in m.group(2).split(",")][:-1]  # the last one is the detail
        funcs.append({"name": js_name(c_name), "c": c_name, "params": signature(c_name, params)})
    names = [f["name"] for f in funcs]
    assert len(names) == len(set(names)), "two C functions give one JavaScript name"
    return funcs


TS_IN = {"i64": "number | bigint", "i32": "number | boolean", "u32": "number", "size": "number",
         "f64": "number", "text": "string", "i64s": "number[]", "datetime": "DateTimeInput",
         "difference": "Difference"}
TS_OUT = {"i64": "number", "i32": "number", "u32": "number", "datetime": "DateTime",
          "difference": "Difference", "text": "string", "u32x12": "number[]",
          "datetimes": "DateTime[]"}


def handle_type(name):
    return "".join(w.capitalize() for w in name.split("_")) + "Handle"


def ts_declaration(f):
    args = []
    for p in f["params"]:
        if p["kind"].startswith("o:"):
            continue
        type_ = handle_type(p["handle"]) if p["kind"] == "handle" else TS_IN[p["kind"]]
        if p["name"] in ("now", "today"):
            type_ += " | undefined"  # left out: the clock of the system
        args.append(f"{p['name']}: {type_}")
    outs = [p for p in f["params"] if p["kind"].startswith("o:")]
    if not outs:
        ret = "void"
    elif len(outs) == 1:
        o = outs[0]
        ret = handle_type(o["handle"]) if o["kind"] == "o:handle" else TS_OUT[o["kind"][2:]]
    else:
        ret = "{ " + ", ".join(f"{o['name']}: " + TS_OUT.get(o["kind"][2:], "number")
                               for o in outs) + " }"
    return f"export function {f['name']}({', '.join(args)}): {ret};"


DTS_HEAD = """// Types of @ricemath/datelogic. Written by tools/gen_wasm.py; do not edit.

/** A date-time as a plain object. `offsetSeconds` and `zoneIndex` are 0 for UTC. */
export interface DateTime {
  year: number; month: number; day: number; hour: number; minute: number; second: number;
  offsetSeconds: number; zoneIndex: number;
}
/** A date-time in: a plain object (the time fields can be left out), ISO text, or a `Date`. */
export type DateTimeInput = (Partial<DateTime> & { year: number }) | string | Date;
/** A difference between two dates. Fields that you leave out are 0. */
export interface Difference {
  years?: number; months?: number; weeks?: number; days?: number;
  hours?: number; minutes?: number; seconds?: number;
}
/** The error of every function when the library rejects the input. */
export class DatelogicError extends Error {
  /** The kind of the error, for example `"error"` or `"invalid-utf8"`. */
  readonly kind: string;
  /** The name of the argument that caused the error, or `null`. */
  readonly argument: string | null;
  /** The number of the reason that the library gave, or 0. */
  readonly reason: number;
}
/** A handle of the library. Call `free()` when you do not need it. */
export interface Handle { free(): void; }
export interface SettingsHandle extends Handle { readonly type: "settings"; }
export interface RecurrenceHandle extends Handle { readonly type: "recurrence"; }
export interface DatevalueHandle extends Handle { readonly type: "datevalue"; }
export interface BusinessCalendarHandle extends Handle { readonly type: "business_calendar"; }
/** Settings in the way of the language. */
export interface SettingsOptions {
  language?: string;
  dateOrder?: "month-first" | "day-first";
  holidays?: { date: string; name: string }[];
  workingDay?: { start: string; end: string };
}
/** Makes a settings handle from plain options. */
export function createSettings(options?: SettingsOptions): SettingsHandle;
/** Gives a plain date-time object from a JavaScript `Date` (UTC). */
export function fromDate(date: Date): DateTime;
/** Gives a JavaScript `Date` from a date-time (the offset is applied). */
export function toDate(value: DateTimeInput): Date;
/** Gives ISO text `YYYY-MM-DDTHH:MM:SS` (plus the offset) from a date-time. */
export function toIso(value: DateTimeInput): string;
/** Gives a date-time from ISO text. */
export function fromIso(text: string): DateTime;
/** The names of all functions that the package exports from the C library. */
export const functionNames: readonly string[];
"""


def render():
    funcs = read_header()
    js = ("// Signatures of the C library. Written by tools/gen_wasm.py; do not edit.\n"
          "export const signatures = " + json.dumps(funcs, indent=1) + ";\n")
    dts = DTS_HEAD + "\n".join(ts_declaration(f) for f in funcs) + "\n"
    funcs_js = ("// One export for each function of the C library. Written by tools/gen_wasm.py; do not edit.\n"
                "import { bind } from './runtime.js';\n"
                + "".join(f"export const {f['name']} = bind('{f['name']}');\n" for f in funcs))
    return js, dts, funcs_js


def main():
    js, dts, funcs_js = render()
    if "--check" in sys.argv:
        if (OUT_JS.read_text() != js or OUT_DTS.read_text() != dts
                or OUT_FUNCS.read_text() != funcs_js):
            sys.exit("wasm/js/signatures.js, functions.js or index.d.ts is not current: run tools/gen_wasm.py")
        return
    OUT_JS.write_text(js)
    OUT_DTS.write_text(dts)
    OUT_FUNCS.write_text(funcs_js)


if __name__ == "__main__":
    main()
