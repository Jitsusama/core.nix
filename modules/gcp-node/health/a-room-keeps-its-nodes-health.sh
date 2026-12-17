# shellcheck shell=bash
# The node's health keeper (node-health.sh, $1) keeps `mycelium health`'s
# line, of the realm root kept, whole in the health file, open to any
# reader, made beside it and renamed in; a read that fails, even saying
# something, hangs past its wait, holds past its end, says nothing or
# nothing but blanks leaves the last line as it was, fails, and says so
# in one line holding what the node said on its error; what the node
# says there beside a line it gives is said in one line too; a realm of
# any other shape is refused before the node is asked; and it leaves no
# half-written file beside it (KP0L6A f1bb47e4; 1OGSE7 d26a3343,
# f0bfdb9e). Run against a stand-in mycelium that keeps where it was
# asked to write and says the words it was given as its line, or as
# STAND_IN says: fails after saying half a line and two lines of why,
# says nothing, says only blanks, warns in two lines beside its line,
# hangs, or hangs deaf to the end it is told.
set -o errexit
set -o nounset
set -o pipefail

source=$1
here=${PWD}
fail() {
  echo "the node's health keeper $1" >&2
  [[ -z "${2-}" ]] || printf '%s\n' "$2" >&2
  exit 1
}

mkdir said kept elsewhere
echo rooms-test >said/realm
cat >mycelium <<STAND_IN
#!${BASH}
readlink -f /proc/\$\$/fd/1 >"${here}/asked"
case \${STAND_IN:-} in
  fails)
    printf 'half\\n'
    printf 'first\\n\\tsecond\\n' >&2
    exit 3
    ;;
  silent) exit 0 ;;
  blank)
    printf ' \\n\\n\\t\\n'
    exit 0
    ;;
  warns) printf 'careful\\nnow\\n' >&2 ;;
  hangs) exec sleep 20 ;;
  holds)
    trap '' TERM
    exec sleep 60
    ;;
esac
printf '{"words":"%s"}\n' "\$*"
STAND_IN
chmod 0755 mycelium
health=${here}/kept/health.json
keeps=(env -i PATH="${PATH}" TMPDIR="${here}/elsewhere" said="${here}/said" mycelium="${here}/mycelium" HEALTH_FILE="${health}")
line='{"words":"--realm rooms-test health --steer /var/lib/mycelium-steer"}'
others() {
  local left
  left=$(find kept -mindepth 1 ! -name health.json) || true
  [[ -z ${left} ]] || fail "$1" "${left}"
}

said=$(umask 077 && "${keeps[@]}" STAND_IN= "${BASH}" "${source}" 2>&1) ||
  fail "ends in error where the node answers" "${said}"
[[ -z ${said} ]] || fail "says something where the node answers" "${said}"
kept=$(<"${health}") || kept=''
[[ "${kept}" == "${line}" ]] || fail "keeps other than the node's line of its realm" "${kept}"
mode=$(stat -c %a "${health}")
[[ "${mode}" == 644 ]] || fail "keeps the line where not every reader may read it" "${mode}"
others "leaves a file beside the line it kept"
asked=$(<asked)
beside=$(realpath kept)
[[ "${asked}" == "${beside}/"* ]] || fail "makes the line elsewhere than beside the file" "${asked}"

# The node failing, hanging past the wait or saying nothing, the last
# line stays, the keeper fails, and it says why in one line, holding
# what the node said ($3).
stays() {
  local said kept
  if said=$("${keeps[@]}" STAND_IN="$1" "${BASH}" "${source}" 2>&1); then
    fail "ends well where the node $1" "${said}"
  fi
  [[ "${said}" == "mycelium-health: the node $2, so ${health} is left as it was${3-}" ]] ||
    fail "says other than one line of why where the node $1" "${said}"
  kept=$(<"${health}") || kept=''
  [[ "${kept}" == "${line}" ]] || fail "loses the last line where the node $1" "${kept}"
  others "leaves a file beside the line where the node $1"
}
stays fails "could not be read" " (the node said: first  second)"
stays hangs "could not be read"
stays silent "said nothing"
stays blank "said nothing"
SECONDS=0
stays holds "could not be read"
((SECONDS < 40)) || fail "outlasts its wait where the node holds past its end" "${SECONDS} s"

# The node warning beside its line, the line is kept and the warning
# said in one line.
rm -f "${health}"
said=$("${keeps[@]}" STAND_IN=warns "${BASH}" "${source}" 2>&1) ||
  fail "ends in error where the node warns" "${said}"
[[ "${said}" == "mycelium-health: the node said: careful now" ]] ||
  fail "says other than one line of what the node said where it warns" "${said}"
kept=$(<"${health}") || kept=''
[[ "${kept}" == "${line}" ]] || fail "keeps other than the node's line where it warns" "${kept}"

# A realm of any other shape is refused, the node never asked.
printf 'work --socket /tmp/x\n' >said/realm
rm -f asked
if said=$("${keeps[@]}" STAND_IN= "${BASH}" "${source}" 2>&1); then
  fail "asks the node of a realm of another shape" "${said}"
fi
[[ "${said}" == "mycelium-health: no realm is named in the metadata" ]] ||
  fail "takes a realm of another shape unsaid" "${said}"
kept=$(<"${health}") || kept=''
[[ "${kept}" == "${line}" ]] || fail "loses the last line where the realm is refused" "${kept}"
others "leaves a file beside the line where the realm is refused"
[[ ! -e asked ]] || fail "asks the node where the realm is refused"
echo "the node's health keeper keeps the node's line whole, open to all"
