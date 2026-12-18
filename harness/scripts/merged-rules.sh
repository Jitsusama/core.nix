#!/usr/bin/env bash
# The rules that read the package whole, run over a tree git made of
# main and a head: lint, the type check, knip, every test under
# tests/package and tests/core/package, and the load check.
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
# It first builds what is installed (`pnpm rebuild`). The kept run's
# install before it runs no script of what it installs, so nothing
# that builds as it installs is built yet, and every test that loads
# an extension fails for want of sqlite3's binding. Another install
# wouldn't do: pnpm finds the package up to date and runs no script.
# The gate's own run needs none of this, since it installs in a
# checkout of its own. Where the build fails no rule runs. The tools
# are the machine's own, as a kept machine's gate takes them: node,
# pnpm and a C compiler.
#
# Each rule is run by the package's own word for it, and every one
# runs whatever another found, so one run says all that is wrong. The
# tests run with no count of process files to run at once, as every
# gate run judged does, and a run that matched no test file fails.
# What they run is the merged tree's own: its package.json, its
# configs, its tests. For the type check, knip, the tests and the
# load check that is what the gate's own run trusts of a head
# (lent-check-run.sh). For lint it is more: the gate runs Biome itself
# over a change's files (merge-gate.sh), and this runs the tree's own
# word over every file.
#
# Nothing main already fails is excused here, and no failing test is
# run again, as the gate's run does both: a red may be main's own, or
# one that passes on a second go. It fails closed, back to the head
# made again on main and run whole. To tell, run the same word at
# main.
#
# What it doesn't run: the tests a change on one side reaches through
# a file the other moved, which only the whole gate on the made main
# runs, and the net after the landing.
#
# Each rule's end is said on a line that opens `merged-rules: `, which
# a kept run's result carries. It ends 0 where every rule passed,
# saying so on a line that opens `merged-rules: passed: `, without
# which a kept run leaves no line whatever the end, and 1 naming each
# that failed.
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

began=$SECONDS
pnpm rebuild
rc=$?
echo "merged-rules: the build of what is installed rc=$rc in $((SECONDS - began)) s"
[[ $rc == 0 ]] || {
  echo "merged-rules: FAILED: the build of what is installed, so no rule ran"
  exit 1
}

rule lint pnpm lint
rule "the type check" pnpm typecheck
rule knip pnpm knip
rule "every test under tests/package and tests/core/package" env -u PI_HOST_WORKERS \
  pnpm exec vitest run --project unit --project process tests/package tests/core/package
rule "the load check" pnpm load-check

if ((${#failed[@]} > 0)); then
  ran=$(listed "${failed[@]}")
  echo "merged-rules: FAILED: $ran"
  exit 1
fi
ran=$(listed "${passed[@]}")
echo "merged-rules: passed: $ran"
