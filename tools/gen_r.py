"""Write the R binding of the C library: r/src/wrappers_gen.c, r/R/functions_gen.R, r/NAMESPACE,
r/man/ricemathdatelogic-functions.Rd and the function lists of r/README.md.

Usage: gen_r.py [--check]
The input is the C header, the error list (src/error.rs) and the table docs/language-surface.md. The
classification of the C arguments is the one of tools/gen_python.py. The binding has no date logic:
each R function converts its arguments, calls the C function of the same name and converts the result.
--check fails when a written file is not equal to the generated text.
"""
import importlib.util
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
spec_ = importlib.util.spec_from_file_location("gen_python", ROOT / "tools" / "gen_python.py")
gp = importlib.util.module_from_spec(spec_)
sys.modules["gen_python"] = gp
spec_.loader.exec_module(gp)

R = ROOT / "r"
HANDLE_FREE = {
    "settings": "settings_context_free",
    "recurrence": "recurrence_recurrence_free",
    "datevalue": "date_set_datevalue_free",
    "business_calendar": "business_calendar_free",
}
RESERVED = {"function": "function_name", "if": "if_", "else": "else_", "for": "for_", "while": "while_",
            "repeat": "repeat_", "next": "next_", "break": "break_", "in": "in_"}
BITS = {"int64_t": 64, "int32_t": 32, "uint32_t": 33, "size_t": 65}


def walk(params):
    """[(kind, name, first_index, count)] for the C arguments, without the detail argument."""
    raw = [p.rsplit(" ", 1)[1].lstrip("*") for p in params]
    out, i = [], 0
    while i < len(params):
        nxt = params[i + 1] if i + 1 < len(params) else ""
        nxt_name = raw[i + 1] if i + 1 < len(params) else ""
        fname = ""
        entry = gp.classify_pair(params[i], raw[i], nxt, nxt_name)
        if entry is None:
            entry = gp.classify_single(fname, params[i], raw[i])
        if entry is None:
            i += 1
            continue
        out.append((entry[0], entry[1], i, entry[2]))
        i += entry[2]
    return raw, out


def ctype_of(param):
    return param.replace("const ", "").split(" ")[0]


def bool_fix(kind, fname, name, param):
    """gen_python marks bool outputs by function name; classify_single needs the function name."""
    return kind


def emit_c(fname, params):
    raw = [p.rsplit(" ", 1)[1].lstrip("*") for p in params]
    # classification with the real function name, so that bool outputs are found as in Python
    spec = []
    i = 0
    while i < len(params):
        nxt = params[i + 1] if i + 1 < len(params) else ""
        nxt_name = raw[i + 1] if i + 1 < len(params) else ""
        entry = gp.classify_pair(params[i], raw[i], nxt, nxt_name) or gp.classify_single(fname, params[i], raw[i])
        if entry is None:
            i += 1
            continue
        spec.append((entry[0], entry[1], i, entry[2]))
        i += entry[2]
    names = [r[:-7] if r.endswith("_length") else r for r in raw]
    ins = [s for s in spec if s[0].endswith("_in") or s[0].startswith("num_in")]
    outs = [s for s in spec if s not in ins]
    lines = [f"static const char *const N_{fname}[] = {{" + ", ".join(f'"{n}"' for n in names) + "};"]
    sig = ", ".join(f"SEXP a{k}" for k in range(len(ins))) or "void"
    lines.append(f"static SEXP w_{fname}({sig}) {{")
    lines.append(f'    rm_ctx cx = {{"{fname}", N_{fname}, {len(names)}, R_NilValue}};')
    lines.append("    rm_datelogic_detail d = {0, -1, 0};")
    if fname.endswith("_free"):
        t = next(k for k, v in HANDLE_FREE.items() if v == fname)
        lines += [
            "    void *h;",
            f'    if (TYPEOF(a0) == EXTPTRSXP && R_ExternalPtrAddr(a0) == NULL) return R_NilValue;',
            f'    if (rm_handle(&cx, a0, 0, "{t}", &h)) return cx.err;',
            f"    int32_t st = rm_datelogic_{fname}(h, &d);",
            "    R_ClearExternalPtr(a0);",
            "    if (st != 0) return rm_status(&cx, st, &d);",
            "    return R_NilValue;",
            "}",
        ]
        return "\n".join(lines) + "\n", len(ins), fname, names
    call, k = [], 0
    for kind, name, idx, _ in ins:
        v = f"v{idx}"
        if kind == "text_in":
            lines.append(f"    const uint8_t *{v}; size_t {v}n;")
            lines.append(f"    if (rm_text(&cx, a{k}, {idx}, &{v}, &{v}n)) return cx.err;")
            call += [v, f"{v}n"]
        elif kind == "ints_in":
            lines.append(f"    const int64_t *{v}; size_t {v}n;")
            lines.append(f"    if (rm_ints(&cx, a{k}, {idx}, &{v}, &{v}n)) return cx.err;")
            call += [v, f"{v}n"]
        elif kind == "dt_in":
            lines.append(f"    rm_datelogic_datetime {v};")
            lines.append(f"    if (rm_dt(&cx, a{k}, {idx}, &{v})) return cx.err;")
            call.append(f"&{v}")
        elif kind == "diff_in":
            lines.append(f"    rm_datelogic_difference {v};")
            lines.append(f"    if (rm_diff(&cx, a{k}, {idx}, &{v})) return cx.err;")
            call.append(f"&{v}")
        elif kind == "handle_in":
            ptype = re.match(r"(?:const )?rm_datelogic_(\w+) \*", params[idx]).group(1)
            lines.append(f"    void *{v};")
            lines.append(f'    if (rm_handle(&cx, a{k}, {idx}, "{ptype}", &{v})) return cx.err;')
            call.append(v)
        else:
            ct = kind.split(":")[1]
            if ct == "double":
                lines.append(f"    double {v};")
                lines.append(f"    if (rm_dbl(&cx, a{k}, {idx}, &{v})) return cx.err;")
            else:
                lines.append(f"    int64_t {v}i; {ct} {v};")
                lines.append(f"    if (rm_num(&cx, a{k}, {idx}, {BITS[ct]}, &{v}i)) return cx.err;")
                lines.append(f"    {v} = ({ct}){v}i;")
            call.append(v)
        k += 1
    results = []
    retry = None
    for kind, name, idx, width in outs:
        o = f"o{idx}"
        if kind == "text_out":
            lines.append(f"    size_t cap = 256, needed = 0; uint8_t *{o} = (uint8_t *)R_alloc(cap, 1);")
            call += [o, "cap", "&needed"]
            retry = (o, "uint8_t", 1)
            results.append(f"rm_out_text({o}, needed)")
        elif kind == "dt_list_out":
            lines.append(
                f"    size_t cap = 256, needed = 0; rm_datelogic_datetime *{o} = "
                "(rm_datelogic_datetime *)R_alloc(cap, sizeof(rm_datelogic_datetime));"
            )
            call += [o, "cap", "&needed"]
            retry = (o, "rm_datelogic_datetime", "sizeof(rm_datelogic_datetime)")
            results.append(f"rm_out_dts({o}, needed)")
        elif kind == "dt_out":
            lines.append(f"    rm_datelogic_datetime {o};")
            call.append(f"&{o}")
            results.append(f"rm_out_dt(&{o})")
        elif kind == "diff_out":
            lines.append(f"    rm_datelogic_difference {o};")
            call.append(f"&{o}")
            results.append(f"rm_out_diff(&{o})")
        elif kind == "handle_out":
            ptype = re.match(r"rm_datelogic_(\w+) \* \*", params[idx]).group(1)
            lines.append(f"    void *{o};")
            call.append(f"(rm_datelogic_{ptype} **)&{o}")
            results.append(f'rm_out_handle({o}, "{ptype}", fin_{ptype})')
        elif fname == "calendar_days_in_all_months":
            lines.append(f"    uint32_t {o}[12];")
            call.append(o)
            results.append(f"rm_out_uints({o}, 12)")
        else:
            ct = ctype_of(params[idx])
            lines.append(f"    {ct} {o};")
            call.append(f"&{o}")
            if kind == "bool_out":
                results.append(f"ScalarLogical({o} != 0)")
            elif ct == "double":
                results.append(f"rm_out_dbl({o})")
            else:
                results.append(f"rm_out_num((int64_t){o})")
    call.append("&d")
    cfun = f"rm_datelogic_{fname}({', '.join(call)})"
    lines.append(f"    int32_t st = {cfun};")
    if retry:
        o, ct, size = retry
        lines.append(f"    if (st == RM_DATELOGIC_BUFFER_TOO_SMALL && needed) {{")
        lines.append(f"        cap = needed; {o} = ({ct} *)R_alloc(cap, {size}); needed = 0; d.argument = -1;")
        lines.append(f"        st = {cfun};")
        lines.append("    }")
    lines.append("    if (st != 0) return rm_status(&cx, st, &d);")
    if not results:
        lines.append("    return R_NilValue;")
    elif len(results) == 1:
        lines.append(f"    return {results[0]};")
    else:
        lines.append(f"    SEXP res = PROTECT(allocVector(VECSXP, {len(results)}));")
        for n, r in enumerate(results):
            lines.append(f"    SET_VECTOR_ELT(res, {n}, {r});")
        lines += ["    UNPROTECT(1);", "    return res;"]
    lines.append("}")
    return "\n".join(lines) + "\n", len(ins), fname, names


def r_signature(fname, params):
    """[(r_name, kind, default)] for the R arguments of a C function."""
    raw, spec = gp.classify(fname, params)
    out = []
    for kind, name, _ in spec:
        if kind.endswith("_in") or kind.startswith("num_in"):
            out.append((RESERVED.get(name, name), kind, "NULL" if kind == "dt_in" and name in ("now", "today") else None))
    return out


def emit_r(fname, params):
    args = r_signature(fname, params)
    sig = ", ".join(a if d is None else f"{a} = {d}" for a, _, d in args)
    vals = []
    for a, kind, d in args:
        vals.append(f".rm_clock({a})" if d else a)
    fixed = ", ".join("TRUE" if k == "ints_in" else "FALSE" for _, k, _ in args)
    if fname.endswith("_free"):
        return f"{fname} <- function({sig}) {{\n  invisible(.rm_check(.Call(C_{fname}, {', '.join(vals)})))\n}}\n", sig
    body = f".rm_vec(C_{fname}, list({', '.join(vals)}), c({fixed}))" if args else f".rm_check(.Call(C_{fname}))"
    return f"{fname} <- function({sig}) {{\n  {body}\n}}\n", sig


def reasons():
    return gp.error_codes()


def generate():
    funcs = [(c[len("rm_datelogic_"):], params) for c, params in gp.prototypes()]
    c = ['/* Written by tools/gen_r.py; do not edit. The wrappers of the C functions for R. */',
         '#include <R_ext/Rdynload.h>', '#include "rm.h"', ""]
    for t, free in HANDLE_FREE.items():
        c += [f"static void fin_{t}(SEXP p) {{", "    void *h = R_ExternalPtrAddr(p);", "    rm_datelogic_detail d = {0, -1, 0};",
              f"    if (h != NULL) {{ (void)rm_datelogic_{free}(h, &d); R_ClearExternalPtr(p); }}", "}", ""]
    reg = []
    rs = ['# Written by tools/gen_r.py; do not edit. One R function for each function of the C library.', ""]
    sigs = []
    for fname, params in funcs:
        text, n, _, _ = emit_c(fname, params)
        c.append(text)
        reg.append(f'    {{"{fname}", (DL_FUNC)&w_{fname}, {n}}},')
        rtext, sig = emit_r(fname, params)
        rs.append(rtext)
        sigs.append((fname, sig))
    c += ["static const R_CallMethodDef CALLS[] = {", *reg, "    {NULL, NULL, 0}", "};", "",
          "void R_init_ricemathdatelogic(DllInfo *dll) {", "    R_registerRoutines(dll, NULL, CALLS, NULL, NULL);",
          "    R_useDynamicSymbols(dll, FALSE);", "}", ""]
    rs.append(".rm_reasons <- c(" + ", ".join(f'"{r}"' for r in reasons()) + ")")
    names = sorted(f for f, _ in funcs)
    ns = ["# Written by tools/gen_r.py; do not edit.", "useDynLib(ricemathdatelogic, .registration = TRUE, .fixes = \"C_\")"]
    ns += [f"export({n})" for n in names + ["settings", "datetime", "difference"]]
    ns += ["S3method(print, ricemath_datetime)", "S3method(print, ricemath_difference)"]
    rd = ["% Written by tools/gen_r.py; do not edit.", "\\name{ricemathdatelogic-functions}",
          "\\title{The functions of ricemathdatelogic}"]
    rd += [f"\\alias{{{n}}}" for n in names] + ["\\alias{ricemathdatelogic-functions}"]
    rd += ["\\description{Each function calls the C function of the same name with the prefix \\code{rm_datelogic_}.",
           "See the page r/README.md of the package for the inputs and results.}", "\\usage{"]
    rd += [f"{f}({sig})" for f, sig in sigs] + ["}", "\\value{The result of the C function; an error is a condition of class \\code{ricemath_datelogic_error}.}"]
    return "\n".join(c), "\n".join(rs) + "\n", "\n".join(ns) + "\n", "\n".join(rd) + "\n", sigs


def surface_rows():
    rows = []
    for line in (ROOT / "docs" / "language-surface.md").read_text(encoding="utf-8").splitlines():
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if not line.startswith("|") or not cells[0].startswith("`"):
            continue
        rows.append((cells[0].strip("`"), cells[1].strip("`") if len(cells) >= 5 else None, cells[1] if len(cells) < 5 else ""))
    return rows


MARK = ("<!-- functions:start -->", "<!-- functions:end -->")
MARK2 = ("<!-- unavailable:start -->", "<!-- unavailable:end -->")


def splice(text, marks, lines):
    a, b = marks
    head, rest = text.split(a)
    _, tail = rest.split(b)
    return head + a + "\n" + "\n".join(lines) + "\n" + b + tail


def main():
    check = "--check" in sys.argv
    c, rs, ns, rd, sigs = generate()
    readme_p = R / "README.md"
    readme = readme_p.read_text(encoding="utf-8") if readme_p.exists() else ""
    new = readme
    if MARK[0] in readme:
        new = splice(new, MARK, [f"- `{f}({s})`" for f, s in sigs])
        new = splice(new, MARK2, [f"- `{p}`: {t}" for p, cn, t in surface_rows() if cn is None])
    files = {R / "src" / "wrappers_gen.c": c + "\n", R / "R" / "functions_gen.R": rs, R / "NAMESPACE": ns,
             R / "man" / "ricemathdatelogic-functions.Rd": rd}
    if check:
        bad = [str(p) for p, t in files.items() if not p.exists() or p.read_text(encoding="utf-8") != t]
        if new != readme:
            bad.append(str(readme_p))
        if bad:
            print("gen_r: not equal to the generated text; run tools/gen_r.py:", *bad)
            return 1
        print(f"gen_r: {len(sigs)} functions, files are current")
        return 0
    for p, t in files.items():
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(t, encoding="utf-8")
    if new != readme:
        readme_p.write_text(new, encoding="utf-8")
    print(f"gen_r: {len(sigs)} functions")
    return 0


if __name__ == "__main__":
    sys.exit(main())
