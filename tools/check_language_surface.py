"""Fail when a public function of the crate is not a row of docs/language-surface.md.

Usage: check_language_surface.py [--doc FILE] [--root DIR] [--list]
A function is `pub fn` at the top of a module file in src/ (path `module::name`) or in an `impl`
block (path `module::Type::name`). Code after `#[cfg(test)]` is not read.
"""
import argparse
import pathlib
import re
import sys

IMPL = re.compile(r"^impl(?:<[^>]*>)?\s+(?:[\w:<>]+\s+for\s+)?(\w+)")
FUNC = re.compile(r"^( *)pub fn (\w+)")


def signature(lines, i):
    """The text of the function head that starts at line `i`."""
    sig = lines[i].strip()
    j = i
    while "{" not in lines[j] and ";" not in lines[j] and j < i + 12:
        j += 1
        sig += " " + lines[j].strip()
    return sig.split("{")[0].strip()


def file_functions(path):
    """[(rust_path, signature)] for one module file."""
    module = path.stem
    owner = None
    found = []
    lines = path.read_text(encoding="utf-8").splitlines()
    for i, line in enumerate(lines):
        if line.startswith("#[cfg(test)]"):
            break
        if line.startswith("impl"):
            m = IMPL.match(line)
            owner = m.group(1) if m else None
        elif line.startswith("}"):
            owner = None
        m = FUNC.match(line)
        if not m or (m.group(1) != "" and not owner):
            continue
        prefix = module if m.group(1) == "" else f"{module}::{owner}"
        found.append((f"{prefix}::{m.group(2)}", signature(lines, i)))
    return found


def public_functions(src):
    """Return [(rust_path, signature_text)] for every public function in `src/*.rs`."""
    found = []
    for path in sorted(pathlib.Path(src).glob("*.rs")):
        if path.stem != "lib":
            found += file_functions(path)
    return found


def table_paths(doc):
    """The Rust paths in the first column of the table rows."""
    paths = set()
    for line in pathlib.Path(doc).read_text(encoding="utf-8").splitlines():
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if line.startswith("|") and cells and cells[0].startswith("`"):
            paths.add(cells[0].strip("`"))
    return paths


def table_c_names(doc):
    """The C names in the second column of the table rows."""
    names = set()
    for line in pathlib.Path(doc).read_text(encoding="utf-8").splitlines():
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if line.startswith("|") and len(cells) > 1 and re.fullmatch(r"`rm_datelogic_\w+`", cells[1]):
            names.add(cells[1].strip("`"))
    return names


def open_names(doc):
    """The C names on the not-built list (lines `- `name`` after its heading)."""
    names, inside = set(), False
    for line in pathlib.Path(doc).read_text(encoding="utf-8").splitlines():
        if line.startswith("## "):
            inside = "not built" in line
        elif inside and (m := re.match(r"- `(rm_datelogic_\w+)`$", line)):
            names.add(m.group(1))
    return names


def main():
    here = pathlib.Path(__file__).resolve().parent.parent
    ap = argparse.ArgumentParser()
    ap.add_argument("--doc", default=str(here / "docs" / "language-surface.md"))
    ap.add_argument("--root", default=str(here))
    ap.add_argument("--list", action="store_true")
    ap.add_argument("--header", default=str(here / "capi" / "include" / "ricemath_datelogic.h"))
    args = ap.parse_args()
    funcs = public_functions(pathlib.Path(args.root) / "src")
    if args.list:
        for name, sig in funcs:
            print(f"{name}\t{sig}")
        return 0
    have = table_paths(args.doc)
    missing = [name for name, _ in funcs if name not in have]
    for name in missing:
        print(f"missing in the table: {name}")
    header = pathlib.Path(args.header)
    in_header = set(re.findall(r"\b(rm_datelogic_\w+)\(", header.read_text(encoding="utf-8"))) if header.is_file() else set()
    absent = sorted(table_c_names(args.doc) - in_header - open_names(args.doc))
    for name in absent:
        print(f"missing in the header and not on the not-built list: {name}")
    if missing or absent:
        return 1
    print(f"language surface: {len(funcs)} public functions, all in the table")
    return 0


if __name__ == "__main__":
    sys.exit(main())
