#!/usr/bin/env bash
# Proves the four commands a harness's guard asks, each against
# stand-ins: that a swap restarts the hosts where the version built
# changes what a host loads and nowhere else, and not there either
# where the hosts wait for their person and the two versions name one
# host generation; that it waits until the
# shell's mark has said away for its seconds; that a hold's line holds
# the versions it names until its cure; and that the reading after
# turns back a swap whose host fell and no other.
#
# Usage: harness-swap-test.sh RESTARTS AWAY HELD READ REACH HERE
#   RESTARTS, AWAY, HELD, READ  the four scripts
#   REACH                       the harness's scripts/host-reach.ts
#   HERE                        the command a host asks of the mark
# with node and git on the PATH, and the scripts' own tools where the
# scripts are given bare.
set -euo pipefail
shopt -s inherit_errexit

restarts=$1
away=$2
held=$3
reading=$4
reach=$5
here=$6
# Each by its path, as the account names them: a script run with its own
# tools alone finds neither by name.
node=$(command -v node)
git=$(command -v git)

scratch=$(mktemp -d)
trap 'rm -rf "${scratch}"' EXIT
said=${scratch}/said

# Run a command and hold it to its exit: expect CODE WHAT COMMAND...
expect() {
  local code=$1 what=$2 ended=0
  shift 2
  "$@" > "${scratch}/out" 2> "${said}" || ended=$?
  if [[ ${ended} != "${code}" ]]; then
    echo "${what}: ended ${ended}, not ${code}; it said:"
    cat "${said}"
    exit 1
  fi
}
# Hold what the last command said on stderr to some words.
says() {
  grep -qF -- "$1" "${said}" || {
    echo "it didn't say «$1» but:"
    cat "${said}"
    exit 1
  }
}

## Whether a swap restarts the hosts.

tree() {
  mkdir -p "$1/scripts" "$1/lib"
  cp "${reach}" "$1/scripts/host-reach.ts"
  printf 'import { a } from "../lib/a.ts";\nconsole.log(a);\n' > "$1/scripts/pi-host.ts"
  printf 'export const a = 1;\n' > "$1/lib/a.ts"
  printf 'export const unreached = 1;\n' > "$1/lib/unreached.ts"
  printf '{"name":"harness"}\n' > "$1/package.json"
  printf 'lockfileVersion: 9\n' > "$1/pnpm-lock.yaml"
}
swap() {
  rm -rf "${scratch}/from" "${scratch}/to"
  tree "${scratch}/from"
  tree "${scratch}/to"
}
asked() {
  PI_PACKAGES_FROM=${scratch}/from PI_PACKAGES_TO=${scratch}/to bash "${restarts}" "${1:-${node}}"
}

swap
expect 1 "two versions alike" asked
printf 'export const unreached = 2;\n' > "${scratch}/to/lib/unreached.ts"
expect 1 "a change to a file no host loads" asked
printf 'export const a = 2;\n' > "${scratch}/to/lib/a.ts"
expect 0 "a change to a module the host's program imports" asked
says "lib/a.ts"
swap
printf 'lockfileVersion: 10\n' > "${scratch}/to/pnpm-lock.yaml"
expect 0 "a change to the lockfile" asked
says "pnpm-lock.yaml"
swap
rm "${scratch}/to/lib/a.ts"
expect 0 "a module the version built lost" asked
swap
rm "${scratch}/from/scripts/host-reach.ts"
expect 2 "a version installed with no walk" asked
says "keeps no"
swap
expect 2 "a node that can't run" asked /no/such/node
swap
rm "${scratch}/to/scripts/pi-host.ts"
expect 0 "a version built with no host program" asked

# Where the hosts hold their own restart for their person, a swap that
# changes their code restarts nothing that person meets, unless the
# version built says its conversations need another host.
waited() {
  PI_PACKAGES_FROM=${scratch}/from PI_PACKAGES_TO=${scratch}/to \
    bash "${restarts}" "${node}" "${1:-hosts-wait}"
}
generations() {
  swap
  printf 'export const a = 2;\n' > "${scratch}/to/lib/a.ts"
  mkdir -p "${scratch}/from/host" "${scratch}/to/host"
  [[ -z $1 ]] || echo "$1" > "${scratch}/from/host/generation"
  [[ -z $2 ]] || echo "$2" > "${scratch}/to/host/generation"
}
generations 3 3
expect 1 "host code changed within one generation, where the hosts wait" waited
says "each host restarts once nobody is at the machine"
expect 0 "the same swap where the hosts don't wait" asked
generations 3 4
expect 0 "host code changed across two generations, where the hosts wait" waited
says "need a host of generation 4, not 3"
generations "" 1
expect 0 "a version installed from before generations" waited
says "generation 1, not unnamed"
generations 1 ""
expect 0 "a version built that names no generation" waited
generations 1 one
expect 0 "a version built whose generation is no number" waited
generations "" ""
expect 0 "two versions that name no generation" waited
swap
expect 1 "two versions alike, where the hosts wait" waited
rm "${scratch}/from/scripts/host-reach.ts"
expect 2 "a version installed with no walk, where the hosts wait" waited
swap
expect 2 "a word that isn't hosts-wait" waited hosts
says "say hosts-wait or nothing"

## Whether the person has stepped away.

runtime=${scratch}/runtime
mkdir -p "${runtime}"
marked() {
  XDG_RUNTIME_DIR=${runtime} bash "${away}" shell-away away 60
}
expect 0 "no mark" marked
says "is no file"
ln -s /dev/null "${runtime}/shell-away"
expect 0 "a mark that is a link" marked
rm "${runtime}/shell-away"
echo here > "${runtime}/shell-away"
touch -d '10 minutes ago' "${runtime}/shell-away"
expect 0 "a mark that says here" marked
says "says here, not away"
echo away > "${runtime}/shell-away"
expect 0 "a mark that turned away just now" marked
says "of 60"
touch -d '2 minutes ago' "${runtime}/shell-away"
expect 1 "a mark that has said away two minutes" marked
# A host asks the same of the mark by a command of its own name.
hosted() {
  XDG_RUNTIME_DIR=${runtime} "${here}" shell-away away 60
}
expect 1 "a host's ask of a mark that has said away two minutes" hosted
echo here > "${runtime}/shell-away"
expect 0 "a host's ask of a mark that says here" hosted
says "says here, not away"
unplaced() {
  env -u XDG_RUNTIME_DIR bash "${away}" shell-away away 60
}
expect 2 "an account with no runtime folder" unplaced

## Whether a hold stands.

repo=${scratch}/repo
mkdir -p "${repo}"
commit() {
  git -C "${repo}" -c user.name=someone -c user.email=someone@example.com \
    -c commit.gpgsign=false commit --quiet --allow-empty -m "$1"
  git -C "${repo}" rev-parse HEAD
}
git -C "${repo}" -c init.defaultBranch=main init --quiet
change=$(commit change)
between=$(commit between)
cure=$(commit cure)
holds=${scratch}/holds
hold() {
  PI_PACKAGES_TO_COMMIT=$1 PI_PACKAGES_MIRROR=${repo}/.git bash "${held}" "${holds}" "${git}"
}

expect 1 "no file of holds" hold "${between}"
printf '# nothing held\n\n' > "${holds}"
expect 1 "a file that says nothing" hold "${between}"
echo "every - DM2UB0 a sitting is open" > "${holds}"
expect 0 "a hold on every version" hold "${between}"
says "held by DM2UB0: a sitting is open"
echo "${change} ${cure} VV0WMB its cure is owed" > "${holds}"
expect 0 "a version that holds the change and not its cure" hold "${between}"
says "held by VV0WMB: its cure is owed"
expect 1 "a version that holds the cure too" hold "${cure}"
echo "${cure} - VV0WMB not yet" > "${holds}"
expect 1 "a version from before the commit held" hold "${between}"
expect 0 "a version that holds the commit held" hold "${cure}"
echo "ffffffffffffffffffffffffffffffffffffffff - someone a commit nobody has" > "${holds}"
expect 0 "a commit git can't place" hold "${between}"
says "can't place"
nowhere=ffffffffffffffffffffffffffffffffffffffff
echo "${change} ${nowhere} someone its cure hasn't landed" > "${holds}"
expect 0 "a cure git can't place yet" hold "${between}"
says "held by someone"
echo "${change:0:8} - someone a commit cut short" > "${holds}"
expect 0 "a line in no shape" hold "${between}"
says "is no hold"
rm "${holds}"
mkdir "${holds}"
expect 0 "a file that can't be read" hold "${between}"
says "can't be read"
rmdir "${holds}"

# A ref of the repository's that stops a commit for every machine.
stopped() {
  PI_PACKAGES_TO_COMMIT=$1 PI_PACKAGES_MIRROR=${repo}/.git \
    bash "${held}" "${holds}" "${git}" refs/judged/not
}
expect 1 "a ref that names nothing" stopped "${cure}"
git -C "${repo}" update-ref refs/judged/not "${between}"
expect 0 "a version that holds the commit the ref stops" stopped "${cure}"
says "refs/judged/not stops ${between:0:12}"
expect 0 "the very commit the ref stops" stopped "${between}"
expect 1 "a version from before the commit the ref stops" stopped "${change}"
expect 1 "a ref nobody asked of" hold "${cure}"
blob=$(git -C "${repo}" hash-object -w --stdin <<< "no commit")
git -C "${repo}" update-ref refs/judged/not "${blob}"
expect 0 "a ref that names no commit" stopped "${cure}"
says "which git can't place"
echo "every - DM2UB0 a sitting is open" > "${holds}"
git -C "${repo}" update-ref -d refs/judged/not
expect 0 "a line that holds with no ref standing" stopped "${cure}"
says "held by DM2UB0"
rm "${holds}"
unfetched() {
  PI_PACKAGES_FETCHED=no "$@"
}
expect 0 "a ref asked of a mirror this update couldn't fetch" unfetched stopped "${cure}"
says "wasn't fetched at this update"
expect 1 "no ref asked of a mirror this update couldn't fetch" unfetched hold "${cure}"
unread() {
  PI_PACKAGES_TO_COMMIT=$1 PI_PACKAGES_MIRROR=${scratch}/no-mirror \
    bash "${held}" "${holds}" "${git}" refs/judged/not
}
expect 0 "a ref asked of a mirror git can't read" unread "${cure}"
says "git can't read refs/judged/not"
ln -s "${scratch}/no-holds" "${holds}"
expect 0 "a file of holds that is a link leading nowhere" hold "${between}"
says "can't be read"
rm "${holds}"

# A harness that is a folder of its repository is named by the last
# commit that moved the folder, which a head seen later lies past.
mkdir "${repo}/harness"
moving() {
  echo "$1" > "${repo}/harness/file"
  git -C "${repo}" add harness/file
  commit "$1"
}
moved=$(moving moved)
past=$(commit past)
later=$(moving later)
in_folder() {
  PI_PACKAGES_FOLDER=harness "$@"
}
git -C "${repo}" update-ref refs/judged/not "${past}"
expect 0 "a ref that stops a head past the folder's version" in_folder stopped "${moved}"
says "refs/judged/not stops ${past:0:12}"
expect 1 "the same ref, of a package that is its whole repository" stopped "${moved}"
git -C "${repo}" update-ref refs/judged/not "${later}"
expect 1 "a ref that stops a head whose folder moved since" in_folder stopped "${moved}"
git -C "${repo}" update-ref -d refs/judged/not
echo "${past} ${later} DM2UB0 the head I read" > "${holds}"
expect 0 "a line that holds a head past the folder's version" in_folder hold "${moved}"
says "held by DM2UB0: the head I read (line 1 of"
expect 1 "the same line, once the version holds its cure" in_folder hold "${later}"
rm "${holds}"

## How the swap went for the hosts.

units=${scratch}/units
bin=${scratch}/bin
mkdir -p "${units}" "${bin}"
# systemd, as far as the reading asks it: how a unit stands, from a file
# named for it, and the failed units, from one file.
shell=$(command -v bash)
cat > "${bin}/systemctl" << EOF
#!${shell}
case "\$2" in
  show) cat "${units}/\$3" ;;
  list-units) cat "${units}/failed" ;;
  *) exit 64 ;;
esac
EOF
chmod +x "${bin}/systemctl"
stands() {
  printf 'ActiveState=%s\nMainPID=%s\nNRestarts=%s\n' "$2" "$3" "$4" > "${units}/$1"
}
read_as() {
  local word=$1 restarting=$2
  HARNESS_SWAP_SETTLES=0 HARNESS_SWAP_LOOKS=1 \
    PI_PACKAGES_BEFORE=${scratch}/before PI_PACKAGES_RESTARTS=${restarting} \
    bash "${reading}" "${bin}/systemctl" 2 pi-host-work-attended pi-host-work-background "${word}"
}
before() {
  stands pi-host-work-attended "${1:-active}" 10 0
  stands pi-host-work-background active 20 "${2:-0}"
  : > "${units}/failed"
  expect 0 "the reading before" read_as before no
  cp "${scratch}/out" "${scratch}/before"
}

before
grep -qx 'pi-host-work-attended active 10 0' "${scratch}/before" || {
  echo "the reading before said:"
  cat "${scratch}/before"
  exit 1
}
expect 0 "hosts as they were, after a swap that restarts none" read_as after no
stands pi-host-work-attended active 11 0
stands pi-host-work-background active 21 0
expect 0 "hosts on new processes, after a swap that restarts them" read_as after yes
before
expect 0 "hosts that have not restarted yet" read_as after yes
says "2 of 2 hosts have not restarted yet"
stands pi-host-work-background inactive 0 0
expect 1 "a host that stays down" read_as after yes
says "pi-host-work-background is inactive"
stands pi-host-work-background active 22 1
expect 1 "a host systemd restarted" read_as after yes
says "systemd restarted pi-host-work-background 1 times"
stands pi-host-work-background failed 0 0
expect 1 "a host whose unit failed" read_as after yes
says "pi-host-work-background has failed"
# A host caught between its stop and its start is neither down nor up.
for state in deactivating activating; do
  stands pi-host-work-attended active 11 0
  stands pi-host-work-background "${state}" 0 0
  expect 2 "a host still ${state} at the end" read_as after yes
  says "pi-host-work-background is still ${state}"
done
# systemd's count goes back to nothing as a host starts itself anew, so
# a count from before the swap hides no crash after it.
before active 2
stands pi-host-work-attended active 11 0
stands pi-host-work-background active 21 0
expect 0 "a host that started anew from a count of two" read_as after yes
stands pi-host-work-background active 22 1
expect 1 "a host that fell once it had started anew" read_as after yes
says "systemd restarted pi-host-work-background 1 times since it started anew"
before
echo "pi-conversation-1.service loaded failed failed A conversation" > "${units}/failed"
expect 2 "a pi unit that failed since" read_as after no
says "failed since the swap: pi-conversation-1.service"
expect 0 "the reading before, with that unit failed" read_as before no
cp "${scratch}/out" "${scratch}/before"
expect 0 "a pi unit that had failed before the swap" read_as after no
stands pi-host-work-background deactivating 20 0
expect 2 "the reading before, with a host between a stop and a start" read_as before no
says "pi-host-work-background is deactivating now"
before inactive
stands pi-host-work-attended inactive 0 0
expect 0 "a host that wasn't active before" read_as after no
before
rm "${units}/pi-host-work-attended"
expect 2 "a unit systemd can't say" read_as after no
before
expect 2 "a word that is neither" read_as during no
