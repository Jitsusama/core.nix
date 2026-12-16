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
# after its last pass, its last ask that went through or its last red
# kept, at a green the remote's main doesn't hold, on battery, with less
# free under /nix than the floor, with less memory free than the floor,
# while a cargo runs here or while another holds the lock. And it asks
# nothing while someone is at the Mac, since the switch starts the node
# again and cuts a terminal joined to a session through it: an ask
# waits, for as long as it is given, until nobody has touched a key or
# the pointer for the idle floor, and is left to the next look past
# that. Each is a wait, said to standard error at every look and kept in
# the record once, so a Mac that waits for days says so where it is
# read. What it can't read is a wait too, never leave to build or to
# ask. A file named held in its state holds every look: an ask of this
# is a person's to update-to-main, which its pause doesn't refuse, so
# the file is how a person keeps this Mac's node where it is.
#
# A check that fails is built once more at the next look, at whatever
# commit is then the green, since a test that races under load fails one
# run in many; two reds running are kept as a red, with the failed
# tests' names, and nothing is built again until the pace is over and
# the green has moved. An ask that update-to-main ends badly is asked
# once more at the next look; a second bad end is kept, and the green
# isn't asked for again. Each of the two is told once, to the command
# given after the settings, its line on standard input; a telling that
# fails is said and fails nothing.
#
# The record, <state>/record.jsonl, takes one line of JSON for each
# start and end of a build, each ask, each wait, each red kept and each
# ask refused twice. The lock, named apart, is a symbolic link whose
# target reads «PID keeps-up SHA» while a build runs here: a link is
# made whole or not at all, fails where one stands, and is read without
# opening anything. A builder that would have one cargo run at a time
# takes it the same way. It is taken from a holder whose process is gone
# and from any lock older than a build may run, and it is removed only
# by the look whose words it still holds. It is named apart since any
# builder writes it, a fenced one too, while the state is a folder only
# the account's unfenced programs should write: what is kept there says
# which green passed, and git runs what a folder it is run in names.
#
# It ends 0 whatever it did or waited for, 64 where its words are wrong
# and 69 where it can't read the green or keep its state, each said why.
# Its tools are found on PATH: git, nix, update-to-main, df, sysctl,
# pmset, pgrep, ioreg, find, ln, readlink, sleep and timeout.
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
  STATE/held           laid by a person, it holds every
                       look until it is removed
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
tells=("$@")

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
# How many days a build's and an ask's words are kept.
words_kept=30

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
# The state, and what lies one and two deep in it, may not be a link:
# one laid in a kept file's place would have this look write over
# whatever it names. Where that can't be read, nothing is kept either.
linked=""
[ ! -L "${state}" ] || linked=${state}
[ -n "${linked}" ] || linked=$(find "${state}" -maxdepth 2 -type l -print -quit 2>/dev/null) || {
  say "it can't read ${state} for links, so it keeps nothing there and builds nothing"
  exit 69
}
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

# A wait's line in the record, once: the last wait alone is remembered,
# so the same commit and reason at look after look is one line, and a
# wait that comes back after another is kept again. Its words are this
# file's own, with numbers it read and the check and input it held to a
# plain shape, so none holds what JSON would escape.
green=""
once() {
  local at row
  kept waits
  if [ "${was}" != "${green:-none} $1" ]; then
    stamp at "${EPOCHSECONDS}"
    printf -v row '{"step":"waits","at":"%s","sha":"%s","why":"%s"}' "${at}" "${green}" "$2"
    line "${row}"
    echo "${green:-none} $1" >"${state}/waits"
  fi
}
# A wait: said at every look, in the third word's fuller way where one
# is given, kept once, and the look's end.
waits() {
  say "${3:-$2}"
  once "$1" "$2"
  exit 0
}

# What is told of a red kept or an ask refused twice, to the command
# given after the settings.
tell() {
  [ "${#tells[@]}" -gt 0 ] || return 0
  "${tells[@]}" <<<"$1" >/dev/null 2>&1 ||
    say "the telling ended $?, so it is told nowhere but here"
}

[ ! -e "${state}/held" ] ||
  waits held "a file named held lies in its state, so it looks at nothing until that is removed"

# Git's own words go to standard error with this look's: a green unread
# for days is a sign-in that lapsed or a remote that moved, and only git
# says which.
listed=$(timeout "${look_within}" git ls-remote "${remote}" "${ref}") || listed=""
while read -r sha name; do
  [ "${name}" != "${ref}" ] || green=${sha}
done <<<"${listed}"
[[ ${green} =~ ${commit} ]] || {
  green=""
  say "${remote} named no commit as ${ref}, so nothing is judged"
  once unread "the remote named no commit as the ref, so nothing is judged"
  exit 69
}
# A green read ends what was kept of a look that read none.
kept waits
[[ ${was} != "none "* ]] || rm -f "${state}/waits"

now=${EPOCHSECONDS}
kept asked
read -r asked asked_at <<<"${was}" || true
kept passed
read -r passed passed_at <<<"${was}" || true
kept red
read -r red reds red_at <<<"${was}" || true
kept refused
read -r refused asks _ <<<"${was}" || true
[[ ${asked_at:-} =~ ${number} ]] || asked_at=0
[[ ${passed_at:-} =~ ${number} ]] || passed_at=0
[[ ${reds:-} =~ ${number} ]] || reds=0
[[ ${red_at:-} =~ ${number} ]] || red_at=0
[[ ${asks:-} =~ ${number} ]] || asks=0
[ "${refused:-}" = "${green}" ] || asks=0

# The node is asked at the green, the green is where a red was kept, or
# its ask was refused twice: nothing to do until the ref moves.
[ "${asked:-}" != "${green}" ] || exit 0
if [ "${red:-}" = "${green}" ] && [ "${reds}" -ge 2 ]; then
  exit 0
fi
[ "${asks}" -lt 2 ] || exit 0

# What the Mac can spare for a build, or for the system an ask builds,
# with the disk and the memory it has set as `free` and `memory`.
spare() {
  local available power shown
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

# Asks update-to-main for the node at the green once the Mac can spare
# the system's build and nobody is at it, and keeps how that ended. A
# switch that fails goes back to the system it left, and each of the two
# starts the node again, so an ask that ends badly is asked once more
# and no more.
ask() {
  local at rc=0 row said since until=$((EPOCHSECONDS + waits_for)) words
  spare
  while :; do
    since=$(idle)
    [ -n "${since}" ] || waits someone "it can't read whether someone is at the Mac"
    [ "${since}" -lt "${idle_floor}" ] || break
    [ "${EPOCHSECONDS}" -lt "${until}" ] ||
      waits someone "someone is at the Mac, so the green that passed here waits to be asked for"
    sleep "${reads_every}"
  done
  asks=$((asks + 1))
  words=${state}/logs/${green}.ask.${asks}.log
  timeout "${ask_within}" update-to-main ask --at "${input}=${green}" >"${words}" 2>&1 || rc=$?
  stamp at "${EPOCHSECONDS}"
  if [ "${rc}" -ne 0 ]; then
    echo "${green} ${asks} ${EPOCHSECONDS}" >"${state}/refused"
    [ "${asks}" -ge 2 ] || waits "ask ${rc}" \
      "update-to-main ended ${rc} asked for ${input} at the green, and is asked once more"
    printf -v row '{"step":"refused","at":"%s","sha":"%s","input":"%s","rc":%s}' \
      "${at}" "${green}" "${input}" "${rc}"
    line "${row}"
    said="update-to-main ended ${rc} at its second ask for ${input} at ${green}, which passed"
    said+=" here, so this Mac's node stays where it is until a newer green passes;"
    said+=" update-to-main's words are kept in ${words}"
    say "${said}"
    tell "${said}"
    exit 0
  fi
  printf -v row '{"step":"asked","at":"%s","sha":"%s","input":"%s"}' "${at}" "${green}" "${input}"
  line "${row}"
  echo "${green} ${EPOCHSECONDS}" >"${state}/asked"
  rm -f "${state}/waits" "${state}/refused"
  say "asked for ${input} at ${green}, which passed here"
}

# A green that passed here and isn't yet asked for is asked for, with
# nothing built again.
if [ "${passed:-}" = "${green}" ]; then
  ask
  exit 0
fi

# The pace is counted from its last build that passed, its last ask that
# went through or its last red kept, whichever is the latest. A pass
# counts whether or not its ask went through: an ask held for hours by
# someone at the Mac, or refused, would otherwise leave every newer
# green built at once.
last=${asked_at}
[ "${passed_at}" -le "${last}" ] || last=${passed_at}
if [ "${reds}" -ge 2 ] && [ "${red_at}" -gt "${last}" ]; then
  last=${red_at}
fi
if [ "${last}" -gt 0 ] && [ $((now - last)) -lt "${pace}" ]; then
  waits pace \
    "it last passed, moved or kept a red $((now - last)) s ago, and builds again once in ${pace} s"
fi
# A red kept is over with its pace: the green after it has its two
# tries. One red alone stands, and the build below is its second try at
# whatever the green now is, so a main that moves between two looks
# can't have a red check built at every green with none kept or told.
[ "${reds}" -lt 2 ] || reds=0

# Only a commit the remote's main holds is built. The ref is a name that
# whoever may push to the remote can set to any commit, and a build here
# runs what its commit says, with no sandbox on a Mac that has none; main
# moves only by a merge. So main's commits alone, no tree or file of
# them, are kept under the state and asked whether the green is among
# them. The commit's signature is update-to-main's to judge, before root
# builds anything of it.
#
# Kept without their trees, the commits are a partial clone, and git asks
# the remote by itself for a commit such a clone is named and lacks:
# the green, where main doesn't hold it. That is forbidden here, so a
# green off main is refused from what is kept and nothing of it is read.
export GIT_NO_LAZY_FETCH=1
# Made at each look, which changes nothing in one that stands and mends
# one a stopped look left half made.
git init -q --bare "${mains}" || {
  say "it can't keep the remote's main in ${mains}, so it builds nothing"
  exit 69
}
timeout "${main_within}" git --git-dir "${mains}" fetch -q --no-tags --filter=tree:0 "${remote}" \
  "+refs/heads/main:refs/heads/main" ||
  waits main "it can't read the remote's main, so it can't tell whether the green is on it"
# Git ends unsuccessfully for a commit main doesn't hold and for one it
# was never given, and says so only of the second: both are off main.
timeout "${look_within}" git --git-dir "${mains}" merge-base --is-ancestor "${green}" \
  refs/heads/main 2>/dev/null ||
  waits "off main" "the green is a commit the remote's main doesn't hold, so it isn't built"

spare

# One cargo at a time on the Mac: another's, or a build whose holder
# still runs.
running=0
pgrep -x cargo >/dev/null 2>&1 || running=$?
[ "${running}" -ne 0 ] || waits cargo "a cargo runs here already"
[ "${running}" -eq 1 ] || waits cargo "it can't read whether a cargo runs here"
mine="$$ keeps-up ${green}"
# Makes the lock, setting `taken` to how that ended. A folder standing
# in its place, or a link to one, is no place to make it: ln would lay
# the link inside.
take() {
  taken=1
  [ -d "${lock}" ] || taken=0
  [ "${taken}" -ne 0 ] || ln -sn "${mine}" "${lock}" 2>/dev/null || taken=$?
}
# Removes the lock where it still holds this look's words: one taken
# from this look, as past its age, is another's.
release() {
  local there
  there=$(readlink "${lock}" 2>/dev/null) || there=""
  [ "${there}" != "${mine}" ] || rm -f "${lock}"
}
take
if [ "${taken}" -ne 0 ]; then
  seen=$(readlink "${lock}" 2>/dev/null) || seen=""
  read -r holder _ <<<"${seen}" || true
  # A lock older than a build may run is nobody's: its holder ended
  # without removing it, as at a restart, and its number may by now be
  # another process's.
  aged=$(find "${lock}" -maxdepth 0 -mmin "+$((build_within / 60))" -print 2>/dev/null) || aged=""
  # A holder is gone only where the system says there is no such
  # process: one it may not signal, as another account's, still runs,
  # and what names no process at all is held to its age alone.
  runs=1
  if [[ ${holder:-} =~ ${number} ]]; then
    gone=$(kill -0 "${holder}" 2>&1) || {
      [[ ${gone} != *"No such process"* ]] || runs=0
    }
  fi
  if [ -z "${aged}" ] && [ "${runs}" -eq 1 ]; then
    waits lock "a build holds the lock" \
      "a build holds ${lock}: ${seen:-it is no link, and is taken once it is older than a build}"
  fi
  # Taken only as it was read: one made since is a living holder's.
  there=$(readlink "${lock}" 2>/dev/null) || there=""
  [ "${there}" != "${seen}" ] || rm -f "${lock}" 2>/dev/null || true
  take
  [ "${taken}" -eq 0 ] || waits lock "a build took the lock first, or it can't be made" \
    "a build took ${lock} first, or it can't be made there"
fi
trap release EXIT

# Words older than they are kept for go before more are written.
find "${state}/logs" -type f -mtime "+${words_kept}" -delete 2>/dev/null || true

try=$((reds + 1))
began=${EPOCHSECONDS}
log=${state}/logs/${green}.${try}.log
# What the Mac had as the build began, said in its start and its end.
had="\"try\":${try},\"free_mib\":${free},\"memory_level\":${memory}"
began_at=""
ended_at=""
stamp began_at "${began}"
row=""
printf -v row '{"step":"start","sha":"%s","began":"%s","check":"%s",%s}' \
  "${green}" "${began_at}" "${check}" "${had}"
line "${row}"
# The jobs and cores are all that bound the build: Nix's daemon runs it,
# at the daemon's own priority, whatever this look's is.
rc=0
timeout "${build_within}" nix build --no-link -L \
  --max-jobs "${jobs}" --cores "${cores}" "${flake}/${green}#${check}" >"${log}" 2>&1 || rc=$?
ended=${EPOCHSECONDS}
stamp ended_at "${ended}"

# The failed tests, as cargo names each in the build's log, fifty at
# most and none longer than two hundred letters: a name is letters,
# digits, underscores and colons, so none needs escaping in the record.
failed=""
names=""
named=0
# A log that names none ends grep unsuccessfully, which is no fault.
found=$(
  grep -oE 'test [A-Za-z0-9_:]{1,200} \.\.\. FAILED' "${log}" | cut -d ' ' -f 2 | sort -u
) || found=""
while read -r name; do
  [ -n "${name}" ] || continue
  [ "${named}" -lt 50 ] || break
  failed+="${failed:+,}\"${name}\""
  names+="${names:+ }${name}"
  named=$((named + 1))
done <<<"${found}"
ok=false
[ "${rc}" -ne 0 ] || ok=true
printf -v row '{"step":"end","sha":"%s","began":"%s","ended":"%s","rc":%s,"minutes":%s,%s' \
  "${green}" "${began_at}" "${ended_at}" "${rc}" "$(((ended - began) / 60))" \
  "\"passed\":${ok},${had},\"failed\":[${failed}]}"
line "${row}"
release
trap - EXIT

if [ "${rc}" -eq 0 ]; then
  echo "${green} ${ended}" >"${state}/passed"
  rm -f "${state}/red" "${state}/refused"
  asks=0
  ask
  exit 0
fi

# Timeout ends 124 where it stopped the build at its limit.
how="ended ${rc}"
[ "${rc}" -ne 124 ] || how="was stopped at its limit of ${build_within} s"
echo "${green} ${try} ${ended}" >"${state}/red"
if [ "${try}" -lt 2 ]; then
  say "the check ${how} at ${green}, and the green is built once more at the next look"
  exit 0
fi
said="the check ${check} failed here twice running, last at ${green}, where it ${how}, so this"
said+=" Mac's node stays where it is until a newer green passes:"
said+=" ${names:-no test is named, so the build itself failed};"
said+=" the build's words are kept in ${log}"
printf -v row '{"step":"red","at":"%s","sha":"%s","failed":[%s]}' \
  "${ended_at}" "${green}" "${failed}"
line "${row}"
say "${said}"
tell "${said}"
