# shellcheck shell=bash
# A made machine's launcher (run-as-worker.sh, $1) at a level that
# names a session's program, run over stand-ins: a sudo that keeps
# whom it was asked to run as and runs the rest, a session's program
# and a level's that each keep the words they were given. Held: a
# start of pi goes to the session's program as root, with the level
# and pi's own words; a sprout asked for no tree starts from anywhere
# but the folder every tree is cut in, and standing in that folder
# starts nothing and says why; any other run goes to the level's
# program as worker, its words as they came; a launcher that isn't the
# beside one refuses a room beside's run; and a launcher never told
# the trees' folder starts no session, so the word nixos.nix, beside
# this, gives it is the one the launcher reads.
set -o errexit
set -o nounset
set -o pipefail

launcher=$1
# By the kernel's own name for it, which the launcher tells a start
# standing in the trees' folder by.
here=$(pwd -P)
fail() {
  echo "a launcher $1" >&2
  exit 1
}

mkdir -p bin trees elsewhere
cat >bin/sudo <<EOF
[[ "\${1-}" == -n && "\${2-}" == -u && "\${4-}" == -- ]] || exit 64
echo "\$3" >>"${here}/as"
shift 4
exec "\$@"
EOF
for program in session level; do
  printf 'printf "%%s\\n" "$@" >%q\n' "${here}/${program}-given" >"bin/${program}"
done
chmod +x bin/sudo bin/session bin/level
# The launcher as nixos.nix lays it at a level that starts sessions,
# naming the stand-ins and, unless $1 is `no-trees`, the trees' folder.
laid() {
  local told=("trees=${here}/trees")
  [[ "${1-}" != no-trees ]] || told=()
  printf '%s\n' "sudo=${here}/bin/sudo" "level=${here}/bin/level" "cut=${here}/bin/level" \
    "treeCut=${here}/no-cut" "treeOwn=${here}/no-own" "session=${here}/bin/session" \
    "sessionLevel=strict" "besideOnly=0" "stops=${here}/no-stops" "${told[@]}" \
    "jq=false" "mv=false" "rm=false" "stopRuns=false" "systemdRun=false" \
    "cgroups=${here}/no-cgroups" "runtimes=${here}/no-runtimes" "sleep=sleep" "say=true" \
    "mycelium=false"
  cat -- "${launcher}"
}
laid >run
laid no-trees >untold
# Runs launcher $1 from folder $2 with the words after, keeping what
# it said on stderr in `said` and its exit in `ended`.
ended=0
from() {
  local launched=$1 folder=$2
  shift 2
  rm -f as session-given level-given
  ended=0
  (cd -- "${folder}" && exec "${BASH}" "${here}/${launched}" "$@") </dev/null >/dev/null 2>said ||
    ended=$?
}
# Fails unless file $1 holds the words after it, a line each.
gave() {
  local file=$1 wanted kept=''
  shift
  printf -v wanted '%s\n' "$@"
  [[ ! -f "${file}" ]] || kept=$(<"${file}")
  [[ "${kept}"$'\n' == "${wanted}" ]] ||
    fail "gave ${file} ${kept//$'\n'/ }, not ${wanted//$'\n'/ }: $(<said)"
}

# A held start of pi goes to the session's program, as root.
from run elsewhere -- sh -lc x mycelium r k pi first 'two words'
((ended == 0)) || fail "ended ${ended} at a start of pi: $(<said)"
gave session-given strict first 'two words'
gave as root
[[ ! -e level-given ]] || fail "handed a start of pi to the level's program too"

# A sprout asked for no tree starts where it stands, the guard passed
# over, unless that is the folder every tree is cut in.
from run elsewhere -- sh -c guard sprout pi hello
((ended == 0)) || fail "ended ${ended} at a sprout standing elsewhere: $(<said)"
gave session-given strict hello
from run trees -- sh -c guard sprout pi hello
((ended == 1)) || fail "ended ${ended}, not 1, at a sprout standing in the trees' folder"
[[ "$(<said)" == *"nothing was started"* ]] || fail "said $(<said) of a sprout with no tree"
[[ ! -e session-given && ! -e as ]] || fail "started a sprout standing in the trees' folder"

# Any other run is worker's, by the level's program.
from run elsewhere -- echo 'two words'
((ended == 0)) || fail "ended ${ended} at a plain run: $(<said)"
gave level-given echo 'two words'
gave as worker
[[ ! -e session-given ]] || fail "started a session for a plain run"

# A room beside's run goes to the beside launcher alone.
from run elsewhere --beside -- echo hello
((ended == 64)) || fail "ended ${ended}, not 64, at a room beside's run"
[[ ! -e as ]] || fail "ran a room beside's run it refused"

# The control: a launcher never told the trees' folder starts no
# session, so the folder is read at every start of one.
from untold elsewhere -- sh -lc x mycelium r k pi first
((ended != 0)) || fail "started a session without being told the trees' folder"
[[ ! -e session-given ]] || fail "started a session without being told the trees' folder"
echo "a launcher starts a session at its level"
