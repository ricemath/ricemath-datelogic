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


def _load(name):
    found = importlib.util.spec_from_file_location(name, ROOT / "tools" / f"{name}.py")
    assert found is not None and found.loader is not None
    mod = importlib.util.module_from_spec(found)
    sys.modules[name] = mod
    found.loader.exec_module(mod)
    return mod


gp = _load("gen_python")
splice = gp.splice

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


def ctype_of(param):
    return param.replace("const ", "").split(" ")[0]


def classify_all(fname, params, raw):
    """[(kind, name, first_index, count)] for the C arguments, with the real function name."""
    spec, i = [], 0
    while i < len(params):
        nxt = params[i + 1] if i + 1 < len(params) else ""
        nxt_name = raw[i + 1] if i + 1 < len(params) else ""
        entry = gp.classify_pair(params[i], raw[i], nxt, nxt_name) or gp.classify_single(fname, params[i], raw[i])
        if entry is None:
            i += 1
            continue
        spec.append((entry[0], entry[1], i, entry[2]))
        i += entry[2]
    return spec


def free_c(fname, lines):
    t = next(k for k, v in HANDLE_FREE.items() if v == fname)
    return lines + [
        "    void *h;",
        "    if (TYPEOF(a0) == EXTPTRSXP && R_ExternalPtrAddr(a0) == NULL) return R_NilValue;",
        f'    if (rm_handle(&cx, a0, 0, "{t}", &h)) return cx.err;',
        f"    int32_t st = rm_datelogic_{fname}(h, &d);",
        "    R_ClearExternalPtr(a0);",
        "    if (st != 0) return rm_status(&cx, st, &d);",
        "    return R_NilValue;",
        "}",
    ]


def in_c(kind, k, idx, params):
    """(lines, call arguments) of one input argument."""
    v = f"v{idx}"
    if kind in ("text_in", "ints_in"):
        what = ("const uint8_t", "rm_text") if kind == "text_in" else ("const int64_t", "rm_ints")
        return ([f"    {what[0]} *{v}; size_t {v}n;",
                 f"    if ({what[1]}(&cx, a{k}, {idx}, &{v}, &{v}n)) return cx.err;"], [v, f"{v}n"])
    if kind in ("dt_in", "diff_in"):
        t, f = ("datetime", "rm_dt") if kind == "dt_in" else ("difference", "rm_diff")
        return ([f"    rm_datelogic_{t} {v};", f"    if ({f}(&cx, a{k}, {idx}, &{v})) return cx.err;"], [f"&{v}"])
    if kind == "handle_in":
        ptype = re.match(r"(?:const )?rm_datelogic_(\w+) \*", params[idx]).group(1)
        return ([f"    void *{v};", f'    if (rm_handle(&cx, a{k}, {idx}, "{ptype}", &{v})) return cx.err;'], [v])
    ct = kind.split(":")[1]
    if ct == "double":
        return ([f"    double {v};", f"    if (rm_dbl(&cx, a{k}, {idx}, &{v})) return cx.err;"], [v])
    return ([f"    int64_t {v}i; {ct} {v};", f"    if (rm_num(&cx, a{k}, {idx}, {BITS[ct]}, &{v}i)) return cx.err;",
             f"    {v} = ({ct}){v}i;"], [v])


def buffer_out(o, kind):
    """(lines, call, retry, result) of a text or datetime list output."""
    if kind == "text_out":
        return ([f"    size_t cap = 256, needed = 0; uint8_t *{o} = (uint8_t *)R_alloc(cap, 1);"],
                [o, "cap", "&needed"], (o, "uint8_t", 1), f"rm_out_text({o}, needed)")
    return ([(f"    size_t cap = 256, needed = 0; rm_datelogic_datetime *{o} = "
             "(rm_datelogic_datetime *)R_alloc(cap, sizeof(rm_datelogic_datetime));")],
            [o, "cap", "&needed"], (o, "rm_datelogic_datetime", "sizeof(rm_datelogic_datetime)"),
            f"rm_out_dts({o}, needed)")


def plain_out(fname, kind, idx, param):
    """(lines, call arguments, result) of an output that needs no buffer."""
    o = f"o{idx}"
    if kind in ("dt_out", "diff_out"):
        t = "datetime" if kind == "dt_out" else "difference"
        return ([f"    rm_datelogic_{t} {o};"], [f"&{o}"], f"rm_out_{'dt' if kind == 'dt_out' else 'diff'}(&{o})")
    if kind == "handle_out":
        ptype = re.match(r"rm_datelogic_(\w+) \* \*", param).group(1)
        return ([f"    void *{o};"], [f"(rm_datelogic_{ptype} **)&{o}"], f'rm_out_handle({o}, "{ptype}", fin_{ptype})')
    if fname == "calendar_days_in_all_months":
        return ([f"    uint32_t {o}[12];"], [o], f"rm_out_uints({o}, 12)")
    ct = ctype_of(param)
    if kind == "bool_out":
        res = f"ScalarLogical({o} != 0)"
    elif ct == "double":
        res = f"rm_out_dbl({o})"
    else:
        res = f"rm_out_num((int64_t){o})"
    return ([f"    {ct} {o};"], [f"&{o}"], res)


def out_c(fname, params, outs):
    lines, call, results, retry = [], [], [], None
    for kind, _, idx, _ in outs:
        if kind in ("text_out", "dt_list_out"):
            ls, cl, retry, res = buffer_out(f"o{idx}", kind)
        else:
            ls, cl, res = plain_out(fname, kind, idx, params[idx])
        lines += ls
        call += cl
        results.append(res)
    return lines, call, results, retry


def tail_c(cfun, results, retry):
    lines = [f"    int32_t st = {cfun};"]
    if retry:
        o, ct, size = retry
        lines += ["    if (st == RM_DATELOGIC_BUFFER_TOO_SMALL && needed) {",
                  f"        cap = needed; {o} = ({ct} *)R_alloc(cap, {size}); needed = 0; d.argument = -1;",
                  f"        st = {cfun};", "    }"]
    lines.append("    if (st != 0) return rm_status(&cx, st, &d);")
    if not results:
        lines.append("    return R_NilValue;")
    elif len(results) == 1:
        lines.append(f"    return {results[0]};")
    else:
        lines.append(f"    SEXP res = PROTECT(allocVector(VECSXP, {len(results)}));")
        lines += [f"    SET_VECTOR_ELT(res, {n}, {r});" for n, r in enumerate(results)]
        lines += ["    UNPROTECT(1);", "    return res;"]
    return lines + ["}"]


def emit_c(fname, params):
    raw = [p.rsplit(" ", 1)[1].lstrip("*") for p in params]
    spec = classify_all(fname, params, raw)
    names = [r.removesuffix("_length") for r in raw]
    ins = [s for s in spec if s[0].endswith("_in") or s[0].startswith("num_in")]
    outs = [s for s in spec if s not in ins]
    lines = [f"static const char *const N_{fname}[] = {{" + ", ".join(f'"{n}"' for n in names) + "};"]
    sig = ", ".join(f"SEXP a{k}" for k in range(len(ins))) or "void"
    lines.append(f"static SEXP w_{fname}({sig}) {{")
    lines.append(f'    rm_ctx cx = {{"{fname}", N_{fname}, {len(names)}, R_NilValue}};')
    lines.append("    rm_datelogic_detail d = {0, -1, 0};")
    if fname.endswith("_free"):
        return "\n".join(free_c(fname, lines)) + "\n", len(ins), fname, names
    call = []
    for k, (kind, _, idx, _) in enumerate(ins):
        ls, cl = in_c(kind, k, idx, params)
        lines += ls
        call += cl
    ols, ocall, results, retry = out_c(fname, params, outs)
    lines += ols
    cfun = f"rm_datelogic_{fname}({', '.join(call + ocall + ['&d'])})"
    lines += tail_c(cfun, results, retry)
    return "\n".join(lines) + "\n", len(ins), fname, names


def r_signature(fname, params):
    """[(r_name, kind, default)] for the R arguments of a C function."""
    _, spec = gp.classify(fname, params)
    out = []
    for kind, name, _ in spec:
        if kind.endswith("_in") or kind.startswith("num_in"):
            out.append((RESERVED.get(name, name), kind, "NULL" if kind == "dt_in" and name in ("now", "today") else None))
    return out


def emit_r(fname, params):
    args = r_signature(fname, params)
    sig = ", ".join(a if d is None else f"{a} = {d}" for a, _, d in args)
    vals = [f".rm_clock({a})" if d else a for a, _, d in args]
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
