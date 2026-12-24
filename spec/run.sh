#!/usr/bin/env bash
# Run the specification.
# Usage: spec/run.sh [pytest arguments]
#   --only PATTERN  only the matching feature files, for example "calendar/*"
#   BDD_ADAPTER  command of the adapter; default: the debug binary of this repository
#   BDD_JOBS     number of parallel test processes; default: 12
#   BDD_VENV     folder of the Python environment; default: one folder in ~/.cache for each
#                content of requirements.txt. The first run makes it and needs the network.
# Exit 127: the Python environment is missing and it is not possible to make it here.
set -euo pipefail
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
cd "$(dirname "$0")"
key="$(sha256sum requirements.txt | cut -c1-12)"
venv="${BDD_VENV:-$HOME/.cache/ricemath-datelogic-spec-venv-$key}"

# The file .complete is written last, so an interrupted installation is made again.
make_venv() {
  mkdir -p "$(dirname "$venv")"
  exec 9>"$venv.lock"
  flock 9
  [ -e "$venv/.complete" ] && return 0
  uv venv -q --clear "$venv"
  VIRTUAL_ENV="$venv" uv pip install -q -r requirements.txt
  touch "$venv/.complete"
  exec 9>&-
}
if [ ! -e "$venv/.complete" ]; then
  ( set -e; make_venv ) || true
  if [ ! -e "$venv/.complete" ]; then
    echo "spec/run.sh: no Python environment at $venv. Run this script one time with uv and the network." >&2
    exit 127
  fi
fi
export PYTHONDONTWRITEBYTECODE=1
exec "$venv/bin/python" -m pytest -n "${BDD_JOBS:-12}" "$@"
