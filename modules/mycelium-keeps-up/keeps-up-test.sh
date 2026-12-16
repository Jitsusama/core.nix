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
# ask and not the build, and the green that passed is asked for at a
# later look with nothing built again; an ask update-to-main ends badly
# is asked once more, then kept and told; a file named held holds every
# look; and it can't tell, building nothing, from a remote that names no
# commit, words that are wrong, a record it can't write or a kept file
# that is a link. Its last cases run it over git itself, since which
# commits main holds is the one gate before a build with no sandbox.
#
# Every tool it finds on PATH is a stand-in here that says what the test
# set and keeps what it was asked, but find, ln and readlink, which are
# the machine's own, and git in the last cases. Time passing is its kept
# files set back.
#
#   keeps-up-test.sh KEEPS-UP
set -euo pipefail

keeps_up=$1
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
*) exit 2 ;;
esac"
# A build during which another takes the lock, where the test says so.
stand_in nix "
cat ${world}/built
if [ -e ${world}/taken ]; then
  rm -f ${lock}
  ln -s \"\$(cat ${world}/taken)\" ${lock}
fi
exit \"\$(cat ${world}/nix)\""
stand_in update-to-main "
cat >/dev/null
exit \"\$(cat ${world}/asks)\""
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
[ ! -e ${world}/leaves ] || cp ${world}/leaves ${world}/idle"
stand_in tell "cat >${world}/told"
# The limit a command is given is kept apart from the calls, which count
# the command itself, and the command is run with none.
cat >"${bin}/timeout" <<EOF
#!${BASH}
echo "\$1 \$2 \$3" >>"${world}/limits"
shift
exec "\$@"
EOF
chmod +x "${bin}/timeout"

failures=0
fail() {
  echo "FAIL $*" >&2
  failures=$((failures + 1))
}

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
    "${world}/taken" "${world}/leaves"
  echo "$1	refs/checks/green" >"${world}/green"
  echo holds >"${world}/main"
  echo 0 >"${world}/nix"
  : >"${world}/built"
  echo 0 >"${world}/asks"
  echo "AC Power" >"${world}/power"
  echo 40000 >"${world}/free"
  echo 60 >"${world}/memory"
  echo 1 >"${world}/cargo"
  echo 600 >"${world}/idle"
  # The seconds a look is given to wait for someone to leave the Mac.
  given=0
}

# One look, held to how it ended and to a line it said holding `says`,
# or to saying nothing where `says` is empty.
look() {
  local case=$1 want=$2 says=$3 ended=0
  shift 3
  PATH=${bin}:${PATH} "${BASH}" "${keeps_up}" https://example.com/core refs/checks/green \
    github:example/core checks.aarch64-darwin.mycelium node-core "${state}" "${lock}" 21600 \
    30720 25 4 4 120 "${given}" "$@" 2>"${world}/said" || ended=$?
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
names() {
  echo "$1	refs/checks/green" >"${world}/green"
}

fresh "${one}"
look "a green that passes" 0 "asked for node-core at ${one}, which passed here"
build="nix build --no-link -L --max-jobs 4 --cores 4"
build+=" github:example/core/${one}#checks.aarch64-darwin.mycelium"
# What the start and the end of a first try say the Mac had.
had='"try":1,"free_mib":40000,"memory_level":60'
calls "the check is built at the green, with its jobs and cores" "${build}" 1
calls "the node's input is asked for at the green" \
  "update-to-main ask --at node-core=${one}" 1
limits "the look at the remote is given a minute" "60 git ls-remote" 1
limits "the read of main is given ten" "600 git --git-dir" 1
limits "the question of main is given a minute" "60 git --git-dir" 1
limits "the build is given three hours" "10800 nix build" 1
limits "the ask is given two" "7200 update-to-main ask" 1
recorded "its start is recorded with what the Mac had" \
  "{\"step\":\"start\",\"sha\":\"${one}\"" 1
recorded "the start says the check, the try, the disk and the memory" \
  "\"check\":\"checks.aarch64-darwin.mycelium\",${had}}" 1
recorded "its end is recorded as passed" \
  "\"rc\":0,\"minutes\":0,\"passed\":true,${had},\"failed\":[]}" 1
recorded "its ask is recorded" \
  "\"sha\":\"${one}\",\"input\":\"node-core\"}" 1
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
look "a telling that fails" 0 "the telling ended 3" "${bin}/tell"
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

# A pass whose ask waits starts the pace all the same.
fresh "${one}"
echo 119 >"${world}/idle"
look "a pass with someone at the Mac" 0 "someone is at the Mac"
names "${two}"
look "a newer green inside the pace of that pass" 0 "builds again once in 21600 s"
calls "is not built behind it" "nix build" 1
passed_ago "${one}" 21600
look "a newer green past the pace of that pass" 0 "someone is at the Mac"
calls "is built" "nix build" 2

# An ask update-to-main ends badly: once more, then kept and told.
fresh "${one}"
echo 77 >"${world}/asks"
look "an ask refused" 0 "update-to-main ended 77 asked for node-core at the green" "${bin}/tell"
[ ! -e "${state}/asked" ] || fail "an ask refused was kept as asked"
[ ! -e "${world}/told" ] || fail "an ask refused once was told"
echo 0 >"${world}/asks"
look "an ask refused is asked once more" 0 "asked for node-core at ${one}" "${bin}/tell"
calls "with nothing built again" "nix build" 1
calls "twice in all" "update-to-main ask" 2
[ ! -e "${state}/refused" ] || fail "an ask that went through left its refusal"
fresh "${one}"
echo 1 >"${world}/asks"
look "an ask that failed" 0 "update-to-main ended 1 asked for node-core at the green" "${bin}/tell"
look "an ask that failed twice" 0 \
  "update-to-main ended 1 at its second ask for node-core at ${one}" "${bin}/tell"
recorded "is kept" "{\"step\":\"refused\"" 1
recorded "with how it ended" "\"input\":\"node-core\",\"rc\":1}" 1
grep -qF "update-to-main's words are kept in ${state}/logs/${one}.ask.2.log" "${world}/told" ||
  fail "an ask that failed twice wasn't told with where its words are: $(<"${world}/told")"
rm "${world}/told"
look "a green whose ask failed twice" 0 "" "${bin}/tell"
calls "is asked for no more" "update-to-main ask" 2
[ ! -e "${world}/told" ] || fail "an ask that failed twice was told twice"
names "${two}"
look "a newer green inside the pace of its pass" 0 "builds again once in 21600 s" "${bin}/tell"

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
fresh "${one}"
mkdir -p "${state}/record.jsonl"
look "a record it can't write" 69 "it can't write ${state}/record.jsonl"
calls "builds nothing" "nix build" 0
rm -r "${state}/record.jsonl"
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
# A kept main a stopped look left half made is made again.
rm -rf "${state}"
mkdir -p "${state}/main.git"
over_git "git: a kept main half made" 0 "asked for node-core at ${on_main}"
whole

[ "${failures}" -eq 0 ] || exit 1
