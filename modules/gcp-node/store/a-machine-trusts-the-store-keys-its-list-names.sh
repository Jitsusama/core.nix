# shellcheck shell=bash
# Root's reader of the store keys a machine trusts
# (store-keys-trusted.sh, $1), against stand-ins for systemctl and
# sync: it writes one line of the keys the list's folder holds, each a
# file named for its key and holding that key's one public line, with
# a newline after it or none, starts the Nix daemon again only when
# the line changed, and at the run after one that couldn't; leaves
# out a key a file in the dropped folder names, for good, and every
# file that isn't such a line; and adds no key where the list isn't
# there, can't be listed, holds a file that can't be read or more
# files than it may, or stands beside no folder of drops, or that
# folder can't be listed or holds too many, while a key dropped then
# still leaves what it trusted.
set -o errexit
set -o nounset
set -o pipefail

source=$1
here=${PWD}
fail() {
  echo "the reader of the store keys a machine trusts $1" >&2
  [[ -z "${2-}" ]] || printf '%s\n' "$2" >&2
  exit 1
}

mkdir -p bin
cat >bin/sync <<EOF
#!${BASH}
printf 'sync %s\n' "\$*" >>"${here}/calls"
EOF
# systemctl, written down with the line trusted as it was called; it
# fails when ./restart-fails is there.
cat >bin/systemctl <<EOF
#!${BASH}
printf 'systemctl %s [%s]\n' "\$*" "\$(<"${here}/state/trusted.conf")" >>"${here}/calls"
[[ ! -e "${here}/restart-fails" ]]
EOF
chmod +x bin/sync bin/systemctl

# The reader as root's unit runs it, given what own-key.nix gives it.
reads() {
  : >calls
  set +o errexit
  PATH="${here}/bin:${PATH}" systemctl="${here}/bin/systemctl" from="${here}/list/run-keys" \
    dropped="${here}/list/run-keys-dropped" folder="${here}/state" most=4 \
    "${BASH}" "${source}" >out 2>&1
  rc=$?
  set -o errexit
}
half=0123456789abcdefghijklmnopqrstuvwxyzABCDEFG=
other=ABCDEFG0123456789abcdefghijklmnopqrstuvwxyz=
fresh() {
  chmod -R u+rwx list 2>/dev/null || true
  rm -rf list state restart-fails
  mkdir -p list/run-keys list/run-keys-dropped
  printf '%s\n' "first-run-store-1:${half}" >list/run-keys/first-run-store-1
  printf '%s\n' "second-run-store-12:${other}" >list/run-keys/second-run-store-12
}
first="extra-trusted-public-keys = first-run-store-1:${half}"
second="extra-trusted-public-keys = second-run-store-12:${other}"
both="${first} second-run-store-12:${other}"
# How many times the last run started the daemon again, in `starts`.
started() {
  starts=$(grep -c '^systemctl ' calls) || true
}
# stands WHAT: the two keys stand trusted as they were, nothing started.
stands() {
  [[ "$(<state/trusted.conf)" == "${both}" ]] || fail "changed what is trusted ${1}" "$(<state/trusted.conf)"
  started
  [[ ${starts} == 0 ]] || fail "started the daemon again ${1}" "$(<calls)"
}
# trusts LINE WHAT: LINE is trusted now, the daemon started again once.
trusts() {
  [[ "$(<state/trusted.conf)" == "$1" ]] || fail "$2" "$(<state/trusted.conf)"
  started
  [[ ${starts} == 1 ]] || fail "didn't start the daemon again once: $2" "$(<calls)"
}

# No list: nothing is written, and that is no failure.
fresh
rm -r list
reads
[[ ${rc} == 0 && ! -e state ]] || fail "ended ${rc} or wrote something with no list there" "$(<out)"

# The list's keys become one line, and the daemon starts again once.
fresh
reads
[[ ${rc} == 0 ]] || fail "ended ${rc} at a list of two keys" "$(<out)"
[[ "$(<state/trusted.conf)" == "${both}" ]] || fail "wrote another line" "$(<state/trusted.conf)"
is=$(stat -c %a state/trusted.conf)
[[ ${is} == 644 ]] || fail "left its line other than 0644"
said=$(grep '^systemctl ' calls) || true
[[ "${said}" == "systemctl try-restart nix-daemon.service [${both}]" ]] ||
  fail "didn't start the daemon again once, after its line lay" "$(<calls)"
left=$(find state -name '*.writing' -o -name '*.unread')
[[ -z "${left}" ]] || fail "left a half-done run's files"
reads
[[ ${rc} == 0 ]] || fail "ended ${rc} at the same list again" "$(<out)"
stands "at the same list again"

# A list that is gone or can't be listed keeps the last.
mv list/run-keys aside
reads
[[ ${rc} == 0 ]] || fail "ended ${rc} with the list gone" "$(<out)"
stands "with the list gone"
mv aside list/run-keys
if [[ ${EUID} != 0 ]]; then
  chmod a-r list/run-keys
  reads
  chmod u+r list/run-keys
  [[ ${rc} == 1 ]] || fail "ended ${rc} at a list it couldn't list, not 1" "$(<out)"
  stands "at a list it couldn't list"
  # So does a key's file that can't be read, which adds no key.
  printf '%s\n' "third-run-store-1:${half}" >list/run-keys/third-run-store-1
  chmod a-r list/run-keys/first-run-store-1
  reads
  chmod u+r list/run-keys/first-run-store-1
  [[ ${rc} == 1 ]] || fail "ended ${rc} at a key's file it couldn't read, not 1" "$(<out)"
  grep -q "first-run-store-1 couldn't be read" out || fail "didn't say the file it couldn't read" "$(<out)"
  stands "at a key's file it couldn't read"
  rm list/run-keys/third-run-store-1
fi
# As many files as it may hold are taken; one more and none is added.
for n in 3 4; do
  printf '%s\n' "more-${n}-store-1:${half}" >"list/run-keys/more-${n}-store-1"
done
reads
four="${first} more-3-store-1:${half} more-4-store-1:${half} second-run-store-12:${other}"
[[ ${rc} == 0 ]] || fail "ended ${rc} at a list of as many files as it may hold" "$(<out)"
trusts "${four}" "didn't take a list of as many files as it may hold"
printf '%s\n' "more-5-store-1:${half}" >list/run-keys/more-5-store-1
reads
[[ ${rc} == 1 ]] || fail "ended ${rc} at a list of five files where four may be, not 1" "$(<out)"
started
[[ "$(<state/trusted.conf)" == "${four}" && ${starts} == 0 ]] ||
  fail "changed what is trusted at a list of more files than it may hold" "$(<state/trusted.conf)"
# A key dropped while the list can't be taken leaves what was trusted
# all the same.
: >list/run-keys-dropped/more-3-store-1
reads
[[ ${rc} == 1 ]] || fail "ended ${rc} at a drop beside a list too long to take, not 1" "$(<out)"
trusts "${first} more-4-store-1:${half} second-run-store-12:${other}" \
  "still trusts a key dropped while the list was too long to take"
rm list/run-keys/more-*
rm list/run-keys-dropped/more-3-store-1
reads
[[ ${rc} == 0 ]] || fail "ended ${rc} once the list was short enough again" "$(<out)"
trusts "${both}" "didn't take the list again once it was short enough"
mv list/run-keys aside
: >list/run-keys-dropped/second-run-store-12
reads
[[ ${rc} == 0 ]] || fail "ended ${rc} at a drop with the list gone, not 0" "$(<out)"
trusts "${first}" "still trusts a key dropped while the list was gone"
mv aside list/run-keys

# The folder of drops is part of the list: without it no key is added,
# on a machine that trusts none yet and on one that does, and so where
# it can't be listed or holds more files than it may.
fresh
rm -r list/run-keys-dropped
reads
[[ ${rc} == 1 && ! -e state/trusted.conf ]] ||
  fail "ended ${rc} or trusted a key with no folder of drops beside the list" "$(<out)"
grep -q "isn't there beside the list" out || fail "didn't say the folder of drops was missing" "$(<out)"
fresh
reads
rm -r list/run-keys-dropped
printf '%s\n' "third-run-store-1:${half}" >list/run-keys/third-run-store-1
reads
[[ ${rc} == 1 ]] || fail "ended ${rc} with its folder of drops gone, not 1" "$(<out)"
stands "with its folder of drops gone"
mkdir list/run-keys-dropped
if [[ ${EUID} != 0 ]]; then
  chmod a-r list/run-keys-dropped
  reads
  chmod u+r list/run-keys-dropped
  [[ ${rc} == 1 ]] || fail "ended ${rc} at drops it couldn't list, not 1" "$(<out)"
  stands "at drops it couldn't list"
fi
for n in 1 2 3 4 5; do
  : >"list/run-keys-dropped/gone-${n}-store-1"
done
reads
[[ ${rc} == 1 ]] || fail "ended ${rc} at five drops where four may be, not 1" "$(<out)"
stands "at more drops than it may hold"
rm list/run-keys-dropped/gone-5-store-1
reads
[[ ${rc} == 0 ]] || fail "ended ${rc} at as many drops as it may hold" "$(<out)"
trusts "${both} third-run-store-1:${half}" "didn't take the list at as many drops as it may hold"

# What isn't the one public line of the key it is named for is left
# out, and the keys beside it stand.
fresh
reads
printf '%s\n' "first-run-store-1:${half}" >list/run-keys/first-run
printf '%s\n' "first-run-store-1:${half}" >list/run-keys/third-run-store-1
reads
[[ ${rc} == 0 ]] || fail "ended ${rc} at a list with two files that are no key's" "$(<out)"
stands "by a file not named as a key and one holding another key's line"
grep -q 'first-run isn.t named as' out || fail "didn't say the file not named as a key" "$(<out)"
grep -q 'third-run-store-1 isn.t the one public line' out || fail "didn't say the file of another key's line" "$(<out)"
rm list/run-keys/first-run list/run-keys/third-run-store-1
wrong() { # wrong WHAT: the file third-run-store-1, as laid, adds nothing
  reads
  [[ ${rc} == 0 ]] || fail "ended ${rc} at ${1}" "$(<out)"
  stands "by ${1}"
  rm -rf list/run-keys/third-run-store-1
}
printf '%s\n%s\n' "third-run-store-1:${half}" "fourth-run-store-1:${half}" >list/run-keys/third-run-store-1
wrong "a file of two lines"
printf '%s\n' "third-run-store-1:${half} fourth-run-store-1:${half}" >list/run-keys/third-run-store-1
wrong "a line of two keys"
printf '%s\n' "third-run-store-1:${half%=}" >list/run-keys/third-run-store-1
wrong "a public half with no end"
printf '%s\n' "third-run-store-1:${half:1}" >list/run-keys/third-run-store-1
wrong "a public half too short"
: >list/run-keys/third-run-store-1
wrong "an empty file"
mkdir list/run-keys/third-run-store-1
reads
grep -q "third-run-store-1 isn't a file" out || fail "read a folder as a key's file" "$(<out)"
wrong "a folder"
printf '%s\n\n' "third-run-store-1:${half}" >list/run-keys/third-run-store-1
wrong "a key's line with an empty line after it"
printf '%s%s\n' "third-run-store-1:${half}" "$(printf 'A%.0s' {1..200})" >list/run-keys/third-run-store-1
wrong "a line longer than a key's"
# A key's line with no newline after it, as a guest attribute gives
# it, is a key's line.
printf '%s' "third-run-store-1:${half}" >list/run-keys/third-run-store-1
reads
[[ ${rc} == 0 ]] || fail "ended ${rc} at a key's line with no newline after it" "$(<out)"
trusts "${both} third-run-store-1:${half}" "left out a key's line with no newline after it"

# A dropped key is trusted no longer, the daemon started again, and it
# stays out though its drop goes.
fresh
reads
: >list/run-keys-dropped/first-run-store-1
reads
[[ ${rc} == 0 ]] || fail "ended ${rc} at a dropped key" "$(<out)"
trusts "${second}" "still trusts a dropped key"
rm list/run-keys-dropped/first-run-store-1
reads
started
[[ ${rc} == 0 && "$(<state/trusted.conf)" == "${second}" && ${starts} == 0 ]] ||
  fail "trusts a dropped key again once its drop is out of sight" "$(<state/trusted.conf)"
grep -q "first-run-store-1 is a dropped key's" out || fail "didn't say the listed key it leaves out as dropped" "$(<out)"
rm list/run-keys/second-run-store-12
reads
[[ ${rc} == 0 && "$(<state/trusted.conf)" == "extra-trusted-public-keys =" ]] ||
  fail "wrote other than no key for a list of none it trusts" "$(<state/trusted.conf)"

# A daemon it couldn't start again is started again at the next run.
fresh
: >restart-fails
reads
[[ ${rc} != 0 ]] || fail "ended 0 with the daemon not started again"
rm restart-fails
reads
started
[[ ${rc} == 0 && ${starts} == 1 ]] || fail "never started the daemon again after a run that couldn't" "$(<calls)"
echo "a machine trusts the store keys its list names, and none that is dropped or misshapen"
