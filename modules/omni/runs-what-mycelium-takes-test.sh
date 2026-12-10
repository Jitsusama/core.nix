#!/usr/bin/env bash
# The test of runs-what-mycelium-takes.sh, against a stand-in mycelium:
# a table it takes whole passes; one holding a command it refuses, or
# reads as another, fails saying which, with omni's own words unless a
# caller gives its three; and an empty table fails, since it asked
# nothing. The stand-in answers `balance` with its usage, `machines` with
# another command's, and refuses the rest as mycelium does, ending 64
# where clap's own end would be 2.
#
#   runs-what-mycelium-takes-test.sh RUNS-WHAT-MYCELIUM-TAKES
set -euo pipefail

script=$1
work=$(mktemp -d)
trap 'rm -rf "${work}"' EXIT
fail() {
  echo "FAIL: $1" >&2
  exit 1
}

cat > "${work}/mycelium" << EOF
#!${BASH}
[ "\$1" != --realm ] || shift 2
case \$1 in
  balance) echo 'Usage: mycelium balance [OPTIONS]' ;;
  machines) echo 'Usage: mycelium machine [OPTIONS] [NAME]' ;;
  *) echo "error: unrecognized subcommand '\$1'" >&2; exit 64 ;;
esac
EOF
chmod +x "${work}/mycelium"

# Runs the script on the table in $1 with the words after it, keeping
# what it said and how it ended.
run() {
  local table=$1
  shift
  ended=0
  said=$("${BASH}" "${script}" "${work}/mycelium" "${table}" "$@" 2>&1) || ended=$?
}

printf 'mycelium balance\t--realm\twork\tbalance\t--hours\t1\n' > "${work}/taken"
run "${work}/taken"
[[ ${ended} == 0 ]] || fail "a table the stand-in takes ended ${ended}: ${said}"

printf 'mycelium balance\tbalance\nmycelium stars\tstars\tlist\n' > "${work}/refused"
run "${work}/refused"
[[ ${ended} == 1 ]] || fail "a refused command ended ${ended}, not 1: ${said}"
[[ ${said} == *"omni's table runs 'mycelium stars', which the mycelium core locks refuses:"* ]] \
  || fail "a refused command wasn't said as omni's: ${said}"
[[ ${said} == *"unrecognized subcommand 'stars'"* ]] || fail "mycelium's refusal wasn't said: ${said}"
[[ ${said} == *"or change the route in"*"modules/omni/routes.json in the change"* ]] \
  || fail "omni's failure didn't send it to its route: ${said}"
[[ ${said} != *"'mycelium balance'"* ]] || fail "a command it takes was said as a fault: ${said}"

printf 'mycelium machines\tmachines\n' > "${work}/misread"
run "${work}/misread" "modules/x/caller.rs" "the call" "modules/x/caller.rs and its row"
[[ ${ended} == 1 ]] || fail "a command read as another ended ${ended}, not 1: ${said}"
[[ ${said} == *"modules/x/caller.rs runs 'mycelium machines', which the mycelium core locks reads as: mycelium machine [OPTIONS] [NAME]"* ]] \
  || fail "a command read as another wasn't said as the caller's: ${said}"
[[ ${said} == *"or change the call in"*"modules/x/caller.rs and its row in the change"* ]] \
  || fail "a caller's failure didn't send it to its call: ${said}"

: > "${work}/empty"
run "${work}/empty"
[[ ${ended} == 1 && ${said} == *"runs no mycelium command, so nothing was asked"* ]] \
  || fail "an empty table ended ${ended}: ${said}"

echo "runs-what-mycelium-takes says each command mycelium refuses or misreads"
