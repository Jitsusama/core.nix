# shellcheck shell=bash
# Keeps a Mac's mycelium node at the newest green its own check passed
# at, with nobody asked (darwin.nix runs it each quarter of an hour). A
# Mac's node moved only when a session built mycelium's check there and
# another named the commit, and on 16 December 2026 it stood three days
# behind every other machine with nobody having seen it.
#
# One look: it reads the commit a ref names on the remote, the green, and
# where that isn't the commit it last asked for, it builds the check at
# that commit here; where the check passes it asks update-to-main to
# build the system with the input the node is built from at that commit,
# which update-to-main does only for an input it follows when asked, a
# commit on that input's main, signed, and never one behind what the
# machine ran. So the lock's pin of the input is only the floor.
#
# It builds nothing while the Mac can't spare it: sooner than the pace
# after its last ask went through or its last red was kept, at a green
# the remote's main doesn't hold, on battery,
# with less free under /nix than the floor, with less memory free than
# the floor, while a cargo runs here or while another holds the lock.
# And it asks nothing while someone is at the Mac, since the switch
# starts the node again and cuts a terminal joined to a session through
# it: an ask waits, for as long as it is given, until nobody has touched
# a key or the pointer for the idle floor, and is left to the next look
# past that. Each is a wait, said to standard error at every look and
# kept in the record once for each commit and reason, so a Mac that
# waits for days says so where it is read. What it can't read is a wait
# too, never leave to build or to ask.
#
# A check that fails is built once more at the next look, since a test
# that races under load fails one run in many; one that fails twice at a
# commit is kept as red, with its failed tests' names, and never built
# there again: the next green is the next try, once the pace is over. A
# red so kept is told once, to the command given after the settings, its
# line on standard input; a telling that fails is said and fails nothing.
#
# The record, <state>/record.jsonl, takes one line of JSON for each
# start and end of a build, each ask, each wait and each red kept. The
# lock, a file named apart, holds «PID keeps-up SHA» while a build runs
# here, and is the one any other builder on the Mac takes, the same way,
# for a build of its own: made only where none stands, and taken from a
# holder whose process is gone. It is named apart since any builder
# writes it, a fenced one too, while the state is a folder only the
# account's unfenced programs should write: what is kept there says
# which green passed, and git runs what a folder it is run in names.
#
# It ends 0 whatever it did or waited for, 64 where its words are wrong
# and 69 where it can't read the green or keep its state, each said why.
# Its tools are found on PATH: git, nix, update-to-main, df, sysctl,
# pmset, pgrep, ioreg, find, nice, sleep and timeout.
#
# usage: keeps-up.sh <remote> <ref> <flake> <check> <input> <state>
#          <lock> <pace s> <free MiB> <memory level> <jobs> <cores>
#          <idle s> <waits s> [<tell>...]
set -euo pipefail

# Its help, in the shape every command of ours takes (docs/commands.md),
# by hand; darwin.nix's wrapper is the command a person types.
case "${1:-}" in
-h | --help)
  cat <<'EOF'
mycelium-keeps-up  move this Mac's node to the newest green

  One look: reads the commit REF names on REMOTE, builds
  CHECK of FLAKE at it on this Mac and, where that passes,
  asks update-to-main for INPUT at that commit. It waits
  rather than builds while the Mac can't spare it, and
  rather than asks while someone is at it. Its agent runs
  it each quarter of an hour with the machine's settings;
  typed, it takes the same fourteen words.

USAGE
  mycelium-keeps-up REMOTE REF FLAKE CHECK INPUT STATE
      LOCK PACE FREE_MIB MEMORY_LEVEL JOBS CORES IDLE
      WAITS [TELL...]

FILES
  STATE/record.jsonl   a line for each build, ask, wait
                       and red kept
  STATE/logs/          each build's and each ask's words
  LOCK                 the lock a build on this Mac holds

EXIT
  0   it built, asked, waited or had nothing to do
  64  its words are wrong
  69  it can't read the green or keep its state
EOF
  exit 0
  ;;
*) ;;
esac

say() {
  echo "keeps-up: $*" >&2
}

[ "$#" -ge 14 ] || {
  say "it takes 14 words or more, given $#: <remote> <ref> <flake> <check> <input> <state>" \
    "<lock> <pace s> <free MiB> <memory level> <jobs> <cores> <idle s> <waits s> [<tell>...]"
  exit 64
}
remote=$1
ref=$2
flake=$3
check=$4
input=$5
state=$6
lock=$7
pace=$8
free_floor=$9
memory_floor=${10}
jobs=${11}
cores=${12}
idle_floor=${13}
waits_for=${14}
shift 14

# At most 18 digits with no leading zero, as bash's integers hold and
# never read as octal.
number='^(0|[1-9][0-9]{0,17})$'
commit='^[0-9a-f]{40}$'
for given in "${pace}" "${free_floor}" "${memory_floor}" "${jobs}" "${cores}" "${idle_floor}" \
  "${waits_for}"; do
  [[ ${given} =~ ${number} ]] || {
    say "${given} is no whole number of at most 18 digits with no leading zero"
    exit 64
  }
done
# The record writes these two as they are given, so neither may hold
# what JSON would escape.
plain='^[A-Za-z0-9_./-]+$'
for given in "${check}" "${input}"; do
  [[ ${given} =~ ${plain} ]] || {
    say "${given} names no check or input: letters, digits, dots, dashes, underscores and slashes"
    exit 64
  }
done

# The longest a look at the remote, a build and an ask may each take: one
# that hangs would hold every look after it, since one runs at a time.
look_within=60
# And the longest reading main's commits may: the first read brings every
# commit main holds, some tens of megabytes.
main_within=600
build_within=$((3 * 60 * 60))
ask_within=$((2 * 60 * 60))
# How often an ask that waits for nobody at the Mac reads again.
reads_every=20

record=${state}/record.jsonl
mains=${state}/main.git
mkdir -p "${state}/logs" || {
  say "it can't make ${state}/logs, so it keeps nothing and builds nothing"
  exit 69
}
# The lock's folder, where it names one; a lock it can't make there is a
# wait below.
case "${lock}" in
*/*) mkdir -p "${lock%/*}" 2>/dev/null || true ;;
*) ;;
esac
# Nothing it keeps may be a link: one laid in a kept file's place would
# have this look write over whatever it names.
linked=""
[ ! -L "${state}" ] || linked=${state}
# A find that fails names nothing, and the writes below say why.
[ -n "${linked}" ] || linked=$(find "${state}" -maxdepth 2 -type l -print -quit 2>/dev/null) ||
  linked=""
[ -z "${linked}" ] || {
  say "${linked} is a link, so it keeps nothing there and builds nothing"
  exit 69
}

# A second of the clock as the record writes one, set as the variable
# named.
stamp() {
  TZ=UTC printf -v "$1" '%(%FT%TZ)T' "$2"
}

# One line of the record, written whole.
line() {
  printf '%s\n' "$1" >>"${record}" || {
    say "it can't write ${record}"
    exit 69
  }
}

# The first line of a kept file, or nothing, set as `was`.
kept() {
  was=""
  [ ! -f "${state}/$1" ] || read -r was <"${state}/$1" || true
}

listed=$(timeout "${look_within}" git ls-remote "${remote}" "${ref}" 2>/dev/null) || listed=""
green=""
while read -r sha name; do
  [ "${name}" != "${ref}" ] || green=${sha}
done <<<"${listed}"
[[ ${green} =~ ${commit} ]] || {
  say "${remote} named no commit as ${ref}, so nothing is judged"
  exit 69
}

now=${EPOCHSECONDS}
kept asked
read -r asked asked_at <<<"${was}" || true
kept red
read -r red tries red_at <<<"${was}" || true
kept passed
passed=${was}
[[ ${asked_at:-} =~ ${number} ]] || asked_at=""
[[ ${tries:-} =~ ${number} ]] || tries=0
[[ ${red_at:-} =~ ${number} ]] || red_at=""
# When it last moved the node or kept a red, whichever is the later: the
# pace is counted from there.
last=${asked_at}
if [ "${tries}" -ge 2 ] && [ -n "${red_at}" ] && [ "${red_at}" -gt "${last:-0}" ]; then
  last=${red_at}
fi
[ "${red:-}" = "${green}" ] || tries=0

# The node is asked at the green, or the green is kept red: nothing to do
# until the ref moves.
[ "${asked:-}" != "${green}" ] || exit 0
[ "${tries}" -lt 2 ] || exit 0

# A wait, said at every look and kept once for each commit and reason.
# Its words are this file's own and hold nothing JSON would escape.
waits() {
  local at row
  say "$2"
  kept waits
  if [ "${was}" != "${green} $1" ]; then
    stamp at "${EPOCHSECONDS}"
    printf -v row '{"step":"waits","at":"%s","sha":"%s","why":"%s"}' "${at}" "${green}" "$2"
    line "${row}"
    echo "${green} $1" >"${state}/waits"
  fi
  exit 0
}

# How many seconds since a key or the pointer was last touched, or
# nothing where that can't be read: HIDIdleTime counts them in
# nanoseconds.
idle() {
  local read_as='"HIDIdleTime" = ([0-9]{1,18})$' seen told
  seen=$(ioreg -c IOHIDSystem -d 4 -r -k HIDIdleTime 2>/dev/null) || seen=""
  while read -r told; do
    if [[ ${told} =~ ${read_as} ]]; then
      echo $((BASH_REMATCH[1] / 1000000000))
      return
    fi
  done <<<"${seen}"
}

# Asks update-to-main for the node at the green once nobody is at the
# Mac, and keeps that it did.
ask() {
  local at rc=0 row since until=$((EPOCHSECONDS + waits_for))
  while :; do
    since=$(idle)
    [ -n "${since}" ] || waits someone "it can't read whether someone is at the Mac"
    [ "${since}" -lt "${idle_floor}" ] || break
    [ "${EPOCHSECONDS}" -lt "${until}" ] ||
      waits someone "someone is at the Mac, so the green that passed here waits to be asked for"
    sleep "${reads_every}"
  done
  timeout "${ask_within}" update-to-main ask --at "${input}=${green}" \
    >"${state}/logs/${green}.ask.log" 2>&1 || rc=$?
  [ "${rc}" -eq 0 ] || waits "ask ${rc}" \
    "update-to-main ended ${rc} asked for ${input} at the green, and is asked again"
  stamp at "${EPOCHSECONDS}"
  printf -v row '{"step":"asked","at":"%s","sha":"%s","input":"%s"}' "${at}" "${green}" "${input}"
  line "${row}"
  echo "${green} ${EPOCHSECONDS}" >"${state}/asked"
  rm -f "${state}/waits"
  say "asked for ${input} at ${green}, which passed here"
}

if [ -n "${last}" ] && [ $((now - last)) -lt "${pace}" ]; then
  waits pace "it last moved or kept a red $((now - last)) s ago, and looks again once in ${pace} s"
fi

if [ "${passed}" = "${green}" ]; then
  ask
  exit 0
fi

# Only a commit the remote's main holds is built. The ref is a name that
# whoever may push to the remote can set to any commit, and a build here
# runs what its commit says, with no sandbox on a Mac that has none; main
# moves only by a merge. So main's commits alone, no tree or file of
# them, are kept under the state and asked whether the green is among
# them. The commit's signature is update-to-main's to judge, before root
# builds anything of it.
if [ ! -d "${mains}" ]; then
  git init -q --bare "${mains}" 2>/dev/null || {
    say "it can't keep the remote's main in ${mains}, so it builds nothing"
    exit 69
  }
fi
timeout "${main_within}" git -C "${mains}" fetch -q --no-tags --filter=tree:0 "${remote}" \
  "+refs/heads/main:refs/heads/main" 2>/dev/null ||
  waits main "it can't read the remote's main, so it can't tell whether the green is on it"
git -C "${mains}" merge-base --is-ancestor "${green}" refs/heads/main 2>/dev/null ||
  waits "off main" "the green is a commit the remote's main doesn't hold, so it isn't built"

# What the Mac can spare for a build.
power=$(pmset -g batt 2>/dev/null) || power=""
[[ ${power} == *"'AC Power'"* ]] || waits power "it isn't on mains, or can't read whether it is"
free=""
shown=$(df -m /nix 2>/dev/null) || shown=""
while read -r _ _ _ available _; do
  free=${available}
done <<<"${shown}"
[[ ${free} =~ ${number} ]] || waits disk "it can't read how much is free under /nix"
[ "${free}" -ge "${free_floor}" ] ||
  waits disk "${free} MiB are free under /nix, under its floor of ${free_floor}"
memory=$(sysctl -n kern.memorystatus_level 2>/dev/null) || memory=""
[[ ${memory} =~ ${number} ]] || waits memory "it can't read the memory level"
[ "${memory}" -ge "${memory_floor}" ] ||
  waits memory "the memory level is ${memory}, under its floor of ${memory_floor}"

# One cargo at a time on the Mac: another's, or a build whose holder
# still runs.
running=0
pgrep -x cargo >/dev/null 2>&1 || running=$?
[ "${running}" -ne 0 ] || waits cargo "a cargo runs here already"
[ "${running}" -eq 1 ] || waits cargo "it can't read whether a cargo runs here"
mine="$$ keeps-up ${green}"
if ! (set -o noclobber && echo "${mine}" >"${lock}") 2>/dev/null; then
  read -r holder _ <"${lock}" || holder=""
  if [[ ${holder} =~ ${number} ]] && kill -0 "${holder}" 2>/dev/null; then
    waits lock "a build holds ${lock}"
  fi
  rm -f "${lock}"
  (set -o noclobber && echo "${mine}" >"${lock}") 2>/dev/null ||
    waits lock "a build took ${lock} first"
fi
trap 'rm -f "${lock}"' EXIT

try=$((tries + 1))
began=${EPOCHSECONDS}
log=${state}/logs/${green}.log
# What the Mac had as the build began, said in its start and its end.
had="\"try\":${try},\"free_mib\":${free},\"memory_level\":${memory}"
began_at=""
ended_at=""
stamp began_at "${began}"
row=""
printf -v row '{"step":"start","sha":"%s","began":"%s","check":"%s",%s}' \
  "${green}" "${began_at}" "${check}" "${had}"
line "${row}"
rc=0
timeout "${build_within}" nice -n 19 nix build --no-link -L \
  --max-jobs "${jobs}" --cores "${cores}" "${flake}/${green}#${check}" >"${log}" 2>&1 || rc=$?
ended=${EPOCHSECONDS}
stamp ended_at "${ended}"

# The failed tests, as cargo names each in the build's log, fifty at
# most: a name is letters, digits, underscores and colons, so none needs
# escaping in the record.
failed=""
names=""
# A log that names none ends grep unsuccessfully, which is no fault.
found=$(
  grep -oE 'test [A-Za-z0-9_:]+ \.\.\. FAILED' "${log}" | cut -d ' ' -f 2 | sort -u | head -n 50
) || found=""
while read -r name; do
  [ -n "${name}" ] || continue
  failed+="${failed:+,}\"${name}\""
  names+="${names:+ }${name}"
done <<<"${found}"
ok=false
[ "${rc}" -ne 0 ] || ok=true
printf -v row '{"step":"end","sha":"%s","began":"%s","ended":"%s","rc":%s,"minutes":%s,%s' \
  "${green}" "${began_at}" "${ended_at}" "${rc}" "$(((ended - began) / 60))" \
  "\"passed\":${ok},${had},\"failed\":[${failed}]}"
line "${row}"
rm -f "${lock}"
trap - EXIT

if [ "${rc}" -eq 0 ]; then
  echo "${green}" >"${state}/passed"
  rm -f "${state}/red"
  ask
  exit 0
fi

echo "${green} ${try} ${ended}" >"${state}/red"
if [ "${try}" -lt 2 ]; then
  say "the check ended ${rc} at ${green}, and is built once more at the next look"
  exit 0
fi
said="the check ${check} failed twice here at ${green}, so this Mac's node stays where it is"
said+=" until a newer green passes: ${names:-no test is named, so the build itself failed};"
said+=" the build's words are kept in ${log}"
printf -v row '{"step":"red","at":"%s","sha":"%s","failed":[%s]}' \
  "${ended_at}" "${green}" "${failed}"
line "${row}"
say "${said}"
if [ "$#" -gt 0 ]; then
  "$@" <<<"${said}" >/dev/null 2>&1 ||
    say "the telling ended $?, so the red is told nowhere but here"
fi
