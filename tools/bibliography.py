"""Register of sources and methods for the public functions of the crate.

Run as `python3 -I tools/bibliography.py --check` or `--write` (optional `--root DIR`).

Files (see docs/bibliography/README.md for the form):
  docs/bibliography/works.toml, functions.toml, first-gaps.txt, docs/missing-citations.txt,
  docs/methods/<module>.md.
`--write` makes docs/bibliography/works.bib, docs/pages/bibliography.md, the `# References`
part of the rustdoc of each registered function, and one README.md line.
`--check` fails, with the name and what to write, when the register and the code do not agree.
Python standard library only.
"""
import argparse
import re
import sys
import tomllib
from pathlib import Path

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
BIB_TYPE = {"paper": "article", "book": "book", "report": "techreport"}
READ_WORDS = {
    "direct": "read directly",
    "via": "read through another work",
    "none": "not read",
}
README_START = "<!-- bibliography:start -->"
README_END = "<!-- bibliography:end -->"


# ---------------------------------------------------------------- scanning of src/


def scan(text):
    """Public functions of one source file: list of (line index, indent, name without module)."""
    found = []
    impl = None
    skip = False
    for i, line in enumerate(text.split("\n")):
        if skip:
            if line.startswith("}"):
                skip = False
            continue
        if line.strip() == "#[cfg(test)]" and not line.startswith(" "):
            skip = True
            continue
        if line.startswith("impl"):
            m = re.match(r"impl(?:<[^>]*>)?\s+([A-Za-z_]\w*)\s*(?:<[^>]*>)?\s*\{", line)
            impl = m.group(1) if m else "\0trait"
            continue
        if line.startswith("}"):
            impl = None
            continue
        m = re.match(r"^(\s*)pub (?:const )?fn (\w+)", line)
        if not m:
            continue
        indent = len(m.group(1))
        if indent == 0:
            found.append((i, 0, m.group(2)))
        elif indent == 4 and impl and impl != "\0trait":
            found.append((i, 4, f"{impl}::{m.group(2)}"))
    return found


# Files below src/ in a folder that hold public functions of the register: (path, module label).
EXTRA_FILES = [
    ("src/language/vocab.rs", "language::vocab"),
    ("src/zone/context.rs", "zone::context"),
    ("src/zone/convert.rs", "zone::convert"),
    ("src/zone/data.rs", "zone::data"),
    ("src/zone/names.rs", "zone::names"),
    ("src/zone/period.rs", "zone::period"),
]


def public_functions(root):
    """Map of qualified name (`module::name`, `module::Type::name`) to (file, line index)."""
    result = {}
    for path in sorted((root / "src").glob("*.rs")):
        module = path.stem
        for idx, _indent, name in scan(path.read_text()):
            result[f"{module}::{name}"] = (path, idx)
    for path, module in EXTRA_FILES:
        if not (root / path).exists():
            continue
        for idx, _indent, name in scan((root / path).read_text()):
            result[f"{module}::{name}"] = (root / path, idx)
    return result


# ---------------------------------------------------------------- register


def load_toml(path):
    if not path.exists():
        return {}
    with path.open("rb") as handle:
        return tomllib.load(handle)


def load_gaps(path, errors):
    gaps = {}
    if not path.exists():
        return gaps
    for number, line in enumerate(path.read_text().split("\n"), 1):
        if not line.strip():
            continue
        name, tab, reason = line.partition("\t")
        if not tab or not reason.strip():
            errors.append(f"{path.name}:{number}: write `name<TAB>reason`")
            continue
        gaps[name] = reason.strip()
    return gaps


def slug(heading):
    text = heading.strip().lower()
    return re.sub(r"[^\w\- ]", "", text).replace(" ", "-")


def headings(path):
    if not path.exists():
        return None
    found = set()
    for line in path.read_text().split("\n"):
        m = re.match(r"^#{1,6}\s+(.*\S)\s*$", line)
        if m:
            found.add(slug(m.group(1)))
    return found


def ref_ok(ref):
    return ref.get("read") in ("direct", "via") and ref.get("locator", "") not in ("", "missing")


def is_complete(name, entries, seen=()):
    entry = entries[name]
    kind = entry.get("kind")
    if kind == "same-as":
        target = entry.get("of")
        if target not in entries or target in seen:
            return False
        return is_complete(target, entries, seen + (name,))
    if kind in ("definition", "derived"):
        return True
    return any(ref_ok(r) for r in entry.get("refs", []))


def covered(name, entries):
    if name in entries:
        return name
    head, _, _ = name.rpartition("::")
    if f"{head}::*" in entries:
        return f"{head}::*"
    return None


def check_works(works, errors):
    for key, work in works.items():
        if work.get("kind") not in WORK_KINDS:
            errors.append(f"works.toml [{key}]: kind must be one of {sorted(WORK_KINDS)}")
        for need in ("authors", "title", "year", "checked"):
            if need not in work:
                errors.append(f"works.toml [{key}]: write `{need}`")


def check_method(root, name, entry, errors):
    method = entry.get("method", "")
    m = re.match(r"^(docs/methods/[\w\-]+\.md)#(.+)$", method)
    if not m:
        errors.append(f'{name}: write method = "docs/methods/<module>.md#<heading>"')
        return
    found = headings(root / m.group(1))
    if found is None:
        errors.append(f"{name}: file {m.group(1)} is missing; write its section")
    elif m.group(2) not in found:
        errors.append(f"{name}: heading #{m.group(2)} is missing in {m.group(1)}")


def check_ref(name, ref, works, errors):
    work = ref.get("work")
    read = ref.get("read")
    if work not in works:
        errors.append(f"{name}: ref names work `{work}` that is not in works.toml")
    if read not in READS:
        errors.append(f"{name}: ref `{work}`: read must be direct, via or none")
    if ref.get("role") not in ROLES:
        errors.append(f"{name}: ref `{work}`: role must be one of {sorted(ROLES)}")
    if read == "via" and ref.get("via") not in works:
        errors.append(f"{name}: ref `{work}`: write `via` = the key of the work that was read")
    if read in ("direct", "via") and ref.get("locator", "") in ("", "missing"):
        errors.append(f"{name}: ref `{work}`: a {read} ref needs a locator")


def check_entry(root, name, entry, public, entries, works, errors):
    if name.endswith("::*"):
        if not any(p.startswith(name[:-1]) for p in public):
            errors.append(f"{name}: no such type in src/; remove the entry")
    elif name not in public:
        errors.append(f"{name}: not found in src/; remove the entry or fix the name")
    kind = entry.get("kind")
    if kind not in KINDS:
        errors.append(f"{name}: kind must be one of {sorted(KINDS)}")
        return
    if kind == "same-as":
        if entry.get("of") not in entries and entry.get("of") not in public:
            errors.append(f"{name}: `of` must name the plain function")
        if entry.get("refs"):
            errors.append(f"{name}: a same-as entry has no refs")
        return
    check_method(root, name, entry, errors)
    for ref in entry.get("refs", []):
        check_ref(name, ref, works, errors)


def check_gaps(public, entries, gaps, first, errors):
    for name in public:
        if covered(name, entries) is None and name not in gaps:
            errors.append(
                f"{name}: no entry. Write an entry in docs/bibliography/functions.toml, "
                "or a line `name<TAB>reason` in docs/missing-citations.txt"
            )
    for name, entry in entries.items():
        if entry.get("kind") not in KINDS or name.endswith("::*"):
            continue
        complete = is_complete(name, entries)
        if complete and name in gaps:
            errors.append(f"{name}: is complete; remove it from docs/missing-citations.txt")
        if not complete and name not in gaps:
            errors.append(
                f"{name}: is not complete; add `{name}<TAB>reason` to docs/missing-citations.txt"
            )
    for name in gaps:
        if name not in first:
            errors.append(f"{name}: is a gap but not in docs/bibliography/first-gaps.txt (it only gets shorter)")
        if name not in public:
            errors.append(f"{name}: gap name does not exist in src/")


def validate(root, errors):
    """Fill `errors`; return (public, entries, works, gaps)."""
    public = public_functions(root)
    works = load_toml(root / "docs/bibliography/works.toml")
    entries = load_toml(root / "docs/bibliography/functions.toml")
    gaps = load_gaps(root / "docs/missing-citations.txt", errors)
    first_path = root / "docs/bibliography/first-gaps.txt"
    first = set()
    if first_path.exists():
        first = {x.strip() for x in first_path.read_text().split("\n") if x.strip()}
    check_works(works, errors)
    for name, entry in entries.items():
        check_entry(root, name, entry, public, entries, works, errors)
    check_gaps(public, entries, gaps, first, errors)
    return public, entries, works, gaps


# ---------------------------------------------------------------- generated text


def bib_escape(text):
    return str(text).replace("{", "(").replace("}", ")")


def make_bib(works):
    out = []
    for key in sorted(works):
        w = works[key]
        fields = [
            ("author", " and ".join(w.get("authors", []))),
            ("title", w.get("title")),
            ("year", w.get("year")),
            ("journal" if w.get("kind") == "paper" else "howpublished", w.get("container")),
            ("volume", w.get("volume")),
            ("number", w.get("issue")),
            ("pages", w.get("pages")),
            ("publisher", w.get("publisher")),
            ("edition", w.get("edition")),
            ("doi", w.get("doi")),
            ("url", w.get("url")),
            ("note", f"checked: {w.get('checked', 'no')}"),
        ]
        out.append(f"@{BIB_TYPE.get(w.get('kind'), 'misc')}{{{key},")
        for name, value in fields:
            if value not in (None, ""):
                out.append(f"  {name} = {{{bib_escape(value)}}},")
        out.append("}")
        out.append("")
    return "\n".join(out)


def citation(w):
    authors = "; ".join(w.get("authors", [])) or "no author"
    parts = [f"{authors} ({w.get('year', 'n.d.')}). {w.get('title', '')}."]
    for key in ("container", "volume", "issue", "pages", "publisher", "edition"):
        if w.get(key):
            parts.append(f"{key} {w[key]}.")
    if w.get("doi"):
        parts.append(f"DOI {w['doi']}.")
    if w.get("url"):
        parts.append(str(w["url"]))
    return " ".join(parts)


def make_page(works, entries, gaps, public):
    out = ["# Bibliography", "", "Generated by `tools/bibliography.py --write`. Do not edit by hand.", ""]
    total, complete = counts(entries, gaps, public)
    out.append(
        f"{total} public functions; {complete} complete; {total - complete} in the gap list "
        "(`docs/missing-citations.txt`)."
    )
    out.append("")
    for key in sorted(works):
        w = works[key]
        out.append(f"## {key}")
        out.append("")
        out.append(citation(w))
        out.append("")
        out.append(f"Kind: {w.get('kind')}. Data checked: {w.get('checked', 'no')}.")
        out.append("")
        users = []
        for name in sorted(entries):
            for ref in entries[name].get("refs", []):
                if ref.get("work") == key:
                    word = READ_WORDS.get(ref.get("read"), "unknown")
                    via = f" ({ref['via']})" if ref.get("read") == "via" else ""
                    users.append(
                        f"- `{name}`: {ref.get('role')}, locator {ref.get('locator')}; {word}{via}."
                    )
        out.extend(users or ["No function uses this work yet."])
        out.append("")
    return "\n".join(out)


def counts(entries, gaps, public):
    complete = 0
    for name in public:
        key = covered(name, entries)
        if key and ((key in entries and key.endswith("::*")) or is_complete(key, entries)):
            complete += 1
    return len(public), complete


def rustdoc_lines(name, entry, works, gaps):
    lines = ["# References", ""]
    kind = entry["kind"]
    if kind == "same-as":
        lines.append(f"- Same as `{entry.get('of')}` ({kind}).")
        return lines
    method = entry.get("method", "")
    lines.append(f"- Method: `{method}` ({kind}).")
    refs = entry.get("refs", [])
    if not refs:
        lines.append("- Sources: none needed; see the method section.")
    for ref in refs:
        w = works.get(ref.get("work"), {})
        first = (w.get("authors") or ["no author"])[0]
        word = READ_WORDS.get(ref.get("read"), "unknown")
        lines.append(
            f"- Source: {first} ({w.get('year', 'n.d.')}), {w.get('title', '')}; "
            f"{ref.get('role')}; locator {ref.get('locator')}; {word}."
        )
    if name in gaps:
        lines.append(f"- Gap: {gaps[name]}")
    if entry.get("note"):
        lines.append(f"- Note: {entry['note']}")
    return lines


def update_rust(path, module, entries, works, gaps):
    text = path.read_text()
    lines = text.split("\n")
    todo = []
    for idx, indent, name in scan(text):
        key = covered(f"{module}::{name}", entries)
        if key and not key.endswith("::*"):
            todo.append((idx, indent, f"{module}::{name}", key))
    for idx, indent, full, key in reversed(todo):
        top = idx
        while top > 0 and lines[top - 1].strip().startswith("#["):
            top -= 1
        start = top
        while start > 0 and lines[start - 1].strip().startswith("///"):
            start -= 1
        if start == top:
            continue  # no doc block: the missing-docs lint reports it
        pad = " " * indent
        for j in range(start, top):
            if lines[j].strip() == "/// # References":
                del lines[j:top]
                top = j
                break
        while top > start and lines[top - 1].strip() == "///":
            del lines[top - 1]
            top -= 1
        block = [f"{pad}///"] + [
            (f"{pad}/// {x}" if x else f"{pad}///")
            for x in rustdoc_lines(full, entries[key], works, gaps)
        ]
        lines[top:top] = block
    return "\n".join(lines)


def readme_block(entries, gaps, public):
    total, complete = counts(entries, gaps, public)
    return (
        f"{README_START}\n"
        f"Sources and methods: {complete} of {total} public functions are complete in the register; "
        f"{total - complete} are in the gap list. See [docs/pages/bibliography.md](docs/pages/bibliography.md).\n"
        f"{README_END}"
    )


def generate(root, public, entries, works, gaps):
    out = {
        "docs/bibliography/works.bib": make_bib(works),
        "docs/pages/bibliography.md": make_page(works, entries, gaps, public) + "\n",
    }
    for path in sorted((root / "src").glob("*.rs")):
        out[str(path.relative_to(root))] = update_rust(path, path.stem, entries, works, gaps)
    for rel, module in EXTRA_FILES:
        if not (root / rel).exists():
            continue
        out[rel] = update_rust(root / rel, module, entries, works, gaps)
    readme = root / "README.md"
    if readme.exists():
        text = readme.read_text()
        block = readme_block(entries, gaps, public)
        if README_START in text and README_END in text:
            head, _, rest = text.partition(README_START)
            _, _, tail = rest.partition(README_END)
            text = head + block + tail
        else:
            text = text.rstrip("\n") + "\n\n" + block + "\n"
        out["README.md"] = text
    return out


# ---------------------------------------------------------------- main


def main(argv):
    parser = argparse.ArgumentParser(description=(__doc__ or "bibliography check").split("\n")[0])
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--check", action="store_true")
    mode.add_argument("--write", action="store_true")
    parser.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    args = parser.parse_args(argv)
    root = Path(args.root)
    errors = []
    public, entries, works, gaps = validate(root, errors)
    if args.write:
        if errors:
            print("\n".join(errors), file=sys.stderr)
            print("bibliography: fix the register first; nothing written", file=sys.stderr)
            return 1
        for rel, text in generate(root, public, entries, works, gaps).items():
            target = root / rel
            if not target.exists() or target.read_text() != text:
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_text(text)
        return 0
    if not errors:
        for rel, text in generate(root, public, entries, works, gaps).items():
            target = root / rel
            if not target.exists() or target.read_text() != text:
                errors.append(
                    f"{rel}: differs from the output of --write; run `python3 tools/bibliography.py --write`"
                )
    if errors:
        print("\n".join(errors), file=sys.stderr)
        print(f"bibliography: {len(errors)} problem(s)", file=sys.stderr)
        return 1
    total, complete = counts(entries, gaps, public)
    print(f"bibliography: ok, {complete} of {total} public functions complete")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
