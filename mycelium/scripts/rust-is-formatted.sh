#!/usr/bin/env bash
# Whether the crate's Rust is laid out as rustfmt lays it out: the
# library and the command by the modules they name, and each file
# under tests and benches by itself, since a test program is named by
# its file and the red-first check reads a test by how rustfmt lays
# one. rustfmt says each place it would lay out otherwise, and every
# file is asked before this ends, 1 where any was. Given `--lay`,
# rustfmt lays each of those files out where it lies, in place of
# asking. rustfmt follows a link, and laying out would write where
# one leads, so a crate with a link under src, tests or benches is
# asked nothing and ends 1, each link named on a line that opens as
# rustfmt's own errors do, so that what shows those shows it. A name
# is said as cat -v shows it, so that an escape in one is read and
# not obeyed by the terminal or the log the line reaches.
#
#   rust-is-formatted.sh [--lay]
set -euo pipefail

case $#:${1-} in
  0:) asked=(--check) ;;
  1:--lay) asked=(--emit files) ;;
  *)
    echo "rust-is-formatted.sh takes no word, to ask, or the one word --lay, to lay the Rust" \
      "out where it lies, and was given: $*" >&2
    exit 2
    ;;
esac
here=$(dirname "${BASH_SOURCE[0]}")
cd "${here}/.."
links=$(find src tests benches -type l | sort | cat -v)
if [[ -n ${links} ]]; then
  echo "error: these are links, which rust-is-formatted.sh can't read: ${links//$'\n'/, }." \
    "rustfmt follows a link and, laying out, writes where it leads. Put the Rust itself" \
    "where each lies, or take it out, and run this again." >&2
  exit 1
fi
code=0
rustfmt --edition 2024 "${asked[@]}" src/*.rs src/*/*.rs || code=1
find tests benches -name '*.rs' -exec rustfmt --edition 2024 "${asked[@]}" {} + || code=1
exit "${code}"
