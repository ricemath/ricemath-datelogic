"""Write capi/include/ricemath_datelogic.h from capi/src/lib.rs.

Usage: gen_capi.py            write the header
       gen_capi.py --stdout   print the header
       gen_capi.py --check [FILE]  exit 1 when FILE (default: the header) differs
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
SOURCES = [ROOT / "capi" / "src" / "lib.rs", ROOT / "capi" / "src" / "handles.rs", ROOT / "capi" / "src" / "surface.rs", ROOT / "capi" / "src" / "dates.rs", ROOT / "capi" / "src" / "parsing.rs", ROOT / "capi" / "src" / "events.rs"]
HEADER = ROOT / "capi" / "include" / "ricemath_datelogic.h"
SCALARS = {"i32": "int32_t", "i64": "int64_t", "u8": "uint8_t", "usize": "size_t", "u32": "uint32_t", "f64": "double"}


def ctype(rust):
    rust = rust.strip()
    m = re.match(r"\*(const|mut) (.+)$", rust)
    if m:
        inner = ctype(m.group(2))
        return f"{'const ' if m.group(1) == 'const' else ''}{inner} *"
    rust = rust.rsplit("::", 1)[-1]
    return SCALARS.get(rust, rust)


def decl(kind, name):
    return f"{kind}{name}" if kind.endswith("*") else f"{kind} {name}"


def doc_before(lines, i):
    docs = []
    j = i - 1
    while j >= 0 and (lines[j].startswith("///") or lines[j].startswith("#[")):
        if lines[j].startswith("///"):
            docs.append(lines[j][3:].strip())
        j -= 1
    return list(reversed(docs))


def comment(docs, indent=""):
    return "".join(f"{indent}/* {d} */\n" for d in docs)


def build():
    text = "\n".join(p.read_text(encoding="utf-8") for p in SOURCES)
    lines = text.splitlines()
    out = [
        "/* ricemath_datelogic.h: C API of ricemath-datelogic. Written by tools/gen_capi.py; do not edit. */",
        "#ifndef RICEMATH_DATELOGIC_H",
        "#define RICEMATH_DATELOGIC_H",
        "",
        "#include <stddef.h>",
        "#include <stdint.h>",
        "",
        "/* Threads: _new, _free and every setter need exclusive access to the handle. Every other",
        "   function only reads its handles, so many threads may call them on the same handles at the",
        "   same time while no thread calls a setter or _free. */",
        "",
        "#ifdef __cplusplus",
        'extern "C" {',
        "#endif",
        "",
    ]
    for i, line in enumerate(lines):
        m = re.match(r"pub const (\w+): i32 = (\d+);", line)
        if m:
            out.append(comment(doc_before(lines, i)) + f"#define {m.group(1)} {m.group(2)}")
    out.append("")
    for i, line in enumerate(lines):
        m = re.match(r"pub struct (\w+) \{", line)
        if m and "#[repr(C)]" not in lines[i - 1 - len(doc_before(lines, i))] and "repr(C)" not in "".join(lines[max(0, i - 6):i]):
            out.append(comment(doc_before(lines, i)) + f"typedef struct {m.group(1)} {m.group(1)};\n")
        elif m:
            out.append(comment(doc_before(lines, i)) + "typedef struct {")
            j = i + 1
            while lines[j].strip() != "}":
                f = re.match(r"\s*pub (\w+): (.+),", lines[j])
                if f:
                    out.append(f"    {decl(ctype(f.group(2)), f.group(1))};")
                j += 1
            out.append(f"}} {m.group(1)};\n")
    for m in re.finditer(r'pub unsafe extern "C" fn (\w+)\((.*?)\) -> i32', text, re.DOTALL):
        line_no = text[: m.start()].count("\n")
        params = [decl(ctype(p[1]), p[0]) for p in re.findall(r"(\w+): ([^,]+)", m.group(2))]
        out.append(comment(doc_before(lines, line_no)) + f"int32_t {m.group(1)}({', '.join(params)});\n")
    out += ["#ifdef __cplusplus", "}", "#endif", "", "#endif", ""]
    return "\n".join(out)


def main():
    args = sys.argv[1:]
    header = build()
    if args[:1] == ["--stdout"]:
        sys.stdout.write(header)
    elif args[:1] == ["--check"]:
        target = pathlib.Path(args[1]) if len(args) > 1 else HEADER
        if not target.is_file() or target.read_text(encoding="utf-8") != header:
            print(f"{target} differs from the output of tools/gen_capi.py")
            return 1
    else:
        HEADER.write_text(header, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
