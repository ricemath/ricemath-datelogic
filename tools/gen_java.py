"""Write java/src/com/ricemath/datelogic/Datelogic.java and Specs.java and the function list of java/README.md.

Usage: gen_java.py [--check]
The input is the C header (through tools/gen_python.py, which reads it), the error list (src/error.rs)
and the table docs/language-surface.md. The binding has no date logic: each Java method only
converts its arguments, calls the C function of the same name and converts the result.
--check fails when a written file is not equal to the generated text.
"""

import pathlib
import re
import sys

import gen_python as gp

ROOT = gp.ROOT
PKG = ROOT / "java" / "src" / "com" / "ricemath" / "datelogic"
README = ROOT / "java" / "README.md"
KEYWORDS = {"new", "default", "int", "long", "char", "class", "this", "package", "do", "if", "for", "case"}
NUM_IN = {"int64_t": "long", "int32_t": "int", "uint32_t": "long", "size_t": "long", "double": "double"}
NUM_OUT = {"int64_t": ("long", "Long"), "int32_t": ("int", "Integer"), "size_t": ("long", "Long")}
HANDLE_TYPES = {"settings": "Settings", "recurrence": "Recurrence", "datevalue": "DateValue",
                "business_calendar": "BusinessCalendar"}
FREE_TYPES = {"settings_context_free": "Settings", "recurrence_recurrence_free": "Recurrence",
              "date_set_datevalue_free": "DateValue", "business_calendar_free": "BusinessCalendar"}


def camel(text):
    first, *rest = text.split("_")
    out = first + "".join(p.capitalize() for p in rest)
    return out + "_" if out in KEYWORDS else out


def pascal(text):
    return "".join(p.capitalize() for p in text.split("_"))


def in_type(kind, name, fname, params):
    if kind.startswith("num_in"):
        return NUM_IN[kind.split(":")[1]]
    if kind == "handle_in":
        return gp.handle_class(fname, name, params)
    return {"text_in": "String", "ints_in": "long[]", "dt_in": "DateTime", "diff_in": "Difference"}[kind]


def out_type(kind, name):
    """(Java type, boxed type) of one output."""
    if kind.startswith("num_out"):
        c = kind.split(":")[1]
        return ("long[]", "long[]") if c == "uint32_t" else NUM_OUT[c]
    if kind == "handle_out":
        return HANDLE_TYPES[name], HANDLE_TYPES[name]
    return {"bool_out": ("boolean", "Boolean"), "dt_out": ("DateTime", "DateTime"),
            "diff_out": ("Difference", "Difference"), "text_out": ("String", "String"),
            "dt_list_out": ("List<DateTime>", "List<DateTime>")}[kind]


def field(name):
    return "value" if name == "out" else camel(name[4:] if name.startswith("out_") else name)


def method(fname, raw, spec, params):
    ins = [(k, n) for k, n, _ in spec if k.endswith("_in") or k.startswith("num_in")]
    outs = [(k, n) for k, n, _ in spec if not (k.endswith("_in") or k.startswith("num_in"))]
    mname = camel(fname)
    if fname in FREE_TYPES:
        t = FREE_TYPES[fname]
        return (f"    /**\n     * Frees the handle (the C function {{@code rm_datelogic_{fname}}}). A second call does nothing.\n"
                f"     *\n     * @param handle the handle to free\n     */\n"
                f"    public static void {mname}({t} handle) {{\n        handle.close();\n    }}\n"), []
    sig_args = [f"{in_type(k, n, fname, params)} {camel(n)}" for k, n in ins]
    call_args = [camel(n) for k, n in ins]
    doc_args = [f"     * @param {camel(n)} the C argument {{@code {n}}}" for k, n in ins]
    records = []
    if not outs:
        ret, cast, doc_ret = "void", None, None
    elif len(outs) == 1:
        ret = out_type(*outs[0])[0]
        box = out_type(*outs[0])[1]
        cast, doc_ret = f"({box}) r[0]", f"the output {{@code {outs[0][1]}}}"
        if box.startswith("List"):
            cast = "Native.dateTimes(r[0])"
    else:
        ret = pascal(fname) + "Result"
        comps = [f"{out_type(k, n)[0]} {field(n)}" for k, n in outs]
        docs = "\n".join(f"     * @param {field(n)} the C output {{@code {n}}}" for k, n in outs)
        records.append(f"    /**\n     * The results of {{@link #{mname}}}.\n     *\n{docs}\n     */\n"
                       f"    public record {ret}({', '.join(comps)}) {{}}\n")
        args = ", ".join(f"({out_type(k, n)[1]}) r[{i}]" for i, (k, n) in enumerate(outs))
        cast, doc_ret = f"new {ret}({args})", "the outputs of the C function"
    def body(args):
        text = f'        final Object[] r = Native.call("{fname}"' + "".join(f", {a}" for a in args) + ");\n"
        return text + (f"        return {cast};\n" if cast else "")
    head = f"    /**\n     * Calls the C function {{@code rm_datelogic_{fname}}}.\n     *\n"
    tail = ("     * @return " + doc_ret + "\n" if cast else "") + "     */\n"
    out = head + "\n".join(doc_args) + ("\n" if doc_args else "") + tail
    out += f"    public static {ret} {mname}({', '.join(sig_args)}) {{\n{body(call_args)}    }}\n"
    clocks = [n for k, n in ins if k == "dt_in" and n in ("now", "today")]
    if clocks:
        keep = [(a, c) for a, c, (k, n) in zip(sig_args, call_args, ins) if n not in clocks]
        full = [("Native.clock()" if n in clocks else camel(n)) for k, n in ins]
        d2 = [f"     * @param {camel(n)} the C argument {{@code {n}}}" for k, n in ins if n not in clocks]
        out += ("\n" + head.replace("Calls the C function", "Calls the C function").rstrip("\n")
                + "\n     * The present time is the clock of the system (UTC, whole seconds).\n     *\n"
                + "\n".join(d2) + ("\n" if d2 else "") + tail)
        out += (f"    public static {ret} {mname}({', '.join(a for a, _ in keep)}) {{\n"
                f"        {'return ' if cast else ''}{mname}({', '.join(full)});\n    }}\n")
    return out, records


def specs_text(funcs):
    lines = []
    for fname, raw, spec, params in funcs:
        kinds = ";".join(("u32x12_out" if k == "num_out:uint32_t" else k) + ":" + n for k, n, _ in spec)
        lines.append(f"{fname}|{kinds}|{','.join(raw)}")
    reasons = ",".join(gp.error_codes())
    body = "\n".join("            " + line for line in lines)
    return ("package com.ricemath.datelogic;\n\n"
            "/** The calls of the C library, one line each: name, kind and name of each argument, C argument names. "
            "Written by tools/gen_java.py; do not edit. */\n"
            "final class Specs {\n"
            "    private Specs() {}\n\n"
            "    /** The lines: {@code name|kind:name;kind:name|c-argument,c-argument}. */\n"
            f'    static final String TABLE = """\n{body}\n            """;\n\n'
            "    /** The error codes of the library, in the order of its numbers. */\n"
            f'    static final String REASONS = "{reasons}";\n}}\n')


def datelogic_text(funcs):
    methods, records = [], []
    for fname, raw, spec, params in funcs:
        text, recs = method(fname, raw, spec, params)
        methods.append(text)
        records += recs
    return ("package com.ricemath.datelogic;\n\nimport java.util.List;\n\n"
            "/** One static method for each function of the C library. Written by tools/gen_java.py; do not edit. */\n"
            "public final class Datelogic {\n    private Datelogic() {}\n\n"
            + "\n".join(records) + "\n" + "\n".join(methods) + "}\n"), funcs


def readme_lines(funcs):
    out = []
    for fname, raw, spec, params in funcs:
        text, _ = method(fname, raw, spec, params)
        for line in text.splitlines():
            m = re.match(r"    public (?:static )?(.+?) (\w+)\((.*)\) \{$", line)
            if m:
                out.append(f"- `{m.group(2)}({m.group(3)})`: result `{m.group(1)}`")
    return out


def main():
    check = "--check" in sys.argv
    funcs = gp.build()
    code, _ = datelogic_text(funcs)
    files = {PKG / "Datelogic.java": code, PKG / "Specs.java": specs_text(funcs)}
    readme = README.read_text(encoding="utf-8") if README.exists() else ""
    new_readme = readme
    if gp.MARK[0] in readme:
        unavailable = gp.readme_unavailable()
        new_readme = gp.splice(gp.splice(readme, gp.MARK, readme_lines(funcs)), gp.MARK2, unavailable)
    if check:
        bad = any(not p.exists() or p.read_text(encoding="utf-8") != t for p, t in files.items())
        if bad or new_readme != readme:
            print("gen_java: java/ is not equal to the generated text; run tools/gen_java.py")
            return 1
        print(f"gen_java: {len(funcs)} functions, files are current")
        return 0
    PKG.mkdir(parents=True, exist_ok=True)
    for p, t in files.items():
        p.write_text(t, encoding="utf-8")
    if new_readme != readme:
        README.write_text(new_readme, encoding="utf-8")
    print(f"gen_java: {len(funcs)} functions")
    return 0


if __name__ == "__main__":
    sys.exit(main())
