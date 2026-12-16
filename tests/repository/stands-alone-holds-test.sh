# shellcheck shell=bash
# Shows stands-alone-holds.sh refusing, which core's own tree never does:
# over a planted tree it passes a row that fits and one that holds more
# than its folder says, a folder with no row, and the checks' own files,
# and fails a folder that says more than its row, a file an ignore file
# would hide, a row whose folder is gone, a line that is no row, rows
# that aren't there and a pattern ripgrep can't read. A pattern of the
# shape stands-alone-holds.nix gives, a name on a line that says none of
# another list's words, counts no line that says one.
# usage: stands-alone-holds-test.sh <script>
set -euo pipefail

script=$1
work=$(mktemp -d)
mkdir -p "${work}/tree/deep/er" "${work}/tree/other"
printf 'a plum here\nno fruit\n' >"${work}/tree/deep/one.txt"
printf 'Plum and PLUM\nplum\n' >"${work}/tree/deep/er/two.txt"
printf 'plum\nplum\nplum\n' >"${work}/tree/other/three.txt"
printf '(?i:plum)\n' >"${work}/names"

# judged <status wanted> <what the rows are> <the rows' file> [<the names' file>]
judged() {
  local status=0
  bash "${script}" "${work}/tree" "${work}/${4:-names}" "${work}/$3" >"${work}/said" 2>&1 ||
    status=$?
  if [[ ${status} != "$1" ]]; then
    echo "stands-alone-holds.sh answered ${status} for $2, where $1 was wanted, saying:"
    cat "${work}/said"
    exit 1
  fi
}

printf 'deep:3\n' >"${work}/fits"
judged 0 "a row that fits, beside a folder with none" fits
printf 'deep:5\n' >"${work}/fewer"
judged 0 "a folder that says fewer than its row" fewer
printf 'deep:2\n' >"${work}/more"
judged 1 "a folder that says more than its row" more
if ! grep --quiet --fixed-strings "deep/er/two.txt:2:" "${work}/said"; then
  echo "stands-alone-holds.sh didn't say the lines of a folder past its row, saying:"
  cat "${work}/said"
  exit 1
fi
printf '^(?!.*(?i:pear)).*(?:(?i:plum))\n' >"${work}/apart"
printf 'a plum beside a Pear\n' >>"${work}/tree/deep/one.txt"
judged 1 "a line that says another list's word, by a pattern that counts it" fits
judged 0 "that line, by a pattern that leaves it to the other list" fits apart
printf 'a plum here\nno fruit\n' >"${work}/tree/deep/one.txt"
printf 'deep:3\nother:3\n' >"${work}/both"
judged 0 "two rows that fit" both
printf 'deep:3\ngone:1\n' >"${work}/gone"
judged 1 "a row whose folder is gone" gone
printf 'deep 3\n' >"${work}/shapeless"
judged 1 "a line that is no row" shapeless
judged 1 "rows that aren't there" absent
printf '(\n' >"${work}/unread"
judged 1 "a pattern ripgrep can't read" fits unread
mkdir -p "${work}/tree/tests/repository"
printf 'plum\n' >"${work}/tree/tests/repository/stands-alone-holds.nix"
printf 'tests:1\n' >"${work}/own"
judged 0 "the checks' own files, read past" own
printf 'plum\n' >"${work}/tree/tests/repository/another.nix"
judged 0 "a file beside them, read" own
printf 'tests:0\n' >"${work}/beside"
judged 1 "a file beside them, past its row" beside
printf 'plum\n' >"${work}/tree/deep/hidden.txt"
printf 'hidden.txt\n' >"${work}/tree/deep/.ignore"
judged 1 "a file an ignore file would hide" fits
