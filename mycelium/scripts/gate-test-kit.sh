# shellcheck shell=bash
# What the merge gate's tests share, sourced once each has named ${gate}:
# a folder of their own for the repositories they make, a git that reads
# no one's settings, the checks kept as passed at a head or at main,
# whether the gate merged or refused one, saying what, and an end saying
# if any case failed.

: "${gate:?Name the gate before sourcing gate-test-kit.sh}"
# What a shell may hold of where a repository lies, as git gives a
# hook, is set aside before any repository is made here: with it
# held, each commit and checkout below would be made in the
# repository the shell names, not in the one a test made.
git_own=$(git rev-parse --local-env-vars)
while IFS= read -r git_name; do
  [[ -z ${git_name} ]] || unset "${git_name}"
done <<< "${git_own}"
unset git_own git_name
work=$(mktemp -d)
trap 'rm -rf "${work}"' EXIT
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=gate GIT_AUTHOR_EMAIL=gate@example.org
export GIT_COMMITTER_NAME=gate GIT_COMMITTER_EMAIL=gate@example.org
# The folder the gate is told to read holds a space in its name, so
# each sentence of the gate's that says the folder is asked for with
# the space marked: `kept_said` is the folder as the gate says it,
# spelled here by hand, for the tests that source this.
export MERGE_GATE_PASSED="${work}/kept here" kept_said="${work}/kept\\ here"
mkdir "${MERGE_GATE_PASSED}"
failed=0
# What a case puts ahead of the commit it asks the gate about, as `--after`.
gate_flag=${gate_flag:-}

# Where GATE_TEST_UNDER names a folder, every case is asked of a crate
# that lies under that folder of its repository, with a file beside
# the folder that each commit `commit` makes changes: the gate is a
# copy whose one word for the crate's folder names it, and each
# repository a test makes is entered by `into`, as
# crate-under-kit.sh says.
# shellcheck source=scripts/crate-under-kit.sh
source "$(dirname "${BASH_SOURCE[0]}")/crate-under-kit.sh"
gate=$(tried_copy "${gate}")

# A commit of what's staged here, its words added to a file of its own so
# no two are alike, said as its sha.
commit() {
  echo "$1" >> said
  git add said
  beside_crate "$1"
  git commit -q -m "$1"
  git rev-parse HEAD
}

# The checks a merge waits for, and those left for main, as the gate
# lists them.
waited_for=(agents-cargo-goes-through-nix-offload counts-name-their-lines
  counts-only-fall markdown-is-clean merge-gate-fits-the-tree merge-gate-holds
  mycelium-passes-clippy mycelium-type-checks-for-a-mac names-stay-out
  nix-is-clean protocol-reads-as-one rust-is-formatted toml-is-clean
  tree-keeps-its-rules)
left_for_main=(mycelium mycelium-as-shipped mycelium-needs-no-libraries
  mycelium-tests-pass-in-dev)

# Each check named after `sha` and `but` kept as passed at `sha`, but
# those `but` names, a word each. A name `but` gives that isn't among
# them ends the test, since the case that named it would then leave
# nothing out and pass for another reason.
keep() {
  local sha=$1 but=$2 check name
  shift 2
  for name in ${but}; do
    if [[ " $* " != *" ${name} "* ]]; then
      echo "FAIL ${name} isn't a check kept at ${sha:0:12}, so it can't be left out" >&2
      exit 1
    fi
  done
  for check in "$@"; do
    if [[ " ${but} " != *" ${check} "* ]]; then
      printf '{"check":"checks.x86_64-linux.%s","dir":null}\n' "${check}"
    fi
  done > "${MERGE_GATE_PASSED}/${sha}"
}

# A head as one arrives to merge: every check a merge waits for kept as
# passed at a commit, but the ones named, and none of those left for
# main, which nothing builds before it lands.
pass() {
  local sha=$1
  shift
  keep "${sha}" "$*" "${waited_for[@]}"
}

# Main once its release builds ran: every Linux check kept as passed at
# a commit, but the ones named.
pass_as_main() {
  local sha=$1
  shift
  keep "${sha}" "$*" "${waited_for[@]}" "${left_for_main[@]}"
}

# Whether the gate let `sha` merge (`merges`) or refused it (`refuses`),
# and said `words`. Where gate_flag is set, as `--after`, the gate is asked
# that of `sha` instead: whether main there may be taken.
expect() {
  local meant=$1 sha=$2 words=$3 why=$4 said code=0
  said=$(bash "${gate}" ${gate_flag:+"${gate_flag}"} "${sha}" 2>&1) || code=$?
  local did=merges
  ((code == 0)) || did=refuses
  # A refusal is the gate's own only where it ends 1 or 3: any other
  # end is of something that failed under it, which judged nothing.
  ((code == 0 || code == 1 || code == 3)) || did="ends ${code}"
  if [[ ${did} != "${meant}" || ${said} != *"${words}"* ]]; then
    echo "FAIL ${why}: it ${did}, saying: ${said}" >&2
    failed=1
  fi
}

# What the gate says of `sha` asked only what tests it owes, as making
# a train asks of the tip it has laid: `owes none` where it ends 0 and
# how it ended where it doesn't, with `words` among what it said, which
# is left in `said`.
owed() {
  local meant=$1 sha=$2 words=$3 why=$4 code=0
  said=$(bash "${gate}" --owes "${sha}" 2>&1) || code=$?
  local did="owes none"
  ((code == 0)) || did="ends ${code}"
  if [[ ${did} != "${meant}" || ${said} != *"${words}"* ]]; then
    echo "FAIL ${why}: it ${did}, saying: ${said}" >&2
    failed=1
  fi
}

# Ends the test, failing if any case did.
finish() {
  exit "${failed}"
}
