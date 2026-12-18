# shellcheck shell=bash
# Shows stands-alone-holds.sh refusing, which core's own tree never does:
# over a planted tree it passes rows that fit, one that holds more than
# its folder says, a row that is a file, and the checks' own files, and
# fails a folder that says more than its row, a folder or a file that
# says a name under no row, a file an ignore file would hide, a row whose
# folder is gone, a line that is no row, rows that aren't there and a
# pattern ripgrep can't read. A pattern of the
# shape stands-alone-holds.nix gives, a name on a line that says none of
# another list's words, counts no line that says one. Told a list of its
# own it names that one in a refusal, told a sentence more it ends the
# way out on it, and told files to read past it counts no line of theirs.
# usage: stands-alone-holds-test.sh <script>
set -euo pipefail

script=$1
work=$(mktemp -d)
mkdir -p "${work}/tree/deep/er" "${work}/tree/other"
printf 'a plum here\nno fruit\n' >"${work}/tree/deep/one.txt"
printf 'Plum and PLUM\nplum\n' >"${work}/tree/deep/er/two.txt"
printf 'plum\nplum\nplum\n' >"${work}/tree/other/three.txt"
printf '(?i:plum)\n' >"${work}/names"

# judged <status wanted> <what the rows are> <the rows' file> [<the names' file>
#   [<the list's folder> [<a sentence more> [<files read past>...]]]]
judged() {
  local status=0
  bash "${script}" "${work}/tree" "${work}/${4:-names}" "${work}/$3" "${@:5}" \
    >"${work}/said" 2>&1 ||
    status=$?
  if [[ ${status} != "$1" ]]; then
    echo "stands-alone-holds.sh answered ${status} for $2, where $1 was wanted, saying:"
    cat "${work}/said"
    exit 1
  fi
}

printf 'deep:3\nother:3\n' >"${work}/fits"
judged 0 "rows that fit" fits
printf 'deep:5\nother:3\n' >"${work}/fewer"
judged 0 "a folder that says fewer than its row" fewer
printf 'deep:2\nother:3\n' >"${work}/more"
judged 1 "a folder that says more than its row" more
if ! grep --quiet --fixed-strings "deep/er/two.txt:2:" "${work}/said"; then
  echo "stands-alone-holds.sh didn't say the lines of a folder past its row, saying:"
  cat "${work}/said"
  exit 1
fi
printf 'deep:3\n' >"${work}/unheld"
judged 1 "a folder that says a name under no row" unheld
if ! grep --quiet --fixed-strings "other/three.txt:1:" "${work}/said" ||
  grep --quiet --fixed-strings "deep/one.txt" "${work}/said"; then
  echo "stands-alone-holds.sh didn't say the lines under no row, and only those, saying:"
  cat "${work}/said"
  exit 1
fi
printf 'deep:3\nother/three.txt:3\n' >"${work}/file"
judged 0 "a row that is a file" file
printf 'plum\n' >"${work}/tree/other/three.txt.bak"
judged 1 "a file whose name only opens as a row's does" file
rm "${work}/tree/other/three.txt.bak"
printf '^(?!.*(?i:pear)).*(?:(?i:plum))\n' >"${work}/apart"
printf 'a plum beside a Pear\n' >>"${work}/tree/deep/one.txt"
judged 1 "a line that says another list's word, by a pattern that counts it" fits
judged 0 "that line, by a pattern that leaves it to the other list" fits apart
printf 'a plum here\nno fruit\n' >"${work}/tree/deep/one.txt"
printf 'deep:3\nother:3\ngone:1\n' >"${work}/gone"
judged 1 "a row whose folder is gone" gone
printf 'deep 3\n' >"${work}/shapeless"
judged 1 "a line that is no row" shapeless
judged 1 "rows that aren't there" absent
printf '(\n' >"${work}/unread"
judged 1 "a pattern ripgrep can't read" fits unread
mkdir -p "${work}/tree/tests/repository"
printf 'plum\n' >"${work}/tree/tests/repository/stands-alone-holds.nix"
judged 0 "the checks' own files, read past" fits
printf 'plum\n' >"${work}/tree/tests/repository/another.nix"
judged 1 "a file beside them, under no row" fits
printf 'deep:3\nother:3\ntests:1\n' >"${work}/own"
judged 0 "a file beside them, read under its row" own
printf 'deep:3\nother:3\ntests:0\n' >"${work}/beside"
judged 1 "a file beside them, past its row" beside
rm "${work}/tree/tests/repository/another.nix"
printf 'plum\n' >"${work}/tree/deep/hidden.txt"
printf 'hidden.txt\n' >"${work}/tree/deep/.ignore"
judged 1 "a file an ignore file would hide" fits
rm "${work}/tree/deep/hidden.txt" "${work}/tree/deep/.ignore"

# A list of its own is the one a refusal names, for a row past and for
# none, and a sentence more is said with it and never without.
for rows in more unheld; do
  judged 1 "${rows}, by a list of its own" "${rows}" names rows/of/its-own/ "A plum is a fruit."
  if ! grep --quiet --fixed-strings "rows/of/its-own/" "${work}/said" ||
    grep --quiet --fixed-strings "stands-alone-holds-waiting" "${work}/said" ||
    ! grep --quiet --line-regexp --fixed-strings "A plum is a fruit." "${work}/said"; then
    echo "stands-alone-holds.sh didn't name the list and the sentence it was given for"
    echo "${rows}, saying:"
    cat "${work}/said"
    exit 1
  fi
  judged 1 "${rows}, with no sentence more" "${rows}"
  if grep --quiet --fixed-strings "A plum is a fruit." "${work}/said" ||
    grep --quiet --line-regexp --fixed-strings "" "${work}/said"; then
    echo "stands-alone-holds.sh said a sentence nobody gave it, or an empty line, for"
    echo "${rows}, saying:"
    cat "${work}/said"
    exit 1
  fi
done
# A file read past counts no line, under a row or under none.
printf 'plum\n' >"${work}/tree/deep/type.rs"
printf 'plum\n' >"${work}/tree/type.rs"
judged 1 "files that say a name, read as any are" fits names rows/of/its-own/ ""
judged 0 "those files, read past" fits names rows/of/its-own/ "" '*.rs'
judged 1 "those files, with others read past" fits names rows/of/its-own/ "" '*.py'
