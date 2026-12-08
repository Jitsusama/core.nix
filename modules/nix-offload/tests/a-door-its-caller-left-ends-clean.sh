#!/usr/bin/env bash
# Runs a door's own daemon command over a store of its own, with nothing
# to read, which is what a caller that left before a word leaves it, and
# fails unless the daemon ends with a code the door's unit counts a clean
# end. That the same command answers a caller who stays is the trust
# test's to prove, run beside this one.
#
# Arguments: the codes the unit counts clean beside 0, as one word with
# spaces between, then the door's command, word by word.
set -euo pipefail

clean=$1
shift
here=$(mktemp -d)
trap 'rm -rf -- "${here}"' EXIT

ended=0
HOME=${here} NIX_REMOTE="local?root=${here}/store" NIX_CONF_DIR=${here} \
  "$@" </dev/null >/dev/null 2>"${here}/said" || ended=$?

if [[ ${ended} != 0 && " ${clean} " != *" ${ended} "* ]]; then
  printf 'a-door-its-caller-left-ends-clean: its daemon ended with %s, ' "${ended}" >&2
  printf 'which its unit counts a failure (clean beside 0: "%s"), saying:\n' "${clean}" >&2
  cat -- "${here}/said" >&2
  exit 1
fi
