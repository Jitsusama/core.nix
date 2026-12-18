#!/usr/bin/env bash
# head-keeps-counts.sh's cases, each run in a repository of its own
# making, once with the crate as the whole repository and once with it
# under a folder of a larger one: a head cut before main dropped a
# comment that names a day and shortened a long file, in files the head
# never touched, adds nothing, where the rule held to main as it is now
# refuses that very checkout; a head that adds such a comment, though
# uncommitted, is refused in the rule's words, and so is one that adds
# a time word to a page and one that lengthens a long file, each refusal closing on the commit it was
# held to; the yes says it is none of the gate's; a word given ends 2;
# a checkout that shares no commit with main, or holds no main by its
# name, ends 4 on a line of the script's own; and the folder the base
# was written out in is gone once the script ends. A run in which each
# held closes on one line that says so, for a log to be counted by; a
# run in which one failed says that case alone.
#
#   head-keeps-counts-test.sh RUN COUNTS
set -euo pipefail

usage="head-keeps-counts-test.sh RUN COUNTS"
run=$(realpath "${1:?Name the script: ${usage}}")
counts=$(realpath "${2:?Name the rule, nix/counts.sh: ${usage}}")
# What a shell may hold of where a repository lies, as git gives a
# hook, is set aside: with it held, each commit below would be made in
# the repository the shell names.
git_own=$(git rev-parse --local-env-vars)
while IFS= read -r git_name; do
  [[ -z ${git_name} ]] || unset "${git_name}"
done <<< "${git_own}"
unset git_own git_name
work=$(mktemp -d)
trap 'rm -rf "${work}"' EXIT
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=head GIT_AUTHOR_EMAIL=head@example.org
export GIT_COMMITTER_NAME=head GIT_COMMITTER_EMAIL=head@example.org
failed=0

# The script run from another folder with the words given, its scratch
# made under a folder of the case's: `code` and `said` are how it
# ended and what it said, and `left` what lies in that folder after.
asked() {
  code=0
  said=$(cd "${work}" && TMPDIR="${scratch}" bash "${crate}/scripts/head-keeps-counts.sh" \
    "$@" 2>&1) || code=$?
  left=$(ls -A "${scratch}")
}
# What a case wanted and didn't get, with how the run ended.
fail() {
  echo "FAIL ${laid}: $1: it ended ${code}, saying: ${said}" >&2
  failed=1
}
# A long file of `$1` lines that says why it is long.
long_of() {
  echo "// Long because a case needs a file past the line."
  awk -v lines="$(($1 - 1))" 'BEGIN { while (lines-- > 0) print "// A line of it." }'
}

# Every case, in a repository whose crate lies under the folder named,
# or is the repository where none is.
cases() {
  local under=$1 repo base moved orphan main_tree held=0 rule held_to yes before unjudged
  laid=${under:-the crate as the whole repository}
  repo="${work}/${under:+under}${under:-whole}"
  crate="${repo}${under:+/${under}}"
  scratch="${repo}-scratch"
  main_tree="${repo}-main"
  mkdir -p "${crate}/scripts" "${crate}/nix" "${crate}/src" "${scratch}" "${main_tree}"
  git init -q -b main "${repo}"
  cp "${run}" "${crate}/scripts/head-keeps-counts.sh"
  cp "${counts}" "${crate}/nix/counts.sh"
  cp "$(dirname "${counts}")/pages.sh" "${crate}/nix/pages.sh"
  echo "A node keeps it, and then says so." > "${crate}/README.md"
  printf '%s\n' "// Until 7 December 2026 this slept." "pub fn kept() {}" > "${crate}/src/kept.rs"
  long_of 900 > "${crate}/src/long.rs"
  git -C "${repo}" add -A
  git -C "${repo}" commit -q -m "what main and the head share"
  base=$(git -C "${repo}" rev-parse HEAD)
  # The head, cut here: a file of its own, and nothing of main's moved.
  git -C "${repo}" checkout -q -b head
  echo "pub fn own() {}" > "${crate}/src/own.rs"
  git -C "${repo}" add -A
  git -C "${repo}" commit -q -m "the head's own file"
  # Main since: the comment that named a day says it in the present,
  # and the long file is shorter.
  git -C "${repo}" checkout -q main
  printf '%s\n' "// This sleeps no longer." "pub fn kept() {}" > "${crate}/src/kept.rs"
  long_of 850 > "${crate}/src/long.rs"
  git -C "${repo}" commit -q -a -m "main drops a day and shortens a long file"
  moved=$(git -C "${repo}" rev-parse HEAD)
  git -C "${repo}" update-ref refs/remotes/origin/main "${moved}"
  git -C "${repo}" checkout -q head

  # What the cases rest on: the rule held to main as it is now refuses
  # this checkout for the line main dropped, in a file the head never
  # touched, so a yes below is the base's doing and no accident.
  (cd "${crate}" && git archive "${moved}" | tar -x -C "${main_tree}")
  rule=$(cd "${crate}" && bash nix/counts.sh --against "${main_tree}" 2>&1) || held=$?
  if [[ ${held} != 1 || ${rule} != *"src/kept.rs:1: // Until 7 December 2026 this slept."* ]]; then
    echo "FAIL ${laid}: held to main as it is now the rule refuses the head for main's dropped" \
      "line, which the cases below rest on: it ended ${held}, saying: ${rule}" >&2
    failed=1
  fi

  asked
  [[ ${code} == 0 ]] || fail "a head cut before main dropped a counted line adds nothing"
  yes="head-keeps-counts.sh: over ${base:0:12}, the commit it shares with main, this"
  [[ ${said} == "${yes} checkout adds nothing to the counts that only fall. "* ]] ||
    fail "and its yes names the commit it shares with main"
  [[ ${said} == *"That is no yes of the gate, which judges the commit this head lands as"* ]] ||
    fail "and says it is no yes of the gate"
  [[ -z ${left} ]] || fail "and the folder the base was written out in is gone"

  # A comment that names a day, added and not yet committed.
  echo "// Since 9 December 2026 this is its own." >> "${crate}/src/own.rs"
  asked
  [[ ${code} == 1 ]] || fail "a head that adds a comment naming a day is refused"
  [[ ${said} == *"src/own.rs:2: // Since 9 December 2026 this is its own."* ]] ||
    fail "the comment it adds named by its file and line"
  [[ ${said} == *"adds a comment that names a day to the crate's Rust"* ]] ||
    fail "in the rule's own words"
  [[ ${said} != *"src/kept.rs"* ]] || fail "and no line main dropped is laid to it"
  [[ ${said} != *"adds nothing"* ]] || fail "with no yes said after the refusal"
  held_to="head-keeps-counts.sh: what is said of main above is said of ${base:0:12}, the"
  [[ ${said##*$'\n'} == "${held_to} commit this checkout shares with main, and not of"* ]] ||
    fail "which closes on the commit it was held to, where the rule says main"
  [[ -z ${left} ]] || fail "and the folder is gone after a refusal too"
  git -C "${repo}" checkout -q -- .

  # A time word on a page, added and not yet committed: the base's
  # own reader of the pages counts it, and the one the page had stands.
  echo "It is kept still." >> "${crate}/README.md"
  asked
  [[ ${code} == 1 ]] || fail "a head that adds a time word to a page is refused"
  [[ ${said} == *"README.md:2: «still» in «It is kept still.»"* ]] ||
    fail "the word it adds named by its file and line"
  [[ ${said} == *"adds a time word to a page of mycelium's"* ]] || fail "in the rule's own words"
  [[ ${said} != *"README.md:1:"* ]] || fail "and the word the base holds is not laid to it"
  git -C "${repo}" checkout -q -- .

  # A long file a line longer than the base's, committed.
  echo "// One more." >> "${crate}/src/long.rs"
  git -C "${repo}" commit -q -a -m "the head lengthens a long file"
  asked
  [[ ${code} == 1 ]] || fail "a head that lengthens a long file is refused"
  [[ ${said} == *"src/long.rs: 900 before, 901 after"* ]] ||
    fail "the file said with its lines at the base, not main's, before"
  [[ ${said} == *"lengthens a code file past 800 lines, or brings one"* ]] ||
    fail "in a line of the script's own"
  before="each with its lines before, at ${base:0:12}, the commit this checkout shares"
  [[ ${said} == *"${before} with main, and after, here. "* ]] ||
    fail "that names the commit the lines before are of"
  [[ ${said##*$'\n'} == "${held_to} commit"* ]] || fail "and closes on that commit too"
  git -C "${repo}" reset -q --hard HEAD~1

  asked --against
  [[ ${code} == 2 ]] || fail "a word given ends 2"
  [[ ${said} == "head-keeps-counts.sh takes no word, and was given: --against" ]] ||
    fail "on a line that says the word"

  # A main that shares no commit with the head, and then no main by
  # its name at all: nothing is judged, and the last line is the
  # script's own.
  orphan=$(git -C "${repo}" commit-tree -m "a main of another history" "${moved}^{tree}")
  git -C "${repo}" update-ref refs/remotes/origin/main "${orphan}"
  asked
  [[ ${code} == 4 ]] || fail "a main that shares no commit with the head ends 4"
  unjudged="names no commit this checkout shares with refs/remotes/origin/main, so nothing was"
  [[ ${said##*$'\n'} == "head-keeps-counts.sh: git, which ended 1, ${unjudged} judged: "* ]] ||
    fail "on a last line of the script's own that says how git ended"
  git -C "${repo}" update-ref -d refs/remotes/origin/main
  asked
  [[ ${code} == 4 ]] || fail "a checkout that holds no main by its name ends 4"
  [[ ${said##*$'\n'} == *"git, which ended 128, ${unjudged} judged: fetch main into that"* ]] ||
    fail "on a last line that says how git ended and the way out"
}

cases ""
cases "held in/the crate"
if ((failed == 0)); then
  echo "head-keeps-counts-test: every case held"
fi
exit "${failed}"
