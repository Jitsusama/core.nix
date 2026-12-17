# shellcheck shell=bash # runCommand's builder gives it bash.
# image-hashes.sh, given as $1, writes the hashes of an image holding one
# tarball, its sha256 in hex and its md5 in base64, and writes nothing for
# an image holding none, two, or a folder named as one, so publish never
# checks an object by hashes of a file it wouldn't send (image.nix).
set -euo pipefail

hashes=${1:?image-hashes.sh}
w=$(mktemp -d)
fail() {
  echo "image-hashes.sh: $1" >&2
  exit 1
}
# An image holding the tarballs named, each its own name for contents.
image() {
  rm -rf "${w}/image" "${w}/out"
  mkdir "${w}/image"
  local tarball
  for tarball in "$@"; do
    printf '%s' "${tarball}" >"${w}/image/${tarball}.tar.gz"
  done
}
refused() {
  if bash "${hashes}" "${w}/image" "${w}/out" 2>/dev/null; then
    fail "it wrote hashes for an image of $1"
  fi
  [[ ! -e "${w}/out" ]] || fail "it left an output for an image of $1"
}

image one
bash "${hashes}" "${w}/image" "${w}/out" || fail "it wrote nothing for an image of one tarball"
sha256sum <"${w}/image/one.tar.gz" >"${w}/sha256"
openssl dgst -md5 -binary <"${w}/image/one.tar.gz" >"${w}/md5"
sha256=$(<"${w}/sha256")
md5=$(base64 <"${w}/md5")
[[ "$(<"${w}/out/sha256")" == "${sha256%% *}" ]] || fail "its sha256 isn't the tarball's"
[[ "$(<"${w}/out/md5")" == "${md5}" ]] || fail "its md5 isn't the tarball's"

image
refused "no tarball"
image one two
refused "two tarballs"
image
mkdir "${w}/image/folder.tar.gz"
refused "a folder named as a tarball"
