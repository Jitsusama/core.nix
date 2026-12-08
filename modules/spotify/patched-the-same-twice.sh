# shellcheck shell=bash
# Holds that two builds of Spotify's client were patched the same, and that
# Spicetify wrote the theme's colours by name.
#
#   patched-the-same-twice.sh PAGE AGAIN
#
# PAGE and AGAIN are the folder Spicetify writes, the client's page, in each
# of the two builds.
#
# Unpatched, Spicetify writes the colours in the order Go walks a map, which
# is one of a few dozen orders picked afresh each run, so two such builds
# agree by luck now and then. Comparing the two is therefore not enough: the
# order is read as well, which fails every time it isn't by name.
set -euo pipefail

page=$1
again=$2

if ! diff -rq "${page}" "${again}"; then
  diff "${page}/colors.css" "${again}/colors.css" || true
  echo "two builds of Spotify's client differ in what Spicetify wrote" >&2
  exit 1
fi

# Fails unless the names matching `pattern` in colors.css, of which there
# must be some, come in byte order, as Go sorts strings.
in_order() {
  local pattern=$1 names
  names=$(grep -o -E -- "${pattern}" "${page}/colors.css" || true)
  if [[ -z ${names} ]] || ! LC_ALL=C sort -c <<<"${names//: #/}"; then
    echo "colors.css doesn't hold its colours by name (${pattern}):" >&2
    cat "${page}/colors.css" >&2
    exit 1
  fi
}

# Each colour is written twice, as hex and as its red, green and blue, in
# two runs one after the other.
in_order '--spice-[a-z-]+: #'
in_order '--spice-rgb-[a-z-]+'
