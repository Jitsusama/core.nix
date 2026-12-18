# shellcheck shell=bash
# Root's reader of the store keys a machine trusts
# (store-keys-trusted.sh, $1), against stand-ins for systemctl and
# sync, with the signer of a list's lines as a repository is given
# it (line-signer.nix, $2) and the real openssl ($3) both run by: it
# writes one line of
# the keys the list's folder holds, each a file named for its key and
# holding that key's one public line, with a newline after it or
# none, and signed beside it by a key it is given the public half of;
# takes no line that is unsigned, signed by a key it isn't given, by
# another key under a given key's name, over another line or over the
# line alone, or whose signature is misshapen or a link, and trusts
# such a key no longer where it did, whatever it weighed before or
# after it; takes no misshapen line though the signer's key signed
# what it holds; keeps a key trusted before only where the signers
# it is given now weighed it; leaves its work nowhere; starts the
# Nix daemon again only when
# the line changed, and at the run after one that couldn't; leaves
# out a key a file in the dropped folder names, for good, and every
# file that isn't such a line; and adds no key where the list isn't
# there or holds no file, can't be listed, holds a file that can't be
# read or more files than it may, or a signature that can't be read
# or weighed, or on a machine that trusts a key no folder of
# signatures, or stands beside no folder of
# drops, or that folder can't be listed or holds too many, while a
# key dropped then still leaves what it trusted, found by its own
# name and written before the list is read; and trusts no key of the
# list while a mark it is given doesn't lie. The signer itself signs
# one line of a machine's own key and nothing else, with a key as Nix
# writes one that is a plain file.
set -o errexit
set -o nounset
set -o pipefail

source=$1
signs=$2
openssl=$3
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
# head, which fails when ./head-fails is there, keeping the line
# trusted as it was called.
realHead=$(command -v head)
cat >bin/head <<EOF
#!${BASH}
if [[ -e "${here}/head-fails" ]]; then
  cat "${here}/state/trusted.conf" >"${here}/at-read"
  exit 1
fi
exec "${realHead}" "\$@"
EOF
chmod +x bin/sync bin/systemctl bin/head

# makes NAME: a key as Nix writes one, made by openssl: its secret
# half in keys/NAME, its public line in keys/NAME.public.
mkdir -p keys
makes() {
  local half whole
  "${openssl}" genpkey -algorithm ed25519 -outform DER -out "keys/$1.der"
  "${openssl}" pkey -inform DER -in "keys/$1.der" -pubout -outform DER | tail -c 32 >"keys/$1.half"
  half=$(base64 -w 0 "keys/$1.half")
  whole=$(tail -c 32 "keys/$1.der" | cat - "keys/$1.half" | base64 -w 0)
  printf '%s:%s\n' "$1" "${whole}" >"keys/$1"
  printf '%s:%s\n' "$1" "${half}" >"keys/$1.public"
}
# The list's signer, a second key the machine carries too, and one it
# doesn't; then that last one's secret under the signer's name.
makes list-signer-1
makes list-signer-2
makes stranger-1
stranger=$(<keys/stranger-1)
printf 'list-signer-1:%s\n' "${stranger#*:}" >keys/forger
carried="$(<keys/list-signer-1.public) $(<keys/list-signer-2.public)"
# signature KEY LINE: the signature of LINE by keys/KEY, as the
# signer prints it.
signature() {
  "${signs}" "keys/$1" "$2" ||
    fail "is tested with a signer that signed nothing for $2"
}
# oversigns FILE AS: lays as the signature AS the signer's own, made
# by openssl, over the said word and whatever the reader would weigh
# of FILE, so a file that is no key's line is kept out by its shape
# alone.
oversigns() {
  local held
  held=$(head -c 201 -- "$1" && printf .)
  held=${held%.}
  printf 'store-key-line-1;%s' "${held%$'\n'}" >weighed
  {
    printf '%s:' list-signer-1
    "${openssl}" pkeyutl -sign -keyform DER -inkey keys/list-signer-1.der -rawin -in weighed | base64 -w 0
    printf '\n'
  } >"$2"
}

# The reader as root's unit runs it, given what own-key.nix gives it,
# its work laid under ./work, where a run leaves nothing.
weigher=${openssl}
mkdir -p work
works=${here}/work
reads() {
  : >calls
  set +o errexit
  PATH="${here}/bin:${PATH}" TMPDIR="${works}" systemctl="${here}/bin/systemctl" openssl="${weigher}" \
    from="${here}/list/run-keys" dropped="${here}/list/run-keys-dropped" \
    signed="${here}/list/run-keys-signed" signers="${carried}" folder="${here}/state" most=4 \
    only="${mark}" "${BASH}" "${source}" >out 2>&1
  rc=$?
  set -o errexit
  left=$(ls -A -- work)
  [[ -z "${left}" ]] || fail "left its work behind it" "${left}"
}
# The mark the list is believed by; none, as on a machine that names
# none, until a case below names one.
mark=
half=0123456789abcdefghijklmnopqrstuvwxyzABCDEFG=
other=ABCDEFG0123456789abcdefghijklmnopqrstuvwxyz=
# Every line a case below lays as a key's, signed once by the list's
# signer and laid beside the list at each fresh start; a signature
# whose line isn't in the list is never read.
mkdir -p proofs
for line in "first-run-store-1:${half}" "second-run-store-12:${other}" "third-run-store-1:${half}" \
  "fourth-run-store-1:${half}" "more-3-store-1:${half}" "more-4-store-1:${half}" \
  "more-5-store-1:${half}"; do
  signature list-signer-1 "${line}" >"proofs/${line%%:*}"
done
fresh() {
  chmod -R u+rwx list 2>/dev/null || true
  rm -rf list state restart-fails head-fails at-read
  mkdir -p list/run-keys list/run-keys-dropped
  cp -r proofs list/run-keys-signed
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

# A list that is gone, holds no file or can't be listed keeps the
# last, and is a fault on a machine that trusts a key of it.
mv list/run-keys aside
reads
[[ ${rc} == 1 ]] || fail "ended ${rc} with the list gone from a machine that trusts its keys, not 1" "$(<out)"
grep -q "run-keys isn't there, on a machine that trusts" out || fail "didn't say its list was gone" "$(<out)"
stands "with the list gone"
mkdir list/run-keys
reads
[[ ${rc} == 1 ]] || fail "ended ${rc} at a list of no file on a machine that trusts its keys, not 1" "$(<out)"
grep -q 'run-keys holds no file, on a machine that trusts' out || fail "didn't say its list held no file" "$(<out)"
stands "at a list of no file"
rmdir list/run-keys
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
[[ ${rc} == 1 ]] || fail "ended ${rc} at a drop with the list gone, not 1" "$(<out)"
trusts "${first}" "still trusts a key dropped while the list was gone"
mv aside list/run-keys
# A list of no file on a machine that trusts none yet is no fault,
# and nothing is written.
fresh
rm list/run-keys/*
reads
[[ ${rc} == 0 && ! -e state/trusted.conf ]] ||
  fail "ended ${rc} or wrote something at a list of no file on a machine that trusts none" "$(<out)"
# A dropped key leaves what is trusted before the list is read, so a
# list that fails or hangs at a file keeps it no longer.
fresh
reads
: >list/run-keys-dropped/first-run-store-1
: >head-fails
reads
[[ ${rc} == 1 ]] || fail "ended ${rc} at a list whose file couldn't be read, not 1" "$(<out)"
[[ "$(<at-read)" == "${second}" ]] ||
  fail "still trusted a dropped key while it read the list" "$(<at-read)"
trusts "${second}" "still trusts a key dropped beside a list it couldn't read"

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
for n in 1 2 3 4; do
  : >"list/run-keys-dropped/gone-${n}-store-1"
done
reads
[[ ${rc} == 0 ]] || fail "ended ${rc} at as many drops as it may hold" "$(<out)"
trusts "${both} third-run-store-1:${half}" "didn't take the list at as many drops as it may hold"
: >list/run-keys-dropped/gone-5-store-1
printf '%s\n' "fourth-run-store-1:${half}" >list/run-keys/fourth-run-store-1
reads
[[ ${rc} == 1 ]] || fail "ended ${rc} at five drops where four may be, not 1" "$(<out)"
started
[[ "$(<state/trusted.conf)" == "${both} third-run-store-1:${half}" && ${starts} == 0 ]] ||
  fail "changed what is trusted at more drops than it may hold" "$(<state/trusted.conf)"
# The drop of a key it trusts is found by that key's name all the
# same, so no number of drops keeps a dropped key trusted.
: >list/run-keys-dropped/first-run-store-1
reads
[[ ${rc} == 1 ]] || fail "ended ${rc} at six drops where four may be, not 1" "$(<out)"
trusts "${second} third-run-store-1:${half}" \
  "still trusts a key whose drop lies among more drops than it may list"

# What isn't the one public line of the key it is named for is left
# out, and the keys beside it stand.
fresh
reads
printf '%s\n' "first-run-store-1:${half}" >list/run-keys/first-run
printf '%s\n' "first-run-store-1:${half}" >list/run-keys/third-run-store-1
oversigns list/run-keys/first-run list/run-keys-signed/first-run
oversigns list/run-keys/third-run-store-1 list/run-keys-signed/third-run-store-1
reads
[[ ${rc} == 0 ]] || fail "ended ${rc} at a list with two files that are no key's" "$(<out)"
stands "by a file not named as a key and one holding another key's line"
grep -q 'first-run isn.t named as' out || fail "didn't say the file not named as a key" "$(<out)"
grep -q 'third-run-store-1 isn.t the one public line' out || fail "didn't say the file of another key's line" "$(<out)"
rm list/run-keys/first-run list/run-keys/third-run-store-1
# wrong WHAT: the file third-run-store-1, as laid, adds nothing,
# though the signer's key signed what it holds.
wrong() {
  [[ ! -f list/run-keys/third-run-store-1 ]] ||
    oversigns list/run-keys/third-run-store-1 list/run-keys-signed/third-run-store-1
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
cp proofs/third-run-store-1 list/run-keys-signed/third-run-store-1
reads
[[ ${rc} == 0 ]] || fail "ended ${rc} at a key's line with no newline after it" "$(<out)"
trusts "${both} third-run-store-1:${half}" "left out a key's line with no newline after it"

# A line is taken only by its signature. unsigned WHAT: the first
# key, whose signature was just laid as WHAT, is trusted no longer,
# the second still is, and it is said, as no fault.
unsigned() {
  reads
  [[ ${rc} == 0 ]] || fail "ended ${rc} at ${1}" "$(<out)"
  [[ "$(<state/trusted.conf)" == "${second}" ]] || fail "trusts a key by ${1}" "$(<state/trusted.conf)"
  grep -q 'first-run-store-1.*left out' out || fail "didn't say the key it left out by ${1}" "$(<out)"
}
proof=list/run-keys-signed/first-run-store-1
# None beside it: on a machine that trusts no key yet, and on one
# that trusted it, which starts the daemon again once for it.
fresh
rm "${proof}"
unsigned "a line with no signature beside it"
grep -q 'first-run-store-1 has no signature' out || fail "didn't say a line had no signature" "$(<out)"
fresh
reads
rm "${proof}"
reads
trusts "${second}" "still trusts a key whose signature is gone"
cp proofs/first-run-store-1 "${proof}"
reads
trusts "${both}" "didn't take a key again once its signature was back"
# No folder of signatures at all: no key, and no fault on a machine
# that trusts none. On one that trusts a key by a signature it is
# the list out of sight: a fault, and the keys trusted stay.
fresh
rm -r list/run-keys-signed
reads
[[ ${rc} == 0 && "$(<state/trusted.conf)" == "extra-trusted-public-keys =" ]] ||
  fail "ended ${rc} or trusts a key of a list with no signatures" "$(<out)"
fresh
reads
mv list/run-keys-signed aside-signed
reads
[[ ${rc} == 1 ]] || fail "ended ${rc} with its folder of signatures gone, not 1" "$(<out)"
grep -q "run-keys-signed isn't there beside the list" out ||
  fail "didn't say its folder of signatures was gone" "$(<out)"
stands "with its folder of signatures gone"
mv aside-signed list/run-keys-signed
# A signature that is a link, to the very signature, is no file of
# the list; nor is a key's file that is a link to the key's line.
fresh
rm "${proof}"
ln -s "${here}/proofs/first-run-store-1" "${proof}"
unsigned "a link for a signature"
fresh
printf '%s\n' "first-run-store-1:${half}" >aside-line
rm list/run-keys/first-run-store-1
ln -s "${here}/aside-line" list/run-keys/first-run-store-1
unsigned "a link for a key's line"
# A signature that doesn't verify takes its own key away and no
# other's, weighed after a good one as before one.
fresh
cp proofs/first-run-store-1 list/run-keys-signed/second-run-store-12
reads
[[ ${rc} == 0 && "$(<state/trusted.conf)" == "${first}" ]] ||
  fail "ended ${rc} or took a key by another line's signature, weighed after a good one" "$(<state/trusted.conf)"
# Another line's signature, by the same signer.
fresh
cp proofs/second-run-store-12 "${proof}"
unsigned "another line's signature"
# The signature of the same name under another public half.
fresh
signature list-signer-1 "first-run-store-1:${other}" >"${proof}"
unsigned "the signature of another key under its name"
# By a key the machine isn't given, and by that key under the name of
# one it is.
fresh
signature stranger-1 "first-run-store-1:${half}" >"${proof}"
unsigned "a signature by a key it isn't given"
grep -q 'is by stranger-1, a key this machine carries no public half of' out ||
  fail "didn't say whose signature it couldn't weigh" "$(<out)"
fresh
signature forger "first-run-store-1:${half}" >"${proof}"
grep -q '^list-signer-1:' "${proof}" || fail "is tested with a forgery not under the signer's name"
unsigned "another key's signature under its signer's name"
# Over the line alone, with nothing before it to say what is signed.
fresh
printf '%s' "first-run-store-1:${half}" >bare
{
  printf '%s:' list-signer-1
  "${openssl}" pkeyutl -sign -keyform DER -inkey keys/list-signer-1.der -rawin -in bare | base64 -w 0
  printf '\n'
} >"${proof}"
[[ "$(<"${proof}")" =~ ^list-signer-1:[A-Za-z0-9+/]{86}==$ ]] ||
  fail "is tested with no signature over the line alone" "$(<"${proof}")"
unsigned "its signer's signature over the line alone"
# What isn't one signature's line.
misshapen() { # misshapen WHAT: the signature, as laid, takes no key
  unsigned "${1}"
  grep -q "first-run-store-1 isn't one signature's line" out ||
    fail "didn't say ${1} was no signature's line" "$(<out)"
  rm -rf "${proof}"
}
fresh
good=$(<proofs/first-run-store-1)
: >"${proof}"
misshapen "an empty signature"
printf '%s\n%s\n' "${good}" "${good}" >"${proof}"
misshapen "a signature of two lines"
printf '%s\n\n' "${good}" >"${proof}"
misshapen "a signature with an empty line after it"
printf '%s\n' "${good%==}" >"${proof}"
misshapen "a signature with no end"
printf '%s\n' "${good#*:}" >"${proof}"
misshapen "a signature that names no signer"
printf '%s %s\n' "${good}" "${good}" >"${proof}"
misshapen "two signatures on a line"
printf '%s%s\n' "${good}" "$(printf 'A%.0s' {1..300})" >"${proof}"
misshapen "a signature longer than one"
mkdir "${proof}"
unsigned "a folder for a signature"
rmdir "${proof}"
# A signature with no newline after it is one, and so is one by the
# second key the machine is given.
printf '%s' "${good}" >"${proof}"
reads
trusts "${both}" "left out a key whose signature has no newline after it"
signature list-signer-2 "first-run-store-1:${half}" >"${proof}"
reads
[[ ${rc} == 0 ]] || fail "ended ${rc} at a signature by the second key it is given" "$(<out)"
stands "by a signature of the second key it is given"
# Given no signer's key, it takes no line.
fresh
keep=${carried}
carried=
reads
[[ ${rc} == 0 && "$(<state/trusted.conf)" == "extra-trusted-public-keys =" ]] ||
  fail "ended ${rc} or trusts a key with no signer's key given" "$(<out)"
# Said once, and of no line by itself.
grep -q "is given no signer's key, so it takes none of the 2 files" out ||
  fail "didn't say it is given no signer's key" "$(<out)"
! grep -q 'left out' out || fail "said each line it left out with no signer's key given" "$(<out)"
# Nor by a word that is no key's public line, on a machine that
# trusts none.
fresh
carried="list-signer-1:short= $(cut -d: -f2 keys/list-signer-1.public)"
reads
[[ ${rc} == 0 && "$(<state/trusted.conf)" == "extra-trusted-public-keys =" ]] ||
  fail "ended ${rc} or trusts a key by a signer's line that is no key's" "$(<out)"
carried=${keep}

# A key trusted before is kept through a list that can't be taken
# only where the signers given now weighed it. unweighed WHAT: the
# list is too long to take, and the machine trusts no key by WHAT.
unweighed() {
  for n in 3 4 5; do
    printf '%s\n' "more-${n}-store-1:${half}" >"list/run-keys/more-${n}-store-1"
  done
  reads
  [[ ${rc} == 1 ]] || fail "ended ${rc} at a list too long to take, not 1" "$(<out)"
  trusts "extra-trusted-public-keys =" "kept, at a list it couldn't take, a key trusted by ${1}"
  grep -q "weren't weighed by the signers this machine carries now" out ||
    fail "didn't say it trusts no longer the keys of ${1}" "$(<out)"
  rm list/run-keys/more-*
  reads
  [[ ${rc} == 0 ]] || fail "ended ${rc} at the list once it could be taken" "$(<out)"
  trusts "${both}" "didn't take the list's keys again by their signatures, after ${1}"
}
# As a reader that weighed nothing left its line: no word of who
# weighed it.
fresh
mkdir state
printf '%s\n' "${both}" >state/trusted.conf
unweighed "a reader that weighed nothing"
# With the signers changed since: one fewer, and one more.
fresh
reads
carried=$(<keys/list-signer-1.public)
unweighed "a signer it carries no longer"
carried="${keep} $(<keys/stranger-1.public)"
unweighed "fewer signers than it carries now"
carried=${keep}
# A word of who weighed it that is a link says nothing.
fresh
reads
mv state/trusted.signers aside-signers
ln -s "${here}/aside-signers" state/trusted.signers
unweighed "a link's word of who weighed it"
# With the same signers the keys stay, as every fault above showed,
# and a run cut short after the line and before that word leaves a
# line taken again.
fresh
reads
rm state/trusted.signers
reads
[[ ${rc} == 0 ]] || fail "ended ${rc} at a line with no word of who weighed it" "$(<out)"
started
[[ "$(<state/trusted.conf)" == "${both}" && ${starts} == 2 ]] ||
  fail "didn't empty and take again a line with no word of who weighed it" "$(<calls)"

# A signature it couldn't weigh is no word on the line: a fault, and
# the keys trusted stay. An openssl that says neither yes nor no,
# and nowhere to lay what it weighs.
fresh
reads
printf '%s\n' "third-run-store-1:${half}" >list/run-keys/third-run-store-1
cat >bin/openssl-mute <<EOF
#!${BASH}
echo 'Could not read public key' >&2
exit 1
EOF
chmod +x bin/openssl-mute
weigher=${here}/bin/openssl-mute
reads
weigher=${openssl}
[[ ${rc} == 1 ]] || fail "ended ${rc} at an openssl that said neither yes nor no, not 1" "$(<out)"
grep -q "run-keys-signed/first-run-store-1 couldn't be weighed" out ||
  fail "didn't say the signature it couldn't weigh" "$(<out)"
stands "at a signature it couldn't weigh"
works=${here}/no-such-folder
reads
works=${here}/work
[[ ${rc} == 1 ]] || fail "ended ${rc} with nowhere to lay what it weighs, not 1" "$(<out)"
stands "with nowhere to lay what it weighs"
# A signature that is there and can't be read adds no key, and the
# keys trusted stay.
if [[ ${EUID} != 0 ]]; then
  fresh
  reads
  printf '%s\n' "third-run-store-1:${half}" >list/run-keys/third-run-store-1
  chmod a-r "${proof}"
  reads
  chmod u+r "${proof}"
  [[ ${rc} == 1 ]] || fail "ended ${rc} at a signature it couldn't read, not 1" "$(<out)"
  grep -q "run-keys-signed/first-run-store-1 couldn't be read" out ||
    fail "didn't say the signature it couldn't read" "$(<out)"
  stands "at a signature it couldn't read"
fi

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

# Given a mark, it believes the list only while that mark lies, a
# plain file: without it nothing is written on a machine that trusts
# none, and a machine that trusted the list's keys trusts none.
fresh
mark=${here}/mark
rm -f mark
reads
[[ ${rc} == 0 && ! -e state ]] || fail "ended ${rc} or wrote something with its mark not lying" "$(<out)"
grep -q "mark doesn't lie, so this machine trusts no key of the list" out ||
  fail "didn't say its mark doesn't lie" "$(<out)"
: >mark
reads
[[ ${rc} == 0 ]] || fail "ended ${rc} with its mark lying" "$(<out)"
trusts "${both}" "didn't take the list with its mark lying"
rm mark
reads
[[ ${rc} == 0 ]] || fail "ended ${rc} once its mark was gone" "$(<out)"
trusts "extra-trusted-public-keys =" "still trusts the list's keys with its mark gone"
reads
started
[[ ${rc} == 0 && ${starts} == 0 ]] || fail "started the daemon again with its mark still gone" "$(<calls)"
ln -s "${here}/out" mark
reads
started
[[ ${rc} == 0 && "$(<state/trusted.conf)" == "extra-trusted-public-keys =" && ${starts} == 0 ]] ||
  fail "took a link for its mark" "$(<state/trusted.conf)"
rm mark
: >mark
reads
trusts "${both}" "didn't take the list again once its mark lay"
mark=

# A daemon it couldn't start again is started again at the next run.
fresh
: >restart-fails
reads
[[ ${rc} != 0 ]] || fail "ended 0 with the daemon not started again"
rm restart-fails
reads
started
[[ ${rc} == 0 && ${starts} == 1 ]] || fail "never started the daemon again after a run that couldn't" "$(<calls)"

# The signer: one signature for a key's line, and none for what isn't
# one, asked wrongly or with what is no key in a plain file.
signer() { # signer ARGUMENT...: as signature runs it, its end in rc
  set +o errexit
  "${signs}" "$@" >out 2>err
  rc=$?
  set -o errexit
}
unsaid() { # unsaid END WHAT: it ended END and printed no signature
  [[ ${rc} == "$1" ]] || fail "'s signer ended ${rc} for ${2}, not ${1}" "$(<err)"
  [[ ! -s out ]] || fail "'s signer printed a signature for ${2}" "$(<out)"
}
signer keys/list-signer-1 "first-run-store-1:${half}"
[[ ${rc} == 0 && "$(<out)" == "$(<proofs/first-run-store-1)" ]] ||
  fail "'s signer ended ${rc} or signed the same line another way" "$(<out)$(<err)"
signer keys/list-signer-1
unsaid 64 "no line"
signer keys/list-signer-1 "first-run-store-1:${half}" more
unsaid 64 "a word after the line"
for odd in "first-run-store-1:${half:1}" "first-run:${half}" "first-run-store-1:${half} second-run-store-12:${other}" \
  "first-run-store-1:${half}"$'\n'"second-run-store-12:${other}" "list-signer-1:${half}" ''; do
  signer keys/list-signer-1 "${odd}"
  unsaid 65 "«${odd}»"
done
signer keys/none "first-run-store-1:${half}"
unsaid 78 "a secret that isn't there"
ln -s list-signer-1 keys/linked
signer keys/linked "first-run-store-1:${half}"
unsaid 78 "a secret that is a link"
signer keys/list-signer-1.public "first-run-store-1:${half}"
unsaid 78 "a public line for a secret"
printf '%s\n%s\n' "$(<keys/list-signer-1)" "$(<keys/stranger-1)" >keys/two
signer keys/two "first-run-store-1:${half}"
unsaid 78 "a file of two keys"
echo "a machine trusts the store keys its list names that are signed, and none that is dropped or misshapen"
