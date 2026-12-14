# shellcheck shell=bash
# Runs the Quickshell test in ./shell.qml, tests/marked-away.qml, and
# reads what it left in its log of each press on the Marked Away row,
# which is all the journal tells of one: a line for each press the door
# answered, with what it exited with and its own line, in the order the
# cases press, a fault said as one with every line it left on stderr
# and then on stdout, or that it left none, and that a signal ended it
# where one did,
# one for the press whose program couldn't be started, one
# for the press whose door ended after its mark had come off, one for
# the press whose door ended after its mark was said again, and none
# for the press made while one was being asked or for those a walk from
# outside made; and, in words of their own, a line for each time his
# keys asked the door with no press, whatever it became: taken,
# refused, ended by a signal, asked wrongly, asked bare, the door
# gone, a machine that keeps no mark, each beside the presses made
# between them, in the order the cases make them. The list below gives
# them whole and this comment counts none: counted here, it was eleven
# lines short after one change and eight after the next (two councils,
# 2026-12-14). One line more is for the coming back whose keys were
# held back while the node was unheard, and one for each tally dropped
# for a clock read behind that his keys could still have counted by.
# Each case that sets the clock back says its name to the log, read
# here above the line it left, or above none where none is owed. The
# test's own cases read what the row and its drawer say; a press whose
# door refused changes nothing else, so only its line tells afterwards
# why the mark still stood.
#
# It then runs ./unsaid.qml, tests/marked-away-unsaid.qml, whose marks
# are its own, and reads the lines that say why a mark's day couldn't be
# said, each time written as WHEN: one for each of its two marks with no
# time, a mark coming off between them, none more where the second goes
# and is back inside one event, none for a mark whose day can be
# said or for no mark at all, and one for the mark that arrives in parts
# inside one event, of the time ahead of the clock it ends with and not
# of the moment it stood with none. Each line is read after the step
# that left it, which the test names by its number as it takes one up:
# a line too many once failed with no step named (a council,
# 2026-12-13). The same lines the press's cases
# leave in the first run are read by nothing: those marks are there for
# the door, and which of them the journal hears of moves with how the
# cases are grouped into events (a council, 2026-12-12).
#
# Then ./clocked.qml, tests/marked-away-clock.qml, whose cases say all
# they hold themselves; and ./unsaid.qml once more over BARE, a
# vocabulary with the mark's own words taken out, put where the shell
# reads its words, with MARKED_AWAY_WORDS naming that stage.
#
# Each test is ended by a bound of sixty seconds, and one ended so once
# failed with no word of its own (a council, 2026-12-13): that it was
# the bound is said after the log, where a failed build's last lines
# show it, with the last thing the test said it waited on, which each
# test that waits says as it takes a wait up, or that it said none, as
# the clock's test never does. A test that ended by neither a case of
# its own nor the bound, as one a signal ended or that couldn't start,
# is said with its file and its exit, and one that outlives the bound's
# ask to end is killed ten seconds on and said so. What is said of each
# end is held first, whole and in its order, over a log stood in and a
# program stood in for Quickshell, since no run that passes reaches it
# (two later councils, that day: the log's own lines were held by
# nothing, so a test could fail with none shown); that timeout ends a
# test at the bound with 124 is read, not run. Where a list of lines
# differs, the log is said first, then what differed, then what was
# meant, so a failed build's last lines hold the finding.
#
# Usage: marked-away-said.sh QS BARE, QS being Quickshell's own program
# and BARE the vocabulary's file.
set -euo pipefail

qs=$1
bare=$2

bound=60
waiting='marked-away[a-z-]*: waiting on the piece[^[:cntrl:]]*'

# Leaves in ./waited the last wait the log in ./heard names, nothing
# where it names none.
waited() {
  grep -a -o -E "$waiting" heard > waits || true
  tail -n 1 waits > waited
}

# What is said of a test's end (its exit, then its file), its log in
# ./heard: nothing where it ended well, and otherwise the log, and after
# it, where the bound ended it, that it did and the last wait the log
# names; the same where it was killed, which is how a test that outlived
# the bound's ask to end is ended, and how anything else's kill ends
# one: said as ended "not at its bound" with no wait named, the very
# end the kill was added for was told wrongly (a council, 2026-12-13).
# Where neither a case nor the bound ended it, its exit. A case that
# didn't hold says its own line in the log, so an exit of 1 is said as
# one with its file, and as one that said nothing where the log is
# empty: taken on trust, a 1 over an empty log said nothing at all.
ended() {
  local last
  if [ "$1" -eq 0 ]; then
    return 0
  fi
  cat heard
  if [ "$1" -eq 124 ]; then
    waited
    last=$(cat waited)
    echo "FAIL $2 was stopped at its bound of $bound seconds; the last it said it waited" \
      "on: ${last:-nothing, it said no wait}" >&2
  elif [ "$1" -eq 137 ]; then
    waited
    last=$(cat waited)
    echo "FAIL $2 was killed, ten seconds past its bound of $bound seconds where it didn't end" \
      "as the bound asked, or by something else; the last it said it waited on:" \
      "${last:-nothing, it said no wait}" >&2
  elif [ "$1" -eq 1 ] && [ -s heard ]; then
    echo "FAIL $2 ended 1, as a case that didn't hold does: its line is in the log above" >&2
  elif [ "$1" -eq 1 ]; then
    echo "FAIL $2 ended 1 and said nothing: a case that didn't hold says its own line, and" \
      "none is here" >&2
  else
    echo "FAIL $2 ended $1, by no case of its own and not at its bound: a signal ended it" \
      "or it couldn't run" >&2
  fi
}

# Runs the test in the file named, its log kept in ./heard. A test
# that doesn't end as the bound asks is killed ten seconds on, which
# timeout says as 137.
ran() {
  local code=0
  timeout -k 10 "$bound" "$qs" -p "$1" > heard 2>&1 || code=$?
  ended "$code" "$1"
  if [ "$code" -ne 0 ]; then
    exit 1
  fi
}

# What is said after a list of lines differed (the lines that differ in
# ./differs, then what was meant): the log first, so the finding is the
# last a failed build shows.
differed() {
  cat heard
  cat differs
  echo "FAIL $*" >&2
  exit 1
}

# Each end, said over a log stood in; and one run through `ran` itself,
# over this shell stood in for Quickshell, which runs the file named
# after -p as Quickshell runs a shell's: the wire from a test's exit to
# what is said of it was run by no case. The file stood in says a line
# on each stream: a log kept from one alone would lose what a test says
# on the other, and nothing held that it keeps both.
# `differed` is run once too, since it alone shows what differed and no
# run that passes reaches it. Whatever ends the script inside the block
# would end it with all it said kept in ./ends.said and nothing shown,
# so it is shown as the script ends there (a later council, that day).
printf '%s\n' 'marked-away: waiting on the piece for a door' 'launcher: a line between' \
  'marked-away-unsaid: waiting on the piece for step 3: a stood-in step' 'a last line' > heard
exec 3>&2
trap 'cat ends.said >&3' EXIT
{
  echo '== the bound'
  ended 124 stood.qml
  echo '== killed'
  ended 137 killed.qml
  echo '== a case'
  ended 1 failed.qml
  echo '== neither'
  ended 139 died.qml
  echo '== passed'
  ended 0 passed.qml
  echo '== differed'
  printf '%s\n' '< a line said' '> a line meant' > differs
  set +e
  (
    differed a finding stood in
  )
  code=$?
  set -e
  echo "== differed ended $code"
  # The killed one comes first over this log: the last wait read before
  # it named one, so an end that read no wait of its own would say that
  # one here. After the bound's it passed with the wait left unread.
  echo 'no wait is named here' > heard
  echo '== killed, no wait named'
  ended 137 mute.qml
  echo '== the bound, no wait named'
  ended 124 still.qml
  : > heard
  echo '== a case, no log'
  ended 1 silent.qml
  printf '%s\n' 'echo "a line it said"' 'echo "a line its other stream bore" >&2' \
    'exit 3' > stood.sh
  echo '== through ran'
  set +e
  (
    qs=$BASH
    ran stood.sh
  )
  code=$?
  set -e
  echo "== ran ended $code"
} > ends.said 2>&1
trap - EXIT
log="marked-away: waiting on the piece for a door
launcher: a line between
marked-away-unsaid: waiting on the piece for step 3: a stood-in step
a last line"
if ! diff ends.said - > differs << LINES; then
== the bound
$log
FAIL stood.qml was stopped at its bound of 60 seconds; the last it said it waited on: \
marked-away-unsaid: waiting on the piece for step 3: a stood-in step
== killed
$log
FAIL killed.qml was killed, ten seconds past its bound of 60 seconds where it didn't end \
as the bound asked, or by something else; the last it said it waited on: \
marked-away-unsaid: waiting on the piece for step 3: a stood-in step
== a case
$log
FAIL failed.qml ended 1, as a case that didn't hold does: its line is in the log above
== neither
$log
FAIL died.qml ended 139, by no case of its own and not at its bound: a signal ended it \
or it couldn't run
== passed
== differed
$log
< a line said
> a line meant
FAIL a finding stood in
== differed ended 1
== killed, no wait named
no wait is named here
FAIL mute.qml was killed, ten seconds past its bound of 60 seconds where it didn't end \
as the bound asked, or by something else; the last it said it waited on: \
nothing, it said no wait
== the bound, no wait named
no wait is named here
FAIL still.qml was stopped at its bound of 60 seconds; the last it said it waited on: \
nothing, it said no wait
== a case, no log
FAIL silent.qml ended 1 and said nothing: a case that didn't hold says its own line, and \
none is here
== through ran
a line it said
a line its other stream bore
FAIL stood.sh ended 3, by no case of its own and not at its bound: a signal ended it \
or it couldn't run
== ran ended 1
LINES
  : > heard
  differed "said of tests' ends the lines above marked <, meant those marked >: the log" \
    "whole and then its line for a test the bound ended or that was killed, the last wait" \
    "its log names or that it names none; for a case that didn't hold, that it ended so," \
    "or that it said nothing; the log and its exit for one neither ended; nothing for" \
    "one that passed; what differed after the log; and the same through a run"
fi

ran shell.qml

# The press's test names each wait as it takes one up, which the bound's
# line is read from: its last is the last ask his keys make.
waited
last=$(cat waited)
meant="marked-away: waiting on the piece for his keys' door to say the machine keeps no mark"
if [ "$last" != "$meant" ]; then
  cat heard
  echo "FAIL the press's test last said it waited on \"$last\", meant \"$meant\"" >&2
  exit 1
fi

# grep exits 1 where it finds none, which is an answer here.
press="launcher: (said back at the desk|the press to say he's back ended"
press="$press|said back by keys in use|saying he's back by his keys ended"
press="$press|his keys say he's back, but|the clock reads? behind)"
lay="marked-away: a clock read behind,"
grep -a -o -E "(${press}|${lay})[^[:cntrl:]]*" heard > said || true
end="launcher: the press to say he's back ended"
keys="launcher: saying he's back by his keys ended"
# What the stood-in door's line ends with where it was told a mark's
# time: his keys' asks all bear it, and no press does.
told=", asked --marked 1797139536000"
# What is written, once for a coming back, where his keys were held back
# while the node that says the mark was unheard: two keys came so.
held="launcher: his keys say he's back, but this machine's node hasn't answered, so the door"
held="$held isn't asked over a mark that may have been said again: Say You're Back takes it off"
# What is written beside the exit of an ask of his keys that say-back
# made bare, the door taking no mark's time.
barely="(the door takes no mark's time, so it was asked as a press asks)"
# What is written where the minutes his keys were heard in are dropped
# for a clock read behind: once for a drop, again only after five
# minutes heard anew or under a mark said again, and only for minutes
# his keys could still have counted by, those of the coming back that
# stands, after the mark, where the door may yet be asked. A drop his
# keys come to wait on afterwards is told then, as one from before
# (\$late): an ask in flight that failed, or a door found since, and
# never once its minutes are heard anew. Each lay that sets the
# clock back is named above what it left (\$lay, then the name the
# test said), a line or none. A lay that only starts before the time
# the one before it last read is of another coming back, and leaves
# none either.
behind="launcher: the clock reads behind where it was last read, so the minutes his keys"
behind="$behind were heard in count for nothing and are asked for anew, the longer the"
behind="$behind further it was set back: Say You're Back takes the mark off"
late="launcher: the clock read behind where it was last read, some time before this line,"
late="$late so the minutes his keys were heard in count for nothing and are asked for anew,"
late="$late the longer the further it was set back: Say You're Back takes the mark off"
if ! diff said - > differs << LINES; then
$end 20: nothing was marked: nobody is there
launcher: said back at the desk: marked here at 2026-12-12T21:00:00.000Z
launcher: said back at the desk: marked here at 2026-12-12T22:00:00.000Z
$end 2 by a fault: pi-here: back takes nothing after it; stdout: on the other stream
$end -1 by a fault: couldn't be started
$end 20: the mark was made again
$end 1: nothing was marked: an older door
$end 1 by a fault: file:///stood/pi-here.ts:3 | SyntaxError: stood in | Node.js v22; \
stdout: pi-here: on the other stream
$end 69: this machine's pi has no door for a press yet: tell a session
$end 69: this machine's pi has no door for a press yet: tell a session
$end -1 by a fault: a signal ended it; it left nothing on stderr or stdout
$lay with no mark standing
$lay found by a tick
$behind
$lay found by a key
$behind
$lay a first time in a coming back
$behind
$lay again after five minutes heard anew
$behind
$lay and again with one minute heard
$lay told before the door went
$behind
$lay again while no door was found
$lay and that door then found
$late
$lay told a minute before the door went
$behind
$lay again with the door gone
$lay and withheld once that door is found
$lay keys in use from before the mark
$lay a machine that keeps no mark
$lay then on a machine that keeps one
$late
$lay a start that found no line kept, five minutes after the mark
$lay a start that found no line kept, ten minutes after the mark
$behind
$lay no door found
$lay then the door found
$late
$lay no door found, then five minutes heard anew before it was
$lay with the mark off and its time left standing
$lay then the mark said again at that time
$late
$lay under one mark
$behind
$lay then under a mark said again
$behind
launcher: said back by keys in use ten minutes: marked here at 2026-12-13T19:29:00.000Z$told
$lay after the door said him back
$keys 20: nothing was marked: nobody is there$told
$lay a coming back the door refused
$lay the coming back after one the door refused
$behind
$keys 20: nothing was marked: nobody is there$told
$end -1 by a fault: a signal ended it; it left nothing on stderr or stdout
launcher: said back by keys in use ten minutes: marked here at 2026-12-13T22:59:00.000Z$told
$held
$keys -1 by a fault: a signal ended it; it left nothing on stderr or stdout
$keys -1 by a fault: a signal ended it; it left nothing on stderr or stdout
$keys 20: nothing was marked: nobody is there$told
$keys -1 by a fault: a signal ended it; it left nothing on stderr or stdout
$keys -1 by a fault: a signal ended it; it left nothing on stderr or stdout
$keys 20: nothing was marked: nobody is there$told
$keys -1 by a fault: a signal ended it; it left nothing on stderr or stdout
$end -1 by a fault: a signal ended it; it left nothing on stderr or stdout
$end 2 by a fault: pi-here: back takes nothing after it; stdout: on the other stream
$end 69: this machine's pi has no door for a press yet: tell a session
$keys -1 by a fault: a signal ended it; it left nothing on stderr or stdout
$end 20: nothing was marked: asked between
$lay under a press the door then refused
$end 20: nothing was marked: asked before his keys
$keys 20: nothing was marked: asked before his keys$told
$end -1 by a fault: a signal ended it; it left nothing on stderr or stdout
$end 2 by a fault: pi-here: back takes nothing after it; stdout: on the other stream
$end 69: this machine's pi has no door for a press yet: tell a session
$keys 20: nothing was marked: asked after presses that were no answer$told
$end 20: nothing was marked: asked across two
$keys 20: nothing was marked: asked across two$told
$lay while his keys' ask was in flight
$keys -1 by a fault: a signal ended it; it left nothing on stderr or stdout
$late
$keys -1 by a fault: a signal ended it; it left nothing on stderr or stdout
$lay a coming back left to ask again
$behind
$keys 20: nothing was marked: asked after a set back$told
$keys -1 by a fault: a signal ended it; it left nothing on stderr or stdout
$keys -1 by a fault: a signal ended it; it left nothing on stderr or stdout
$keys -1 by a fault: a signal ended it; it left nothing on stderr or stdout
$keys 20: nothing was marked: nobody is there$told
$keys 23: nothing was marked: nobody is at the keys$told
$keys 22: nothing was marked: a mark said since stands$told
$keys 2 by a fault: pi-here: that time is none this door knows$told; stdout: on the other stream
launcher: said back by keys in use ten minutes $barely: marked here at 2026-12-14T04:29:00.000Z
$keys 69: this machine's pi has no door for a press yet: tell a session
launcher: said back by keys in use ten minutes: marked here at 2026-12-14T03:50:00.000Z$told
$end 20: nothing was marked: asked by a press
$end 21: this is a cloud machine: press it there
$keys 21: this is a cloud machine: press it there$told
LINES
  differed "said the press's and his keys' lines above marked <, meant those marked >," \
    "in that order"
fi

# A press that comes with no launcher to say whose Return it was is a
# fault of the shell's wiring, which nothing on the screen would tell: the
# cases make two, and each is written.
unowned="launcher: Say You're Back came with no launcher to say whose Return it was"
grep -a -c -F "$unowned" heard > unowned.count || true
read -r unowned_said < unowned.count
if [ "$unowned_said" != 2 ]; then
  cat heard
  echo "FAIL said $unowned_said lines of a press with no launcher behind it, meant 2" >&2
  exit 1
fi

ran unsaid.qml
undated="launcher: Marked Away can't say since when:"
stamp='[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9:.]+Z'
step="marked-away-unsaid: waiting on the piece for step"
grep -a -o -E "${undated}[^[:cntrl:]]*|${step} [0-9]+" heard > unsaid || true
sed -E "s/${stamp}/WHEN/" unsaid > unsaid.plain
if ! diff unsaid.plain - > differs << LINES; then
$step 1
$undated the mark bears no time the shell takes: none, no number, or one from before 2020
$step 2
$step 3
$undated the mark bears no time the shell takes: none, no number, or one from before 2020
$step 4
$step 5
$step 6
$undated the mark's time, WHEN, is more than a minute ahead of this clock's
$step 7
LINES
  differed "said of marks with no day the lines above marked <, meant those marked >," \
    "each after the step that left it"
fi

ran clocked.qml

cp -f "$bare" launcher/words.json
export MARKED_AWAY_WORDS=bare
ran unsaid.qml
