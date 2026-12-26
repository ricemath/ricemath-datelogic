#!/usr/bin/env python3
"""Write the generated files of excel-xll/ from the C header and docs/language-surface.md.

Usage: gen_xll.py [--check]
Files: excel-xll/src/udf_list.h (the one list of functions), excel-xll/src/udf_gen.c (the calls of
the C library), excel-xll/src/udf_export.c (the exports for Excel) and the function section of
excel-xll/README.md (between the two marker lines). A function of the page is in the add-in when
the page says `yes` and each argument and the result are a whole number, a number, text, a date
or a truth value. The binding has no date logic of its own: each function calls the C library.
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_datelogic.h"
PAGE = ROOT / "docs/language-surface.md"
README = ROOT / "excel-xll/README.md"
BEGIN, END = "<!-- functions:begin -->", "<!-- functions:end -->"
PREFIX = "rm_datelogic_"
SCALARS = ("int64_t", "int32_t", "uint32_t", "double")


def declarations():
    out = {}
    for m in re.finditer(r"^int32_t (rm_datelogic_\w+)\((.*)\);$", HEADER.read_text(), re.M):
        out[m.group(1)] = [p.strip() for p in m.group(2).split(",")]
    return out


def rows():
    result = []
    for line in PAGE.read_text().splitlines():
        if line.startswith("| `"):
            cells = [c.strip() for c in line.strip().strip("|").split("|")]
            result.append(cells)
    return result


def classify(name, params):
    """(args, out, reason): args are (kind, cname); out is 'num', 'bool', 'date', 'text' or 'ok'."""
    args, out, i = [], None, 0
    names = []
    while i < len(params):
        p = params[i]
        pname = p.split()[-1].lstrip("*")
        names.append(pname)
        if p.startswith("const uint8_t *") and i + 1 < len(params) and params[i + 1].startswith("size_t"):
            args.append(("text", pname))
            names.append(params[i + 1].split()[-1])
            i += 2
            continue
        if p.startswith("uint8_t *buffer") and params[i + 1].startswith("size_t capacity"):
            out = "text"
            names.append("capacity")
            names.append("needed")
            i += 3
            continue
        if p.startswith("const rm_datelogic_datetime *"):
            args.append(("date", pname))
        elif p.startswith("rm_datelogic_datetime *out"):
            out = "date"
        elif p.startswith("rm_datelogic_detail"):
            pass
        elif p in ("int32_t *out", "int64_t *out"):
            out = "bool" if "_is_" in name or name.endswith("_is_empty") else "num"
        elif p.split()[0] in SCALARS and "*" not in p:
            args.append(("num", pname))
        else:
            return None, None, "needs a handle, a list, a table or more than one result, which a sheet cell cannot hold"
        i += 1
    if "days_in_all_months" in name:
        return None, None, "gives a list of 12 numbers, which one cell cannot hold"
    return (args, out or "ok", names), None, None


def build():
    decl = declarations()
    supported, other = {}, {}
    seen = set()
    for cells in rows():
        rust, cname = cells[0], cells[1].strip("`")
        if not cname.startswith(PREFIX):
            other.setdefault(("rust", cells[1]), []).append(rust)
            continue
        if cname in seen:
            continue
        seen.add(cname)
        flag = cells[4]
        if not flag.startswith("yes"):
            other.setdefault(("page", flag), []).append(cname)
            continue
        got, _, reason = classify(cname[len(PREFIX):], decl[cname])
        if got is None:
            other.setdefault(("shape", reason), []).append(cname)
        else:
            supported[cname[len(PREFIX):]] = (got, decl[cname])
    supported["last_error"] = (([], "text", []), [])
    return supported, other


def c_arg_call(params, args):
    """The argument list of the C call."""
    call, ai = [], 0
    k = 0
    for p in params:
        if p.startswith("size_t") and "_length" in p:
            continue
        if p.startswith("const uint8_t *"):
            call.append(f"(const uint8_t *){p.split('*')[-1]}")
            call.append(f"strlen({p.split('*')[-1]})")
        elif p.startswith("const rm_datelogic_datetime *"):
            call.append(f"&{p.split('*')[-1]}")
        elif p.startswith("uint8_t *buffer"):
            call += ["buf", "sizeof buf", "&needed"]
        elif p.startswith("size_t"):
            continue
        elif p.startswith("rm_datelogic_datetime *out"):
            call.append("&dt_out")
        elif p.startswith("rm_datelogic_detail"):
            call.append("&detail")
        elif "*out" in p:
            call.append("&res")
        else:
            nm = p.split()[-1]
            call.append(f"({p.split()[0]}){nm}")
        k += 1
    return call


def gen_c(supported):
    lines = ["/* Written by tools/gen_xll.py; do not edit. */", '#include "xlcore.h"', "#include <string.h>", ""]
    table = []
    for name, ((args, out, names), params) in supported.items():
        if name == "last_error":
            table.append(name)
            continue
        lines.append(f"static const char *const N_{name}[] = {{{', '.join(chr(34) + n + chr(34) for n in names)}}};")
        lines.append(f"static void f_{name}(const xv *a, int n, xv *o) {{")
        decl = []
        for _, pname in args:
            pass
        for idx, (kind, pname) in enumerate(args):
            ctype = {"num": "double", "text": "const char *", "date": "rm_datelogic_datetime"}[kind]
            decl.append(f"    {ctype} {pname}{' = 0' if kind != 'date' else ''};")
        lines += decl
        lines.append("    rm_datelogic_detail detail = {0, -1, 0};")
        if out == "text":
            lines.append("    uint8_t buf[4096];\n    size_t needed = 0;")
        if out in ("num", "bool"):
            lines.append("    int64_t res = 0;" if "int64_t *out" in " ".join(params) else "    int32_t res = 0;")
        if out == "date":
            lines.append("    rm_datelogic_datetime dt_out;")
        for idx, (kind, pname) in enumerate(args):
            fn = {"num": "xll_arg_num", "text": "xll_arg_text", "date": "xll_arg_date"}[kind]
            opt = "1" if pname in ("today", "now") else "0"
            if kind == "date":
                lines.append(f'    if ({fn}(a, n, {idx}, "{pname}", &{pname}, {opt}, o)) return;')
            else:
                lines.append(f'    if ({fn}(a, n, {idx}, "{pname}", &{pname}, o)) return;')
        call = ", ".join(c_arg_call(params, args))
        lines.append(f"    if (rm_datelogic_{name}({call}) != RM_DATELOGIC_OK) {{")
        lines.append(f"        xll_fail(o, &detail, N_{name}, {len(names)});")
        lines.append("        return;\n    }")
        setter = {
            "num": "xll_set_num(o, (double)res);",
            "bool": "xll_set_bool(o, (int)res);",
            "date": "xll_set_date(o, &dt_out);",
            "text": "xll_set_text(o, (const char *)buf, needed);",
            "ok": "xll_set_bool(o, 1);",
        }[out]
        lines.append(f"    {setter}\n}}\n")
        table.append(name)
    lines.append("void xll_last_error_run(const xv *a, int n, xv *o);")
    lines.append("const xll_udf xll_table[] = {")
    for name in table:
        fn = "xll_last_error_run" if name == "last_error" else f"f_{name}"
        lines.append(f'    {{"{name}", {fn}}},')
    lines.append("};")
    lines.append(f"const int xll_table_length = {len(table)};")
    return "\n".join(lines) + "\n"


def gen_list(supported):
    out = ["/* The list of functions of the add-in. Written by tools/gen_xll.py; do not edit. */",
           "/* UDF(id, argument count, required arguments, argument names, help) */"]
    for name, ((args, o, _), params) in supported.items():
        req = sum(1 for _, p in args if p not in ("today", "now"))
        names = ",".join(p for _, p in args)
        res = {"num": "a number", "bool": "TRUE or FALSE", "date": "an Excel date number",
               "text": "text", "ok": "TRUE"}[o]
        out.append(f'UDF({name}, {len(args)}, {req}, "{names}", "Library function {name}. Result: {res}.")')
    return "\n".join(out) + "\n"


def gen_export(supported):
    lines = ["/* Exports for Excel. Written by tools/gen_xll.py; do not edit. */", '#include "xll.h"', ""]
    for name, ((args, _, _), _) in supported.items():
        n = len(args)
        sig = ", ".join(f"LPXLOPER12 a{i}" for i in range(n)) or "void"
        arr = ", ".join(f"a{i}" for i in range(n))
        lines.append(f"XLL_EXPORT LPXLOPER12 XLL_CALL dl_{name}({sig}) {{")
        lines.append(f"    LPXLOPER12 v[{max(n, 1)}] = {{{arr or 'NULL'}}};")
        lines.append(f'    return xll_run("{name}", {n}, v);\n}}\n')
    return "\n".join(lines)


def gen_readme_section(supported, other):
    out = [BEGIN, ""]
    out.append("### Functions in the add-in\n")
    out.append("Each name is `DATELOGIC.` and the C name in capital letters, without `rm_datelogic_`. "
               "A date is an Excel date number. A text argument is a text cell.\n")
    out.append("| Function | Inputs | Result |\n| --- | --- | --- |")
    for name, ((args, o, _), params) in supported.items():
        kinds = {"num": "number", "text": "text", "date": "date"}
        ins = ", ".join(f"`{p}` ({kinds[k]}{', optional' if p in ('today', 'now') else ''})" for k, p in args) or "none"
        res = {"num": "number", "bool": "TRUE or FALSE", "date": "date number", "text": "text", "ok": "TRUE"}[o]
        out.append(f"| `DATELOGIC.{name.upper()}` (`rm_datelogic_{name}`) | {ins} | {res} |")
    out.append("")
    out.append("### Functions that the add-in does not have, with the reason\n")
    for (kind, reason), items in other.items():
        why = reason.removeprefix("no: ").strip()
        names = ", ".join(f"`{i}`" if kind != "rust" else f"`{i}`" for i in items)
        if kind == "rust":
            out.append(f"- Rust only ({why}): {names}.")
        else:
            out.append(f"- Reason: {why}. Functions: {names}.")
    out += ["", END]
    return "\n".join(out)


def main():
    supported, other = build()
    files = {
        ROOT / "excel-xll/src/udf_list.h": gen_list(supported),
        ROOT / "excel-xll/src/udf_gen.c": gen_c(supported),
        ROOT / "excel-xll/src/udf_export.c": gen_export(supported),
    }
    text = README.read_text() if README.exists() else f"{BEGIN}\n{END}\n"
    section = gen_readme_section(supported, other)
    files[README] = re.sub(re.escape(BEGIN) + ".*" + re.escape(END), lambda _: section, text, flags=re.S)
    bad = 0
    for path, content in files.items():
        if "--check" in sys.argv:
            if not path.exists() or path.read_text() != content:
                print(f"gen_xll: {path.relative_to(ROOT)} is not current; run tools/gen_xll.py", file=sys.stderr)
                bad = 1
        else:
            path.write_text(content)
    print(f"gen_xll: {len(supported)} functions in the add-in, {sum(len(v) for v in other.values())} named with a reason")
    return bad


sys.exit(main())
