# shellcheck shell=bash
# A made machine's launcher (run-as-worker.sh, $1) at a level that
# names a session's program, run over stand-ins: a sudo that keeps
# whom it was asked to run as and runs the rest, a session's program
# and a level's that each keep the words they were given. Held: a
# start of pi goes to the session's program as root, with the level
# and pi's own words; a sprout asked for no tree starts from anywhere
# but the folder every tree is cut in, and standing in that folder
# starts nothing and says why; any other run goes to the level's
# program as worker, its words as they came; a start behind a cut is
# one only where the cut's program is the launcher's own, which then
# runs as worker and says where the session begins, and behind any
# other program is a plain run; a carried session's arrival, eight
# words or ten, held or not, goes to the session's program as root
# as `--arrive` and its three names, who ordered it and why joined to
# their flags where one did, then `--` and the word pi is told first,
# its script never run, while the same words nine long or behind a
# cut are a plain run; either arrival behind a sprout's guard, held
# or not, is refused with 64 and one line saying so, and nothing
# starts; a session at rest's parked arrival, mycelium's
# nine words read by place and its script letter for letter, goes to
# the session's program as root from a launcher told that program
# lands one, as `--arrive`, its three names, who ordered it and why
# and `--parked` last, with no `--` and no word for pi, and the
# launcher ends as that program ended, while a word more or fewer, a
# letter of the script off, another name, another shell, or a cut
# or an owning before it is a plain run, today's arrival with
# `--parked` pasted on
# is today's arrival, and a launcher not told so runs the nine words
# as any command; the node's pass that lays a scratch
# ahead has the level's program that cuts trees ahead run first, as
# worker by the unfenced level's under timeout, with the pass's three
# names and `dropped` for a drop, standing in the root folder with no
# input and saying what it says to the journal alone, and then runs
# as it came, whatever that program came to, while a level that names
# none, the beside launcher and a run whose words are any other run
# it no such program; a
# launcher that isn't the beside one
# refuses a room beside's run, and the beside one refuses pi, a
# carried session's arrival, parked or not, and any run not a room
# beside's; and a launcher never told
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
# Each keeps its words and, in `order`, that it ran.
for program in session level; do
  printf 'printf "%%s\\n" "$@" >%q\necho %s >>%q\n' "${here}/${program}-given" \
    "${program}" "${here}/order" >"bin/${program}"
done
# The session's program ends as the file `session-ends` says, where
# there is one, as pi-carry's own end is the end of a parked arrival.
ends=${here}/session-ends
printf "[[ ! -e %q ]] || exit \"\$(<%q)\"\\n" "${ends}" "${ends}" >>bin/session
# The unfenced level's program, which keeps its words, where it stood
# and what its input was and, as the one program a cut may run would,
# says the folder the tree was cut in.
cat >bin/cut <<EOF
printf '%s\n' "\$@" >"${here}/cut-given"
echo cut >>"${here}/order"
pwd -P >"${here}/cut-stood"
readlink /proc/self/fd/0 >"${here}/cut-input"
echo "${here}/cut-tree"
EOF
# An unfenced level's program that fails, as one whose cut threw would.
printf 'printf "%%s\\n" "$@" >%q\nexit 70\n' "${here}/cut-given" >bin/failing
# The journal's writer, which keeps its words and, given no line to
# write, what it was fed, as logger reads its input only then.
cat >bin/says <<EOF
printf '%s\n' "\$*" >>"${here}/journal"
((\$# > 2)) || cat >>"${here}/journal"
EOF
echo 'a session typed this' >input
chmod +x bin/sudo bin/session bin/level bin/cut bin/failing bin/says
# The launcher as nixos.nix lays it at a level that starts sessions,
# naming the stand-ins and, unless $1 is `no-trees`, the trees' folder;
# given a word opening `beside`, it is the beside launcher; given a
# word ending `ahead`, it names a program that cuts trees ahead,
# given `failing-ahead`, an unfenced level's program that fails, and
# given a word ending `parks`, it is told its session's program lands
# a parked arrival.
laid() {
  local told=("trees=${here}/trees") only=0 unfenced=cut cuts='' lands=0
  [[ "${1-}" != no-trees ]] || told=()
  [[ "${1-}" != beside* ]] || only=1
  [[ "${1-}" != *ahead ]] || cuts=${here}/tree-ahead
  [[ "${1-}" != failing-ahead ]] || unfenced=failing
  [[ "${1-}" != *parks ]] || lands=1
  # Said empty where the level has none, and 0 where the machine's
  # session program lands none parked, as nixos.nix lays them.
  told+=("treeAhead=${cuts}" "landsParked=${lands}")
  printf '%s\n' "sudo=${here}/bin/sudo" "level=${here}/bin/level" "cut=${here}/bin/${unfenced}" \
    "treeCut=${here}/no-cut" "treeOwn=${here}/no-own" "session=${here}/bin/session" \
    "sessionLevel=strict" "besideOnly=${only}" "stops=${here}/no-stops" "${told[@]}" \
    "jq=false" "mv=false" "rm=false" "stopRuns=false" "systemdRun=false" \
    "cgroups=${here}/no-cgroups" "runtimes=${here}/no-runtimes" "sleep=sleep" \
    "timeout=within" "say=${here}/bin/says" "mycelium=false"
  cat -- "${launcher}"
}
laid >run
laid no-trees >untold
laid beside >only-beside
laid ahead >cuts-ahead
laid failing-ahead >fails-ahead
laid beside-ahead >only-beside-cuts-ahead
laid parks >lands-parked
laid beside-parks >only-beside-lands-parked
# Runs launcher $1 from folder $2 with the words after, keeping what
# it said on stderr in `said` and its exit in `ended`.
ended=0
from() {
  local launched=$1 folder=$2
  shift 2
  rm -f as session-given level-given cut-given cut-stood cut-input order journal
  ended=0
  # Given a file as its input, so a program given none is told from
  # one given the launcher's.
  (cd -- "${folder}" && exec "${BASH}" "${here}/${launched}" "$@") <input >/dev/null 2>said ||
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

# A start behind a cut by the launcher's own program has the tree cut
# as worker, by the unfenced level's program, and begins in it.
from run elsewhere -- sh -c x cut "${here}/no-cut" name zone sh -lc x mycelium r k pi first
((ended == 0)) || fail "ended ${ended} at a start behind its own cut: $(<said)"
gave cut-given "${here}/no-cut" name zone
gave session-given strict --begin-in "${here}/cut-tree" first
gave as worker root
# Behind any other program it is no cut: the whole run is worker's,
# by the level's program, and no session starts.
from run elsewhere -- sh -c x cut "${here}/other" name zone sh -lc x mycelium r k pi first
((ended == 0)) || fail "ended ${ended} at a start behind another's cut: $(<said)"
gave level-given sh -c x cut "${here}/other" name zone sh -lc x mycelium r k pi first
gave as worker
[[ ! -e session-given && ! -e cut-given ]] || fail "took another program for the one a cut may run"

# Fails unless the run just made went whole to the level's program,
# as worker, its words after $1 as they came, and started no session;
# $1 says which run it was.
plainly() {
  local which=$1
  shift
  ((ended == 0)) || fail "ended ${ended} at ${which}: $(<said)"
  gave level-given "$@"
  gave as worker
  [[ ! -e session-given ]] || fail "started a session for ${which}"
}
# Fails unless the run just made was refused as an arrival behind a
# sprout's guard: ended 64, said so in one line, and nothing ran, as
# worker or as root; $1 says which run it was.
refused() {
  local which=$1
  ((ended == 64)) || fail "ended ${ended}, not 64, at ${which}: $(<said)"
  [[ "$(<said)" == "run-as-worker: mycelium starts no arrival behind a sprout's guard"* &&
    "$(<said)" != *$'\n'* ]] || fail "said $(<said) of ${which}"
  [[ ! -e as && ! -e session-given && ! -e level-given ]] || fail "started ${which}"
}

# A carried session's arrival goes to the session's program, as root:
# `--arrive` and its three names, then `--` and the word pi is told
# first. Its script is never run, so what follows mycelium's own
# arrive in it is nothing to the launcher.
arrives="pi-carry arrive \"\$1\" --from \"\$2\" --session \"\$3\""
arrival=(sh -c "${arrives} || exit; and what follows" pi-carry QEST-1 kestrel s-1 'carry on')
from run elsewhere -- "${arrival[@]}"
((ended == 0)) || fail "ended ${ended} at a carried session's arrival: $(<said)"
gave session-given strict --arrive QEST-1 kestrel s-1 -- 'carry on'
gave as root
[[ ! -e level-given ]] || fail "handed a carried session's arrival to the level's program too"
# Held, it comes behind the login shell's words, and goes the same way.
from run elsewhere -- sh -lic x mycelium r k "${arrival[@]}"
((ended == 0)) || fail "ended ${ended} at a held arrival: $(<said)"
gave session-given strict --arrive QEST-1 kestrel s-1 -- 'carry on'
gave as root
# One an orchestrator ordered says who and why, each joined to its
# flag, so a reason opening with a dash is read as no flag.
byWhy=" --by=\"\$5\" --why=\"\$6\""
ordered=(sh -c "${arrives}${byWhy} || exit; and what follows" pi-carry QEST-1 kestrel s-1
  'carry on' ORCH1 '-a reason')
from run elsewhere -- "${ordered[@]}"
((ended == 0)) || fail "ended ${ended} at an ordered arrival: $(<said)"
gave session-given strict --arrive QEST-1 kestrel s-1 --by=ORCH1 '--why=-a reason' -- 'carry on'
gave as root
[[ ! -e level-given ]] || fail "handed an ordered arrival to the level's program too"
# Nine words long, or behind a cut, the same words are a plain run.
from run elsewhere -- "${ordered[@]:0:9}"
plainly "an arrival nine words long" "${ordered[@]:0:9}"
from run elsewhere -- sh -c x cut "${here}/no-cut" name zone "${arrival[@]}"
plainly "an arrival behind a cut" sh -c x cut "${here}/no-cut" name zone "${arrival[@]}"
[[ ! -e cut-given ]] || fail "cut a tree for an arrival behind a cut"
# Behind a sprout's guard, held or not, it is refused, and nothing
# starts: mycelium never makes that shape, so it is neither the
# arrival, whose guard would be dropped unrun, nor a plain run.
from run elsewhere -- sh -c guard sprout "${arrival[@]}"
refused "an arrival behind a sprout's guard"
from run elsewhere -- sh -lic x mycelium r k sh -c guard sprout "${ordered[@]}"
refused "a held, ordered arrival behind a sprout's guard"

# A session at rest arrives parked: mycelium's nine words, from a
# launcher told its session's program lands one, go to that program
# as root, as `--arrive` and its three names, who ordered it and why
# joined to their flags, and `--parked` last, with no `--` and no word
# for pi, since no pi starts. The launcher ends as that program ends,
# 75 where the session landed parked, so its hold reads parked.
parks="exec pi-carry arrive \"\$1\" --from \"\$2\" --session \"\$3\""
parks+=" --by=\"\$4\" --why=\"\$5\" --parked"
parked=(sh -c "${parks}" pi-carry QEST-1 kestrel s-1 ORCH1 '-a reason')
landed=(strict --arrive QEST-1 kestrel s-1 --by=ORCH1 '--why=-a reason' --parked)
echo 75 >session-ends
from lands-parked elsewhere -- "${parked[@]}"
rm session-ends
((ended == 75)) ||
  fail "ended ${ended}, not its session's program's 75, at a parked arrival: $(<said)"
gave session-given "${landed[@]}"
gave as root
[[ ! -e level-given ]] || fail "handed a parked arrival to the level's program too"
# Held, it comes behind the login shell's words, and goes the same way.
from lands-parked elsewhere -- sh -lic x mycelium r k "${parked[@]}"
((ended == 0)) || fail "ended ${ended} at a held parked arrival: $(<said)"
gave session-given "${landed[@]}"
gave as root
[[ ! -e level-given ]] || fail "handed a held parked arrival to the level's program too"
# A parked hold that is woken with no next command named starts its
# nine words again, its wake file standing (mycelium's holder): they
# go the same way a second time, the launcher ends as the program
# ends and with no end of its own, and it writes no wake file and
# takes none away, since the holder reads a 75 beside a wake file as
# a start to make again.
echo woken >wake
echo 75 >session-ends
MYCELIUM_WAKE=${here}/wake from lands-parked elsewhere -- sh -lic x mycelium r k "${parked[@]}"
rm session-ends
((ended == 75)) || fail "ended ${ended}, not 75, at a parked arrival started again: $(<said)"
gave session-given "${landed[@]}"
gave as root
gave wake woken
[[ -z "$(<said)" ]] || fail "said $(<said) of a parked arrival started again"
# And where that program fails, its end is the launcher's, never 75.
echo 64 >session-ends
from lands-parked elsewhere -- "${parked[@]}"
rm session-ends wake
((ended == 64)) || fail "ended ${ended}, not its session's program's 64, at a parked arrival"
# Only those nine words are one. A word more or fewer, another name
# for the program, another shell or flag, or a cut before them is a
# plain run, whole and as it came.
from lands-parked elsewhere -- "${parked[@]}" more
plainly "a parked arrival with a tenth word" "${parked[@]}" more
from lands-parked elsewhere -- "${parked[@]:0:8}"
plainly "a parked arrival eight words long" "${parked[@]:0:8}"
from lands-parked elsewhere -- sh -c "${parks}" carry QEST-1 kestrel s-1 ORCH1 '-a reason'
plainly "a parked arrival under another name" sh -c "${parks}" carry QEST-1 kestrel s-1 ORCH1 \
  '-a reason'
from lands-parked elsewhere -- sh -lic x mycelium r k sh -c "${parks}" carry QEST-1 kestrel s-1 \
  ORCH1 '-a reason'
plainly "a held parked arrival under another name" sh -lic x mycelium r k sh -c "${parks}" carry \
  QEST-1 kestrel s-1 ORCH1 '-a reason'
from lands-parked elsewhere -- sh -lc "${parked[@]:2}"
plainly "a parked arrival by a login shell" sh -lc "${parked[@]:2}"
from lands-parked elsewhere -- bash "${parked[@]:1}"
plainly "a parked arrival by another shell" bash "${parked[@]:1}"
from lands-parked elsewhere -- sh -c x cut "${here}/no-cut" name zone "${parked[@]}"
plainly "a parked arrival behind a cut" sh -c x cut "${here}/no-cut" name zone "${parked[@]}"
[[ ! -e cut-given ]] || fail "cut a tree for a parked arrival behind a cut"
# Behind a sprout's guard, held or not, they are refused as an
# arrival is, whether or not the launcher is told its session's
# program lands one: mycelium never makes that shape.
from lands-parked elsewhere -- sh -c guard sprout "${parked[@]}"
refused "a parked arrival behind a sprout's guard"
from lands-parked elsewhere -- sh -lic x mycelium r k sh -c guard sprout "${parked[@]}"
refused "a held parked arrival behind a sprout's guard"
from run elsewhere -- sh -c guard sprout "${parked[@]}"
refused "a parked arrival behind a sprout's guard, its program landing none"
# Nor behind a tree's owning, as an arrival isn't.
from lands-parked elsewhere -- sh -c x own "${here}/no-own" name "${parked[@]}"
plainly "a parked arrival behind an owning" sh -c x own "${here}/no-own" name "${parked[@]}"
from lands-parked elsewhere -- sh -c x own "${here}/no-own" name "${arrival[@]}"
plainly "an arrival behind an owning" sh -c x own "${here}/no-own" name "${arrival[@]}"
# Both arrivals are read behind each shape a hold's words come in,
# the login shell's six and the plain run's eight, whose first word
# is whatever shell the node names.
for hold in 'sh -lc x mycelium r k' '/bin/sh -c x mycelium j h r k'; do
  read -ra held <<<"${hold}"
  from lands-parked elsewhere -- "${held[@]}" "${parked[@]}"
  ((ended == 0)) || fail "ended ${ended} at a parked arrival behind ${hold}: $(<said)"
  gave session-given "${landed[@]}"
  gave as root
  from lands-parked elsewhere -- "${held[@]}" "${arrival[@]}"
  ((ended == 0)) || fail "ended ${ended} at an arrival behind ${hold}: $(<said)"
  gave session-given strict --arrive QEST-1 kestrel s-1 -- 'carry on'
  gave as root
done
# One nobody ordered comes with who and why empty, and is handed
# each flag bare, which the session's program reads as nobody's.
from lands-parked elsewhere -- "${parked[@]:0:7}" '' ''
((ended == 0)) || fail "ended ${ended} at a parked arrival nobody ordered: $(<said)"
gave session-given strict --arrive QEST-1 kestrel s-1 --by= --why= --parked
gave as root
# And so is a script any letter off mycelium's own: each row is that
# script with one thing changed.
unparked=${parks% --parked}
for other in \
  "${parks#exec }" \
  " ${parks}" \
  "${parks} " \
  "${parks} --whole" \
  "${parks}; pi" \
  "${parks%ed}" \
  "${unparked}" \
  "${unparked/ --by=/ --parked --by=}" \
  "${parks/--session \"/--session=\"}" \
  "${parks/\$4/\$6}" \
  "${parks/\$5/\$6}" \
  "${parks/--by=/--for=}" \
  "${parks/ arrive / ahead }" \
  "${parks/exec pi-carry/exec \/bin\/pi-carry}"; do
  [[ "${other}" != "${parks}" ]] || fail "was given mycelium's own script as one a letter off"
  from lands-parked elsewhere -- sh -c "${other}" "${parked[@]:3}"
  plainly "nine words whose script is ${other}" sh -c "${other}" "${parked[@]:3}"
done
# Today's arrival with `--parked` pasted on its script is today's
# arrival, eight words or ten, and is handed no `--parked`.
from lands-parked elsewhere -- sh -c "${arrives} --parked" "${arrival[@]:3}"
((ended == 0)) || fail "ended ${ended} at today's arrival with --parked pasted on: $(<said)"
gave session-given strict --arrive QEST-1 kestrel s-1 -- 'carry on'
from lands-parked elsewhere -- sh -c "${arrives}${byWhy} --parked" "${ordered[@]:3}"
((ended == 0)) || fail "ended ${ended} at an ordered arrival with --parked pasted on: $(<said)"
gave session-given strict --arrive QEST-1 kestrel s-1 --by=ORCH1 '--why=-a reason' -- 'carry on'
# And today's arrivals go from such a launcher as from any.
from lands-parked elsewhere -- "${arrival[@]}"
gave session-given strict --arrive QEST-1 kestrel s-1 -- 'carry on'
from lands-parked elsewhere -- "${ordered[@]}"
gave session-given strict --arrive QEST-1 kestrel s-1 --by=ORCH1 '--why=-a reason' -- 'carry on'
# A launcher not told its session's program lands one runs the nine
# words as any command, held or not, as every launcher did.
from run elsewhere -- "${parked[@]}"
plainly "a parked arrival its session's program lands none of" "${parked[@]}"
from run elsewhere -- sh -lic x mycelium r k "${parked[@]}"
plainly "a held parked arrival its session's program lands none of" sh -lic x mycelium r k \
  "${parked[@]}"

# The node's pass that lays a scratch ahead has the level's program
# that cuts trees ahead run first, as worker by the unfenced level's
# program and under timeout, with the pass's three names; then the
# pass itself runs as it came, by the level's program. The program
# stands in the root folder, not where its asker stood, is given no
# input, and what it says goes to the journal and not to the asker.
pass=(sh -lc x mycelium r k pi-carry ahead QEST-1 --session s-1 --from kestrel)
within=(within --kill-after=5 150 "${here}/tree-ahead")
from cuts-ahead elsewhere -- "${pass[@]}"
((ended == 0)) || fail "ended ${ended} at a pass ahead: $(<said)"
gave cut-given "${within[@]}" QEST-1 s-1 kestrel
gave level-given "${pass[@]}"
gave as worker worker
gave order cut level
gave cut-stood /
gave cut-input /dev/null
gave journal '-t run-as-worker-ahead' "${here}/cut-tree"
[[ -z "$(<said)" ]] || fail "said $(<said) to the asker of a pass ahead"
[[ ! -e session-given ]] || fail "started a session for a pass ahead"
# A name may be as long as 128 characters.
long=$(printf 'a%.0s' {1..128})
from cuts-ahead elsewhere -- "${pass[@]:0:10}" "${long}" --from kestrel
gave cut-given "${within[@]}" QEST-1 "${long}" kestrel
# A dropped landing's pass says so, as the word `dropped`, and the
# program may be named by a path.
dropped=(sh -lc x mycelium r k /store/bin/pi-carry ahead QEST-1 --session s-1 --from kestrel --dropped)
from cuts-ahead elsewhere -- "${dropped[@]}"
((ended == 0)) || fail "ended ${ended} at a dropped pass ahead: $(<said)"
gave cut-given "${within[@]}" QEST-1 s-1 kestrel dropped
gave level-given "${dropped[@]}"
# Whatever that program comes to, the pass runs, and the journal is
# told how it ended.
from fails-ahead elsewhere -- "${pass[@]}"
((ended == 0)) || fail "ended ${ended} at a pass ahead whose trees couldn't be cut: $(<said)"
gave cut-given "${within[@]}" QEST-1 s-1 kestrel
gave level-given "${pass[@]}"
gave journal '-t run-as-worker-ahead' "-t run-as-worker -- cutting s-1's trees ahead ended 70"
# A level that names no such program runs the pass as any command,
# and so does the beside launcher, whatever it names.
from run elsewhere -- "${pass[@]}"
((ended == 0)) || fail "ended ${ended} at a pass ahead with no program to cut by: $(<said)"
gave level-given "${pass[@]}"
gave as worker
[[ ! -e cut-given ]] || fail "cut trees ahead by a program it was never given"
from only-beside-cuts-ahead elsewhere --beside -- "${pass[@]}"
((ended == 0)) || fail "ended ${ended} at a room beside's pass ahead: $(<said)"
gave level-given "${pass[@]}"
[[ ! -e cut-given ]] || fail "cut trees ahead for a room beside's run"
# Only the pass's own words reach it: a word more, a name that is no
# plain word, another program, another shell or other flags don't.
# Each row but the first is the pass with one thing changed.
for other in \
  "sh -lc x mycelium r k pi-carry ahead QEST-1 --session s-1 --from kestrel --dropped more" \
  "sh -lc x mycelium r k pi-carry ahead QEST-1 --session s-1 --from kestrel --whole" \
  "sh -lc x mycelium r k pi-carry ahead QEST-1 --session s-1 --to kestrel" \
  "sh -lc x mycelium r k pi-carry ahead QEST-1 --sessions s-1 --from kestrel" \
  "sh -lc x mycelium r k pi-carry ahead QEST-1 --session s-1 --from" \
  "sh -lc x mycelium r k pi-carry ahead .QEST-1 --session s-1 --from kestrel" \
  "sh -lc x mycelium r k pi-carry ahead QEST/1 --session s-1 --from kestrel" \
  "sh -lc x mycelium r k pi-carry ahead QEST-1 --session -s-1 --from kestrel" \
  "sh -lc x mycelium r k pi-carry ahead QEST-1 --session s:1 --from kestrel" \
  "sh -lc x mycelium r k pi-carry ahead QEST-1 --session ${long}a --from kestrel" \
  "sh -lc x mycelium r k pi-carry ahead QEST-1 --session s-1 --from ." \
  "sh -lc x mycelium r k pi-carry ahead QEST-1 --session s-1 --from kes/trel" \
  "sh -lc x mycelium r k pi-carry ahead QEST-1 --session s-1 --from késtrel" \
  "sh -lc x mycelium r k pi-carry arrive QEST-1 --session s-1 --from kestrel" \
  "sh -lc x mycelium r k carry ahead QEST-1 --session s-1 --from kestrel" \
  "sh -lic x mycelium r k pi-carry ahead QEST-1 --session s-1 --from kestrel" \
  "/bin/sh -c x mycelium j h r k pi-carry ahead QEST-1 --session s-1 --from kestrel" \
  "pi-carry ahead QEST-1 --session s-1 --from kestrel"; do
  read -r -a words <<<"${other}"
  from cuts-ahead elsewhere -- "${words[@]}"
  ((ended == 0)) || fail "ended ${ended} at ${other}: $(<said)"
  gave level-given "${words[@]}"
  gave as worker
  [[ ! -e cut-given ]] || fail "cut trees ahead for ${other}"
done

# A room beside's run goes to the beside launcher alone, which starts
# no session and runs nothing else.
from run elsewhere --beside -- echo hello
((ended == 64)) || fail "ended ${ended}, not 64, at a room beside's run"
[[ ! -e as ]] || fail "ran a room beside's run it refused"
from only-beside elsewhere --beside -- sh -lc x mycelium r k pi first
((ended == 77)) || fail "ended ${ended}, not 77, at a room beside's start of pi"
[[ ! -e as ]] || fail "started a room beside's pi"
from only-beside elsewhere --beside -- "${arrival[@]}"
((ended == 77)) || fail "ended ${ended}, not 77, at a room beside's arrival"
[[ ! -e as ]] || fail "started a room beside's arrival"
from only-beside-lands-parked elsewhere --beside -- "${parked[@]}"
((ended == 77)) || fail "ended ${ended}, not 77, at a room beside's parked arrival"
[[ ! -e as ]] || fail "started a room beside's parked arrival"
from only-beside-lands-parked elsewhere --beside -- sh -c guard sprout "${parked[@]}"
refused "a room beside's parked arrival behind a sprout's guard"
from only-beside elsewhere --beside -- echo hello
((ended == 0)) || fail "ended ${ended} at a room beside's run: $(<said)"
gave level-given echo hello
gave as worker
from only-beside elsewhere -- echo hello
((ended == 64)) || fail "ended ${ended}, not 64, at a run the beside launcher wasn't sent"

# The control: a launcher never told the trees' folder starts no
# session, so the folder is read at every start of one.
from untold elsewhere -- sh -lc x mycelium r k pi first
((ended != 0)) || fail "started a session without being told the trees' folder"
[[ ! -e session-given ]] || fail "started a session without being told the trees' folder"
echo "a launcher starts a session at its level"
