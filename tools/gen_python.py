"""Write python/src/pyrmathdatelogic/_functions.py and the function list of python/README.md.

Usage: gen_python.py [--check]
The input is the C header (capi/include/ricemath_datelogic.h), the error list (src/error.rs) and
the table docs/language-surface.md. The binding has no date logic: each Python function only
converts its arguments, calls the C function of the same name and converts the result.
--check fails when a written file is not equal to the generated text.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_datelogic.h"
SURFACE = ROOT / "docs" / "language-surface.md"
ERRORS = ROOT / "src" / "error.rs"
OUT = ROOT / "python" / "src" / "pyrmathdatelogic" / "_functions.py"
INIT = OUT.parent / "__init__.py"
README = ROOT / "python" / "README.md"
HANDLES = {
    "settings": "Settings",
    "recurrence": "Recurrence",
    "datevalue": "DateValue",
    "business_calendar": "BusinessCalendar",
}
BOOL_NAMES = {"found", "out_found", "has_fraction"}
BOOL_FUNCTIONS = (
    "is_",
    "range_interrupts",
    "settings_context_us_order",
    "all_hours",
    "prefers_later",
)
DT = "DateTimeLike"
DIFF = "DifferenceLike"
NUMBER = {
    "int64_t": "int",
    "int32_t": "int",
    "uint32_t": "int",
    "size_t": "int",
    "double": "float",
}


def prototypes():
    text = HEADER.read_text(encoding="utf-8")
    for m in re.finditer(r"^int32_t (rm_datelogic_\w+)\((.*)\);$", text, re.MULTILINE):
        yield m.group(1), [p.strip() for p in m.group(2).split(",")]


PLAIN_PREFIXES = (
    ("const rm_datelogic_datetime *", "dt_in"),
    ("const rm_datelogic_difference *", "diff_in"),
    ("rm_datelogic_datetime *", "dt_out"),
    ("rm_datelogic_difference *", "diff_out"),
)


def classify_pair(p, name, nxt, nxt_name):
    """The (kind, name, count) of a prototype argument that takes the next one too, or None."""
    if (
        p.startswith("const uint8_t *")
        and nxt.startswith("size_t")
        and nxt_name == name + "_length"
    ):
        return ("text_in", name, 2)
    if p.startswith("const int64_t *") and nxt.startswith("size_t"):
        return ("ints_in", name, 2)
    if p.startswith("uint8_t *buffer"):
        return ("text_out", "text", 3)
    if (
        name == "out"
        and p.startswith("rm_datelogic_datetime *")
        and nxt.startswith("size_t capacity")
    ):
        return ("dt_list_out", "dates", 3)
    return None


def classify_single(fname, p, name):
    """The (kind, name, count) of a prototype argument of one C argument; None for the detail."""
    for prefix, kind in PLAIN_PREFIXES:
        if p.startswith(prefix):
            return (kind, name, 1)
    if p.startswith("rm_datelogic_detail"):
        return None
    if "* *" in p:
        m = re.match(r"rm_datelogic_(\w+) \* \*", p)
        return ("handle_out", m.group(1) if m else name, 1)
    if re.match(r"(?:const )?rm_datelogic_(\w+) \*", p):
        return ("handle_in", name, 1)
    ctype = p.split(" ")[0]
    if re.match(r"(int64_t|int32_t|uint32_t|size_t|double) \*", p):
        is_bool = name in BOOL_NAMES or (
            ctype == "int32_t"
            and name == "out"
            and any(w in fname for w in BOOL_FUNCTIONS)
        )
        return ("bool_out" if is_bool else "num_out:" + ctype, name, 1)
    return ("num_in:" + ctype, name, 1)


def classify(fname, params):
    """The list of (kind, name, raw_names) of one prototype, without the detail argument."""
    raw = [p.rsplit(" ", 1)[1].lstrip("*") for p in params]
    out, i = [], 0
    while i < len(params):
        nxt = params[i + 1] if i + 1 < len(params) else ""
        nxt_name = raw[i + 1] if i + 1 < len(params) else ""
        entry = classify_pair(params[i], raw[i], nxt, nxt_name) or classify_single(
            fname, params[i], raw[i]
        )
        if entry is not None:
            out.append(entry)
        i += entry[2] if entry is not None else 1
    return raw, out


def in_type(kind, name, ctype):
    return {
        "text_in": "str",
        "ints_in": "Sequence[int]",
        "dt_in": DT,
        "diff_in": DIFF,
        "handle_in": None,
    }.get(kind) or ctype


def build():
    funcs = []
    for cname, params in prototypes():
        raw, spec = classify(cname[len("rm_datelogic_") :], params)
        funcs.append((cname[len("rm_datelogic_") :], raw, spec, params))
    return funcs


def handle_class(fname, name, params):
    """The class of a handle argument."""
    for p in params:
        m = re.match(r"(?:const )?rm_datelogic_(\w+) \*" + name + "$", p)
        if m:
            return HANDLES[m.group(1)]
    raise SystemExit(f"no handle type for {fname} {name}")


OUT_TYPES = {
    "bool_out": "bool",
    "dt_out": "datetime.datetime | DateTime",
    "diff_out": "datetime.timedelta | Difference",
    "text_out": "str",
    "dt_list_out": "list[datetime.datetime | DateTime]",
}


def out_type(kind, name):
    if kind.startswith("num_out"):
        return NUMBER[kind.split(":")[1]]
    return HANDLES[name] if kind == "handle_out" else OUT_TYPES[kind]


def in_argument(fname, kind, name, params):
    """(is_keyword_only, signature text, call text) of one input argument."""
    pname = {"from": "from_", "function": "function_name"}.get(name, name)
    if kind.startswith("num_in"):
        return False, f"{pname}: {NUMBER[kind.split(':')[1]]}", pname
    if kind == "handle_in":
        return False, f"{pname}: {handle_class(fname, name, params)}", pname
    if kind == "dt_in" and name in ("now", "today"):
        return True, f"{pname}: {DT} | None = None", f"_clock({pname})"
    return False, f"{pname}: {in_type(kind, name, '')}", pname


def emit_function(fname, raw, spec, params):
    args, call_args, keyword_only, outs = [], [], [], []
    for kind, name, _width in spec:
        if kind.endswith("_in") or kind.startswith("num_in"):
            keyword, sig_text, call_text = in_argument(fname, kind, name, params)
            (keyword_only if keyword else args).append(sig_text)
            call_args.append(call_text)
        else:
            outs.append(out_type(kind, name))
    kinds = [(k, n) for k, n, _ in spec]
    ret = (
        "None"
        if not outs
        else outs[0]
        if len(outs) == 1
        else "tuple[" + ", ".join(outs) + "]"
    )
    sig = ", ".join(args + (["*"] + keyword_only if keyword_only else []))
    if fname.endswith("_free"):
        return (
            (
                f"def {fname}(handle: {handle_class(fname, 'handle', params)}) -> None:\n"
                f'    """Free the handle of the C function `rm_datelogic_{fname}`."""\n'
                "    handle.close()\n"
            ),
            kinds,
            raw,
        )
    lines = [f"def {fname}({sig}) -> {ret}:", f'    """Call `rm_datelogic_{fname}`."""']
    call = f'_call("{fname}", ({", ".join(call_args)}{"," if len(call_args) == 1 else ""}))'
    lines.append(
        f"    return cast({ret!r}, {call})" if ret != "None" else f"    {call}"
    )
    return "\n".join(lines) + "\n", kinds, raw


def error_codes():
    text = ERRORS.read_text(encoding="utf-8")
    head = text.split("pub enum Error {")[1].split("\n}\n")[0]
    variants = re.findall(r"^    ([A-Z]\w*),$", head, re.MULTILINE)
    arms = dict(re.findall(r"Error::(\w+) => \"([a-z/-]+)\"", text))
    return [arms[v] for v in variants]


def surface_rows():
    """[(rust_path, c_name or None, text)] from the two tables of the surface page."""
    rows = []
    for line in SURFACE.read_text(encoding="utf-8").splitlines():
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if not line.startswith("|") or not cells[0].startswith("`"):
            continue
        if len(cells) >= 5:
            rows.append((cells[0].strip("`"), cells[1].strip("`"), ""))
        else:
            rows.append((cells[0].strip("`"), None, cells[1]))
    return rows


def generate():
    funcs = build()
    body = [
        '"""The functions of the C library, one Python function for each. Written by tools/gen_python.py; do not edit."""',
        "from __future__ import annotations",
        "",
        "import datetime",
        "from collections.abc import Sequence",
        "from typing import cast",
        "",
        "from ._core import DateTime, DateTimeLike, Difference, DifferenceLike",
        "from ._core import call as _call",
        "from ._core import clock as _clock",
        "from ._handles import BusinessCalendar, DateValue, Recurrence, Settings",
        "",
        "# The calls of the C library: (kind, name, number of C arguments) and the C argument names.",
        "SPECS: dict[str, tuple[tuple[tuple[str, str, int], ...], tuple[str, ...]]] = {",
    ]
    texts = []
    for fname, raw, spec, params in funcs:
        text, _, _ = emit_function(fname, raw, spec, params)
        texts.append(text)
        spec_text = ", ".join(repr(s) for s in spec)
        body.append(f"    {fname!r}: (({spec_text},), {tuple(raw)!r}),")
    body.append("}")
    body.append("")
    body.append("REASONS: tuple[str, ...] = (")
    body += [f"    {c!r}," for c in error_codes()]
    body.append(")")
    body.append("")
    body.append("")
    body.append("\n\n".join(texts))
    body.append("")
    names = sorted(f[0] for f in funcs)
    body.append("__all__ = [")
    body += [f'    "{n}",' for n in names]
    body.append("]")
    return "\n".join(body) + "\n", funcs


def readme_functions(funcs):
    lines = []
    for fname, raw, spec, params in funcs:
        text, _, _ = emit_function(fname, raw, spec, params)
        sig = text.splitlines()[0][len("def ") : -1]
        lines.append(f"- `{sig}`")
    return lines


def readme_unavailable():
    return [f"- `{p}`: {t}" for p, c, t in surface_rows() if c is None]


MARK = ("<!-- functions:start -->", "<!-- functions:end -->")
MARK2 = ("<!-- unavailable:start -->", "<!-- unavailable:end -->")


def splice(text, marks, lines):
    a, b = marks
    head, rest = text.split(a)
    _, tail = rest.split(b)
    return head + a + "\n" + "\n".join(lines) + "\n" + b + tail


def init_code(funcs):
    """The text of __init__.py: the explicit names of the package, sorted."""
    names = sorted(f[0] for f in funcs)
    fixed = [
        "BusinessCalendar",
        "DatelogicError",
        "DateTime",
        "DateValue",
        "Difference",
        "Recurrence",
        "Settings",
    ]
    lines = [
        '"""pyrmathdatelogic: date logic over the C library of ricemath-datelogic. See the README of the package."""',
        "",
        "from ._core import DatelogicError, DateTime, Difference",
        "from ._functions import (",
        *[f"    {n}," for n in names],
        ")",
        "from ._handles import BusinessCalendar, DateValue, Recurrence, Settings",
        "",
        "__all__ = [",
        *[f'    "{n}",' for n in sorted(fixed + names)],
        "]",
    ]
    return "\n".join(lines) + "\n"


def main():
    check = "--check" in sys.argv
    code, funcs = generate()
    init = init_code(funcs)
    readme = README.read_text(encoding="utf-8") if README.exists() else ""
    new_readme = readme
    if MARK[0] in readme:
        new_readme = splice(
            splice(readme, MARK, readme_functions(funcs)), MARK2, readme_unavailable()
        )
    if check:
        bad = (
            not OUT.exists() or OUT.read_text(encoding="utf-8") != code
        ) or new_readme != readme
        bad = bad or not INIT.exists() or INIT.read_text(encoding="utf-8") != init
        if bad:
            print(
                "gen_python: python/ is not equal to the generated text; run tools/gen_python.py"
            )
            return 1
        print(f"gen_python: {len(funcs)} functions, files are current")
        return 0
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(code, encoding="utf-8")
    INIT.write_text(init, encoding="utf-8")
    if new_readme != readme:
        README.write_text(new_readme, encoding="utf-8")
    print(f"gen_python: {len(funcs)} functions")
    return 0


if __name__ == "__main__":
    sys.exit(main())
