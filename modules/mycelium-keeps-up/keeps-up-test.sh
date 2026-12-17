#!/usr/bin/env bash
# The test of keeps-up.sh, which keeps a Mac's mycelium node at the
# newest green its own check passed at. One look at a new green builds
# the check there, with the jobs and cores it is given and inside its
# limit, and asks update-to-main for the input at that commit once it
# passes; a green asked for is left alone; a red is built once more, at
# whatever the green then is, and two reds running are kept with the
# failed tests' names, told once and not built again; the pace holds a
# look after a pass, a move and a kept red alike; a green the remote's
# main doesn't hold, a main it can't read, battery, a full disk, short
# memory, a cargo running and a lock another holds are each a wait kept
# once in the record, and so is each of those it can't read; a lock
# whose holder is gone, or older than a build may run, is taken, and one
# taken from it during its build is left; someone at the Mac holds the
# ask and not the build, and what passed is asked for at a later look
# with nothing built again, whatever the green then is, and given up
# and told where the green is behind it; an ask update-to-main refuses
# or doesn't answer is asked again at each look, each saying how far
# its count has come, and given up, kept and told with
# update-to-main's why once its refusals have counted a pace, the time
# from one to the next for a sixth of it at the most, rounded up,
# whatever gap, clock set back or count it can't read lies between
# them, so the green after it is built; one that
# fails, or whose daemon stops answering after a switch began, is asked
# once more, then kept and told, and told a second time after the
# node's read where the first telling failed and that read didn't
# leave the node silent and untold, and told though the record can't
# be written by then, as a red kept and a node silent after an ask
# that went through are, or the log can't be; a file named held
# holds every look,
# and the ask of one it was laid under, and is one line of the record;
# a green behind what it asked for isn't built; the build's cache is
# made anew once it is as old as words are kept; and it can't tell,
# building nothing, from a remote that names no commit, words that are
# wrong, a record it can't write, a build's or an ask's words it can't
# keep, each a line of the record once, or a kept file that is a link,
# while a read whose words it can't keep is made all the same; it
# builds nothing where it can't keep a pass or a red and asks for
# nothing where it can't keep an ask or a failure, each a line of the
# record once; and an ask that went through, one put off, a switch
# that failed and a giving up that can't be kept once the ask has
# ended are each said and end the look 69 once the node is read, the
# giving up told to nobody and none a wait of the record. Its last
# cases run it over git itself, since which commits main holds is the
# one gate before a build with no sandbox.
#
# Every tool it finds on PATH is a stand-in here that says what the test
# set and keeps what it was asked, but find, ln and readlink, which are
# the machine's own, and git in the last cases. So the lock is held here
# to GNU's find, ln and readlink, not to the ones a Mac runs it with.
# Time passing is its kept files set back.
#
# Long because every case runs the one script over the stand-ins and
# helpers made once at its head, and a look within a case is held to
# what the looks before it left: a second file would make them again
# to prove the same script.
#
#   keeps-up-test.sh KEEPS-UP LINES
#
# LINES is update-to-main's src/line.rs, whose line of a switch that
# began, and whose why of an ask refused or failed, the stand-in below
# writes by hand.
set -euo pipefail

keeps_up=$1
lines=$2
world=${PWD}/world
bin=${PWD}/bin
state=${PWD}/state
# The lock lies apart from what it keeps, in a folder it makes.
lock=${PWD}/locks/building
mkdir -p "${bin}" "${world}"

one=1111111111111111111111111111111111111111
two=2222222222222222222222222222222222222222
three=3333333333333333333333333333333333333333

# Each stand-in reads what it says from a file of its name under the
# world, and adds the words it was given to the calls.
stand_in() {
  cat >"${bin}/$1" <<EOF
#!${BASH}
echo "$1 \$*" >>"${world}/calls"
$2
EOF
  chmod +x "${bin}/$1"
}
# A telling that fails a giving up's first telling alone, and keeps
# the opening line of every other.
first_telling_fails() {
  stand_in tell "
read -r first
case \"\${first}\" in
update-to-main*) exit 3 ;;
*) echo \"\${first}\" >>${world}/told ;;
esac"
}
kept_main="--git-dir ${state}/main.git"
reads_main="fetch -q --no-tags --filter=tree:0 https://example.com/core"
stand_in git "
case \"\$*\" in
'ls-remote https://example.com/core refs/checks/green')
  [ \"\$(cat ${world}/green)\" != fails ] || exit 1
  cat ${world}/green
  ;;
'init -q --bare ${state}/main.git') mkdir -p ${state}/main.git ;;
'${kept_main} ${reads_main} +refs/heads/main:refs/heads/main')
  [ \"\$(cat ${world}/main)\" != fails ] || exit 1
  ;;
'${kept_main} merge-base --is-ancestor '*' refs/heads/main')
  [ \"\${GIT_NO_LAZY_FETCH:-}\" = 1 ] || exit 3
  [ \"\$(cat ${world}/main)\" = holds ] || exit 1
  ;;
'${kept_main} merge-base --is-ancestor '*)
  [ \"\${GIT_NO_LAZY_FETCH:-}\" = 1 ] || exit 3
  # Answered for the two commits named, in the order they are asked
  # in: asked the other way round, the first is in the second.
  while read -r older newer ended; do
    [ \"\$5 \$6\" != \"\${older} \${newer}\" ] || exit \"\${ended}\"
  done <${world}/behind
  ;;
*) exit 2 ;;
esac"
# A build, whose words nix writes to standard error, during which
# another takes the lock or a person lays their hold, where the test
# says so.
stand_in nix "
echo \"nix-cache \${XDG_CACHE_HOME:-none}\" >>${world}/calls
cat ${world}/built >&2
[ ! -e ${world}/holds ] || : >${state}/held
if [ -e ${world}/taken ]; then
  rm -f ${lock}
  ln -s \"\$(cat ${world}/taken)\" ${lock}
fi
# Or a kept file, named by the test, stops taking a write while the
# build runs: after the look read that it could keep it.
if [ -e ${world}/goes-at-build ]; then
  rm -f ${state}/\$(cat ${world}/goes-at-build)
  mkdir -p ${state}/\$(cat ${world}/goes-at-build)
fi
exit \"\$(cat ${world}/nix)\""
# It keeps whether the look had said that it asks by the time it was
# asked, which the look's own words can't show once both are written.
stand_in update-to-main "
cat >/dev/null
# Where the test says so, the record stops taking lines while the
# ask is made, which is before its line is written.
if [ -e ${world}/record-goes-at-ask ] && [ -f ${state}/record.jsonl ]; then
  mv ${state}/record.jsonl ${world}/record-was
  mkdir ${state}/record.jsonl
fi
# Or a kept file, named by the test, stops taking a write while the
# ask is made: after the look read that it could keep it.
if [ -e ${world}/goes-at-ask ]; then
  rm -f ${state}/\$(cat ${world}/goes-at-ask)
  mkdir -p ${state}/\$(cat ${world}/goes-at-ask)
fi
grep -c 'asking update-to-main for ' ${world}/said >>${world}/said-by-the-ask || true
[ ! -e ${world}/switches ] || echo '{\"step\":\"switching\",\"commit\":\"${one}\"}'
[ ! -e ${world}/says ] || cat ${world}/says
exit \"\$(cat ${world}/asks)\""
# The machine's own rm, but where the test has the cache's removal
# stop part-way.
removes=$(command -v rm)
stand_in rm "
if [ -e ${world}/rm-stops ] && [ \"\$*\" = '-rf ${state}/cache' ]; then
  ${removes} -f ${state}/cache/kept
  exit 1
fi
# Where the test says so, the record stops taking lines as the lock
# is let go, which is between a build's end and its red's keeping.
if [ -e ${world}/record-goes ] && [ \"\$*\" = '-f ${lock}' ]; then
  ${removes} -f ${state}/record.jsonl
  mkdir ${state}/record.jsonl
fi
exec ${removes} \"\$@\""
stand_in pmset "
[ \"\$(cat ${world}/power)\" != fails ] || exit 1
echo \"Now drawing from '\$(cat ${world}/power)'\""
stand_in df "
[ \"\$(cat ${world}/free)\" != fails ] || exit 1
echo 'Filesystem 1M-blocks Used Available Capacity Mounted on'
echo \"/dev/disk3s7 471482 300000 \$(cat ${world}/free) 67% /nix\""
stand_in sysctl "
[ \"\$*\" = '-n kern.memorystatus_level' ] || exit 2
[ \"\$(cat ${world}/memory)\" != fails ] || exit 1
cat ${world}/memory"
stand_in pgrep "
exit \"\$(cat ${world}/cargo)\""
stand_in ioreg "
[ \"\$(cat ${world}/idle)\" != fails ] || exit 1
echo '    | {'
echo \"    |   \\\"HIDIdleTime\\\" = \$(cat ${world}/idle)000000000\"
echo '    | }'"
# No time passes here: the stand-in for sleep returns at once, and
# whoever is at the Mac leaves during it where the test says so.
stand_in sleep "
[ ! -e ${world}/leaves ] || cp ${world}/leaves ${world}/idle
[ ! -e ${world}/holds-waiting ] || : >${state}/held"
stand_in tell "cat >${world}/told"
# The limit a command is given is kept apart from the calls, which count
# the command itself, and the command is run with none. One kept in the
# look's own process group says so after its words, and so does one
# killed where it outlasts its limit, with the seconds it is left.
cat >"${bin}/timeout" <<EOF
#!${BASH}
group=""
killed=""
if [ "\$1" = --foreground ]; then
  group=" in its group"
  shift
fi
if [ "\$1" = -k ]; then
  killed=", killed \$2 s on"
  shift 2
fi
echo "\$1 \$2 \$3\${group}\${killed}" >>"${world}/limits"
shift
exec "\$@"
EOF
chmod +x "${bin}/timeout"

failures=0
fail() {
  echo "FAIL $*" >&2
  failures=$((failures + 1))
}

# The look reads a switch that began by the line update-to-main writes
# for one, which is this variant's name under these two words of
# serde's. One renamed there would have every daemon that stopped
# answering under a switch read here as an ask put off. It reads the
# source, not a line written, since nothing here builds that crate:
# a name serde is told for one variant or one field alone would pass
# the first two, so none may be told, in any of the ways serde takes
# one: the only lines of the file that say rename or alias at all,
# on serde's own line or one an attribute is wrapped onto, are the
# two its lists here stand under, each whole. That fails an edit to
# either line that renames nothing, which is said apart from a switch
# no longer written, with the lines it found. A comment's line tells
# serde nothing, so one that says either word is passed over.
allowed='#\[serde\((tag = "step", rename_all = "kebab-case", deny_unknown_fields|'
allowed+='rename_all = "kebab-case")\)\]'
renames=$(grep -nE 'rename|alias' "${lines}" |
  grep -vE "^[0-9]+:((${allowed})| *//.*)\$") || true
if ! grep -qF '#[serde(tag = "step", rename_all = "kebab-case"' "${lines}" ||
  ! grep -qE '^ +Switching \{ commit: String \},$' "${lines}"; then
  fail "${lines} no longer writes a switch as {\"step\":\"switching\",\"commit\":...}"
fi
[ -z "${renames}" ] ||
  fail "${lines} says rename or alias on a line that isn't one of serde's two whole: ${renames}"
# What is told of an ask given up is the why of its ending, which is
# a field of that name on each of the two endings.
if ! grep -qE '^ +Refused \{ commit: Option<String>, why: String \},$' "${lines}" ||
  ! grep -A 3 -E '^ +Failed \{$' "${lines}" | grep -qE '^ +why: String,$'; then
  fail "${lines} no longer ends an ask refused or failed with a why"
fi

# Every line a case left in the record is JSON whole.
whole() {
  [ ! -e "${state}/record.jsonl" ] || jq -e . "${state}/record.jsonl" >/dev/null 2>&1 ||
    fail "a line of the record is no JSON: $(<"${state}/record.jsonl")"
}

# A Mac that can spare a build, with nobody at it, whose check passes
# and whose ask goes through, naming a green.
fresh() {
  whole
  rm -rf "${state}" "${lock%/*}" "${world}/calls" "${world}/told" "${world}/limits" \
    "${world}/taken" "${world}/leaves" "${world}/holds" "${world}/holds-waiting" \
    "${world}/switches" "${world}/rm-stops" "${world}/says" "${world}/said-by-the-ask" \
    "${world}/reads" "${world}/kept-at-the-read" "${world}/record-goes" \
    "${world}/record-goes-at-read" "${world}/record-goes-at-ask" "${world}/record-was" \
    "${world}/record-at-the-telling" "${world}/goes-at-ask" "${world}/goes-at-build"
  echo "$1	refs/checks/green" >"${world}/green"
  echo holds >"${world}/main"
  : >"${world}/behind"
  echo 0 >"${world}/nix"
  : >"${world}/built"
  echo 0 >"${world}/asks"
  echo "AC Power" >"${world}/power"
  echo 40000 >"${world}/free"
  echo 60 >"${world}/memory"
  echo 1 >"${world}/cargo"
  echo 600 >"${world}/idle"
  echo 99 >"${world}/answers-at"
  echo 4 >"${world}/answers-ends"
  # The seconds a look is given to wait for someone to leave the Mac.
  given=0
}

# The pace a look is given, which a case names for one look alone;
# set here so none is taken from whoever runs this. Nor is git's word
# against fetching by itself, which the look must set and git's
# stand-in holds it to.
pace_is=21600
unset GIT_NO_LAZY_FETCH

# A case that sets this has its one look given nowhere to say
# anything, as a log that can't be written leaves it.
unsaid=""
# One look, held to how it ended and to a line it said holding `says`,
# or to saying nothing where `says` is empty.
look() {
  local case=$1 want=$2 says=$3 ended=0
  shift 3
  local -a its=("${BASH}" "${keeps_up}" https://example.com/core refs/checks/green
    github:example/core checks.aarch64-darwin.mycelium node-core "${state}" "${lock}"
    "${pace_is}" 30720 25 3 5 120 "${given}" "$@")
  if [ -n "${unsaid}" ]; then
    : >"${world}/said"
    PATH=${bin}:${PATH} "${its[@]}" 2>&- || ended=$?
  else
    PATH=${bin}:${PATH} "${its[@]}" 2>"${world}/said" || ended=$?
  fi
  unsaid=""
  # A pace a case names is one look's.
  pace_is=21600
  if [ -z "${says}" ] && [ -s "${world}/said" ]; then
    fail "${case}: wanted nothing said: $(<"${world}/said")"
  elif [ "${ended}" != "${want}" ] || ! grep -qF -- "${says}" "${world}/said"; then
    [ -z "${says}" ] && [ "${ended}" = "${want}" ] ||
      fail "${case}: ended ${ended}, wanted ${want} saying '${says}': $(<"${world}/said")"
  fi
}

holds() {
  local case=$1 counted=$2 want=$3
  [ "${counted}" = "${want}" ] || fail "${case}: counted ${counted}, wanted ${want}"
}
# Holds how many lines of a file hold these words; a file that isn't
# there holds none, and grep ends unsuccessfully at none.
lines() {
  local case=$1 file=$2 words=$3 want=$4 counted
  counted=$(grep -cF -- "${words}" "${file}" 2>/dev/null) || true
  holds "${case}" "${counted:-0}" "${want}"
}
# The same of the calls its tools were given, of the limits it gave
# them, and of the record.
calls() {
  lines "$1" "${world}/calls" "$2" "$3"
}
limits() {
  lines "$1" "${world}/limits" "$2" "$3"
}
# Lays at a kept file's name what can't be written: a folder, or a
# file nobody may write.
breaks() {
  mkdir -p "${state}"
  rm -rf "${state:?}/$1"
  if [ "$2" = folder ]; then
    mkdir "${state}/$1"
  else
    : >"${state}/$1"
    chmod a-w "${state}/$1"
  fi
}
recorded() {
  lines "$1" "${state}/record.jsonl" "$2" "$3"
}
# Sets what it kept of its last pass and its ask, or of its last pass
# alone, or of its last red, this many seconds back.
moved_ago() {
  echo "$1 $((EPOCHSECONDS - $2))" >"${state}/asked"
  echo "$1 $((EPOCHSECONDS - $2))" >"${state}/passed"
}
passed_ago() {
  echo "$1 $((EPOCHSECONDS - $2))" >"${state}/passed"
}
red_ago() {
  echo "$1 $2 $((EPOCHSECONDS - $3))" >"${state}/red"
}
# And of the commit whose ask has been put off for this many seconds
# counted, last that many seconds back, or within this second.
put_off_ago() {
  echo "$1 $2 $((EPOCHSECONDS - ${3:-0}))" >"${state}/put-off"
}
# Holds the seconds a put-off has counted to these and at most a
# minute more, which is a look's own time, or to these alone where the
# case says no more may be counted: one whose last refusal lies
# further back than a sixth of the pace counts that sixth whatever the
# look took.
put_off_for() {
  local case=$1 want=$2 over=${3:-60} counted last
  read -r _ counted last <"${state}/put-off" || true
  [[ ${counted:-} =~ ^[0-9]+$ ]] && [ "${counted}" -ge "${want}" ] &&
    [ "${counted}" -lt $((want + over)) ] ||
    fail "${case}: its put-off counted ${counted:-nothing}, wanted ${want}"
  [[ ${last:-} =~ ^[0-9]+$ ]] && [ $((EPOCHSECONDS - last)) -lt 600 ] ||
    fail "${case}: when it was last refused wasn't kept: ${last:-nothing}"
}
names() {
  echo "$1	refs/checks/green" >"${world}/green"
}

fresh "${one}"
look "a green that passes" 0 "asked for node-core at ${one}, which passed here"
# The agent's log keeps no time of its own, so each line says its own.
grep -qE '^keeps-up [0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z: asked for' \
  "${world}/said" || fail "a line said opens with no time: $(<"${world}/said")"
build="nix build --no-link -L --max-jobs 3 --cores 5"
build+=" github:example/core/${one}#checks.aarch64-darwin.mycelium"
# What the start and the end of a first try say the Mac had.
had='"try":1,"free_mib":40000,"memory_level":60'
calls "the check is built at the green, with its jobs and cores" "${build}" 1
calls "the node's input is asked for at the green" \
  "update-to-main ask --at node-core=${one}" 1
limits "the look at the remote is given a minute" "60 git ls-remote" 1
limits "the read of main is given ten" "600 git --git-dir" 1
limits "the question of main is given a minute" "60 git --git-dir" 1
limits "the build is given three hours, in the look's own group" \
  "10800 nix build in its group" 1
calls "the build is given a cache within the state" "nix-cache ${state}/cache" 1
[ -e "${state}/cache-since" ] || fail "when the cache was made isn't kept beside it"
# The words each of the Mac's own tools is asked with: the disk and the
# power before the build and again before the ask.
calls "the disk is read in MiB under /nix" "df -m /nix" 2
calls "the power is read" "pmset -g batt" 2
calls "a cargo is looked for by its whole name" "pgrep -x cargo" 1
calls "who is at the Mac is read" "ioreg -c IOHIDSystem -d 4 -r -k HIDIdleTime" 1
limits "the ask is given two" "7200 update-to-main ask" 1
recorded "its start is recorded with what the Mac had" \
  "{\"step\":\"start\",\"sha\":\"${one}\"" 1
recorded "the start says the check, the try, the disk and the memory" \
  "\"check\":\"checks.aarch64-darwin.mycelium\",${had}}" 1
recorded "its end is recorded as passed" \
  "\"rc\":0,\"minutes\":0,\"passed\":true,${had},\"failed\":[]}" 1
recorded "its ask is recorded" \
  "\"sha\":\"${one}\",\"input\":\"node-core\"}" 1
recorded "no read of the node is kept where no command reads it" "\"step\":\"read\"" 0
# The ask may take as long as a system's build, so the look says it
# asks before it does: a log that ends on that line is a look still
# asking. update-to-main's stand-in keeps whether the line was there
# as it was asked.
asking="asking update-to-main for node-core at ${one}; this look ends once it has answered"
[[ $(<"${world}/said") == *"${asking}"*"asked for node-core at ${one}"* ]] ||
  fail "the look didn't say it asks before it asked: $(<"${world}/said")"
[[ $(<"${world}/said-by-the-ask") == 1 ]] ||
  fail "the look hadn't said that it asks by the time update-to-main was asked"
[ ! -L "${lock}" ] || fail "a build that ended left its lock"
[ ! -e "${state}/building" ] || fail "the lock was made among what it keeps"
[ -s "${state}/logs/${one}.1.log" ] || [ -e "${state}/logs/${one}.1.log" ] ||
  fail "the build's words weren't kept by its commit and try"
[ -e "${state}/logs/${one}.ask.1.log" ] || fail "the ask's words weren't kept by its commit and try"
read -r kept _ <"${state}/asked"
holds "it keeps the commit it asked for" "${kept}" "${one}"

look "a green already asked for" 0 ""
calls "builds nothing more" "nix build" 1
calls "asks nothing more" "update-to-main ask" 1

names "${two}"
look "a newer green inside the pace" 0 "builds again once in 21600 s"
look "the same wait at the next look" 0 "builds again once in 21600 s"
calls "a wait builds nothing" "nix build" 1
recorded "a wait is kept once while it is the last" "\"step\":\"waits\"" 1
moved_ago "${one}" 21600
look "a newer green past the pace" 0 "asked for node-core at ${two}"
calls "it is built" "github:example/core/${two}#" 1

# What the Mac can't spare, and what it can't read, each a wait.
spared() {
  local case=$1 file=$2 value=$3 says=$4
  fresh "${one}"
  echo "${value}" >"${world}/${file}"
  look "${case}" 0 "${says}"
  calls "${case}: nothing is built" "nix build" 0
  calls "${case}: nothing is asked" "update-to-main ask" 0
  recorded "${case}: the wait is kept" "\"step\":\"waits\"," 1
}
spared "a green main doesn't hold" main lacks "the green is a commit the remote's main doesn't hold"
spared "a main it can't read" main fails "it can't read the remote's main"
spared "on battery" power "Battery Power" "it isn't on mains"
spared "power it can't read" power fails "it isn't on mains, or can't read whether it is"
spared "a disk under its floor" free 30719 "30719 MiB are free under /nix, under its floor of 30720"
spared "a disk it can't read" free fails "it can't read how much is free under /nix"
spared "a disk that says no number" free plenty "it can't read how much is free under /nix"
spared "memory under its floor" memory 24 "the memory level is 24, under its floor of 25"
spared "memory it can't read" memory fails "it can't read the memory level"
spared "a cargo running" cargo 0 "a cargo runs here already"
spared "a cargo it can't read" cargo 2 "it can't read whether a cargo runs here"
fresh "${one}"
echo 30720 >"${world}/free"
echo 25 >"${world}/memory"
look "a disk and memory at their floors" 0 "asked for node-core at ${one}"

# A file a person laid holds every look, before the remote is read.
fresh "${one}"
mkdir -p "${state}"
: >"${state}/held"
look "a file named held" 0 "a file named held lies in its state"
look "held still" 0 "a file named held lies in its state"
calls "held: the remote isn't read" "git ls-remote" 0
recorded "held is kept once" "\"step\":\"waits\"" 1
rm "${state}/held"
look "held no more" 0 "asked for node-core at ${one}"
# One laid while a look builds holds that look's ask, and what passed is
# asked for once it is removed, with nothing built again.
fresh "${one}"
: >"${world}/holds"
look "a hold laid during the build" 0 "a file named held lies in its state"
calls "the build it was laid under ran" "nix build" 1
calls "and nothing is asked" "update-to-main ask" 0
look "that hold at the next look" 0 "a file named held lies in its state"
recorded "a hold laid under a build is kept once too" "\"step\":\"waits\"" 1
rm "${world}/holds" "${state}/held"
look "that hold removed" 0 "asked for node-core at ${one}"
calls "what passed under it isn't built again" "nix build" 1
# And one laid while a look waits for someone to leave holds it too.
fresh "${one}"
echo 119 >"${world}/idle"
echo 120 >"${world}/leaves"
: >"${world}/holds-waiting"
given=840
look "a hold laid while it waits for the keys" 0 "a file named held lies in its state"
calls "nothing is asked under it either" "update-to-main ask" 0

# The lock: a link whose words name its holder.
fresh "${one}"
mkdir -p "${lock%/*}"
ln -s "$$ another ${three}" "${lock}"
look "a lock a living process holds" 0 "a build holds ${lock}: $$ another ${three}"
calls "a held lock builds nothing" "nix build" 0
holder=$(readlink "${lock}") || holder=""
holds "and is left its holder's" "${holder}" "$$ another ${three}"
recorded "the wait names no path" "\"why\":\"a build holds the lock\"" 1
# A process that has ended: this shell's own child, waited for.
"${BASH}" -c : &
gone=$!
wait "${gone}"
fresh "${one}"
mkdir -p "${lock%/*}"
ln -s "${gone} another ${three}" "${lock}"
look "a lock whose holder is gone" 0 "asked for node-core at ${one}"
calls "is taken and the check built" "nix build" 1
[ ! -L "${lock}" ] || fail "a lock taken from a holder that was gone was left"
fresh "${one}"
mkdir -p "${lock%/*}"
ln -s "$$ another ${three}" "${lock}"
touch -h -t 202001010000 "${lock}"
look "a lock older than a build may run, its number living" 0 "asked for node-core at ${one}"
calls "is taken too" "nix build" 1
fresh "${one}"
mkdir -p "${lock%/*}"
echo "${gone} another ${three}" >"${lock}"
look "a lock that is a file" 0 "a build holds ${lock}: it is no link"
calls "a file for a lock builds nothing" "nix build" 0
fresh "${one}"
mkdir -p "${lock}"
look "a lock that is a folder" 0 "a build holds ${lock}: it is no link"
touch -t 202001010000 "${lock}"
look "a folder for a lock, however old" 0 "a build took ${lock} first, or it can't be made there"
calls "a folder for a lock builds nothing" "nix build" 0
# A holder the system won't let it signal, or its own first process,
# still runs. Where this runs as a build, the first process is the
# build's own, which it may signal: the case is then the living
# holder's again, and only a run by hand reaches one it may not.
fresh "${one}"
mkdir -p "${lock%/*}"
ln -s "1 another ${three}" "${lock}"
look "a lock the first process holds" 0 "a build holds ${lock}: 1 another ${three}"
# A lock's words are another's: none starts a line of what is said.
fresh "${one}"
mkdir -p "${lock%/*}"
ln -s "$$ another"$'\n'"keeps-up forged" "${lock}"
look "a lock whose words hold a new line" 0 "$$ another?keeps-up forged"
lines "says no line of the lock's own" "${world}/said" "keeps-up " 1
# A folder for the lock that is a link would have it made elsewhere.
fresh "${one}"
mkdir -p "${state}"
ln -s "${state}" "${lock%/*}"
look "a lock's folder that is a link" 0 "${lock%/*} is a link, so no lock is made there"
calls "a linked folder builds nothing" "nix build" 0
[ ! -L "${state}/building" ] || fail "a lock was made where its folder's link names"
recorded "the wait says so" "\"why\":\"the lock's folder is a link\"" 1
# A lock it can't make where nothing stands is no build's.
fresh "${one}"
mkdir -p "${lock%/*}"
chmod 555 "${lock%/*}"
look "a lock it can't make" 0 "it can't make ${lock}, so it builds nothing"
recorded "is kept as that" "\"why\":\"the lock can't be made\"" 1
chmod 755 "${lock%/*}"
fresh "${one}"
echo "1 another ${three}" >"${world}/taken"
look "a lock another took during the build" 0 "asked for node-core at ${one}"
holder=$(readlink "${lock}") || holder=""
holds "is left the other's" "${holder}" "1 another ${three}"

# A red: built once more, then kept, told once and left alone.
fresh "${one}"
echo 101 >"${world}/nix"
cat >"${world}/built" <<'EOF'
mycelium-tests> test client::tests::bounded::gives_up ... FAILED
mycelium-tests> test share::disk::tests::laid ... ok
mycelium-tests> test share::disk::tests::laid_for_group ... FAILED
mycelium-tests> test client::tests::bounded::gives_up ... FAILED
mycelium-tests> test a"b ... FAILED
EOF
look "a red" 0 "the check ended 101 at ${one}, and the green is built once more at the next look" \
  "${bin}/tell"
both='"client::tests::bounded::gives_up","share::disk::tests::laid_for_group"'
calls "a first red asks nothing" "update-to-main ask" 0
recorded "a first red is recorded with each failed test once, in order" \
  "\"rc\":101,\"minutes\":0,\"passed\":false,${had},\"failed\":[${both}]}" 1
[ ! -e "${world}/told" ] || fail "a first red was told"
recorded "a first red is no red kept" "\"step\":\"red\"" 0
look "a red built once more" 0 "failed here twice running, last at ${one}, where it ended 101" \
  "${bin}/tell"
recorded "the second build is its second try" "\"try\":2," 2
recorded "a second red is kept with its failed tests" \
  "\"sha\":\"${one}\",\"failed\":[${both}]}" 1
[ -e "${state}/logs/${one}.1.log" ] && [ -e "${state}/logs/${one}.2.log" ] ||
  fail "the second try wrote over the first try's words"
grep -qF "client::tests::bounded::gives_up share::disk::tests::laid_for_group; the build's words" \
  "${world}/told" || fail "a red kept wasn't told with its failed tests: $(<"${world}/told")"
limits "the telling is given a minute" "60 ${bin}/tell" 1
rm "${world}/told"
look "a red kept" 0 "" "${bin}/tell"
calls "a red kept is never built again" "nix build" 2
[ ! -e "${world}/told" ] || fail "a red kept was told twice"
calls "a red asks nothing" "update-to-main ask" 0

names "${two}"
look "a newer green inside the pace of a red kept" 0 "builds again once in 21600 s" "${bin}/tell"
calls "is not built" "nix build" 2
red_ago "${one}" 2 21600
echo 0 >"${world}/nix"
look "a newer green past the pace of a red kept" 0 "asked for node-core at ${two}" "${bin}/tell"
[ ! -e "${state}/red" ] || fail "a pass left the red it followed"

# A green that moves between two reds: the second is the second try, so
# a main that moves each look has no red check built at every green.
fresh "${one}"
echo 101 >"${world}/nix"
look "a first red" 0 "is built once more at the next look" "${bin}/tell"
names "${two}"
look "a red at the green after it" 0 "failed here twice running, last at ${two}" "${bin}/tell"
recorded "is the second try, at the newer green" "\"sha\":\"${two}\",\"began\"" 2
recorded "and is kept" "{\"step\":\"red\"" 1
grep -qF "last at ${two}" "${world}/told" || fail "two reds at two greens weren't told"
names "${three}"
look "a third green inside the pace of the two" 0 "builds again once in 21600 s" "${bin}/tell"
names "${one}"
look "the first green again inside it" 0 "builds again once in 21600 s" "${bin}/tell"
calls "two reds running build nothing more" "nix build" 2
red_ago "${two}" 2 21600
look "a green past the pace of the two" 0 "is built once more at the next look" "${bin}/tell"
recorded "has its two tries again" "\"try\":1," 4

fresh "${one}"
echo 124 >"${world}/nix"
look "a build stopped at its limit" 0 "the check was stopped at its limit of 10800 s at ${one}"

# Sixty tests that failed are fifty names, the first by name.
fresh "${one}"
echo 101 >"${world}/nix"
for n in {10..69}; do
  echo "tests> test many::failed_${n} ... FAILED"
done >"${world}/built"
look "a red of sixty tests" 0 "is built once more"
recorded "names fifty" "\"many::failed_59\"]}" 1
recorded "and no more" "many::failed_60" 0

fresh "${one}"
echo 101 >"${world}/nix"
look "a red that names no test" 0 "is built once more" "${bin}/tell"
echo 0 >"${world}/nix"
look "a pass at the second try" 0 "asked for node-core at ${one}" "${bin}/tell"
[ ! -e "${world}/told" ] || fail "a red that passed at its second try was told"

fresh "${one}"
echo 101 >"${world}/nix"
stand_in tell "exit 3"
look "a red whose first try fails" 0 "is built once more" "${bin}/tell"
look "a telling that fails" 0 "the telling ended 3, so it is told nowhere but here" "${bin}/tell"
# One stopped at its limit ends as timeout has it end, and may have
# sent its message first, so it isn't said to be told nowhere: as a
# likeness, since the stand-in here ends so by itself.
for stopped in 124 137; do
  fresh "${one}"
  echo 101 >"${world}/nix"
  stand_in tell "cat >/dev/null; exit ${stopped}"
  look "a red before a telling that ends ${stopped}" 0 "is built once more" "${bin}/tell"
  hung="the telling, as one stopped at its 60 s does, ended ${stopped}, so it may be told"
  look "a telling that ended as one stopped at its limit, ${stopped}" 0 \
    "${hung} nowhere but here; its answer is in ${state}/logs/${one}.tell.log" "${bin}/tell"
  [[ $(<"${world}/said") != *"so it is told nowhere"* ]] ||
    fail "a telling that ended ${stopped} was said told nowhere: $(<"${world}/said")"
done
# What a telling answers is kept, since one may end well having sent
# nothing.
fresh "${one}"
echo 101 >"${world}/nix"
stand_in tell "cat >/dev/null; echo not sent"
look "a red before a telling that answers" 0 "is built once more" "${bin}/tell"
look "a telling that answers" 0 "failed here twice running" "${bin}/tell"
grep -qxF "not sent" "${state}/logs/${one}.tell.log" 2>/dev/null ||
  fail "a telling's answer wasn't kept with the commit's words"
stand_in tell "cat >${world}/told"
fresh "${one}"
echo 101 >"${world}/nix"
look "a red with nobody to tell" 0 "is built once more"
look "a red kept with nobody to tell" 0 "no test is named, so the build itself failed"

# Someone at the Mac holds the ask, never the build.
fresh "${one}"
echo 119 >"${world}/idle"
look "someone at the Mac" 0 "someone is at the Mac"
calls "the check is built all the same" "nix build" 1
calls "nothing is asked under them" "update-to-main ask" 0
look "someone still there" 0 "someone is at the Mac"
recorded "the wait for them is kept once" "\"step\":\"waits\"" 1
echo fails >"${world}/idle"
look "nobody it can read" 0 "it can't read whether someone is at the Mac"
echo 24 >"${world}/memory"
echo 120 >"${world}/idle"
look "a pass the Mac can't spare the system for" 0 "the memory level is 24"
calls "is not asked for" "update-to-main ask" 0
echo 60 >"${world}/memory"
look "nobody at the Mac for its floor" 0 "asked for node-core at ${one}"
calls "what passed is not built again" "nix build" 1
calls "and is asked for" "update-to-main ask --at node-core=${one}" 1

# A look given time waits within itself for them to leave.
fresh "${one}"
echo 119 >"${world}/idle"
echo 120 >"${world}/leaves"
given=840
look "someone who leaves during the look" 0 "asked for node-core at ${one}"
calls "it read again each twenty seconds" "sleep 20" 1

# A pass whose ask waits is asked for whatever the green then is, with
# nothing built for the newer green until the pace of that move is over.
fresh "${one}"
echo 119 >"${world}/idle"
look "a pass with someone at the Mac" 0 "someone is at the Mac"
names "${two}"
look "a newer green while that pass waits" 0 "someone is at the Mac"
calls "is not built ahead of it" "nix build" 1
recorded "the wait is of what passed, kept once" \
  "\"sha\":\"${one}\",\"why\":\"someone is at the Mac" 1
recorded "and no wait is kept of the newer green" "\"step\":\"waits\"" 1
echo 600 >"${world}/idle"
look "what passed, once they leave" 0 "asked for node-core at ${one}"
calls "is asked for" "update-to-main ask --at node-core=${one}" 1
calls "with nothing built for the newer green" "nix build" 1
look "the newer green inside the pace of that move" 0 "builds again once in 21600 s"
moved_ago "${one}" 21600
look "the newer green past it" 0 "asked for node-core at ${two}"
calls "is built" "nix build" 2
# What passed is asked for no more once the green is behind it, which is
# the ref taken back from under it: the pass is given up, kept once,
# and the green is weighed as any other, inside the pace of that pass.
fresh "${one}"
echo 119 >"${world}/idle"
look "a pass with someone there" 0 "someone is at the Mac"
names "${two}"
echo 600 >"${world}/idle"
echo "${one} ${two} 1" >"${world}/behind"
look "a green set back behind what passed" 0 \
  "the green is behind what passed here, so that pass is given up and asked for no more" \
  "${bin}/tell"
# It may have been asked for and failed once, so it isn't told as never
# asked for; and the green may be red or asked for, so no build is
# promised.
set_back="the green, ${two}, is behind ${one}, which passed here and whose ask hadn't gone"
set_back+=" through: the ref was taken back or set out of order, so that pass is given up and"
set_back+=" asked for no more, and the green is weighed here as any other"
[[ $(<"${world}/told") == "${set_back}" ]] ||
  fail "a pass given up wasn't told in these words alone: $(<"${world}/told")"
rm "${world}/told"
look "and the green it was set back to" 0 "builds again once in 21600 s" "${bin}/tell"
[ ! -e "${world}/told" ] || fail "a pass given up was told twice"
calls "what passed is not asked for under it" "update-to-main ask" 0
recorded "the pass given up is kept once" \
  "\"sha\":\"${one}\",\"why\":\"the green is behind what passed here" 1
: >"${world}/behind"
look "a green past what was given up" 0 "builds again once in 21600 s"
calls "what was given up is asked for no more" "update-to-main ask" 0
passed_ago none 21600
look "the green, once that pace is over" 0 "asked for node-core at ${two}"
calls "is built" "github:example/core/${two}#" 1
# A pass given up that can't be kept is told to nobody, as an ask's
# giving up is, and ends its look: each look after gives it up again.
fresh "${one}"
echo 119 >"${world}/idle"
look "a pass with someone there, its file then not to be written" 0 "someone is at the Mac"
names "${two}"
echo 600 >"${world}/idle"
echo "${one} ${two} 1" >"${world}/behind"
chmod a-w "${state}/passed"
for again in first second; do
  look "a ${again} look that can't keep a pass given up" 69 \
    "it can't keep ${state}/passed, so that pass is given up again at the next look" \
    "${bin}/tell"
done
[ ! -e "${world}/told" ] ||
  fail "a pass given up that couldn't be kept was told: $(<"${world}/told")"
recorded "is a line of the record once" \
  "\"sha\":\"${one}\",\"why\":\"the green is behind what passed here" 1
calls "and nothing is asked for" "update-to-main ask" 0
# And one asked for once, whose switch went back, is given up the same
# way, which is why it isn't told as never asked for.
fresh "${one}"
echo 1 >"${world}/asks"
look "a pass whose ask failed once" 0 "and is asked once more" "${bin}/tell"
names "${two}"
echo "${one} ${two} 1" >"${world}/behind"
look "then a green set back behind it" 0 "so that pass is given up and asked for no more" \
  "${bin}/tell"
[[ $(<"${world}/told") == *"asked for no more, and the green is weighed here as any other" ]] ||
  fail "a pass asked for once and given up wasn't told so: $(<"${world}/told")"
calls "what failed once is asked for no more under it" "update-to-main ask" 1
# Asked whether the green holds what passed, not the other way round.
fresh "${one}"
echo 119 >"${world}/idle"
look "a pass with someone there, again" 0 "someone is at the Mac"
names "${two}"
echo 600 >"${world}/idle"
echo "${two} ${one} 1" >"${world}/behind"
look "a green ahead of what passed" 0 "asked for node-core at ${one}"
fresh "${one}"
echo 119 >"${world}/idle"
look "a pass with someone there, a third time" 0 "someone is at the Mac"
names "${two}"
echo 600 >"${world}/idle"
echo "${one} ${two} 128" >"${world}/behind"
look "a green it can't place by what passed" 0 "asked for node-core at ${one}"

# An ask update-to-main refuses, or its daemon doesn't answer, began no
# switch: it is a wait, asked again at each look and not counted.
fresh "${one}"
echo 77 >"${world}/asks"
no_switch="asked for node-core at what passed here, with no switch begun"
look "an ask refused" 0 "update-to-main ended 77 ${no_switch}" "${bin}/tell"
[ ! -e "${state}/asked" ] || fail "an ask refused was kept as asked"
put_off_for "an ask refused" 0
# What is kept of another commit's ask put off is nothing of this one.
put_off_ago "${three}" 21000 900
look "an ask refused again" 0 "update-to-main ended 77 ${no_switch}" "${bin}/tell"
put_off_for "another commit's put-off" 0
look "and a third time" 0 "update-to-main ended 77 ${no_switch}" "${bin}/tell"
[ ! -e "${state}/refused" ] || fail "an ask refused was counted as one that failed"
[ ! -e "${world}/told" ] || fail "an ask refused was told"
recorded "a refusal is a wait kept once" "\"step\":\"waits\"" 1
recorded "and no ask kept" "\"step\":\"refused\"" 0
echo 69 >"${world}/asks"
look "a daemon that doesn't answer" 0 "update-to-main ended 69 ${no_switch}" "${bin}/tell"
echo 0 >"${world}/asks"
look "an ask refused is asked until it goes through" 0 "asked for node-core at ${one}" \
  "${bin}/tell"
calls "with nothing built again" "nix build" 1
calls "five times in all" "update-to-main ask" 5
[ ! -e "${state}/put-off" ] || fail "an ask that went through left what was kept of its waits"
# What was kept of an ask put off before a build is nothing of the ask
# after its pass.
fresh "${one}"
echo 77 >"${world}/asks"
mkdir -p "${state}"
put_off_ago "${one}" 21000 900
look "an ask refused after a build" 0 "update-to-main ended 77 ${no_switch}" "${bin}/tell"
# One put off at each look for a whole pace may be refused for good,
# and what passed is asked for ahead of every newer green: it is given
# up, kept and told as an ask that failed twice is, and the green after
# it is built.
fresh "${one}"
echo 77 >"${world}/asks"
look "an ask refused for good" 0 "update-to-main ended 77 ${no_switch}" "${bin}/tell"
# Each refusal adds the time since the one before it. A minute short
# of a pace, so that a second passing within the look moves nothing.
put_off_ago "${one}" 20640 900
look "a minute short of a pace later" 0 "update-to-main ended 77 ${no_switch}" "${bin}/tell"
recorded "is no ask kept" "\"step\":\"refused\"" 0
put_off_for "a refusal a quarter of an hour after the last" 21540
# A pace is one of refusals: the time since the last counts for a
# sixth of it at the most, the looks between having asked nothing,
# and what was counted before them is kept.
put_off_ago "${one}" 900 999999
look "refused again after looks that asked nothing" 0 "update-to-main ended 77 ${no_switch}" \
  "${bin}/tell"
recorded "is no ask kept either" "\"step\":\"refused\"" 0
put_off_for "a refusal weeks after the last" 4500
# A clock set back since the last refusal adds nothing.
put_off_ago "${one}" 900 -5000
# And the look says how far the count has come.
look "refused again by a clock set back" 0 \
  "${no_switch}, so it is asked again at the next look, 900 s of the 21600 that give it up" \
  "${bin}/tell"
put_off_for "a refusal before the last" 900
# A sixth of a pace is rounded up, so a pace under six seconds counts
# its refusals too: at five, a refusal long after the last adds one,
# where a sixth rounded down would add nothing at every refusal and
# the commit would never be given up. At seven it adds two, where a
# sixth rounded to the nearest adds one, and at twelve two, where one
# more than a sixth rounded down adds three.
for rounds in "5 1" "7 2" "12 2"; do
  put_off_ago "${one}" 0 999
  pace_is=${rounds% *}
  look "refused at a pace of ${rounds% *} s" 0 \
    "${rounds#* } s of the ${rounds% *} that give it up" "${bin}/tell"
  put_off_for "a refusal at a pace of ${rounds% *} s" "${rounds#* }" 1
done
# Nor is one whose counts can't be read, either of them, taken as put
# off since 1970, nor one with a time where its count is, as an
# earlier build of this kept it.
for counts in "then now" "then ${EPOCHSECONDS}" "900 now" \
  "$((EPOCHSECONDS - 99999)) ${EPOCHSECONDS}"; do
  echo "${one} ${counts}" >"${state}/put-off"
  look "a put-off it can't read" 0 "update-to-main ended 77 ${no_switch}" "${bin}/tell"
  put_off_for "a put-off it can't read, ${counts}" 0
done
recorded "is no ask kept, a third time" "\"step\":\"refused\"" 0
# A daemon that didn't answer wrote no why, so its last line is told.
put_off_ago "${one}" 18060 3540
echo 69 >"${world}/asks"
printf '%s\n' "the daemon didn't answer" "" >"${world}/says"
look "a daemon that answers nothing for a whole pace" 0 \
  "ended 69 with no switch begun, and its asks put off so far have counted 21600 s" "${bin}/tell"
recorded "is given up and kept" "\"input\":\"node-core\",\"rc\":69,\"switch_began\":false}" 1
[[ $(<"${world}/told") == *"the last of them: the daemon didn't answer" ]] ||
  fail "an ask given up wasn't told with the last line it wrote: $(<"${world}/told")"
[ ! -e "${state}/put-off" ] || fail "an ask given up left what was kept of its waits"
fresh "${one}"
echo 77 >"${world}/asks"
look "an ask refused for good, again" 0 "update-to-main ended 77 ${no_switch}" "${bin}/tell"
put_off_ago "${one}" 18060 3540
# Its why is told, which the line before update-to-main's last holds:
# three hundred letters of it, with nothing in them that moves a
# terminal.
printf -v long '%0400d' 0
why='{"step":"refused","commit":null,"why":"a hold'
printf '%s\033[2J %s"}\n%s\n' "${why}" "${long}" "the update was refused" >"${world}/says"
why="${why}?[2J ${long}"
given_up="update-to-main ended 77 with no switch begun, and its asks put off so far have counted"
given_up+=" 21600 s, the time from one to the next for 3600 s at most, asked"
look "an ask put off for a whole pace" 0 "${given_up} for node-core at ${one}" "${bin}/tell"
recorded "is given up and kept" "\"input\":\"node-core\",\"rc\":77,\"switch_began\":false}" 1
grep -qF "so this Mac's node stays where it is until a newer green passes" "${world}/told" ||
  fail "an ask given up wasn't told: $(<"${world}/told")"
[[ $(<"${world}/told") == *"the last of them: ${why:0:300}" ]] ||
  fail "an ask given up wasn't told with update-to-main's why: $(<"${world}/told")"
rm "${world}/says"
rm "${world}/told"
look "a green whose ask was given up" 0 "" "${bin}/tell"
calls "is asked for no more" "update-to-main ask" 2
names "${two}"
passed_ago "${one}" 21600
echo 0 >"${world}/asks"
look "the green after one given up" 0 "asked for node-core at ${two}" "${bin}/tell"
calls "is built" "github:example/core/${two}#" 1
[ ! -e "${world}/told" ] || fail "an ask given up was told twice"
# A person takes a giving up back by removing what was kept of it,
# as of a commit the machine's own refusals gave up: it is asked for
# again at the next look.
fresh "${one}"
echo 77 >"${world}/asks"
look "an ask refused, to be taken back" 0 "update-to-main ended 77 ${no_switch}" "${bin}/tell"
put_off_ago "${one}" 18060 3540
look "is given up" 0 "its asks put off so far have counted 21600 s" "${bin}/tell"
look "and left" 0 "" "${bin}/tell"
rm "${state}/refused" "${world}/told"
echo 0 >"${world}/asks"
look "a giving up taken back" 0 "asked for node-core at ${one}, which passed here" "${bin}/tell"
calls "is asked for once more" "update-to-main ask" 3
# A daemon that stops answering after it said a switch began was
# reloaded under that switch, which may have started the node again:
# that counts as a switch that failed does.
fresh "${one}"
echo 69 >"${world}/asks"
: >"${world}/switches"
echo "the daemon stopped answering" >"${world}/says"
look "a daemon reloaded under a switch" 0 \
  "update-to-main ended 69 asked for node-core at what passed here, and is asked once more" \
  "${bin}/tell"
look "and under the switch after it" 0 \
  "update-to-main ended 69 at its second ask for node-core at ${one}" "${bin}/tell"
recorded "is kept as a switch that failed twice" \
  "\"input\":\"node-core\",\"rc\":69,\"switch_began\":true}" 1
# Its line of the switch has no why, so the last line it wrote is told.
[[ $(<"${world}/told") == *"the last of them: the daemon stopped answering" ]] ||
  fail "a switch that failed twice wasn't told with its last line: $(<"${world}/told")"

# An ask that fails is a switch that went back: once more, then kept
# and told.
fresh "${one}"
echo 1 >"${world}/asks"
look "an ask that failed" 0 \
  "update-to-main ended 1 asked for node-core at what passed here, and is asked once more" \
  "${bin}/tell"
[ ! -e "${world}/told" ] || fail "an ask that failed once was told"
echo 0 >"${world}/asks"
look "an ask that failed is asked once more" 0 "asked for node-core at ${one}" "${bin}/tell"
calls "twice in all" "update-to-main ask" 2
[ ! -e "${state}/refused" ] || fail "an ask that went through left its failure"
fresh "${one}"
echo 1 >"${world}/asks"
# Whether a switch began is kept of its last ask: the first said one
# began, and the second said none.
: >"${world}/switches"
look "an ask that failed, again" 0 "update-to-main ended 1 asked for node-core" "${bin}/tell"
rm "${world}/switches"
look "an ask that failed twice" 0 \
  "update-to-main ended 1 at its second ask for node-core at ${one}" "${bin}/tell"
recorded "is kept" "{\"step\":\"refused\"" 1
# Its build failed, and no switch began: update-to-main said none.
recorded "with how it ended" "\"input\":\"node-core\",\"rc\":1,\"switch_began\":false}" 1
grep -qF "update-to-main's words are kept in ${state}/logs/${one}.ask.2.log" "${world}/told" ||
  fail "an ask that failed twice wasn't told with where its words are: $(<"${world}/told")"
rm "${world}/told"
look "a green whose ask failed twice" 0 "" "${bin}/tell"
calls "is asked for no more" "update-to-main ask" 2
[ ! -e "${world}/told" ] || fail "an ask that failed twice was told twice"
names "${two}"
look "a newer green inside the pace of its pass" 0 "builds again once in 21600 s" "${bin}/tell"
calls "what failed twice is asked for no more behind it" "update-to-main ask" 2
fresh "${one}"
echo 1 >"${world}/asks"
# And the other way about: none at the first, one at the second.
look "a build that failed" 0 "update-to-main ended 1 asked for node-core" "${bin}/tell"
: >"${world}/switches"
# Its why is told as a refusal's is, from the line that ends it failed
# and not the line of the switch before it or the one after.
went_back='{"step":"failed","commit":null,"why":"the switch went back","lines":[]}'
printf '%s\n' "${went_back}" "the update failed" >"${world}/says"
look "then a switch that failed" 0 \
  "update-to-main ended 1 at its second ask for node-core at ${one}" "${bin}/tell"
recorded "is kept as begun" "\"input\":\"node-core\",\"rc\":1,\"switch_began\":true}" 1
[[ $(<"${world}/told") == *"the last of them: ${went_back}" ]] ||
  fail "a switch that failed twice wasn't told with its why: $(<"${world}/told")"

# A person takes an ask that failed twice back as one given up, by
# removing what was kept of it: the commit is asked for again with its
# count at nothing, so a failure after it is a first, and its words
# are kept over the first ask's.
fresh "${one}"
echo 1 >"${world}/asks"
echo "the first ask's words" >"${world}/says"
look "an ask that failed, to be taken back" 0 "and is asked once more" "${bin}/tell"
look "and failed twice" 0 "at its second ask for node-core at ${one}" "${bin}/tell"
rm "${state}/refused" "${world}/told"
echo "the third ask's words" >"${world}/says"
look "a failing twice taken back" 0 \
  "update-to-main ended 1 asked for node-core at what passed here, and is asked once more" \
  "${bin}/tell"
calls "is asked for a third time" "update-to-main ask" 3
[ ! -e "${world}/told" ] || fail "a failure after a failing twice taken back was told as a second"
read -r _ counted _ <"${state}/refused" || true
holds "its count starts at nothing" "${counted:-none}" 1
[[ $(<"${state}/logs/${one}.ask.1.log") == "the third ask's words" ]] ||
  fail "the third ask's words weren't kept over the first's: $(<"${state}/logs/${one}.ask.1.log")"

# An ask that went through started the node again, and what is told
# goes through that node: so where a command follows a word of two
# dashes past the telling's, it reads whether the node answers, and
# what it found is kept in the record beside the ask. The stand-in
# keeps what the look had kept of its ask as each read began: an ask
# that went through, one given up and whether that was told yet, or
# said in the look's own words where it wasn't, one that failed, one
# put off, or nothing. A node answers from the read a case names, and until then
# the read ends as the case names.
stand_in answers "
echo read >>${world}/reads
# Where the test says so, the record stops taking lines as the node
# is first read, which is after its ask was kept.
if [ -e ${world}/record-goes-at-read ] && [ -f ${state}/record.jsonl ]; then
  mv ${state}/record.jsonl ${world}/record-was
  mkdir ${state}/record.jsonl
fi
if [ -e ${state}/asked ] && grep -qF '\"step\":\"asked\"' ${state}/record.jsonl; then
  echo asked >>${world}/kept-at-the-read
elif grep -qF '\"step\":\"refused\"' ${state}/record.jsonl 2>/dev/null; then
  if grep -qF 'stays where it is' ${world}/told 2>/dev/null; then
    echo given-up-and-told >>${world}/kept-at-the-read
  elif grep -qF 'stays where it is' ${world}/said 2>/dev/null; then
    echo given-up-and-said >>${world}/kept-at-the-read
  else
    echo given-up >>${world}/kept-at-the-read
  fi
elif [ -e ${state}/refused ]; then
  echo failed >>${world}/kept-at-the-read
elif [ -e ${state}/put-off ]; then
  echo put-off >>${world}/kept-at-the-read
else
  echo nothing >>${world}/kept-at-the-read
fi
[ \"\$(wc -l <${world}/reads)\" -ge \"\$(cat ${world}/answers-at)\" ] || {
  echo no node answers at read \$(wc -l <${world}/reads) >&2
  exit \"\$(cat ${world}/answers-ends)\"
}"
# What the look had kept as its last read began.
kept_at_the_read() {
  local case=$1 want=$2 kept
  kept=$(tail -n 1 "${world}/kept-at-the-read" 2>/dev/null) || true
  [[ ${kept} == "${want}" ]] ||
    fail "${case}: as the node was read the look had kept ${kept:-no read}, wanted ${want}"
}
fresh "${one}"
echo 1 >"${world}/answers-at"
went="the ask for ${one} went through"
look "a node that answers after an ask" 0 "the node answers after ${went}" \
  "${bin}/tell" -- "${bin}/answers" --realm work machines
calls "the node is read once, with the words given" "answers --realm work machines" 1
limits "the read is given twenty seconds" "20 ${bin}/answers --realm" 1
# One that doesn't end when it is told to would hold every look after
# it, so it is killed five seconds on.
limits "and is killed five seconds on where it outlasts them" \
  "20 ${bin}/answers --realm, killed 5 s on" 1
recorded "the read is kept beside the ask" \
  "\"sha\":\"${one}\",\"answers\":true,\"rc\":0,\"reads\":1}" 1
recorded "as a step of its own name, saying it came after an ask that went through" \
  "{\"step\":\"read\",\"after\":\"asked\"," 1
# A look stopped while it reads has its ask kept already, so the next
# asks for nothing twice.
kept_at_the_read "a node read after an ask" asked
[ ! -e "${world}/told" ] || fail "a node that answers was told: $(<"${world}/told")"
# A node the switch started takes some seconds to answer, so it is
# read again, ten seconds apart.
fresh "${one}"
echo 3 >"${world}/answers-at"
look "a node that answers at the third read" 0 "the node answers after ${went}" \
  "${bin}/tell" -- "${bin}/answers"
calls "it waited ten seconds twice" "sleep 10" 2
recorded "the read says how many it took" "\"answers\":true,\"rc\":0,\"reads\":3}" 1
recorded "as a step of its own name" "{\"step\":\"read\"," 1
[ ! -e "${world}/told" ] || fail "a node that answers late was told: $(<"${world}/told")"
# One that doesn't answer at seven reads is kept as one that doesn't,
# said and told; the ask went through all the same, so the commit is
# asked for no more. Each read is given twenty seconds, so one that
# hangs holds the look for no more than the seven of them.
fresh "${one}"
echo 99 >"${world}/answers-at"
silent="the node doesn't answer after ${went}: the command that reads it ended 4"
silent+=" at the last of 7 reads, 10 s apart; its words are kept in"
silent+=" ${state}/logs/${one}.read.log until this commit's next read"
look "a node that doesn't answer" 0 "${silent}" "${bin}/tell" -- "${bin}/answers"
calls "it waited ten seconds six times" "sleep 10" 6
limits "each read is given twenty seconds" "20 ${bin}/answers" 7
# The telling of it goes through the node that didn't answer, so it
# is killed where it outlasts its minute as a read is. The stand-in
# keeps a command's first two words, and a telling here has one.
limits "its telling is killed five seconds past its minute" \
  "60 ${bin}/tell , killed 5 s on" 1
recorded "is kept as one that doesn't" \
  "\"sha\":\"${one}\",\"answers\":false,\"rc\":4,\"reads\":7}" 1
recorded "as a step of its own name" "{\"step\":\"read\"," 1
[[ $(<"${world}/told") == "${silent}" ]] ||
  fail "a node that doesn't answer wasn't told: $(<"${world}/told")"
[[ $(<"${state}/logs/${one}.read.log") == "no node answers at read 7" ]] ||
  fail "the last read's words alone weren't kept: $(<"${state}/logs/${one}.read.log")"
[ -e "${state}/logs/${one}.read.tell.log" ] ||
  fail "the answer to the read's telling wasn't kept under its own name"
look "and its commit" 0 "" "${bin}/tell" -- "${bin}/answers"
calls "is asked for no more" "update-to-main ask" 1
# One stopped at its limit ends as timeout has it end, when told to
# (124) or killed (137), which is said apart from one that refuses:
# as a likeness, since the stand-in here ends so by itself, as a
# command may.
for stopped in 124 137; do
  fresh "${one}"
  echo "${stopped}" >"${world}/answers-ends"
  hangs="the node doesn't answer after ${went}: the command that reads it, as one stopped"
  hangs+=" at its 20 s does, ended ${stopped} at the last of 7 reads"
  look "a read that ended as one stopped at its limit, ${stopped}" 0 "${hangs}" \
    "${bin}/tell" -- "${bin}/answers"
done
# The read needs no telling before it.
fresh "${one}"
look "a read with nobody to tell" 0 "the node doesn't answer after ${went}" \
  -- "${bin}/answers"
recorded "is kept all the same" "\"answers\":false,\"rc\":4,\"reads\":7}" 1
# A command that can't be run read nothing, so the node is said
# unread, not silent, with how the shell ended it.
fresh "${one}"
unread="the node is unread after ${went}: the command that reads it couldn't be run, ended 127"
look "a read that can't be run" 0 "${unread} at the last of 7 reads" \
  "${bin}/tell" -- "${bin}/no-such-command"
recorded "is kept with that ending" "\"answers\":false,\"rc\":127,\"reads\":7}" 1
[[ $(<"${world}/told") == "${unread}"* ]] ||
  fail "a read that couldn't be run wasn't told as one: $(<"${world}/told")"
# Nor did one the shell found and couldn't run.
fresh "${one}"
: >"${bin}/not-a-command"
unread="the node is unread after ${went}: the command that reads it couldn't be run, ended 126"
look "a read that is no command" 0 "${unread} at the last of 7 reads" \
  "${bin}/tell" -- "${bin}/not-a-command"
# An ask that said no switch moved no node, so none is read, however
# it ended: refused, failed or unanswered.
for ends in 77 1 69; do
  fresh "${one}"
  echo "${ends}" >"${world}/asks"
  look "an ask that ended ${ends} and said no switch, with a read given" 0 \
    "update-to-main ended ${ends} asked for node-core at what passed here" \
    "${bin}/tell" -- "${bin}/answers"
  calls "reads no node after an ask that ended ${ends}" "answers" 0
done
# A switch that began and failed started the node again, twice, so
# the node is read after an ask that said it was switching and ended
# badly, and the commit is asked for once more as before. The read may
# take minutes, so the failure is kept before it: a look stopped while
# it reads would else ask as if for the first time.
fresh "${one}"
echo 1 >"${world}/asks"
: >"${world}/switches"
echo 1 >"${world}/answers-at"
began="update-to-main said it was switching and its ask for ${one} ended 1"
look "a switch that failed, with a read given" 0 "the node answers after ${began}" \
  "${bin}/tell" -- "${bin}/answers"
calls "reads the node" "answers" 1
recorded "and keeps what it found" "\"sha\":\"${one}\",\"answers\":true,\"rc\":0,\"reads\":1}" 1
recorded "saying it came after a switch" "{\"step\":\"read\",\"after\":\"switching\"," 1
kept_at_the_read "a node read after a switch that failed" failed
[[ $(<"${world}/said") == *"and is asked once more"* ]] ||
  fail "a switch that failed wasn't left to be asked once more: $(<"${world}/said")"
# An ask put off that had said it was switching, which update-to-main
# doesn't write, is read after too, once what it put off is kept.
fresh "${one}"
echo 77 >"${world}/asks"
: >"${world}/switches"
echo 1 >"${world}/answers-at"
look "an ask refused that said it was switching" 0 \
  "update-to-main ended 77 asked for node-core at what passed here, having said it was switching" \
  "${bin}/tell" -- "${bin}/answers"
calls "reads the node" "answers" 1
kept_at_the_read "a node read after an ask put off" put-off
# One look doesn't say both that a switch was said and that none
# began.
[[ $(<"${world}/said") != *"with no switch begun"* ]] ||
  fail "an ask that said it was switching was said to have begun no switch: $(<"${world}/said")"
# Where the node then doesn't answer, that is told under its own
# name, apart from what is told of the ask at its second failing.
fresh "${one}"
echo 1 >"${world}/asks"
: >"${world}/switches"
echo 99 >"${world}/answers-at"
look "a switch that failed and left no node" 0 "the node doesn't answer after ${began}" \
  "${bin}/tell" -- "${bin}/answers"
[[ $(<"${world}/told") == "the node doesn't answer after ${began}: "* ]] ||
  fail "a node silent after a switch that failed wasn't told: $(<"${world}/told")"
look "and failed again" 0 "at its second ask for node-core at ${one}" \
  "${bin}/tell" -- "${bin}/answers"
# The giving up is told before the read, which may take minutes: a
# look stopped in it has then told what no later look would.
kept_at_the_read "a node read after a switch that failed twice" given-up-and-told
recorded "each failed switch has a read of its own" "\"after\":\"switching\"," 2
[ -e "${state}/logs/${one}.read.tell.log" ] && [ -e "${state}/logs/${one}.tell.log" ] ||
  fail "the read's telling and the ask's weren't kept apart"
# With nobody to tell, the giving up is in the look's own words by
# the time the node is read, which is all a look stopped there leaves.
fresh "${one}"
echo 1 >"${world}/asks"
: >"${world}/switches"
echo 1 >"${world}/answers-at"
look "a switch that failed, with nobody to tell" 0 "and is asked once more" -- "${bin}/answers"
look "and failed again" 0 "at its second ask for node-core at ${one}" -- "${bin}/answers"
kept_at_the_read "a node read after a giving up nobody is told" given-up-and-said
# An ask put off for a whole pace that had said it was switching is
# given up in those words, kept as one whose switch began, told once
# and read after.
fresh "${one}"
echo 77 >"${world}/asks"
: >"${world}/switches"
echo 1 >"${world}/answers-at"
look "an ask refused that said it was switching, to be given up" 0 \
  "having said it was switching" "${bin}/tell" -- "${bin}/answers"
put_off_ago "${one}" 18060 3540
given_up="update-to-main ended 77 having said it was switching, and its asks put off so far"
given_up+=" have counted 21600 s"
look "is given up as one that said so" 0 "${given_up}" "${bin}/tell" -- "${bin}/answers"
recorded "and kept as one whose switch began" "\"rc\":77,\"switch_began\":true}" 1
[[ $(<"${world}/said") != *"with no switch begun"* ]] ||
  fail "an ask given up that said it was switching was said to have begun none: $(<"${world}/said")"
kept_at_the_read "a node read after an ask put off for a whole pace" given-up-and-told
limits "a giving up whose telling ended well is told once" "60 ${bin}/tell , killed 5 s on" 1
# The giving up is told through a node the failed switch had just
# started again, which may not answer yet, and no later look tells
# it: so a telling that didn't end well is made once more after the
# read, which waited for that node, where the read found it
# answering. The stand-in ends as the case names until the second
# look's read was made, and what it answers each time is kept apart:
# the look has said by then where the first answer is.
retold() {
  stand_in tell "
[ \"\$(wc -l <${world}/reads)\" -ge 2 ] || {
  cat >/dev/null
  echo no node yet
  exit $1
}
echo sent
cat >${world}/told"
  fresh "${one}"
  echo 1 >"${world}/asks"
  : >"${world}/switches"
  echo 1 >"${world}/answers-at"
  look "a switch that failed, before a telling that ends $1" 0 "and is asked once more" \
    "${bin}/tell" -- "${bin}/answers"
  look "a giving up whose telling ended $1" 0 \
    "the node answers, and the giving up's first telling ended $1, so it is told once more$2" \
    "${bin}/tell" -- "${bin}/answers"
  limits "is told a second time" "60 ${bin}/tell , killed 5 s on" 2
  grep -qF "so this Mac's node stays where it is until a newer green passes" "${world}/told" ||
    fail "a giving up told again after the read wasn't told: $(<"${world}/told")"
  kept_at_the_read "the read between the two tellings" given-up-and-said
  [[ $(<"${state}/logs/${one}.tell.log") == "no node yet" ]] ||
    fail "the first telling's answer wasn't kept: $(<"${state}/logs/${one}.tell.log")"
  [[ $(<"${state}/logs/${one}.again.tell.log") == sent ]] ||
    fail "the second telling's answer wasn't kept apart from the first's"
  grep -qF "that second telling ended well; its answer is in ${state}/logs/${one}.again.tell.log" \
    "${world}/said" || fail "a second telling that ended well wasn't said: $(<"${world}/said")"
  # Whoever is told can't else tell a second telling from another
  # giving up.
  [[ $(<"${world}/told") == "told a second time, the first telling having ended $1: update-"* ]] ||
    fail "a second telling didn't say that it is one: $(<"${world}/told")"
}
retold 3 ""
[[ $(<"${world}/said") != *"told twice"* ]] ||
  fail "a telling that failed was said as one that may be told twice: $(<"${world}/said")"
# One stopped at its limit may have been sent, and is told again all
# the same: twice is said, and is better than not at all.
retold 124 ", and may so be told twice"
retold 137 ", and may so be told twice"
# A second telling that fails too is the last: the giving up is then
# in the record and the log alone, and the look ends well.
stand_in tell "cat >/dev/null; exit 3"
fresh "${one}"
echo 1 >"${world}/asks"
: >"${world}/switches"
echo 1 >"${world}/answers-at"
look "a switch that failed, before two tellings that fail" 0 "and is asked once more" \
  "${bin}/tell" -- "${bin}/answers"
nowhere="the telling ended 3, so it is told nowhere but here; its answer is in ${state}/logs"
look "a giving up neither telling of which went through" 0 "${nowhere}/${one}.again" \
  "${bin}/tell" -- "${bin}/answers"
limits "is told twice and no more" "60 ${bin}/tell , killed 5 s on" 2
lines "each telling said as failed" "${world}/said" "so it is told nowhere but here" 2
[[ $(<"${world}/said") != *"second telling ended well"* ]] ||
  fail "a second telling that failed was said to have ended well: $(<"${world}/said")"
recorded "and the giving up is in the record" "\"step\":\"refused\"" 1
# Through a node the read found silent, and couldn't tell so either,
# a second telling would only fail again, a minute on: so none is
# made.
stand_in tell "cat >/dev/null; exit 3"
fresh "${one}"
echo 1 >"${world}/asks"
: >"${world}/switches"
echo 99 >"${world}/answers-at"
look "a switch that failed and left no node, before tellings that fail" 0 \
  "and is asked once more" "${bin}/tell" -- "${bin}/answers"
look "a giving up told through a node that stays silent" 0 "the node doesn't answer after" \
  "${bin}/tell" -- "${bin}/answers"
[[ $(<"${world}/said") != *"told once more"* ]] ||
  fail "a giving up was told again through a node read as silent: $(<"${world}/said")"
[ ! -e "${state}/logs/${one}.again.tell.log" ] ||
  fail "a second telling was made through a node read as silent"
limits "so each look tells its read and the second its giving up" "60 ${bin}/tell" 3
# But where the telling of a silent node's read ended well a telling
# may go through, and a read that couldn't be run found no node
# silent: after either the giving up is told once more. The stand-in
# fails the giving up's first telling alone.
first_telling_fails
for ends in 4 126; do
  fresh "${one}"
  echo 1 >"${world}/asks"
  : >"${world}/switches"
  echo 99 >"${world}/answers-at"
  echo "${ends}" >"${world}/answers-ends"
  look "a switch that failed, before reads that end ${ends}" 0 "and is asked once more" \
    "${bin}/tell" -- "${bin}/answers"
  case "${ends}" in
  126) took="the node couldn't be read, so wasn't found silent" ;;
  *) took="the telling of the node's read ended well" ;;
  esac
  look "a giving up told again after reads that ended ${ends}" 0 \
    "${took}, and the giving up's first telling ended 3, so it is told once more" \
    "${bin}/tell" -- "${bin}/answers"
  lines "is told a second time" "${world}/told" \
    "told a second time, the first telling having ended 3: update-to-main" 1
  [ -e "${state}/logs/${one}.again.tell.log" ] ||
    fail "a second telling after reads that ended ${ends} kept no answer"
done
# A read that couldn't be run most likely has its own telling fail
# too, and the giving up is still told once more: only a node found
# silent is held to the telling of its read. The stand-in takes the
# second telling alone.
stand_in tell "
read -r first
case \"\${first}\" in
'told a second time'*) echo \"\${first}\" >>${world}/told ;;
*) exit 3 ;;
esac"
fresh "${one}"
echo 1 >"${world}/asks"
: >"${world}/switches"
echo 99 >"${world}/answers-at"
echo 126 >"${world}/answers-ends"
look "a switch that failed, the read unrun and each first telling failing" 0 \
  "and is asked once more" "${bin}/tell" -- "${bin}/answers"
look "a giving up told again though its unrun read's telling failed" 0 \
  "the node couldn't be read, so wasn't found silent, and the giving up's first telling ended 3" \
  "${bin}/tell" -- "${bin}/answers"
lines "is told a second time, the read's telling having failed" "${world}/told" \
  "told a second time, the first telling having ended 3: update-to-main" 1
# And one whose first telling ended well isn't told again, though
# the telling after it, of a read that couldn't be run, failed: a
# look that went by how its last telling ended would tell it twice.
# A second telling's answer left by an earlier giving up of the
# commit would read as this one's, so it is removed.
stand_in tell "
read -r first
case \"\${first}\" in
'the node is unread'*) exit 3 ;;
*) echo \"\${first}\" >${world}/told ;;
esac"
fresh "${one}"
echo 1 >"${world}/asks"
: >"${world}/switches"
echo 99 >"${world}/answers-at"
echo 126 >"${world}/answers-ends"
look "a switch that failed, the read unrun and its telling failing" 0 \
  "and is asked once more" "${bin}/tell" -- "${bin}/answers"
echo "an earlier giving up's" >"${state}/logs/${one}.again.tell.log"
look "a giving up told well before a read's telling that fails" 0 "${nowhere}/${one}.read" \
  "${bin}/tell" -- "${bin}/answers"
grep -qF "so this Mac's node stays where it is until a newer green passes" "${world}/told" ||
  fail "a giving up told well before its read wasn't told: $(<"${world}/told")"
[[ $(<"${world}/said") != *"told once more"* ]] ||
  fail "a giving up whose telling ended well was told again: $(<"${world}/said")"
[ ! -e "${state}/logs/${one}.again.tell.log" ] ||
  fail "a giving up kept the second answer an earlier giving up of its commit left"
# One that can't be removed, here a folder, is said and the giving up
# is told all the same: a look ended there would have kept the giving
# up and told nobody, and no later look tells it.
fresh "${one}"
echo 1 >"${world}/asks"
: >"${world}/switches"
echo 99 >"${world}/answers-at"
echo 126 >"${world}/answers-ends"
look "a switch that failed, before a second answer that can't be removed" 0 \
  "and is asked once more" "${bin}/tell" -- "${bin}/answers"
mkdir -p "${state}/logs/${one}.again.tell.log/held"
look "a giving up whose earlier second answer can't be removed" 0 \
  "${state}/logs/${one}.again.tell.log, couldn't be removed" "${bin}/tell" -- "${bin}/answers"
grep -qF "so this Mac's node stays where it is until a newer green passes" "${world}/told" ||
  fail "a giving up wasn't told past a second answer that couldn't be removed"
# Nor does that folder cost the second telling, whose answer would be
# written where it lies: the shell runs no command whose answer it
# can't open, so the telling is made with its answer kept nowhere,
# and the look says so. The stand-in fails the giving up's first
# telling alone, whose own answer can't be kept either, so that it
# failed is said with its answer kept nowhere. And a put-off that
# can't be removed is said as the second answer is, the giving up
# told past it.
first_telling_fails
fresh "${one}"
echo 1 >"${world}/asks"
: >"${world}/switches"
echo 99 >"${world}/answers-at"
echo 126 >"${world}/answers-ends"
look "a switch that failed, before a second answer that can't be written" 0 \
  "and is asked once more" "${bin}/tell" -- "${bin}/answers"
mkdir -p "${state}/logs/${one}.again.tell.log/held" "${state}/put-off/held" \
  "${state}/logs/${one}.tell.log/held"
look "a giving up told again past a second answer that can't be written" 0 \
  "can't be kept in ${state}/logs/${one}.again.tell.log, so it is kept nowhere" \
  "${bin}/tell" -- "${bin}/answers"
lines "is told a second time though its answer can't be kept" "${world}/told" \
  "told a second time, the first telling having ended 3: update-to-main" 1
grep -qF "that second telling ended well; its answer could be kept nowhere" "${world}/said" ||
  fail "a second telling kept nowhere wasn't said so: $(<"${world}/said")"
grep -qF "${one}.again.tell.log: Is a directory" "${world}/said" ||
  fail "why an answer couldn't be kept wasn't left in bash's words: $(<"${world}/said")"
grep -qF "what was put off, ${state}/put-off, couldn't be removed" "${world}/said" ||
  fail "a put-off that couldn't be removed wasn't said: $(<"${world}/said")"
unkept="the telling ended 3, so it is told nowhere but here; its answer could be kept nowhere"
grep -qF "${unkept}" "${world}/said" ||
  fail "a first telling that failed, kept nowhere, wasn't said so: $(<"${world}/said")"
# The put-off that stays counts for nothing at the look after, and
# ends neither the pass of the green after it nor an ask for it that
# goes through: the node is read after that ask, with what couldn't
# be removed said.
look "a look after a put-off that stays" 0 "" "${bin}/tell" -- "${bin}/answers"
names "${two}"
passed_ago "${one}" 21600
echo 0 >"${world}/asks"
look "the green after a put-off that stays" 0 \
  "what it kept of ${two} before this ask couldn't all be removed" "${bin}/tell" -- "${bin}/answers"
grep -qF "what it kept of the commits before ${two} couldn't all be removed" "${world}/said" ||
  fail "a pass past a put-off that stays didn't say so: $(<"${world}/said")"
grep -qF "the node is unread after the ask for ${two} went through" "${world}/said" ||
  fail "an ask past a put-off that stays read no node: $(<"${world}/said")"
# Where nothing reads the node nothing waited for it, and where no
# switch began no node was started, so neither is told again.
stand_in tell "cat >/dev/null; exit 3"
fresh "${one}"
echo 1 >"${world}/asks"
: >"${world}/switches"
look "a switch that failed, nothing reading the node" 0 "and is asked once more" "${bin}/tell"
look "and failed again" 0 "the telling ended 3" "${bin}/tell"
limits "its giving up is told once" "60 ${bin}/tell" 1
fresh "${one}"
echo 77 >"${world}/asks"
look "an ask refused, before a telling that fails" 0 "with no switch begun" \
  "${bin}/tell" -- "${bin}/answers"
put_off_ago "${one}" 18060 3540
look "is given up with no switch begun" 0 "the telling ended 3" "${bin}/tell" -- "${bin}/answers"
limits "and told once" "60 ${bin}/tell" 1
calls "with no node read" "answers" 0
stand_in tell "cat >${world}/told"
# A record that can't be written as a commit is given up, here a
# folder laid since the look before, mustn't cost the telling: the
# giving up is kept by then and no later look tells it. So it is
# told, the node read and, the first telling having failed here, the
# giving up told again, and only then does the look end as one that
# can't write its record.
first_telling_fails
fresh "${one}"
echo 1 >"${world}/asks"
: >"${world}/switches"
echo 1 >"${world}/answers-at"
look "a switch that failed, before a record that can't be written" 0 \
  "and is asked once more" "${bin}/tell" -- "${bin}/answers"
mv "${state}/record.jsonl" "${world}/record-was"
mkdir "${state}/record.jsonl"
look "a giving up whose record can't be written" 69 "it can't write ${state}/record.jsonl" \
  "${bin}/tell" -- "${bin}/answers"
limits "is told twice, the first telling failing" "60 ${bin}/tell" 2
lines "the second time past the node's read" "${world}/told" \
  "told a second time, the first telling having ended 3: update-to-main" 1
rmdir "${state}/record.jsonl"
stand_in tell "cat >${world}/told"
# So is a red kept whose record stops taking lines between its
# build's end and its keeping.
fresh "${one}"
echo 101 >"${world}/nix"
look "a first red, before a record that stops as the second is kept" 0 "built once more" \
  "${bin}/tell"
: >"${world}/record-goes"
look "a red kept whose record can't be written" 69 "it can't write ${state}/record.jsonl" \
  "${bin}/tell"
grep -qF "failed here twice running" "${world}/told" ||
  fail "a red kept whose record couldn't be written wasn't told: $(<"${world}/said")"
rmdir "${state}/record.jsonl"
# And a node silent after an ask that went through, which that look
# alone reads: a record that stops taking lines while it is read
# ends the look only once the silence is told.
fresh "${one}"
: >"${world}/record-goes-at-read"
look "a silent node whose record can't be written by its read" 69 \
  "it can't write ${state}/record.jsonl" "${bin}/tell" -- "${bin}/answers"
grep -qF "the node doesn't answer after the ask for ${one} went through" "${world}/told" ||
  fail "a silent node whose record couldn't be written wasn't told: $(<"${world}/said")"
rmdir "${state}/record.jsonl"
# Nor is the node left unread where the record stops while the ask
# itself is made. The ask is kept all the same: the node is read
# and its silence told, and the look after asks for nothing.
fresh "${one}"
: >"${world}/record-goes-at-ask"
look "a silent node whose record can't be written by its ask's end" 69 \
  "it can't write ${state}/record.jsonl" "${bin}/tell" -- "${bin}/answers"
grep -qF "the node doesn't answer after the ask for ${one} went through" "${world}/told" ||
  fail "a silent node whose ask couldn't be recorded wasn't told: $(<"${world}/said")"
look "the look after an ask that couldn't be recorded" 0 "" "${bin}/tell" -- "${bin}/answers"
calls "is asked for once" "update-to-main" 1
rmdir "${state}/record.jsonl"
# A look asks for nothing whose ending it can't keep, an ask that
# went through or one that failed: each would else be asked for
# again at every look, a switch of the system each time. It is a
# line of the record once, and the pass waits its ask.
# What can't be kept is a folder at the file's name, or a file
# nobody may write.
for unkept in asked refused; do
  for as in folder file; do
    fresh "${one}"
    look "a pass before its ask's ending can't be kept in ${unkept}" 0 \
      "asked for node-core at ${one}"
    rm -f "${state}/asked"
    breaks "${unkept}" "${as}"
    for again in first second; do
      look "a ${again} look that can't keep ${unkept}, a ${as}" 69 \
        "it can't keep ${state}/${unkept}, so it asks for nothing" "${bin}/tell"
    done
    calls "asks no more where it can't keep ${unkept}" "update-to-main" 1
    calls "and builds no more" "nix build" 1
    recorded "is a line of the record once" "\"why\":\"it can't keep ${unkept}" 1
    rm -rf "${state:?}/${unkept}"
    look "the look after ${unkept} can be kept" 0 "asked for node-core at ${one}"
    calls "asks once it can keep ${unkept}" "update-to-main" 2
  done
done
# An ask that could be kept as it began and can't be once it went
# through ends its look as one that can't keep its state does, but
# only once it is said, its line written and its node read; and the
# next look asks for nothing while the file stays so.
fresh "${one}"
echo asked >"${world}/goes-at-ask"
unkept="it can't keep ${state}/asked, so the next look takes ${one} as unasked for"
look "an ask that can't be kept" 69 "${unkept}" "${bin}/tell" -- "${bin}/answers"
recorded "its line is written" '"step":"asked"' 1
grep -qF "the node doesn't answer after the ask for ${one} went through" "${world}/told" ||
  fail "a silent node whose ask couldn't be kept wasn't told: $(<"${world}/said")"
look "the look after, its ask still not to be kept" 69 \
  "it can't keep ${state}/asked, so it asks for nothing" "${bin}/tell" -- "${bin}/answers"
calls "is asked for no more" "update-to-main" 1
calls "and built once" "nix build" 1
rmdir "${state}/asked"
rm "${world}/goes-at-ask"
look "the look after an ask that couldn't be kept" 0 "asked for node-core at ${one}" \
  "${bin}/tell" -- "${bin}/answers"
calls "is asked for a second time" "update-to-main" 2
look "the look after its ask was kept" 0 "" "${bin}/tell" -- "${bin}/answers"
calls "is asked for no more" "update-to-main" 2
calls "and built no more" "nix build" 1
# Nor is what is kept of an ask that ended badly written with nothing
# said where it can't be: an ask put off, its refusals counted no
# further and its node read where it had said it was switching, and
# a switch that failed, its node read all the same. Neither is a
# wait of the record, which would say the ask is made again as one
# kept is.
fresh "${one}"
echo 77 >"${world}/asks"
mkdir -p "${state}/put-off"
look "an ask put off that can't be kept" 69 \
  "it can't keep ${state}/put-off, so the refusals of ${one} count no further" "${bin}/tell"
recorded "is no wait of the record" '"why":"update-to-main ended 77' 0
fresh "${one}"
echo 77 >"${world}/asks"
: >"${world}/switches"
mkdir -p "${state}/put-off"
look "an ask put off, having said it was switching, that can't be kept" 69 \
  "it can't keep ${state}/put-off, so the refusals of ${one} count no further" \
  "${bin}/tell" -- "${bin}/answers"
grep -qF "the node doesn't answer after update-to-main said it was switching" "${world}/told" ||
  fail "a silent node after an unkept put-off that switched wasn't told: $(<"${world}/said")"
fresh "${one}"
echo 1 >"${world}/asks"
: >"${world}/switches"
echo refused >"${world}/goes-at-ask"
look "a switch that failed and can't be kept" 69 \
  "it can't keep ${state}/refused, so ${one} is asked for as if for the first time once it can be" \
  "${bin}/tell" -- "${bin}/answers"
look "the look after, its failure still not to be kept" 69 \
  "it can't keep ${state}/refused, so it asks for nothing" "${bin}/tell" -- "${bin}/answers"
calls "is asked for no more" "update-to-main" 1
grep -qF "the node doesn't answer after update-to-main said it was switching" "${world}/told" ||
  fail "a silent node after a failed switch that couldn't be kept wasn't told: $(<"${world}/said")"
recorded "is no wait of the record" '"why":"update-to-main ended 1' 0
# A giving up that can't be kept is told to nobody, since each look
# after would give the commit up again: here one put off for a pace,
# and one whose switch failed a second time, its node read.
fresh "${one}"
echo 77 >"${world}/asks"
look "an ask refused before its giving up can't be kept" 0 \
  "update-to-main ended 77 ${no_switch}" "${bin}/tell"
put_off_ago "${one}" 21000 900
echo refused >"${world}/goes-at-ask"
look "a giving up that can't be kept" 69 \
  "it can't keep ${state}/refused, so ${one} isn't given up and is asked for again once it can be" \
  "${bin}/tell"
[ ! -s "${world}/told" ] || fail "a giving up that couldn't be kept was told: $(<"${world}/told")"
recorded "and is no line of the record" '"step":"refused"' 0
fresh "${one}"
echo 1 >"${world}/asks"
: >"${world}/switches"
look "a switch that failed before its giving up can't be kept" 0 \
  "and is asked once more" "${bin}/tell" -- "${bin}/answers"
: >"${world}/told"
echo refused >"${world}/goes-at-ask"
look "a giving up after a second switch that can't be kept" 69 \
  "it can't keep ${state}/refused, so ${one} isn't given up and is asked for again once it can be" \
  "${bin}/tell" -- "${bin}/answers"
grep -qF "the node doesn't answer after update-to-main said it was switching" "${world}/told" ||
  fail "a silent node after an unkept giving up that switched wasn't told: $(<"${world}/said")"
# One telling for each of the two looks, the read's: the stand-in
# keeps the last telling alone, so the count is what shows no other.
limits "and the giving up itself is told to nobody" "60 ${bin}/tell" 2
recorded "and is no line of the record" '"step":"refused"' 0
# Nor is a silence left untold where no telling was owed before the
# read, as after a switch that failed once: a record that stops
# taking lines at that read ends the look only once it has told.
fresh "${one}"
echo 1 >"${world}/asks"
: >"${world}/switches"
: >"${world}/record-goes-at-read"
look "a switch that failed, its node silent and its record gone by the read" 69 \
  "it can't write ${state}/record.jsonl" "${bin}/tell" -- "${bin}/answers"
grep -qF "the node doesn't answer after update-to-main said it was switching" "${world}/told" ||
  fail "a silent node after a failed switch, its record gone, wasn't told: $(<"${world}/said")"
rmdir "${state}/record.jsonl"
# The read's line is kept by the time the silence is told: the
# telling goes through the silent node and may take a minute, and a
# look stopped in it would else leave no line of the read.
stand_in tell "cat >${world}/told; cp ${state}/record.jsonl ${world}/record-at-the-telling"
fresh "${one}"
look "a silent node, its read kept before it is told" 0 "the node doesn't answer" \
  "${bin}/tell" -- "${bin}/answers"
lines "its read is kept as it is told" "${world}/record-at-the-telling" '"step":"read"' 1
stand_in tell "cat >${world}/told"
# Nor does a log that can't be written end a look, here one given
# nowhere to say anything: it gives up, tells and ends well.
fresh "${one}"
echo 1 >"${world}/asks"
: >"${world}/switches"
echo 1 >"${world}/answers-at"
look "a switch that failed, before a log that can't be written" 0 \
  "and is asked once more" "${bin}/tell" -- "${bin}/answers"
unsaid=1
look "a giving up whose log can't be written" 0 "" "${bin}/tell" -- "${bin}/answers"
grep -qF "so this Mac's node stays where it is until a newer green passes" "${world}/told" ||
  fail "a giving up whose log couldn't be written wasn't told"
# And such a look builds, asks, reads and tells as any other, the
# record's lines alone showing it.
fresh "${one}"
unsaid=1
look "a build and an ask whose log can't be written" 0 "" "${bin}/tell" -- "${bin}/answers"
calls "builds" "nix build" 1
recorded "and its ask is in the record" '"step":"asked"' 1
recorded "and its read" '"step":"read"' 1
grep -qF "the node doesn't answer after the ask for ${one} went through" "${world}/told" ||
  fail "a silent node after an ask whose log couldn't be written wasn't told"

# A green behind the commit it asked for is the ref set back.
fresh "${one}"
look "a green asked for" 0 "asked for node-core at ${one}"
names "${two}"
moved_ago "${one}" 21600
echo "${one} ${two} 1" >"${world}/behind"
look "a green behind what it asked for" 0 "the green is behind the commit it last asked for"
calls "is not built" "nix build" 1
echo "${one} ${two} 128" >"${world}/behind"
look "a green it can't place by what it asked for" 0 "asked for node-core at ${two}"

# The build's cache is made anew once it is as old as words are kept
# for, by a time kept beside it, and one made since is left.
fresh "${one}"
mkdir -p "${state}/cache"
echo old >"${state}/cache/kept"
: >"${state}/cache-since"
touch -t 202001010000 "${state}/cache-since"
look "a cache older than words are kept for" 0 "asked for node-core at ${one}"
[ ! -e "${state}/cache/kept" ] || fail "a cache as old as that was kept"
aged=$(find "${state}/cache-since" -mtime +1 -print) || aged=unread
[ -z "${aged}" ] || fail "a cache made anew kept the time of the one before it: ${aged}"
echo new >"${state}/cache/kept"
names "${two}"
moved_ago "${one}" 21600
look "a cache made since" 0 "asked for node-core at ${two}"
[ -e "${state}/cache/kept" ] || fail "a cache made since was removed"
# A removal stopped part-way leaves the cache's old time beside what
# is left of it, so the next look removes the rest.
fresh "${one}"
mkdir -p "${state}/cache"
echo old >"${state}/cache/kept"
echo old >"${state}/cache/left"
: >"${state}/cache-since"
touch -t 202001010000 "${state}/cache-since"
: >"${world}/rm-stops"
look "a cache whose removal stops part-way" 69 "it can't make ${state}/cache anew"
aged=$(find "${state}/cache-since" -mtime +1 -print) || aged=unread
[ "${aged}" = "${state}/cache-since" ] ||
  fail "a removal stopped part-way made the cache's time anew, or took it away: ${aged}"
rm "${world}/rm-stops"
look "the look after it" 0 "asked for node-core at ${one}"
[ ! -e "${state}/cache/left" ] || fail "the look after a removal stopped part-way left the rest"
aged=$(find "${state}/cache-since" -mtime +1 -print) || aged=unread
[ -z "${aged}" ] || fail "a cache made anew at last kept the old time: ${aged}"

# What it can't tell from.
unread() {
  local case=$1 green=$2
  fresh "${one}"
  echo "${green}" >"${world}/green"
  look "${case}" 69 "named no commit as refs/checks/green"
  look "${case}, again" 69 "named no commit as refs/checks/green"
  calls "${case}: nothing is built" "nix build" 0
  recorded "${case}: kept once" "\"sha\":\"\",\"why\":\"the remote named no commit" 1
}
unread "a remote that fails" fails
unread "a remote that names nothing" ""
unread "a remote that names another ref" "${one}	refs/checks/greener"
unread "a remote that names a short commit" "${one:0:39}	refs/checks/green"
names "${one}"
look "a remote read again" 0 "asked for node-core at ${one}"
names fails
look "and unread again" 69 "named no commit"
recorded "is kept again" "\"why\":\"the remote named no commit" 2
# So is one after a look that read the green and had nothing to do.
names "${one}"
look "a green asked for, read again" 0 ""
names fails
look "and unread a third time" 69 "named no commit"
recorded "is kept a third time" "\"why\":\"the remote named no commit" 3
fresh "${one}"
mkdir -p "${state}/record.jsonl" "${state}/logs"
echo "what the build before said" >"${state}/logs/${one}.1.log"
look "a record it can't write" 69 "it can't write ${state}/record.jsonl"
calls "builds nothing" "nix build" 0
lines "and empties no words kept" "${state}/logs/${one}.1.log" "what the build before said" 1
rm -r "${state}/record.jsonl"
# Nor from words it can't keep. The shell runs no command whose words
# it can't open a file for, and ends 1 as a check that went red or an
# ask that failed might: so a look that can't keep a build's words
# builds nothing, and one that can't keep an ask's asks for nothing,
# each until its file can be written.
fresh "${one}"
mkdir -p "${state}/logs/${one}.1.log"
# The record holds it, which alone shows it where the log can't be
# written either, as at this first look; and holds it once.
unsaid=1
look "a build whose words and whose log can't be kept" 69 ""
recorded "is a line of the record" "\"why\":\"the words of its build can't be kept" 1
look "a build whose words can't be kept" 69 \
  "the build's words can't be kept in ${state}/logs/${one}.1.log, so it builds nothing"
calls "builds nothing" "nix build" 0
recorded "and starts none" '"step":"start"' 0
recorded "is a line of the record once" "\"why\":\"the words of its build can't be kept" 1
rmdir "${state}/logs/${one}.1.log"
mkdir -p "${state}/logs/${one}.ask.1.log"
unasked="can't be kept in ${state}/logs/${one}.ask.1.log, so it asks for nothing"
unsaid=1
look "an ask whose words and whose log can't be kept" 69 ""
recorded "is a line of the record" "\"why\":\"the words of its ask can't be kept" 1
look "an ask whose words can't be kept" 69 "update-to-main's words ${unasked}"
calls "asks for nothing" "update-to-main" 0
recorded "is a line of the record once" "\"why\":\"the words of its ask can't be kept" 1
rmdir "${state}/logs/${one}.ask.1.log"
look "the look after it" 0 "asked for node-core at ${one}"
calls "builds nothing again" "nix build" 1
# Nor does it build what it couldn't keep the ending of, a pass or a
# red, which would be built again at every look.
for unkept in passed red; do
  for as in folder file; do
    fresh "${one}"
    breaks "${unkept}" "${as}"
    for again in first second; do
      look "a ${again} look that can't keep ${unkept}, a ${as}" 69 \
        "it can't keep ${state}/${unkept}, so it builds nothing"
    done
    calls "builds nothing where it can't keep ${unkept}" "nix build" 0
    recorded "is a line of the record once" "\"why\":\"it can't keep ${unkept}" 1
    rm -rf "${state:?}/${unkept}"
    look "the look after ${unkept} can be kept" 0 "asked for node-core at ${one}"
    calls "builds once it can keep ${unkept}" "nix build" 1
  done
done
# And a pass, a red or a wait that could be kept as the look read it
# and can't be once the build has ended, or the wait is met, is said
# and ends its look the same way.
fresh "${one}"
echo passed >"${world}/goes-at-build"
look "a pass that can't be kept once built" 69 \
  "it can't keep ${state}/passed, so the next look takes ${one} as unbuilt"
calls "is asked for all the same" "update-to-main" 1
fresh "${one}"
echo 101 >"${world}/nix"
echo red >"${world}/goes-at-build"
look "a red that can't be kept once built" 69 \
  "it can't keep ${state}/red, so the next look takes ${one} as unbuilt"
look "the look after it" 69 "it can't keep ${state}/red, so it builds nothing"
calls "is built once" "nix build" 1
fresh "${one}"
look "a pass asked for, before a wait that can't be remembered" 0 \
  "asked for node-core at ${one}"
names "${two}"
breaks waits folder
for again in first second; do
  look "a ${again} wait that can't be remembered" 69 \
    "it can't keep ${state}/waits, so this wait is a line of the record at each look"
done
recorded "is a line of the record at each look" '"why":"it last passed' 2
# A read whose words can't be kept is made all the same, and what it
# found is said and told with its words kept nowhere: the shell's
# ending would else be read as a node that doesn't answer.
fresh "${one}"
mkdir -p "${state}/logs/${one}.read.log"
look "a read whose words can't be kept" 0 \
  "can't be kept in ${state}/logs/${one}.read.log, so it is kept nowhere" \
  "${bin}/tell" -- "${bin}/answers"
calls "is made all the same" "answers" 7
grep -qF "ended 4 at the last of 7 reads, 10 s apart; its words could be kept nowhere" \
  "${world}/told" || fail "a read kept nowhere wasn't told so: $(<"${world}/told")"
linked() {
  local case=$1 link=$2
  fresh "${one}"
  mkdir -p "${state}/logs"
  ln -s "${world}/his" "${link}"
  look "${case}" 69 "${link} is a link"
  calls "${case}: nothing is built" "nix build" 0
  [ ! -e "${world}/his" ] || fail "${case}: it wrote where the link names"
}
linked "a kept file that is a link" "${state}/asked"
linked "a link among the builds' words" "${state}/logs/${one}.1.log"
fresh "${one}"
mkdir -p "${world}/his"
ln -s "${world}/his" "${state}"
look "a state that is a link" 69 "${state} is a link"
[ ! -e "${world}/his/record.jsonl" ] || fail "a state that is a link: it wrote there"
rm "${state}"
rm -r "${world}/his"

worded() {
  local case=$1 says=$2 ended=0
  shift 2
  fresh "${one}"
  PATH=${bin}:${PATH} "${BASH}" "${keeps_up}" "$@" 2>"${world}/said" || ended=$?
  if [ "${ended}" != 64 ] || ! grep -qF -- "${says}" "${world}/said"; then
    fail "${case}: ended ${ended}, wanted 64 saying '${says}': $(<"${world}/said")"
  fi
  [ ! -e "${world}/calls" ] || fail "${case}: it asked something: $(<"${world}/calls")"
}
worded "a word left out" "it takes 14 words or more, given 13" remote ref flake check input \
  "${state}" "${lock}" 1 2 3 4 5 6
worded "a pace that is no number" "soon is no whole number" remote ref flake check input \
  "${state}" "${lock}" soon 2 3 4 5 6 7
worded "a floor with a leading zero" "030 is no whole number" remote ref flake check input \
  "${state}" "${lock}" 1 030 3 4 5 6 7
worded "a check JSON would escape" 'che"ck names no check or input' remote ref flake 'che"ck' \
  input "${state}" "${lock}" 1 2 3 4 5 6 7
worded "an input JSON would escape" 'in put names no check or input' remote ref flake check \
  'in put' "${state}" "${lock}" 1 2 3 4 5 6 7

# Over git itself: a remote whose main holds one commit and whose side
# branch holds another, which the remote would give to whoever asked for
# it by name. Only what main holds is built, the other is never read,
# and what is kept of main holds no tree.
fresh "${one}"
rm "${bin}/git"
remote=${PWD}/remote
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
export GIT_AUTHOR_NAME=someone GIT_AUTHOR_EMAIL=someone@example.com
export GIT_COMMITTER_NAME=someone GIT_COMMITTER_EMAIL=someone@example.com
git init -q -b main "${remote}"
git -C "${remote}" config uploadpack.allowFilter true
git -C "${remote}" config uploadpack.allowAnySHA1InWant true
echo held >"${remote}/file"
git -C "${remote}" add file
git -C "${remote}" commit -q -m "on main"
on_main=$(git -C "${remote}" rev-parse HEAD)
git -C "${remote}" checkout -q -b side
echo aside >"${remote}/file"
git -C "${remote}" commit -q -a -m "off main"
off_main=$(git -C "${remote}" rev-parse HEAD)
git -C "${remote}" checkout -q main
over_git() {
  local case=$1 want=$2 says=$3 ended=0
  PATH=${bin}:${PATH} "${BASH}" "${keeps_up}" "file://${remote}" refs/checks/green \
    github:example/core checks.aarch64-darwin.mycelium node-core "${state}" "${lock}" 21600 \
    30720 25 4 4 120 0 2>"${world}/said" || ended=$?
  if [ "${ended}" != "${want}" ] || ! grep -qF -- "${says}" "${world}/said"; then
    fail "${case}: ended ${ended}, wanted ${want} saying '${says}': $(<"${world}/said")"
  fi
}
git -C "${remote}" update-ref refs/checks/green "${off_main}"
over_git "git: a green on a side branch" 0 "the green is a commit the remote's main doesn't hold"
calls "git: a green off main builds nothing" "nix build" 0
kept_of() {
  git --git-dir "${state}/main.git" cat-file --batch-all-objects --batch-check
}
kinds=$(kept_of)
[[ ${kinds} != *"${off_main}"* ]] || fail "git: the commit off main was read from the remote"
[[ ${kinds} != *" tree "* ]] || fail "git: a tree of main's was kept: ${kinds}"
[[ ${kinds} == *"${on_main} commit"* ]] || fail "git: main's commit wasn't kept: ${kinds}"
git -C "${remote}" update-ref refs/checks/green "${on_main}"
over_git "git: a green main holds" 0 "asked for node-core at ${on_main}"
calls "git: a green on main is built" "github:example/core/${on_main}#" 1
# Main moves between two looks, as it does every day: what is kept of
# it takes the newer commits, still with no tree.
echo more >"${remote}/file"
git -C "${remote}" commit -q -a -m "on main, later"
later=$(git -C "${remote}" rev-parse HEAD)
git -C "${remote}" update-ref refs/checks/green "${later}"
moved_ago "${on_main}" 21600
over_git "git: a main that moved since it was kept" 0 "asked for node-core at ${later}"
kinds=$(kept_of)
[[ ${kinds} == *"${later} commit"* ]] || fail "git: main's newer commit wasn't kept: ${kinds}"
[[ ${kinds} != *" tree "* ]] || fail "git: a tree of the main that moved was kept: ${kinds}"
# And a ref set back to a commit behind the one it asked for.
git -C "${remote}" update-ref refs/checks/green "${on_main}"
moved_ago "${later}" 21600
over_git "git: a green behind what it asked for" 0 \
  "the green is behind the commit it last asked for"
calls "git: a green behind builds nothing more" "github:example/core/${on_main}#" 1
# And a pass that waits its ask: given up where the green is set back
# behind it, asked for where the green is past it.
echo "${on_main} $((EPOCHSECONDS - 21600))" >"${state}/asked"
passed_ago "${later}" 10
over_git "git: a green behind what passed" 0 "the green is behind what passed here"
read -r given _ <"${state}/passed"
[ "${given}" = none ] || fail "git: a pass the green is behind wasn't given up: ${given}"
rm "${state}/asked"
passed_ago "${on_main}" 10
git -C "${remote}" update-ref refs/checks/green "${later}"
over_git "git: a green past what passed" 0 "asked for node-core at ${on_main}"
git -C "${remote}" update-ref refs/checks/green "${on_main}"
# A kept main a stopped look left half made is made again.
rm -rf "${state}"
mkdir -p "${state}/main.git"
over_git "git: a kept main half made" 0 "asked for node-core at ${on_main}"
whole

[ "${failures}" -eq 0 ] || exit 1
