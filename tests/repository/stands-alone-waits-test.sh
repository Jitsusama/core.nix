# shellcheck shell=bash
# Shows stands-alone-waits.sh refusing, which core's own tree never does:
# over a planted tree of two files it passes a list that fits, in any
# order, and fails a file that says more than its figure, a file the list
# doesn't name, a file that says fewer, an empty list, a list that isn't
# there, and a file an ignore file would hide. It reads past the two files
# it is told to by their whole paths, and counts a file of either name in
# another folder.
# usage: stands-alone-waits-test.sh <script>
set -euo pipefail

script=$1
work=$(mktemp -d)
mkdir -p "${work}/tree/deep"
printf 'a plum here\nno fruit\n' >"${work}/tree/one.txt"
printf 'Plum and PLUM\nplum\n' >"${work}/tree/deep/two.txt"

# judged <status wanted> <what the list is> <the list's file>
judged() {
  local status=0
  bash "${script}" "${work}/tree" "${work}/$3" plum >"${work}/said" 2>&1 || status=$?
  if [[ ${status} != "$1" ]]; then
    echo "stands-alone-waits.sh answered ${status} for $2, where $1 was wanted, saying:"
    cat "${work}/said"
    exit 1
  fi
}

printf 'one.txt:1\ndeep/two.txt:2\n' >"${work}/fits"
judged 0 "a list that fits" fits
printf 'one.txt:1\ndeep/two.txt:1\n' >"${work}/more"
judged 1 "a file that says more than its figure" more
printf 'deep/two.txt:2\n' >"${work}/new"
judged 1 "a file the list doesn't name" new
printf 'one.txt:2\ndeep/two.txt:2\n' >"${work}/fewer"
judged 1 "a file that says fewer than its figure" fewer
: >"${work}/empty"
judged 1 "an empty list over a tree that says some" empty
judged 1 "a list that isn't there" absent
mkdir -p "${work}/tree/tests/repository"
printf 'plum\n' >"${work}/tree/flake.lock"
printf 'plum\n' >"${work}/tree/tests/repository/stands-alone-waits.nix"
judged 0 "the two files read past, each at its own path" fits
printf 'plum\n' >"${work}/tree/deep/flake.lock"
judged 1 "a lock file in another folder" fits
rm "${work}/tree/deep/flake.lock"
printf 'plum\n' >"${work}/tree/deep/stands-alone-waits.nix"
judged 1 "a file named as the one that names the words, in another folder" fits
rm "${work}/tree/deep/stands-alone-waits.nix"
printf 'plum\n' >"${work}/tree/hidden.txt"
printf 'hidden.txt\n' >"${work}/tree/.ignore"
judged 1 "a file an ignore file would hide" fits
