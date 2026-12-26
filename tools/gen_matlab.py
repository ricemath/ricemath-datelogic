"""Write the MATLAB / GNU Octave package of matlab/ from the C header.

Usage: gen_matlab.py [--check]
Written files:
  matlab/generated/table.inc                 the table of the MEX gateway (C)
  matlab/+ricemath/+datelogic/<name>.m       one function file for each supported C function
  matlab/README.md                           the two function lists between the marker lines
The binding has no date logic: each function converts its arguments, calls the C function of the
same name and converts the result. --check fails when a written file differs from the generated text.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_datelogic.h"
SURFACE = ROOT / "docs" / "language-surface.md"
ERRORS = ROOT / "src" / "error.rs"
PKG = ROOT / "matlab" / "+ricemath" / "+datelogic"
TABLE = ROOT / "matlab" / "generated" / "table.inc"
README = ROOT / "matlab" / "README.md"
PREFIX = "rm_datelogic_"
HANDLES = {
    "rm_datelogic_settings": "settings",
    "rm_datelogic_recurrence": "recurrence",
    "rm_datelogic_datevalue": "date value",
    "rm_datelogic_business_calendar": "business calendar",
}
SCALARS = {"int64_t": "l", "int32_t": "i", "uint32_t": "u", "size_t": "z", "double": "d"}
OUTS = {"int64_t *": "L", "int32_t *": "I", "uint32_t *": "U"}


def split(param):
    m = re.match(r"^(.*?)(\w+)$", param.strip())
    return m.group(1).strip(), m.group(2)


def prototypes():
    text = HEADER.read_text(encoding="utf-8")
    for m in re.finditer(r"^int32_t (rm_datelogic_\w+)\((.*)\);$", text, re.MULTILINE):
        yield m.group(1)[len(PREFIX) :], [split(p) for p in m.group(2).split(",")]


def classify(short, params):
    """(ins, outs, steps) or a reason text. steps: (C expression kind, slot kind) for each C argument."""
    ins, outs, steps = [], [], []
    i = 0
    params = params[:-1]  # the detail
    while i < len(params):
        t, n = params[i]
        nxt = params[i + 1] if i + 1 < len(params) else ("", "")
        if t == "const uint8_t *" and nxt[0] == "size_t":
            ins.append(("t", n))
            steps.append(("t", n))
            steps.append(("tl", n))
            i += 2
        elif t == "const int64_t *" and nxt[0] == "size_t":
            ins.append(("v", n))
            steps.append(("v", n))
            steps.append(("vl", n))
            i += 2
        elif t == "uint8_t *" and n == "buffer":
            outs.append(("S", n))
            steps += [("buf", n), ("cap", n), ("needed", n)]
            i += 3
        elif t == "const rm_datelogic_datetime *":
            ins.append(("D", n))
            steps.append(("D", n))
            i += 1
        elif t == "rm_datelogic_datetime *" and nxt[0] == "size_t":
            return "gives a list of dates of a size that the caller chooses; the gateway carries one date for each output"
        elif t == "rm_datelogic_datetime *":
            outs.append(("T", n))
            steps.append(("T", n))
            i += 1
        elif t in OUTS:
            kind = "W" if (t == "uint32_t *" and short.endswith("days_in_all_months")) else OUTS[t]
            outs.append((kind, n))
            steps.append((kind, n))
            i += 1
        elif t in SCALARS:
            ins.append((SCALARS[t], n))
            steps.append((SCALARS[t], n))
            i += 1
        else:
            for h, word in HANDLES.items():
                if h in t:
                    return f"takes a {word} handle, an opaque pointer that this package has no MATLAB object for"
            if "difference" in t:
                return "takes a difference struct of seven fields, which this package does not convert"
            return f"has the argument `{n}` of the C type `{t}`, which the gateway does not convert"
    return ins, outs, steps


def error_codes():
    text = ERRORS.read_text(encoding="utf-8")
    head = text.split("pub enum Error {")[1].split("\n}\n")[0]
    variants = re.findall(r"^    ([A-Z]\w*),$", head, re.MULTILINE)
    arms = dict(re.findall(r"Error::(\w+) => \"([a-z/-]+)\"", text))
    return [arms[v] for v in variants]


def c_call(short, steps):
    counters, args = {}, []

    def nxt(kind):
        counters[kind] = counters.get(kind, 0) + 1
        return counters[kind] - 1

    outk = {"L": "o64", "I": "o32", "U": "ou", "T": "dout"}
    for kind, _ in steps:
        if kind in ("t", "tl"):
            k = nxt("t") if kind == "t" else counters["t"] - 1
            args.append(f"a->tp[{k}]" if kind == "t" else f"a->tl[{k}]")
        elif kind in ("v", "vl"):
            k = nxt("v") if kind == "v" else counters["v"] - 1
            args.append(f"a->vp[{k}]" if kind == "v" else f"a->vl[{k}]")
        elif kind == "D":
            args.append(f"&a->di[{nxt('D')}]")
        elif kind in ("l", "i", "u", "z"):
            ctype = {"l": "", "i": "(int32_t)", "u": "(uint32_t)", "z": "(size_t)"}[kind]
            args.append(f"{ctype}a->l[{nxt('l')}]")
        elif kind == "d":
            args.append(f"a->f[{nxt('d')}]")
        elif kind == "buf":
            args.append("a->buf")
        elif kind == "cap":
            args.append("a->cap")
        elif kind == "needed":
            args.append("&a->needed")
        elif kind == "W":
            args.append("a->ou")
        else:
            args.append(f"&a->{outk[kind]}[{nxt(kind)}]")
    return f"static int32_t call_{short}(Args *a, rm_datelogic_detail *d) {{\n    return {PREFIX}{short}({', '.join(args)}{', ' if args else ''}d);\n}}\n"


def build():
    supported, open_ = [], []
    for short, params in prototypes():
        result = classify(short, params)
        if isinstance(result, str):
            open_.append((short, result))
        else:
            supported.append((short, params, result))
    return supported, open_


def table_text(supported):
    out = ["/* Written by tools/gen_matlab.py; do not edit. */\n"]
    reasons = ", ".join(f'"{c}"' for c in error_codes())
    out.append(f"static const char *const REASONS[] = {{{reasons}}};\n")
    for short, _, (_, _, steps) in supported:
        out.append(c_call(short, steps))
    out.append("static const Entry TABLE[] = {")
    for short, params, (ins, outs, _) in supported:
        names = ", ".join(f'"{re.sub("_length$", "", n)}"' for _, n in params)
        inames = ", ".join(f'"{n}"' for _, n in ins)
        out.append(
            f'    {{"{short}", call_{short}, "{"".join(k for k, _ in ins)}", "{"".join(k for k, _ in outs)}", '
            f"{{{names}}}, {{{inames}}}}},"
        )
    out.append("};\n")
    return "\n".join(out)


def m_text(short, ins, outs):
    names = [n for _, n in ins]
    outn = ", ".join(n for _, n in outs) if outs else "result"
    sig = ", ".join(names)
    kinds = "".join(k for k, _ in ins)
    lines = [
        f"function varargout = {short}(varargin)",
        f"%{short.upper()}  [{outn}] = {short}({sig})",
        "%   A cell array of texts works element by element. Written by tools/gen_matlab.py.",
    ]
    last = ins[-1][1] if ins else ""
    if ins and ins[-1][0] == "D" and last in ("now", "today"):
        lines.append(f"  if numel(varargin) < {len(ins)}\n    varargin{{{len(ins)}}} = ricemath.datelogic.internal.clock();\n  end")
    lines.append(f"  [varargout{{1:max(nargout, 1)}}] = ricemath.datelogic.internal.call('{short}', '{kinds}', varargin{{:}});")
    lines.append("end\n")
    return "\n".join(lines)


def readme_lists(supported, open_):
    sig = {"l": "int", "i": "int", "u": "int", "z": "int", "d": "number", "t": "text", "v": "vector", "D": "date"}
    res = {"L": "number", "I": "number", "U": "number", "W": "1x12 vector", "T": "date vector", "S": "text"}
    funcs = ["<!-- functions:start -->"]
    for short, _, (ins, outs, _) in supported:
        a = ", ".join(f"{n}: {sig[k]}" for k, n in ins)
        r = ", ".join(f"{n}: {res[k]}" for k, n in outs)
        funcs.append(f"- `{short}({a})` returns {r}")
    funcs.append("<!-- functions:end -->")
    rows = {}
    for line in SURFACE.read_text(encoding="utf-8").splitlines():
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if line.startswith("| `") and len(cells) >= 5:
            rows[cells[1].strip("`")[len(PREFIX) :]] = cells[0].strip("`")
    reasons = dict(open_)
    lack = ["<!-- open:start -->"]
    for short, reason in open_:
        lack.append(f"- `{short}`: {reason}")
    lack.append("<!-- open:end -->")
    rust = ["<!-- rust:start -->"]
    for line in SURFACE.read_text(encoding="utf-8").splitlines():
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if line.startswith("| `") and len(cells) == 2:
            rust.append(f"- `{cells[0].strip(chr(96))}`: {cells[1]}")
    rust.append("<!-- rust:end -->")
    del reasons, rows
    return "\n".join(funcs), "\n".join(lack), "\n".join(rust)


def replace_block(text, name, block):
    pattern = re.compile(rf"<!-- {name}:start -->.*?<!-- {name}:end -->", re.DOTALL)
    return pattern.sub(lambda _: block, text)


def generate():
    supported, open_ = build()
    files = {TABLE: table_text(supported)}
    for short, _, (ins, outs, _) in supported:
        files[PKG / f"{short}.m"] = m_text(short, ins, outs)
    funcs, lack, rust = readme_lists(supported, open_)
    if README.exists():
        text = README.read_text(encoding="utf-8")
        for name, block in (("functions", funcs), ("open", lack), ("rust", rust)):
            text = replace_block(text, name, block)
        files[README] = text
    return files


def main():
    files = generate()
    bad = 0
    for path, text in files.items():
        if "--check" in sys.argv:
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                print(f"gen_matlab: {path.relative_to(ROOT)} is not up to date; run tools/gen_matlab.py", file=sys.stderr)
                bad = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    sys.exit(bad)


main()
