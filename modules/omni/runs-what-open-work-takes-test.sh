#!/usr/bin/env bash
# The test of runs-what-open-work-takes.sh, against a stand-in open-work
# that answers help/1 as the terminal kit does: a table it takes whole
# passes; one holding a command it refuses, reads as another, hangs on
# whether or not it heeds being told to stop, answers without help/1, or
# that names a group or a command kept only to refuse, fails saying
# which, once, and where to change it; a command that reads what it is
# given doesn't swallow the routes after it; a line with no word is
# passed over and a last line with no line break asked; a program that
# can't be started, or no jq on the path, ends the asking, with no route
# blamed; and an empty table fails, since it asked nothing.
#
# The stand-in answers `show` and `eats` as themselves, `eats` once it
# has read all it is given; `shown` as `show`; `quests` and no word at
# all as a group; `left` as a command that never ends 0; `old` with a
# usage line alone, `next` with a record of another kind and `half` with
# one that says no group; sleeps a minute on `wait`, and on `stuck` deaf
# to being stopped; and refuses the rest as the kit does, ending 64.
#
#   runs-what-open-work-takes-test.sh RUNS-WHAT-OPEN-WORK-TAKES
set -euo pipefail

script=$1
work=$(mktemp -d)
trap 'rm -rf "${work}"' EXIT
sleep=$(command -v sleep)

cat > "${work}/open-work" << EOF
#!${BASH}
# help/1 for the command named \$1, a group where \$2 is true, ending
# with the code \$3 or 64, or with 0 too where \$3 isn't given.
help() {
  printf '{"schema":"help/1","name":"%s","group":%s,"exits":[{"code":%s},{"code":64}]}\n' \\
    "\$1" "\${2:-false}" "\${3:-0}"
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
  left) help 'open-work left' false 69 ;;
  half) echo '{"schema":"help/1","name":"open-work half","exits":[{"code":0}]}' ;;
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
# stand-in, waiting the seconds in $3 for each answer, or as long as the
# script itself does, keeping what it said and how it ended.
run() {
  ended=0
  said=$("${BASH}" "${script}" "${2:-${work}/open-work}" "${work}/$1" ${3:+"$3"} 2>&1) ||
    ended=$?
}

# Ends the test, saying what was wrong, how the script ended and what it
# had said.
wrong() {
  echo "FAIL: $1: it ended ${ended}, saying: ${said}" >&2
  exit 1
}

# Fails unless the table named $1 ended 1, saying the words in $2, one
# fault and no more, and where to change the route. Each answer is
# waited for the seconds in $3, where given.
refused() {
  run "$1" "" "${3:-}"
  [[ ${ended} == 1 ]] || wrong "the $1 table didn't end 1"
  [[ ${said} == *"$2"* ]] || wrong "the $1 table wasn't said so"
  faults=${said//"omni's table runs"/}
  ((${#said} - ${#faults} == 17)) || wrong "the $1 table's one fault wasn't said once"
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

printf 'open-work left\tleft\n' > "${work}/left"
refused left "runs 'open-work left', which the open-work built here keeps only to refuse"

printf 'open-work half\thalf\n' > "${work}/half"
refused half "runs 'open-work half', whose help the open-work built here doesn't say as help/1"
printf 'open-work old\told\n' > "${work}/unsaid"
refused unsaid "runs 'open-work old', whose help the open-work built here doesn't say as help/1"
printf 'open-work next\tnext\n' > "${work}/later"
refused later "runs 'open-work next', whose help the open-work built here doesn't say as help/1"

printf 'open-work wait\twait\n' > "${work}/hung"
refused hung "runs 'open-work wait', on whose help the open-work built here hung" 1
# One deaf to being stopped is killed, long before it would end itself.
printf 'open-work stuck\tstuck\n' > "${work}/deaf"
began=${SECONDS}
refused deaf "runs 'open-work stuck', on whose help the open-work built here hung" 1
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

# No jq to read a help with: a folder that holds no program is the path.
mkdir "${work}/nothing"
ended=0
said=$(PATH=${work}/nothing "${BASH}" "${script}" "${work}/open-work" "${work}/taken" 2>&1) ||
  ended=$?
[[ ${ended} == 1 && ${said} == *"Nothing was asked: jq, "* ]] ||
  wrong "a path with no jq wasn't said as that"
[[ ${said} != *"Change the route"* ]] || wrong "a path with no jq was laid on a route"

: > "${work}/empty"
refused empty "runs no open-work command, so nothing was asked"
# And one of blank lines alone, which name no command either.
printf '\n\n' > "${work}/blank"
refused blank "runs no open-work command, so nothing was asked"

echo "runs-what-open-work-takes says each command open-work refuses or misreads"
