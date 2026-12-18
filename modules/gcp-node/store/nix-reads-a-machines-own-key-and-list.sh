# shellcheck shell=bash
# The maker and the reader (own-store-key.sh, $1; store-keys-trusted.sh,
# $2) over the real Nix ($3), which their own tests stand in for: the
# key Nix makes is one the maker takes and whose public line the
# reader takes from a list; and a nix.conf that names a key of its own
# and includes the files the two write, with one not there yet, is
# read by Nix as trusting its own key and the list's, signing with the
# machine's key beside any it named, and trusting its own key still
# once the list holds none.
set -o errexit
set -o nounset
set -o pipefail

maker=$1
reader=$2
nix=$3
here=${PWD}
fail() {
  echo "nix and a machine's own store key: $1" >&2
  [[ -z "${2-}" ]] || printf '%s\n' "$2" >&2
  exit 1
}
realStat=$(command -v stat)

mkdir -p bin marks list/run-keys list/run-keys-dropped conf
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

cp key/public list/run-keys/real-test-store-1
reads() {
  PATH="${here}/bin:${PATH}" systemctl="${here}/bin/systemctl" from="${here}/list/run-keys" \
    dropped="${here}/list/run-keys-dropped" folder="${here}/key" most=10 \
    "${BASH}" "${reader}" >out 2>&1 || fail "the reader failed over a list of the key Nix made" "$(<out)"
}
reads
[[ "$(<key/trusted.conf)" == "extra-trusted-public-keys = ${line}" ]] ||
  fail "the reader left out the key Nix made" "$(<key/trusted.conf)"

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

: >"list/run-keys-dropped/real-test-store-1"
reads
shows trusted-public-keys
[[ "${shown}" == "${own}" ]] || fail "Nix trusts other than its own key once the list holds none" "${shown}"
echo "nix makes a key the maker and the reader take, and reads the files they write"
