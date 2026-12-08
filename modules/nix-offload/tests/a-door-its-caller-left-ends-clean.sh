#!/usr/bin/env bash
# Runs a door's own command three ways, each over a store of its own with
# nothing to read and only the names its unit gives it, and fails unless
# each ends as a door must. As its unit starts it, which is what a caller
# gone before a word leaves it, it ends 0. Its daemon alone, without
# nix-offload before it, ends otherwise, so the door's run is seen to be
# what makes that end clean. And given a flag its daemon doesn't know, it
# ends otherwise too, so a door that can't start still fails its unit.
#
# Arguments: the door's command, word by word: nix-offload, `door`, `--`,
# then its daemon's.
set -euo pipefail

here=$(mktemp -d)
trap 'rm -rf -- "${here}"' EXIT
within=$(command -v timeout)
: >"${here}/said"

fail() {
  printf 'a-door-its-caller-left-ends-clean: %s\n' "$1" >&2
  cat -- "${here}/said" >&2
  exit 1
}

# How a command ends with nothing to read, what it said kept: 124 where it
# hasn't ended within a minute.
ended() {
  local code=0
  env -i HOME="${here}" NIX_REMOTE="local?root=${here}/store" NIX_CONF_DIR="${here}" \
    "${within}" 60 "$@" </dev/null >/dev/null 2>"${here}/said" || code=$?
  printf '%s' "${code}"
}

[[ ${2-} == door && ${3-} == -- && $# -gt 3 ]] || fail "the door isn't nix-offload's: $*"

left=$(ended "$@")
[[ ${left} == 0 ]] || fail "a caller gone before a word ended the door with ${left}, saying:"

alone=$(ended "${@:4}")
[[ ${alone} != 0 && ${alone} != 124 ]] ||
  fail "its daemon alone ended ${alone} for a caller gone, so the door makes nothing clean:"

shut=$(ended "$@" --no-such-flag)
[[ ${shut} != 0 && ${shut} != 124 ]] || fail "a door whose daemon can't start ended ${shut}:"
