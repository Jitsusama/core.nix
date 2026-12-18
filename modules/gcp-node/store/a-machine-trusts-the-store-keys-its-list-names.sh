# shellcheck shell=bash
# Root's reader of the store keys a machine trusts
# (store-keys-trusted.sh, $1), against stand-ins for systemctl and
# sync: it writes one line of the keys the list's folder holds, each a
# file named for its key and holding that key's one public line,
# starts the Nix daemon again only when the line changed, and at the
# run after one that couldn't; leaves out a key a file in the dropped
# folder names, for good, and every file that isn't such a line; and
# changes nothing where the list isn't there, can't be listed or holds
# more files than it may.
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

# The reader as root's unit runs it, given what nixos.nix gives it.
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
  mkdir -p list/run-keys
  printf '%s\n' "first-run-store-1:${half}" >list/run-keys/first-run-store-1
  printf '%s\n' "second-run-store-12:${other}" >list/run-keys/second-run-store-12
}
both="extra-trusted-public-keys = first-run-store-1:${half} second-run-store-12:${other}"
second="extra-trusted-public-keys = second-run-store-12:${other}"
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

# A list that is gone, can't be listed or holds too many keeps the last.
mv list aside
reads
[[ ${rc} == 0 ]] || fail "ended ${rc} with the list gone" "$(<out)"
stands "with the list gone"
mv aside list
chmod a-r list/run-keys
reads
chmod u+r list/run-keys
if [[ ${EUID} != 0 ]]; then
  [[ ${rc} == 1 ]] || fail "ended ${rc} at a list it couldn't list, not 1" "$(<out)"
  stands "at a list it couldn't list"
fi
for n in 3 4 5; do
  printf '%s\n' "more-${n}-store-1:${half}" >"list/run-keys/more-${n}-store-1"
done
reads
[[ ${rc} == 1 ]] || fail "ended ${rc} at a list of five files where four may be, not 1" "$(<out)"
stands "at a list of more files than it may hold"
rm list/run-keys/more-*

# What isn't the one public line of the key it is named for is left
# out, and the keys beside it stand.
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

# A dropped key is trusted no longer, the daemon started again, and it
# stays out though its drop goes or can't be seen.
mkdir list/run-keys-dropped
: >list/run-keys-dropped/first-run-store-1
reads
[[ ${rc} == 0 && "$(<state/trusted.conf)" == "${second}" ]] ||
  fail "still trusts a dropped key" "$(<state/trusted.conf)"
started
[[ ${starts} == 1 ]] || fail "didn't start the daemon again as a key was dropped" "$(<calls)"
rm -r list/run-keys-dropped
reads
started
[[ ${rc} == 0 && "$(<state/trusted.conf)" == "${second}" && ${starts} == 0 ]] ||
  fail "trusts a dropped key again once its drop is out of sight" "$(<state/trusted.conf)"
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
