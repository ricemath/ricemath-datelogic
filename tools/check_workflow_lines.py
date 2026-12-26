#!/usr/bin/env python3
"""Check GitHub Actions workflow files under .github/workflows/*.yml."""

from pathlib import Path
import re
import sys

KEY_VALUE_RE = re.compile(r"^(\s*)(?:-\s+)?(run|name|uses|shell):\s*(.*)$")


def check_file(path: Path) -> list[str]:
    errors: list[str] = []
    lines = path.read_text(encoding="utf-8").splitlines()

    in_steps = False
    steps_indent = -1
    step_indent = -1
    step_keys: dict[str, int] = {}

    def flush_step() -> None:
        if "uses" in step_keys:
            for bad in ("shell", "run"):
                if bad in step_keys:
                    errors.append(
                        f"{path}:{step_keys[bad]}: step with uses: also has {bad}:"
                    )
        step_keys.clear()

    for idx, raw in enumerate(lines, start=1):
        stripped = raw.strip()
        if not stripped or stripped.startswith("#"):
            continue
        indent = len(raw) - len(raw.lstrip(" "))

        if in_steps and indent <= steps_indent and not stripped.startswith("-"):
            flush_step()
            in_steps = False
            step_indent = -1

        if stripped == "steps:":
            flush_step()
            in_steps = True
            steps_indent = indent
            step_indent = -1
            continue

        if in_steps and stripped.startswith("- ") and (
            step_indent == -1 or indent == step_indent
        ):
            flush_step()
            step_indent = indent

        m = KEY_VALUE_RE.match(raw)
        if not m:
            continue
        key = m.group(2)
        val = m.group(3).strip()

        if key in ("run", "name") and val:
            if not val.startswith(('"', "'", "|", ">")):
                if ": " in val or val.endswith(":"):
                    errors.append(
                        f"{path}:{idx}: unquoted {key}: value contains ': ' or ends with ':'"
                    )

        if in_steps and step_indent != -1 and indent >= step_indent:
            if key in ("uses", "shell", "run"):
                step_keys.setdefault(key, idx)

    flush_step()
    return errors


def main(argv: list[str]) -> int:
    paths = [Path(p) for p in argv[1:]] if len(argv) > 1 else sorted(
        Path(".github/workflows").glob("*.yml")
    )
    all_errors: list[str] = []
    for path in paths:
        all_errors.extend(check_file(path))
    for err in all_errors:
        print(err, file=sys.stderr)
    return 1 if all_errors else 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
