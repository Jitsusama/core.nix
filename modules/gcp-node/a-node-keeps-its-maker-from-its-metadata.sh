# shellcheck shell=bash # run by bash from checks.nix.
# A made machine's node keeps the maker its metadata names as its record
# of who made it (node-maker.sh): written where none stands, laid anew
# with the mark taken away where a link's hello kept it on its first word,
# and left where the image wrote it; nothing is written for a maker that
# isn't a plain name. Run as: bash THIS NODE-MAKER.
set -euo pipefail
maker=${1:?node-maker}
work=$(mktemp -d)
trap 'rm -rf -- "${work}"' EXIT
fails=0
fail() {
  printf 'FAIL: %s\n' "$1"
  fails=$((fails + 1))
}
# kept CASE WORD: CASE's made-by holds WORD alone.
kept() {
  local got
  got=$(cat -- "${work}/$1/made-by" 2>/dev/null) || got='(none)'
  [[ ${got} == "$2" ]] || fail "$1: made-by holds '${got}', not '$2'"
}
# unmarked CASE: no mark stands in CASE.
unmarked() {
  [[ ! -e ${work}/$1/said-made-by && ! -L ${work}/$1/said-made-by ]] || fail "$1: the mark still stands"
}
# run CASE FROM: node-maker over CASE's state folder; it must end 0.
run() {
  says=$("${maker}" "${work}/$1" "$2" 2>&1) || fail "$1: node-maker ended $?"
}

# The first start: no state folder yet.
run first home
kept first home
unmarked first
mode=$(stat -c %a "${work}/first") || mode='(none)'
[[ ${mode} == 700 ]] || fail "first: the state folder is open past its owner"
[[ ! -e ${work}/first/.made-by.new ]] || fail "first: the file beside is left"

# A record a link's hello kept on its first word, naming another.
mkdir -m 0700 "${work}/said"
printf 'tern\n' >"${work}/said/made-by"
printf 'tern' >"${work}/said/said-made-by"
run said home
kept said home
unmarked said
[[ ${says} == *'laid as home'* ]] || fail "said: it says nothing of laying the maker: ${says}"

# A mark with no record beside it, as a hello cut off between the two leaves.
mkdir -m 0700 "${work}/mark-alone"
printf 'tern' >"${work}/mark-alone/said-made-by"
run mark-alone home
kept mark-alone home
unmarked mark-alone

# A mark that is a link to nothing is the mark all the same.
mkdir -m 0700 "${work}/mark-link"
printf 'home\n' >"${work}/mark-link/made-by"
ln -s "${work}/nowhere" "${work}/mark-link/said-made-by"
run mark-link home
kept mark-link home
unmarked mark-link

# A record the image wrote stands, whatever the metadata says now.
mkdir -m 0700 "${work}/image"
printf 'osprey\n' >"${work}/image/made-by"
run image home
kept image osprey
[[ -z ${says} ]] || fail "image: it says something of a record it leaves: ${says}"

# A maker that isn't a plain name writes nothing, marked or not.
mkdir -m 0700 "${work}/no-name"
printf 'tern\n' >"${work}/no-name/made-by"
printf 'tern' >"${work}/no-name/said-made-by"
run no-name 'Home/../x'
kept no-name tern
[[ -e ${work}/no-name/said-made-by ]] || fail "no-name: the mark went with no maker named"
run no-name-first ''
[[ ! -e ${work}/no-name-first ]] || fail "no-name-first: a state folder was made with no maker named"

if ((fails > 0)); then
  printf '%s of the cases failed\n' "${fails}"
  exit 1
fi
printf 'every case kept its maker as it should\n'
