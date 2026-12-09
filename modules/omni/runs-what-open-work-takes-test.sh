#!/usr/bin/env bash
# The test of runs-what-open-work-takes.sh, against a stand-in open-work
# that writes its usage as the terminal kit does: a table it takes whole
# passes, whatever colour the caller asks for; one holding a command it
# refuses, reads as another, hangs on, or that names a group, fails
# saying which and where to change it; a last line with no line break is
# asked too; a program that can't be started is said as that; and an
# empty table fails, since it asked nothing.
#
# The stand-in answers `show` with its usage, in colour where it is asked
# for one; `list` with an argument; `shown` with another command's;
# `deep` with that of a command under it; `quests` and no word at all
# as a group; ends `wait` as timeout ends one
# it stopped; and refuses the rest as the kit does, ending 64.
#
#   runs-what-open-work-takes-test.sh RUNS-WHAT-OPEN-WORK-TAKES
set -euo pipefail

script=$1
work=$(mktemp -d)
trap 'rm -rf "${work}"' EXIT
fail() {
  echo "FAIL: $1" >&2
  exit 1
}

cat > "${work}/open-work" << EOF
#!${BASH}
case \$1 in
  show)
    if [ -n "\${FORCE_COLOR:-}" ]; then
      printf '\\033[2mUsage:\\033[0m  open-work show\\n'
    else
      echo 'Usage:  open-work show'
    fi
    ;;
  list) echo 'Usage:  open-work list QUEST' ;;
  deep) echo 'Usage:  open-work deep under [OPTIONS]' ;;
  shown) echo 'Usage:  open-work show' ;;
  quests) echo 'Usage:  open-work quests COMMAND' ;;
  --help) echo 'Usage:  open-work [OPTIONS] COMMAND' ;;
  wait) exit 124 ;;
  *) echo "no open-work command called \$1" >&2; exit 64 ;;
esac
EOF
chmod +x "${work}/open-work"

# Runs the script on the table in $1 with the program in $2, or the
# stand-in, keeping what it said and how it ended.
run() {
  ended=0
  said=$("${BASH}" "${script}" "${2:-${work}/open-work}" "$1" 2>&1) || ended=$?
}

# Fails unless the table in $1 ended 1 and said $2, a pattern.
refused() {
  run "${work}/$1"
  [[ ${ended} == 1 ]] || fail "the $1 table ended ${ended}, not 1: ${said}"
  # shellcheck disable=SC2053 # the right side is a pattern on purpose
  [[ ${said} == $2 ]] || fail "the $1 table wasn't said so: ${said}"
  [[ ${said} == *"Change the route in modules/omni/routes.json, or the command in"* ]] \
    || fail "the $1 table's failure didn't say where to change it: ${said}"
}

printf 'open-work show\tshow\nopen-work list\tlist\n' > "${work}/taken"
run "${work}/taken"
[[ ${ended} == 0 ]] || fail "a table the stand-in takes ended ${ended}: ${said}"
export FORCE_COLOR=1
run "${work}/taken"
unset FORCE_COLOR
[[ ${ended} == 0 ]] || fail "a caller's colour reached the usage line: ${said}"

printf 'open-work show\tshow\nopen-work gone\tgone\n' > "${work}/gone"
refused gone "*omni's table runs 'open-work gone', which the open-work built here refuses:*"
[[ ${said} == *"no open-work command called gone"* ]] || fail "the refusal wasn't said: ${said}"
[[ ${said} != *"'open-work show'"* ]] || fail "a command it takes was said as a fault: ${said}"

printf 'open-work shown\tshown\n' > "${work}/misread"
refused misread "*runs 'open-work shown', which the open-work built here reads as: open-work show*"

printf 'open-work deep\tdeep\n' > "${work}/deeper"
refused deeper "*runs 'open-work deep', which the open-work built here reads as: open-work deep u*"

printf 'open-work quests\tquests\n' > "${work}/group"
refused group "*runs 'open-work quests', a group of open-work's that runs nothing*"
printf 'open-work\n' > "${work}/bare"
refused bare "*runs 'open-work', a group of open-work's that runs nothing*"

printf 'open-work wait\twait\n' > "${work}/hung"
refused hung "*runs 'open-work wait', on whose help the open-work built here hung*"

printf 'open-work show\tshow\nopen-work gone\tgone' > "${work}/unended"
refused unended "*runs 'open-work gone', which the open-work built here refuses:*"

run "${work}/taken" "${work}/no-such-open-work"
[[ ${ended} == 1 && ${said} == *"went unasked: ${work}/no-such-open-work couldn't be started"* ]] \
  || fail "a program that isn't there ended ${ended}: ${said}"

: > "${work}/empty"
refused empty "*runs no open-work command, so nothing was asked*"

echo "runs-what-open-work-takes says each command open-work refuses or misreads"
