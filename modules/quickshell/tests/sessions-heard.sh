#!/usr/bin/env bash
# Reads what the shell said running tests/sessions.qml, given as $1, since no case in Qt's
# engine reads console lines: one begun held with no window says whose word that was, its
# hand-over's or the boot's, once each, where the spawn alone read the same for both; one
# handed over again with no word of a window while the walk has it queued to open none is
# said to open none, as the walk has it, and no other is said left by the walk, queued or
# begun; and one handed over to open no window that's parked here is said woken as it is,
# its window with it; and a want's bell is said held each time his desktop marks him away,
# held by other words each time his keys alone have been an hour still with his mark saying
# here, the two counted apart and in sum, and rung each time neither holds, ten still
# minutes among them; and an answer he didn't wait for is said sounded and held by words of
# its own, under either away; and a portal's
# file that says something and isn't
# believed is said once for each kind of reason until it is read believed or empty, by its
# own name, eight lines a file at most, its line's own words never repeated; and a window
# opened as a portal's, unread for want of the sessions terminal's pid, is said so once;
# and each sound that sounded, and none that was held, says under its own line which window
# had the keys and what its portal's file gave, with why where its line wasn't believed, a
# window that isn't kitty's by its app id named by it and said to hold no portal's file,
# and one rung while a layer of the shell's held his keys naming that layer and the window
# beneath in its place; and each sound of a want that came behind the lock, held or not,
# says under its own line that the lock had his screen, and over which window;
# and a want that keeps its place while its machine's link is made again is said once as
# it begins to and once as it no longer does; and a thing asked beside a first that rides
# so is said once as it begins to and once, after, as it no longer does.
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

# $1 names what's held: the first line holding $2 is said before the first holding $3.
before() {
  local first later
  first=$(grep -a -n -m 1 -F -- "$2" "$said" | cut -d: -f1) || true
  later=$(grep -a -n -m 1 -F -- "$3" "$said" | cut -d: -f1) || true
  if [ -z "$first" ] || [ -z "$later" ] || [ "$first" -ge "$later" ]; then
    echo "$1: the one is at line ${first:-none}, the other at line ${later:-none}"
    off=1
  fi
}

kept="sessions: kept in what waits on Joel, its machine's link being made again: "
# Four times each: from its mark, from its node's sight of the machine gone once that came
# back, from that sight where the shell heard it in reach until its node stopped, and from
# its mark again where its ask then stands as a row of its record, its machine still out.
heard "a want kept in what waits on him as its machine's link is made again" 4 "${kept}OUTRCH"
heard "a want kept so, that one and no other" 4 "${kept}"
heard "the same kept so no longer, once each minute was over" 4 \
  "sessions: kept so no longer, in reach again or its minute over: OUTRCH"
beside="sessions: what it asks beside its first rides "
# Twice each: from its mark, and from its node's sight of the machine gone where the shell
# knew it in reach until its node stopped.
heard "a thing asked beside a first riding as its machine's link is made again" 2 \
  "${beside}its machine's link being made again: OUTSHW"
heard "that thing riding no longer, once its minute was over" 2 "${beside}no longer: OUTSHW"
heard "a thing beside a first riding or no longer, those four and no other" 4 "${beside}"
before "a thing beside a first is said riding before it is said to ride no longer" \
  "${beside}its machine's link" "${beside}no longer"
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
# Twice with his keys in use, and once with them an hour still too, where
# the mark's words are the ones said. The session's presence says no want
# through these, as one a pace behind the daemon's record does, so each
# line's kind is the record's, a question.
heard "the want bell held each time his desktop marks him away" 3 \
  "sessions: held the want bell for LIVE01 (question), since his desktop marks him away"
# Once as it was first heard, his keys an hour still from this run's
# start, and once with his mark saying here and his keys still again.
heard "the want bell held each time his keys alone are an hour still" 2 \
  "sessions: held the want bell for LIVE01 (question), since his desktop's keys have been still"
# Twice, marked here with his keys not still: once locked as the bell
# came due, and once locked while the calls program was asked. And four
# for an ask that came behind the lock, over its own window, over a
# portal whose file says its cell, over one that says none and over no
# window, where the first two were said shown and held no sound.
heard "the want bell held while his screen is locked" 6 \
  "sessions: held the want bell for LIVE01 (question), since his screen is locked"
# Once more for an ask for his yes that came while his screen was locked,
# which a start of its session then says again, unlocked, for nothing.
# And once for an ask back after an answer of his its session turned
# back, which came while his screen was locked, and once for one back
# after an answer of his the agents daemon let go, which did too.
# And once for one of a want that never went by the bell, whose sum
# did under another, which came while his screen was locked.
# And a panel that then loses its choices as the session takes it back.
heard "the want bell held for an ask for his yes while his screen is locked" 5 \
  "sessions: held the want bell for LIVE01 (approval), since his screen is locked"
heard "a sound held by the lock, the eleven above and no other" 11 \
  ", since his screen is locked"
# Once, free to ring otherwise, where the calls program said a call is on.
heard "the want bell held while a call is on" 1 \
  "sessions: held the want bell for LIVE01 (question), since a call is on"
heard "a sound held by a call, the one above and no other" 1 ", since a call is on"
# A calls program that didn't say is said with why, once each, and the
# bell rings behind each line: one that ended with status 69, one that couldn't be
# run, and one that gave no answer by the second look of its patience.
untold="sessions: the calls program didn't say whether a call is on, since "
heard "a calls program that couldn't tell" 1 \
  "${untold}it ended with status 69, so a sound is made as with none on"
heard "a calls program that couldn't be run" 1 \
  "${untold}it couldn't be run, so a sound is made as with none on"
heard "a calls program that never answered" 1 \
  "${untold}it gave no answer in time, so a sound is made as with none on"
heard "a calls program that didn't say, the three above and no other" 3 "${untold}"
# Four with his keys in use or under an hour still and as he's marked
# here again, four where the calls program said no call, couldn't tell,
# couldn't be run or never answered, and six where the window with the
# keys shows another cell, in his terminal or in a portal the launcher
# opened, no running portal's, or none, a browser's among them. Then three for
# a want marked no answer, which rings as any does, and for an answer
# whose presence speaks of another moment than the want that rang.
# And ten while a layer of the shell's held his keys: the launcher over
# its own window, over a portal whose file says its cell, over one that
# says none and over no window, the talk line, polkit's question, the
# askpass's and the region picker each over its own window, and the
# talk line and the launcher with the other taken beside it.
heard "the want bell rung: fourteen by keys, mark, calls and window, ten under a layer, three" \
  27 "sessions: rang the want bell for LIVE01 (question)"
# The record that rings says a kind for LIVE01 throughout, so no line of
# its bell says none, whatever its presence said as it rang (18 of 443
# ring lines on his desktop from 4 to 12 December said none).
heard "a bell's line saying no kind for a want whose record says one" 0 \
  "the want bell for LIVE01 (a want)"
# Two for a call held until he's back, one for an ask for his yes
# that says an answer's mark, which only a question is believed on, and
# one for a look its session laid while its question stood, rung for by
# itself and named by its own kind. Then four of a pile of asks under
# one want: the first heard, one raised after it, one that says no count
# of its raising, and the same call asked anew under a later raising.
# And two raised over a want that began before the shell did, the ask
# beneath one of them served as put off. Then three more: one beneath
# an ask that was only heard and went, one raised over an old ask that
# offers no answers, and one raised over an old ask its record led
# with, put off. And one new ask more, which is then put off and named
# anew for nothing, and one that stands while three hundred come and go
# and rings no second time. And two about a start of its session's
# harness: a new ask, which that start then says again for nothing, and
# one worded the same that the same start raises after it, and one of a
# want that never went by the bell, though its sum did under another.
# One that he then answers from the launcher, and one whose record
# leaves and is back, in its own window the second time.
# And one more that rings before its session parks.
# And six about an answer of his its session turned back: an ask that
# rings as any new one does, that ask once more as its answer is turned
# back, one that comes after the word of its answer, one raised anew
# that rings by itself before that word, and one that rings as new and
# again as it is back at the count it had.
# And fourteen about an answer of his the agents daemon let go: eight
# asks that ring as any new one does; four of them once more as his
# answer to each is let go, one of those of no kind, one the daemon
# says its session turned back and one he answered with no visit here;
# one a shell finds let go as it begins; and one as its session's own
# word turns his answer back before the daemon says so.
# And one more of a want that never went by the bell, whose sum did
# under one held behind the lock.
# And the one, raised since the shell began, that For You is told he
# has had. And one for a second answer of his to one ask, let go in
# its turn. And one for a second answer of his to one ask that its
# session turned back in its turn. And one he then saves for later and
# brings back, which rings no second time, as one the daemon alone held
# saved rings none when he brings it back.
# And a panel and a bare approval a millisecond after its start.
# And six while the launcher held his keys over its own window: a new
# ask, one raised after it as its record is back, an answer of his its
# session turned back, an ask that rings and once more as his answer to
# it is let go, and one whose record then leaves and is back.
heard "the want bell rung for two calls held, a yes marked an answer, a look and 50 more" 54 \
  "sessions: rang the want bell for LIVE01 (approval)"
# Each ask he brings back is said to leave Later by his bringing it, the
# address and the time its session's record handed quoted whole.
heard "an ask he brought back said to leave Later by his bringing it back" 2 \
  "left Later, brought back by him; asks standing in Later: "
heard "no ask said saved at a time its record never said" 0 \
  'saved for later at "1970-'
# Each ask he clears is said cleared by him, its session's address and
# the time its record handed quoted: two of LIVE01's, the second undone
# by his u, and four more of its, each taken back by its own name
# (aClearIsTakenBackByItsName). The first's session is told, said
# once though it was looked
# for twice, and one of a session listed no more is said owed still,
# once too. The first is said back as its session asks something new,
# and the one Agents' row held is said carried into Later as saved.
heard "an ask he cleared said cleared by him" 6 '" cleared by him'
heard "a clear said told to its session, awake and in reach" 1 \
  '" cleared: its session is told'
heard "a clear of a session listed no more said owed until it is" 1 \
  'an ask of "GONE99" raised at "" cleared: its session is listed no more, so it is told'
heard "a clear of a session whose machine is out of reach said owed until it is back" 1 \
  '" cleared: its machine is out of reach, so it is told once it is back'
heard "a clear his u took back said undone" 5 '" cleared no longer, undone'
heard "an ask he cleared said back, asking something new" 1 \
  'launcher: an ask of "LIVE01" cleared at "'
heard "the ask Agents' row held said carried into Later as saved" 1 \
  "launcher: 1 ask taken out earlier by dd on Agents' row is carried into Later as saved"
heard "the want bell held for an ask for his yes marked an answer, him marked away" 1 \
  "sessions: held the want bell for LIVE01 (approval), since his desktop marks him away"
heard "the want bell held for a call held for him, his keys an hour still" 1 \
  "sessions: held the want bell for LIVE01 (approval), since his desktop's keys have been still"
# An answer he didn't wait for is said by its own words, sounded and held,
# so the two sounds are counted apart; a want marked no answer rings
# (counted with the question's rings above).
heard "an answer he didn't wait for sounded in the bell's place, him marked here" 1 \
  "sessions: sounded an answer for LIVE01, in the want bell's place"
heard "the answer's sound held while his desktop marks him away" 1 \
  "sessions: held the answer's sound for LIVE01, since his desktop marks him away"
heard "the answer's sound held while his keys alone are an hour still" 1 \
  "sessions: held the answer's sound for LIVE01, since his desktop's keys have been still"
# Every sound held, by which away, whatever it was for: the rows above
# and no other.
heard "a sound held by his mark, the five above and no other" 5 \
  ", since his desktop marks him away"
heard "a sound held by an hour of still keys, the four above and no other" 4 \
  ", since his desktop's keys have been still"
# A want the daemon says rings that rang for nothing here says why, so a
# bell that failed can be told from one kept quiet: seven times where the
# window with his keys showed it, its own and a portal on its cell, three
# of them with no layer of the shell's up or one come and gone and two
# with his screen not locked, beside the cases that ring under each, and
# once more for a call told while its own window had them. For an ask he put
# off, once under its own name, however often that was put off and stood
# again, and under eight of the nine its session then named it anew by
# and no more: one that counts no raising says the line for a few names
# of each ask he put off, as the daemon is asked for a few, where it
# said one for every name with no end. The line says he put the ask off,
# in reach or out of it: OUTRCH is out of reach, so no bell here would
# have rung for it either way, which the line for what is left off says
# by itself. And four times for an ask that came up from beneath one
# that went by the bell before it: the second beneath the same call
# asked anew under a later raising, which rang, the third beneath one
# that went by for nothing, his keys in its window, the fourth beneath
# one that rang under the launcher; never for one
# beneath an ask that was only heard, nor a second time for one of them
# named anew.
heard "no bell rung as the window with his keys shows the want, said each time" 7 \
  "sessions: rang no want bell for LIVE01 (question), since the window with his keys shows it"
heard "no bell rung as his keys' window shows a call that then has one come up beneath it" 1 \
  "sessions: rang no want bell for LIVE01 (approval), since the window with his keys shows it"
heard "no bell rung for an ask he put off, said under its own name and eight after" 9 \
  "sessions: rang no want bell for OUTRCH (approval), since he put its ask off"
# The eighth of those says it is the last, so lines that stopped are
# told from asks that did.
heard "the last line said for an ask he put off says so, once" 1 \
  "since he put its ask off, the last line said for that ask"
heard "no bell rung for an ask come up from beneath one gone by the bell, said each time" 4 \
  "sessions: rang no want bell for LIVE01 (approval), since an ask raised after it was heard first"
# Four times for an ask its session's harness, started again, says
# under a new count: one that stood before the shell began, which came
# back read as raised over what was heard, one that rang, that one once
# more as a later start says it under another sum, and one whose bell
# was held behind the lock, said again under another sum. Once for one
# he answered from the launcher, said again at a later start. And twice
# for an ask kept through its session's park, as that session wakes: one
# that rang before the park, and one a shell begun while the session
# was parked heard only as kept. And twice for an ask whose answer its
# session turned back: said again by a start before the word of that
# answer came, and by a later start once a second was turned back.
restarted="sessions: rang no want bell for LIVE01 (approval), since its session, started again, "
heard "no bell rung for an ask a start of its session's harness says again, said each time" 9 \
  "${restarted}said again an ask heard before"
# Each of the two said again under another sum says both sums, the one
# it came back under and the one that went by the bell, and no ask
# said again under the sum it went by says any.
moved="sessions: an ask of LIVE01 (approval) that a start said again says the sum "
heard "an ask that rang, said again by a later start under another sum, says both sums" 1 \
  "${moved}13579bdf02468ace, where the one that went by the want bell said 0123456789abcdef"
heard "an ask held behind the lock, said again by a start under another sum, says both sums" 1 \
  "${moved}aaaaaaaaaaaaaaa2, where the one that went by the want bell said aaaaaaaaaaaaaaa1"
heard "an ask said again under another sum, the two above and no other" 2 "${moved}"
# One whose want never went by the bell, of a sum that did under another
# want of its session and kind, says both wants, once, and rings as any
# new ask does (counted with the rings above). Three do: one whose sum
# went by under a want that rang, one under a want whose bell was held
# behind the lock, and one that comes behind the lock itself.
under=" as one that went by the want bell under "
heard "an ask under a want that never went by the bell, its sum gone by under another" 1 \
  "sessions: an ask of LIVE01 (approval) under the want \"approval@moved\" says the sum \
0123456789abcdef,${under}\"approval@anew\" did"
heard "an ask under a want that never went by the bell, its sum gone by under one held" 1 \
  "sessions: an ask of LIVE01 (approval) under the want \"approval@shifted\" says the sum \
aaaaaaaaaaaaaaa1,${under}\"approval@locked\" did"
heard "an ask under a want that never went by the bell, held behind the lock itself" 1 \
  "sessions: an ask of LIVE01 (approval) under the want \"approval@hushed\" says the sum \
0123456789abcdef,${under}\"approval@moved\" did"
heard "an ask under another want than its sum went by under, those three and no other" 3 \
  "${under}"
# The first two sounded, so each is a pain of the bell's own, said in
# the fixed words the machine's count hears: he is rung again for an
# act he heard, and hears now what a bell held then asked. The third
# was held, and says none.
heard "an ask he heard, rung again under another want, said as a pain of the bell's" 1 \
  "sessions: own pain: An ask the person had heard rang again under another want"
heard "a held bell rung at a later raising, said as a pain of the bell's" 1 \
  "sessions: own pain: A held bell rang at a later raising"
heard "a pain of the bell's own, the two above and no other" 2 "sessions: own pain: "
# One of LIVE01's that rang, put off after and named anew says no such
# line, and one put off before it could ring says it once and not again
# under its next name: the line is asked of by the raising. And one of
# a want older than the shell, raised over an ask heard here and held
# as put off, says it, as it would have rung. One that rang, put off
# after, says none as it comes up with its names let go: it went by
# the bell, which is asked beside the names.
heard "no bell rung for two asks of another session he put off, each once" 2 \
  "sessions: rang no want bell for LIVE01 (approval), since he put its ask off"
heard "a panel taken back after a bell rung or held is heard only once" 2 \
  "sessions: rang no want bell for LIVE01 (approval), the same ask said again, which came to \
the bell"
heard "both bare approvals name the row and how long ago it came to the bell" 2 \
  ' s before, row "LIVE01 approval@'
heard "a bell not rung, the thirty-four above and no other" 34 "sessions: rang no want bell for "
# An answer of his that its session took nothing of says what came of
# it as its ask is weighed: the bell asked once for seven, one of them
# held behind the lock, one a second answer to an ask that rang for
# its first and one whose window had his keys beneath the launcher;
# none for one given before one weighed on its row, told
# late, for an ask raised anew that rang by itself, for one the open
# launcher said at its foot and for one whose window had his keys; and
# nothing more for one the agents daemon told first as it let that
# answer go.
turned="sessions: an answer of his to LIVE01 (approval) was turned back by its session: "
heard "an answer turned back whose ask stands again, the bell asked for it once" 7 \
  "${turned}its ask stands again, so the want bell is asked for it once"
heard "an answer turned back that he gave before one come back on its row, no bell asked" 1 \
  "${turned}it is an older answer than one to that ask already come back, \
so no want bell is asked"
heard "an answer turned back whose ask, raised anew, rang by itself, no second asked" 1 \
  "${turned}its ask, raised anew, came to the want bell by itself, so no second is asked"
heard "an answer turned back that the open launcher said at its foot, no bell asked" 1 \
  "${turned}the launcher, open then, said so at its foot, so no want bell is asked"
heard "an answer turned back whose session the window with his keys shows, no bell asked" 1 \
  "${turned}the window with his keys shows it, so no want bell is asked"
heard "an answer turned back that the daemon, letting it go, told first, nothing more asked" 1 \
  "${turned}the agents daemon, letting it go, said so before, so nothing more is asked"
heard "an answer turned back, the twelve above and no other" 12 "${turned}"
# An answer of his the agents daemon kept and then let go says what
# came of it as its ask is weighed, with the kind of the daemon's why:
# the bell asked once for eight, five whose yes grew old (one a shell
# finds so as it begins, one held behind the lock, one answered with
# no visit here, one whose window had his keys beneath the launcher),
# one of no kind, one the daemon says its session
# turned back and one a second answer to an ask that rang for its
# first; none for one given before one weighed on its row, served
# late, and for one whose window had his keys; and nothing more for
# one its session's own word told first. One whose ask changed says
# no such line, and neither does one standing so as the first shell
# to weigh them begins, or one served again as it was weighed.
letgo="sessions: an answer of his to LIVE01 (approval) was let go by the agents daemon ("
heard "an answer let go, his yes grown old, whose ask stands again, the bell asked once" 5 \
  "${letgo}aged): its ask stands again, so the want bell is asked for it once"
heard "an answer let go for a why of no kind, the bell asked for it once all the same" 1 \
  "${letgo}no kind): its ask stands again, so the want bell is asked for it once"
heard "an answer let go that the daemon says its session turned back, the bell asked once" 1 \
  "${letgo}turned): its ask stands again, so the want bell is asked for it once"
heard "a second answer to one ask let go, the node refusing it, the bell asked once" 1 \
  "${letgo}node): its ask stands again, so the want bell is asked for it once"
heard "an answer let go that he gave before one let go on its row already, no bell asked" 1 \
  "${letgo}aged): it is an older answer than one to that ask already come back, \
so no want bell is asked"
heard "an answer let go whose session the window with his keys shows, no bell asked" 1 \
  "${letgo}aged): the window with his keys shows it, so no want bell is asked"
heard "an answer let go that its session's own word told first, nothing more asked" 1 \
  "${letgo}turned): its session's own word of it came before, so nothing more is asked"
heard "an answer let go, the eleven above and no other" 11 "${letgo}"
# The count of both is said as it changes, twenty-eight times: the
# twenty-fifth with eleven turned back and nine let go, beside the one
# that stood let go as the first shell to weigh them began, and the
# last, three on, with the one turned back and the one let go beneath
# the launcher, both rung.
heard "the count of answers turned back and let go, said each time it changed" 28 \
  "sessions: answers turned back: "
heard "the count of answers turned back and let go before those beneath the launcher" 1 \
  "sessions: answers turned back: 11; rang: 11; held and spent: 2; turned back again: 1; \
let go: 9; no kind: 1; let go again: 1; let go before the shell began: 1"
heard "the count of answers turned back and let go as it last stood" 1 \
  "sessions: answers turned back: 12; rang: 13; held and spent: 2; turned back again: 1; \
let go: 10; no kind: 1; let go again: 1; let go before the shell began: 1"
# What the shell asks the daemon by itself says which it is: an ask he
# put off, asked again as the daemon's hour for it ends, or one under
# another name that is shown to be that ask raised anew. Said alike,
# the line told him he had put off a name he never saw. The one shown
# so is asked for under its name, under seven names more and no eighth,
# and under its own again once its session came back to it. And a
# not-now the daemon won't do is said, by its code where it says one.
again="sessions: asking the agents daemon to put off "
heard "an ask shown to be one he put off raised anew, asked of the daemon by itself" 9 \
  "${again}an ask of OUTRCH raised anew, the same in whole as the one he put off there"
# His own ask said again is said as his, and the two lines are all the
# shell says of asking by itself: said alike either way, every case
# above passed (a council, 2026-12-12). One he cleared is said cleared
# in each, never put off: his own, asked for again once the daemon's
# hour for it is over, and the one its session raised anew, the same by
# the daemon's sum, after he cleared it; and one he cleared from Later,
# its hour asked first once the daemon says it saved no more. The ask
# Agents' row held is
# saved, so asked for as one he put off as it is carried into Later.
heard "his own ask asked of the daemon again, said as his" 4 \
  "${again}again the ask he put off of LIVE01"
heard "an ask he cleared asked of the daemon again, said as cleared" 2 \
  "${again}again the ask of LIVE01 he cleared"
heard "an ask shown to be one he cleared raised anew, asked of the daemon by itself" 1 \
  "${again}an ask of LIVE01 raised anew, the same in whole as the one he cleared there"
heard "an ask asked of the daemon by the shell itself, the sixteen above and no other" 16 \
  "${again}"
heard "a not-now the daemon wouldn't do, said with its code" 1 \
  "sessions: the agents daemon wouldn't put off an ask of LIVE01 (not-an-ask), so"
heard "a not-now the daemon wouldn't do that says no code, said so" 1 \
  "sessions: the agents daemon wouldn't put off an ask of LIVE01 (no code said), so"
heard "a save of an ask carried in that the daemon, full, kept none of, said with its code" 1 \
  "sessions: the agents daemon wouldn't put off an ask of LIVE01 (later-full), so"
heard "a not-now refused, the three above and no other" 3 \
  "sessions: the agents daemon wouldn't put off an ask of "
# A save the daemon put off and did not keep for later, as one from before
# it kept any answers, is said once, and one it kept says nothing.
heard "a save the daemon put off without saving, said with what its answer lacks" 1 \
  "sessions: the agents daemon put off an ask of LIVE01 and did not save it for later: its"
heard "a save not kept as saved, the one above and no other" 1 \
  "and did not save it for later: its answer names no later, so it is asked again each time"
unbelieved="sessions: the portal's file FARAWY isn't believed, "
heard "a portal's line that is no line, once, though another reason came between" 1 \
  "${unbelieved}its line being no cell, a space, a pid and its end, so its window shows no cell"
heard "a portal's line whose pid runs nothing" 1 \
  "${unbelieved}pid 4194304 running no program, so"
# Said though one of its kind was said before it, a line having been believed between.
heard "a portal's line whose pid runs under a name that only holds the portal's" 1 \
  "running portal-portal, no portal, so its window shows no cell"
heard "a portal's line whose cell is no address" 1 "${unbelieved}its cell being no address, so"
heard "a portal's line the bell asked of, whose pid runs no portal, said as any is" 1 \
  "sessions: the portal's file kitty-900 isn't believed, pid 1 running bash, no portal, so"
heard "a window opened as a portal's while the sessions terminal's pid isn't known, once" 1 \
  "sessions: window 77, opened as a portal's, is read for no cell, the sessions' terminal's pid"
heard "no other window said unread, that pid known or the line said already" 1 \
  ", opened as a portal's, is read for no cell"
heard "another portal's file not believed, by its own name, and again once read empty" 2 \
  "sessions: the portal's file kitty-900 isn't believed, its line being no cell, a space, a pid"
heard "a file rewritten wrongly and rightly nine times over, eight lines and no more" 8 \
  "sessions: the portal's file kitty-4242 isn't believed, its line being no cell, a space, a pid"
heard "the last of a file's lines saying it is the last" 1 \
  "shows no cell; no more is said of this file until the shell starts again"
# Fifteen of the rows that hold what is said of a file, and one of the bell's.
heard "a portal's file not believed, once for each kind of reason and no more" 16 \
  "sessions: the portal's file "
heard "a cell a portal's line named that wasn't believed, never" 0 "LıVE01"
# Under the eighty-four bells and the one answer that sounded, and under none held.
heard "what had the keys, under each sound that sounded and no other" 85 "sessions: as it rang "
heard "no window having the keys as it rang" 64 "sessions: as it rang no window had the keys"
rang="sessions: as it rang window 90 had the keys, its portal's file kitty-900 "
heard "a portal showing another cell as it rang, the cell said" 1 "${rang}showing OUTRCH"
heard "a portal's line not believed as it rang, and why" 1 \
  "${rang}not believed, its pid running no portal"
heard "a terminal of his own holding no portal as it rang" 1 "${rang}saying nothing"
heard "a portal the launcher opened showing another cell as it rang, said as ever" 1 \
  "sessions: as it rang window 77 had the keys, its portal's file FARAWY showing OUTRCH"
# His browser's window, as on 2026-12-18: named by its app, and its file never said its portal's.
heard "a browser's window with the keys as it rang, named and said not kitty's" 1 \
  "sessions: as it rang window 8 (google-chrome) had the keys, not kitty by its app id, the file \
a portal there would write, kitty-213705, saying nothing"
heard "a portal's file said of a window, the terminal's three and the launcher's and no other" 4 \
  " had the keys, its portal's file "
# Under each of the sixteen bells rung while a layer of the shell's held
# his keys, the newest taken named with the window beneath, and no
# portal's file read for it: a portal that says its cell rings there too.
layer="sessions: as it rang a layer of the shell's had the keys, "
heard "the launcher with his keys as it rang over a session's own window" 8 \
  "${layer}the launcher, over window 10 (kitty)"
heard "the launcher with his keys as it rang over a portal, its file saying its cell or none" 2 \
  "${layer}the launcher, over window 90 (kitty)"
heard "the launcher with his keys as it rang over no window" 1 \
  "${layer}the launcher, over no window"
heard "the talk line with his keys as it rang, alone and with the launcher come and gone" 2 \
  "${layer}the talk line, over window 10 (kitty)"
heard "a question of polkit's with his keys as it rang" 1 \
  "${layer}polkit's question, over window 10 (kitty)"
heard "a question of the askpass's with his keys as it rang" 1 \
  "${layer}the askpass's question, over window 10 (kitty)"
heard "the region picker with his keys as it rang" 1 \
  "${layer}the region picker, over window 10 (kitty)"
heard "a layer with his keys as it rang, the sixteen above and no other" 16 "${layer}"
# Under each sound of a want that came behind the lock, all ten held by
# it: the six above that came so with no window having his keys and the
# four over its own window, a portal either way and none. The eleventh
# held by the lock came due before it and says none.
lock="sessions: as it came the lock had his screen, "
heard "the lock with his screen as a want came, no window beneath" 7 "${lock}over no window"
heard "the lock with his screen as a want came over its session's own window" 1 \
  "${lock}over window 10 (kitty)"
heard "the lock with his screen as a want came over a portal, its file saying its cell or none" \
  2 "${lock}over window 90 (kitty)"
heard "the lock with his screen as a want came, the ten above and no other" 10 "${lock}"

if [ "$off" != 0 ]; then
  echo "what the shell said:"
  grep -a 'sessions:' "$said" || true
  exit 1
fi
