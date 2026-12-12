#!/usr/bin/env bash
# The merge train's cases, in a repository of its own made here: heads
# merged onto main as one, landing only as main's own gate lets the
# train's tip, and no train made unsigned where the checkout signs. The
# gate's own cases are in merge-gate-test.sh.
#
# Long because each case makes heads, trains and mains of its own in
# that one repository, the later on what the earlier landed, and main's
# gate there is swapped as the cases go: split, each half would make
# the repository and the stand-ins again.
#
#   merge-train-test.sh GATE TRAIN COUNTS
set -euo pipefail

usage="merge-train-test.sh GATE TRAIN COUNTS"
gate=$(realpath "${1:?Name the gate: ${usage}}")
train=$(realpath "${2:?Name the train: ${usage}}")
counts=$(realpath "${3:?Name the counts: ${usage}}")
# shellcheck source=scripts/gate-test-kit.sh
source "$(dirname "${BASH_SOURCE[0]}")/gate-test-kit.sh"
train=$(tried_copy "${train}")

# The dev shell's cargo, which a landing made again asks whether its
# tip type-checks, stood in for through every case: where this runs
# there may be no nix, and a tree made here is no crate. It writes
# one line in ${work}/checked of how it was asked, where, with what
# build kept, whether it was given anything to read, whether a file
# there is dated later than the asking, in what colour its words were
# asked, and over which files, and the process holding the check's
# folder as it was asked in ${work}/held-by, with what the landing
# had said by then in ${work}/heard-as-asked where its words go to
# ${work}/heard; where ${work}/retake stands it gives the folder to
# the holder that file names, as a landing does that took this one
# for gone; where ${work}/old-mark stands it lists in
# ${work}/kept-dates each file laid for it that is dated no later
# than that mark; where ${work}/lingers stands it takes that file
# away, starts a process of its own, names itself and that process
# in ${work}/lingering, and goes on only once ${work}/lingers-ends
# stands or a minute has gone, saying in ${work}/lingered-out that
# it ended by itself; it lists origin's landing/ branches as they
# stand while it is asked in ${work}/words-as-asked; where
# ${work}/withdraws stands it takes from origin the branch that file
# names, as a landing that ends while another's cargo checks takes
# its word down, and takes the file away; then it passes,
# or where ${work}/checks-once stands takes that file away and ends
# as its first line says, saying the rest, or where
# ${work}/checks stands ends as that file's first line says, saying
# the rest.
mkdir "${work}/checker"
printf '#!%s\n' "${BASH}" > "${work}/checker/nix"
cat >> "${work}/checker/nix" << CHECKER
held=\$(printf '%s ' *)
given=something
[[ ! /dev/stdin -ef /dev/null ]] || given=nothing
dated="as laid"
: > "${work}/asked-at"
for file in *; do
  [[ ! \${file} -nt "${work}/asked-at" ]] || dated=ahead
done
echo "\$* in \${PWD} kept \${CARGO_TARGET_DIR:-nowhere} given \${given}" \\
  "dated \${dated} colour \${CARGO_TERM_COLOR:-unsaid} over \${held}" >> "${work}/checked"
readlink "\${PWD%/tree${crate_under:+/${crate_under}}}/held" > "${work}/held-by" 2> /dev/null || : > "${work}/held-by"
[[ ! -e "${work}/heard" ]] || cp "${work}/heard" "${work}/heard-as-asked"
[[ ! -e "${work}/retake" ]] || ln -sfn "\$(< "${work}/retake")" "\${PWD%/tree${crate_under:+/${crate_under}}}/held"
if [[ -e "${work}/old-mark" ]]; then
  find . -type f ! -newer "${work}/old-mark" | sort | tr '\n' ' ' > "${work}/kept-dates"
fi
if [[ -e "${work}/lingers" ]]; then
  rm -f "${work}/lingers"
  sleep 300 &
  echo "\$\$ \$!" > "${work}/lingering"
  tries=0
  until [[ -e "${work}/lingers-ends" ]] || ((tries >= 600)); do
    sleep 0.1
    tries=\$((tries + 1))
  done
  kill "\$!" 2> /dev/null || :
  : > "${work}/lingered-out"
fi
git ls-remote "${work}/origin.git" 'refs/heads/landing/*' \\
  > "${work}/words-as-asked" 2> /dev/null || :
if [[ -e "${work}/withdraws" ]]; then
  git -C "${work}/origin.git" update-ref -d "\$(< "${work}/withdraws")"
  rm -f "${work}/withdraws"
fi
if [[ -e "${work}/checks-once" ]]; then
  mv "${work}/checks-once" "${work}/checks-spent"
  read -r ends < "${work}/checks-spent"
  sed 1d "${work}/checks-spent" >&2
  exit "\${ends}"
fi
[[ -e "${work}/checks" ]] || exit 0
read -r ends < "${work}/checks"
sed 1d "${work}/checks" >&2
exit "\${ends}"
CHECKER
chmod +x "${work}/checker/nix"
# A `ps` that can't answer, as on a room or in a sandbox that has
# none: a landing that asked it whether a holder lives would take
# every living one for gone. It says in ${work}/ps-asked that it was
# asked, which no landing does.
printf '#!%s\n: > "%s"\nexit 1\n' "${BASH}" "${work}/ps-asked" > "${work}/checker/ps"
chmod +x "${work}/checker/ps"
PATH="${work}/checker:${PATH}"
# How often cargo has been asked.
checked() {
  local lines=0
  [[ ! -e ${work}/checked ]] || lines=$(wc -l < "${work}/checked")
  echo "${lines}"
}

git init -q --bare -b main "${work}/origin.git"
git clone -q "${work}/origin.git" "${work}/tree" 2> /dev/null
into "${work}/tree"
# Main holds the counts' rule and a list with one suppression waiting.
mkdir nix src
cp "${counts}" nix/counts.sh
echo '#[allow(dead_code)]' > src/old.rs
printf '%s\n' "# Waiting." "src/old.rs 1" > nix/suppressions-waiting.txt
git add nix src
first=$(commit first)
git push -q origin HEAD:main
# Main moves on once, and a head on it has every check a merge waits
# for passed there, so the gate would merge it.
git checkout -q -b other "${first}"
moved=$(commit moved)
git push -q origin HEAD:main
git checkout -q -b rebased "${moved}"
again=$(commit head)
pass "${again}"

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

# The tip a train just made said, or the test ends.
made() {
  local tip=${said##*$'\n'}
  if ! git cat-file -e "${tip}^{commit}" 2> /dev/null; then
    echo "FAIL making a train says its tip last, not: ${said}" >&2
    exit 1
  fi
  echo "${tip}"
}

# Whether origin's `ref` points at `want`, or at nothing where `want` is
# empty, as `why` says it should.
points() {
  local ref=$1 want=$2 why=$3 line
  line=$(git ls-remote origin "${ref}")
  if [[ ${line%%$'\t'*} != "${want}" ]]; then
    echo "FAIL ${why}: ${ref} is at ${line:-nothing}" >&2
    failed=1
  fi
}

rode refuses "name the heads" "a train of nothing isn't made" make
rode refuses "no verb" "a verb the train doesn't know is refused" leave
rode refuses "full id; name the head's sha whole" \
  "a short id is refused, so only the commit its writer named rides" \
  make "${again:0:12}"
rode refuses "full id" "a branch's name is refused the same" make rebased

# The train lands as main's own gate says, so main carries the gate, as
# mycelium's does; a branch can't bring a looser one.
git checkout -q -b gated "${moved}"
mkdir -p scripts
cp "${gate}" scripts/merge-gate.sh
git add scripts/merge-gate.sh
git commit -q -m "the gate"
git push -q origin HEAD:main
base=$(git rev-parse HEAD)

# Each rider is a branch of its own off main, touching a file of its own,
# as two writers' changes would.
rider() {
  git checkout -q -b "$1" "${base}"
  echo "$1" > "$1"
  git add "$1"
  git commit -q -m "$1"
  git rev-parse HEAD
}
north=$(rider north)
south=$(rider south)
# One that changes what north changes, so it can't ride behind it.
git checkout -q -b clash "${base}"
echo clash > north
git add north
git commit -q -m clash
clash=$(git rev-parse HEAD)
# One that changes what main changed since it branched, so it must rebase.
git checkout -q -b stale "${first}"
echo stale > said
git add said
git commit -q -m stale
stale=$(git rev-parse HEAD)
# One made in another clone and pushed only to origin, as a peer's is.
git clone -q "${work}/origin.git" "${work}/peer" 2> /dev/null
git -C "${work}/peer" checkout -q -b peer origin/main
echo peer > "${work}/peer/peer"
git -C "${work}/peer" add peer
# Dated far ahead, as an author's clock may be, which the train mustn't
# take for its own, and with a subject a glob would read otherwise.
GIT_COMMITTER_DATE="2524608000 +0000" git -C "${work}/peer" commit -q -m 'peer [x] \*'
peer=$(git -C "${work}/peer" rev-parse HEAD)
git -C "${work}/peer" push -q origin HEAD:peer

before=$(date +%s)
rode goes "${clash:0:12}, which clashes with a rider before it" \
  "a head that clashes with one before it is left off, saying so" \
  make "${north}" "${clash}" "${stale}" "${south}" "${north}" "${peer}"
if [[ ${said} != *"${stale:0:12}, which clashes with main: rebase it"* ]]; then
  echo "FAIL a head that clashes with main is told to rebase: ${said}" >&2
  failed=1
fi
if [[ ${said} != *"riding ${north:0:12} ${south:0:12} ${peer:0:12}; 3 left off"* ]]; then
  echo "FAIL the train names each rider and how many were left off: ${said}" >&2
  failed=1
fi
# Landing takes a tip main moved under, so the train made says to land
# this one and not to make another when main has moved.
if [[ ${said} != *"build the checks there, then land it, whatever main is by then."* ]]; then
  echo "FAIL the train made says to land it whatever main is by then: ${said}" >&2
  failed=1
fi
tip=$(made)
parents=$(git rev-parse "${tip}^1^1^1" "${tip}^1^1^2" "${tip}^1^2" "${tip}^2")
if [[ ${parents} != "${base}"$'\n'"${north}"$'\n'"${south}"$'\n'"${peer}" ]]; then
  echo "FAIL the train is main's merge of north, then south, then peer's:" \
    "${parents}" >&2
  failed=1
fi
dated=$(git log -1 --format=%ct "${tip}")
after=$(date +%s)
if ((dated < before || dated > after)); then
  echo "FAIL the train is dated when it's made, ${before} to ${after}, not as" \
    "a rider says: ${dated}" >&2
  failed=1
fi
earliest=$(git log -1 --format=%ct "${tip}^1^1")
if ((earliest != dated)); then
  echo "FAIL each of the train's merges is dated alike: ${earliest} and ${dated}" >&2
  failed=1
fi
held=$(git show "${tip}:./north" "${tip}:./south" "${tip}:peer")
if [[ ${held} != north$'\n'south$'\n'peer ]]; then
  echo "FAIL the train's tip holds every rider's change: ${held}" >&2
  failed=1
fi
points "refs/heads/train/${tip:0:12}" "${tip}" \
  "the train's tip is pushed for a builder to fetch"
rode goes "already made as train/${tip:0:12}" "the same train made again" \
  make "${north}" "${south}" "${peer}"
again=$(made)
if [[ ${again} != "${tip}" ]]; then
  echo "FAIL the same train made again on the same main is the same tip," \
    "so its checks still count: ${again} against ${tip}" >&2
  failed=1
fi
# Pushed by anyone, with the train's parents but another tree, and named
# to be found before it: it is never taken for the train.
forged=$(git commit-tree "${base}^{tree}" -p "${tip}^1" -p "${peer}" -m forged)
git push -q origin "${forged}:refs/heads/train/000000000000"
rode goes "already made as train/${tip:0:12}" \
  "a train is made again as the one holding its tree" \
  make "${north}" "${south}" "${peer}"
again=$(made)
if [[ ${again} != "${tip}" ]]; then
  echo "FAIL a pushed train whose tree differs is never the train made:" \
    "${again} against ${tip}" >&2
  failed=1
fi
git push -q origin --delete train/000000000000
# Pushed with the train's riders, words and tip's tree, its first two
# merges dated `$1` and its tip `$3`, or `$1` too, and holding the tree
# `$2` halfway.
forge() {
  local first second
  first=$(git log -1 --format=%B "${tip}^1^1" |
    GIT_AUTHOR_DATE="$1 +0000" GIT_COMMITTER_DATE="$1 +0000" \
      git commit-tree "${tip}^1^1^{tree}" -p "${base}" -p "${north}" -F -)
  second=$(git log -1 --format=%B "${tip}^1" |
    GIT_AUTHOR_DATE="$1 +0000" GIT_COMMITTER_DATE="$1 +0000" \
      git commit-tree "$2" -p "${first}" -p "${south}" -F -)
  git log -1 --format=%B "${tip}" |
    GIT_AUTHOR_DATE="${3:-$1} +0000" GIT_COMMITTER_DATE="${3:-$1} +0000" \
      git commit-tree "${tip}^{tree}" -p "${second}" -p "${peer}" -F -
}
# A tip on the train's own two merges, dated as it is, with `$@` for
# parents after them and words of its own where `words` says.
retip() {
  local words=${words:-$(git log -1 --format=%B "${tip}")}
  GIT_AUTHOR_DATE="${stamp} +0000" GIT_COMMITTER_DATE="${stamp} +0000" \
    git commit-tree "${tip}^{tree}" -p "${tip}^1" "$@" -m "${words}"
}
# Whether making the train again takes `forged`, pushed as `why` says,
# for the train made.
refused() {
  local forged=$1 why=$2
  git push -q origin "${forged}:refs/heads/train/000000000000"
  rode goes "already made as train/${tip:0:12}" "${why}" \
    make "${north}" "${south}" "${peer}"
  again=$(made)
  if [[ ${again} != "${tip}" ]]; then
    echo "FAIL ${why}, is never the train made: ${again} against ${tip}" >&2
    failed=1
  fi
  git push -q origin --delete train/000000000000
}
stamp=$(git log -1 --format=%ct "${tip}")
main_date=$(git log -1 --format=%ct "${base}")
record="$(git rev-parse --path-format=absolute --git-common-dir)/merge-trains"
# Merged as the train was and dated as main is, which only a forger can
# make before the last train lands: this checkout never pushed it.
forged=$(forge "${main_date}" "${tip}^1^{tree}")
refused "${forged}" "a train pushed by another, merged as this one was"
# Each of these is taken for one this checkout pushed, so what is
# checked of every merge is what refuses it. One dated as main is
# what a making before 11 December 2026's eighth change left where
# main was dated at or ahead of its clock: taken, its main would
# read as a merge of its own.
for case in \
  "its merges dated as main:$(forge "${main_date}" "${tip}^1^{tree}")" \
  "another tree halfway:$(forge "${stamp}" "${base}^{tree}")" \
  "dated before main:$(forge $((main_date - 1)) "${tip}^1^{tree}")" \
  "dated past now:$(forge 2524608000 "${tip}^1^{tree}")" \
  "its merges dated apart:$(forge $((stamp - 1)) "${tip}^1^{tree}" "${stamp}")" \
  "another rider:$(retip -p "${south}")" \
  "one parent:$(retip)" \
  "other words:$(words=other retip -p "${peer}")"; do
  echo "${case##*:}" >> "${record}"
  refused "${case##*:}" "a train this checkout pushed with ${case%%:*}"
done
# Other riders on the same main make another train, named as made by a
# model, as each commit an agent writes is.
coauthor="Co-Authored-By: AI (Tern via Pi) <noreply@pi.dev>"
MERGE_TRAIN_TRAILER=${coauthor} rode goes "riding ${north:0:12} ${south:0:12};" \
  "a train of other riders" make "${north}" "${south}"
other=$(made)
if [[ ${other} == "${tip}" || ${said} == *"already made"* ]]; then
  echo "FAIL a train of other riders is made anew, not taken: ${said}" >&2
  failed=1
fi
for merge in "${other}" "${other}^1"; do
  words=$(git log -1 --format=%B "${merge}")
  if [[ ${words} != *$'\n\n'"${coauthor}" ]]; then
    echo "FAIL each merge of a train ends with the trailer named: ${words}" >&2
    failed=1
  fi
done
git push -q origin --delete "train/${other:0:12}"

# Where the checkout signs its commits, each merge of a train is signed
# too. A stand-in for ssh-keygen writes what git takes for a signature:
# git names the file to sign last, and reads the signature beside it.
# It keeps a line in `SIGNER_ASKED` each time it is asked, signs with
# how many times that is, as a real signer signs otherwise each time,
# and signs nothing where `SIGNER_FAILS` is set.
{
  echo "#!${BASH}"
  cat << 'SIGNER'
echo asked >> "${SIGNER_ASKED}"
[[ -z ${SIGNER_FAILS:-} ]] || exit 1
printf '%s\n' '-----BEGIN SSH SIGNATURE-----' \
  "stand-in $(wc -l < "${SIGNER_ASKED}")" \
  '-----END SSH SIGNATURE-----' > "${!#}.sig"
SIGNER
} > "${work}/signer"
chmod +x "${work}/signer"
touch "${work}/key.pub"
export SIGNER_ASKED="${work}/signer-asked"
: > "${SIGNER_ASKED}"
# How many times the signer has been asked.
asked() {
  wc -l < "${SIGNER_ASKED}"
}
# Whether each of the `$2` merges from tip `$1` back is signed, `$3`
# saying `signed`, or unsigned, as `$4` says it should be.
merges() {
  local at=$1 count=$2 meant=$3 why=$4 written is i
  for ((i = 0; i < count; i++)); do
    written=$(git cat-file -p "${at}")
    is=unsigned
    [[ ${written} != *$'\ngpgsig -----BEGIN SSH SIGNATURE-----\n'* ]] || is=signed
    if [[ ${is} != "${meant}" ]]; then
      echo "FAIL ${why}: ${written}" >&2
      failed=1
    fi
    at=$(git rev-parse "${at}^1")
  done
}
# How many trains origin holds.
trains() {
  git ls-remote origin 'refs/heads/train/*' | wc -l
}
git config commit.gpgsign true
git config gpg.format ssh
git config gpg.ssh.program "${work}/signer"
git config user.signingkey "${work}/key.pub"
# The train this checkout pushed unsigned, before it signed, is no
# longer the train made: taken, it would land unsigned from a checkout
# that signs.
rode goes "riding ${north:0:12} ${south:0:12} ${peer:0:12};" \
  "a train made where commits are signed" make "${north}" "${south}" "${peer}"
signed=$(made)
if [[ ${signed} == "${tip}" || ${said} == *"already made"* ]]; then
  echo "FAIL a train pushed unsigned is made anew once its checkout signs," \
    "not taken: ${said}" >&2
  failed=1
fi
merges "${signed}" 3 signed \
  "each merge of a train is signed where its checkout signs commits"
if [[ ${said} != *"each of its 3 merges signed"* ]]; then
  echo "FAIL making a signed train says its merges are signed: ${said}" >&2
  failed=1
fi
# Made again, it is the tip pushed, though a signer signs otherwise each
# time, and the signer isn't asked for merges that would be thrown away.
before=$(asked)
rode goes "already made as train/${signed:0:12}" "a signed train made again" \
  make "${north}" "${south}" "${peer}"
again=$(made)
if [[ ${again} != "${signed}" ]]; then
  echo "FAIL a signed train made again is the tip pushed: ${again} against" \
    "${signed}" >&2
  failed=1
fi
now=$(asked)
if [[ ${now} != "${before}" ]]; then
  echo "FAIL a train found already made asks nothing of the signer: asked" \
    "$((now - before)) times" >&2
  failed=1
fi
# One this checkout pushed whose tip alone is signed, on the unsigned
# train's first two merges, and named to be found first: it is never the
# train made, since every merge of one is signed where its checkout
# signs.
half=$(git log -1 --format=%B "${tip}" |
  GIT_AUTHOR_DATE="${stamp} +0000" GIT_COMMITTER_DATE="${stamp} +0000" \
    git commit-tree -S "${tip}^{tree}" -p "${tip}^1" -p "${peer}" -F -)
merges "${half}" 1 signed "the stand-in for a train signed only at its tip is"
echo "${half}" >> "${record}"
git push -q origin "${half}:refs/heads/train/000000000000"
rode goes "already made as train/${signed:0:12}" \
  "a train signed only at its tip is never the train made" \
  make "${north}" "${south}" "${peer}"
git push -q origin --delete train/000000000000
# Where the checkout has git show each signature it reads, git's words
# about one are no part of a rider's subject or a merge's date.
git config log.showSignature true
git checkout -q -b shown "${base}"
echo shown > shown
git add shown
git commit -q -m shown
shown=$(git rev-parse HEAD)
rode goes "already made as train/${signed:0:12}" \
  "a signed train made again where git shows signatures" \
  make "${north}" "${south}" "${peer}"
rode goes "riding ${shown:0:12};" "a signed rider where git shows signatures" \
  make "${shown}"
lone=$(made)
words=$(git log -1 --no-show-signature --format=%B "${lone}")
if [[ ${words} != "Merge ${shown:0:12} on the merge train"$'\n\n'shown ]]; then
  echo "FAIL a signed rider's subject is its merge's words, and nothing git" \
    "says of its signature: ${words}" >&2
  failed=1
fi
git push -q origin --delete "train/${lone:0:12}"
git config --unset log.showSignature
# Git's other words for yes and no are taken as git takes them.
git config commit.gpgsign yes
# A head left off between two that ride leaves the signed train the
# riders the unsigned one had, each on its own tree.
rode goes "riding ${north:0:12} ${south:0:12}; 1 left off" \
  "a train made where commit.gpgsign is yes" \
  make "${north}" "${clash}" "${south}"
yes=$(made)
merges "${yes}" 2 signed "a checkout whose commit.gpgsign is yes signs each merge"
parents=$(git rev-parse "${yes}^1^1" "${yes}^1^2" "${yes}^2")
held=$(git show "${yes}^1:./north" "${yes}:./north" "${yes}:./south")
if [[ ${parents} != "${base}"$'\n'"${north}"$'\n'"${south}" ||
  ${held} != north$'\n'north$'\n'south ]]; then
  echo "FAIL a signed train with a head left off is main's merge of north," \
    "then south, each holding its riders' changes: ${parents} holding ${held}" >&2
  failed=1
fi
git push -q origin --delete "train/${yes:0:12}"
git config commit.gpgsign off
rode goes "none of its 2 merges signed" \
  "a train made where commit.gpgsign is off says it's unsigned" \
  make "${south}" "${north}"
off=$(made)
merges "${off}" 2 unsigned "a checkout whose commit.gpgsign is off signs no merge"
# A merge git can't make, as one by nobody, ends the train saying so,
# with no word of signing where nothing was being signed.
GIT_COMMITTER_NAME='' rode refuses \
  "merge-train: git couldn't make the merge of ${north:0:12}" \
  "a merge git can't make ends the train, named" make "${north}" "${south}"
if [[ ${said} == *gpgsign* ]]; then
  echo "FAIL a merge that couldn't be made unsigned isn't put down to" \
    "signing: ${said}" >&2
  failed=1
fi
# A train pushed unsigned doesn't land from a checkout that signs,
# every check passed at it or not: until 4 December 2026 only making it
# again passed it over, and landing took it.
pass "${off}"
git config commit.gpgsign true
rode refuses "none of its 2 merges signed, so it doesn't land" \
  "an unsigned train doesn't land from a checkout that signs" land "${off}"
points refs/heads/main "${base}" "an unsigned train refused leaves main where it was"
# Nor does one signed only at its tip, since every merge is counted and
# not the tip alone.
rode refuses "1 of its 3 merges signed, so it doesn't land" \
  "a train signed only at its tip doesn't land from a checkout that signs" \
  land "${half}"
# A setting git can't read as yes or no, or a signer that fails, ends
# the train saying which, with nothing pushed.
before=$(trains)
git config commit.gpgsign maybe
rode refuses "merge-train: this checkout's commit.gpgsign" \
  "a commit.gpgsign that is neither yes nor no ends the train, named" \
  make "${south}" "${north}"
rode refuses "merge-train: this checkout's commit.gpgsign" \
  "a commit.gpgsign that is neither yes nor no lands no train, named" \
  land "${off}"
points refs/heads/main "${base}" \
  "a train not known to need signing leaves main where it was"
git config commit.gpgsign true
SIGNER_FAILS=1 rode refuses "merge-train: git couldn't sign the merge of ${south:0:12}" \
  "a signer that fails ends the train, named" make "${south}" "${north}"
now=$(trains)
if [[ ${now} != "${before}" ]]; then
  echo "FAIL a train that couldn't be signed, or told whether to be, pushes" \
    "nothing: ${before} trains before, ${now} after" >&2
  failed=1
fi
git push -q origin --delete "train/${signed:0:12}"
git push -q origin --delete "train/${off:0:12}"
git config --unset commit.gpgsign

rode refuses "nothing kept in ${kept_said} says" \
  "a train nothing passed at doesn't land" land "${tip}"
points refs/heads/main "${base}" "a train refused leaves main where it was"
points "refs/heads/train/${tip:0:12}" "${tip}" \
  "a train refused keeps its branch, to build and land again"

# The tip as a builder leaves it: the checks a merge waits for passed
# there and those left for main never ran. It lands, and the landing
# names each one left, so main's builder knows what to build there.
pass "${tip}"
rode goes "main is now ${tip:0:12}" \
  "a train every check a merge waits for passed at lands" land "${tip}"
left=$(printf ' checks.x86_64-linux.%s' "${left_for_main[@]}")
left=${left# }
if [[ ${said} != *"once it's main, build ${left} there before a lock or a node takes it"* ]]; then
  echo "FAIL a train landed without the checks left for main names them: ${said}" >&2
  failed=1
fi
if [[ ${said} != *"none of its 3 merges signed"* ]]; then
  echo "FAIL landing a train says whether its merges are signed: ${said}" >&2
  failed=1
fi
# The line ends at the count, whatever a later sentence is worded as.
if [[ ${said} != *"none of its 3 merges signed." ]]; then
  echo "FAIL landing a train this checkout made says nothing after" \
    "whether its merges are signed: ${said}" >&2
  failed=1
fi
points refs/heads/main "${tip}" "main moves to the train's tip"
points "refs/heads/train/${tip:0:12}" "" "a landed train's branch goes"
# Landed again, as one whose first landing wasn't heard of is, it says
# main holds it, rather than count the merges of nothing.
rode goes "main already holds ${tip:0:12}" \
  "a train landed again says main holds it" land "${tip}"
if [[ ${said} == *"merges signed"* ]]; then
  echo "FAIL a train landed again counts no merges: ${said}" >&2
  failed=1
fi

rode refuses "main or a rider before it already holds" \
  "a train of heads main holds has no riders" make "${north}" "${south}"

# Main moves on while a train's checks run. Until 7 December 2026 the
# train no longer landed and was made and built again; now its heads are
# laid again onto main as it is, and it lands on the pass kept at the
# tip named, where each head still merges cleanly and that pass is
# fresh.
git fetch -q origin
# A head off `$1` adding a file named `$2`, said as its commit.
adds() {
  git checkout -q -b "$2" "$1"
  echo "$2" > "$2"
  git add "$2"
  git commit -q -m "$2"
  git rev-parse HEAD
}
# Main moved on from `$1` by a change of its own, said as its commit.
moves() {
  git checkout -q -B mover "$1"
  commit "moved past ${1:0:12}"
  git push -q origin HEAD:main
}
# Main moved on from `$1` gaining a file named `$2`, said as its
# commit: what a tip made again holds and the tip that passed doesn't.
gains() {
  git checkout -q -B mover "$1"
  echo "$2" > "$2"
  git add "$2"
  commit "gained $2 past ${1:0:12}"
  git push -q origin HEAD:main
}
# Main moved on from a clone of another's, as a peer's landing moves
# it, said as its commit: this checkout pushed nothing, so what it has
# read of main is as it was until it fetches.
peer_moves() {
  local at on
  git -C "${work}/peer" fetch -q origin refs/heads/main
  at=$(git -C "${work}/peer" rev-parse FETCH_HEAD)
  on=$(git -C "${work}/peer" commit-tree "${at}^{tree}" -p "${at}" -m "moved by a peer")
  git -C "${work}/peer" push -q origin "${on}:refs/heads/main"
  echo "${on}"
}
east=$(adds "${tip}" east)
far=$(adds "${tip}" far)
rode goes "riding ${east:0:12} ${far:0:12}" "a train of two is made" make "${east}" "${far}"
late=$(made)
pass "${late}"
west=$(gains "${tip}" gained)
# An old pass doesn't carry: the tip made again waits for its own.
touch -d '31 minutes ago' "${MERGE_GATE_PASSED}/${late}"
rode refuses "more than the thirty minutes a pass carries for" \
  "a train main moved past doesn't land on a pass grown old" land "${late}"
points refs/heads/main "${west}" "and main stays where it was"
named=$(sed -n 's/.*pushed as train\/\([0-9a-f]\{12\}\): build the checks there, then land that.*/\1/p' \
  <<< "${said}")
if ! remade=$(git rev-parse --verify -q "${named:-none}^{commit}"); then
  echo "FAIL a pass that doesn't carry leaves the tip made again to build" \
    "at, naming it: ${said}" >&2
  exit 1
fi
points "refs/heads/train/${remade:0:12}" "${remade}" \
  "the tip made again is pushed for a builder to fetch"
points "refs/heads/train/${late:0:12}" "" \
  "a train that can't land as it is any more is swept away"
# Neither a train landed as it was made nor one its pass didn't carry
# for has asked cargo anything: each check passed at that tip itself,
# or nothing was about to land.
asked=$(checked)
if [[ ${asked} != 0 ]]; then
  echo "FAIL only a tip made again that is about to land is type-checked," \
    "and none has been yet: cargo was asked ${asked} times" >&2
  failed=1
fi
# A fresh one does: main moves to the same heads laid again in their
# order, and every check is named to build there.
pass "${late}"
rode goes "main is now ${remade:0:12}" \
  "a train main moved past lands, made again, on the pass kept at it" land "${late}"
points refs/heads/main "${remade}" "main moves to the tip made again"
# Its pass was kept before main gained what the tip made again holds,
# so cargo was asked first, once, whether that tip type-checks: every
# target, by the lock, in the dev shell the tip's own tree names, that
# tree laid as a folder in the checkout's git folder with the build
# kept beside it from one landing to the next.
laid="$(git rev-parse --path-format=absolute --git-common-dir)/merge-train-check"
asks="develop path:${laid}/tree -c cargo-clippy clippy --color never --locked"
asks+=" --all-targets -- -D warnings"
asks+=" in ${laid}/tree${crate_under:+/${crate_under}} kept ${laid}/target given nothing dated as laid colour never over "
# The check's folder is held by none once a landing has ended,
# whichever way.
unheld() {
  local by
  if [[ -L ${laid}/held || -L ${laid}/held.breaking ]]; then
    by=$(readlink "${laid}/held" "${laid}/held.breaking" 2>&1) || true
    echo "FAIL $1 leaves the check's folder held by none: ${by}" >&2
    failed=1
  fi
}
unheld "a landing made again that type-checked"
if [[ ${said} != *"is type-checked before it lands, and cargo says nothing until it ends"* ]]; then
  echo "FAIL a landing made again says it type-checks before cargo is asked: ${said}" >&2
  failed=1
fi
asked=$(checked)
was_asked=""
[[ ! -e ${work}/checked ]] || was_asked=$(< "${work}/checked")
if [[ ${asked} != 1 || ${was_asked} != "${asks}"* ]]; then
  echo "FAIL a tip made again is type-checked once before it lands, as" \
    "\"${asks}\": cargo was asked ${asked} times, as: ${was_asked}" >&2
  failed=1
fi
# The file main gained is in no tree but the tip made again's: the tip
# that passed, type-checked in its place, would hold every other.
for held in east far said scripts gained; do
  if [[ " ${was_asked#"${asks}"}" != *" ${held} "* ]]; then
    echo "FAIL what is type-checked is the tip made again, its heads and" \
      "what main gained, ${held} among them: ${was_asked}" >&2
    failed=1
  fi
done
# The tip made again was pushed when the old pass didn't carry, and is
# found here: what was built there isn't what this landing rests on.
if [[ ${said} == *"so the checks built there count"* ]]; then
  echo "FAIL a landing made again doesn't say the checks built at the tip" \
    "made again count, since none was: ${said}" >&2
  failed=1
fi
parents=$(git rev-parse "${remade}^1^1" "${remade}^1^2" "${remade}^2")
if [[ ${parents} != "${west}"$'\n'"${east}"$'\n'"${far}" ]]; then
  echo "FAIL the tip made again is main's merge of the same heads in their" \
    "order: ${parents}" >&2
  failed=1
fi
for words in "main moved under ${late:0:12}, so its heads are laid again" \
  "is ${late:0:12} made again there: the same 2 heads" \
  "once it's main, build checks.x86_64-linux.agents-cargo-goes-through-nix-offload" \
  "It is ${late:0:12} made again, on the pass kept there: no check was built at ${remade:0:12} itself but cargo's, which type-checked its every target for this machine and passed clippy there with every warning refused, so build every check there"; do
  if [[ ${said} != *"${words}"* ]]; then
    echo "FAIL a train landed as made again says \"${words}\": ${said}" >&2
    failed=1
  fi
done
points "refs/heads/train/${remade:0:12}" "" "the landed tip's branch goes"
# Landed again, as one whose first landing wasn't heard of is, it says
# main holds its heads, as a train landed as it was made says.
rode goes "main already holds each head ${late:0:12} laid" \
  "a train landed made again, landed again, says main holds its heads" land "${late}"
points refs/heads/main "${remade}" "and main stays at the tip made again"
# A tip made again that doesn't type-check doesn't land, whatever its
# pass: what main gained and what its heads bring each built alone,
# and no longer build as one. Until the change after 10 December
# 2026's second it landed, and the checks built at main were the first to say so.
odd=$(adds "${remade}" odd)
rode goes "riding ${odd:0:12}" "a train is made that main will move under" make "${odd}"
unsound=$(made)
pass "${unsound}"
west=$(moves "${remade}")
printf '%s\n' 101 "    Checking mycelium v0.1.0 (${laid}/tree)" \
  "warning: unused variable: error" "error[E0425]: cannot find function gone in this scope" \
  "  --> src/link/mod.rs:3:5" "   |" "  --> src/link/mod.rs:9:1" \
  "error: could not compile mycelium (lib) due to 1 previous error" > "${work}/checks"
# Cargo's no is read off its words, so they are asked in no colour,
# whatever the shell asks of cargo: on cargo's own line, which no
# dev shell sets otherwise, and through the shell as well.
CARGO_TERM_COLOR=always rode refuses "doesn't type-check, so nothing landed. Cargo's first word of it: error[E0425]: cannot find function gone in this scope, at src/link/mod.rs:3:5. What main gained" \
  "a tip made again that doesn't type-check doesn't land" land "${unsound}"
points refs/heads/main "${west}" "and main stays where it was"
was_asked=$(sed -n '$p' "${work}/checked")
if [[ ${was_asked} != "${asks}"* ]]; then
  echo "FAIL cargo's words are asked in no colour where the shell asks" \
    "them in colour always: ${was_asked}" >&2
  failed=1
fi
unheld "a landing refused for a tip that doesn't type-check"
if [[ ${said} == *"build the checks at"* ]]; then
  echo "FAIL and no tip is named to build at, since the head is its" \
    "writer's to mend: ${said}" >&2
  failed=1
fi
# A train whose dev shell is one of several a larger repository's
# flake holds asks for it by the word the train names, of the tree
# laid, and for nothing else differently.
unnamed=${train}
train=${work}/train-shell-named
sed "s|^shell=\$|shell='named'|" "${unnamed}" > "${train}"
changed=$(diff "${unnamed}" "${train}" | grep -c '^>' || true)
if ((changed != 1)); then
  echo "FAIL the train has ${changed} lines saying the word of its dev shell, where one is" \
    "looked for, so the case below judges nothing" >&2
  exit 1
fi
rode refuses "doesn't type-check, so nothing landed." \
  "a tip made again that doesn't type-check in a dev shell named by its word doesn't land" \
  land "${unsound}"
train=${unnamed}
was_asked=$(sed -n '$p' "${work}/checked")
if [[ ${was_asked} != "${asks/"/tree -c"/"/tree#named -c"}"* ]]; then
  echo "FAIL a train that names its dev shell by a word asks for that shell of the tree" \
    "laid: ${was_asked}" >&2
  failed=1
fi
unheld "a landing refused in a dev shell named by its word"
# Where cargo can't be asked nothing lands either, since nothing has
# said the tip made again builds: it is named to build the checks at.
printf '%s\n' 1 "error: unable to download the dev shell" \
  "error: no route to cache.example.org" > "${work}/checks"
rode refuses "couldn't be type-checked here, so nothing landed: \`nix develop path:${laid}/tree -c cargo-clippy clippy --color never --locked --all-targets -- -D warnings\`${crate_under:+, asked in its folder ${crate_under},} ended 1 with no word from cargo that it doesn't compile, saying last: error: no route to cache.example.org" \
  "a tip made again that cargo can't be asked of doesn't land" land "${unsound}"
points refs/heads/main "${west}" "and main stays where it was"
named=$(sed -n 's/.*build the checks at \([0-9a-f]\{12\}\), pushed as train\/\1, then land that.*/\1/p' \
  <<< "${said}")
if ! sound=$(git rev-parse --verify -q "${named:-none}^{commit}"); then
  echo "FAIL a tip made again that couldn't be type-checked is named to" \
    "build the checks at: ${said}" >&2
  exit 1
fi
points "refs/heads/train/${sound:0:12}" "${sound}" \
  "and is pushed for a builder to fetch"
unheld "a landing refused for a tip that couldn't be type-checked"
# Asked again and passing, it lands, the train's script read from
# what the shell is given, as its header says to run it: cargo is
# given nothing to read all the same, and what it checks is the tip's
# tree alone, with no file a tip laid there before it left behind.
rm "${work}/checks"
: > "${laid}/tree/stray"
# A landing killed as it checked left the folder held by a process
# now gone: the next takes it over and holds it itself.
sleep 0 &
gone=$!
wait "${gone}"
ln -s "${gone}" "${laid}/held"
landing=0
said=$(bash -s -- land "${unsound}" < "${train}" 2>&1) || landing=$?
if ((landing != 0)) || [[ ${said} != *"main is now ${sound:0:12}"* ]]; then
  echo "FAIL a tip made again that type-checks lands, read from what the" \
    "shell is given: it ended ${landing}, saying: ${said}" >&2
  failed=1
fi
points refs/heads/main "${sound}" "main moves to the tip made again"
was_asked=$(sed -n '$p' "${work}/checked")
if [[ ${was_asked} != "${asks}"* ||
  " ${was_asked#"${asks}"}" != *" odd "* || " ${was_asked#"${asks}"}" == *" stray "* ]]; then
  echo "FAIL a landing read from what the shell is given asks cargo, given" \
    "nothing to read, of the tip's own tree alone, odd in it and no stray" \
    "file of a tip laid before: ${was_asked}" >&2
  failed=1
fi
holder=$(< "${work}/held-by")
if [[ -z ${holder} || ${holder} == "${gone}" ]]; then
  echo "FAIL a landing takes over a check's folder held by a process" \
    "now gone, ${gone}, and holds it as cargo is asked: held by ${holder:-none}" >&2
  failed=1
fi
unheld "a landing that took the check's folder over"
asked=$(checked)
if [[ ${asked} != 5 ]]; then
  echo "FAIL cargo is asked once a landing made again, four more since" \
    "the first: it was asked ${asked} times" >&2
  failed=1
fi
remade=${sound}
# A head that clashes with what main gained can't be laid again: it is
# its writer's to rebase, and nothing lands.
git checkout -q -b sayer "${remade}"
sayer=$(commit sayer)
rode goes "riding ${sayer:0:12}" "a train whose head changes what main will" make "${sayer}"
clashed=$(made)
pass "${clashed}"
west=$(moves "${remade}")
rode refuses "nothing rides, so there's no train to make" \
  "a train whose only head clashes with the main that moved doesn't land" land "${clashed}"
if [[ ${said} != *"${sayer:0:12}, which clashes with main: rebase it"* ]]; then
  echo "FAIL and its head is told to rebase: ${said}" >&2
  failed=1
fi
points refs/heads/main "${west}" "main stays where it was"
# One of two heads clashing leaves the other laid again alone, which is
# another train: its checks are built before it lands.
north_east=$(adds "${west}" north-east)
git checkout -q -b teller "${west}"
teller=$(commit teller)
rode goes "riding ${north_east:0:12} ${teller:0:12}" "a train of a head that will clash and one that won't" \
  make "${north_east}" "${teller}"
mixed=$(made)
pass "${mixed}"
west=$(moves "${west}")
rode refuses "not each of its heads rides on main now" \
  "a train one of whose heads clashes with the main that moved doesn't land" land "${mixed}"
points refs/heads/main "${west}" "main stays where it was again"
# Main holding one of a tip's two heads holds not each: the tip isn't
# said to be landed, and the head main lacks is another train's.
south_east=$(adds "${west}" south-east)
lone_east=$(adds "${west}" lone-east)
rode goes "riding ${south_east:0:12} ${lone_east:0:12}" "a train of two heads" \
  make "${south_east}" "${lone_east}"
pair=$(made)
pass "${pair}"
west=$(moves "${west}")
rode goes "riding ${south_east:0:12};" "a train of the first of them alone" make "${south_east}"
west=$(made)
pass "${west}"
rode goes "main is now ${west:0:12}" "which lands first" land "${west}"
rode refuses "not each of its heads rides on main now" \
  "a train one of whose heads main took another way isn't said to be landed" land "${pair}"
if [[ ${said} == *"main already holds each head"* ]]; then
  echo "FAIL main holding one head of two isn't said to hold each: ${said}" >&2
  failed=1
fi
# A tip that is no train on main's line, as a writer's own head is, has
# no heads to lay again.
pass "${teller}"
rode refuses "isn't a train made on a main of main's own line" \
  "a head named to land, which main moved past, is no train to make again" land "${teller}"

# A tip made again that the gate refuses whatever is built, as one
# raising a list that only shrinks, is told so: until 7 December 2026
# every refusal of a tip made again ended telling the writer to build
# its checks, which would only have been refused the same.
git checkout -q -b lister "${west}"
echo src/long.rs > nix/long-files-waiting.txt
git add nix
git commit -q -m lister
lister=$(git rev-parse HEAD)
rode goes "riding ${lister:0:12}" "a train whose head lists a long file" make "${lister}"
listed=$(made)
pass "${listed}"
west=$(moves "${west}")
rode refuses "and no build of its checks would change that" \
  "a tip made again that raises a list is refused outright" land "${listed}"
if [[ ${said} != *"raises a list that only shrinks"* || ${said} == *"build the checks there"* ]]; then
  echo "FAIL the gate's own words say why, and nothing sends it to build" \
    "its checks: ${said}" >&2
  failed=1
fi
points refs/heads/main "${west}" "and main stays where it was once more"
# As is one whose head changes src/share and lacks the tests such a
# change waits for, which are built at the head and not at a tip: the
# gate names them, and the train sends nobody to build the checks at
# the tip made again.
git checkout -q -b sharer "${west}"
mkdir -p src/share
echo "a ledger" > src/share/ledger.rs
git add src
git commit -q -m sharer
sharer=$(git rev-parse HEAD)
# Making the train says so first, before anything is pushed or built:
# until 9 December 2026 the train was made, its checks built at the
# tip, and the tests first said as it landed, which no build at a
# tip answers.
trains_before=$(git ls-remote origin 'refs/heads/train/*')
rode refuses "so no train is made of ${sharer:0:12}" \
  "a train whose head changes src/share and lacks the tests isn't made" make "${sharer}"
builds="nix-offload there github:Jitsusama/mycelium/${sharer}"
builds+=" checks.x86_64-linux.mycelium-tests-pass-in-dev"
if [[ ${said} != *"${builds}"* ]]; then
  echo "FAIL and the gate's own words name the one command that builds the" \
    "tests at the head: ${said}" >&2
  failed=1
fi
if [[ ${said} == *"land "*" again"* || ${said} == *"build the checks there"* ]]; then
  echo "FAIL and nothing sends it to land or to build at a tip that was" \
    "pushed nowhere: ${said}" >&2
  failed=1
fi
trains_after=$(git ls-remote origin 'refs/heads/train/*')
if [[ ${trains_after} != "${trains_before}" ]]; then
  echo "FAIL and no train is pushed for a builder to fetch" >&2
  failed=1
fi
# Asked again as it is, it says the same, having built nothing between.
rode refuses "so no train is made of ${sharer:0:12}" \
  "and asked again, the tests still unkept, it isn't made" make "${sharer}"
# Once they are kept as passed at the head the train is made. The
# landing's own refusal stands for a tip whose head's tests the
# keeper here no longer holds, as where its record was lost since.
printf '{"check":"checks.x86_64-linux.mycelium-tests-pass-in-dev","dir":null}\n' \
  > "${MERGE_GATE_PASSED}/${sharer}"
rode goes "riding ${sharer:0:12}" \
  "a train whose head changes src/share is made once its tests are kept" make "${sharer}"
shared=$(made)
pass "${shared}"
rm "${MERGE_GATE_PASSED}/${sharer}"
west=$(moves "${west}")
rode refuses "and no build of its checks would change that" \
  "a tip made again whose head owes the tests is refused outright" land "${shared}"
owed="says checks.x86_64-linux.mycelium-tests-pass-in-dev passed at the head that"
owed+=" brings it, ${sharer:0:12}"
if [[ ${said} != *"${owed}"* || ${said} == *"build the checks there"* ]]; then
  echo "FAIL the gate's own words name the tests and the head, and nothing" \
    "sends it to build the checks at the tip made again: ${said}" >&2
  failed=1
fi
cure="once they pass there, land ${shared} again: it lands where it was made,"
if [[ ${said} != *"${cure}"* || ${said} == *"then make the train again"* ]]; then
  echo "FAIL and the train says nothing against the gate's cure, to land the" \
    "tip that passed again: ${said}" >&2
  failed=1
fi
if [[ ${said} != *"would change that. Do what the gate says above."* ]]; then
  echo "FAIL and the train points at what the gate said: ${said}" >&2
  failed=1
fi
# The same where its pass is too old to carry by now: the tests are
# said, and nothing sends it to build the checks at a tip.
touch -d '31 minutes ago' "${MERGE_GATE_PASSED}/${shared}"
rode refuses "and no build of its checks would change that" \
  "a tip made again that owes the tests, its pass too old, is refused outright" \
  land "${shared}"
if [[ ${said} != *"${owed}"* || ${said} == *"build the checks there"* ]]; then
  echo "FAIL and the gate's own words name the tests and the head still, and" \
    "nothing sends it to build the checks at the tip made again: ${said}" >&2
  failed=1
fi
touch "${MERGE_GATE_PASSED}/${shared}"
points refs/heads/main "${west}" "and main stays where it was for that too"

# Main is the remote's branch, whatever else in the checkout shares its
# name: a tag named origin/main outranks the branch when asked for so,
# and until 7 December 2026 the train made its tip on what the tag named.
# The remote's own tag named main outranks its branch the same way when
# main is fetched by the short name, leaving the branch as last read;
# until 7 December 2026 the train, and the gate, fetched it so.
git tag origin/main "${base}"
git push -q origin "${base}:refs/tags/main"
tagged=$(adds "${west}" tagged)
# Main moves from a clone of another's first, so only a fetch of the
# branch says where it is: the train is made on that main, not on the
# one this checkout last read, nor on what the tag names.
west=$(peer_moves)
rode goes "on main ${west:0:12}, riding ${tagged:0:12}" \
  "a train is made on the remote's main, whatever tag shares its name" make "${tagged}"
under_tag=$(made)
pass "${under_tag}"
west=$(peer_moves)
rode goes "is ${under_tag:0:12} made again there" \
  "and lands made again on the branch as the remote has it, not as a tag names it" \
  land "${under_tag}"
git fetch -q origin refs/heads/main
landed=$(git rev-parse refs/remotes/origin/main)
under=$(git rev-parse "${landed}^1")
if [[ ${under} != "${west}" ]]; then
  echo "FAIL it lands on the main the peer moved, ${west:0:12}: ${said}" >&2
  failed=1
fi
west=${landed}
git tag -d origin/main > /dev/null
# And the remote's tags stay the remote's: fetched into a name, main
# brought every tag on its line with it until the change after 7
# December 2026, so a tag pushed as origin/main would have stood in
# for the branch in every checkout a train ran in, wherever it is
# asked for by that name.
if git rev-parse -q --verify refs/tags/main > /dev/null; then
  echo "FAIL a train's reading of main brings none of the remote's tags into" \
    "the checkout" >&2
  failed=1
  git tag -d main > /dev/null
fi
# Nor does the reading a refusal is followed by, where the train looks
# whether main moved while the gate judged.
unjudged=$(adds "${west}" unjudged)
rode goes "riding ${unjudged:0:12}" "a train is made that no check is built at" \
  make "${unjudged}"
unjudged=$(made)
rode refuses "nothing kept in" "a tip no check passed at is refused by the gate" \
  land "${unjudged}"
if git rev-parse -q --verify refs/tags/main > /dev/null; then
  echo "FAIL nor does its reading of main after the gate refused" >&2
  failed=1
  git tag -d main > /dev/null
fi
# And this rig could have brought it: fetched into a name with tags
# left to follow, main brings the remote's tag, so each check above
# fails under a train that fetches so.
git fetch -q origin +refs/heads/main:refs/remotes/origin/main
if ! git rev-parse -q --verify refs/tags/main > /dev/null; then
  echo "FAIL main fetched into a name, with tags left to follow, brings the" \
    "remote's tag here, or the checks above show nothing" >&2
  failed=1
fi
git tag -d main > /dev/null 2>&1 || true
git push -q origin --delete refs/tags/main
# Main is read into the checkout's own name for it whatever the checkout
# is set to fetch: one cloned to follow another branch alone maps no
# main, and until 7 December 2026 a train there was made, and landed,
# on main as that checkout last had it.
git config remote.origin.fetch '+refs/heads/other:refs/remotes/origin/other'
narrow=$(adds "${west}" narrow)
west=$(peer_moves)
rode goes "on main ${west:0:12}, riding ${narrow:0:12}" \
  "a train is made on the remote's main where the checkout fetches another branch alone" \
  make "${narrow}"
narrowed=$(made)
pass "${narrowed}"
west=$(peer_moves)
rode goes "is ${narrowed:0:12} made again there" \
  "and lands made again on the main a peer moved, which only its own fetch names there" \
  land "${narrowed}"
# Landed again there, main is read as the remote has it before anything
# is judged: the gate, which reads main for itself, is never reached.
rode goes "main already holds each head ${narrowed:0:12} laid" \
  "and landed again there says main holds its heads, having read main for itself" \
  land "${narrowed}"
git config remote.origin.fetch '+refs/heads/*:refs/remotes/origin/*'
git fetch -q origin refs/heads/main
landed=$(git rev-parse refs/remotes/origin/main)
under=$(git rev-parse "${landed}^1")
if [[ ${under} != "${west}" ]]; then
  echo "FAIL it lands on the main the peer moved last, ${west:0:12}: ${said}" >&2
  failed=1
fi
west=${landed}

# Main moves once more while a tip made again is judged: its heads are
# laid onto that main too, since the pass still carries, rather than
# the writer be told to build the checks again. Main's gate here moves
# main on by a commit of its own before it judges, the first time it is
# asked, or each time where MOVES_ALWAYS is set; and once after it has
# judged, whatever it said, where MOVES_AFTER names a file not yet
# there, or each time after it has judged where MOVES_AFTER_ALWAYS is
# set. It moves main from the clone of another's MOVES_FROM names, as
# a peer's landing does, so the checkout the train runs in learns of it
# only by fetching: moved from that checkout, its own push would tell
# it, and a train that never fetched again would pass. Where GATE_ENDS
# is set it judges nothing and ends so, as a gate git failed under does.
# Asked only what tests a tip owes, as making a train asks it, it is
# the gate itself and moves nothing: main moves under a landing here.
git checkout -q -b moving "${west}"
cat > scripts/merge-gate.sh << 'GATE'
#!/usr/bin/env bash
set -euo pipefail
if [[ ${1:-} == --owes ]]; then
  exec bash "${RACE_GATE}" "$@"
fi
move() {
  local at on
  git -C "${MOVES_FROM}" fetch -q origin refs/heads/main
  at=$(git -C "${MOVES_FROM}" rev-parse FETCH_HEAD)
  on=$(git -C "${MOVES_FROM}" commit-tree "${at}^{tree}" -p "${at}" -m "main moves on")
  git -C "${MOVES_FROM}" push -q origin "${on}:refs/heads/main"
}
if [[ -n ${GATE_ENDS:-} ]]; then
  echo "fatal: the gate was stopped" >&2
  exit "${GATE_ENDS}"
fi
if [[ -n ${MOVES_ALWAYS:-} || ! -e ${MOVES_ONCE} ]]; then
  : > "${MOVES_ONCE}"
  move
fi
code=0
bash "${RACE_GATE}" "$@" || code=$?
if [[ -n ${MOVES_AFTER_ALWAYS:-} ]]; then
  move
elif [[ -n ${MOVES_AFTER:-} && ! -e ${MOVES_AFTER} ]]; then
  : > "${MOVES_AFTER}"
  move
fi
exit "${code}"
GATE
git add scripts/merge-gate.sh
git commit -q -m "a gate that moves main"
moving=$(git rev-parse HEAD)
git push -q origin HEAD:main
export RACE_GATE=${gate} MOVES_ONCE="${work}/moved-once" MOVES_FROM="${work}/peer"
once=$(adds "${moving}" once)
rode goes "riding ${once:0:12}" "a train is made on the main that will move twice" make "${once}"
twice=$(made)
pass "${twice}"
west=$(moves "${moving}")
rode goes "main moved again under" \
  "a train main moves under once more as it lands made again is laid again and lands" \
  land "${twice}"
git fetch -q origin main
landed=$(git rev-parse refs/remotes/origin/main)
under=$(git log -1 --format='%P %s' "${landed}^1")
if [[ ${under} != "${west} main moves on" ]]; then
  echo "FAIL it lands on the main that moved last, the one the gate's move" \
    "made on ${west:0:12}: ${under}" >&2
  failed=1
fi
if [[ $(git rev-parse -q --verify "${landed}^2" || true) != "${once}" ]]; then
  echo "FAIL and lays the same head there: ${said}" >&2
  failed=1
fi
if [[ ${said} != *"merge-gate: ${landed:0:12} holds main and is ${twice:0:12} made again there"* ]]; then
  echo "FAIL and what lands is the tip the gate said yes of: ${said}" >&2
  failed=1
fi
# Laid once more, the tip is judged as the first was: a pass grown old
# meanwhile still doesn't carry, and the writer is told to build.
rm "${MOVES_ONCE}"
aging=$(adds "${landed}" aging)
rode goes "riding ${aging:0:12}" "a train whose pass will be old" make "${aging}"
aged=$(made)
pass "${aged}"
touch -d '31 minutes ago' "${MERGE_GATE_PASSED}/${aged}"
moves "${landed}" > /dev/null
rode refuses "more than the thirty minutes a pass carries for" \
  "a tip laid once more is refused as the gate refuses it" land "${aged}"
if [[ ${said} != *"main moved again under"*"build the checks there, then land that"* ]]; then
  echo "FAIL laid once more and refused for its pass, it is told to build: ${said}" >&2
  failed=1
fi
git fetch -q origin main
landed=$(git rev-parse refs/remotes/origin/main)
# Main moving once the gate has refused such a pass is seen too: the
# tip named to build at is one laid onto the main that moved, since a
# tip that no longer holds main would be built for nothing.
pass "${aged}"
touch -d '31 minutes ago' "${MERGE_GATE_PASSED}/${aged}"
MOVES_AFTER="${work}/moved-after-no" rode refuses "build the checks there, then land that" \
  "a tip refused for its pass while main moves on is laid once more before it is named" \
  land "${aged}"
named=$(sed -n 's/.*pushed as train\/\([0-9a-f]\{12\}\): build the checks there, then land that.*/\1/p' \
  <<< "${said}")
git fetch -q origin main
landed=$(git rev-parse refs/remotes/origin/main)
if ! git merge-base --is-ancestor "${landed}" "${named:-none}" 2> /dev/null; then
  echo "FAIL the tip named to build at holds main as it is, ${landed:0:12}:" \
    "${said}" >&2
  failed=1
fi
# Main moving between the gate's yes and the push is met the same way:
# the push refuses rather than force, and the heads are laid once more.
after=$(adds "${landed}" after)
rode goes "riding ${after:0:12}" "a train is made on the main that moves after the gate" \
  make "${after}"
judged=$(made)
pass "${judged}"
west=$(moves "${landed}")
MOVES_AFTER="${work}/moved-after" rode goes "main moved again under" \
  "a train main moves under between the gate's yes and the push is laid again and lands" \
  land "${judged}"
git fetch -q origin main
landed=$(git rev-parse refs/remotes/origin/main)
under=$(git log -1 --format='%P %s' "${landed}^1")
if [[ ${under} != "${west} main moves on" || ${said} != *"main is now ${landed:0:12}"* ]]; then
  echo "FAIL it lands on the main that moved after the gate's yes, made on" \
    "${west:0:12}: ${under}: ${said}" >&2
  failed=1
fi
if [[ ${said} != *"merge-gate: ${landed:0:12} holds main and is ${judged:0:12} made again there"* ]]; then
  echo "FAIL and what lands is the tip the gate said yes of: ${said}" >&2
  failed=1
fi
# Main moving between the train's reading of it and the gate's is met
# so too, for a tip that held main as the train read it: the gate
# refuses it as not holding main, and its heads are laid onto the main
# that moved, on the pass kept at it. Until 7 December 2026 the landing
# ended on the gate's refusal.
rm "${MOVES_ONCE}"
early=$(adds "${landed}" early)
rode goes "riding ${early:0:12}" "a train is made on a main that moves as the gate reads it" \
  make "${early}"
read_early=$(made)
pass "${read_early}"
rode goes "is ${read_early:0:12} made again there" \
  "a tip that held main until the gate read main is laid again and lands" land "${read_early}"
git fetch -q origin main
landed=$(git rev-parse refs/remotes/origin/main)
under=$(git log -1 --format=%s "${landed}^1")
if [[ ${under} != "main moves on" || ${said} != *"main is now ${landed:0:12}"* ]]; then
  echo "FAIL it lands on the main that moved as the gate read it: ${under}:" \
    "${said}" >&2
  failed=1
fi
if [[ ${said} != *"main moved under ${read_early:0:12}, so its heads are laid again"* \
  || ${said} == *"main moved again under"* ]]; then
  echo "FAIL main moved under it once, said once and not as moving again:" \
    "${said}" >&2
  failed=1
fi
# A push refused while main stood still is no moved main: nothing is
# laid again, and the landing fails saying so. Origin refuses any push
# to main while REFUSES names a file that is there.
printf '#!%s\n' "${BASH}" > "${work}/origin.git/hooks/pre-receive"
cat >> "${work}/origin.git/hooks/pre-receive" << HOOK
while read -r _ _ ref; do
  if [[ \${ref} == refs/heads/main && -e ${work}/refuses ]]; then
    echo "origin refuses main" >&2
    exit 1
  fi
done
HOOK
chmod +x "${work}/origin.git/hooks/pre-receive"
stood=$(adds "${landed}" stood)
rode goes "riding ${stood:0:12}" "a train is made on a main about to refuse" make "${stood}"
still=$(made)
pass "${still}"
west=$(moves "${landed}")
: > "${work}/refuses"
rode refuses "couldn't be pushed as main, though main didn't move" \
  "a tip made again whose push is refused while main stands still doesn't land" land "${still}"
if [[ ${said} == *"main moved again under"* ]]; then
  echo "FAIL and isn't laid again, as no main moved: ${said}" >&2
  failed=1
fi
points refs/heads/main "${west}" "and main stays where it was"
# A push that lands and still says it failed has landed: main is the
# tip, and the landing says so rather than that nothing landed.
rm "${work}/refuses"
git push -q origin "${base}:refs/tags/main"
mkdir "${work}/lying"
real_git=$(command -v git)
printf '#!%s\n' "${BASH}" > "${work}/lying/git"
cat >> "${work}/lying/git" << LIAR
if [[ \$1 == push && \${!#} == *:refs/heads/main ]]; then
  "${real_git}" "\$@"
  exit 1
fi
exec "${real_git}" "\$@"
LIAR
chmod +x "${work}/lying/git"
PATH="${work}/lying:${PATH}" rode goes "made again, on the pass kept there" \
  "a push that landed and said it failed is a landing" land "${still}"
# By the branch's whole name: the remote's tag named main still stands,
# and fetched by the short name it is the tag that is read.
git fetch -q origin refs/heads/main
landed=$(git rev-parse refs/remotes/origin/main)
under=$(git rev-parse "${landed}^1")
if [[ ${under} != "${west}" || ${said} != *"main is now ${landed:0:12}"* ]]; then
  echo "FAIL and main is the tip made again on ${west:0:12}: ${said}" >&2
  failed=1
fi
# The reading of main a failed push is followed by brings none of the
# remote's tags either.
if git rev-parse -q --verify refs/tags/main > /dev/null; then
  echo "FAIL the reading of main after a push that said it failed brings" \
    "none of the remote's tags into the checkout" >&2
  failed=1
  git tag -d main > /dev/null
fi
git push -q origin --delete refs/tags/main
# A push that fails, with main unreadable after it, leaves the train
# not knowing whether its tip landed, and it says that: until 7 December
# 2026 it ended on git's words about the fetch, and none on the landing.
mkdir "${work}/deaf"
printf '#!%s\n' "${BASH}" > "${work}/deaf/git"
cat >> "${work}/deaf/git" << DEAF
if [[ \$1 == push && \${!#} == *:refs/heads/main ]]; then
  : > "${work}/deafened"
  echo "the remote hung up" >&2
  exit 1
fi
if [[ \$1 == fetch && -e ${work}/deafened ]]; then
  echo "the remote hung up" >&2
  exit 128
fi
exec "${real_git}" "\$@"
DEAF
chmod +x "${work}/deaf/git"
unheard=$(adds "${landed}" unheard)
rode goes "riding ${unheard:0:12}" "a train is made on a main about to go unread" make "${unheard}"
unread=$(made)
pass "${unread}"
PATH="${work}/deaf:${PATH}" rode refuses "whether ${unread:0:12} landed isn't known" \
  "a push that failed with main unreadable after it says the landing isn't known" \
  land "${unread}"
if [[ ${said} != *"land ${unread} again"* ]]; then
  echo "FAIL and says to land it again, which says so if main holds it:" \
    "${said}" >&2
  failed=1
fi
if [[ ${said} == *"though main didn't move"* ]]; then
  echo "FAIL and says nothing of where main is, having read none: ${said}" >&2
  failed=1
fi
rm "${work}/deafened"
points refs/heads/main "${landed}" "and main stays where it was, the push having failed"
# Of a tip made again, the tip to land again is the one that passed:
# the one made of it holds no pass of its own.
landed=$(moves "${landed}")
PATH="${work}/deaf:${PATH}" rode refuses "land ${unread} again" \
  "a tip made again whose push failed with main unreadable is landed again as the tip that passed" \
  land "${unread}"
if [[ ${said} != *"landed isn't known"* || ${said} == *"whether ${unread:0:12} landed"* ]]; then
  echo "FAIL and the landing not known is the tip made again's, not" \
    "${unread:0:12}'s: ${said}" >&2
  failed=1
fi
rm "${work}/deafened"
points refs/heads/main "${landed}" "and main stays where it moved to"
# The other half of not knowing: the push landed, said it failed, and
# main went unread after it. Landed again, as it is told to be, the
# train says main holds it.
mkdir "${work}/lying-deaf"
printf '#!%s\n' "${BASH}" > "${work}/lying-deaf/git"
cat >> "${work}/lying-deaf/git" << DEAF
if [[ \$1 == push && \${!#} == *:refs/heads/main ]]; then
  "${real_git}" "\$@"
  : > "${work}/deafened"
  exit 1
fi
if [[ \$1 == fetch && -e ${work}/deafened ]]; then
  echo "the remote hung up" >&2
  exit 128
fi
exec "${real_git}" "\$@"
DEAF
chmod +x "${work}/lying-deaf/git"
quiet=$(adds "${landed}" quiet)
rode goes "riding ${quiet:0:12}" "a train is made whose landing will go unheard" make "${quiet}"
unheard_of=$(made)
pass "${unheard_of}"
PATH="${work}/lying-deaf:${PATH}" rode refuses "land ${unheard_of} again" \
  "a push that landed, said it failed and left main unread says the landing isn't known" \
  land "${unheard_of}"
if [[ ${said} != *"whether ${unheard_of:0:12} landed isn't known"* ]]; then
  echo "FAIL and says the landing isn't known: ${said}" >&2
  failed=1
fi
rm "${work}/deafened"
rode goes "main already holds ${unheard_of:0:12}" \
  "and landed again, it says main holds it" land "${unheard_of}"
landed=${unheard_of}
# A tip that holds main and that the gate refuses, as one nothing
# passed at, ends on the gate's own words: nothing is laid again, and
# nothing is said of a tip made again.
unbuilt=$(adds "${landed}" unbuilt)
rode goes "riding ${unbuilt:0:12}" "a train is made that nothing is built at" make "${unbuilt}"
unpassed=$(made)
rode refuses "says these passed at ${unpassed:0:12}" \
  "a tip that holds main with no check passed at it is refused as the gate refuses it" \
  land "${unpassed}"
if [[ ${said} == *"made again"* || ${said} == *"laid again"* || ${said} == *"merge-train:"* ]]; then
  echo "FAIL and the train adds no word of its own to the gate's: ${said}" >&2
  failed=1
fi
# Where main moves once the gate has refused it so, its head is laid
# onto the main that moved and the gate asked of the pass, of which
# there is none: the tip to build at is the one made again, which
# holds main, since the one named would be built for nothing.
MOVES_AFTER="${work}/moved-after-unpassed" rode refuses "build the checks there, then land that" \
  "a tip nothing passed at, under a main that moved once it was refused, is laid again" \
  land "${unpassed}"
named=$(sed -n 's/.*pushed as train\/\([0-9a-f]\{12\}\): build the checks there, then land that.*/\1/p' \
  <<< "${said}")
git fetch -q origin main
landed=$(git rev-parse refs/remotes/origin/main)
if ! git merge-base --is-ancestor "${landed}" "${named:-none}" 2> /dev/null; then
  echo "FAIL and the tip named to build at holds main as it is, ${landed:0:12}:" \
    "${said}" >&2
  failed=1
fi
# A main that moves every time a tip made again is pushed ends the
# laying after three more, told to land the passed tip again, never
# to build what already passed. Main moves here once the gate has
# said yes, so each push is lost: until the change after 10 December
# 2026's sixth the three were reached as well by a main that moved
# before the gate judged, which costs a landing no check.
ever=$(adds "${landed}" ever)
rode goes "riding ${ever:0:12}" "a train is made on the main that never rests" make "${ever}"
restless=$(made)
pass "${restless}"
moves "${landed}" > /dev/null
MOVES_AFTER_ALWAYS=1 MERGE_TRAIN_LASTS=120 rode refuses "land ${restless} again" \
  "a train main keeps moving under stops being laid again, and is told to land again" \
  land "${restless}"
if [[ ${said} == *"build the checks there"* ]]; then
  echo "FAIL a train main only moved under isn't told to build its checks" \
    "again: ${said}" >&2
  failed=1
fi
laid_again=$(grep -c "main moved again under" <<< "${said}") || laid_again=0
if [[ ${laid_again} != 3 ]]; then
  echo "FAIL it is laid again three times more and no further, not" \
    "${laid_again}: ${said}" >&2
  failed=1
fi
if [[ ${said} != *"under each of the 4 tips made of it here"* ]]; then
  echo "FAIL and it counts the four tips made of it: ${said}" >&2
  failed=1
fi
git fetch -q origin main
west=$(git rev-parse refs/remotes/origin/main)
# The same of a tip that held main as the train read it: the first
# laying is of a tip main moved under, said so, and each of the two
# after it as main moving again; then it is told to land again.
resting=$(adds "${west}" resting)
rode goes "riding ${resting:0:12}" "a train is made on the main that moves at each asking" \
  make "${resting}"
unresting=$(made)
pass "${unresting}"
MOVES_AFTER_ALWAYS=1 MERGE_TRAIN_LASTS=120 rode refuses "land ${unresting} again" \
  "a tip that held main, under a main that never rests, is told to land again" \
  land "${unresting}"
if [[ ${said} == *"build the checks there"* ]]; then
  echo "FAIL a tip main only moved under isn't told to build its checks" \
    "again: ${said}" >&2
  failed=1
fi
laid_again=$(grep -c "main moved again under" <<< "${said}") || laid_again=0
if [[ ${laid_again} != 2 ]]; then
  echo "FAIL its first laying is main moving under it, and two more are" \
    "main moving again, not ${laid_again}: ${said}" >&2
  failed=1
fi
# Three tips were made of it, and it was the fourth main moved under:
# until the change after 7 December 2026 it was told of four made.
if [[ ${said} != *"under each of the 3 tips made of it here"* ]]; then
  echo "FAIL and it counts the three tips made of it, not itself: ${said}" >&2
  failed=1
fi
git fetch -q origin main
west=$(git rev-parse refs/remotes/origin/main)
# A round that ends before its push costs a landing no check, and is
# counted against it no more: a main that moves before the gate judges
# each tip made again is laid onto for as long as a pass carries, or
# as MERGE_TRAIN_LASTS says in seconds where that is less, and only
# then is the landing told to land again. Until the change after 10
# December 2026's sixth three such rounds ended it, and a main that
# took four merges in ten minutes sent a writer back to land again.
hasty=$(adds "${west}" hasty)
rode goes "riding ${hasty:0:12}" "a train is made on the main that moves before each judging" \
  make "${hasty}"
hurried=$(made)
pass "${hurried}"
moves "${west}" > /dev/null
MOVES_ALWAYS=1 MERGE_TRAIN_LASTS=6 rode refuses "land ${hurried} again" \
  "a train main moves under before each judging is laid again for as long as it was told" \
  land "${hurried}"
if [[ ${said} != *"as long as a pass carries or as it was told to go on"* ]]; then
  echo "FAIL and it says it went on as long as a pass carries or as it was" \
    "told: ${said}" >&2
  failed=1
fi
if [[ ${said} == *"build the checks there"* ]]; then
  echo "FAIL a train main only moved under isn't told to build its checks" \
    "again: ${said}" >&2
  failed=1
fi
laid_again=$(grep -c "main moved again under" <<< "${said}") || laid_again=0
if ((laid_again < 4)); then
  echo "FAIL no round that ended before its push is counted against it: it" \
    "was laid again ${laid_again} times in six seconds and no more: ${said}" >&2
  failed=1
fi
git fetch -q origin main
west=$(git rev-parse refs/remotes/origin/main)

# An end of the gate that is neither its yes nor a refusal of its own,
# 1 or 3, is no verdict: git failed under it, or it was stopped. Until
# the change after 7 December 2026 the train read any such end as the
# gate's considered no, and told the writer of a tip made again that
# no build would change it and to make the train again.
stopped=$(adds "${west}" stopped)
rode goes "riding ${stopped:0:12}" "a train is made that the gate will be stopped over" \
  make "${stopped}"
halted=$(made)
pass "${halted}"
GATE_ENDS=2 rode refuses "the gate ended 2 without judging ${halted:0:12}" \
  "a tip the gate was stopped over is said as not judged" land "${halted}"
if [[ ${said} != *"land ${halted} again"* ]]; then
  echo "FAIL and it is told to land the tip again: ${said}" >&2
  failed=1
fi
points refs/heads/main "${west}" "and nothing lands"
west=$(moves "${west}")
GATE_ENDS=128 rode refuses "the gate ended 128 without judging" \
  "a tip made again the gate was stopped over is said as not judged" land "${halted}"
if [[ ${said} == *"no build of its checks would change that"* \
  || ${said} == *"build the checks there"* ]]; then
  echo "FAIL and it is told neither to build nor that no build would help:" \
    "${said}" >&2
  failed=1
fi
if [[ ${said} != *"land ${halted} again"* ]]; then
  echo "FAIL and it is told to land the tip that passed again: ${said}" >&2
  failed=1
fi
points refs/heads/main "${west}" "and nothing lands"
# Main's copy of the gate that git can't show judges nothing either:
# the train reads git's end there, not that of a bash given nothing
# to run, which ends well.
mkdir "${work}/unshown"
printf '#!%s\n' "${BASH}" > "${work}/unshown/git"
cat >> "${work}/unshown/git" << UNSHOWN
if [[ \$1 == show && \$2 == *":${crate_under:+${crate_under}/}scripts/merge-gate.sh" ]]; then
  echo "fatal: the gate can't be shown" >&2
  exit 128
fi
exec "${real_git}" "\$@"
UNSHOWN
chmod +x "${work}/unshown/git"
hidden=$(adds "${west}" hidden)
rode goes "riding ${hidden:0:12}" "a train is made that main's gate won't be shown for" \
  make "${hidden}"
unshown=$(made)
pass "${unshown}"
PATH="${work}/unshown:${PATH}" rode refuses \
  "the gate ended 128 without judging ${unshown:0:12}" \
  "a tip main's copy of the gate couldn't be shown for is said as not judged" \
  land "${unshown}"
points refs/heads/main "${west}" "and nothing lands, no gate having run"
# Nor is a train made where nothing says whether a head owes tests:
# making it asks main's copy of the gate first, and a copy git can't
# show, or a gate git failed under, has said neither, so nothing is
# pushed for a builder to begin on.
unasked=$(adds "${west}" unasked)
trains_before=$(git ls-remote origin 'refs/heads/train/*')
PATH="${work}/unshown:${PATH}" rode refuses \
  "main's copy of ${crate_under:+${crate_under}/}scripts/merge-gate.sh couldn't be read" \
  "a train main's copy of the gate can't be shown for isn't made" make "${unasked}"
mkdir "${work}/undiffed"
printf '#!%s\n' "${BASH}" > "${work}/undiffed/git"
cat >> "${work}/undiffed/git" << UNDIFFED
if [[ " \$* " == *" diff-tree "* ]]; then
  echo "fatal: the trees can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
UNDIFFED
chmod +x "${work}/undiffed/git"
PATH="${work}/undiffed:${PATH}" rode refuses \
  "mend what it names of a head, where it names one, then make the train again" \
  "a train git failed under the gate for, asked what its tip owes, isn't made" \
  make "${unasked}"
if [[ ${said} != *"trees can't be read"*"the gate ended 4 of "*", asked what tests"* ]]; then
  echo "FAIL and what git said as it failed stands above the train's words: ${said}" >&2
  failed=1
fi
trains_after=$(git ls-remote origin 'refs/heads/train/*')
if [[ ${trains_after} != "${trains_before}" ]]; then
  echo "FAIL and neither pushes a train" >&2
  failed=1
fi
# A git that ends 1 under the gate ends as the gate's refusal does,
# and is none: the gate says it judged nothing and ends 4, so the train
# says the tip wasn't judged. Until the change after 7 December 2026
# the gate ended 1 there, and a tip made again was told no build would
# change it.
mkdir "${work}/listless"
printf '#!%s\n' "${BASH}" > "${work}/listless/git"
cat >> "${work}/listless/git" << LISTLESS
if [[ \$1 == ls-tree ]]; then
  echo "fatal: the tree can't be listed" >&2
  exit 1
fi
exec "${real_git}" "\$@"
LISTLESS
chmod +x "${work}/listless/git"
PATH="${work}/listless:${PATH}" rode refuses \
  "the gate ended 4 without judging ${unshown:0:12}" \
  "a tip git ended 1 under the gate for is said as not judged" land "${unshown}"
points refs/heads/main "${west}" "and nothing lands"
west=$(moves "${west}")
PATH="${work}/listless:${PATH}" rode refuses "the gate ended 4 without judging" \
  "nor is a tip made again that git ended 1 under the gate for" land "${unshown}"
if [[ ${said} == *"no build of its checks would change that"* \
  || ${said} != *"land ${unshown} again"* ]]; then
  echo "FAIL and it is told to land the tip that passed again, not that no" \
    "build would help: ${said}" >&2
  failed=1
fi
points refs/heads/main "${west}" "and nothing lands"

# Main moves while the gate judges a tip that held it: the push that
# would land refuses rather than force, main keeps what came first, and
# the tip's heads are laid again onto it, since its pass carries as any
# passed tip's does. Until 7 December 2026 the writer was told to make
# the train again, and so to build its checks again. Main's gate here
# lets the tip through, then lands another change before the train can,
# from the clone of another's, so only the train's fetch says main moved.
git checkout -q -b racing "${west}"
cat > scripts/merge-gate.sh << 'GATE'
#!/usr/bin/env bash
set -euo pipefail
if [[ ${1:-} == --owes ]]; then
  exec bash "${RACE_GATE}" "$@"
fi
bash "${RACE_GATE}" "$@"
git -C "${MOVES_FROM}" fetch -q origin "${RACE_FIRST}"
git -C "${MOVES_FROM}" push -q origin "${RACE_FIRST}:refs/heads/main"
GATE
git add scripts/merge-gate.sh
git commit -q -m "a gate that races"
racing=$(git rev-parse HEAD)
git push -q origin HEAD:main
interloper=$(commit interloper)
# Held by origin under a name of its own, for the peer to fetch.
git push -q origin "${interloper}:refs/heads/interloper"
export RACE_GATE=${gate} RACE_FIRST=${interloper}
git checkout -q -b race "${racing}"
echo race > race
git add race
git commit -q -m race
race=$(git rev-parse HEAD)
rode goes "riding ${race:0:12}" "a train is made on the racing main" make "${race}"
raced=$(made)
pass "${raced}"
rode goes "main moved under ${raced:0:12}, so its heads are laid again" \
  "a train main moved under while its gate judged is laid again and lands" land "${raced}"
git fetch -q origin main
interloper_tip=$(git rev-parse refs/remotes/origin/main)
under=$(git rev-parse "${interloper_tip}^1")
rides=$(git rev-parse "${interloper_tip}^2")
if [[ ${under} != "${interloper}" || ${rides} != "${race}" \
  || ${said} != *"holds main and is ${raced:0:12} made again there"* ]]; then
  echo "FAIL main keeps the change that landed first, with the train's head" \
    "laid onto it: ${said}" >&2
  failed=1
fi
if [[ ${said} == *"make the train again"* ]]; then
  echo "FAIL a passed train that lost its push isn't told to be made" \
    "again: ${said}" >&2
  failed=1
fi
if [[ ${said} == *"main moved again under"* ]]; then
  echo "FAIL main moved under it once, which isn't said as moving" \
    "again: ${said}" >&2
  failed=1
fi
interloper=${interloper_tip}
export RACE_FIRST=${interloper}

# A main whose tip is signed, as mycelium's is, read where the checkout
# has git show each signature: git's words about that one are no part
# of main's date, which until 4 December 2026 they were.
git config commit.gpgsign true
git config log.showSignature true
git checkout -q -b sealed "${interloper}"
sealed=$(commit sealed)
merges "${sealed}" 1 signed "the stand-in for a signed main is"
git push -q origin HEAD:main
git checkout -q -b onward "${sealed}"
onward=$(commit onward)
rode goes "riding ${onward:0:12};" \
  "a train made on a signed main where git shows signatures" make "${onward}"
git config --unset log.showSignature
# That signed train, made here, lands said to be signed and no more:
# the checkout wrote each signature itself. Main's gate here is still
# the one that lands RACE_FIRST first, which as main's own tip moves
# nothing.
here=$(made)
pass "${here}"
RACE_FIRST=${sealed} rode goes "main is now ${here:0:12}" \
  "a signed train this checkout made lands" land "${here}"
if [[ ${said} != *"each of its 1 merges signed." ]]; then
  echo "FAIL landing a signed train this checkout made says nothing after" \
    "whether its merges are signed: ${said}" >&2
  failed=1
fi

# A train of one merge on `main` that this checkout never pushed, as one
# made in another checkout is, said as its tip: `name` is its rider's
# branch, and what follows is how the merge is written, -S for a signed
# one. It is pushed and every check a merge waits for passed at it.
stand_in() {
  local main=$1 name=$2 rider tip
  shift 2
  git checkout -q -b "${name}" "${main}"
  rider=$(commit "${name}")
  tip=$(git commit-tree "$@" "${rider}^{tree}" -p "${main}" -p "${rider}" -m "${name}")
  git push -q origin "${tip}:refs/heads/train/${tip:0:12}"
  pass "${tip}"
  echo "${tip}"
}
headers_only="This checkout has no record of making this train, so all it"
headers_only+=" knows of those merges is their headers, which anyone who can"
headers_only+=" push a branch can write."

# A signed train this checkout never pushed, signed by whoever made it.
# It lands, since the gate judges its tip as it does any other, but
# said to be signed only as its headers say: until 5 December 2026 it
# was said to be signed just as one made here is, on a header anyone
# who can push a branch can write. It differs from the landing above in
# the record alone.
elsewhere=$(stand_in "${here}" elsewhere -S)
merges "${elsewhere}" 1 signed "the stand-in for a train signed elsewhere is"
RACE_FIRST=${here} rode goes "each of its 1 merges signed. ${headers_only}" \
  "a signed train this checkout didn't make lands, said to be signed only as its headers say" \
  land "${elsewhere}"
points refs/heads/main "${elsewhere}" "a train made elsewhere lands as the gate lets it"

# The same from a clone that never made a train, so keeps no record at
# all, as whoever lands another's train is.
afar=$(stand_in "${elsewhere}" afar -S)
into "${work}/peer"
theirs=$(git rev-parse --path-format=absolute --git-common-dir)
if [[ -e ${theirs}/merge-trains ]]; then
  echo "FAIL the clone that made no train keeps a record of some" >&2
  exit 1
fi
RACE_FIRST=${elsewhere} rode goes "each of its 1 merges signed. ${headers_only}" \
  "a signed train lands from a clone with no record of any, said the same" \
  land "${afar}"
into "${work}/tree"
points refs/heads/main "${afar}" "a train lands from a clone that made none"
git config --unset commit.gpgsign

# An unsigned train made elsewhere has no header to doubt, so its
# landing says it is unsigned and no more.
plain=$(stand_in "${afar}" plain)
merges "${plain}" 1 unsigned "the stand-in for an unsigned train made elsewhere is"
RACE_FIRST=${afar} rode goes "main is now ${plain:0:12}" \
  "an unsigned train this checkout didn't make lands" land "${plain}"
if [[ ${said} != *"none of its 1 merges signed." ]]; then
  echo "FAIL landing an unsigned train made elsewhere doubts headers it" \
    "hasn't: ${said}" >&2
  failed=1
fi

# Whether the stand-in for git under `$1` played its part since this
# last asked, so a case isn't passed by a stand-in git never reached.
played() {
  if [[ ! -e ${work}/$1/played ]]; then
    echo "FAIL $2: the stand-in for git played no part" >&2
    failed=1
  fi
  rm -f "${work}/$1/played"
}
# As `points`, of the one ref named so whole: git lists every ref
# whose name ends as the one asked does.
whole() {
  local ref=$1 want=$2 why=$3 sha name listed at=""
  listed=$(git ls-remote origin "${ref}")
  while read -r sha name; do
    [[ ${name} != "${ref}" ]] || at=${sha}
  done <<< "${listed}"
  if [[ ${at} != "${want}" ]]; then
    echo "FAIL ${why}: ${ref} is at ${at:-nothing}" >&2
    failed=1
  fi
}

# Every lander sweeps the trains main has moved past, and deletes its
# own once it has landed. Where a delete fails and the branch still
# stands, git's words are said and that the train couldn't be deleted,
# and the train made or landed goes on all the same. The stand-ins
# here answer a delete of a train's branch by its short name or its
# whole one.
swept_at=${plain}
mkdir "${work}/held-fast"
printf '#!%s\n' "${BASH}" > "${work}/held-fast/git"
cat >> "${work}/held-fast/git" << HELD
if [[ \$1 == push && " \$* " == *" --delete "*"train/"* ]]; then
  : > "${work}/held-fast/played"
  echo "the remote hung up" >&2
  exit 1
fi
exec "${real_git}" "\$@"
HELD
chmod +x "${work}/held-fast/git"
lingering=$(stand_in "${afar}" lingers)
staying=$(adds "${swept_at}" stays)
PATH="${work}/held-fast:${PATH}" rode goes "riding ${staying:0:12}" \
  "a train is made though one main moved past can't be deleted" make "${staying}"
words="couldn't delete the spent train/${lingering:0:12}."
if [[ ${said} != *"the remote hung up"*"${words}"* ]]; then
  echo "FAIL and git's words are said, and that it couldn't be deleted: ${said}" >&2
  failed=1
fi
played held-fast "a train is made though one main moved past can't be deleted"
# Neither is said where the tip is, which is the last line there.
told=$(PATH="${work}/held-fast:${PATH}" bash "${train}" make "${staying}" 2> /dev/null) || true
if [[ ${told} == *"couldn't delete"* || ${told} == *"hung up"* ]]; then
  echo "FAIL and neither is said where the train's tip is: ${told}" >&2
  failed=1
fi
rm -f "${work}/held-fast/played"
points "refs/heads/train/${lingering:0:12}" "${lingering}" \
  "and the train main moved past stands"
git push -q origin --delete "train/${lingering:0:12}"
stayed=$(made)
pass "${stayed}"
PATH="${work}/held-fast:${PATH}" RACE_FIRST=${swept_at} \
  rode goes "main is now ${stayed:0:12}" \
  "a train lands though its own branch can't be deleted after" land "${stayed}"
words="couldn't delete train/${stayed:0:12}; it's spent."
if [[ ${said} != *"the remote hung up"*"${words}"* ]]; then
  echo "FAIL and git's words are said, and that it is spent: ${said}" >&2
  failed=1
fi
played held-fast "a train lands though its own branch can't be deleted after"
points "refs/heads/train/${stayed:0:12}" "${stayed}" "and its branch stands"
git push -q origin --delete "train/${stayed:0:12}"
swept_at=${stayed}
# Nor is a branch that can't be read after a failed delete taken as
# gone: here git deletes it, says it failed, and won't say whether
# the branch stands. Git's words of the delete are said first, then
# its words of the read, then that the train couldn't be deleted, and
# last that whether it stands isn't known.
unread_after=$(stand_in "${plain}" lingers-unread)
mkdir "${work}/unread-after"
printf '#!%s\n' "${BASH}" > "${work}/unread-after/git"
cat >> "${work}/unread-after/git" << UNREAD
if [[ \$1 == push && " \$* " == *" --delete "*"train/"* ]]; then
  "${real_git}" "\$@"
  echo "the remote hung up" >&2
  exit 1
fi
if [[ \$1 == ls-remote && \${!#} == refs/heads/train/${unread_after:0:12} ]]; then
  : > "${work}/unread-after/played"
  echo "the line went dead" >&2
  exit 128
fi
exec "${real_git}" "\$@"
UNREAD
chmod +x "${work}/unread-after/git"
unsure=$(adds "${swept_at}" unsure)
PATH="${work}/unread-after:${PATH}" rode goes "riding ${unsure:0:12}" \
  "a train is made though whether one was deleted can't be read" make "${unsure}"
if [[ ${said} != *"couldn't delete the spent train/${unread_after:0:12}."* ]]; then
  echo "FAIL a branch unread after a failed delete isn't taken as gone: ${said}" >&2
  failed=1
fi
played unread-after "a train is made though whether one was deleted can't be read"
unknown="whether train/${unread_after:0:12} still stands isn't known: origin"
unknown+=" couldn't be read after, as git says above."
words="couldn't delete the spent train/${unread_after:0:12}."
if [[ ${said} != *"the remote hung up"*"the line went dead"*"${words}"*"${unknown}"* ]]; then
  echo "FAIL and each is said in the order it came, the unknown last: ${said}" >&2
  failed=1
fi
# A train's name is its pusher's to choose as well: one a shell would
# run is said on no road of the sweep, nor are git's words of it.
# Until the change after 11 December 2026's tenth the sweep said the
# name where its delete failed, which its pusher can make it do by
# moving the branch. Here git refuses the delete in words that hold
# the name, and then can't read it.
odd_train="train/gone;touch\${IFS}ran;\$(id)"
git push -q origin "${unread_after}:refs/heads/${odd_train}"
mkdir "${work}/odd-train"
printf '#!%s\n' "${BASH}" > "${work}/odd-train/git"
cat >> "${work}/odd-train/git" << ODDTRAIN
if [[ \$1 == push && " \$* " == *" --delete "*"train/gone"* ]]; then
  echo "error: failed to push \${!#}" >&2
  exit 1
fi
if [[ \$1 == ls-remote && \${!#} == refs/heads/train/gone* ]]; then
  : > "${work}/odd-train/played"
  echo "fatal: couldn't read \${!#}" >&2
  exit 128
fi
exec "${real_git}" "\$@"
ODDTRAIN
chmod +x "${work}/odd-train/git"
odd_swept=$(adds "${swept_at}" odd-swept)
PATH="${work}/odd-train:${PATH}" rode goes "riding ${odd_swept:0:12}" \
  "a train is made though one a shell would run can't be deleted" \
  make "${odd_swept}"
played odd-train "a train is made though one a shell would run can't be deleted"
for each in \
  "merge-train: what git said of that branch holds its name, so it isn't said here." \
  "merge-train: couldn't delete that spent train, which origin listed at ${unread_after:0:12}." \
  "merge-train: whether that branch still stands isn't known: origin couldn't be read after."; do
  if [[ ${said} != *"${each}"* ]]; then
    echo "FAIL a spent train whose name a shell would run is swept unnamed" \
      "where its delete fails (${each}): ${said}" >&2
    failed=1
  fi
done
if [[ ${said} == *'gone;touch'* ]]; then
  echo "FAIL and neither git's words of it nor the sweep's say its" \
    "name: ${said}" >&2
  failed=1
fi
# The road its pusher can force is the one where the delete is
# refused and the branch, read back, stands: there too only that
# git said something, and that the train couldn't be deleted.
mkdir "${work}/odd-stands"
printf '#!%s\n' "${BASH}" > "${work}/odd-stands/git"
cat >> "${work}/odd-stands/git" << ODDSTANDS
if [[ \$1 == push && " \$* " == *" --delete "*"train/gone"* ]]; then
  : > "${work}/odd-stands/played"
  echo "error: failed to push \${!#}" >&2
  exit 1
fi
exec "${real_git}" "\$@"
ODDSTANDS
chmod +x "${work}/odd-stands/git"
odd_stood=$(adds "${swept_at}" odd-stood)
PATH="${work}/odd-stands:${PATH}" rode goes "riding ${odd_stood:0:12}" \
  "a train is made though one a shell would run stands undeleted" \
  make "${odd_stood}"
played odd-stands "a train is made though one a shell would run stands undeleted"
for each in \
  "merge-train: what git said of that branch holds its name, so it isn't said here." \
  "merge-train: couldn't delete that spent train, which origin listed at ${unread_after:0:12}."; do
  if [[ ${said} != *"${each}"* ]]; then
    echo "FAIL a spent train whose name a shell would run is unnamed" \
      "where it stands after a refused delete (${each}): ${said}" >&2
    failed=1
  fi
done
if [[ ${said} == *'gone;touch'* || ${said} == *"isn't known"* ]]; then
  echo "FAIL and its name isn't said, nor that whether it stands isn't" \
    "known: ${said}" >&2
  failed=1
fi
# The twelve letters are said only where each is a hex digit. Git
# takes a name where it takes an id, so a listing that gives such
# a train a name for its commit is swept as that name reads in
# this checkout, and the train is said as that spent train and no
# more. Until the change after 11 December 2026's thirteenth the
# name's first twelve letters were said. Here origin's listing
# gives a branch of this checkout as the train's commit, and git
# refuses the delete.
git branch -q listed-by-name "${unread_after}"
mkdir "${work}/odd-listed"
printf '#!%s\n' "${BASH}" > "${work}/odd-listed/git"
cat >> "${work}/odd-listed/git" << ODDLISTED
if [[ \$1 == push && " \$* " == *" --delete "*"train/gone"* ]]; then
  : > "${work}/odd-listed/played"
  echo "error: failed to push \${!#}" >&2
  exit 1
fi
if [[ \$1 == ls-remote && \${!#} == 'refs/heads/train/*' ]]; then
  "${real_git}" "\$@" > "${work}/odd-listed/trains"
  sed 's|^[0-9a-f]*\(.refs/heads/train/gone\)|listed-by-name\1|' \\
    "${work}/odd-listed/trains"
  exit 0
fi
exec "${real_git}" "\$@"
ODDLISTED
chmod +x "${work}/odd-listed/git"
odd_listed=$(adds "${swept_at}" odd-listed)
PATH="${work}/odd-listed:${PATH}" rode goes "riding ${odd_listed:0:12}" \
  "a train is made though one a shell would run is listed by a name" \
  make "${odd_listed}"
played odd-listed "a train is made though one a shell would run is listed by a name"
if [[ ${said} != *"merge-train: couldn't delete that spent train."* ||
  ${said} == *"origin listed at"* || ${said} == *"listed-by-na"* ||
  ${said} == *'gone;touch'* ]]; then
  echo "FAIL a spent train a shell would run, listed at what isn't twelve" \
    "hex digits, is said with none of it: ${said}" >&2
  failed=1
fi
git branch -q -D listed-by-name
whole "refs/heads/${odd_train}" "${unread_after}" "and that branch stands"
git push -q origin --delete "refs/heads/${odd_train}"
# Each letter `plain_name` lists is read: a spent train named with
# every one of them is said by name where its delete is refused,
# and one named with any other letter a branch may hold is said by
# no name, where letters are read as bytes and where as UTF-8.
# Until the change after 11 December 2026's eleventh every odd
# name a case fed it held a `;`, and no case read the list.
every="train/letters-abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"
every+="0123456789._-x"
others=(\; \$ \( \) \& \| \< \> \' \" \! \# % + "," "=" @ \{ \} \` $'\303\251')
lettered=("${unread_after}:refs/heads/${every}")
unlettered=("refs/heads/${every}")
for other in "${others[@]}"; do
  lettered+=("${unread_after}:refs/heads/train/letters-0${other}0")
  unlettered+=("refs/heads/train/letters-0${other}0")
done
git push -q origin "${lettered[@]}"
mkdir "${work}/letters"
printf '#!%s\n' "${BASH}" > "${work}/letters/git"
cat >> "${work}/letters/git" << LETTERS
if [[ \$1 == push && " \$* " == *" --delete "*"train/letters-"* ]]; then
  : > "${work}/letters/played"
  echo "error: failed to push \${!#}" >&2
  exit 1
fi
exec "${real_git}" "\$@"
LETTERS
chmod +x "${work}/letters/git"
for read_as in C C.UTF-8; do
  letters_head=$(adds "${swept_at}" "letters-${read_as}")
  LC_ALL=${read_as} PATH="${work}/letters:${PATH}" \
    rode goes "riding ${letters_head:0:12}" \
    "a train is made though trains of every letter stand (${read_as})" \
    make "${letters_head}"
  played letters "a train is made though trains of every letter stand"
  listed="that spent train, which origin listed at ${unread_after:0:12}."
  unnamed=$(grep -c "couldn't delete ${listed}" <<< "${said}" || true)
  if [[ ${said} != *"couldn't delete the spent ${every}."* ]] ||
    ((unnamed != ${#others[@]})) || [[ ${said} == *"train/letters-0"* ]]; then
    echo "FAIL a spent train of every plain letter is said by name, and" \
      "each of ${#others[@]} with one other letter by none, ${unnamed}" \
      "said so (${read_as}): ${said}" >&2
    failed=1
  fi
done
git push -q origin --delete "${unlettered[@]}"
# Two landers race to delete one branch, and the one git refuses has
# lost nothing: where the branch is gone after a delete that failed,
# nothing is said of it. Until the change after 7 December 2026 the
# loser said git's refusal, and that it couldn't delete the train.
# Here git deletes the branch and says another held its lock.
mkdir "${work}/outrun"
printf '#!%s\n' "${BASH}" > "${work}/outrun/git"
cat >> "${work}/outrun/git" << OUTRUN
if [[ \$1 == push && " \$* " == *" --delete "*"train/"* ]]; then
  : > "${work}/outrun/played"
  "${real_git}" "\$@"
  echo "error: cannot lock ref 'refs/heads/\${!#}'" >&2
  exit 1
fi
exec "${real_git}" "\$@"
OUTRUN
chmod +x "${work}/outrun/git"
outrun=$(stand_in "${plain}" outrun-by)
swept_too=$(adds "${swept_at}" swept-too)
PATH="${work}/outrun:${PATH}" rode goes "riding ${swept_too:0:12}" \
  "a train is made while another lander sweeps too" make "${swept_too}"
if [[ ${said} == *"couldn't delete"* || ${said} == *"cannot lock ref"* ]]; then
  echo "FAIL and nothing is said of a train another lander deleted first: ${said}" >&2
  failed=1
fi
played outrun "a train is made while another lander sweeps too"
points "refs/heads/train/${outrun:0:12}" "" "which is gone"
both=$(made)
pass "${both}"
PATH="${work}/outrun:${PATH}" RACE_FIRST=${swept_at} \
  rode goes "main is now ${both:0:12}" \
  "a train lands while another lander sweeps it" land "${both}"
if [[ ${said} == *"couldn't delete"* || ${said} == *"cannot lock ref"* ]]; then
  echo "FAIL and nothing is said of its own branch another deleted first: ${said}" >&2
  failed=1
fi
played outrun "a train lands while another lander sweeps it"
points "refs/heads/train/${both:0:12}" "" "which is gone"
swept_at=${both}
# And git's own refusal of a branch already gone, in no stand-in's
# words for it: here the branch is deleted before git is asked to,
# and how git ended the second asking is kept, and what it said.
# Asked by a branch's whole name alone, git deletes one that isn't
# there and warns of it; asked to delete it only while it stands at
# the tip it was seen at, git refuses.
mkdir "${work}/gone-first"
printf '#!%s\n' "${BASH}" > "${work}/gone-first/git"
cat >> "${work}/gone-first/git" << GONE
if [[ \$1 == push && " \$* " == *" --delete "*"train/"* ]]; then
  "${real_git}" "\$@" > /dev/null 2>&1
  ended=0
  "${real_git}" "\$@" 2> "${work}/gone-first/heard" || ended=\$?
  cat "${work}/gone-first/heard" >&2
  echo "\${ended}" > "${work}/gone-first/played"
  exit "\${ended}"
fi
exec "${real_git}" "\$@"
GONE
chmod +x "${work}/gone-first/git"
gone_first=$(stand_in "${plain}" gone-first)
refused_twice=$(adds "${swept_at}" refused-twice)
PATH="${work}/gone-first:${PATH}" rode goes "riding ${refused_twice:0:12}" \
  "a train is made though git refuses to delete a train already gone" \
  make "${refused_twice}"
ended=$(cat "${work}/gone-first/played" 2> /dev/null) || true
if [[ ${ended:-0} == 0 ]] || ! grep -q -F "stale info" "${work}/gone-first/heard"; then
  echo "FAIL and git itself refuses to delete one gone: it ended ${ended:-unasked}," \
    "saying: $(cat "${work}/gone-first/heard" 2> /dev/null || true)" >&2
  failed=1
fi
played gone-first "a train is made though git refuses to delete a train already gone"
if [[ ${said} == *"couldn't delete"* || ${said} == *"stale info"* ||
  ${said} == *"non-existent ref"* || ${said} == *"remote ref does not exist"* ]]; then
  echo "FAIL and nothing is said of git's own refusal of one gone: ${said}" >&2
  failed=1
fi
whole "refs/heads/train/${gone_first:0:12}" "" "which is gone"
# What git says of a delete that went through is said too, as the
# words of a hook at origin are.
mkdir "${work}/spoken"
printf '#!%s\n' "${BASH}" > "${work}/spoken/git"
cat >> "${work}/spoken/git" << SPOKEN
if [[ \$1 == push && " \$* " == *" --delete "*"train/"* ]]; then
  : > "${work}/spoken/played"
  "${real_git}" "\$@" || exit
  echo "remote: said by a hook at origin" >&2
  exit 0
fi
exec "${real_git}" "\$@"
SPOKEN
chmod +x "${work}/spoken/git"
spoken_of=$(stand_in "${plain}" spoken-of)
spoken=$(adds "${swept_at}" spoken)
PATH="${work}/spoken:${PATH}" rode goes "riding ${spoken:0:12}" \
  "a train is made where origin speaks of a delete that went through" make "${spoken}"
played spoken "a train is made where origin speaks of a delete that went through"
if [[ ${said} != *"remote: said by a hook at origin"* || ${said} == *"couldn't delete"* ]]; then
  echo "FAIL and what git said of a delete that went through is said: ${said}" >&2
  failed=1
fi
whole "refs/heads/train/${spoken_of:0:12}" "" "which is gone"
# Nor is that said where the tip is, which is the last line there.
stand_in "${plain}" spoken-too > /dev/null
told=$(PATH="${work}/spoken:${PATH}" bash "${train}" make "${spoken}" 2> /dev/null) || true
played spoken "a train is made again where origin speaks of a delete"
if [[ ${told} == *"said by a hook"* ]]; then
  echo "FAIL and it isn't said where the train's tip is: ${told}" >&2
  failed=1
fi
# Git lists every ref whose name ends as a train's branch does. A tag
# named so, at a commit main has moved past, is no train to sweep.
# Nor is git asked to delete it: here each delete asked is written
# down.
mkdir "${work}/deletes"
printf '#!%s\n' "${BASH}" > "${work}/deletes/git"
cat >> "${work}/deletes/git" << DELETES
if [[ \$1 == push && " \$* " == *" --delete "* ]]; then
  echo "\$*" >> "${work}/deletes/asked"
fi
exec "${real_git}" "\$@"
DELETES
chmod +x "${work}/deletes/git"
git push -q origin "${plain}:refs/tags/refs/heads/train/look-alike"
looked=$(adds "${swept_at}" looked)
PATH="${work}/deletes:${PATH}" rode goes "riding ${looked:0:12}" \
  "a train is made beside a tag whose name ends as a train's branch does" make "${looked}"
whole refs/tags/refs/heads/train/look-alike "${plain}" \
  "and the tag is no train to sweep"
if grep -q -F look-alike "${work}/deletes/asked" 2> /dev/null; then
  echo "FAIL nor is git asked to delete it: $(< "${work}/deletes/asked")" >&2
  failed=1
fi
git push -q origin --delete refs/tags/refs/heads/train/look-alike 2> /dev/null || true
# Nor is such a tag a train this checkout pushed: where the branch is
# gone and a tag of that ending is at its tip, the train is pushed
# again. The tag is named as no train is, since git takes a push to
# a branch's whole name for one to a tag that ends as it.
tagged=$(made)
git push -q origin --delete "refs/heads/train/${tagged:0:12}"
git push -q origin "${tagged}:refs/tags/refs/heads/train/kept-by-a-tag"
rode goes "riding ${looked:0:12}" \
  "a train whose branch is gone is made again beside a tag at its tip" \
  make "${looked}"
again_pushed=$(made)
whole "refs/heads/train/${again_pushed:0:12}" "${again_pushed}" \
  "and it is pushed as a branch again"
git push -q origin --delete refs/tags/refs/heads/train/kept-by-a-tag
# A tag of a train's short name makes a delete by that name unclear to
# git, which refuses it: the branch is deleted by its whole name, and
# the tag stands.
short_named=$(adds "${swept_at}" short-named)
rode goes "riding ${short_named:0:12}" "a train is made to land beside a tag" \
  make "${short_named}"
beside=$(made)
pass "${beside}"
git push -q origin "${plain}:refs/tags/train/${beside:0:12}"
RACE_FIRST=${swept_at} rode goes "main is now ${beside:0:12}" \
  "a train lands beside a tag of its branch's short name" land "${beside}"
if [[ ${said} == *"couldn't delete"* ]]; then
  echo "FAIL and its branch is deleted all the same: ${said}" >&2
  failed=1
fi
whole "refs/heads/train/${beside:0:12}" "" "and its branch is gone"
whole "refs/tags/train/${beside:0:12}" "${plain}" "and the tag stands"
git push -q origin --delete "refs/tags/train/${beside:0:12}"
swept_at=${beside}
# And a branch another deleted first is gone though a tag whose name
# ends as the branch's did is read back with it. Git refuses a push
# that deletes the branch beside such a tag as unclear, so here the
# other's delete is made in origin itself.
mkdir "${work}/outrun-beside"
printf '#!%s\n' "${BASH}" > "${work}/outrun-beside/git"
cat >> "${work}/outrun-beside/git" << BESIDE
if [[ \$1 == push && " \$* " == *" --delete "*"train/"* ]]; then
  : > "${work}/outrun-beside/played"
  last=\${!#}
  "${real_git}" --git-dir="${work}/origin.git" \\
    update-ref -d "refs/heads/train/\${last##*train/}"
  echo "error: cannot lock ref '\${last}'" >&2
  exit 1
fi
exec "${real_git}" "\$@"
BESIDE
chmod +x "${work}/outrun-beside/git"
exact=$(adds "${swept_at}" exact)
rode goes "riding ${exact:0:12}" "a train is made to land beside another tag" \
  make "${exact}"
read_back=$(made)
pass "${read_back}"
git push -q origin "${read_back}:refs/tags/refs/heads/train/${read_back:0:12}"
PATH="${work}/outrun-beside:${PATH}" RACE_FIRST=${swept_at} \
  rode goes "main is now ${read_back:0:12}" \
  "a train lands, another deleting its branch first, beside a tag ending as it" \
  land "${read_back}"
played outrun-beside "a train lands, another deleting its branch first, beside a tag"
if [[ ${said} == *"couldn't delete"* || ${said} == *"cannot lock ref"* ]]; then
  echo "FAIL and the tag read back isn't taken for the branch: ${said}" >&2
  failed=1
fi
whole "refs/heads/train/${read_back:0:12}" "" "which is gone"
git push -q origin --delete "refs/tags/refs/heads/train/${read_back:0:12}"
swept_at=${read_back}
# Nor does such a tag go in the branch's stead where another deleted
# the branch first and git itself is then asked: the delete is of
# the branch at the train's tip, and the tag is at another commit.
mkdir "${work}/outrun-to-a-tag"
printf '#!%s\n' "${BASH}" > "${work}/outrun-to-a-tag/git"
cat >> "${work}/outrun-to-a-tag/git" << STEAD
if [[ \$1 == push && " \$* " == *" --delete "*"train/"* ]]; then
  : > "${work}/outrun-to-a-tag/played"
  last=\${!#}
  "${real_git}" --git-dir="${work}/origin.git" \\
    update-ref -d "refs/heads/train/\${last##*train/}"
fi
exec "${real_git}" "\$@"
STEAD
chmod +x "${work}/outrun-to-a-tag/git"
in_stead=$(adds "${swept_at}" in-stead)
rode goes "riding ${in_stead:0:12}" "a train is made to land where a tag could go for it" \
  make "${in_stead}"
stead=$(made)
pass "${stead}"
git push -q origin "${plain}:refs/tags/refs/heads/train/${stead:0:12}"
PATH="${work}/outrun-to-a-tag:${PATH}" RACE_FIRST=${swept_at} \
  rode goes "main is now ${stead:0:12}" \
  "a train lands, another deleting its branch first, a tag ending as it left alone" \
  land "${stead}"
played outrun-to-a-tag "a train lands, another deleting its branch first, a tag left"
if [[ ${said} == *"couldn't delete"* || ${said} == *"stale info"* ]]; then
  echo "FAIL and nothing is said of a branch another deleted first: ${said}" >&2
  failed=1
fi
whole "refs/heads/train/${stead:0:12}" "" "which is gone"
whole "refs/tags/refs/heads/train/${stead:0:12}" "${plain}" \
  "and the tag isn't deleted in its stead"
git push -q origin --delete "refs/tags/refs/heads/train/${stead:0:12}" 2> /dev/null || true
swept_at=${stead}
# Beside such a tag git itself, in no stand-in's words, refuses to
# delete the branch as unclear: its words are said, and that the
# train couldn't be deleted, and the branch stands.
unclear=$(adds "${swept_at}" unclear)
rode goes "riding ${unclear:0:12}" "a train is made to land beside a tag ending as it" \
  make "${unclear}"
beside_one=$(made)
pass "${beside_one}"
git push -q origin "${plain}:refs/tags/refs/heads/train/${beside_one:0:12}"
RACE_FIRST=${swept_at} rode goes "main is now ${beside_one:0:12}" \
  "a train lands beside a tag whose name ends as its branch's does" land "${beside_one}"
words="couldn't delete train/${beside_one:0:12}; it's spent."
if [[ ${said} != *"matches more than one"*"${words}"* ]]; then
  echo "FAIL and git's words are said, and that it couldn't be deleted: ${said}" >&2
  failed=1
fi
whole "refs/heads/train/${beside_one:0:12}" "${beside_one}" "and its branch stands"
whole "refs/tags/refs/heads/train/${beside_one:0:12}" "${plain}" "as the tag does"
git push -q origin --delete "refs/tags/refs/heads/train/${beside_one:0:12}"
git push -q origin --delete "refs/heads/train/${beside_one:0:12}"
swept_at=${beside_one}

# Main carrying the gate itself, as mycelium's does, with no stand-in
# around it: the train reads it off a pipe, and an end the gate didn't
# choose is said as no verdict there too, where the cases above ran
# the gate as a file under a stand-in.
git checkout -q -b carried "${swept_at}"
cp "${gate}" scripts/merge-gate.sh
git add scripts/merge-gate.sh
git commit -q -m "the gate itself"
carried=$(git rev-parse HEAD)
git push -q origin HEAD:main
piped=$(adds "${carried}" piped)
rode goes "riding ${piped:0:12}" "a train is made on a main that carries the gate itself" \
  make "${piped}"
off_a_pipe=$(made)
pass "${off_a_pipe}"
PATH="${work}/listless:${PATH}" rode refuses \
  "the gate ended 4 without judging ${off_a_pipe:0:12}" \
  "a tip git ended 1 for under the gate read off a pipe is said as not judged" \
  land "${off_a_pipe}"
if [[ ${said} != *"the tree can't be listed"*"so it judged nothing"* ]]; then
  echo "FAIL and git's words stand above the gate's, and those above the" \
    "train's: ${said}" >&2
  failed=1
fi
points refs/heads/main "${carried}" "and nothing lands"
rode goes "main is now ${off_a_pipe:0:12}" \
  "and it lands once git answers, on the yes the gate says off the pipe" land "${off_a_pipe}"
if [[ ${said} != *"merge-gate: ${off_a_pipe:0:12} holds main"* ]]; then
  echo "FAIL and the gate's yes of the tip is said as it lands: ${said}" >&2
  failed=1
fi

# The yes is the line the gate says of the tip, not that it ended
# well: a copy of main's gate that is empty, or cut short above its
# first command, ends well having judged nothing, and until the change
# after 7 December 2026 the train landed on that.
git checkout -q -b voided "${off_a_pipe}"
: > scripts/merge-gate.sh
git add scripts/merge-gate.sh
git commit -q -m "no gate at all"
voided=$(git rev-parse HEAD)
git push -q origin HEAD:main
silent=$(adds "${voided}" silent)
rode goes "riding ${silent:0:12}" "a train is made on a main whose gate is empty" \
  make "${silent}"
unsaid=$(made)
pass "${unsaid}"
rode refuses "the gate ended well without its yes of ${unsaid:0:12}" \
  "a tip an empty gate ended well over doesn't land" land "${unsaid}"
if [[ ${said} != *"land ${unsaid} again"* ]]; then
  echo "FAIL and it is told to land the tip again: ${said}" >&2
  failed=1
fi
points refs/heads/main "${voided}" "and nothing lands"
# Nor is a yes said of another commit a yes of the tip. Made on main
# as it is, which is where the empty gate left it.
git fetch -q origin main
git checkout -q -b misnamed FETCH_HEAD
printf '%s\n' '#!/usr/bin/env bash' \
  'echo "merge-gate: 000000000000 holds main and every check a merge waits for passed there."' \
  > scripts/merge-gate.sh
git add scripts/merge-gate.sh
git commit -q -m "a gate that says yes of another commit"
misnamed=$(git rev-parse HEAD)
git push -q origin HEAD:main
other=$(adds "${misnamed}" other-tip)
rode goes "riding ${other:0:12}" "a train is made on a main whose gate names another commit" \
  make "${other}"
unnamed=$(made)
pass "${unnamed}"
rode refuses "the gate ended well without its yes of ${unnamed:0:12}" \
  "a tip the gate said yes of another commit over doesn't land" land "${unnamed}"
points refs/heads/main "${misnamed}" "and nothing lands"

# A checkout set to ask the remote what the two hold in common before
# it pushes, as a seat's is on a room it reached by a carry, pushes
# its train, lands it and deletes its branch with nothing asked: a
# remote that doesn't speak that asking answers it 404. Git's own
# record of what it ran says whether it asked. Main carries the gate
# again first, the one above having said yes of another commit.
git checkout -q -b regated "${misnamed}"
cp "${gate}" scripts/merge-gate.sh
git add scripts/merge-gate.sh
git commit -q -m "the gate again"
regated=$(git rev-parse HEAD)
git push -q origin HEAD:main
asker=$(adds "${regated}" asker)
git config push.negotiate true
GIT_TRACE="${work}/ran" rode goes "riding ${asker:0:12}" \
  "a checkout set to ask before a push makes its train" make "${asker}"
asking=$(made)
pass "${asking}"
GIT_TRACE="${work}/ran" rode goes "main is now ${asking:0:12}" \
  "a checkout set to ask before a push lands its train" land "${asking}"
git config --unset push.negotiate
points refs/heads/main "${asking}" "main moves to its tip"
points "refs/heads/train/${asking:0:12}" "" "and its branch goes"
# The record holds the train's own pushes, or it would say nothing of
# them: its tip's, main's, and the delete of its branch.
for pushed_as in "refs/heads/train/${asking:0:12}\$" "${asking}:refs/heads/main\$" \
  "--delete refs/heads/train/${asking:0:12}\$"; do
  if ! grep -q "built-in: git push .*${pushed_as}" "${work}/ran"; then
    echo "FAIL git's own record of making and landing a train holds its" \
      "push of ${pushed_as}" >&2
    failed=1
  fi
done
askings=$(grep -c 'negotiate-only' "${work}/ran" || true)
if ((askings != 0)); then
  echo "FAIL a train's pushes ask the remote nothing first, whatever the" \
    "checkout is set to: ${askings} askings" >&2
  failed=1
fi

# Two landings at once from trees of one checkout share the folder a
# tip is laid in, so one would have cargo read what the other laid.
# A landing waits for one whose process lives, saying so, and asks
# cargo only once that one has let go. This shell holds the folder
# here and lets go only once the landing is heard to wait, and two
# seconds after that, so no clock decides the case: a landing slow to
# reach the folder is waited for, and one that said it waited and
# then took the folder from this living shell has taken it by then,
# which what this shell lets go of says.
#
# This shell names itself as a landing does where it holds the
# folder: by its number and, where there is a /proc, by when it
# began.
mine=$$
if [[ -r /proc/$$/stat ]]; then
  read -r its_line < "/proc/$$/stat"
  read -r -a its_words <<< "${its_line##*) }"
  mine="$$.${its_words[19]}"
fi
# A train of one head, a file named `$1`, off main as it stands,
# passed, with main moved on under it, so that it lands only made
# again: `under` is its tip, and `why` says what it is made for.
under=""
moved_under() {
  local at head why=$2
  at=$(git ls-remote origin refs/heads/main | cut -f 1)
  head=$(adds "${at}" "$1")
  rode goes "riding ${head:0:12}" "a train is made that ${why}" make "${head}"
  under=$(made)
  pass "${under}"
  moves "${at}" > /dev/null
}
# What a landing says goes to ${work}/heard where a case acts on its
# words as it runs: `heard_anew` empties that, `hears` waits until
# the landing has said `$1`, or has ended, or a minute has gone, and
# `lands_heard` lands tip `$1` so, waiting a minute at most for a
# holder, with how it ended in `landing` and its words in `said`.
# Until the change after 10 December 2026's fourth a landing that
# neither waited nor ended held this file's every case after it.
heard_anew() {
  : > "${work}/heard"
  rm -f "${work}/landed"
}
hears() {
  local tries=0
  until grep -q -F -e "$1" "${work}/heard" || [[ -e ${work}/landed ]] || ((tries >= 600)); do
    sleep 0.1
    tries=$((tries + 1))
  done
}
landing=0
lands_heard() {
  landing=0
  MERGE_TRAIN_WAITS=60 bash "${train}" land "$1" > "${work}/heard" 2>&1 || landing=$?
  : > "${work}/landed"
  wait
  said=$(< "${work}/heard")
}
moved_under beside "waits its turn to be checked"
ln -s "${mine}" "${laid}/held"
heard_anew
(
  hears 'this one waits for it'
  sleep 2
  readlink "${laid}/held" > "${work}/let-go-of" 2> /dev/null || : > "${work}/let-go-of"
  rm -f "${laid}/held"
) &
lands_heard "${under}"
if ((landing != 0)) || [[ ${said} != *"is type-checking its tip: this one waits for it"* ]]; then
  echo "FAIL a landing waits for another that is type-checking in its" \
    "checkout: it ended ${landing}, saying: ${said}" >&2
  failed=1
fi
let_go_of=$(< "${work}/let-go-of")
if [[ ${let_go_of} != "${mine}" ]]; then
  echo "FAIL a landing that waits leaves the folder to the living process" \
    "that holds it, ${mine}, until that one lets go: it let go of ${let_go_of:-none}" >&2
  failed=1
fi
holder=$(< "${work}/held-by")
if [[ -z ${holder} || ${holder} == "${mine}" || ${said} != *"which type-checked its every target"* ]]; then
  echo "FAIL a landing asks cargo only once the other has let go, and" \
    "lands: held by ${holder:-none} as cargo was asked, it said: ${said}" >&2
  failed=1
fi
# What it had said as cargo was asked, not only by its end.
said_first=$(< "${work}/heard-as-asked")
if [[ ${said_first} != *"is type-checked before it lands, and cargo says nothing until it ends"* ]]; then
  echo "FAIL a landing has said that it type-checks by the time cargo is" \
    "asked: it had said: ${said_first}" >&2
  failed=1
fi
# It holds the folder under its number and, where there is a /proc,
# when it began.
if [[ -r /proc/$$/stat && ! ${holder} =~ ^[0-9]+\.[0-9]+$ ]]; then
  echo "FAIL a landing holds the folder under its number and when it" \
    "began: held by ${holder:-none} as cargo was asked" >&2
  failed=1
fi
unheld "a landing that waited its turn"
if [[ -e ${work}/ps-asked ]]; then
  echo "FAIL a landing asks the shell and /proc whether a holder lives," \
    "never a ps that a room may not have: ps was asked" >&2
  failed=1
fi

# A landing may be asked from any folder of the checkout: the tip is
# laid whole, from the checkout's top, and cargo is asked over what
# a landing asked from the top lays. Until the change after 11
# December 2026 git laid the folder the landing was asked from
# alone, which holds no flake to name a shell by.
moved_under from-below "is asked from a folder below the checkout's top"
before=$(checked)
landing=0
said=$(cd src && bash "${train}" land "${under}" 2>&1) || landing=$?
over=""
[[ ! -e ${work}/checked ]] || over=$(tail -n 1 "${work}/checked")
over=" ${over##* over }"
asked=$(checked)
if ((landing != 0)) || [[ ${asked} == "${before}" || ${over} != *" nix "* || ${over} != *" src "* ||
  ${said} != *"which type-checked its every target"* ]]; then
  echo "FAIL a landing asked from a folder below the checkout's top lays" \
    "the whole tip and lands as one asked from the top does: it ended" \
    "${landing}, cargo asked $((asked - before)) times over${over}and it said: ${said}" >&2
  failed=1
fi

# The landing waited for has likely moved main. One that waited reads
# main once more before cargo is asked, and where main moved lays its
# heads again first: until the change after 10 December 2026's fourth
# cargo was asked of the tip main had moved under, which could no
# longer land, and then of the next.
moved_under overtaken "main moves under again as it waits its turn"
ln -s "${mine}" "${laid}/held"
heard_anew
before=$(checked)
(
  hears 'this one waits for it'
  at=$(git ls-remote origin refs/heads/main | cut -f 1)
  moves "${at}" > /dev/null
  rm -f "${laid}/held"
) &
lands_heard "${under}"
asked=$(checked)
if ((landing != 0)) || [[ ${said} != *"main moved again under"* ||
  ${said} != *"which type-checked its every target"* ]]; then
  echo "FAIL a landing main moved under as it waited its turn lays its" \
    "heads again and lands: it ended ${landing}, saying: ${said}" >&2
  failed=1
fi
if ((asked != before + 1)); then
  echo "FAIL and cargo is asked once, of the tip that holds main as it is," \
    "never of the one main moved under: it was asked $((asked - before)) times" >&2
  failed=1
fi
unheld "a landing main moved under as it waited"

# A folder that can't be held, one a landing left as it took it over,
# and a tip that can't be laid each end the landing with nothing
# landed and the folder held by none it wasn't held by before; and a
# wait ends once it has lasted as long as the landing was told, the
# folder still its holder's: until the change after 10 December
# 2026's fourth a landing took away whoever's hold stood there as it
# ended, and waited with no end.
moved_under unheld-yet "is turned away, and lands once it may"
stays=$(git ls-remote origin refs/heads/main | cut -f 1)
: > "${laid}/held"
MERGE_TRAIN_WAITS=5 rode refuses "can't be made, so no tip made again can be type-checked here and nothing landed" \
  "a landing whose check's folder can't be held lands nothing" land "${under}"
rm -f "${laid}/held"
sleep 0 &
gone=$!
wait "${gone}"
ln -s "${gone}" "${laid}/held"
ln -s "${gone}" "${laid}/held.breaking"
MERGE_TRAIN_WAITS=5 rode refuses "left ${laid}/held.breaking, so nothing landed: remove it and land again" \
  "a landing that finds the folder left half taken over lands nothing" land "${under}"
rm -f "${laid}/held" "${laid}/held.breaking"
mkdir "${work}/no-tar"
printf '#!%s\nexit 1\n' "${BASH}" > "${work}/no-tar/tar"
chmod +x "${work}/no-tar/tar"
MERGE_TRAIN_WAITS=5 PATH="${work}/no-tar:${PATH}" rode refuses \
  "couldn't be laid in ${laid}/tree to be type-checked, so nothing landed" \
  "a landing whose tip can't be laid lands nothing" land "${under}"
unheld "a landing that ended before cargo was asked"
ln -s "${mine}" "${laid}/held"
before=$(checked)
MERGE_TRAIN_WAITS=2 rode refuses \
  "of them for process $$, which ${laid}/held names, so nothing landed" \
  "a landing that waited as long as it was told lands nothing" land "${under}"
holder=$(readlink "${laid}/held" 2> /dev/null) || holder=""
asked=$(checked)
if [[ ${holder} != "${mine}" || ${asked} != "${before}" ]]; then
  echo "FAIL and it leaves the folder to the living process that holds it," \
    "${mine}, with cargo unasked: held by ${holder:-none}, asked" \
    "$((asked - before)) times" >&2
  failed=1
fi
rm -f "${laid}/held"
# A hand that keeps a build there holds the folder under its shell's
# number alone, as the README has it, and so does a landing where
# there is no /proc: a living number that says no beginning is
# waited for as well.
ln -s "$$" "${laid}/held"
MERGE_TRAIN_WAITS=2 rode refuses \
  "of them for process $$, which ${laid}/held names, so nothing landed" \
  "a landing waits for a living holder named by its number alone" land "${under}"
holder=$(readlink "${laid}/held" 2> /dev/null) || holder=""
if [[ ${holder} != "$$" ]]; then
  echo "FAIL and it leaves the folder to that holder, $$: held by ${holder:-none}" >&2
  failed=1
fi
rm -f "${laid}/held"
points refs/heads/main "${stays}" "and main stays where it was through each of the five"
# A number that is no process's, as 0 is, which the shell answers for
# as its own group, holds nothing: until that change a landing waited
# for it with no end.
ln -s 0 "${laid}/held"
MERGE_TRAIN_WAITS=5 rode goes "which type-checked its every target" \
  "a landing takes over a folder held under a number no process has, 0" land "${under}"
unheld "a landing that took over from a number no process has"

# A number is given again once its process is gone: a holder named by
# this living shell's number and another beginning is gone, and the
# folder is taken over. Until that change the number alone was asked,
# and a landing waited for whichever process had it by then.
moved_under renumbered "finds its folder held under a number given again"
if [[ -r /proc/$$/stat ]]; then
  ln -s "$$.1" "${laid}/held"
  MERGE_TRAIN_WAITS=5 rode goes "which type-checked its every target" \
    "a landing takes over from a holder gone whose number a living process has" land "${under}"
  holder=$(< "${work}/held-by")
  if [[ -z ${holder} || ${holder} == "$$.1" ]]; then
    echo "FAIL and holds the folder itself as cargo is asked: held by ${holder:-none}" >&2
    failed=1
  fi
  unheld "a landing that took over from a number given again"
fi

# A process that has ended, and that the one which began it hasn't
# yet asked after, keeps its number and its beginning in /proc and
# holds nothing: the folder is taken over from it as from one gone.
# Here it is the child a shell leaves to a `sleep`, which asks after
# none. Where there is no /proc there is no such holder to name.
if [[ -r /proc/$$/stat ]]; then
  moved_under ended-unasked "finds its folder held by a process that has ended"
  rm -f "${work}/ended"
  bash -c 'true & echo "$!" > "$1"; exec sleep 60' _ "${work}/ended" &
  keeps=$!
  ended=""
  its_words=()
  tries=0
  until [[ ${its_words[0]:-} == Z ]] || ((tries >= 100)); do
    sleep 0.1
    tries=$((tries + 1))
    [[ -s ${work}/ended ]] || continue
    ended=$(< "${work}/ended")
    read -r its_line < "/proc/${ended}/stat" || continue
    read -r -a its_words <<< "${its_line##*) }"
  done
  ln -s "${ended}.${its_words[19]:-}" "${laid}/held"
  MERGE_TRAIN_WAITS=5 rode goes "which type-checked its every target" \
    "a landing takes over from a holder that has ended, ${ended}, ${its_words[0]:-unread} in /proc" \
    land "${under}"
  kill "${keeps}" 2> /dev/null || true
  wait "${keeps}" 2> /dev/null || true
  unheld "a landing that took over from a process that has ended"
fi

# A holder gone whose folder a living landing is taking over is that
# landing's to take: this one waits for it, saying so once, where
# until that change it went round with no rest and no word. Here the
# one taking over is this shell, which leaves off once it is heard to
# be waited for.
moved_under half-taken "waits for one that is taking the folder over"
sleep 0 &
gone=$!
wait "${gone}"
ln -s "${gone}" "${laid}/held"
ln -s "${mine}" "${laid}/held.breaking"
heard_anew
(
  hears 'this one waits for it'
  sleep 1
  readlink "${laid}/held.breaking" > "${work}/let-go-of" 2> /dev/null || : > "${work}/let-go-of"
  rm -f "${laid}/held.breaking"
) &
lands_heard "${under}"
let_go_of=$(< "${work}/let-go-of")
times=$(grep -c 'this one waits for it' "${work}/heard" || true)
if ((landing != 0)) || [[ ${let_go_of} != "${mine}" || ${times} != 1 ||
  ${said} != *"is taking the folder its tip is checked in: this one waits for it"* ||
  ${said} != *"which type-checked its every target"* ]]; then
  echo "FAIL a landing waits, saying so once, for a living one that is" \
    "taking the folder over, ${mine}, and lands after it: it ended ${landing}," \
    "left off for ${let_go_of:-none}, said it waits ${times} times, and said: ${said}" >&2
  failed=1
fi
unheld "a landing that waited for one taking the folder over"

# A landing lets go of its own hold alone: where another took the
# folder as it checked, having taken it for gone, the folder is that
# one's still once this has landed. The stand-in cargo gives the
# folder to this shell here, as such a landing would take it.
moved_under retaken "keeps to its own hold"
echo "${mine}" > "${work}/retake"
MERGE_TRAIN_WAITS=5 rode goes "which type-checked its every target" \
  "a landing whose folder another took as it checked lands all the same" land "${under}"
rm -f "${work}/retake"
holder=$(readlink "${laid}/held" 2> /dev/null) || holder=""
if [[ ${holder} != "${mine}" ]]; then
  echo "FAIL and lets go of its own hold alone, never of the one that took" \
    "the folder from it, ${mine}: held by ${holder:-none} once it landed" >&2
  failed=1
fi
rm -f "${laid}/held"

# A landing that can't read a holder's line in /proc knows nothing
# of when that holder began, and asks after it as after a number
# alone: until the change after 10 December 2026's fifth it took a
# living holder named with its beginning for gone, and checked in
# the folder beside it. Here the landing is this script reading a
# /proc with no process in it, as one in a fence with none does,
# and the holder this living shell; one that is gone is taken over
# from all the same.
moved_under unread "finds its folder held by one whose beginning it can't read"
mkdir "${work}/no-proc"
sed "s|/proc/|${work}/no-proc/|g" "${train}" > "${work}/train-reads-no-proc"
reads_proc=${train}
train=${work}/train-reads-no-proc
ln -s "$$.1" "${laid}/held"
before=$(checked)
MERGE_TRAIN_WAITS=2 rode refuses \
  "of them for process $$, which ${laid}/held names, so nothing landed" \
  "a landing waits for a living holder whose beginning it can't read" land "${under}"
holder=$(readlink "${laid}/held" 2> /dev/null) || holder=""
asked=$(checked)
if [[ ${holder} != "$$.1" || ${asked} != "${before}" ]]; then
  echo "FAIL and it leaves the folder to that holder, $$.1, with cargo" \
    "unasked: held by ${holder:-none}, asked $((asked - before)) times" >&2
  failed=1
fi
rm -f "${laid}/held"
sleep 0 &
gone=$!
wait "${gone}"
ln -s "${gone}.1" "${laid}/held"
MERGE_TRAIN_WAITS=5 rode goes "which type-checked its every target" \
  "a landing takes over from a holder gone whose beginning it can't read" land "${under}"
train=${reads_proc}
unheld "a landing that took over from a holder gone it couldn't read of"
rm -f "${laid}/held"

# Where holders took turns, the bound's words count for the last of
# them only what was waited for it: until that change they said the
# last had held the folder for the whole wait. Here this shell holds
# the folder as a landing does and then, in one step, under its
# number alone, as another holder would; where there is no /proc the
# two are one name and nothing took a turn.
if [[ ${mine} != "$$" ]]; then
  moved_under turns "waits for holders that take turns"
  ln -s "${mine}" "${laid}/held"
  heard_anew
  (
    hears 'this one waits for it'
    sleep 2
    ln -s "$$" "${laid}/held.next"
    mv -f "${laid}/held.next" "${laid}/held"
  ) &
  landing=0
  MERGE_TRAIN_WAITS=8 bash "${train}" land "${under}" > "${work}/heard" 2>&1 || landing=$?
  : > "${work}/landed"
  wait
  said=$(< "${work}/heard")
  counted="waited ([0-9]+) seconds for .* last ([0-9]+) of them for process $$,"
  whole=0
  for_last=0
  if [[ ${said} =~ ${counted} ]]; then
    whole=${BASH_REMATCH[1]}
    for_last=${BASH_REMATCH[2]}
  fi
  holder=$(readlink "${laid}/held" 2> /dev/null) || holder=""
  if ((landing == 0 || whole < 8 || for_last < 1 || for_last >= whole)) ||
    [[ ${holder} != "$$" ]]; then
    echo "FAIL a landing that waited for holders in turn says how long it" \
      "waited for the last, some and less than the whole: it ended ${landing}, held" \
      "by ${holder:-none}, counted ${for_last} of ${whole}, and said: ${said}" >&2
    failed=1
  fi
  rm -f "${laid}/held"
fi

# A folder that can't be taken over from a holder that is gone, as
# one whose `held.breaking` is a file and no link, is tried again
# each second, said once, and ends the landing once that has lasted
# as long as it was told, the folder as it was and cargo unasked:
# until that change a landing went round it with no rest, no word
# and no end, which a minute's bound here turns into a failure. Its
# rests are counted by a `sleep` that says it was asked. And a wait
# that ends on a living one taking the folder over names that one's
# link, `held.breaking`, as the one to remove, where until that
# change it named `held`.
moved_under untaken "finds a folder it can't take over"
sleep 0 &
gone=$!
wait "${gone}"
ln -s "${gone}" "${laid}/held"
ln -s "${mine}" "${laid}/held.breaking"
names_taker="for process $$, which ${laid}/held.breaking names, so nothing landed. Where that"
names_taker+=" process is no landing, end it or remove ${laid}/held.breaking; then land again"
MERGE_TRAIN_WAITS=2 rode refuses "${names_taker}" \
  "a landing that waited as long as it was told for one taking the folder over lands nothing" \
  land "${under}"
holder=$(readlink "${laid}/held" 2> /dev/null) || holder=""
taker=$(readlink "${laid}/held.breaking" 2> /dev/null) || taker=""
if [[ ${holder} != "${gone}" || ${taker} != "${mine}" ]]; then
  echo "FAIL and it leaves the folder as it was, held under ${gone} and" \
    "being taken by ${mine}: held under ${holder:-none}, taken by ${taker:-none}" >&2
  failed=1
fi
rm -f "${laid}/held.breaking"
: > "${laid}/held.breaking"
mkdir "${work}/rests"
rests_by=$(command -v sleep)
printf '#!%s\necho "$*" >> "%s"\nexec "%s" "$@"\n' "${BASH}" "${work}/rests/taken" \
  "${rests_by}" > "${work}/rests/sleep"
chmod +x "${work}/rests/sleep"
before=$(checked)
landing=0
said=$(MERGE_TRAIN_WAITS=4 PATH="${work}/rests:${PATH}" timeout 60 bash "${train}" \
  land "${under}" 2>&1) || landing=$?
times=$(grep -c "can't take the folder over" <<< "${said}" || true)
rests=0
[[ ! -e ${work}/rests/taken ]] || rests=$(grep -cx 1 "${work}/rests/taken" || true)
holder=$(readlink "${laid}/held" 2> /dev/null) || holder=""
asked=$(checked)
if ((rests < 2)); then
  echo "FAIL a landing that can't take a folder over rests a second" \
    "between its tries: it rested a second ${rests} times in four" >&2
  failed=1
fi
if ((landing != 1)) || [[ ${times} != 1 || ${holder} != "${gone}" ||
  ! -f ${laid}/held.breaking || ${asked} != "${before}" ||
  ${said} != *"of them to take it over from a landing that is gone, so nothing landed"* ]]; then
  echo "FAIL a landing that can't take a folder over from a holder that" \
    "is gone says so once and ends as long after as it was told, the" \
    "folder as it was: it ended ${landing}, said so ${times} times, held by" \
    "${holder:-none}, cargo asked $((asked - before)) times, and said: ${said}" >&2
  failed=1
fi

# So does one whose taking over is made and yet leaves the folder
# held, as where the folder lets a link be made and none removed:
# the first such taking is free, as a taking over is, and each
# after it rests. An `rm` that leaves `held` and ends 1, as `rm`
# does of what it can't remove, stands in for such a folder.
rm -f "${laid}/held.breaking" "${work}/rests/taken"
mkdir "${work}/keeps"
keeps_by=$(command -v rm)
printf '#!%s\ncase " $* " in *" %s "*) exit 1 ;; esac\nexec "%s" "$@"\n' \
  "${BASH}" "${laid}/held" "${keeps_by}" > "${work}/keeps/rm"
chmod +x "${work}/keeps/rm"
before=$(checked)
landing=0
said=$(MERGE_TRAIN_WAITS=4 PATH="${work}/keeps:${work}/rests:${PATH}" timeout 60 \
  bash "${train}" land "${under}" 2>&1) || landing=$?
times=$(grep -c "can't take the folder over" <<< "${said}" || true)
rests=0
[[ ! -e ${work}/rests/taken ]] || rests=$(grep -cx 1 "${work}/rests/taken" || true)
holder=$(readlink "${laid}/held" 2> /dev/null) || holder=""
asked=$(checked)
if ((landing != 1 || rests < 2)) || [[ ${times} != 1 || ${holder} != "${gone}" ||
  -e ${laid}/held.breaking || ${asked} != "${before}" ||
  ${said} != *"of them to take it over from a landing that is gone, so nothing landed"* ]]; then
  echo "FAIL a landing whose taking over leaves the folder held rests" \
    "between its tries, says so once and ends as long after as it was" \
    "told: it ended ${landing}, rested ${rests} times, said so ${times}" \
    "times, held by ${holder:-none}, cargo asked $((asked - before)) times," \
    "and said: ${said}" >&2
  failed=1
fi
rm -f "${laid}/held" "${laid}/held.breaking"

# Where it waited for a living holder first, the bound's words count
# for the taking over only what was tried of it, less than the
# whole. Here this shell holds the folder and then, in one step, a
# holder that is gone does, beside a `held.breaking` that is a file.
ln -s "${mine}" "${laid}/held"
heard_anew
(
  hears 'this one waits for it'
  sleep 2
  : > "${laid}/held.breaking"
  ln -s "${gone}" "${laid}/held.next"
  mv -f "${laid}/held.next" "${laid}/held"
) &
landing=0
MERGE_TRAIN_WAITS=8 timeout 60 bash "${train}" land "${under}" > "${work}/heard" 2>&1 || landing=$?
: > "${work}/landed"
wait
said=$(< "${work}/heard")
counted="waited ([0-9]+) seconds for .* last ([0-9]+) of them to take it over"
whole=0
for_last=0
if [[ ${said} =~ ${counted} ]]; then
  whole=${BASH_REMATCH[1]}
  for_last=${BASH_REMATCH[2]}
fi
if ((landing != 1 || whole < 8 || for_last < 1 || for_last >= whole)); then
  echo "FAIL a landing that waited for a living holder and then couldn't" \
    "take the folder over says how long it tried that, less than the" \
    "whole: it ended ${landing}, counted ${for_last} of ${whole}, and said:" \
    "${said}" >&2
  failed=1
fi
rm -f "${laid}/held" "${laid}/held.breaking"
# None of the landings since the first that waited asked a `ps`
# either: the ways a holder is asked after since then are the
# shell's and /proc's alone.
if [[ -e ${work}/ps-asked ]]; then
  echo "FAIL no landing that waits, takes over or can't asks a ps: ps was asked" >&2
  failed=1
fi

# A tip made again is laid afresh, and a file that is byte for byte
# what the tree laid last held in its place keeps the date it had
# there, so cargo checks again only what the merges under the tip
# changed and what leans on that: until the change after 10 December
# 2026's sixth every file was dated as it was laid, and a landing
# main moved under with no file of cargo's changed had every target
# checked again. A file that changed, or that the tree laid last
# lacked, is dated as it is laid.
# A head off `$1` adding a file named `$2` in the folder `more`, said
# as its commit, and `moved_under` with such a head: the root of this
# tree holds near the forty entries the counts let a folder hold.
adds_more() {
  git checkout -q -b "$2" "$1"
  mkdir -p more
  echo "$2" > "more/$2"
  git add "more/$2"
  git commit -q -m "$2"
  git rev-parse HEAD
}
moved_under_more() {
  local at head why=$2
  at=$(git ls-remote origin refs/heads/main | cut -f 1)
  head=$(adds_more "${at}" "$1")
  rode goes "riding ${head:0:12}" "a train is made that ${why}" make "${head}"
  under=$(made)
  pass "${under}"
  moves "${at}" > /dev/null
}
moved_under_more date-kept "is laid where the next landing will find it"
rode goes "which type-checked its every target" \
  "a landing made again lays its tip where the next will find it" land "${under}"
find "${laid}/tree" -type f -exec touch -t 202001010000 {} +
touch -t 202001020000 "${work}/old-mark"
at=$(git ls-remote origin refs/heads/main | cut -f 1)
next=$(adds_more "${at}" date-next)
rode goes "riding ${next:0:12}" "a train is made of a file the tree laid last lacks" \
  make "${next}"
under=$(made)
pass "${under}"
git checkout -q -B mover "${at}"
echo changed >> more/date-kept
git add more/date-kept
commit "changed date-kept past ${at:0:12}" > /dev/null
git push -q origin HEAD:main
rode goes "which type-checked its every target" \
  "a landing made again is laid over the tree the last one laid" land "${under}"
kept=""
[[ ! -e ${work}/kept-dates ]] || kept=" $(< "${work}/kept-dates")"
rm -f "${work}/old-mark" "${work}/kept-dates"
if [[ ${kept} != *" ./scripts/merge-gate.sh "* ]]; then
  echo "FAIL a file a tip made again holds byte for byte as the tree laid" \
    "last did keeps the date it had there, scripts/merge-gate.sh among" \
    "them: those dated as they were:${kept}" >&2
  failed=1
fi
for other in ./more/date-kept ./more/date-next ./said; do
  if [[ ${kept} == *" ${other} "* ]]; then
    echo "FAIL a file that changed, or that the tree laid last lacked, is" \
      "dated as it is laid, ${other} among them: those dated as they" \
      "were:${kept}" >&2
    failed=1
  fi
done
was_asked=$(sed -n '$p' "${work}/checked")
if [[ ${was_asked} != "${asks}"* ]]; then
  echo "FAIL and no file there is dated later than cargo was asked: ${was_asked}" >&2
  failed=1
fi

# A landing reads main as cargo type-checks its tip, and where main
# has moved under the tip it stops cargo, with all cargo started, and
# lays its heads once more: until the change after 10 December 2026's
# sixth the check ran to its end on a tip that could no longer land,
# the push was refused, and only then was the tip made again, a whole
# check late. `lingers_next` has the stand-in cargo wait when it is
# next asked, and `until_lingering` waits until it does, or until the
# landing has ended, or a minute has gone.
lingers_next() {
  rm -f "${work}/lingering" "${work}/lingers-ends" "${work}/lingered-out"
  rm -f "${work}/look-asked" "${work}/looking"
  : > "${work}/lingers"
}
until_lingering() {
  local tries=0
  until [[ -s ${work}/lingering || -e ${work}/landed ]] || ((tries >= 600)); do
    sleep 0.1
    tries=$((tries + 1))
  done
}
moved_under_more check-stopped "main will move under as it is type-checked"
lingers_next
heard_anew
before=$(checked)
(
  until_lingering
  peer_moves > "${work}/peer-moved"
) &
lands_heard "${under}"
asked=$(checked)
if ((landing != 0)) || [[ ${said} != *"as it was type-checked, so cargo was stopped"* ||
  ${said} != *"which type-checked its every target"* ]]; then
  echo "FAIL a landing main moves under as its tip is type-checked stops" \
    "cargo, lays its heads once more and lands: it ended ${landing}," \
    "saying: ${said}" >&2
  failed=1
fi
if [[ -e ${work}/lingered-out ]]; then
  echo "FAIL cargo is stopped once main has moved, not waited for: it ended" \
    "by itself" >&2
  failed=1
fi
if ((asked != before + 2)); then
  echo "FAIL and cargo is asked again, once, of the tip made on the main" \
    "that moved: it was asked $((asked - before)) times" >&2
  failed=1
fi
started=""
[[ ! -s ${work}/lingering ]] || started=$(< "${work}/lingering")
for one in ${started}; do
  if kill -0 "${one}" 2> /dev/null; then
    echo "FAIL stopping cargo ends all it had started: process ${one} of" \
      "${started} lives" >&2
    kill "${one}" 2> /dev/null || :
    failed=1
  fi
done
if [[ -z ${started} ]]; then
  echo "FAIL the stand-in cargo was asked and waited: it named no process" >&2
  failed=1
fi
git fetch -q origin main
landed=$(git rev-parse refs/remotes/origin/main)
under_it=$(git rev-parse "${landed}^1")
if [[ ${under_it} != "$(< "${work}/peer-moved")" ]]; then
  echo "FAIL and it lands on the main that moved under its check: ${said}" >&2
  failed=1
fi
unheld "a landing whose check was stopped"

# Where main rests as cargo checks, the landing reads it, finds it
# where the tip holds it, lets cargo end by itself and pushes. The
# git here says in ${work}/look-asked that main was read by
# `ls-remote`, and reads it.
mkdir "${work}/look-seen"
printf '#!%s\n' "${BASH}" > "${work}/look-seen/git"
cat >> "${work}/look-seen/git" << LOOK
asked=""
for word in "\$@"; do
  [[ \${word} != ls-remote ]] || asked=1
done
if [[ -n \${asked} && \${!#} == refs/heads/main ]]; then
  : > "${work}/look-asked"
fi
exec "${real_git}" "\$@"
LOOK
chmod +x "${work}/look-seen/git"
moved_under_more check-ended "main rests as it is type-checked"
lingers_next
heard_anew
before=$(checked)
(
  until_lingering
  sleep 7
  : > "${work}/lingers-ends"
) &
PATH="${work}/look-seen:${PATH}" lands_heard "${under}"
asked=$(checked)
if [[ ! -e ${work}/look-asked ]]; then
  echo "FAIL a landing reads main as cargo type-checks its tip, where" \
    "main rests too: main was not asked after" >&2
  failed=1
fi
if ((landing != 0 || asked != before + 1)) || [[ ! -e ${work}/lingered-out ||
  ${said} == *"cargo was stopped"* || ${said} == *"main moved again under"* ||
  ${said} != *"which type-checked its every target"* ]]; then
  echo "FAIL a check main rests under ends by itself and its tip is" \
    "pushed: it ended ${landing}, cargo asked $((asked - before)) times," \
    "saying: ${said}" >&2
  failed=1
fi
unheld "a landing whose check ended with main at rest"

# A read of main that fails says nothing of main: the check runs on
# to its end and the push decides, as before this landing read main
# at all. The git here can't read main by `ls-remote`, as with a
# remote out of reach, and says in ${work}/look-asked that it was
# asked to.
mkdir "${work}/no-look"
printf '#!%s\n' "${BASH}" > "${work}/no-look/git"
cat >> "${work}/no-look/git" << LOOK
asked=""
for word in "\$@"; do
  [[ \${word} != ls-remote ]] || asked=1
done
if [[ -n \${asked} && \${!#} == refs/heads/main ]]; then
  : > "${work}/look-asked"
  echo "fatal: unable to access the remote" >&2
  exit 128
fi
exec "${real_git}" "\$@"
LOOK
chmod +x "${work}/no-look/git"
moved_under_more look-failed "main will move under as it is type-checked, unseen"
lingers_next
heard_anew
before=$(checked)
(
  until_lingering
  peer_moves > /dev/null
  sleep 7
  : > "${work}/lingers-ends"
) &
PATH="${work}/no-look:${PATH}" lands_heard "${under}"
asked=$(checked)
if [[ ! -e ${work}/look-asked ]]; then
  echo "FAIL a landing reads main as cargo type-checks its tip: main was" \
    "not asked after" >&2
  failed=1
fi
if ((landing != 0)) || [[ ${said} == *"cargo was stopped"* || ! -e ${work}/lingered-out ||
  ${said} != *"main moved again under"* ]]; then
  echo "FAIL a read of main that fails stops no check: cargo ends by" \
    "itself, the push is refused and the heads are laid once more: it" \
    "ended ${landing}, saying: ${said}" >&2
  failed=1
fi
if ((asked != before + 2)); then
  echo "FAIL and cargo is asked of each tip, twice in all: it was asked" \
    "$((asked - before)) times" >&2
  failed=1
fi
unheld "a landing that couldn't read main as it checked"

# Nor does a read of main that never answers hold the landing: cargo
# having ended, the read is ended with it and the tip is pushed. The
# git here names its process in ${work}/looking and then waits five
# minutes where it is asked to read main by `ls-remote`.
mkdir "${work}/look-hung"
printf '#!%s\n' "${BASH}" > "${work}/look-hung/git"
cat >> "${work}/look-hung/git" << LOOK
asked=""
for word in "\$@"; do
  [[ \${word} != ls-remote ]] || asked=1
done
if [[ -n \${asked} && \${!#} == refs/heads/main ]]; then
  echo "\$\$" > "${work}/looking"
  exec sleep 300
fi
exec "${real_git}" "\$@"
LOOK
chmod +x "${work}/look-hung/git"
moved_under_more look-hung "main rests as it is type-checked, its read unanswered"
lingers_next
heard_anew
before=$(checked)
began=${SECONDS}
(
  until_lingering
  sleep 7
  : > "${work}/lingers-ends"
) &
PATH="${work}/look-hung:${PATH}" lands_heard "${under}"
asked=$(checked)
reader=""
[[ ! -s ${work}/looking ]] || reader=$(< "${work}/looking")
if [[ -z ${reader} ]]; then
  echo "FAIL a landing reads main as cargo type-checks its tip: main was" \
    "not asked after" >&2
  failed=1
elif kill -0 "${reader}" 2> /dev/null; then
  echo "FAIL a read of main still unanswered as cargo ends is ended with" \
    "it: process ${reader} lives" >&2
  kill "${reader}" 2> /dev/null || :
  failed=1
fi
if ((landing != 0 || asked != before + 1 || SECONDS - began >= 60)) ||
  [[ ${said} == *"cargo was stopped"* || ${said} != *"which type-checked its every target"* ]]; then
  echo "FAIL a read of main that never answers holds no landing: it" \
    "ended ${landing} after $((SECONDS - began)) seconds, cargo asked" \
    "$((asked - before)) times, saying: ${said}" >&2
  failed=1
fi
unheld "a landing whose read of main never answered"

# The reader takes main's own line of what the remote answers and no
# other: git lists every ref whose name ends as the one asked does,
# and a branch named `aside/refs/heads/main` is listed ahead of main,
# one named `zeta/refs/heads/main` after it. Until the change after
# 10 December 2026's seventh the first line was taken for main, so
# one such branch stopped every check five seconds in, round after
# round, with main at rest. `looked` waits
# until the git of look-seen has been asked for main `$1` times
# more, by when what it answered the time before has been acted on,
# or until the landing has ended, or a minute has gone each time.
looked() {
  local times=$1 tries
  while ((times > 0)); do
    rm -f "${work}/look-asked"
    tries=0
    until [[ -e ${work}/look-asked || -e ${work}/landed ]] || ((tries >= 600)); do
      sleep 0.1
      tries=$((tries + 1))
    done
    times=$((times - 1))
  done
}
moved_under_more stray-ref "main rests as it is type-checked, a branch named as it beside it"
git push -q origin "${under}:refs/heads/aside/refs/heads/main" \
  "${under}:refs/heads/zeta/refs/heads/main"
lingers_next
heard_anew
before=$(checked)
(
  until_lingering
  looked 2
  : > "${work}/lingers-ends"
) &
PATH="${work}/look-seen:${PATH}" lands_heard "${under}"
asked=$(checked)
git push -q origin --delete aside/refs/heads/main zeta/refs/heads/main
if ((landing != 0 || asked != before + 1)) || [[ ! -e ${work}/lingered-out ||
  ${said} == *"cargo was stopped"* ||
  ${said} != *"which type-checked its every target"* ]]; then
  echo "FAIL a branch whose name ends as main's does, listed before it" \
    "or after, is not read as main:" \
    "the check ends by itself and its tip is pushed: it ended ${landing}," \
    "cargo asked $((asked - before)) times, saying: ${said}" >&2
  failed=1
fi
unheld "a landing beside a branch named as main is"

# Nor do such branches blind the reader: with both listed, a main
# that moves as cargo checks is still read as moved, and cargo is
# stopped. The case above passes with a reader that takes no line
# at all where more than one came.
moved_under_more stray-blind "main will move under, a branch named as it beside it"
git push -q origin "${under}:refs/heads/aside/refs/heads/main" \
  "${under}:refs/heads/zeta/refs/heads/main"
lingers_next
heard_anew
(
  until_lingering
  peer_moves > /dev/null
) &
lands_heard "${under}"
git push -q origin --delete aside/refs/heads/main zeta/refs/heads/main
if ((landing != 0)) || [[ -e ${work}/lingered-out ||
  ${said} != *"as it was type-checked, so cargo was stopped"* ||
  ${said} != *"which type-checked its every target"* ]]; then
  echo "FAIL a branch whose name ends as main's does, listed before it" \
    "or after, blinds no reader: main moved under the check and cargo" \
    "is stopped: it ended ${landing}, saying: ${said}" >&2
  failed=1
fi
unheld "a landing main moved under beside a branch named as main is"

# Nor is a main the tip already holds a main that moved: a copy of
# the remote that lags answers with an older one. Until that change
# any commit but the one this checkout had read last was taken for
# moved, and such rounds, uncounted, went on as long as a landing
# may. The git here answers a read of main with the commit in
# ${work}/late-main, and says in ${work}/look-asked that it was
# asked.
mkdir "${work}/look-late"
printf '#!%s\n' "${BASH}" > "${work}/look-late/git"
cat >> "${work}/look-late/git" << LOOK
asked=""
for word in "\$@"; do
  [[ \${word} != ls-remote ]] || asked=1
done
if [[ -n \${asked} && \${!#} == refs/heads/main ]]; then
  : > "${work}/look-asked"
  printf '%s\trefs/heads/main\n' "\$(< "${work}/late-main")"
  exit 0
fi
exec "${real_git}" "\$@"
LOOK
chmod +x "${work}/look-late/git"
moved_under_more look-late "main rests as it is type-checked, read as it was before"
git rev-parse "${under}^1" > "${work}/late-main"
lingers_next
heard_anew
before=$(checked)
(
  until_lingering
  looked 2
  : > "${work}/lingers-ends"
) &
PATH="${work}/look-late:${PATH}" lands_heard "${under}"
asked=$(checked)
if ((landing != 0 || asked != before + 1)) || [[ ! -e ${work}/lingered-out ||
  ${said} == *"cargo was stopped"* ||
  ${said} != *"which type-checked its every target"* ]]; then
  echo "FAIL a read that answers with a main the tip already holds stops" \
    "no check: it ended ${landing}, cargo asked $((asked - before))" \
    "times, saying: ${said}" >&2
  failed=1
fi
unheld "a landing whose read of main lagged"

# What the tip holds is asked of the tip, not of what this checkout
# read of main last: a peer landing from the same checkout, or a
# fetch in another of its trees, moves that as the tip is laid.
# Until that change the reader then held the remote's main against
# the very main that had moved, found them one, and cargo ran to its
# end on a tip the push refused. The git here, asked once to archive
# a tip, says so in ${work}/laying and waits until ${work}/laid-on
# stands, or a minute; it says too that main was read.
mkdir "${work}/look-laid"
printf '#!%s\n' "${BASH}" > "${work}/look-laid/git"
cat >> "${work}/look-laid/git" << LOOK
asked=""
laying=""
for word in "\$@"; do
  [[ \${word} != ls-remote ]] || asked=1
  [[ \${word} != archive ]] || laying=1
done
if [[ -n \${asked} && \${!#} == refs/heads/main ]]; then
  : > "${work}/look-asked"
fi
if [[ -n \${laying} && -e "${work}/lays-once" ]]; then
  rm -f "${work}/lays-once"
  : > "${work}/laying"
  tries=0
  until [[ -e "${work}/laid-on" ]] || ((tries >= 600)); do
    sleep 0.1
    tries=\$((tries + 1))
  done
fi
exec "${real_git}" "\$@"
LOOK
chmod +x "${work}/look-laid/git"
moved_under_more held-of-tip "a peer will land beside from this checkout as it is laid"
rm -f "${work}/laying" "${work}/laid-on"
: > "${work}/lays-once"
lingers_next
heard_anew
before=$(checked)
(
  tries=0
  until [[ -e ${work}/laying || -e ${work}/landed ]] || ((tries >= 600)); do
    sleep 0.1
    tries=$((tries + 1))
  done
  peer_moves > "${work}/peer-moved"
  git fetch -q --no-tags origin "+refs/heads/main:refs/remotes/origin/main"
  : > "${work}/laid-on"
  until_lingering
  looked 2
  : > "${work}/lingers-ends"
) &
PATH="${work}/look-laid:${PATH}" lands_heard "${under}"
if ((landing != 0)) || [[ -e ${work}/lingered-out ||
  ${said} != *"as it was type-checked, so cargo was stopped"* ||
  ${said} != *"which type-checked its every target"* ]]; then
  echo "FAIL a main that moved as the tip was laid, and that this" \
    "checkout has read, is moved all the same: cargo is stopped and the" \
    "heads are laid once more: it ended ${landing}, saying: ${said}" >&2
  failed=1
fi
git fetch -q origin main
landed=$(git rev-parse refs/remotes/origin/main)
under_it=$(git rev-parse "${landed}^1")
if [[ ${under_it} != "$(< "${work}/peer-moved")" ]]; then
  echo "FAIL and it lands on the main the peer moved: ${said}" >&2
  failed=1
fi
unheld "a landing a peer moved main under as it was laid"

# A landing acts on its own reader's word alone. A landing ended
# outright leaves its reader to look once more, and until that
# change the one file every reader wrote stopped whichever landing
# checked next, main at rest. Here another's word is left in the
# check's folder as cargo is asked, under the name every reader had
# and under a name another landing's has.
moved_under_more others-word "main rests as it is type-checked, another's reader heard"
lingers_next
heard_anew
before=$(checked)
(
  until_lingering
  : > "${laid}/moved"
  : > "${laid}/moved.1.1"
  looked 1
  : > "${work}/lingers-ends"
) &
PATH="${work}/look-seen:${PATH}" lands_heard "${under}"
asked=$(checked)
rm -f "${laid}/moved" "${laid}/moved.1.1"
if ((landing != 0 || asked != before + 1)) || [[ ! -e ${work}/lingered-out ||
  ${said} == *"cargo was stopped"* ||
  ${said} != *"which type-checked its every target"* ]]; then
  echo "FAIL what another landing's reader says of main stops no check" \
    "of this one: it ended ${landing}, cargo asked $((asked - before))" \
    "times, saying: ${said}" >&2
  failed=1
fi
unheld "a landing that another's reader spoke beside"

# A round stopped as cargo checked is not counted against the
# landing: main moves under four checks running here, each stopped,
# and the fifth, main at rest, lands. Counted, the fourth would end
# it with nothing landed, as on 10 December 2026.
moved_under_more stopped-often "main will move under four times as it is type-checked"
lingers_next
heard_anew
before=$(checked)
(
  for round in 1 2 3 4; do
    until_lingering
    rm -f "${work}/lingering"
    ((round == 4)) || : > "${work}/lingers"
    peer_moves > /dev/null
  done
) &
lands_heard "${under}"
asked=$(checked)
stopped=$(grep -c "so cargo was stopped" <<< "${said}") || stopped=0
if ((landing != 0 || stopped != 4 || asked != before + 5)) ||
  [[ ${said} == *"nothing landed"* ||
    ${said} != *"which type-checked its every target"* ]]; then
  echo "FAIL a landing main moves under four checks running stops each," \
    "counts none and lands on the fifth: it ended ${landing}, cargo" \
    "stopped ${stopped} times and asked $((asked - before)), saying:" \
    "${said}" >&2
  failed=1
fi
unheld "a landing whose check was stopped four times"

# A landing asked to end as cargo checks ends cargo, with all cargo
# started, and its reader, and lets the check's folder go; the tip
# then lands when asked again. One ended outright, which nothing can
# answer, leaves cargo to its own end and its reader to one more
# look, said in the header and by no case.
moved_under_more ended-as-checked "is asked to end as it is type-checked"
lingers_next
heard_anew
MERGE_TRAIN_WAITS=60 PATH="${work}/look-seen:${PATH}" \
  bash "${train}" land "${under}" > "${work}/heard" 2>&1 &
ending=$!
until_lingering
started=""
[[ ! -s ${work}/lingering ]] || started=$(< "${work}/lingering")
kill -TERM "${ending}" 2> /dev/null || :
landing=0
wait "${ending}" || landing=$?
said=$(< "${work}/heard")
if ((landing == 0)) || [[ -z ${started} || -e ${work}/lingered-out ]]; then
  echo "FAIL a landing asked to end as cargo checks ends there, cargo" \
    "not waited for: it ended ${landing}, cargo named \"${started}\"," \
    "saying: ${said}" >&2
  failed=1
fi
for one in ${started}; do
  if kill -0 "${one}" 2> /dev/null; then
    echo "FAIL a landing asked to end ends all cargo had started: process" \
      "${one} of ${started} lives" >&2
    kill "${one}" 2> /dev/null || :
    failed=1
  fi
done
unheld "a landing asked to end as cargo checked"
rm -f "${work}/look-asked"
sleep 6
if [[ -e ${work}/look-asked ]]; then
  echo "FAIL a landing asked to end ends its reader: main was read after it" >&2
  failed=1
fi
rm -f "${work}/lingers"
rode goes "which type-checked its every target" \
  "the tip of a landing asked to end lands when asked again" land "${under}"
unheld "the landing after one asked to end"

# A main set back on the remote after a tip was made on it is not put
# forward again by that tip's landing. The push is held to the main
# the tip was made on, by this checkout's record of it, so the remote
# refuses it where main is no longer that, nothing lands, and the
# landing says main was set back. Until the change after 10 December
# 2026's seventh the push was held to nothing: the tip holds the
# older main, so the gate said yes, the push was a plain move
# forward, and what had been taken out of main was back in it under
# a line saying main is now the tip. Put forward again by hand, main
# takes the same tip.
stood=$(git ls-remote origin refs/heads/main | cut -f 1)
older=$(git rev-parse "${stood}^1")
back=$(adds_more "${stood}" set-back)
rode goes "riding ${back:0:12}" "a train is made on a main that will be set back" \
  make "${back}"
kept=$(made)
pass "${kept}"
git -C "${work}/peer" fetch -q origin refs/heads/main
git -C "${work}/peer" push -q --force origin "${older}:refs/heads/main"
rode refuses "was set back" \
  "a main set back under a tip made on it is not put forward again by the tip's landing" \
  land "${kept}"
if [[ ${said} != *"nothing landed"* || ${said} == *"main is now"* ]]; then
  echo "FAIL and the landing a main was set back under says nothing landed:" \
    "${said}" >&2
  failed=1
fi
points refs/heads/main "${older}" "and main stands where it was set back"
git -C "${work}/peer" push -q --force origin "${stood}:refs/heads/main"
rode goes "main is now ${kept:0:12}" \
  "the same tip lands once main is again the one it was made on" land "${kept}"

# Nor is what was taken out put back where main, set back, has since
# moved on to a commit the tip doesn't hold. The tip's own head was
# cut before the main taken out and holds none of it; but the heads
# to lay again are every rider from the tip back to main's line as
# it is, and the rider of the main taken out is one, so laid again
# they would carry it back in. The landing lays nothing and pushes
# no train: it says main was set back and that nothing landed. Until
# the change after 10 December 2026's eighth it read such a main as
# one that had only moved, laid those heads again, and landed them.
taken=$(git ls-remote origin refs/heads/main | cut -f 1)
before=$(git rev-parse "${taken}^1")
later=$(adds_more "${before}" set-back-on)
rode goes "riding ${later:0:12}" \
  "a train is made on a main that will be set back and then move on" \
  make "${later}"
kept=$(made)
pass "${kept}"
git -C "${work}/peer" fetch -q origin refs/heads/main
git -C "${work}/peer" push -q --force origin "${before}:refs/heads/main"
moves "${before}" > /dev/null
gone_on=$(git ls-remote origin refs/heads/main | cut -f 1)
trains_before=$(git ls-remote origin 'refs/heads/train/*' | sort)
rode refuses "was set back" \
  "a main set back and then moved on has no head laid onto it again" \
  land "${kept}"
if [[ ${said} != *"nothing landed"* || ${said} == *"main is now"* ]]; then
  echo "FAIL and the landing a main was set back and moved on under says" \
    "nothing landed: ${said}" >&2
  failed=1
fi
trains_after=$(git ls-remote origin 'refs/heads/train/*' | sort)
if [[ ${trains_after} != "${trains_before}" ]]; then
  echo "FAIL and it pushes no train of heads laid onto such a main: the" \
    "remote's trains were ${trains_before//$'\n'/ }, and are" \
    "${trains_after//$'\n'/ }" >&2
  failed=1
fi
points refs/heads/main "${gone_on}" \
  "and main stands where it moved on to, what was taken out still out"

# A main set back past a commit that is no train's merge leaves the
# tip no rider to lay: nothing could be laid onto it at all. The
# landing says main was set back, and not that riders laid again
# would put back what was taken out, which it said there until the
# change after 11 December 2026's fourth.
git fetch -q origin refs/heads/main
bare_main=$(git ls-remote origin refs/heads/main | cut -f 1)
bare_before=$(git rev-parse "${bare_main}^1")
bare_head=$(adds_more "${bare_main}" set-back-bare)
rode goes "riding ${bare_head:0:12}" \
  "a train is made on a main no train made, which will be set back" \
  make "${bare_head}"
kept=$(made)
pass "${kept}"
git -C "${work}/peer" fetch -q origin refs/heads/main
git -C "${work}/peer" push -q --force origin "${bare_before}:refs/heads/main"
bare_on=$(peer_moves)
trains_before=$(git ls-remote origin 'refs/heads/train/*' | sort)
rode refuses "was set back" \
  "a main set back past a commit no train made is said as set back" \
  land "${kept}"
if [[ ${said} != *"nothing landed"* || ${said} == *"Laid again"* ||
  ${said} == *"isn't a train made"* ]]; then
  echo "FAIL and where the tip has no rider to lay it says nothing landed," \
    "and nothing of riders laid again: ${said}" >&2
  failed=1
fi
trains_after=$(git ls-remote origin 'refs/heads/train/*' | sort)
if [[ ${trains_after} != "${trains_before}" ]]; then
  echo "FAIL and it pushes no train there: the remote's trains were" \
    "${trains_before//$'\n'/ }, and are ${trains_after//$'\n'/ }" >&2
  failed=1
fi
points refs/heads/main "${bare_on}" \
  "and main stands where it moved on to past the commit no train made"

# Nor is a head laid where main is set back and moves on between the
# landing's read of it and the making's own. At the landing's read
# main had only moved on, so the heads to lay are the tip's own; the
# making fetches main again before it lays them, and by then main no
# longer holds the main the tip was made on. The head here was cut on
# that main and holds it, so laid it would carry it back in. The
# making asks of the main it read, lays nothing and pushes no train.
# Until the change after 11 December 2026's fourth only the landing's
# read was asked: the head was laid and a train of it pushed, to be
# built and landed, with no word that main had been set back.
git fetch -q origin refs/heads/main
window_main=$(git ls-remote origin refs/heads/main | cut -f 1)
window_before=$(git rev-parse "${window_main}^1")
window_head=$(adds_more "${window_main}" set-back-between)
rode goes "riding ${window_head:0:12}" \
  "a train is made on a main that will be set back as its landing runs" \
  make "${window_head}"
kept=$(made)
pass "${kept}"
peer_moves > /dev/null
between=$(git -C "${work}/peer" commit-tree "${window_before}^{tree}" \
  -p "${window_before}" -m "moved on past a main set back")
mkdir "${work}/set-back-between"
printf '#!%s\n' "${BASH}" > "${work}/set-back-between/git"
cat >> "${work}/set-back-between/git" << BETWEEN
if [[ \$1 == fetch && " \$* " == *" --no-tags "* ]]; then
  echo fetched >> "${work}/set-back-between/fetches"
  if [[ \$(wc -l < "${work}/set-back-between/fetches") -eq 2 ]]; then
    "${real_git}" -C "${work}/peer" push -q --force origin \\
      "${between}:refs/heads/main"
  fi
fi
exec "${real_git}" "\$@"
BETWEEN
chmod +x "${work}/set-back-between/git"
trains_before=$(git ls-remote origin 'refs/heads/train/*' | sort)
PATH="${work}/set-back-between:${PATH}" rode refuses "was set back" \
  "a main set back and moved on as a landing ran has no head laid onto it" \
  land "${kept}"
if [[ ${said} != *"nothing landed"* || ${said} == *"main is now"* ]]; then
  echo "FAIL and the landing a main was set back under as it ran says" \
    "nothing landed: ${said}" >&2
  failed=1
fi
# The making's own sentence, so the landing's read refusing in its
# place, were the false git to set main back a fetch early, is seen.
if [[ ${said} != *"since this landing last read it"* ]]; then
  echo "FAIL and it is the making's read of main that refuses it:" \
    "${said}" >&2
  failed=1
fi
fetches=$(wc -l < "${work}/set-back-between/fetches")
if ((fetches < 2)); then
  echo "FAIL the case of a main set back as a landing ran set main back:" \
    "the landing read main fewer than twice" >&2
  failed=1
fi
trains_after=$(git ls-remote origin 'refs/heads/train/*' | sort)
if [[ ${trains_after} != "${trains_before}" ]]; then
  echo "FAIL and it pushes no train of a head laid onto such a main: the" \
    "remote's trains were ${trains_before//$'\n'/ }, and are" \
    "${trains_after//$'\n'/ }" >&2
  failed=1
fi
points refs/heads/main "${between}" \
  "and main stands where it was set back and moved on to as the landing ran"
git fetch -q origin refs/heads/main

# The record's word for a tip is a commit's own id, as the making
# writes it. A word that is anything else, here a tag's id that names
# the very main the tip was made on, says nothing the push can be
# held to: read as the commit it names it would be leased as one, and
# read as no record the push would be held to whatever main the
# landing read, a main set back among them. The landing ends with
# nothing laid or pushed, and the train made again, main not having
# moved, is the same tip with its main recorded, and lands. Until
# the change after 11 December 2026's fourth such a word was read as
# the commit it names, and landed.
odd_main=$(git ls-remote origin refs/heads/main | cut -f 1)
odd_head=$(adds_more "${odd_main}" odd-record)
rode goes "riding ${odd_head:0:12}" \
  "a train is made whose record will read a tag's id" make "${odd_head}"
kept=$(made)
pass "${kept}"
odd_word=$(printf 'object %s\ntype commit\ntag odd\ntagger A <a@b.invalid> 0 +0000\n\nodd\n' \
  "${odd_main}" | git hash-object -t tag -w --stdin)
odd_names=$(git rev-parse --verify -q "${odd_word}^{commit}") || odd_names=""
if [[ ${odd_names} != "${odd_main}" ]]; then
  echo "FAIL the case of a record reading a tag's id made a tag naming" \
    "the main the tip was made on: ${odd_word}" >&2
  failed=1
fi
echo "${kept} ${odd_word}" >> \
  "$(git rev-parse --path-format=absolute --git-common-dir)/merge-trains-on"
trains_before=$(git ls-remote origin 'refs/heads/train/*' | sort)
rode refuses "reads ${odd_word}, which isn't a commit's own id" \
  "a record whose word for a tip is a tag's id ends the tip's landing" \
  land "${kept}"
if [[ ${said} != *"nothing landed"* || ${said} == *"main is now"* ]]; then
  echo "FAIL and the landing a record's word ends says nothing landed:" \
    "${said}" >&2
  failed=1
fi
trains_after=$(git ls-remote origin 'refs/heads/train/*' | sort)
if [[ ${trains_after} != "${trains_before}" ]]; then
  echo "FAIL and it pushes no train: the remote's trains were" \
    "${trains_before//$'\n'/ }, and are ${trains_after//$'\n'/ }" >&2
  failed=1
fi
points refs/heads/main "${odd_main}" \
  "and main stands where it was, the record's word a tag's id"
rode goes "riding ${odd_head:0:12}" \
  "the train whose record read a tag's id is made again" make "${odd_head}"
again=$(made)
if [[ ${again} != "${kept}" ]]; then
  echo "FAIL and made again on a main that hasn't moved it is the same" \
    "tip: ${kept} was made, and ${again} again" >&2
  failed=1
fi
rode goes "main is now ${kept:0:12}" \
  "and lands on the pass it had, its main recorded by the making" \
  land "${kept}"

# The main a tip was made on is read from the tip itself, so a tip
# this checkout has no record of making is asked of as one it made.
# The train here is made on a main no train made, which the tip's
# own merge lies on, and its line is then taken out of the record.
# Main is set back under it: the landing says so and nothing lands.
# Until the change after 11 December 2026's fifth a tip with no
# record was held to main as the landing read it, the push was a
# plain move forward, and what had been taken out was back in main.
# Main put forward again, the tip lands with no record still.
record=$(git rev-parse --path-format=absolute --git-common-dir)
record+=/merge-trains-on
lost_main=$(peer_moves)
git fetch -q origin refs/heads/main
lost_before=$(git rev-parse "${lost_main}^1")
lost_head=$(adds_more "${lost_main}" record-lost)
rode goes "riding ${lost_head:0:12}" \
  "a train is made whose record will be lost" make "${lost_head}"
kept=$(made)
pass "${kept}"
grep -v "^${kept} " "${record}" > "${record}.kept" || true
mv "${record}.kept" "${record}"
git -C "${work}/peer" push -q --force origin "${lost_before}:refs/heads/main"
rode refuses "was set back" \
  "a main set back under a tip with no record is not put forward again" \
  land "${kept}"
if [[ ${said} != *"nothing landed"* || ${said} == *"main is now"* ]]; then
  echo "FAIL and the landing of a tip with no record, main set back under" \
    "it, says nothing landed: ${said}" >&2
  failed=1
fi
if [[ ${said} != *"holds ${lost_main:0:12}, the main"* ]]; then
  echo "FAIL and it names the main the tip itself says it was made on:" \
    "${said}" >&2
  failed=1
fi
points refs/heads/main "${lost_before}" \
  "and main stands where it was set back, the tip's record lost"
git -C "${work}/peer" push -q --force origin "${lost_main}:refs/heads/main"
if grep -q "^${kept} " "${record}"; then
  echo "FAIL the case of a tip with no record kept none of it" >&2
  failed=1
fi
rode goes "main is now ${kept:0:12}" \
  "a tip with no record lands once main is again the one it was made on" \
  land "${kept}"

# Nor does a line another hand wrote into the record move the main a
# tip was made on further than the tip's own merges reach. The line
# here names the commit main is then set back to, which the tip holds
# and main's line holds, but which lies under the main the tip was
# made on. Until the change after 11 December 2026's fifth the record
# alone was read: main, set back to the very commit it named, read as
# the main the tip was made on, and the tip landed on it. Main put
# forward again, the tip lands, held to the main it says itself.
hand_main=$(peer_moves)
git fetch -q origin refs/heads/main
hand_before=$(git rev-parse "${hand_main}^1")
hand_head=$(adds_more "${hand_main}" record-by-hand)
rode goes "riding ${hand_head:0:12}" \
  "a train is made whose record another hand will write" make "${hand_head}"
kept=$(made)
pass "${kept}"
echo "${kept} ${hand_before}" >> "${record}"
git -C "${work}/peer" push -q --force origin "${hand_before}:refs/heads/main"
rode refuses "was set back" \
  "a record naming a commit under the main a tip was made on moves nothing" \
  land "${kept}"
if [[ ${said} != *"nothing landed"* || ${said} == *"main is now"* ||
  ${said} != *"holds ${hand_main:0:12}, the main"* ]]; then
  echo "FAIL and the landing says nothing landed, naming the main the tip" \
    "itself says: ${said}" >&2
  failed=1
fi
points refs/heads/main "${hand_before}" \
  "and main stands where it was set back, whatever the record names"
git -C "${work}/peer" push -q --force origin "${hand_main}:refs/heads/main"
rode goes "main is now ${kept:0:12}" \
  "and the same tip lands once main is again the one it was made on" \
  land "${kept}"

# A hand merge of main into a branch is no train's merge, though git
# dates it at one time for its author and its committer and gives it
# two parents, as the making does each merge of a train: only the
# making words a merge as naming its rider. So it says nothing of
# the main it was made on, and its first parent, the branch's own
# commit, which no main ever held, is not asked of. Main moved past
# it, it is no train to make again, and nothing is said to have been
# set back; made on main as it is, it lands, held to main as read.
by_hand_on=$(git ls-remote origin refs/heads/main | cut -f 1)
adds_more "${by_hand_on}^1" merged-by-hand > /dev/null
by_hand_at=$(date +%s)
GIT_AUTHOR_DATE="${by_hand_at} +0000" GIT_COMMITTER_DATE="${by_hand_at} +0000" \
  git merge -q --no-ff -m "Merge main by hand" "${by_hand_on}"
by_hand=$(git rev-parse HEAD)
pass "${by_hand}"
by_hand_on=$(peer_moves)
rode refuses "isn't a train made on a main of main's own line" \
  "a hand merge of main, which main moved past, is no train to make again" \
  land "${by_hand}"
if [[ ${said} == *"set back"* ]]; then
  echo "FAIL and main isn't said to be set back under a hand merge it" \
    "moved past: ${said}" >&2
  failed=1
fi
points refs/heads/main "${by_hand_on}" \
  "and main stands where the peer moved it"
git fetch -q origin refs/heads/main
by_hand_at=$(date +%s)
GIT_AUTHOR_DATE="${by_hand_at} +0000" GIT_COMMITTER_DATE="${by_hand_at} +0000" \
  git merge -q --no-ff -m "Merge main by hand again" "${by_hand_on}"
by_hand=$(git rev-parse HEAD)
pass "${by_hand}"
rode goes "main is now ${by_hand:0:12}" \
  "a hand merge of main as it is lands, main never set back under it" \
  land "${by_hand}"
if [[ ${said} == *"set back"* ]]; then
  echo "FAIL and main isn't said to be set back under a hand merge of" \
    "it: ${said}" >&2
  failed=1
fi

# One landing carries every head whose own landing has begun. On 11
# December 2026 each main that landed stopped every other landing's
# type-check, one head landed per check, and two landings on loaded
# rooms were made again six times each. A landing says on origin
# that it has begun, as the branch landing/TIP at its passed tip,
# once its own gate has read its own kept pass; one main moved under
# lays after its own heads those of each tip so said, the gate says
# yes to both, one type-check answers for the join, and one push
# lands them. Until the change after 11 December 2026's sixth it
# laid its own alone, and the other stayed out of main.
#
# A train of the head `$2` on `$1` as another checkout's making
# leaves it, dated `$3` or now, said as its tip.
trained() {
  local on=$1 head=$2 stamp=${3:-} tree
  [[ -n ${stamp} ]] || stamp=$(date +%s)
  tree=$(git merge-tree --write-tree --no-messages "${on}" "${head}")
  git log -1 --format=%s "${head}" |
    GIT_AUTHOR_DATE="${stamp} +0000" GIT_COMMITTER_DATE="${stamp} +0000" \
      git commit-tree "${tree%%$'\n'*}" -p "${on}" -p "${head}" \
      -m "Merge ${head:0:12} on the merge train" -F -
}
# Origin's word that the landing of the tip `$1` has begun.
says() {
  git push -q origin "$1:refs/heads/landing/$1"
}
# Whether main holds the head `$1`, as `$2` says it should: yes or no.
in_main() {
  local is=no
  git fetch -q origin refs/heads/main
  ! git merge-base --is-ancestor "$1" FETCH_HEAD || is=yes
  if [[ ${is} != "$2" ]]; then
    echo "FAIL $3: main holds ${1:0:12}: ${is}" >&2
    failed=1
  fi
}
carry_on=$(git ls-remote origin refs/heads/main | cut -f 1)
git fetch -q origin refs/heads/main
own_head=$(adds_more "${carry_on}" carries)
their_head=$(adds_more "${carry_on}" carried-along)
theirs=$(trained "${carry_on}" "${their_head}")
says "${theirs}"
rode goes "riding ${own_head:0:12}" \
  "a train is made that will carry another landing's head" make "${own_head}"
kept=$(made)
pass "${kept}"
carry_moved=$(peer_moves)
asked_before=$(checked)
rode goes "main is now" \
  "a landing main moved under lands with the head of one origin says has begun" \
  land "${kept}"
landed=$(git ls-remote origin refs/heads/main | cut -f 1)
git fetch -q origin refs/heads/main
laid_as=$(git rev-parse -q --verify "${landed}^2" || true)
laid_as+=$'\n'$(git rev-parse -q --verify "${landed}^1^2" || true)
laid_as+=$'\n'$(git rev-parse -q --verify "${landed}^1^1" || true)
if [[ ${laid_as} != "${their_head}"$'\n'"${own_head}"$'\n'"${carry_moved}" ]]; then
  echo "FAIL main is the landing's own head laid on main as it moved, then" \
    "the carried head, each a merge of its own: ${laid_as}" >&2
  failed=1
fi
words="1 riders on passes said on origin, not kept here: ${their_head}, of the"
words+=" passed tips ${theirs}. Build the checks once, at ${landed:0:12}, and"
words+=" say how they end to each of those riders' writers."
if [[ ${said} != *"${words}"* ]]; then
  echo "FAIL and its last line counts and names what rode on another's" \
    "word, and who is owed the checks' end: ${said}" >&2
  failed=1
fi
if [[ ${said} != *"After them it lays 1 more, the heads of 1 passed tips"* ]]; then
  echo "FAIL and the gate's yes of the tip says what rides: ${said}" >&2
  failed=1
fi
asked_after=$(checked)
if ((asked_after != asked_before + 1)); then
  echo "FAIL one type-check answers for the join: asked" \
    "$((asked_after - asked_before)) times" >&2
  failed=1
fi
if ! grep -q "refs/heads/landing/${kept}\$" "${work}/words-as-asked"; then
  echo "FAIL the landing's own word stands on origin while cargo checks:" \
    "$(< "${work}/words-as-asked")" >&2
  failed=1
fi
points "refs/heads/landing/${kept}" "" "and is taken down as the landing ends"
points "refs/heads/landing/${theirs}" "${theirs}" \
  "and the carried landing's word is its own to take down"
# The landing whose head another carried ends well, naming the merge
# that laid its head and the train it was of, which its writer says
# its landing line of. This checkout's record of the train is taken
# out, as the carried writer's checkout has none.
trains=$(git rev-parse --path-format=absolute --git-common-dir)/merge-trains
grep -vxF "${landed}" "${trains}" > "${trains}.kept" || true
mv "${trains}.kept" "${trains}"
words="${their_head} is the rider of main's merge ${landed}, of the"
words+=" train ${landed}, which another checkout made, carrying it."
rode goes "${words}" \
  "a landing whose head another carried ends well, naming merge and train" \
  land "${theirs}"
git push -q origin --delete "refs/heads/landing/${theirs}"

# `MERGE_TRAIN_RIDES_ALONE=1` has a landing neither say its word nor
# carry another's.
alone_on=${landed}
alone_head=$(adds_more "${alone_on}" rides-alone)
left_head=$(adds_more "${alone_on}" left-for-later)
left=$(trained "${alone_on}" "${left_head}")
says "${left}"
rode goes "riding ${alone_head:0:12}" "a train is made that will ride alone" \
  make "${alone_head}"
kept=$(made)
pass "${kept}"
peer_moves > /dev/null
MERGE_TRAIN_RIDES_ALONE=1 rode goes "main is now" \
  "a landing told to ride alone lands" land "${kept}"
if [[ ${said} == *"riders on passes"* ]] ||
  grep -q "refs/heads/landing/${kept}\$" "${work}/words-as-asked"; then
  echo "FAIL and neither carries a head nor says its own word: ${said};" \
    "$(< "${work}/words-as-asked")" >&2
  failed=1
fi
in_main "${left_head}" no "a landing told to ride alone carries no head"

# None rides that shouldn't, each left out and said, and the rest
# ride: a word dated over an hour back by this clock, or thirty
# minutes ahead, is taken down as spent, and so is a train's tip so
# dated under a name not its own; one dated further back than a tip may
# ride at, one whose head clashes with a head before it, and one
# whose head owes tests kept where its writer built them are said;
# a branch not named by the tip it stands at is said, with how to
# take it down, and nothing rides on it; one whose heads main holds
# is passed over unsaid. Until the change after 11 December 2026's
# seventh a word dated ahead and a branch so named stood for good,
# and the case of the name pointed it at a tip whose true word
# stood too, so it passed with the name unread.
many_on=$(git ls-remote origin refs/heads/main | cut -f 1)
git fetch -q origin refs/heads/main
many_head=$(adds_more "${many_on}" carries-some)
git checkout -q -b clasher "${many_on}"
mkdir -p more
echo other > more/carries-some
git add more/carries-some
git commit -q -m clasher
clash_head=$(git rev-parse HEAD)
clashes=$(trained "${many_on}" "${clash_head}")
git checkout -q -b owes-tests "${many_on}"
mkdir -p src/share
echo "a rider" > src/share/rider.rs
git add src
git commit -q -m owes-tests
owing_head=$(git rev-parse HEAD)
owing=$(trained "${many_on}" "${owing_head}")
# What follows is dated by this clock read and judged by the
# landing's own, some pushes and a train's making later: the word
# ahead stays over thirty minutes ahead for an hour of that, and
# the spent one only ages. The one too old to ride is dated by a
# read of its own, below: until the change after 11 December
# 2026's twelfth both were dated 100 seconds from their bounds.
many_at=$(date +%s)
aged_head=$(adds_more "${many_on}" aged)
spent_head=$(adds_more "${many_on}" spent)
spent=$(trained "${many_on}" "${spent_head}" "$((many_at - 3700))")
ahead_head=$(adds_more "${many_on}" dated-ahead)
ahead_word=$(trained "${many_on}" "${ahead_head}" "$((many_at + 5400))")
misnamed_head=$(adds_more "${many_on}" misnamed)
misnamed=$(trained "${many_on}" "${misnamed_head}")
for each in "${clashes}" "${owing}" "${spent}" "${theirs}" "${ahead_word}"; do
  says "${each}"
done
# A name is its pusher's to choose: one a shell would run is neither
# said nor made a command of.
run_me="landing/odd;touch\${IFS}ran;\$(id)"
# Nor is one said where it is taken down and the delete fails, which
# its pusher can make it do by moving the branch: here git refuses
# the delete in words that hold the name, and then can't read it.
# Until the change after 11 December 2026's ninth git's words, and
# that whether the branch stands isn't known, said the name.
run_spent="landing/gone;touch\${IFS}ran;\$(id)"
mkdir "${work}/odd-held"
printf '#!%s\n' "${BASH}" > "${work}/odd-held/git"
cat >> "${work}/odd-held/git" << ODD
if [[ \$1 == push && " \$* " == *" --delete "*"landing/gone"* ]]; then
  echo "error: failed to push \${!#}" >&2
  exit 1
fi
if [[ \$1 == ls-remote && \${!#} == refs/heads/landing/gone* ]]; then
  : > "${work}/odd-held/played"
  echo "fatal: couldn't read \${!#}" >&2
  exit 128
fi
exec "${real_git}" "\$@"
ODD
chmod +x "${work}/odd-held/git"
git push -q origin "${misnamed}:refs/heads/landing/not-its-id" \
  "${spent}:refs/heads/landing/old-and-misnamed" \
  "${misnamed}:refs/heads/${run_me}" "${spent}:refs/heads/${run_spent}"
rode goes "riding ${many_head:0:12}" "a train is made that will carry some" \
  make "${many_head}"
kept=$(made)
pass "${kept}"
peer_moves > /dev/null
# The word too old to ride is dated last, by a clock read of its
# own, with its making, its one push and the landing's opening
# between that read and the landing's own: it rides at 1500
# seconds or under and is spent past 3600, so dated 1900 back it
# is said for 1700 seconds from the read, and where this clock is
# set back by under 400 in them, and it stands after: its landing
# may be type-checking yet. Until the change after 11 December
# 2026's fourteenth it was dated with the rest, and until the one
# after its sixteenth 1510 back, so the case went red by a room's
# load, or a clock set back 10, alone. Until the change after 12
# December 2026's that reads a merge's address a word was spent
# past 1800, and a live landing's was taken down from under it.
aged_at=$(date +%s)
aged=$(trained "${many_on}" "${aged_head}" "$((aged_at - 1900))")
says "${aged}"
PATH="${work}/odd-held:${PATH}" \
  rode goes "1 riders on passes said on origin, not kept here: ${left_head}, of" \
  "a landing carries the one head that may ride" land "${kept}"
played odd-held "a landing carries the one head that may ride"
for each in \
  "isn't said here, stands at ${spent:0:12}, a train's tip dated " \
  "merge-train: what git said of that branch holds its name, so it isn't said here." \
  "merge-train: whether that branch still stands isn't known: origin couldn't be read after."; do
  if [[ ${said} != *"${each}"* ]]; then
    echo "FAIL a branch whose name a shell would run is taken down unnamed" \
      "where its delete fails (${each}): ${said}" >&2
    failed=1
  fi
done
if [[ ${said} == *'gone;touch'* ]]; then
  echo "FAIL and neither git's words of it nor the landing's say its" \
    "name: ${said}" >&2
  failed=1
fi
for each in \
  "${clashes:0:12}, whose landing origin says has begun, isn't carried: ${clash_head:0:12}, a head of its, doesn't merge clean" \
  "${owing:0:12}, whose landing origin says has begun, isn't carried: main's gate, asked what tests it owes, ended 1" \
  "${aged:0:12}, whose landing origin says has begun, isn't carried: it is dated"; do
  if [[ ${said} != *"${each}"* ]]; then
    echo "FAIL and says each it left out, with why (${each}): ${said}" >&2
    failed=1
  fi
done
if [[ ${said} == *"${theirs:0:12}"* || ${said} == *"${spent:0:12}, whose"* ]]; then
  echo "FAIL and says nothing of a word whose heads main holds, and of" \
    "one it took down as spent only that it did: ${said}" >&2
  failed=1
fi
# Each word taken down is said as it is, with what this clock read
# of it: one lander's clock over thirty minutes slow takes down every
# live word, and until the change after 11 December 2026's eighth it
# said nothing, so no writer could read who took its word, or why.
for each in \
  "origin's branch landing/${spent:0:12}, a landing's word, is dated " \
  "seconds back by this clock, over the hour a landing of it can stand, so it is taken down as spent." \
  "origin's branch landing/${ahead_word:0:12}, a landing's word, is dated " \
  "seconds ahead of this clock, over thirty minutes, so it is taken down as spent." \
  "origin's branch landing/old-and-misnamed stands at ${spent:0:12}, a train's tip dated "; do
  if [[ ${said} != *"${each}"* ]]; then
    echo "FAIL and says each word it takes down, and what its clock read" \
      "(${each}): ${said}" >&2
    failed=1
  fi
done
# Each dated back is said so by four digits of seconds, the first
# no nought, which is over a thousand seconds and under three
# hours. Until the change after 11 December 2026's eleventh three
# lines here read `dated 19`, true of the case's first hundred
# seconds alone, and the one then loosened read no way a tip was
# dated; until the one after its twelfth four noughts passed too.
for each in \
  "origin's branch landing/${spent:0:12}, a landing's word, is" \
  "isn't said here, stands at ${spent:0:12}, a train's tip" \
  "landing/old-and-misnamed stands at ${spent:0:12}, a train's tip"; do
  if [[ ${said} != *"${each} dated "[1-9][0-9][0-9][0-9]" seconds back by"* ]]; then
    echo "FAIL and each dated back is said so, in seconds (${each}):" \
      "${said}" >&2
    failed=1
  fi
done
# The word dated ahead is said so by four digits too, from the 5400
# it was dated at down to the 1801 it is last taken down at.
ahead_said="landing/${ahead_word:0:12}, a landing's word, is dated"
if [[ ${said} != *"${ahead_said} "[1-5][0-9][0-9][0-9]" seconds ahead of"* ]]; then
  echo "FAIL and the word dated ahead is said so, in seconds: ${said}" >&2
  failed=1
fi
points "refs/heads/landing/${spent}" "" \
  "a word past the hour a landing of it can stand is taken down"
points "refs/heads/landing/${ahead_word}" "" \
  "and so is one dated over thirty minutes ahead of the clock"
points "refs/heads/landing/${aged}" "${aged}" \
  "and one too old to ride, its landing perhaps alive yet, is left"
points refs/heads/landing/old-and-misnamed "" \
  "and so is a train's tip that old under a name not its own"
words="origin's branch landing/not-its-id isn't named by the id of the"
words+=" commit it stands at, ${misnamed:0:12}, so it is no landing's word"
words+=" and nothing rides on it. Whoever pushed it takes it down: git"
words+=" push origin --delete landing/not-its-id"
if [[ ${said} != *"${words}"* ]]; then
  echo "FAIL a branch not named by the tip it stands at is said, with how" \
    "to take it down: ${said}" >&2
  failed=1
fi
points refs/heads/landing/not-its-id "${misnamed}" \
  "and is left, since a fresh commit may be its writer's only copy"
words="a branch of origin's under landing/, whose name holds more than"
words+=" letters, digits and . _ / - and so isn't said here, isn't named"
words+=" by the id of the commit it stands at, ${misnamed:0:12}, so it is"
words+=" no landing's word and nothing rides on it. Whoever pushed it"
words+=" takes it down."
if [[ ${said} != *"${words}"* || ${said} == *'odd;touch'* ]]; then
  echo "FAIL a branch whose name a shell would run is said without its" \
    "name, and no command is made of it: ${said}" >&2
  failed=1
fi
in_main "${left_head}" yes "the head that may ride is in main"
for each in "${clash_head}" "${owing_head}" "${aged_head}" "${spent_head}" \
  "${ahead_head}" "${misnamed_head}"; do
  in_main "${each}" no "a head left out stays out of main"
done
for each in "${clashes}" "${owing}" "${aged}" "${theirs}" "${left}"; do
  git push -q origin --delete "refs/heads/landing/${each}"
done
git push -q origin --delete refs/heads/landing/not-its-id \
  "refs/heads/${run_me}" "refs/heads/${run_spent}"

# A tip that carries another landing's head and doesn't type-check
# is laid once more with none carried, since whose the break is
# isn't known: the landing's own head lands where it builds alone.
broken_on=$(git ls-remote origin refs/heads/main | cut -f 1)
git fetch -q origin refs/heads/main
sound_head=$(adds_more "${broken_on}" builds-alone)
breaks_head=$(adds_more "${broken_on}" breaks-the-join)
breaks=$(trained "${broken_on}" "${breaks_head}")
says "${breaks}"
rode goes "riding ${sound_head:0:12}" \
  "a train is made whose join with another's head won't build" make "${sound_head}"
kept=$(made)
pass "${kept}"
peer_moves > /dev/null
printf '%s\n' 101 "error[E0425]: cannot find function gone in this scope" \
  "  --> src/link/mod.rs:3:5" \
  "error: could not compile mycelium (lib) due to 1 previous error" \
  > "${work}/checks-once"
asked_before=$(checked)
rode goes "main is now" \
  "a landing whose tip doesn't type-check with a carried head lands alone" \
  land "${kept}"
words="and carries 1 heads of other landings, doesn't type-check. Cargo's"
words+=" first word of it: error[E0425]: cannot find function gone in this"
words+=" scope, at src/link/mod.rs:3:5. The tips it carried: ${breaks}."
if [[ ${said} != *"${words}"* ||
  ${said} != *"are laid once more, none carried with them from here on."* ||
  ${said} == *"riders on passes"* ]]; then
  echo "FAIL and says the join didn't build, which tips it carried, that" \
    "it is laid once more with" \
    "none carried, and counts no rider as it lands: ${said}" >&2
  failed=1
fi
asked_after=$(checked)
if ((asked_after != asked_before + 2)); then
  echo "FAIL cargo is asked of the join and then of the landing's own:" \
    "asked $((asked_after - asked_before)) times" >&2
  failed=1
fi
in_main "${sound_head}" yes "the landing's own head is in main"
in_main "${breaks_head}" no "and the head it carried at first is not"
git push -q origin --delete "refs/heads/landing/${breaks}"

# So is a tip the gate gives no yes of while it carries: here the
# tip that rides holds another tree than git's merge of its head,
# which the gate reads and the landing doesn't.
forged_on=$(git ls-remote origin refs/heads/main | cut -f 1)
git fetch -q origin refs/heads/main
plain_head=$(adds_more "${forged_on}" lands-alone)
forged_head=$(adds_more "${forged_on}" forged-rider)
forged_at=$(date +%s)
forged=$(GIT_AUTHOR_DATE="${forged_at} +0000" GIT_COMMITTER_DATE="${forged_at} +0000" \
  git commit-tree "${plain_head}^{tree}" -p "${forged_on}" -p "${forged_head}" \
  -m "Merge ${forged_head:0:12} on the merge train")
says "${forged}"
rode goes "riding ${plain_head:0:12}" \
  "a train is made that a forged word will ride with" make "${plain_head}"
kept=$(made)
pass "${kept}"
peer_moves > /dev/null
rode goes "main is now" \
  "a landing whose tip the gate refuses for what it carries lands alone" \
  land "${kept}"
words="which carries 1 heads of other landings."
if [[ ${said} != *"${forged:0:12}, named as riding, isn't a line of merges"* ||
  ${said} != *"the gate gave no yes of"*"${words}"* ||
  ${said} != *"are laid once more, none carried with them from here on."* ||
  ${said} == *"riders on passes"* ]]; then
  echo "FAIL and says the gate's no, that it is laid once more with none" \
    "carried, and counts no rider as it lands: ${said}" >&2
  failed=1
fi
in_main "${plain_head}" yes "the landing's own head is in main"
in_main "${forged_head}" no "and the head of the forged tip is not"
git push -q origin --delete "refs/heads/landing/${forged}"

# Nor is a tip that carries named to be built at and landed where
# cargo couldn't be asked at all, the shell failing under it: it
# is laid once more with none carried. Until the change after 11
# December 2026's seventh the landing ended there, its writer told
# to build the checks at a tip holding another landing's head and
# land that, where no word of the carried is read.
shell_on=$(git ls-remote origin refs/heads/main | cut -f 1)
git fetch -q origin refs/heads/main
runs_head=$(adds_more "${shell_on}" checks-alone)
joined_head=$(adds_more "${shell_on}" joined-unchecked)
joined=$(trained "${shell_on}" "${joined_head}")
says "${joined}"
rode goes "riding ${runs_head:0:12}" \
  "a train is made whose join cargo won't be asked of" make "${runs_head}"
kept=$(made)
pass "${kept}"
peer_moves > /dev/null
printf '%s\n' 1 "error: unable to download the shell's inputs" \
  > "${work}/checks-once"
asked_before=$(checked)
rode goes "main is now" \
  "a landing whose tip can't be type-checked with a carried head lands alone" \
  land "${kept}"
words="and carries 1 heads of other landings, couldn't be type-checked"
words+=" here: the check ended 1 with no word from cargo that it doesn't"
words+=" compile, saying last: error: unable to download the shell's"
words+=" inputs. The tips it carried: ${joined}."
if [[ ${said} != *"${words}"* ||
  ${said} != *"are laid once more, none carried with them from here on."* ||
  ${said} == *"riders on passes"* ]]; then
  echo "FAIL and says the join couldn't be checked, which tips it carried," \
    "that it is laid once more with none carried, and counts no rider as" \
    "it lands: ${said}" >&2
  failed=1
fi
asked_after=$(checked)
if ((asked_after != asked_before + 2)); then
  echo "FAIL cargo is asked of the join and then of the landing's own:" \
    "asked $((asked_after - asked_before)) times" >&2
  failed=1
fi
in_main "${runs_head}" yes "the landing's own head is in main"
in_main "${joined_head}" no "and the head it carried at first is not"
git push -q origin --delete "refs/heads/landing/${joined}"

# A word is read once more just before the push: the gate read it
# before cargo was asked, and a landing that ended as cargo checked,
# or was stopped to keep its head out, took its word down. Until
# the change after 11 December 2026's seventh its head landed all
# the same, by the carrier's push, its writer told nothing had.
gone_on=$(git ls-remote origin refs/heads/main | cut -f 1)
git fetch -q origin refs/heads/main
stays_head=$(adds_more "${gone_on}" stays-in)
leaves_head=$(adds_more "${gone_on}" leaves-early)
leaves=$(trained "${gone_on}" "${leaves_head}")
says "${leaves}"
rode goes "riding ${stays_head:0:12}" \
  "a train is made that will carry a word taken down as cargo checks" \
  make "${stays_head}"
kept=$(made)
pass "${kept}"
peer_moves > /dev/null
echo "refs/heads/landing/${leaves}" > "${work}/withdraws"
asked_before=$(checked)
rode goes "main is now" \
  "a landing one of whose carried words went as cargo checked lands alone" \
  land "${kept}"
words="origin's branch landing/${leaves:0:12} no longer stands there, as"
words+=" it did when the gate read it: its landing ended or took its word"
words+=" back, or another took it down as spent, so"
if [[ ${said} != *"${words}"* || ${said} != *"isn't pushed."* ||
  ${said} != *"are laid once more, none carried with them from here on."* ||
  ${said} == *"riders on passes"* ]]; then
  echo "FAIL and says the word went, that the tip carrying its heads isn't" \
    "pushed and is laid once more with none carried, and counts no rider" \
    "as it lands: ${said}" >&2
  failed=1
fi
asked_after=$(checked)
if ((asked_after != asked_before + 2)); then
  echo "FAIL cargo is asked of the join and then of the landing's own:" \
    "asked $((asked_after - asked_before)) times" >&2
  failed=1
fi
in_main "${stays_head}" yes "the landing's own head is in main"
in_main "${leaves_head}" no "and the head whose word was taken down is not"

# A tip that rides is held to the main it was made on. Where main
# was set back since, a word still standing at a tip made before
# reads as laying the head of each main taken out and then its own,
# none of them held by main: until the change after 11 December
# 2026's seventh a landing made after carried them all, and what
# was taken out of main was put back by a writer who named none of
# it. It is left out, and said.
back_on=$(git ls-remote origin refs/heads/main | cut -f 1)
git fetch -q origin refs/heads/main
out_head=$(adds_more "${back_on}" taken-out)
back_at=$(date +%s)
out_main=$(trained "${back_on}" "${out_head}" "$((back_at - 120))")
git push -q origin "${out_main}:refs/heads/main"
late_head=$(adds_more "${out_main}" made-before)
late=$(trained "${out_main}" "${late_head}")
says "${late}"
git push -q --force origin "${back_on}:refs/heads/main"
keeps_head=$(adds_more "${back_on}" keeps-it-out)
rode goes "riding ${keeps_head:0:12}" \
  "a train is made on a main set back under another landing's word" \
  make "${keeps_head}"
kept=$(made)
pass "${kept}"
peer_moves > /dev/null
rode goes "main is now" \
  "a landing lands past a word made on a main since taken out" land "${kept}"
words="${late:0:12}, whose landing origin says has begun, isn't carried:"
words+=" main's own line doesn't hold ${out_main:0:12}, the main it was"
words+=" made on, so what was taken out of main would ride with it."
if [[ ${said} != *"${words}"* || ${said} == *"riders on passes"* ]]; then
  echo "FAIL and says the word it left out and why, and counts no rider:" \
    "${said}" >&2
  failed=1
fi
in_main "${keeps_head}" yes "the landing's own head is in main"
in_main "${out_head}" no "what was taken out of main stays out"
in_main "${late_head}" no "and so does the head made on it"
git push -q origin --delete "refs/heads/landing/${late}"

# The wait that dates a train past its main ends two more ways, and
# no case ran either until the change after 11 December 2026's
# tenth. Where `sleep` takes no fraction it waits a whole second a
# turn: here `sleep` refuses a fraction, and the clock the making
# reads stands at main's own second until a whole second is slept
# and a second past it after. No real clock is read: as first
# written main was dated four seconds ahead of the real one, and
# over four passing before the making read it reached no `sleep`,
# so the case could fail by a room's load alone.
real_date=$(command -v date)
soon=$(git ls-remote origin refs/heads/main | cut -f 1)
soon_at=$(git log -1 --format=%ct "${soon}")
mkdir "${work}/whole-sleep"
printf '#!%s\n' "${BASH}" > "${work}/whole-sleep/sleep"
cat >> "${work}/whole-sleep/sleep" << WHOLE
if [[ \$1 == *.* ]]; then
  : > "${work}/whole-sleep/refused"
  echo "sleep: invalid time interval" >&2
  exit 1
fi
: > "${work}/whole-sleep/played"
: > "${work}/whole-sleep/slept"
WHOLE
printf '#!%s\n' "${BASH}" > "${work}/whole-sleep/date"
cat >> "${work}/whole-sleep/date" << CLOCK
if [[ \$* == +%s ]]; then
  if [[ -e "${work}/whole-sleep/slept" ]]; then
    echo "$((soon_at + 1))"
  else
    echo "${soon_at}"
  fi
  exit 0
fi
exec "${real_date}" "\$@"
CLOCK
chmod +x "${work}/whole-sleep/sleep" "${work}/whole-sleep/date"
slept=$(adds "${soon}" slept-whole)
PATH="${work}/whole-sleep:${PATH}" rode goes "riding ${slept:0:12}" \
  "a train is made where sleep takes no fraction" make "${slept}"
played whole-sleep "a train is made where sleep takes no fraction"
whole_tip=$(made)
whole_at=$(git log -1 --format=%ct "${whole_tip}")
if [[ ! -e ${work}/whole-sleep/refused ]] || ((whole_at != soon_at + 1)); then
  echo "FAIL and a fraction is asked first, and the train is dated by" \
    "the clock once a whole second is slept: main ${soon_at}, the" \
    "train ${whole_at}" >&2
  failed=1
fi
# Where the clock doesn't pass main the wait ends after a hundred
# turns and the train is dated a second past main: here the clock
# stands at main's own second and `sleep` returns at once. Past
# three hundred reads the clock leaps on, so a wait that lost its
# bound ends and fails here, where it would never have ended. The
# turns are counted by what was slept, a hundred and no other:
# until the change after 11 December 2026's eleventh every read of
# the clock was counted, from below, so a bound under a hundred
# passed.
mkdir "${work}/stood-still"
: > "${work}/stood-still/slept"
printf '#!%s\n' "${BASH}" > "${work}/stood-still/date"
cat >> "${work}/stood-still/date" << STOOD
if [[ \$* == +%s ]]; then
  echo x >> "${work}/stood-still/played"
  reads=\$(wc -l < "${work}/stood-still/played")
  if ((reads > 300)); then
    echo "$((soon_at + 1000))"
  else
    echo "${soon_at}"
  fi
  exit 0
fi
exec "${real_date}" "\$@"
STOOD
printf '#!%s\necho x >> "%s"\n' "${BASH}" "${work}/stood-still/slept" \
  > "${work}/stood-still/sleep"
chmod +x "${work}/stood-still/date" "${work}/stood-still/sleep"
stood=$(adds "${soon}" stood-still)
PATH="${work}/stood-still:${PATH}" rode goes "riding ${stood:0:12}" \
  "a train is made where the clock doesn't pass its main" make "${stood}"
turns_taken=$(wc -l < "${work}/stood-still/slept")
played stood-still "a train is made where the clock doesn't pass its main"
stood_tip=$(made)
stood_at=$(git log -1 --format=%ct "${stood_tip}")
if ((stood_at != soon_at + 1 || turns_taken != 100)); then
  echo "FAIL and after a hundred turns it is dated a second past its" \
    "main: main ${soon_at}, the train ${stood_at}, the wait slept" \
    "${turns_taken} times" >&2
  failed=1
fi

# Last, since every train after it would be dated ahead too: a main
# whose clock is ahead dates the merge made onto it a second past
# itself, and git archives each file of a tip dated as the tip is. Laid so,
# every file would be newer than any build kept and cargo would build
# the whole anew at each landing; one dated behind a kept build would
# be answered for by it, unread. The tree is dated as it is laid.
turned=$(git ls-remote origin refs/heads/main | cut -f 1)
ahead=$(adds "${turned}" ahead)
rode goes "riding ${ahead:0:12}" "a train is made that a main dated ahead will move under" \
  make "${ahead}"
timely=$(made)
pass "${timely}"
GIT_COMMITTER_DATE="2524608000 +0000" moves "${turned}" > /dev/null
rode goes "which type-checked its every target for this machine" \
  "a train a main dated ahead moved under lands, made again" land "${timely}"
was_asked=$(sed -n '$p' "${work}/checked")
if [[ ${was_asked} != "${asks}"* ]]; then
  echo "FAIL the tree cargo is asked of is dated as it is laid, not as a" \
    "main dated ahead dates its tip: ${was_asked}" >&2
  failed=1
fi
# No merge of a train is dated as the main under it: `laid_on` tells
# a tip's own merges from that main by their one date, and until the
# change after 11 December 2026's eighth a tip made on a main dated
# at or ahead of the maker's clock was dated as it, so that main,
# taken out since, read as the tip's own merge and rode with it.
past=$(git ls-remote origin refs/heads/main | cut -f 1)
dated=$(git log -1 --format=%ct "${past}")
if ((dated != 2524608001)); then
  echo "FAIL a train made on a main dated ahead is dated a second past" \
    "it, never as it: ${dated}" >&2
  failed=1
fi

finish
