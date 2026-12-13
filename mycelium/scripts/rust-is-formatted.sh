#!/usr/bin/env bash
# Whether the crate's Rust is laid out as rustfmt lays it out: the
# library and the command by the modules they name, and each file
# under tests and benches by itself, since a test program is named by
# its file and the red-first check reads a test by how rustfmt lays
# one. rustfmt says each place it would lay out otherwise, and every
# file is asked before this ends, 1 where any was.
#
#   rust-is-formatted.sh
set -euo pipefail

here=$(dirname "${BASH_SOURCE[0]}")
cd "${here}/.."
code=0
rustfmt --edition 2024 --check src/*.rs src/*/*.rs || code=1
find tests benches -name '*.rs' -exec rustfmt --edition 2024 --check {} + || code=1
exit "${code}"
