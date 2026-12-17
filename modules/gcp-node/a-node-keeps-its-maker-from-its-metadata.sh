# shellcheck shell=bash # run by bash from checks.nix.
# A made machine's node keeps the maker its metadata names as its record
# of who made it (node-maker.sh): written where none stands, laid anew
# with the mark taken away where a link's hello kept it on its first word,
# and left where the image wrote it; nothing is written for a maker that
# isn't a plain name. And the node's start (node-starts.sh) calls it over
# its account's state folder with the maker root kept, only where that
# account's home is, and starts the node whether the maker was kept, not
# kept or its keeper failed. Run as: bash THIS NODE-MAKER NODE-STARTS.SH.
set -euo pipefail
maker=${1:?node-maker}
start=${2:?node-starts.sh}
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

# The start's own call of it, over a home and links of this test's and a
# stand-in mycelium that says each word it was given, a line each.
mkdir -p "${work}/start/said" "${work}/start/links"
echo '{}' >"${work}/start/said/declared.json"
echo work >"${work}/start/said/realm"
echo made-test >"${work}/start/said/name"
echo home >"${work}/start/said/from"
sed -e "s|^home=/home/mycelium\$|home=${work}/start/home|" \
  -e "s|^links=/home/mycelium/.local/state/mycelium/links\$|links=${work}/start/links|" \
  "${start}" >"${work}/start.sh"
moved=$(grep -cF -- "${work}/start/" "${work}/start.sh") || moved=0
[[ ${moved} == 2 ]] || fail "start: the start no longer names its account's home and links"
printf '#!%s\nprintf "%%s\\n" "$@"\n' "${BASH}" >"${work}/saying"
printf '#!%s\necho "it failed" >&2\nexit 3\n' "${BASH}" >"${work}/failing"
chmod +x "${work}/saying" "${work}/failing"
# starts CASE KEEPER: the node started with KEEPER as its node-maker;
# it must start, lending from the maker kept.
starts() {
  says=$(env -i PATH="${PATH}" XDG_RUNTIME_DIR="${work}/start" said="${work}/start/said" \
    kit=/nix/store/kit workerUid=1001 senses=/nix/store/senses mycelium="${work}/saying" \
    maker="$2" "${BASH}" "${work}/start.sh" 2>&1) || fail "$1: the start ended $?: ${says}"
  [[ ${says} == *$'\n--lends-from\nhome\n'* ]] || fail "$1: no node started lending from home: ${says}"
}
# Where its account has no home, as outside a made machine, it keeps nothing.
starts start-no-home "${maker}"
[[ ! -e ${work}/start/home ]] || fail "start-no-home: a home was made for the record"
# Where it has one, the maker root kept is kept in its state folder.
mkdir "${work}/start/home"
starts start-home "${maker}"
got=$(cat -- "${work}/start/home/.local/state/mycelium/made-by" 2>/dev/null) || got='(none)'
[[ ${got} == home ]] || fail "start-home: made-by under the account's state holds '${got}', not 'home'"
# A keeper that fails is said, and the node starts all the same.
starts start-failing "${work}/failing"
[[ ${says} == *'mycelium-node: node-maker ended 3, so the maker may not be kept'* ]] ||
  fail "start-failing: the start said nothing of a keeper that failed: ${says}"

if ((fails > 0)); then
  printf '%s of the cases failed\n' "${fails}"
  exit 1
fi
printf 'every case kept its maker as it should\n'
