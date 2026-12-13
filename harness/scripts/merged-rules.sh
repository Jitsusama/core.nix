#!/usr/bin/env bash
# The rules that read the package whole, run over a tree git made of
# main and a head: lint, the type check, knip, every test under
# tests/package and the load check.
#
#   cd PACKAGE && bash merged-rules.sh
#
# A head passes its gate on one main and merges into a later one
# where git merges it clean. Where the two moved no file both, each
# file of the tree that lands was judged by a gate, on one side or
# the other; what no gate judged is what reads those files together:
# a name one side took away and the other still asks for, an export
# the other was last to use, a count or a list a rule keeps over
# every file, two extensions that say one name. These are the rules
# that would find that, and a kept run starts them in the package of
# the merged tree's checkout, once it is installed (hgate-run.sh told
# MERGED=1), by main's copy of this file, never the head's.
#
# Each is run by the package's own word for it, as the gate runs it
# (lent-check-run.sh), and every one runs whatever another found, so
# one run says all that is wrong. The tests run with no count of
# process files to run at once, as every gate run judged does. What
# they run is the merged tree's own: its package.json, its configs,
# its tests. That is no less than a gate trusts of a head.
#
# What it doesn't run: the tests a change on one side reaches through
# a file the other moved, which only the whole gate on the made main
# runs, and the net after the landing.
#
# Each rule's end is said on a line that opens `merged-rules: `, which
# a kept run's result carries. It ends 0 where every rule passed and
# 1 naming each that failed.
set -u
passed=()
failed=()

# Runs WORDS, a command, as the rule NAME, and says how it ended.
rule() {
  local name=$1 began=$SECONDS rc
  shift
  "$@"
  rc=$?
  echo "merged-rules: $name rc=$rc in $((SECONDS - began)) s"
  if [[ $rc == 0 ]]; then passed+=("$name"); else failed+=("$name"); fi
}

# NAMES, as one line's list.
listed() {
  local list
  printf -v list '%s, ' "$@"
  echo "${list%, }"
}

rule lint pnpm lint
rule "the type check" pnpm typecheck
rule knip pnpm knip
rule "every test under tests/package" env -u PI_HOST_WORKERS \
  pnpm exec vitest run --project unit --project process --passWithNoTests tests/package
rule "the load check" pnpm load-check

if ((${#failed[@]} > 0)); then
  echo "merged-rules: FAILED: $(listed "${failed[@]}")"
  exit 1
fi
echo "merged-rules: passed: $(listed "${passed[@]}")"
