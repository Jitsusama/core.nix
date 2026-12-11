#!/usr/bin/env bash
# Shows the mycelium named second each copy pineapple hands a node,
# those in the file named fourth, after the carrier's words in the
# file named third, by the script named first, and holds that script
# before it is believed. First on stand-ins for the client, asked by
# words of this script's own so the script is seen to hand what its
# file of words holds: one that ends as a copy taken does must pass,
# each copy handed whole as one word after those words, a last line
# with no newline among them, with nothing of the caller's environment
# or input, and in folders made new for each copy; one that ends any
# other way must fail saying which way, one that outlasts its seconds
# and one that heeds no asking to stop among them; one that shuts the
# files its run printed and said into must be shown the next copy all
# the same; and one that isn't
# there, or ends as one that couldn't be started does, at its first
# copy or a later one, must end the script at that line. Then on the
# locked client itself,
# with files made here of a copy it takes and then one it refuses
# before it asks its node: a field no room keeps, a field of another
# shape, a field under `resumed` no room keeps and a record past the
# most bytes a room keeps. Each must fail naming the second line
# alone, as refused, and one refused ahead of one taken the first
# alone. A file of no words and a file of no line must each fail.
# Only then are the copies shown.
# This script's work goes in a temporary folder, removed as it ends.
#
#   holds-what-takes-each-kept-copy.sh TAKES MYCELIUM WORDS COPIES
set -euo pipefail

takes=$1
mycelium=$2
asks=$3
copies=$4
work=$(mktemp -d)
readonly work
trap 'rm -rf "${work}"' EXIT
readonly me=holds-what-takes-each-kept-copy
# The least the locked client takes as a stop's record.
readonly taken='{"id":"n","resumed":null,"sent":1}'
# One a shell would split, or read a backslash out of, handed unquoted.
readonly spaced='{"id":"n","resumed":null,"sent":1,"words":"a  \"b\" \\n *"}'
readonly unasked="mycelium: this machine's node couldn't be asked: no node is here"

# Words no carrier asks with, which the stand-ins are asked by.
printf '%s\n' 'first second -- third' >"$work/asks"

# Stands a stand-in for mycelium at $work/NAME, which does FIRST
# before all else where that is given, so one that is to heed no
# asking to stop does so from its first line, reads its input to the
# end, notes the words it is asked with, a word a line, what its
# environment holds, and each of its home, state and runtime folders
# that isn't a folder holding nothing, leaves a file in each, and
# ends STATUS having printed OUT and said ERR.
stand_in() {
  local at="$work/$1" shell
  shell=$(command -v bash)
  printf '%s' "$2" >"$at.status"
  printf '%s' "$3" >"$at.out"
  printf '%s' "$4" >"$at.err"
  printf '%s\n' "${5:-}" >"$at.first"
  : >"$at.asked"
  : >"$at.stale"
  {
    echo "#!${shell}"
    cat <<'STANDS'
. "$0.first"
cat >/dev/null
printf '%s\n' "$@" >>"$0.asked"
env >"$0.env"
for its in "${HOME:-}" "${XDG_STATE_HOME:-}" "${XDG_RUNTIME_DIR:-}"; do
  if [ ! -d "$its" ] || [ -n "$(ls -A "$its")" ]; then
    echo "${its:-one unnamed}" >>"$0.stale"
  fi
  : >"$its/left" || :
done
cat "$0.out"
cat "$0.err" >&2
exit "$(cat "$0.status")"
STANDS
  } >"$at"
  chmod +x "$at"
}

# Fails unless the script fails on the file FILE shown to CLIENT and
# says SAID of it. WHAT names the trial, and NEXT what its passing
# means. The locked client is asked by the carrier's words and given
# the script's own seconds; any other by this script's words and
# given SECONDS where they are named.
fails() {
  local what=$1 client=$2 file=$3 said=$4 next=$5 by="$work/asks"
  if [ "$client" = "$mycelium" ]; then
    by=$asks
  fi
  if bash "$takes" "$client" "$by" "$file" ${6:+"$6"} >"$work/said" 2>&1; then
    echo "$me: $what was passed as a copy taken. $next The script said:"
    sed 's/^/    /' "$work/said"
    exit 1
  fi
  if ! grep -qF -- "$said" "$work/said"; then
    echo "$me: $what failed without the script saying \"$said\". It said:"
    sed 's/^/    /' "$work/said"
    exit 1
  fi
}

# As `fails`, of the two lines FIRST and SECOND shown to the locked
# client, of which it refuses the one numbered NAMED: that line alone
# must be named, as a record refused. WHAT names the one it refuses.
refuses() {
  local what=$1 first=$2 second=$3 named=$4 other
  other=$((3 - named))
  printf '%s\n%s\n' "$first" "$second" >"$work/planted"
  fails "$what" "$mycelium" "$work/planted" "a record it refuses" \
    "Either the locked mycelium takes what this check holds it to refuse, so a
  copy that gained the like would pass here: plant something it still refuses,
  or this check holds nothing. Or it now looks for its node before it reads a
  copy, so no ending says a copy was read: see the header of the script."
  if ! grep -q "^takes-each-kept-copy: line $named of " "$work/said" \
    || grep -q "^takes-each-kept-copy: line $other of " "$work/said"; then
    echo "$me: of a copy taken and $what, line $named alone should be named."
    echo "  Where line $other is named too, the locked mycelium ends another way"
    echo "  on a copy it takes than the script reads; where line $named isn't, the"
    echo "  script reads one line's ending as another's. It said:"
    sed 's/^/    /' "$work/said"
    exit 1
  fi
}

# The script on stand-ins, each way a client ends.
printf '%s\n' "$taken" >"$work/one"
printf '%s\n%s' "$taken" "$spaced" >"$work/two"
stand_in takes 1 "" "$unasked"
# What the caller's environment holds that a client must not be given.
if ! AGENTS_RUNTIME_DIR="$work/theirs" XDG_RUNTIME_DIR="$work/theirs" \
  XDG_STATE_HOME="$work/theirs" HOME="$work/theirs" THEIRS="$work/theirs" \
  bash "$takes" "$work/takes" "$work/asks" "$work/two" >"$work/said" 2>&1; then
  echo "$me: a client that ends as a copy taken does was failed:"
  sed 's/^/    /' "$work/said"
  exit 1
fi
printf '%s\n' first second -- third "$taken" \
  first second -- third "$spaced" >"$work/words"
if ! cmp -s "$work/words" "$work/takes.asked"; then
  echo "$me: of two copies, the last ending in no newline and holding blanks,"
  echo "  quotes, a backslash and a star, a client that reads its input to the"
  echo "  end should be asked twice by the words in the file named, here first"
  echo "  second -- third, with the copy whole as its last, and was asked, a word"
  echo "  a line:"
  sed 's/^/    /' "$work/takes.asked"
  exit 1
fi
if [ -s "$work/takes.stale" ]; then
  echo "$me: the client should find its home, state and runtime folders each a"
  echo "  folder holding nothing, made new for each copy, which is what leaves it"
  echo "  no node's socket from the copy before. Of two copies, a client that"
  echo "  left a file in each found these otherwise:"
  sed 's/^/    /' "$work/takes.stale"
  exit 1
fi
if grep -q theirs "$work/takes.env" \
  || ! grep -q '^HOME=' "$work/takes.env" \
  || ! grep -q '^XDG_STATE_HOME=' "$work/takes.env" \
  || ! grep -q '^XDG_RUNTIME_DIR=' "$work/takes.env"; then
  echo "$me: the client should be given a home, a state folder and a runtime"
  echo "  folder of the script's own and nothing the caller's environment holds,"
  echo "  which is what leaves it no node to ask wherever this runs. Asked with"
  echo "  each of those set to a folder named theirs, it was given:"
  sed 's/^/    /' "$work/takes.env"
  exit 1
fi
stand_in other 1 "" "mycelium: something else went wrong"
fails "a client that ends 1 saying something else" "$work/other" "$work/one" \
  "it ended 1 without saying" "The script reads any ending 1 as a copy taken."
fails "such a client shown two copies" "$work/other" "$work/two" \
  "takes-each-kept-copy: line 2 of " "The script reads no copy past the first."
stand_in printed 1 "kept" "$unasked"
fails "a client that ends 1 having printed" "$work/printed" "$work/one" \
  "it ended 1 having printed" "The script doesn't read what a client prints."
stand_in kept 0 "kept" ""
fails "a client whose node kept the copy" "$work/kept" "$work/one" \
  "a node answered" "The script takes a node that answers as none."
stand_in odd 2 "" "$unasked"
fails "a client that ends some other way" "$work/odd" "$work/one" \
  "it ended 2, where" "The script reads any ending as a copy taken."
stand_in refused 64 "unasked
" "mycelium: unasked: unknown field"
fails "a client that refuses the copy" "$work/refused" "$work/one" \
  "a record it refuses" "The script doesn't read how a client ends."
stand_in unread 64 "" "error: unrecognized subcommand 'keep'"
fails "a client that reads no act in the words" "$work/unread" "$work/one" \
  "it read no act" "The script tells words unread as a record refused."
stand_in found 69 "unreached
" "mycelium: unreached: no link to room is up"
fails "a client whose node was asked and reached no room" "$work/found" \
  "$work/one" "so a node was most likely" \
  "The script takes a node that answers as none."
stand_in slow 1 "" "$unasked" "sleep 30"
fails "a client that isn't done in its second" "$work/slow" "$work/one" \
  "it wasn't done in the 1 seconds" "The script gives a client no end of time." 1
# It is given 5 seconds, not 1: it heeds no asking to stop only from
# its first line, and one a loaded builder is slower than that to
# start would end as the slow one does, failing this with no fault.
stand_in deaf 1 "" "$unasked" "trap '' TERM; sleep 30"
fails "a client that heeds no asking to stop" "$work/deaf" "$work/one" \
  "it was killed" "The script waits on a client that won't stop." 5
# One that shuts the files its run printed and said into: the next
# copy's run then has nowhere to print unless its files are made new,
# and would be read as the copy before it was, unshown. Run as root,
# which no shut file stops, this holds nothing.
stand_in shuts 1 "" "$unasked" "chmod a-w \"\$HOME/../out\" \"\$HOME/../err\""
if ! bash "$takes" "$work/shuts" "$work/asks" "$work/two" >"$work/said" 2>&1 \
  || ! cmp -s "$work/words" "$work/shuts.asked"; then
  echo "$me: a client that shuts the files its run printed and said into"
  echo "  should be shown the next copy all the same, each copy's files being"
  echo "  made new, and pass. Of two copies it was asked, a word a line:"
  sed 's/^/    /' "$work/shuts.asked"
  echo "  and the script said:"
  sed 's/^/    /' "$work/said"
  exit 1
fi
readonly unshown="from that line on was shown"
fails "a client that isn't there" "$work/absent" "$work/two" \
  "$unshown" "The script takes a client it couldn't start as one."
said_so=$(grep -c "$unshown" "$work/said") || :
if [ "$said_so" != 1 ] || ! grep -q "^takes-each-kept-copy: line 1 of " "$work/said"; then
  echo "$me: a client that isn't there should end the script at its first copy,"
  echo "  said once of line 1, and the script said:"
  sed 's/^/    /' "$work/said"
  exit 1
fi
stand_in unrun 126 "" "timeout: failed to run command"
fails "a client ending 126, as one that can't be run" "$work/unrun" \
  "$work/one" "$unshown" "The script takes a client it couldn't run as one."
stand_in unmade 125 "" "timeout: fork system call failed"
fails "a client ending 125, as one timeout couldn't start" "$work/unmade" \
  "$work/one" "$unshown" "The script takes a client it couldn't start as one."
# One that takes its first copy and can't be started at its second.
stand_in later 1 "" "$unasked" \
  "[ ! -e '$work/later.once' ] || exit 127; : >'$work/later.once'"
fails "a client that can't be started at its second copy" "$work/later" \
  "$work/two" "$unshown" "The script takes a client it couldn't start as one."
if ! grep -q "^takes-each-kept-copy: line 2 of " "$work/said" \
  || grep -q "^takes-each-kept-copy: line 1 of " "$work/said"; then
  echo "$me: a client that takes its first copy and can't be started at its"
  echo "  second should end the script naming line 2 alone, and the script said:"
  sed 's/^/    /' "$work/said"
  exit 1
fi
: >"$work/wordless"
if bash "$takes" "$work/takes" "$work/wordless" "$work/one" >"$work/said" 2>&1 \
  || ! grep -qF "holds no words" "$work/said"; then
  echo "$me: a file of no words should fail as one, and the script said:"
  sed 's/^/    /' "$work/said"
  exit 1
fi

# The script on the locked client, with copies it refuses.
readonly gained='{"heard_at":1,"id":"n","resumed":null,"sent":1}'
refuses "one holding a field no room keeps" "$taken" "$gained" 2
refuses "one holding a field no room keeps, shown first" "$gained" "$taken" 1
refuses "one whose sending is no number" "$taken" \
  '{"id":"n","resumed":null,"sent":"1"}' 2
refuses "one whose reach is no list" "$taken" \
  '{"id":"n","reaches":"everything","resumed":null,"sent":1}' 2
refuses "one resumed with a field no room keeps" "$taken" \
  '{"id":"n","resumed":{"at":1,"by":"x","why":"y"},"sent":1}' 2
long=$(head -c 32768 /dev/zero | tr '\0' w)
refuses "one past the most bytes a room keeps" "$taken" \
  "{\"id\":\"n\",\"resumed\":null,\"sent\":1,\"words\":\"$long\"}" 2
: >"$work/none"
fails "a file of no copies" "$mycelium" "$work/none" "holds no copy" \
  "Nothing was shown."

bash "$takes" "$mycelium" "$asks" "$copies"
