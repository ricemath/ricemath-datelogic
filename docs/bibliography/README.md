# Sources and methods of the public functions

Every public function shows where its method comes from and how it works inside. A gap stays visible
until it is closed. `python3 -I tools/bibliography.py --check` (run by `tools/gate.sh`) tests this
register; `--write` makes the generated files.

## Files

| File | Content |
| --- | --- |
| `works.toml` | One table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book, standard, report, dataset, web, code), `authors` (list), `title`, `year`; when they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the data were checked and the date, or `"no"`. |
| `functions.toml` | One table for each public function: `["module::name"]` or `["module::Type::method"]`; `["module::Type::*"]` covers the plain accessors of a type. |
| `first-gaps.txt` | The gap names at the start. It only gets shorter. |
| `../missing-citations.txt` | `name<TAB>reason`, one line for each function that is not complete. |
| `../methods/<module>.md` | One section for each function that is not `same-as`. |
| `works.bib`, `../pages/bibliography.md`, the `# References` part of each rustdoc, one README line | Generated. Do not edit by hand. |

The name has the module first (`calendar::is_leap_year`) because plain names such as `next` occur in
several modules.

## Keys of a function entry

- `kind`: `published` (a correlation or standard), `textbook`, `derived` (this repository derives it),
  `definition` (a definition or simple helper), `algorithm`, `constants`, or `same-as` (a bulk, `_u`,
  `_into` or typed form; `of` = the plain function; no refs).
- `method`: `"docs/methods/<module>.md#<heading>"`. The heading anchor is the lower-case heading text
  with spaces changed to `-`. For a method of a type the heading is `Type method`, for example
  `calendar-new`.
- `refs`: a list of `{ work, locator, read, via, role }`. `read` is `direct`, `via` (then `via` is
  the key of the work that was read) or `none`. `role` is `formula`, `algorithm`, `constants`, `range`
  or `see-also`. A work that nobody read has `read = "none"` and `locator = "missing"`.
- `note`: a difference between a given fact and the code, or another remark.

## When is a function complete

- `definition` or `derived`: the definition, or a full derivation from stated starting equations, is
  in its method section. Fitted coefficients cannot be derived.
- Another kind: at least one ref with a locator and `read` direct or via.
- `same-as`: the plain function is complete.

A function that is not complete must be in `../missing-citations.txt` with a reason, and its name must be
in `first-gaps.txt`. A complete function must not be in the gap list.

## What the check tests

A public function with no entry and no gap line; a complete function in the gap list; a gap name that
is not in `first-gaps.txt`; a name that does not exist in `src/`; a ref to an unknown work; a missing
`via` or heading; a direct or via ref without a locator; a generated file that differs from the output
of `--write`. The page `docs/pages/functions.md` does not exist yet; the tool does not write it.

## Sources rule

Owner decision of 2026-12-25 (see `AGENTS.md`, section 1): only public academic papers, government
publications, and open source works whose licence fits MIT OR Apache-2.0. A function whose only named
source is a paid standard stays in the gap list with the reason "only a paid standard; closed by the
owner's decision of 2026-12-25". Write "the formula is published in ...".
