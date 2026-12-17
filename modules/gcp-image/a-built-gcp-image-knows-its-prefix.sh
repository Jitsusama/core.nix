# shellcheck shell=bash # runCommand's builder gives it bash.
# gcp-image as program.nix builds it, given as $1, was built with the
# prefix made-gcp-machine-node- and the field landed, and the crate's own
# program, given as $2, with neither. The built one reads its words: it
# refuses a name under another prefix by that name, and takes one under
# its own as far as the hashes it then can't read. The bare one ends 78,
# naming the setting it lacks, before it reads a word. And the built
# one's make reads the log's field too, reaching the hashes, where the
# bare one told the prefix alone ends 78 naming the field.
set -euo pipefail

built=${1:?gcp-image as program.nix builds it}
bare=${2:?the program of the crate alone}
w=$(mktemp -d)
fail() {
  echo "a-built-gcp-image-knows-its-prefix: $1" >&2
  exit 1
}
# Runs the words after the first, which names the code it must end with,
# keeping what it said in ${w}/said.
ends() {
  local wanted=$1 code=0
  shift
  "$@" >"${w}/said" 2>&1 || code=$?
  ((code == wanted)) || fail "'$*' ended ${code}, not ${wanted}: $(<"${w}/said")"
}
sign=(sign --hashes "${w}/none" --bucket images --account a@b)

ends 1 "${built}" "${sign[@]}" other-node-0123456789ab
grep -q 'other-node-0123456789ab is no name' "${w}/said" ||
  fail "a name under another prefix wasn't refused by name: $(<"${w}/said")"
ends 69 "${built}" "${sign[@]}" made-gcp-machine-node-0123456789ab
grep -q "can't be read" "${w}/said" ||
  fail "a name under its own prefix didn't reach the hashes: $(<"${w}/said")"
ends 78 "${bare}" "${sign[@]}" made-gcp-machine-node-0123456789ab
grep -q 'GCP_IMAGE_PREFIX' "${w}/said" ||
  fail "the bare program didn't name the setting it lacks: $(<"${w}/said")"

make=(make --hashes "${w}/none" made-gcp-machine-node-0123456789ab)
ends 69 "${built}" "${make[@]}"
grep -q "can't be read" "${w}/said" ||
  fail "the built program's make didn't reach the hashes: $(<"${w}/said")"
ends 78 env GCP_IMAGE_PREFIX=made-gcp-machine-node- "${bare}" "${make[@]}"
grep -q 'GCP_IMAGE_LANDED_AS' "${w}/said" ||
  fail "a make told the prefix alone didn't name the field it lacks: $(<"${w}/said")"
