Start: gate fails on missing mypy; inspect check_python in tools/gate.sh
- 2026-12-26T07:21:10Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: README.md, docs/bibliography/functions.toml, docs/methods/lifecycle.md, docs/methods/navigation.md, docs/methods/offset_text.md, docs/methods/one_call.md, docs/methods/parse.md, docs/methods/parse_text.md, docs/methods/partial.md, docs/methods/pattern.md, docs/methods/recurrence.md, docs/methods/serialized.md.
Fixed check_python.sh to use mypy binary; ruff-formatted gen_python.py; running gate
