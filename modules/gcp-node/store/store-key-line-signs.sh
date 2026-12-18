# shellcheck shell=bash # writeShellApplication gives it bash.
# Signs one line of a list of machines' own store keys, so a machine
# that reads the list takes the line (store-keys-trusted.sh, which
# says why a list is signed and what a signature doesn't say).
#
#   store-key-line-signs SECRET LINE
#
# SECRET is a file holding a key as Nix makes one, `nix key
# generate-secret --key-name NAME`: its name, a colon and 64 bytes in
# base64, the seed and then the public half. LINE is one key's public
# line, named as a machine's own key is, NAME-store-N. What it prints
# is the one line a list holds beside that key, SIGNER:SIGNATURE, an
# Ed25519 signature over `store-key-line-1;` and the line.
#
# It signs whatever line of that shape it is handed: whether the key
# is the machine's it is named for is its caller's to hold, before
# it asks. So its caller takes LINE from the machine's own word, by
# a road the list's writers don't hold (the guest attribute the
# maker says it as, read as the machine's keeper), and never from
# the list: a line read back from the list and signed is the
# list's writer's word under the signer's name. A secret signs for
# one list, since the signature names none and every reader that
# carries its public half takes the line. The key is never written
# anywhere: openssl reads it from a
# pipe, and only what is signed, which is no secret, from a file,
# since it signs nothing whose length it can't ask. Who may read
# SECRET is its keeper's to say; a link is refused, so the file named
# is the file read.
#
# It ends 64 asked wrongly, 65 for a line that is no such key's, 78
# for a secret that is no key's, and 1 where openssl signed nothing.
# openssl is on its path, by line-signer.nix.
set -o errexit
set -o nounset
set -o pipefail
# The shapes below are read byte by byte, in no machine's locale.
export LC_ALL=C

# Asked what it does, it says so and ends before it reads a key.
case ${1-} in
-h | --help)
  cat <<'EOF'
store-key-line-signs  signs one line of a list of store keys

USAGE
  store-key-line-signs SECRET LINE

  SECRET is a file holding a key as Nix makes one. LINE is
  one machine's own store key's public line, NAME-store-N
  and its key. It prints SIGNER:SIGNATURE, the line a list
  holds beside that key for its readers to take it by.

EXIT
  0 signed · 1 openssl signed nothing
  64 asked wrongly · 65 the line is no such key's
  78 the secret is no key's
EOF
  exit 0
  ;;
*) ;;
esac

[[ $# == 2 ]] || {
  echo "usage: store-key-line-signs SECRET LINE" >&2
  exit 64
}
secret=$1
line=$2
name=${line%%:*}
[[ "${name}" =~ ^[a-z][a-z0-9-]{0,80}-store-[0-9]{1,4}$ && "${line}" =~ ^"${name}":[A-Za-z0-9+/]{43}=$ ]] || {
  echo "store-key-line-signs: that is no one public line of a machine's own store key, so it isn't signed" >&2
  exit 65
}
unkeyed() {
  echo "store-key-line-signs: ${secret} $1, so nothing is signed with it" >&2
  exit 78
}
[[ -f "${secret}" && ! -L "${secret}" ]] || unkeyed "is no plain file"
held=$(<"${secret}") || unkeyed "couldn't be read"
signer=${held%%:*}
[[ "${signer}" =~ ^[a-z][a-z0-9-]{0,80}$ && "${held}" =~ ^"${signer}":[A-Za-z0-9+/]{86}==$ ]] ||
  unkeyed "holds no key as Nix makes one"

signed=$(mktemp)
trap 'rm -f -- "${signed}"' EXIT
printf 'store-key-line-1;%s' "${line}" >"${signed}"
# The seed goes down a pipe as the PKCS#8 openssl reads, an Ed25519
# key's sixteen bytes of header before its 32.
signature=$({
  printf '\x30\x2e\x02\x01\x00\x30\x05\x06\x03\x2b\x65\x70\x04\x22\x04\x20'
  printf '%s' "${held#*:}" | base64 -d | head -c 32
} | openssl pkeyutl -sign -keyform DER -inkey /dev/stdin -rawin -in "${signed}" | base64 -w 0) || {
  echo "store-key-line-signs: openssl signed nothing" >&2
  exit 1
}
[[ "${signature}" =~ ^[A-Za-z0-9+/]{86}==$ ]] || {
  echo "store-key-line-signs: openssl gave other than one signature" >&2
  exit 1
}
printf '%s:%s\n' "${signer}" "${signature}"
