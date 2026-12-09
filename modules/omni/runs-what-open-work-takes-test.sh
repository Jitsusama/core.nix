#!/usr/bin/env bash
# The test of runs-what-open-work-takes.sh, against a stand-in open-work
# that answers help/1 as the terminal kit does: a table it takes whole
# passes; one holding a command it refuses, reads as another, hangs on
# whether or not it heeds being told to stop, answers without help/1, or
# that names a group, fails saying which and where to change it; a
# command that reads what it is given doesn't swallow the routes after
# it; a line with no word is passed over and a last line with no line
# break asked; a program that can't be started ends the asking, with no
# route blamed; and an empty table fails, since it asked nothing.
#
# The stand-in answers `show` and `eats` as themselves, `eats` once it
# has read all it is given; `shown` as `show`; `quests` and no word at
# all as a group; `old` with a usage line alone and `next` with a record
# of another kind; sleeps a minute on `wait`, and on `stuck` deaf to
# being stopped; and refuses the rest as the kit does, ending 64.
#
#   runs-what-open-work-takes-test.sh RUNS-WHAT-OPEN-WORK-TAKES
set -euo pipefail

script=$1
work=$(mktemp -d)
trap 'rm -rf "${work}"' EXIT
sleep=$(command -v sleep)

cat > "${work}/open-work" << EOF
#!${BASH}
# help/1 for the command named \$1, a group where \$2 is true.
help() {
  printf '{"schema":"help/1","name":"%s","group":%s}\n' "\$1" "\${2:-false}"
}
case \$1 in
  show) help 'open-work show' ;;
  eats)
    while read -r _; do :; done
    help 'open-work eats'
    ;;
  shown) help 'open-work show' ;;
  quests) help 'open-work quests' true ;;
  --help) help 'open-work' true ;;
  old) echo 'Usage:  open-work old' ;;
  next) echo '{"schema":"help/2","name":"open-work next","group":false}' ;;
  wait) exec ${sleep} 60 ;;
  stuck)
    trap "" TERM
    exec ${sleep} 60
    ;;
  *) echo "no open-work command called \$1" >&2; exit 64 ;;
esac
EOF
chmod +x "${work}/open-work"

# Runs the script on the table named $1 with the program in $2, or the
# stand-in, waiting a second for each answer, keeping what it said and
# how it ended.
run() {
  ended=0
  said=$("${BASH}" "${script}" "${2:-${work}/open-work}" "${work}/$1" 1 2>&1) || ended=$?
}

# Ends the test, saying what was wrong, how the script ended and what it
# had said.
wrong() {
  echo "FAIL: $1: it ended ${ended}, saying: ${said}" >&2
  exit 1
}

# Fails unless the table named $1 ended 1, saying the words in $2 and
# where to change the route.
refused() {
  run "$1"
  [[ ${ended} == 1 ]] || wrong "the $1 table didn't end 1"
  [[ ${said} == *"$2"* ]] || wrong "the $1 table wasn't said so"
  [[ ${said} == *"Change the route in modules/omni/routes.json, or the command in"* ]] ||
    wrong "the $1 table's failure didn't say where to change it"
}

printf 'open-work show\tshow\nopen-work eats\teats\n' > "${work}/taken"
run taken
[[ ${ended} == 0 ]] || wrong "a table the stand-in takes failed"

printf 'open-work show\tshow\nopen-work gone\tgone\n' > "${work}/gone"
refused gone "omni's table runs 'open-work gone', which the open-work built here refuses:"
[[ ${said} == *"no open-work command called gone"* ]] || wrong "the refusal wasn't said"
[[ ${said} != *"'open-work show'"* ]] || wrong "a command it takes was said as a fault"

printf 'open-work eats\teats\nopen-work gone\tgone\n' > "${work}/eaten"
refused eaten "runs 'open-work gone', which the open-work built here refuses:"

printf 'open-work shown\tshown\n' > "${work}/misread"
refused misread "runs 'open-work shown', which the open-work built here reads as: open-work show"

printf 'open-work quests\tquests\n' > "${work}/group"
refused group "runs 'open-work quests', a group of open-work's, which runs nothing"
printf 'open-work\n' > "${work}/bare"
refused bare "runs 'open-work', a group of open-work's, which runs nothing"

printf 'open-work old\told\n' > "${work}/unsaid"
refused unsaid "runs 'open-work old', whose help the open-work built here doesn't say as help/1"
printf 'open-work next\tnext\n' > "${work}/later"
refused later "runs 'open-work next', whose help the open-work built here doesn't say as help/1"

printf 'open-work wait\twait\n' > "${work}/hung"
refused hung "runs 'open-work wait', on whose help the open-work built here hung"
# One deaf to being stopped is killed, long before it would end itself.
printf 'open-work stuck\tstuck\n' > "${work}/deaf"
began=${SECONDS}
refused deaf "runs 'open-work stuck', on whose help the open-work built here hung"
((SECONDS - began < 30)) || wrong "one deaf to being stopped was waited out"

printf 'open-work show\tshow\n\nopen-work gone\tgone' > "${work}/unended"
refused unended "runs 'open-work gone', which the open-work built here refuses:"

# One that isn't there, and one that may not be run.
cp "${work}/open-work" "${work}/barred"
chmod -x "${work}/barred"
for program in "${work}/no-such-open-work" "${work}/barred"; do
  run taken "${program}"
  [[ ${ended} == 1 && ${said} == *"Nothing was asked: ${program} couldn't be started"* ]] ||
    wrong "${program}, which can't be started, wasn't said as that"
  [[ ${said} != *"Change the route"* ]] || wrong "${program} not starting was laid on a route"
done

: > "${work}/empty"
refused empty "runs no open-work command, so nothing was asked"

echo "runs-what-open-work-takes says each command open-work refuses or misreads"
