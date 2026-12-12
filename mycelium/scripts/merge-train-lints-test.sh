#!/usr/bin/env bash
# The train's cases of a tip made again that a lint refuses, in a
# repository of its own made here: two heads that each passed the
# gate and together break a lint, as on 11 December 2026, when one
# landing added lines to a function another had brought to its bar
# and main was red at clippy for 43 minutes. The rest of the train's
# cases are in merge-train-test.sh, which is long and makes its own.
#
#   merge-train-lints-test.sh GATE TRAIN COUNTS
set -euo pipefail

usage="merge-train-lints-test.sh GATE TRAIN COUNTS"
gate=$(realpath "${1:?Name the gate: ${usage}}")
train=$(realpath "${2:?Name the train: ${usage}}")
counts=$(realpath "${3:?Name the counts: ${usage}}")
# shellcheck source=scripts/gate-test-kit.sh
source "$(dirname "${BASH_SOURCE[0]}")/gate-test-kit.sh"
train=$(tried_copy "${train}")

# The dev shell's cargo stood in for, as in merge-train-test.sh: it
# writes how it was asked, a line an asking, in ${work}/checked, and
# passes. Where ${work}/checks stands it ends as that file's first
# line says, saying the rest, in the four ways cargo itself was
# seen to on 11 December 2026:
# - a type-check is refused by an error with a code alone, so it
#   passes a lint, as it passed the two landings of that day;
# - clippy asked as \`cargo clippy\` is answered by an alias named
#   clippy in the cargo config of the tree it stands in, which here
#   ends well whatever the tree holds, since clippy is no command
#   built into cargo; asked by its program's own name it is not;
# - clippy asked by its program's own name runs what \`CARGO\` names
#   where that is given it, which here ends well with no word, as
#   \`CARGO=true\` did, and writes that it found it in
#   ${work}/flagged; asked as \`cargo clippy\`, cargo sets the word;
# - clippy runs the compiler through a wrapper where one is named
#   for it, by \`RUSTC_WRAPPER\` or, where that isn't given, by
#   \`rustc-wrapper\` in the cargo config of the tree it stands in,
#   which here ends well with no word and writes that it found one
#   in ${work}/flagged; \`RUSTC_WRAPPER\` given empty names none;
# - clippy that finds a lander's compiler flags in what it was
#   given passes every lint, as under \`--cap-lints allow\`, and
#   writes which it found in ${work}/flagged.
mkdir "${work}/checker"
printf '#!%s\n' "${BASH}" > "${work}/checker/nix"
cat >> "${work}/checker/nix" << CHECKER
echo "\$*" >> "${work}/checked"
[[ -e "${work}/checks" ]] || exit 0
coded=""
! grep -q '^error\\[' "${work}/checks" || coded=1
case " \$* " in
  *" -c cargo check "*) [[ -n \${coded} ]] || exit 0 ;;
  *" -c cargo clippy "*)
    ! grep -q '^clippy *=' .cargo/config.toml 2> /dev/null || exit 0
    ;;
  *" -c cargo-clippy clippy "*)
    if [[ -n \${CARGO+set} ]]; then
      echo CARGO >> "${work}/flagged"
      exit 0
    fi
    wrapper="\${RUSTC_WRAPPER-unset}"
    if [[ \${wrapper} == unset ]]; then
      grep -q '^rustc-wrapper *=' .cargo/config.toml 2> /dev/null || wrapper=""
    fi
    if [[ -n \${wrapper} ]]; then
      echo RUSTC_WRAPPER >> "${work}/flagged"
      exit 0
    fi
    ;;
  *) exit 0 ;;
esac
flags="\${RUSTFLAGS+RUSTFLAGS }\${CARGO_ENCODED_RUSTFLAGS+CARGO_ENCODED_RUSTFLAGS }"
flags+="\${CARGO_BUILD_RUSTFLAGS+CARGO_BUILD_RUSTFLAGS }"
if [[ -n \${flags} ]]; then
  echo "\${flags}" >> "${work}/flagged"
  [[ -n \${coded} ]] || exit 0
fi
read -r ends < "${work}/checks"
sed 1d "${work}/checks" >&2
exit "\${ends}"
CHECKER
chmod +x "${work}/checker/nix"
PATH="${work}/checker:${PATH}"

git init -q --bare -b main "${work}/origin.git"
git clone -q "${work}/origin.git" "${work}/tree" 2> /dev/null
into "${work}/tree"
# Main holds the counts' rule, a list with one suppression waiting,
# and the gate, as mycelium's does.
mkdir nix src scripts
cp "${counts}" nix/counts.sh
cp "${gate}" scripts/merge-gate.sh
echo '#[allow(dead_code)]' > src/old.rs
printf '%s\n' "# Waiting." "src/old.rs 1" > nix/suppressions-waiting.txt
git add nix src scripts
base=$(commit first)
git push -q origin HEAD:main
laid="$(git rev-parse --path-format=absolute --git-common-dir)/merge-train-check"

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

# Whether origin's `ref` points at `want`, as `why` says it should.
points() {
  local ref=$1 want=$2 why=$3 line
  line=$(git ls-remote origin "${ref}")
  if [[ ${line%%$'\t'*} != "${want}" ]]; then
    echo "FAIL ${why}: ${ref} is at ${line:-nothing}" >&2
    failed=1
  fi
}

# A train of one head off `$1` adding a file named `$2`, and where
# `$3` is given a cargo config whose line it is, under `[alias]`
# or the heading `$4` gives, every check
# a merge waits for passed at its tip, and main then moved on from
# `$1` by a change of its own: `tip` is the train's and `west` is
# main.
passed_then_moved() {
  git checkout -q -b "$2" "$1"
  echo "$2" > "$2"
  git add "$2"
  if [[ -n ${3:-} ]]; then
    mkdir .cargo
    printf '%s\n' "${4:-[alias]}" "$3" > .cargo/config.toml
    git add .cargo
  fi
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
# Whether cargo was asked once more since this last looked, and as
# `asks` says, as `$1` says it should have been: the file of its
# askings only grows, so its last line alone would be met by an
# asking of the case before.
asked_till=0
asked_so() {
  local last="" times=0
  if [[ -e ${work}/checked ]]; then
    last=$(sed -n '$p' "${work}/checked")
    times=$(wc -l < "${work}/checked")
  fi
  if ((times != asked_till + 1)) || [[ ${last} != "${asks}" ]]; then
    echo "FAIL $1, once, as \"${asks}\": cargo was asked" \
      "$((times - asked_till)) times, last as: ${last:-nothing}" >&2
    failed=1
  fi
  asked_till=${times}
}
# Clippy is asked by its program's own name: `clippy` is no command
# built into cargo, and an alias named so in a cargo config, the
# tip's own or the checkout's, would answer in its place.
asks="develop path:${laid}/tree -c cargo-clippy clippy --color never --locked"
asks+=" --all-targets -- -D warnings"

# A tip made again that a lint refuses doesn't land: its heads and
# what main gained each passed clippy alone, at a tip of its own,
# and the type-check passes them as one. Until the change after 11
# December 2026's that asked clippy of a tip made again it landed,
# and the checks built at main were the first to say so. The words
# are clippy's own of that day, as cargo said them.
passed_then_moved "${base}" long
printf '%s\n' 101 "    Checking mycelium v0.1.0 (${laid}/tree)" \
  "error: this function has too many lines (101/100)" \
  "     --> src/node/mod.rs:24035:5" "      |" \
  "24035 | /     async fn counted(" "      | |______________^" "      |" \
  "      = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#too_many_lines" \
  "      = note: \`-D clippy::too-many-lines\` implied by \`-D warnings\`" \
  "error: could not compile \`mycelium\` (lib) due to 1 previous error" > "${work}/checks"
rode refuses "doesn't pass clippy, so nothing landed and nothing was pushed to main: the lint clippy::too-many-lines, at src/node/mod.rs:24035:5. Cargo's first word of it: error: this function has too many lines (101/100). What main gained" \
  "a tip made again that a lint refuses doesn't land, and the lint and its file are named" \
  land "${tip}"
points refs/heads/main "${west}" "and main stays where it was"
asked_so "a tip made again is asked of clippy, every target, warnings refused"
if [[ ${said} == *"build the checks at"* ]]; then
  echo "FAIL and no tip is named to build at, since the head is its" \
    "writer's to mend: ${said}" >&2
  failed=1
fi
if [[ ${said} == *"doesn't type-check"* ]]; then
  echo "FAIL and a lint's no is not said as a type's: ${said}" >&2
  failed=1
fi

# A warning of the compiler's own is refused the same, named as
# cargo names it: one head took away a function's last caller but
# one, another the last, and each built alone.
printf '%s\n' 101 "    Checking mycelium v0.1.0 (${laid}/tree)" \
  "error: function \`gone\` is never used" "  --> src/link/mod.rs:9:4" "   |" \
  "   = note: \`-D dead-code\` implied by \`-D warnings\`" \
  "error: could not compile \`mycelium\` (lib) due to 1 previous error" > "${work}/checks"
rode refuses "doesn't pass clippy, so nothing landed and nothing was pushed to main: the lint dead-code, at src/link/mod.rs:9:4. Cargo's first word of it: error: function \`gone\` is never used. What main gained" \
  "a tip made again that a compiler's warning refuses doesn't land either" land "${tip}"
points refs/heads/main "${west}" "and main stays where it was"
asked_so "a tip made again is asked of clippy again where it is landed again"

# One that doesn't compile is still said as that, with no lint
# named, whatever lint cargo notes after the error it says first.
printf '%s\n' 101 "    Checking mycelium v0.1.0 (${laid}/tree)" \
  "error[E0425]: cannot find function gone in this scope" "  --> src/link/mod.rs:3:5" \
  "error: unused variable: \`left\`" "  --> src/link/mod.rs:9:9" "   |" \
  "   = note: \`-D unused-variables\` implied by \`-D warnings\`" \
  "error: could not compile \`mycelium\` (lib) due to 2 previous errors" > "${work}/checks"
rode refuses "doesn't type-check, so nothing landed. Cargo's first word of it: error[E0425]: cannot find function gone in this scope, at src/link/mod.rs:3:5. What main gained" \
  "a tip made again that doesn't compile is said as one that doesn't type-check" land "${tip}"
if [[ ${said} == *"the lint"* ]]; then
  echo "FAIL and no lint is named for it: ${said}" >&2
  failed=1
fi
asked_so "a tip made again that doesn't compile was asked of clippy"

# Where clippy passes, the tip made again lands, asked the same way.
rm "${work}/checks"
rode goes "main is now" "a tip made again that clippy passes lands" land "${tip}"
asked_so "the tip that lands was asked of clippy the same way"
now=$(git ls-remote origin refs/heads/main)
if [[ ${now} == "${west}"$'\t'* ]]; then
  echo "FAIL and main moved to it: ${said}" >&2
  failed=1
fi

# A tip whose own tree names an alias for clippy is asked of the
# real one all the same: it doesn't compile, and it doesn't land.
# Asked as \`cargo clippy\`, as the land asked for the first change
# after 11 December 2026's that asked clippy and before it landed,
# cargo ran the alias, which ended well, and such a tip landed: a
# type-check, which no alias answers for, had refused it.
git fetch -q origin main
landed=$(git rev-parse FETCH_HEAD)
passed_then_moved "${landed}" aliased 'clippy = ["run", "--manifest-path", "x/Cargo.toml", "--"]'
printf '%s\n' 101 "    Checking mycelium v0.1.0 (${laid}/tree)" \
  "error[E0308]: mismatched types" " --> src/lib.rs:1:21" \
  "error: could not compile \`mycelium\` (lib) due to 1 previous error" > "${work}/checks"
rode refuses "doesn't type-check, so nothing landed. Cargo's first word of it: error[E0308]: mismatched types, at src/lib.rs:1:21. What main gained" \
  "a tip that names an alias for clippy and doesn't compile doesn't land" land "${tip}"
points refs/heads/main "${west}" "and main stays where it was"
asked_so "and clippy was asked by its own name"

# The lander's own compiler flags don't reach clippy: with them a
# lander could quiet every lint, and the landing's last sentence
# would say of the tip what was true of who landed it. The train
# is one whose tree names no alias, so that nothing but the flags
# is between its lint and a landing.
git fetch -q origin main
landed=$(git rev-parse FETCH_HEAD)
passed_then_moved "${landed}" quieted
printf '%s\n' 101 "    Checking mycelium v0.1.0 (${laid}/tree)" \
  "error: function \`gone\` is never used" "  --> src/link/mod.rs:9:4" "   |" \
  "   = note: \`-D dead-code\` implied by \`-D warnings\`" \
  "error: could not compile \`mycelium\` (lib) due to 1 previous error" > "${work}/checks"
RUSTFLAGS="--cap-lints allow" CARGO_ENCODED_RUSTFLAGS="--cap-lints"$'\037'"allow" \
  CARGO_BUILD_RUSTFLAGS="--cap-lints allow" \
  rode refuses "doesn't pass clippy, so nothing landed and nothing was pushed to main: the lint dead-code, at src/link/mod.rs:9:4." \
  "a lint is refused whatever compiler flags the lander holds" land "${tip}"
points refs/heads/main "${west}" "and main stays where it was"
if [[ -e ${work}/flagged ]]; then
  given=$(sed -n '$p' "${work}/flagged")
  echo "FAIL and none of the lander's flags reached cargo: it was given ${given}" >&2
  failed=1
fi
asked_so "and clippy was asked once more, by its own name"

# Nor does the lander's own word for cargo: clippy asked by its
# program's own name runs what \`CARGO\` names, so a lander that
# holds one, as a land run from inside a program cargo started
# does, would land a tip that doesn't compile where that names
# something that ends well.
rm -f "${work}/flagged"
printf '%s\n' 101 "    Checking mycelium v0.1.0 (${laid}/tree)" \
  "error[E0308]: mismatched types" " --> src/lib.rs:1:21" \
  "error: could not compile \`mycelium\` (lib) due to 1 previous error" > "${work}/checks"
CARGO=true rode refuses "doesn't type-check, so nothing landed. Cargo's first word of it: error[E0308]: mismatched types, at src/lib.rs:1:21. What main gained" \
  "a tip that doesn't compile doesn't land whatever the lander's CARGO names" land "${tip}"
points refs/heads/main "${west}" "and main stays where it was"
if [[ -e ${work}/flagged ]]; then
  given=$(sed -n '$p' "${work}/flagged")
  echo "FAIL and the lander's word for cargo didn't reach clippy: it was given ${given}" >&2
  failed=1
fi
asked_so "and clippy was asked once more, by its own name"

# Nor does a wrapper named for the compiler, by the tip's own
# tree or by the lander: one that ends well whatever it is given
# would land a tip that doesn't compile, as it would have under
# the type-check too.
rm -f "${work}/flagged"
git fetch -q origin main
landed=$(git rev-parse FETCH_HEAD)
passed_then_moved "${landed}" wrapped 'rustc-wrapper = "x/ends-well"' "[build]"
printf '%s\n' 101 "    Checking mycelium v0.1.0 (${laid}/tree)" \
  "error[E0308]: mismatched types" " --> src/lib.rs:1:21" \
  "error: could not compile \`mycelium\` (lib) due to 1 previous error" > "${work}/checks"
rode refuses "doesn't type-check, so nothing landed. Cargo's first word of it: error[E0308]: mismatched types, at src/lib.rs:1:21. What main gained" \
  "a tip that names a wrapper for the compiler and doesn't compile doesn't land" land "${tip}"
points refs/heads/main "${west}" "and main stays where it was"
asked_so "and clippy was asked by its own name"
RUSTC_WRAPPER=x/ends-well rode refuses "doesn't type-check, so nothing landed. Cargo's first word of it: error[E0308]: mismatched types, at src/lib.rs:1:21. What main gained" \
  "nor does it land where the lander names a wrapper too" land "${tip}"
points refs/heads/main "${west}" "and main stays where it was"
if [[ -e ${work}/flagged ]]; then
  given=$(sed -n '$p' "${work}/flagged")
  echo "FAIL and no wrapper reached clippy: it was given ${given}" >&2
  failed=1
fi
asked_so "and clippy was asked once more, by its own name"

finish
