"""Write perl/lib/Math/RiceMath/Datelogic/Functions.pm and the function list of perl/README.md.

Usage: gen_perl.py [--check]
The input is the C header (capi/include/ricemath_datelogic.h), the error list (src/error.rs) and the
table docs/language-surface.md; the classification of the arguments is the one of tools/gen_python.py.
The Perl package has no date logic: the file written here is a table of the C functions (the kind of
each argument and the C type), and perl/lib/Math/RiceMath/Datelogic.pm turns the table into functions.
--check fails when a written file is not equal to the generated text.
"""

import pathlib
import sys

import gen_python as g

ROOT = g.ROOT
OUT = ROOT / "perl" / "lib" / "Math" / "RiceMath" / "Datelogic" / "Functions.pm"
README = ROOT / "perl" / "README.md"
FFI_TYPES = {
    "int64_t": "sint64",
    "int32_t": "sint32",
    "uint32_t": "uint32",
    "size_t": "size_t",
    "double": "double",
}
IN_TEXT = {
    "text_in": "text",
    "ints_in": "array reference of integers",
    "dt_in": "date-time",
    "diff_in": "difference",
    "handle_in": "handle",
}
OUT_TEXT = {
    "bool_out": "true or false",
    "dt_out": "date-time",
    "diff_out": "difference",
    "text_out": "text",
    "dt_list_out": "list of date-times",
    "handle_out": "handle",
}


def ffi_type(param):
    """The FFI::Platypus type of one C parameter."""
    return "opaque" if "*" in param else FFI_TYPES[param.split(" ")[0]]


def perl_q(text):
    return "'" + text.replace("\\", "\\\\").replace("'", "\\'") + "'"


def generate(funcs):
    lines = [
        "package Math::RiceMath::Datelogic::Functions;",
        "# The functions of the C library. Written by tools/gen_perl.py; do not edit.",
        "use strict;",
        "use warnings;",
        "our $VERSION = '0.1.0';",
        "",
        "# name => [ [ [kind, name], ... ], [C argument names], [FFI types] ]",
        "our %SPECS = (",
    ]
    for fname, raw, spec, params in funcs:
        kinds = ", ".join(f"[{perl_q(k)}, {perl_q(n)}]" for k, n, _ in spec)
        names = ", ".join(perl_q(r) for r in raw)
        types = ", ".join(perl_q(ffi_type(p)) for p in params)
        lines.append(f"    {perl_q(fname)} => [[{kinds}], [{names}], [{types}]],")
    lines += [");", "", "our @REASONS = ("]
    lines += [f"    {perl_q(c)}," for c in g.error_codes()]
    lines += [");", "", "1;", ""]
    return "\n".join(lines)


def describe(spec):
    """(input names, result texts) of one function."""
    ins, outs = [], []
    for kind, name, _ in spec:
        if kind.endswith("_in") or kind.startswith("num_in"):
            text = IN_TEXT.get(kind) or ("number" if kind.endswith("double") else "integer")
            ins.append((name, text))
        else:
            outs.append("number" if kind.startswith("num_out") else OUT_TEXT[kind])
    return ins, outs


def readme_functions(funcs):
    lines = []
    for fname, _raw, spec, _params in funcs:
        ins, outs = describe(spec)
        sig = ", ".join("$" + n for n, _ in ins)
        given = ", ".join(f"{n} ({t})" for n, t in ins) or "none"
        result = ", ".join(outs) or "nothing"
        lines.append(f"- `{fname}({sig})`: inputs: {given}; result: {result}")
    return lines


def main():
    check = "--check" in sys.argv
    funcs = g.build()
    code = generate(funcs)
    readme = README.read_text(encoding="utf-8") if README.exists() else ""
    new_readme = readme
    if g.MARK[0] in readme:
        new_readme = g.splice(
            g.splice(readme, g.MARK, readme_functions(funcs)), g.MARK2, g.readme_unavailable()
        )
    if check:
        if (not OUT.exists() or OUT.read_text(encoding="utf-8") != code) or new_readme != readme:
            print("gen_perl: perl/ is not equal to the generated text; run tools/gen_perl.py")
            return 1
        print(f"gen_perl: {len(funcs)} functions, files are current")
        return 0
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(code, encoding="utf-8")
    if new_readme != readme:
        README.write_text(new_readme, encoding="utf-8")
    print(f"gen_perl: {len(funcs)} functions")
    return 0


if __name__ == "__main__":
    sys.exit(main())
