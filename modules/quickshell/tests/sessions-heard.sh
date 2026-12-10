#!/usr/bin/env bash
# Reads what the shell said running tests/sessions.qml, given as $1, since no case in Qt's
# engine reads console lines: one begun held with no window says whose word that was, its
# hand-over's or the boot's, once each, where the spawn alone read the same for both; one
# handed over again with no word of a window while the walk has it queued to open none is
# said to open none, as the walk has it, and no other is said left by the walk, queued or
# begun; and one handed over to open no window that's parked here is said woken as it is,
# its window with it; and a want's bell is said held once, while his desktop marks him away,
# and rung twice, before that and after; and a portal's file that says something and isn't
# believed is said once for each reason as it changes, its line's own words never repeated.
# Every count that's off is said before the log, and
# a log that can't be read fails as that, not as an empty count.
set -euo pipefail
said=$1
off=0

# $1 names what's counted, $2 is how often it's wanted, and $3 is the line as written, or
# the part of it every such line holds. grep's
# own 1 says none matched, its count said all the same; anything past it says the log
# wasn't read.
heard() {
  local times unread=0
  times=$(grep -a -c -F -- "$3" "$said") || unread=$?
  if [ "$unread" -gt 1 ]; then
    echo "what the shell said can't be read, counting $1: $said"
    exit 1
  fi
  if [ "$times" != "$2" ]; then
    echo "$1 is said $times times, wanted $2: $3"
    off=1
  fi
}

heard "one begun held by its hand-over's word" 1 \
  "sessions: reopening s-windowless without a window, since it was handed over to open none"
heard "one begun held as the boot kept no window for it" 1 \
  "sessions: reopening s-unkept without a window, since the boot kept none for it"
left="sessions: s-unkept would have opened a window, but it's queued to reopen with none "
heard "one handed over again while queued to open none" 1 "${left}already, so it opens none"
heard "one a walk has queued another way, the one above and no other" 1 \
  ", but it's queued to reopen "
heard "one a walk began another way" 0 ", but this walk began it "
woken="sessions: s-DOZER4 was handed over to open no window, but it's parked here, so it's "
heard "one parked here handed over to open none" 1 "${woken}woken as it is, its window with it"
heard "a hand-over's word to open none left, for the one above and no other" 1 \
  "was handed over to open no window, but"
heard "the want bell held each time his desktop marks him away" 2 \
  "sessions: held the want bell for LIVE01 (a want), since his desktop marks him away"
# Three as first heard and as he's marked here again, and four where the
# window with the keys shows another cell, no running portal's, or none.
heard "the want bell rung, as first heard, marked here again and not looked at" 7 \
  "sessions: rang the want bell for LIVE01 (a want)"
heard "the want bell rung for a call held until he's back, him marked here, its kind said" 2 \
  "sessions: rang the want bell for LIVE01 (approval)"
unbelieved="sessions: the portal's file FARAWY isn't believed, "
heard "a portal's line that is no line, once for the rows of it that follow each other" 1 \
  "${unbelieved}its line being no cell, a space, a pid and its end, so its window shows no cell"
heard "a portal's line whose pid runs nothing" 1 \
  "${unbelieved}pid 99999999 running no program, so"
heard "a portal's line whose pid runs under a name that only holds the portal's" 1 \
  "running portal-wrapped, no portal, so its window shows no cell"
heard "a portal's line whose cell is no address" 1 "${unbelieved}its cell being no address, so"
heard "a portal's line the bell asked of, whose pid runs no portal, said as any is" 1 \
  "sessions: the portal's file kitty-900 isn't believed, pid 1 running bash, no portal, so"
# Five of the far one's rows and one of the bell's.
heard "a portal's file not believed, once for each reason as it changes and no more" 6 \
  "sessions: the portal's file "

if [ "$off" != 0 ]; then
  echo "what the shell said:"
  grep -a 'sessions:' "$said" || true
  exit 1
fi
