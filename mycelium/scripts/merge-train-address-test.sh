#!/usr/bin/env bash
# The train's cases of the address a merge bears, in a repository of
# its own made here: a merge is made under the one address its head's
# own commits bear, author's and committer's alike, or not at all. The
# rest of the train's cases are in merge-train-test.sh, which is long
# and makes its own.
#
#   merge-train-address-test.sh GATE TRAIN COUNTS
set -euo pipefail

usage="merge-train-address-test.sh GATE TRAIN COUNTS"
gate=$(realpath "${1:?Name the gate: ${usage}}")
train=$(realpath "${2:?Name the train: ${usage}}")
counts=$(realpath "${3:?Name the counts: ${usage}}")
# shellcheck source=scripts/gate-test-kit.sh
source "$(dirname "${BASH_SOURCE[0]}")/gate-test-kit.sh"
train=$(tried_copy "${train}")

# The dev shell's cargo stood in for, as in merge-train-test.sh: it
# passes whatever it is asked.
mkdir "${work}/checker"
printf '#!%s\nexit 0\n' "${BASH}" > "${work}/checker/nix"
# Git stood in for where a case orders it: with `unread` beside it
# the read of a head's addresses ends as a broken git's would, and
# every other call is git's own.
real=$(command -v git)
cat > "${work}/checker/git" << EOF
#!${BASH}
if [[ -f ${work}/checker/unread && \$* == *--format=%ae%n%ce* ]]; then
  exit 128
fi
exec ${real} "\$@"
EOF
chmod +x "${work}/checker/nix" "${work}/checker/git"
PATH="${work}/checker:${PATH}"

git init -q --bare -b main "${work}/origin.git"
git clone -q "${work}/origin.git" "${work}/tree" 2> /dev/null
into "${work}/tree"
# Main holds the counts' rule and the gate, as mycelium's does: the
# train runs main's copy of each.
mkdir nix src scripts
cp "${counts}" nix/counts.sh
cp "${gate}" scripts/merge-gate.sh
git add nix src scripts
base=$(commit first)
git push -q origin HEAD:main

# The address every commit here bears, as the kit names it, and one
# no commit here bears.
own=${GIT_COMMITTER_EMAIL}
other=elsewhere@example.org
# What a refused merge says works: the four names a command exports.
mend="GIT_AUTHOR_NAME, GIT_AUTHOR_EMAIL, GIT_COMMITTER_NAME and GIT_COMMITTER_EMAIL"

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

# That origin holds `$1` trains, as `$2` says it should: a merge
# refused is one never made, so no train of it is pushed.
trains() {
  local listed count=0
  listed=$(git ls-remote origin 'refs/heads/train/*')
  [[ -z ${listed} ]] || count=$(wc -l <<< "${listed}")
  if ((count != $1)); then
    echo "FAIL $2: origin holds ${count} trains: ${listed}" >&2
    failed=1
  fi
}

# A head of one commit off `$1` adding a file named `$2`, said as its
# sha, under the address the shell names as it is called.
head_of() {
  git checkout -q -b "$2" "$1"
  echo "$2" > "$2"
  git add "$2"
  git commit -q -m "$2"
  git rev-parse HEAD
}

# A merge the committer's address would differ on isn't made. Until
# the change after 12 December 2026's that reads the address, the
# train asked nothing of it: a landing run where the machine's own
# git names another address put its merge on main under that one.
plain=$(head_of "${base}" plain)
export GIT_COMMITTER_EMAIL=${other}
rode refuses "would write the merge of ${plain:0:12} under another address than its own commits bear" \
  "a merge its committer's address differs on isn't made" make "${plain}"
export GIT_COMMITTER_EMAIL=${own}
trains 0 "and no train of it is pushed"
if [[ ${said} != *"${mend}"* || ${said} != *"git log -1 --format='%an <%ae>' ${plain}"* ]]; then
  echo "FAIL and it says the mend whole, the four names to export and" \
    "the call that says what they hold: ${said}" >&2
  failed=1
fi
if [[ ${said} == *"${own}"* || ${said} == *"${other}"* ]]; then
  echo "FAIL and it prints no address, only the call that reads one:" \
    "${said}" >&2
  failed=1
fi

# Nor one the author's address alone would differ on.
export GIT_AUTHOR_EMAIL=${other}
rode refuses "would write the merge of ${plain:0:12} under another address than its own commits bear" \
  "a merge its author's address differs on isn't made" make "${plain}"
export GIT_AUTHOR_EMAIL=${own}
trains 0 "and no train of it is pushed"

# A head whose commits bear two addresses has no one address a merge
# could bear, so none is made of it, whichever the checkout writes.
git checkout -q plain
export GIT_AUTHOR_EMAIL=${other}
mixed=$(commit "written under another address")
export GIT_AUTHOR_EMAIL=${own}
rode refuses "the commits of ${mixed:0:12} bear more than one address" \
  "a head of two addresses isn't merged" make "${mixed}"
trains 0 "and no train of it is pushed"
if [[ ${said} != *"git log --format='%h %ae %ce' ${base:0:12}..${mixed:0:12}"* ]]; then
  echo "FAIL and it says the call that names each commit's: ${said}" >&2
  failed=1
fi

# A head whose commits git can't read bears an address nobody read,
# so no merge of it is made: a read that failed is no empty range.
# Until the change after 12 December 2026's that tells the two apart
# such a head was merged unheld, as one that brings no commit is.
touch "${work}/checker/unread"
rode refuses "git could not read the commits of ${plain:0:12}" \
  "a head whose commits can't be read isn't merged" make "${plain}"
rm "${work}/checker/unread"
trains 0 "and no train of it is pushed"

# A head of another address, whole, is merged by a checkout that
# writes that one: the train holds a merge to its head, and which
# address main's heads bear is the writers' gate's to say.
export GIT_AUTHOR_EMAIL=${other} GIT_COMMITTER_EMAIL=${other}
theirs=$(head_of "${base}" theirs)
rode goes "riding ${theirs:0:12}" \
  "a head of another address is merged under that one" make "${theirs}"
export GIT_AUTHOR_EMAIL=${own} GIT_COMMITTER_EMAIL=${own}
trains 1 "and its train is pushed"

# A landing that lays its tip again makes a merge, so it reads the
# address as the making did: under another, nothing lands, and under
# the head's own the same landing lands.
rode goes "riding ${plain:0:12}" "a train is made that main will move under" \
  make "${plain}"
tip=${said##*$'\n'}
if ! git cat-file -e "${tip}^{commit}" 2> /dev/null; then
  echo "FAIL making a train says its tip last, not: ${said}" >&2
  exit 1
fi
pass "${tip}"
git checkout -q -B mover "${base}"
west=$(commit "moved past ${base:0:12}")
git push -q origin HEAD:main
export GIT_COMMITTER_EMAIL=${other}
rode refuses "would write the merge of ${plain:0:12} under another address than its own commits bear" \
  "a landing that would write another address lands nothing" land "${tip}"
export GIT_COMMITTER_EMAIL=${own}
points refs/heads/main "${west}" "and main stays where it was"
if [[ ${said} != *"${mend}"* ]]; then
  echo "FAIL and the landing says the mend whole: ${said}" >&2
  failed=1
fi
rode goes "main is now" "the same landing under the head's own lands" \
  land "${tip}"
now=$(git ls-remote origin refs/heads/main)
if [[ ${now} == "${west}"$'\t'* ]]; then
  echo "FAIL and main moved to it: ${said}" >&2
  failed=1
fi

# A head main already holds brings no commit of its own, so it bears
# no address to hold a merge to. A landing whose tip rode two heads,
# one of them landed some other way since, with another landing's
# word standing on origin, tries its own heads on main before it
# reads that word: it ends as it did before an address was read,
# naming the tip to build, and says nothing of an address.
git fetch -q origin refs/heads/main
top=$(git rev-parse FETCH_HEAD)
held=$(head_of "${top}" held)
left=$(head_of "${top}" left)
third=$(head_of "${top}" third)
rode goes "riding ${held:0:12}" "a train of two heads is made" \
  make "${held}" "${left}"
pair=${said##*$'\n'}
pass "${pair}"
rode goes "riding ${third:0:12}" "and another's train of one" make "${third}"
lone=${said##*$'\n'}
git push -q origin "${lone}:refs/heads/landing/${lone}"
git checkout -q -B mover "${top}"
git merge -q --no-ff -m "landed some other way" "${held}"
elsewhere=$(git rev-parse HEAD)
git push -q origin HEAD:main
rode refuses "so its pass doesn't carry: build the checks at" \
  "a landing whose tip rode a head main holds since says its pass doesn't carry" \
  land "${pair}"
if [[ ${said} == *address* ]]; then
  echo "FAIL and it says nothing of an address, the held head bearing" \
    "none of its own: ${said}" >&2
  failed=1
fi
points refs/heads/main "${elsewhere}" "and main stays where it was"

finish
