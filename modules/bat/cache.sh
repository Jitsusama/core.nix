# shellcheck shell=bash
# Builds bat's cache of one theme, the same bytes however often it's built.
#
#   cache.sh BAT THEME OUT
#
# BAT is the bat that will read the cache, THEME the theme's file and OUT
# the folder the cache is built into, which bat makes.
#
# bat writes the moment it built a cache into its metadata.yaml, and
# decides nothing by it: it holds a cache only to the version the file
# names. Left in, no two builds of the cache were the same bytes, so two
# machines building one system disagreed on it. The moment is put back to
# none, and a metadata.yaml that no longer says it as two numbers fails the
# build with the file shown, so this is changed knowingly rather than left
# matching nothing.
set -euo pipefail

bat=$1
theme=$2
out=$3

mkdir -p source/themes
cp "${theme}" source/themes/
"${bat}" cache --build --source source --target "${out}"

sed -i -E 's/^(  (secs|nanos)_since_epoch:) [0-9]+$/\1 0/' "${out}/metadata.yaml"
# grep fails when it counts none, which is a count to read all the same.
zeroed=$(grep -c -E '^  (secs|nanos)_since_epoch: 0$' "${out}/metadata.yaml" || true)
if [[ ${zeroed} != 2 ]]; then
  echo "bat's metadata.yaml no longer says when it was built as two numbers:" >&2
  cat "${out}/metadata.yaml" >&2
  exit 1
fi
