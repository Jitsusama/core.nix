#!/usr/bin/env bash
# The test of keeps-up.sh, which keeps a Mac's mycelium node at the
# newest green its own check passed at. One look at a new green builds
# the check there, niced, with the jobs and cores it is given, and asks
# update-to-main for the input at that commit once it passes; a green
# asked for is left alone; a red is built once more, kept at the second
# with its failed tests' names, told once and never built again; the
# pace holds a look after a move and after a kept red alike; a green
# the remote's main doesn't hold, a main it can't read, battery, a
# full disk, short memory, a cargo running and a lock a living process
# holds are each a wait kept once in the record, and so is each of those
# it can't read; a lock whose holder is gone is taken; someone at the Mac
# holds the ask and not the build, and the green that passed is asked for
# at a later look with nothing built again; an ask update-to-main ends
# badly is asked again; and it can't tell, building nothing, from a
# remote that names no commit, words that are wrong, a record it can't
# write or a kept file that is a link.
#
# Every tool it finds on PATH is a stand-in here that says what the test
# set and keeps what it was asked, but nice and timeout, which are the
# machine's own. Time passing is its kept files set back.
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
kept_main="-C ${state}/main.git"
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
  [ \"\$(cat ${world}/main)\" = holds ] || exit 1
  ;;
*) exit 2 ;;
esac"
stand_in nix "
cat ${world}/built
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
# No time passes here: the stand-in for sleep returns at once, and the
# look is given no seconds to wait for someone to leave the Mac.
stand_in sleep ":"
stand_in tell "cat >${world}/told"

failures=0
fail() {
  echo "FAIL $*" >&2
  failures=$((failures + 1))
}

# A Mac that can spare a build, with nobody at it, whose check passes
# and whose ask goes through, naming a green.
fresh() {
  rm -rf "${state}" "${lock%/*}" "${world}/calls" "${world}/told"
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
}

# One look, held to how it ended and to a line it said holding `says`,
# or to saying nothing where `says` is empty.
look() {
  local case=$1 want=$2 says=$3 ended=0
  shift 3
  PATH=${bin}:${PATH} "${BASH}" "${keeps_up}" https://example.com/core refs/checks/green \
    github:example/core checks.aarch64-darwin.mycelium node-core "${state}" "${lock}" 21600 \
    30720 25 4 4 120 0 "$@" 2>"${world}/said" || ended=$?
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
# The same of the calls its tools were given, and of the record.
calls() {
  lines "$1" "${world}/calls" "$2" "$3"
}
recorded() {
  lines "$1" "${state}/record.jsonl" "$2" "$3"
}
# Sets what it kept of its last ask, or of its last red, this many
# seconds back.
asked_ago() {
  echo "$1 $((EPOCHSECONDS - $2))" >"${state}/asked"
}
red_ago() {
  echo "$1 $2 $((EPOCHSECONDS - $3))" >"${state}/red"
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
recorded "its start is recorded with what the Mac had" \
  "{\"step\":\"start\",\"sha\":\"${one}\"" 1
recorded "the start says the check, the try, the disk and the memory" \
  "\"check\":\"checks.aarch64-darwin.mycelium\",${had}}" 1
recorded "its end is recorded as passed" \
  "\"rc\":0,\"minutes\":0,\"passed\":true,${had},\"failed\":[]}" 1
recorded "its ask is recorded" \
  "\"sha\":\"${one}\",\"input\":\"node-core\"}" 1
[ ! -e "${lock}" ] || fail "a build that ended left its lock"
[ ! -e "${state}/building" ] || fail "the lock was made among what it keeps"
read -r kept _ <"${state}/asked"
holds "it keeps the commit it asked for" "${kept}" "${one}"

look "a green already asked for" 0 ""
calls "builds nothing more" "nix build" 1
calls "asks nothing more" "update-to-main ask" 1

echo "${two}	refs/checks/green" >"${world}/green"
look "a newer green inside the pace" 0 "looks again once in 21600 s"
look "the same wait at the next look" 0 "looks again once in 21600 s"
calls "a wait builds nothing" "nix build" 1
recorded "a wait is kept once for its commit and reason" "\"step\":\"waits\"" 1
asked_ago "${one}" 21600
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

fresh "${one}"
mkdir -p "${lock%/*}"
echo "$$ another ${three}" >"${lock}"
look "a lock a living process holds" 0 "a build holds ${lock}"
calls "a held lock builds nothing" "nix build" 0
read -r holder _ <"${lock}"
holds "and is left its holder's" "${holder}" "$$"
# A process that has ended: this shell's own child, waited for.
"${BASH}" -c : &
gone=$!
wait "${gone}"
mkdir -p "${lock%/*}"
echo "${gone} another ${three}" >"${lock}"
look "a lock whose holder is gone" 0 "asked for node-core at ${one}"
calls "is taken and the check built" "nix build" 1
[ ! -e "${lock}" ] || fail "a lock taken from a holder that was gone was left"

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
look "a red" 0 "the check ended 101 at ${one}, and is built once more at the next look" \
  "${bin}/tell"
both='"client::tests::bounded::gives_up","share::disk::tests::laid_for_group"'
calls "a first red asks nothing" "update-to-main ask" 0
recorded "a first red is recorded with each failed test once, in order" \
  "\"rc\":101,\"minutes\":0,\"passed\":false,${had},\"failed\":[${both}]}" 1
[ ! -e "${world}/told" ] || fail "a first red was told"
recorded "a first red is no red kept" "\"step\":\"red\"" 0
look "a red built once more" 0 "failed twice here at ${one}" "${bin}/tell"
recorded "the second build is its second try" "\"try\":2," 2
recorded "a second red is kept with its failed tests" \
  "\"sha\":\"${one}\",\"failed\":[${both}]}" 1
grep -qF "client::tests::bounded::gives_up share::disk::tests::laid_for_group; the build's words" \
  "${world}/told" || fail "a red kept wasn't told with its failed tests: $(<"${world}/told")"
rm "${world}/told"
look "a red kept" 0 "" "${bin}/tell"
calls "a red kept is never built again" "nix build" 2
[ ! -e "${world}/told" ] || fail "a red kept was told twice"
calls "a red asks nothing" "update-to-main ask" 0

echo "${two}	refs/checks/green" >"${world}/green"
look "a newer green inside the pace of a red kept" 0 "looks again once in 21600 s" "${bin}/tell"
calls "is not built" "nix build" 2
red_ago "${one}" 2 21600
echo 0 >"${world}/nix"
look "a newer green past the pace of a red kept" 0 "asked for node-core at ${two}" "${bin}/tell"
[ ! -e "${state}/red" ] || fail "a pass left the red it followed"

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
echo 120 >"${world}/idle"
look "nobody at the Mac for its floor" 0 "asked for node-core at ${one}"
calls "what passed is not built again" "nix build" 1
calls "and is asked for" "update-to-main ask --at node-core=${one}" 1

fresh "${one}"
echo 77 >"${world}/asks"
look "an ask refused" 0 "update-to-main ended 77 asked for node-core at the green"
[ ! -e "${state}/asked" ] || fail "an ask refused was kept as asked"
echo 0 >"${world}/asks"
look "an ask refused is asked again" 0 "asked for node-core at ${one}"
calls "with nothing built again" "nix build" 1
calls "twice in all" "update-to-main ask" 2

# What it can't tell from.
unread() {
  local case=$1 green=$2
  fresh "${one}"
  echo "${green}" >"${world}/green"
  look "${case}" 69 "named no commit as refs/checks/green"
  calls "${case}: nothing is built" "nix build" 0
}
unread "a remote that fails" fails
unread "a remote that names nothing" ""
unread "a remote that names another ref" "${one}	refs/checks/greener"
unread "a remote that names a short commit" "${one:0:39}	refs/checks/green"
fresh "${one}"
mkdir -p "${state}/record.jsonl"
look "a record it can't write" 69 "it can't write ${state}/record.jsonl"
calls "builds nothing" "nix build" 0
fresh "${one}"
mkdir -p "${state}"
ln -s "${world}/his" "${state}/asked"
look "a kept file that is a link" 69 "${state}/asked is a link"
calls "a link: nothing is built" "nix build" 0
[ ! -e "${world}/his" ] || fail "a link: it wrote where the link names"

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

[ "${failures}" -eq 0 ] || exit 1
