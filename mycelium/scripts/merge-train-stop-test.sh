#!/usr/bin/env bash
# The train's cases of a landing stopped by its word, in a repository
# of its own made here: `stop` takes down origin's branch landing/TIP
# and reads it back gone, and a landing whose own word is gone, or
# can't be read, pushes nothing. The rest of the train's cases are in
# merge-train-test.sh, which is long and makes its own.
#
#   merge-train-stop-test.sh GATE TRAIN COUNTS STOP
set -euo pipefail

usage="merge-train-stop-test.sh GATE TRAIN COUNTS STOP"
gate=$(realpath "${1:?Name the gate: ${usage}}")
train=$(realpath "${2:?Name the train: ${usage}}")
counts=$(realpath "${3:?Name the counts: ${usage}}")
stop=$(realpath "${4:?Name the stop: ${usage}}")
# shellcheck source=scripts/gate-test-kit.sh
source "$(dirname "${BASH_SOURCE[0]}")/gate-test-kit.sh"
train=$(tried_copy "${train}")

# The dev shell's cargo stood in for, as in merge-train-test.sh: it
# passes whatever it is asked. Where ${work}/meanwhile stands it runs
# that first, once, so a case says what another hand does while a
# landing type-checks, after it said its word and before its push.
mkdir "${work}/checker"
printf '#!%s\n' "${BASH}" > "${work}/checker/nix"
cat >> "${work}/checker/nix" << CHECKER
[[ -e "${work}/meanwhile" ]] || exit 0
mv "${work}/meanwhile" "${work}/meanwhile-ran"
bash "${work}/meanwhile-ran" > "${work}/meanwhile-said" 2>&1 ||
  echo "ended \$?" >> "${work}/meanwhile-said"
CHECKER
chmod +x "${work}/checker/nix"
PATH="${work}/checker:${PATH}"

git init -q --bare -b main "${work}/origin.git"
git clone -q "${work}/origin.git" "${work}/tree" 2> /dev/null
into "${work}/tree"
# Main holds the counts' rule, the gate and the stop, as mycelium's
# does: the train runs main's copy of each.
mkdir nix src scripts
cp "${counts}" nix/counts.sh
cp "${gate}" scripts/merge-gate.sh
cp "${stop}" scripts/merge-train-stop.sh
git add nix src scripts
base=$(commit first)
git push -q origin HEAD:main
# Another checkout of origin, which holds no tip made in the first: a
# stop is run from wherever its writer stands.
git clone -q "${work}/origin.git" "${work}/elsewhere" 2> /dev/null

# What `train` said and did, as `expect` judges the gate.
rode() {
  local meant=$1 words=$2 why=$3
  shift 3
  local code=0
  said=$(bash "${train}" "$@" 2>&1) || code=$?
  local did=goes
  ((code == 0)) || did=refuses
  if [[ ${did} != "${meant}" || ${said} != *"${words}"* ]]; then
    echo "FAIL ${why}: it ${did}, saying: ${said}" >&2
    failed=1
  fi
}

# What the train's stop of the tip `$4` ended as and said, run where
# it stands.
stopped() {
  local meant=$1 words=$2 why=$3 code=0
  said=$(bash "${train}" stop "$4" 2>&1) || code=$?
  if [[ ${code} != "${meant}" || ${said} != *"${words}"* ]]; then
    echo "FAIL ${why}: it ended ${code}, saying: ${said}" >&2
    failed=1
  fi
}

# Whether origin's `ref` points at `want`, or is listed nowhere where
# `want` is nothing, as `why` says it should.
points() {
  local ref=$1 want=$2 why=$3 line
  line=$(git ls-remote origin "${ref}")
  if [[ ${line%%$'\t'*} != "${want}" ]]; then
    echo "FAIL ${why}: ${ref} is at ${line:-nothing}" >&2
    failed=1
  fi
}

# A train of one head off `$1` adding a file named `$2`, every check
# a merge waits for passed at its tip, and main then moved on from
# `$1` by a change of its own: `tip` is the train's and `west` is
# main. Landed, it is made again, so its landing says its word.
passed_then_moved() {
  git checkout -q -b "$2" "$1"
  echo "$2" > "$2"
  git add "$2"
  git commit -q -m "$2"
  local head
  head=$(git rev-parse HEAD)
  rode goes "riding" "a train is made that main will move under" make "${head}"
  tip=${said##*$'\n'}
  if ! git cat-file -e "${tip}^{commit}" 2> /dev/null; then
    echo "FAIL making a train says its tip last, not: ${said}" >&2
    exit 1
  fi
  pass "${tip}"
  git checkout -q -B mover "$1"
  west=$(commit "moved past ${1:0:12}")
  git push -q origin HEAD:main
}

# What the hand a case names by ${work}/meanwhile said, and that it
# was run at all: a case whose landing never asked cargo would pass
# with nothing done between its word and its push.
meanwhile_said() {
  local heard=""
  [[ ! -e ${work}/meanwhile-said ]] || heard=$(< "${work}/meanwhile-said")
  if [[ -e ${work}/meanwhile || ${heard} != *"$1"* ]]; then
    echo "FAIL $2: the hand at work as the landing type-checked said:" \
      "${heard:-nothing, and never ran}" >&2
    failed=1
  fi
  rm -f "${work}/meanwhile" "${work}/meanwhile-ran" "${work}/meanwhile-said"
}

# A word that stands is taken down and read back gone, from a
# checkout that never saw the tip. Until the change after 12 December
# 2026's that brought `stop`, the train had no such verb, and a
# writer took the word down by hand or not at all.
passed_then_moved "${base}" first-stopped
git push -q origin "${tip}:refs/heads/landing/${tip}"
cd "${work}/elsewhere"
stopped 0 "landing/${tip:0:12} is taken down: read back, origin lists it no more." \
  "a word that stands is taken down from another checkout" "${tip}"
if git cat-file -e "${tip}^{commit}" 2> /dev/null; then
  echo "FAIL and the checkout it ran from holds no tip, so the case" \
    "asked a stop of one that never saw it" >&2
  failed=1
fi
into "${work}/tree"
points "refs/heads/landing/${tip}" "" "and origin lists the word no more"

# No word is nothing to take down, and nothing is said to be stopped:
# a landing that has said none isn't reached, so it ends neither well
# nor as a refusal.
stopped 2 "origin holds no branch landing/${tip:0:12}, so nothing was taken down and nothing is said to be stopped." \
  "a stop of a tip no landing has said a word of ends 2" "${tip}"

# A branch under landing/ that stands at another commit is no
# landing's word, and may be its pusher's only copy: it is left.
git push -q origin "+${base}:refs/heads/landing/${tip}"
stopped 1 "stands at ${base:0:12}, not at the commit it is named by, so it is no landing's word: it is left" \
  "a branch not named by the commit it stands at is left" "${tip}"
points "refs/heads/landing/${tip}" "${base}" "and it stands where it stood"
git push -q origin --delete "refs/heads/landing/${tip}"

# What is no whole id names no word.
stopped 1 "what was given is no whole id, so nothing was taken down" \
  "a stop of a short id is refused" "${tip:0:12}"
stopped 1 "what was given is no whole id, so nothing was taken down" \
  "a stop of a branch's name is refused" "landing/${tip}"

# A delete origin refuses leaves the word standing, and the stop says
# so, by the ref's whole name and where origin lists it: ending well
# there would tell a writer its head stays out when a landing may
# still carry it.
git push -q origin "${tip}:refs/heads/landing/${tip}"
printf '#!%s\n' "${BASH}" > "${work}/origin.git/hooks/update"
echo 'echo "no branch goes from here" >&2; exit 1' >> "${work}/origin.git/hooks/update"
chmod +x "${work}/origin.git/hooks/update"
stopped 1 "origin still lists refs/heads/landing/${tip} at ${tip}" \
  "a delete origin refuses is said as the word still standing" "${tip}"
points "refs/heads/landing/${tip}" "${tip}" "and the word stands"
rm "${work}/origin.git/hooks/update"

# An origin that can't be read says nothing of the word, so nothing is
# said to be stopped.
mv "${work}/origin.git" "${work}/origin-away.git"
stopped 1 "couldn't be read, so nothing was taken down and nothing is stopped:" \
  "a stop that can't read origin ends 1" "${tip}"
mv "${work}/origin-away.git" "${work}/origin.git"
git push -q origin --delete "refs/heads/landing/${tip}"

# A landing whose word is taken down as it type-checks pushes
# nothing, whoever took it down and from wherever: until the change
# after 12 December 2026's that brought `stop` it read only the words
# it carried, and landed its own head with its word gone.
printf 'cd %q && bash %q stop %s\n' "${work}/elsewhere" "${train}" "${tip}" \
  > "${work}/meanwhile"
rode refuses "was taken down" \
  "a landing stopped as it type-checks doesn't land" land "${tip}"
meanwhile_said "is taken down: read back, origin lists it no more." \
  "and the stop that reached it ended well"
points refs/heads/main "${west}" "and main stays where it was"
last=${said##*$'\n'}
if [[ ${last} != *"landing/${tip:0:12}, was taken down"*"nothing landed and nothing was pushed to main"* ]]; then
  echo "FAIL and the landing's last line says its word was taken down" \
    "and that nothing landed: ${last}" >&2
  failed=1
fi
if [[ ${said} != *"stop ${tip}"* ]]; then
  echo "FAIL and as it said its word it said how to stop it, by the" \
    "whole id: ${said}" >&2
  failed=1
fi

# A landing that can't read its own word just before its push pushes
# nothing either, and says why last, with the same landing as what
# works: pushed on a word unread, a head stopped a moment before
# would land.
printf 'mv %q %q\n' "${work}/origin.git" "${work}/origin-away.git" \
  > "${work}/meanwhile"
rode refuses "couldn't be read:" \
  "a landing that can't read its own word doesn't land" land "${tip}"
meanwhile_said "" "and origin went away as it type-checked"
mv "${work}/origin-away.git" "${work}/origin.git"
points refs/heads/main "${west}" "and main stays where it was"
last=${said##*$'\n'}
if [[ ${last} != *"landing/${tip:0:12}, couldn't be read: "*"Nothing landed and nothing was pushed to main: land ${tip} again."* ]]; then
  echo "FAIL and its last line says its word couldn't be read, why, that" \
    "nothing landed and to land the same tip again: ${last}" >&2
  failed=1
fi

# A word moved to another commit is no longer this landing's, and the
# landing says that, not that it was taken down: it pushes nothing,
# and leaves the branch, which may be its pusher's only copy. Until
# the change after 12 December 2026's that reads a merge's address it said of a branch
# still standing that it was taken down.
printf 'cd %q && git push -q origin +%s:refs/heads/landing/%s\n' \
  "${work}/elsewhere" "${base}" "${tip}" > "${work}/meanwhile"
rode refuses "no longer stands at its tip" \
  "a landing whose word was moved doesn't land" land "${tip}"
meanwhile_said "" "and the word was moved as it type-checked"
points refs/heads/main "${west}" "and main stays where it was"
points "refs/heads/landing/${tip}" "${base}" "and the branch is left"
if [[ ${said} == *"was taken down"* ]]; then
  echo "FAIL and it doesn't say a branch that stands was taken down:" \
    "${said}" >&2
  failed=1
fi
git push -q origin --delete "refs/heads/landing/${tip}"

# The same landing run again lands, and takes its word down as it
# ends: nothing asked of its own word keeps a landing nobody stopped
# from main.
rode goes "main is now" "the same landing run again lands" land "${tip}"
points "refs/heads/landing/${tip}" "" "and its word is down as it ends"
now=$(git ls-remote origin refs/heads/main)
if [[ ${now} == "${west}"$'\t'* ]]; then
  echo "FAIL and main moved to it: ${said}" >&2
  failed=1
fi

finish
