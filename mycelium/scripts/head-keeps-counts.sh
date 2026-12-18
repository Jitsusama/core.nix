#!/usr/bin/env bash
# What this checkout adds to the counts that only fall (nix/counts.sh),
# asked by a head's writer before a push: a line in a list of what
# waits, a comment naming a day in the crate's Rust, a time word or a
# line of prose past 72 characters on a page, a code file past 800
# lines that grows or arrives. The checkout is held to the commit
# it shares with main, its merge base, and never to main as it is now:
# held to main, each line main dropped since the head was cut reads as
# one the head added, in files it never touched, and the head is
# replayed onto main for a refusal no gate would make. The merge gate
# judges the commit a head lands as (`merge-gate.sh --lists`, which
# merge-net's ready asks), and there a file the head never touched is
# as main has it. Held to its base, a head is told what it adds itself,
# by the checkout's own copy of the rule, uncommitted work with it.
#
# It is a writer's tool and no gate: nothing reads how it ends, and it
# says so with its yes. Main is read by the name it was last fetched
# into, and nothing is fetched: a name older than the head's cut still
# names a commit both hold. It ends 0 where the checkout adds nothing,
# 1 where it adds a counted line, each said in the rule's own words, 2
# given a word, and 4 where it judged nothing, having found no commit
# the two share. The rule calls the tree it is held to main's, so a
# refusal closes on which commit that was.
#
#   head-keeps-counts.sh
set -euo pipefail

if (($# != 0)); then
  echo "head-keeps-counts.sh takes no word, and was given: $*" >&2
  exit 2
fi
cd "$(dirname "${BASH_SOURCE[0]}")/.."
main=refs/remotes/origin/main
unshared=0
base=$(git merge-base "${main}" HEAD) || unshared=$?
if ((unshared)); then
  echo "head-keeps-counts.sh: git, which ended ${unshared}, names no commit this checkout" \
    "shares with ${main}, so nothing was judged: fetch main into that name, in a checkout" \
    "that holds its history whole, and ask again." >&2
  exit 4
fi
# The crate's folder at that commit, and no more: git archives the
# folder it is asked in, each path said from it.
was=$(mktemp -d)
trap 'rm -rf "${was}"' EXIT
git archive "${base}" | tar -x -C "${was}"
ended=0
# Asked outside any condition, so a rule that can't read the tree ends
# this in its own words.
grown=$(bash nix/counts.sh --name-grown "${was}")
if [[ -n ${grown} ]]; then
  echo "${grown}" >&2
  echo "head-keeps-counts.sh: this checkout lengthens a code file past 800 lines, or brings" \
    "one: above, each with its lines before, at ${base:0:12}, the commit this checkout shares" \
    "with main, and after, here. Move at least after less before lines out of each, into a" \
    "file of its own: the gate lets none grow." >&2
  ended=1
fi
bash nix/counts.sh --against "${was}" || ended=$?
if ((ended)); then
  echo "head-keeps-counts.sh: what is said of main above is said of ${base:0:12}, the commit" \
    "this checkout shares with main, and not of main as it is now." >&2
  exit "${ended}"
fi
echo "head-keeps-counts.sh: over ${base:0:12}, the commit it shares with main, this checkout" \
  "adds nothing to the counts that only fall. That is no yes of the gate, which judges the" \
  "commit this head lands as, where merge-net's ready asks it."
