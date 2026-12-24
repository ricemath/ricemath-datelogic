#!/usr/bin/env bash
# Run the specification.
# Usage: spec/run.sh [pytest arguments]
#   --only PATTERN  only the matching feature files, for example "calendar/*"
#   BDD_ADAPTER  command of the adapter; default: the debug binary of this repository
#   BDD_JOBS     number of parallel test processes; default: 12
#   BDD_VENV     folder of the Python environment
set -euo pipefail
cd "$(dirname "$0")"
venv="${BDD_VENV:-$HOME/.cache/ricemath-datelogic-spec-venv}"
if [ ! -x "$venv/bin/pytest" ]; then
  uv venv -q "$venv"
  VIRTUAL_ENV="$venv" uv pip install -q -r requirements.txt
fi
exec "$venv/bin/pytest" -n "${BDD_JOBS:-12}" "$@"
