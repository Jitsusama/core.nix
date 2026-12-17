# shellcheck shell=bash # runCommand's builder gives it bash.
# gcp-image as program.nix builds it, given as $1, was built with the
# prefix made-gcp-machine-node- and the field landed, and the crate's own
# program, given as $2, with neither. The built one reads its words: it
# refuses a name under another prefix by that name, and takes one under
# its own as far as the hashes it then can't read. The bare one ends 78,
# naming the setting it lacks, before it reads a word. And the built
# one's make reads the log's field too, reaching the hashes, where the
# bare one told the prefix alone ends 78 naming the field. And of each
# word in the file given as $3, a line each of the word, then whether
# shapes.nix takes it as a prefix and as the log's field, with a bar
# between, the bare program told it says the same: it ends 78 naming the
# setting on a word shapes.nix refuses, and reads on past one it takes.
set -euo pipefail

built=${1:?gcp-image as program.nix builds it}
bare=${2:?the program of the crate alone}
shapes=${3:?the words shapes.nix was tried on, and what it said of each}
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

# took SETTING WORD: whether the bare program, told WORD as SETTING and
# the other setting as one it takes, reads on past its settings, said
# in taken.
took() {
  local code=0
  taken=yes
  env GCP_IMAGE_PREFIX=made-gcp-machine-node- GCP_IMAGE_LANDED_AS=landed "$1=$2" \
    "${bare}" "${make[@]}" >"${w}/said" 2>&1 || code=$?
  if ((code == 78)); then
    grep -q "$1" "${w}/said" || fail "told $1 as '$2' it ended 78 naming another: $(<"${w}/said")"
    taken=no
  fi
}
tried=0
while IFS='|' read -r word prefix field; do
  took GCP_IMAGE_PREFIX "${word}"
  [[ "${taken}" = "${prefix}" ]] ||
    fail "shapes.nix says ${prefix} to '${word}' as a prefix, and the program the other"
  took GCP_IMAGE_LANDED_AS "${word}"
  [[ "${taken}" = "${field}" ]] ||
    fail "shapes.nix says ${field} to '${word}' as the log's field, and the program the other"
  tried=$((tried + 1))
done <"${shapes}"
((tried > 20)) || fail "only ${tried} words of shapes.nix's were tried"
