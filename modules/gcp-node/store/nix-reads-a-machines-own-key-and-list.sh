# shellcheck shell=bash
# The maker, the reader and the signer of a list's lines
# (own-store-key.sh, $1; store-keys-trusted.sh, $2; the signer as a
# repository is given it, line-signer.nix, $4) over the real Nix ($3) and the real
# openssl ($5), which their own tests stand in for: the key Nix makes
# is one the maker takes, one the signer signs with and one whose
# public line the reader takes from a list, where the signer signed
# it; and a nix.conf that names a key of its own and includes the
# files the two write, with one not there yet, is read by Nix as
# trusting its own key and the list's, signing with the machine's key
# beside any it named, and trusting its own key still once the list
# holds none.
#
# Then a Nix daemon that reads what the reader wrote, asked by a
# client it doesn't trust: it takes a path signed by the key whose
# line is signed in the list, and refuses one signed by a key whose
# line lies there unsigned, or signed by another key under the
# signer's name, until the signer signs that line and the reader has
# read it.
set -o errexit
set -o nounset
set -o pipefail

maker=$1
reader=$2
nix=$3
signs=$4
openssl=$5
here=${PWD}
fail() {
  echo "nix and a machine's own store key: $1" >&2
  [[ -z "${2-}" ]] || printf '%s\n' "$2" >&2
  exit 1
}
realStat=$(command -v stat)
keys() {
  "${nix}" --extra-experimental-features nix-command key "$@"
}

mkdir -p bin marks list/run-keys list/run-keys-dropped list/run-keys-signed conf
chmod 0755 marks
: >marks/mark
# Root owns what this build's account does, as the maker's own test
# has it; the daemon isn't there to start again; and the metadata
# server names the instance and takes the line.
cat >bin/stat <<EOF
#!${BASH}
exec "${realStat}" -c "\${2//%u/0}" -- "\${!#}"
EOF
printf '#!%s\n' "${BASH}" >bin/systemctl
cat >bin/curl <<EOF
#!${BASH}
[[ "\${!#}" != */instance/name ]] || printf '%s' real-test
EOF
chmod +x bin/stat bin/systemctl bin/curl

export HOME=${here} NIX_CONF_DIR=${here}/conf
PATH="${here}/bin:${PATH}" nix="${nix}" systemctl="${here}/bin/systemctl" curl="${here}/bin/curl" \
  mark="${here}/marks/mark" metadata=http://metadata.test attribute=room/store-key \
  folder="${here}/key" dropped="${here}/list/run-keys-dropped" \
  "${BASH}" "${maker}" >out 2>&1 || fail "the maker refused the key Nix made" "$(<out)"
line=$(<key/public)
[[ "${line}" == real-test-store-1:* ]] || fail "the maker kept another public line" "${line}"

# The list's signer, a key as Nix makes one, and a second machine's
# key, whose line lies in the list with no signature.
keys generate-secret --key-name list-signer-1 >signer
carried=$(keys convert-secret-to-public <signer)
keys generate-secret --key-name unsigned-test-store-1 >unsigned
bare=$(keys convert-secret-to-public <unsigned)
# Another key Nix made, under the signer's name.
keys generate-secret --key-name list-signer-1 >forger
signed() { # signed LINE [KEY]: its signature, by the signer or by KEY, laid beside it
  "${signs}" "${2-signer}" "$1" >"list/run-keys-signed/${1%%:*}" ||
    fail "the signer signed nothing with the key Nix made"
}
cp key/public list/run-keys/real-test-store-1
signed "${line}"
printf '%s\n' "${bare}" >list/run-keys/unsigned-test-store-1
reads() {
  PATH="${here}/bin:${PATH}" systemctl="${here}/bin/systemctl" openssl="${openssl}" \
    from="${here}/list/run-keys" dropped="${here}/list/run-keys-dropped" \
    signed="${here}/list/run-keys-signed" signers="${carried}" folder="${here}/key" most=10 \
    "${BASH}" "${reader}" >out 2>&1 || fail "the reader failed over a list of the keys Nix made" "$(<out)"
}
reads
[[ "$(<key/trusted.conf)" == "extra-trusted-public-keys = ${line}" ]] ||
  fail "the reader trusts other than the one key whose line is signed" "$(<key/trusted.conf)"
grep -q 'unsigned-test-store-1 has no signature' out ||
  fail "the reader didn't say the line it left out as unsigned" "$(<out)"

# shows SETTING: what Nix reads that setting as, in `shown`.
shows() {
  shown=$("${nix}" --extra-experimental-features nix-command config show "$1") ||
    fail "Nix couldn't read a nix.conf that includes the two files"
}
own="own-test-1:0123456789abcdefghijklmnopqrstuvwxyzABCDEFG="
{
  printf 'trusted-public-keys = %s\n' "${own}"
  printf 'secret-key-files = %s\n' "${here}/elsewhere"
  printf '!include %s\n' "${here}/key/not-there.conf" "${here}/key/signs.conf" "${here}/key/trusted.conf"
} >conf/nix.conf
shows trusted-public-keys
[[ "${shown}" == "${own} ${line}" ]] || fail "Nix trusts other than its own key and the list's" "${shown}"
shows secret-key-files
[[ "${shown}" == "${here}/elsewhere ${here}/key/kept/secret" ]] ||
  fail "Nix signs with other than the key it named and the machine's own" "${shown}"

# A daemon over a store of its own, reading the list's keys from the
# reader's file. Two paths lie in a cache, held to their signatures
# alone: one signed by the machine whose line is signed, one by the
# machine whose line is not.
{
  printf 'trusted-public-keys = %s\n' "${own}"
  printf 'substituters =\n'
  printf '!include %s\n' "${here}/key/trusted.conf"
} >conf/nix.conf
run=("${nix}" --extra-experimental-features nix-command)
cache=file://${here}/cache
printf 'built where its line is signed\n' >listed
printf 'built where its line is not\n' >unlisted
taken=$("${run[@]}" store add-file --store "${here}/built" listed)
refused=$("${run[@]}" store add-file --store "${here}/built" unlisted)
"${run[@]}" copy --from "${here}/built" --to "${cache}" "${taken}" "${refused}" 2>out ||
  fail "the real Nix laid no cache to take from" "$(<out)"
# A path named by its content needs no signature, so each is laid as
# one named by what made it, which a key must vouch for.
for said in cache/*.narinfo; do
  grep -v -e '^CA:' -e '^Sig:' "${said}" >unvouched
  mv unvouched "${said}"
done
"${run[@]}" store sign --store "${cache}" -k key/kept/secret "${taken}" 2>out ||
  fail "the real Nix signed nothing with the machine's own key" "$(<out)"
"${run[@]}" store sign --store "${cache}" -k unsigned "${refused}" 2>out ||
  fail "the real Nix signed nothing with the second machine's key" "$(<out)"
daemon=
ends() {
  [[ -z "${daemon}" ]] || kill "${daemon}" 2>/dev/null || true
  daemon=
}
trap ends EXIT
# starts: the daemon, as it starts again after the reader wrote.
starts() {
  ends
  rm -f socket
  NIX_DAEMON_SOCKET_PATH=${here}/socket "${nix}" --extra-experimental-features nix-command \
    daemon --store "${here}/taken" >daemon.log 2>&1 &
  daemon=$!
  for _ in {1..100}; do
    [[ ! -S socket ]] || return 0
    sleep 0.1
  done
  fail "the real Nix daemon never listened" "$(<daemon.log)"
}
# takes PATH: the daemon is asked to take it from the cache, by a
# client that asks it to check no signature; what it said is in out
# and how the client ended in took.
takes() {
  took=0
  "${run[@]}" copy --no-check-sigs --from "${cache}" --to "unix://${here}/socket" "$1" >out 2>&1 ||
    took=$?
}
starts
takes "${taken}"
[[ ${took} == 0 ]] || fail "the daemon refused a path signed by a key whose line is signed" "$(<out)"
takes "${refused}"
[[ ${took} != 0 ]] ||
  fail "the daemon took a path signed by a key whose line lies in the list unsigned" "$(<out)"
grep -q 'lacks a signature by a trusted key' out ||
  fail "the daemon refused the unsigned line's path for another reason" "$(<out)"
# Signed by another key under the signer's name, read and the daemon
# started again, it is refused still.
signed "${bare}" forger
reads
grep -q "unsigned-test-store-1 isn't list-signer-1's signature" out ||
  fail "the reader didn't say the line it left out as wrongly signed" "$(<out)"
starts
takes "${refused}"
[[ ${took} != 0 ]] ||
  fail "the daemon took a path signed by a key whose line another key signed under the signer's name" "$(<out)"
grep -q 'lacks a signature by a trusted key' out ||
  fail "the daemon refused the wrongly signed line's path for another reason" "$(<out)"
# Signed, read and the daemon started again, the same path is taken.
signed "${bare}"
reads
[[ "$(<key/trusted.conf)" == "extra-trusted-public-keys = ${line} ${bare}" ]] ||
  fail "the reader left out a line once the signer had signed it" "$(<key/trusted.conf)"
starts
takes "${refused}"
[[ ${took} == 0 ]] || fail "the daemon refused a path once its key's line was signed" "$(<out)"
ends

{
  printf 'trusted-public-keys = %s\n' "${own}"
  printf '!include %s\n' "${here}/key/trusted.conf"
} >conf/nix.conf
: >"list/run-keys-dropped/real-test-store-1"
: >"list/run-keys-dropped/unsigned-test-store-1"
reads
shows trusted-public-keys
[[ "${shown}" == "${own}" ]] || fail "Nix trusts other than its own key once the list holds none" "${shown}"
echo "nix makes a key the maker, the signer and the reader take, and its daemon takes by a signed line alone"
