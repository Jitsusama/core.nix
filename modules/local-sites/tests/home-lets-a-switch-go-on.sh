# shellcheck shell=bash
# Checks the home's step at a switch, given as a file, $1, with the folder
# of documents it names, $2: run as home-manager runs its steps, under
# `set -eu`, on a record that can't be opened, the builder says that the
# last build stays and the step after it still runs. The documents are
# moved into this folder, where such a record can be planted.
set -o errexit -o nounset -o pipefail

step=$(< "${1}")
documents=$2
if [[ ${step} != *"${documents}"* ]]; then
  echo "The home's step at a switch doesn't name its documents, ${documents}." >&2
  exit 1
fi
mkdir -p "${PWD}/sites/sites.json"
{
  echo 'set -eu'
  # home-manager's own way of running a step's command, when it isn't a dry run.
  echo 'run() { "$@"; }'
  echo "${step//"${documents}"/"${PWD}/sites"}"
  echo 'echo on > went-on'
} > switch.sh
"${BASH}" switch.sh 2> said || true
if ! grep -q "can't be opened (Is a directory), so the last build stays" said; then
  echo "The home's step didn't say its record can't be opened; it said:" >&2
  cat said >&2
  exit 1
fi
if [[ ! -e went-on ]]; then
  echo "The home's step ended the switch over a record it can't open, after saying:" >&2
  cat said >&2
  exit 1
fi
