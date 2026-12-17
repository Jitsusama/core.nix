# shellcheck shell=bash # runCommand's builder gives it bash.
# The hashes gcp-image checks the image's object by (image.nix): the one
# tarball in the image built, given as $1, its sha256 in hex and its md5
# in base64, as Cloud Storage gives an object's, written under $2. Ends
# unwritten when the image holds other than one tarball, so the hashes
# are never of a file the publish wouldn't send.
set -euo pipefail

tarballs=("$1"/*.tar.gz)
if ((${#tarballs[@]} != 1)) || [[ ! -f "${tarballs[0]}" ]]; then
  echo "${1} holds other than one tarball" >&2
  exit 1
fi
mkdir "$2"
sha256sum "${tarballs[0]}" | cut -d' ' -f1 >"$2/sha256"
openssl dgst -md5 -binary "${tarballs[0]}" | base64 >"$2/md5"
