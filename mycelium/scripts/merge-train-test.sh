#!/usr/bin/env bash
# The cases of the script that landed heads by a train and now only
# says how a head lands: whatever it is asked it ends 2, says one
# line on stderr and nothing on stdout, and that line names the guide
# and each call of the road a writer runs where the head is checked
# out, letter for letter.
#
#   merge-train-test.sh TRAIN
set -euo pipefail

usage="merge-train-test.sh TRAIN"
train=$(realpath "${1:?Name the train: ${usage}}")
work=$(mktemp -d)
trap 'rm -rf "${work}"' EXIT
failed=0

# says WHAT [ARG...]: the script, asked so, ends 2, says nothing on
# stdout and one line on stderr, which holds each of the words below.
says() {
  local what=$1 code=0 lines words
  shift
  bash "${train}" "$@" > "${work}/out" 2> "${work}/err" || code=$?
  lines=$(wc -l < "${work}/err")
  if ((code != 2)); then
    echo "FAIL ${what}: it ended ${code}, not 2" >&2
    failed=1
  fi
  if [[ -s ${work}/out ]]; then
    echo "FAIL ${what}: it said something on stdout" >&2
    failed=1
  fi
  if ((lines != 1)); then
    echo "FAIL ${what}: it said ${lines} lines, not its one" >&2
    failed=1
  fi
  for words in "merge-train: no train lands a head for this crate" \
    "nothing was made, landed or stopped" \
    "the Gate binding of mycelium/AGENTS.md" \
    "main's copy, at the head's whole sha on a room lent for builds" \
    "where the head is checked out, \`nix-offload there --changed --here\`;" \
    "then \`merge-net needs\`, asked of a merge-net built from main;" \
    "then \`WRITERS_GATE_OUT=FOLDER merge-net ready HEAD\`, FOLDER the one" \
    "HEAD the head's whole sha; then the host's merge."; do
    if ! grep -qF -- "${words}" "${work}/err"; then
      echo "FAIL ${what}: it didn't say: ${words}" >&2
      failed=1
    fi
  done
}

head=0123456789abcdef0123456789abcdef01234567
tip=89abcdef0123456789abcdef0123456789abcdef

says "the train asked nothing says how a head lands"
says "the train asked to make a tip makes none" make "${head}"
says "the train asked to land a tip lands none" land "${tip}"
says "the train asked to stop a landing ends as it did where none stood" stop "${tip}"

if ((failed)); then
  echo "merge-train-test: FAILED" >&2
  exit 1
fi
echo "merge-train-test: all passed"
