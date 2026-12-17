# The Definition of Good

What good means for each measure the hour card judges: its target, the line of Joel's it comes
from, and what being over it costs him. On 14 November he asked for "something constantly
evaluating how we can ship more and faster while also delivering insane quality, both
functionally, and by maintaining clean zones", and on 11 November that "nothing can be out of
spec for this". A target with no reason behind it can push work he doesn't want or pass what he
does, so each one says why.

The page is built into cadence, and every hour holds the card to it. A measure on the card
that no section names, or whose target differs from the one written here, is counted in
`measures-undefined`, and its keeper is asked to write its line. Every target is a most: lower
is better for each.

Each section names its measures' keys, a key ending in `*` naming every key that opens the
same way. A target that opens with a number is the one the hour must hold the measure to; one
that opens with "none" means the measure is shown and never judged; one that opens with "set
where it's read" is taken from the measure's own source. Any other target is counted as none.
An item's later lines are indented under it with no blank line between, each field is said once,
and a key holds no space; any other line or item in a section, a field said again, or a key
holding a space, as one broken across two lines does, is counted too.

## Apps Under Load

- Measures: `apps:*`
- Target: set where it's read: each figure's own, as apps-under-load writes it in its hour.
- Joel, 19 Nov: "have everything be very quick to respond ... run insanely high quality video
  and audio while the machine is totally under all the pressures"
- Over costs him: a call that freezes, or a Slack, Chrome or launcher that lags under his
  hands while agents build. He ranked this above everything else.

## Apps Under Load Unread

- Measures: `apps-under-load`
- Target: 6 hours with no hour read, the hours a machine rested on battery left out: one on
  battery makes no test call.
- Joel, 19 Nov: "have everything be very quick to respond ... run insanely high quality video
  and audio while the machine is totally under all the pressures"
- Over costs him: nothing watches his apps, so a call or a window going slow under load goes
  unseen until he finds it himself.

## The Test Call's Timer Off

- Measures: `apps-under-load-timer`
- Target: 10 minutes stopped or masked.
- Joel, 19 Nov: "have everything be very quick to respond ... run insanely high quality video
  and audio while the machine is totally under all the pressures"
- Over costs him: no hour of his apps is measured while the timer is off, and nothing else says
  so for two hours. On 7 December it lay stopped for most of seven.

## Joel Slowed

- Measures: `joel-slowed`
- Target: 0 minutes in the hour.
- Joel, 25 Nov: "i want this laptop to be less loaded overall. i would like to more heavily
  weight cloud VMs and the MacBook and keep this laptop lively but never heavily loaded."
- Over costs him: his apps and desktop waiting on a CPU, memory or the disk for more than 2% of a
  minute, which he feels as the laptop answering slowly.

## The Agents Held With Room

- Measures: `agents-held-with-room`
- Target: 20 percent of the agents' waiting on the disk in the hour.
- Joel, 14 Nov: "something constantly evaluating how we can ship more and faster while also
  delivering insane quality"
- Over costs him: the agents' work waits on the disk while the drive had room to spare, so it lands
  later for nothing he gains; holding it back behind him is meant only when there's no room.

## The Drive Slow

- Measures: `drive-slow`
- Target: 5 percent of the minutes busy enough to tell, 1,000 reads or more; a single slow minute
  never trips it, and an hour it alone would trip is unread (16V6F4, 30 Nov).
- Joel, 25 Nov: "keep this laptop lively but never heavily loaded."
- Over costs him: the drive itself taking over 3 ms a read where it usually takes under one, which
  slows every program that reads from it, his among them, and which no slice's weight can mend.

## Wi-Fi Holding Its Video Class

- Measures: `wifi-video-held`
- Target: none, shown and never judged, since his call on 1 Dec rode best effort, every socket
  of it unmarked, so the eero holding marked video holds none of his (F8TT8O, 1 Dec).
- Joel, 19 Nov: "run insanely high quality video and audio while the machine is totally under
  all the pressures"
- Over costs him: nothing of his own today; it shows the eero's queue for marked traffic, which
  a call that marks its video would ride.

## Wi-Fi Slow for Best Effort

- Measures: `wifi-best-effort-slow`
- Target: 5 minutes in the hour past 40 ms at p95 or 2% lost, wifid's own bars for leaving a
  radio; a minute slowed by the card's own traffic, or by wifid waiting on the CPU past 100 ms,
  is set aside; an hour judging under half its Wi-Fi minutes, or under 30, is held to no target,
  and one with no Wi-Fi minute is unjudged (F8TT8O, 2 Dec).
- Joel, 19 Nov: "run insanely high quality video and audio while the machine is totally under
  all the pressures"
- Over costs him: a call that stutters on Wi-Fi, since his calls ride best effort, as his call
  on 1 Dec showed; each slow minute is one the radio wifid chose carried badly.

## The Drive Worn

- Measures: `drive-worn`
- Target: 80 percent of its rated life used, as the most worn drive's own health log says.
- Joel, 25 Nov: "i want this laptop to be less loaded overall."
- Over costs him: a drive near the end its maker rates it for, which fails taking the laptop
  with it; past 80 there's still time to replace it before it does. It stays red until the drive
  is replaced, as the share used only rises, so it never leads the hour's drag, is asked of no
  one and holds none of the week's reds. A drive plugged in, such as a Thunderbolt enclosure the
  kernel puts behind a removable port, isn't counted.

## The Drive Written

- Measures: `drive-written`
- Target: 0.9 TB in the last day, what spends a 1 TB drive's rated life in about five years at the
  16 TB a percent one read on 1 December.
- Joel, 25 Nov: "i want this laptop to be less loaded overall."
- Over costs him: the drive wears out sooner than five years, and a writer that starts today
  shows on the card today, where the share used moves a percent in about two and a half weeks at
  that rate. A day past the target says who the kernel charged its writes to: the share charged
  to no slice first, then the slices that wrote most, since on 8 December the units running
  accounted for under a third of a day's 2 TB. Where the machine left a count of who dirtied
  the pages written, the day names the three commands that dirtied most before those, each with
  its slice and its share of the count, and a count left that can't be read is said after them
  with why. The card names all of these lines and counts none away.

## Sessions Here

- Measures: `sessions-here`
- Target: none, shown and never judged.
- Joel, 23 Nov 17:52: "i want to distribute load until we have the cloud ready"
- Over costs him: nothing judged. The count shows him how much runs on the machine he works
  at, which slows everything he uses while the cloud isn't ready.

## World Cells Here

- Measures: `world-here`
- Target: none, shown and never judged. It was held to none while a World node was live, which
  nobody could reach: the busy World cells here are his own attended windows and the sessions
  that must run here.
- Joel, 23 Nov 17:52: "i want to distribute load until we have the cloud ready"
- Over costs him: nothing judged. The count shows him World work on the machine he works at
  beside what the World nodes carry, as 30 cells did here and none on the node on the evening
  of 27 November.

## Heavy Runs Started Here

- Measures: `heavy-here`
- Target: 0 runs that the harness's queue gave a turn on this machine, ran a minute or more
  and ended since the hour last counted them, a World git run aside. A run is counted once, in
  the hour it ends; one its sender handed to another machine, or the queue believed would go,
  is left out and listed; and one started outside the queue is in no record. A run whose
  session no answering realm names is laid to the orchestrator, and one whose length won't
  read is said and left uncounted. An hour judges nothing and leaves its runs to the next
  where it can't read the record, where the record ends on a line that isn't the queue's, or
  where it counted none beside a run whose length won't read.
- Joel, 3 Dec 23:53: "we should not be building fuck all on this machine."
- Over costs him: a build or a gate taking the cores and memory of the machine he types at,
  while rooms and lent builders made for it stand ready.

## Merge to On

- Measures: `merge-to-on`
- Target: set where it's read: the median the tick's card names for it.
- Joel, 14 Nov: "ship more and faster"
- Over costs him: a fix merged but not yet on his machine, so what hurt still hurts.

## Held by a Switch Hold

- Measures: `held-by-a-switch-hold`
- Target: set where it's read: the median the tick's card names for merge to on.
- Joel, 14 Nov: "ship more and faster"
- Over costs him: fixes merged but kept off his machine on purpose, asked of whoever holds them
  rather than of the sessions that merged them on time.

## Commit to Merge

- Measures: `commit-to-merge`
- Target: set where it's read: the median the tick's card names for it.
- Joel, 14 Nov: "ship more and faster"
- Over costs him: finished work sits waiting on its gate instead of reaching him.

## Mycelium to Lock

- Measures: `mycelium-to-lock`
- Target: 60 minutes for the longest-waiting mycelium merge outside core's lock.
- Joel, 14 Nov: "ship more and faster"
- Over costs him: a mycelium fix merged that no machine runs, since none gets it until core's
  lock carries it.

## Landed

- Measures: `landed`
- Target: none, since an hour's count swings with the clock.
- Joel, 14 Nov: "ship more and faster"
- Over costs him: nothing judged. It shows how much reached the three mains in the hour.

## Landings With Nothing to See

- Measures: `landings-nothing-to-see`
- Target: 2 pieces in a row, by one session in the last day, that gave him nothing to see. A
  piece is one landing, or the session's landings in a row that gave him nothing, each merge
  moving a file the one before did, so a chain of small changes to one place counts once
  though its first and last share no file. A piece holds at most 15 landings, the length of
  the chain that was ruled one piece on 15 December. Pieces fill from the newest landing
  back, so a session that never leaves one file has another piece for every fifteen, the
  oldest holding what is left over.
  The files unlike changes move join none: a lock file, `Cargo.toml`, `package.json`,
  `checks.nix`, `AGENTS.md`, a `README.md`, `flake.nix`, the three lists of modules it
  reads (`home-modules.nix`, `darwin-modules.nix`, `nixos-modules.nix`) and its `lib`
  outputs (`lib-outputs.nix`), a program's
  `good.md`, and anything
  in a `docs` or `check-descriptions` folder. A file many unlike changes move that is none
  of those still joins them, which is why the line says each piece's landings and how long
  ago it began.
  Only core's merges are read, from the mirror cadence keeps, so a change of another
  repository is a piece of its own, and so is every landing in an hour the mirror doesn't
  read. A landing that gave him something
  ends the run and is in no piece of it; the quiet mends after it are a piece in a row, not
  part of it. A run ends too at the newest landing he has seen: it had reached his machine,
  what it moved in the harness's folder by his install's move and the rest by a system
  update, and after that a look its session laid was opened on his own screen, which is
  read as his opening it. The look is
  one that stands opened, or that left his list by his opening it, or by his answering it
  where its file says when he opened it, on this machine or carried from another of his. One
  cleared, expired or taken back is none, nor is one opened by word from away, nor one
  answered with no time of his opening it, as a pick sent from away is and a pick made on
  his screen before his opening it was stamped can be. A look that names who opened it in
  any other way is none either, and the hour's journal and `cadence landed` say how many
  were passed over that would else have been one he opened, and each opener their files
  give, said as what the files give and not as who opened them, with how many give it
  and the first of those by its id and its session, and what to do, which no count of
  files settles: an opener the harness's source writes is cadence's to learn, and a file
  that gives any other names the session to ask whether it wrote it. The openers are said
  the most given first, among those as many give a name ahead of what is none and then by
  their words, the first three of them and then how many more there are and how many
  looks give those: one form whether an opener leads or several are given by as many.
  Where the looks give three openers or fewer each is said with its count, so none is
  said one hour and gone the next as a count moves. Where they give more, which three are
  named moves as a count moves by one, up or down: one look more of an opener only counted
  can leave the third named out, and one look fewer of any of the three, as when a look
  leaves the days read, can leave that one out, the first said among them. One that gives
  way is counted with its looks. In every form the line ends by saying that
  `cadence landed --format json` gives, for each look it passes over when it is run, the
  id, the session and the opener as the file holds them. The two don't read the same
  looks: the hour reads those of sessions with no work named for them and
  `cadence landed` those of every session, each at its own moment, so the two can say
  different counts, openers and first looks at once with nothing wrong in either, and a
  look the hour said can be gone when the command is run. It is a warning and no count
  rests on it: a look's
  id, its opener and its session are its file's words, and whoever writes the folder can
  write as many files as it likes. It can outvote the rest. It can give an opener said as
  a harness's is, with an id that sorts first, and be counted among the harness's looks
  and said beside them: any record is said as every record is, and names are said alike
  that differ only in what a short word doesn't keep. So one file has a session of its
  choosing named as one to ask and, where the looks give three openers or fewer, a word
  of its choosing said each hour. Or, among openers as many give, it can give any name
  where a harness's opener is no name, or a name that sorts ahead of a harness's, so a
  harness's is only counted. Nor are the openers
  known a guard against a written file, since one that names no opener is read as his
  opening it: they tell a word from away from his screen. A
  look that waits on his answer, opened in the launcher, says when the launcher opened it,
  and is read by that on the machine it was opened on. That is the launcher's time and no
  proof of a key of his: the launcher writes it at his press and at an Open a program
  walked it to alike, so a landing read as seen by it is said as marked opened in the
  launcher, never as opened by him, until the launcher's record of his presses is read.
  The mark is the look's file's and no more: the to-do daemon dates a look so for whatever
  asks it, and any session can write the file, so nothing rests on it but which look is
  said. A look that
  only shows is read by the launcher's time
  too, until a session's clock resolves it and writes its own time over it, so its
  time can move later between two hours; it is then said as resolved as seen by a
  session, at its clock's tick or as an answer of his reaches it, since its file holds no
  stamp of its opening that reads, which that time follows.
  Any other look's time is a session's clock's and
  not the launcher's: a minute late
  at most while a session of his runs, and as late as the next one's start where none does,
  so such a look opened just before a change reached him can read as opened after it and
  see it. So can a look carried from another machine, which comes without the launcher's
  time and with a clock's stamp, or is stamped where it arrives. Where two looks show one
  landing, the one the launcher dated is the one said, with its own time: the look said
  for a landing, and how long after the landing it is said to have been opened, can so
  differ between two hours, which changes no count. A machine rolled back by hand
  behind a merge still reads as holding it, since no journal says a rollback. A page he
  opens by a press that is no look leaves no record
  yet, so a landing he saw only there still counts. A landing seen one hour can count again
  a later one, once the look's file is gone or the look is pointed at again: the line errs
  towards counting. The landing a session's run is counted from after, by his having seen
  it, is said in the hour's journal in the words `cadence landed` says it, with when it
  reached his machine and which look saw it: the session can have landed since and have a
  row still, so it isn't said to end a run. The
  card names the runs past the rule, and `cadence landed` lists every run, saying above
  them which of the machine's own records it couldn't read and the looks it passed over,
  and under them each landing a
  session's run is counted from by his having seen it; what that session landed after it
  is a row still. It is told of no named work, so it reads every session
  by pieces and looks, as an hour run by hand does, and says so under any run or seen
  landing it lists, and as `named_work_read` in its JSON; on the card a session with work
  named for it is counted apart, by its landings, and no look cuts its run. A
  landing gave him something where its line says what after `For the person:`, and words there
  that open with none, nothing, no, not, nil, n/a, na or nope say it gave him nothing. Words
  that open `Nothing to try yet`, or `Nothing to try until` something, then a colon and more
  than another nothing, gave him what follows: they are judged as the change lands, by its
  words alone, so groundwork worded so counts as something to see. A
  landing whose lines don't say what it gave him, as a merge's note with no such words, is in
  no run and ends none, and is counted below. A landing is the session's that merged it unless
  that one names its writer, and a change named by its repository's short name and by its full
  one is one landing. The card's line for the drag names each session past the rule.
- Joel, 6 Dec 16:10: "we need to mix delivering plubming with delivering stuff i can seea nd
  work with."
- Over costs him: work landing change after change that he can't see, try or steer, with
  nothing to tell him it is the work he wants.

## Landings That Didn't Say

- Measures: `landings-unsaid`
- Target: none, since a merge's note says what it gave him only where its merger was given the
  words. It counts the day's landings the rule above passes over, and names the three sessions
  that merged the most of them, the rest summed. A change merged for its writer counts to its
  merger, as in the rule.
- Joel, 6 Dec 16:10: "we need to mix delivering plubming with delivering stuff i can seea nd
  work with."
- Over costs him: nothing judged. It shows how much of the day's work his rule couldn't see,
  and which sessions merged it, so a session none of whose own merges say isn't out of sight.
  A writer whose changes another merges unsaid still is.

## Landings on Named Work

- Measures: `landings-named-work`
- Target: none, since the work was asked for as it is: many landings with nothing new for him
  until its last. It counts the longest run that gave him nothing by a session the account's
  config names work for, and names every session named each hour, with its work's name and
  its run or that it has none. Those sessions are left out of the rule above, so their runs
  ask nobody to steer them; a session is held to the rule again the hour its line is taken
  out. An hour run by hand is handed no named work and says so here; so does an hour whose
  file of named work can't be read. Such an hour can't tell work named from churn, so one
  that sends leaves the rule above unjudged and says why there.
- Joel, 6 Dec 16:10: "we need to mix delivering plubming with delivering stuff i can seea nd
  work with."
- Over costs him: nothing judged. It shows which sessions the rule above was told to pass
  over and for what work, so a session left out of the rule isn't out of sight, nor a name
  left in after its work ended.

## The Named Work Read

- Measures: `landings-named-work-unread`
- Target: 0 hours whose file of named work couldn't be read: told of no path, of a path that
  is no Unicode, or of a file gone, torn, or holding anything but each session's address and
  the words for its work. Shown each hour told of a file. Such an hour leaves the landings
  rule unjudged, and an unjudged line asks nobody, so this line asks cadence's keeper; the
  hour's journal says the path and what went wrong. It never leads the hour or takes a place
  among its first work: a file gone unread would lead every hour over what he ships. Its ask
  closes by itself in the hour the file reads again, with no fix to name, and each stop after
  is asked of anew, three times a day at most.
- Joel, 6 Dec 16:10: "we need to mix delivering plubming with delivering stuff i can seea nd
  work with."
- Over costs him: no session is steered off a run of changes that give him nothing, since
  the hour can't tell work he asked for from churn, until the file reads again.

## Council Rounds per Merge

- Measures: `rounds-per-merge`
- Target: 3, the median rounds the changes merged in the last day took.
- Joel, 23 Nov 11:15: "NO! fucking land this and fix forward, don't make perfect the enemy of
  the good."
- Over costs him: what he waits on is held for another review round, each one paid for.

## Rounds Past Five That Fixed Nothing

- Measures: `rounds-past-five-fixed-nothing:*`
- Target: 5 rounds on a change whose rounds after the fifth caught nothing.
- Joel, 23 Nov 11:15: "NO! fucking land this and fix forward, don't make perfect the enemy of
  the good."
- Over costs him: money and hours spent on rounds that changed nothing he would see.

## Balance Across Machines

- Measures: `balance`
- Target: none, shown and never judged.
- Joel, 22 Nov 15:2x: "WE NEED TO FOCUS ON SPREADING LOAD NOW! WE NEED TO QUICKEN MOVING
  STUFF INTO THE CLOUD!"
- Over costs him: nothing judged. It shows how each machine shared the hour's work.

## Crowded Machines

- Measures: `crowded`
- Target: 0 machines over their room while another has room, one with no session on it
  aside and named: its node says that it holds nothing running and no session a realm
  lists sits on it. One that is off, said stopped on a word that is none of a running
  machine's, is named and not judged: nothing is on it to move. One out of reach, or said
  stopped while it runs still, is judged by what a link last carried for the hour between
  two reads, and its line says so, counted or set aside; past that hour it is named and not
  judged; one that says no time, or a time ahead, is judged where no row says its machine is
  off. Of two realms' rows of one machine the one that knows most words it and says whether
  it is judged: one of now, then one of a machine that is off, then what a link last carried,
  the later first, then a row past the hour. One thing turns that: a link known to have
  carried the machine after its stop was last said, at a time that reads, not ahead of the
  hour, and over ten minutes after, is over the stop, since the machine ran after it. Every
  stop is weighed so, whatever its own row is over. One with no time known, none that reads
  or one over ten minutes ahead of the hour, stands over every such link where its own row is
  over its room while another has room; elsewhere it stands over a link with no time known
  alone, and a machine counted past it says in its line that the stop's time isn't known,
  whatever other stop it passed, or, where every such stop's record says a time, that it is
  stamped over ten minutes ahead. One ahead of
  the hour by ten minutes or less stands as one said at the hour. A known wrong: a machine
  just stopped, noted by a node whose clock is over ten minutes fast, is counted on what a
  link carried before the stop, for as long as that carry is within the hour and the hour is
  over ten minutes short of the stamp: an hour at most. A row over its room where
  its realm has no room for it still says what its
  node holds on the machine, and never words the line nor unsays a stop. A machine that is
  off is no room for another, whatever its stop says of when. Each
  node counts its own realm's
  held sessions, so such a machine is set aside only where every row of it says it holds
  nothing, but one that says it is off: a row past the hour that held something still counts
  a machine another row judges, and isn't named in its line. A machine so counted, whose
  wording row holds nothing, says another realm's row counted it. This machine isn't set aside
  while a pi host
  here resumes, whose sessions are listed as ended until each is back, nor where its hosts
  couldn't be listed; none is where a realm's sessions went unread, a session names no
  machine, or no node names this machine in such an hour, and the line says which. A line
  says the first three things its machine is over, each by twelve letters at most, the last
  of them «…» where a word is cut, and counts the rest; a word with no letter or digit, or
  one said twice, takes no place and isn't counted, and two that read alike once cut are each
  said and counted, however long they are alike. The machines with room, and those left out,
  are each a machine whatever its name: the first three whose names a line can say are named,
  uncut, and every other counted, and two whose names read alike are two. Where a machine is
  over no word a line can say, none of them has a name one can, or the counted machine's own
  name can't be said, the line says so.
- Joel, 21 Nov: "I need more machines ... i need for sessions to take less resources and i need
  more things to run them on"
- Over costs him: the machine under his hands slows while another sits with room to spare.

## A World Git Turn

- Measures: `queue:world-walks`
- Target: 60 seconds for the day's p90 wait.
- Joel, 20 Nov: "what is better than a queue is when work just works without one. when a queue
  is still needed, the best queue is self regulating and allows maximal flow."
- Over costs him: sessions held waiting on each other instead of working.

## A Build on This Machine

- Measures: `queue:builds`
- Target: 120 seconds for the day's p90 wait.
- Joel, 20 Nov: "what is better than a queue is when work just works without one. when a queue
  is still needed, the best queue is self regulating and allows maximal flow."
- Over costs him: every change waits for cores before it can be checked.

## A VM Run's Builder

- Measures: `queue:sends`
- Target: 120 seconds for the day's p90 wait.
- Joel, 20 Nov: "what is better than a queue is when work just works without one. when a queue
  is still needed, the best queue is self regulating and allows maximal flow."
- Over costs him: a change's VM tests wait for a lent builder rather than running.

## Misses

- Measures: `misses`
- Target: 0 misses he found himself with no check yet running here to catch the next.
- Joel, 11 Nov 18:4x: "we need to learn from all pain points with all the things and be in a
  constant improvement loop. nothing can be out of spec for this."
- Over costs him: what he ran into can come back, with nothing to say it has.

## Misses Naming No Test

- Measures: `misses-untested`
- Target: 0 misses naming no test that runs here.
- Joel, 11 Nov 18:4x: "we need to learn from all pain points with all the things and be in a
  constant improvement loop. nothing can be out of spec for this."
- Over costs him: a check written as a sentence, which no machine can run, so nothing would
  catch the miss coming back.

## Misses Said None

- Measures: `misses-said-none`
- Target: none, since a pain heard where there was none is the listener's, and each shows a day
  with its owner's reason so the word that closed it is read.
- Joel, 11 Nov 18:4x: "we need to learn from all pain points with all the things and be in a
  constant improvement loop. nothing can be out of spec for this."
- Over costs him: nothing judged. A real miss closed on a word nobody reads would go quiet, so
  each reason stays on the card a day.

## Misses Said Fixed With No Check

- Measures: `misses-said-fixed`
- Target: none, since a hurt mended by a change of conduct or of a page has no test to run, and
  each shows a day with its owner's how so the word that closed it is read.
- Joel, 11 Nov 18:4x: "we need to learn from all pain points with all the things and be in a
  constant improvement loop. nothing can be out of spec for this."
- Over costs him: nothing judged. A hurt told as caught by a check it doesn't have would mislead
  him, so each says how it was fixed instead, for a day.

## Pains Open

- Measures: `pains-open`
- Target: 0 pains he said that nobody has taken up.
- Joel, 11 Nov 18:4x: "we need to learn from all pain points with all the things and be in a
  constant improvement loop. nothing can be out of spec for this."
- Over costs him: he said it hurt, and nobody is fixing it.

## Pains Said Again

- Measures: `pains-said-again`
- Target: 0 pains in the last day that he had to say again: one saying the same as a pain told
  closed before he said it, or one whose own words say he has said it before. A floor, since
  the hearer knows two pains as one by their words and hears one machine's logs. It misses a
  repeat of under four words of meaning, one said before the hearer's run first saw the
  closing, and words that say he has said it before in a way the hearer holds no mark for.
  The row never leads the hour: a day's passing alone moves it, and the hearer sends each
  pain to its owner itself.
- Joel, 11 Nov 18:4x: "we need to learn from all pain points with all the things and be in a
  constant improvement loop. nothing can be out of spec for this."
- Over costs him: he says a thing twice. A fix told closed didn't hold, or a rule he gave
  wasn't kept, and he is the one who caught it.

## Work-System Findings

- Measures: `symbiosis-findings`
- Target: 0 findings open past a day with no fix running, one its owner or the orchestrator
  answers with "None:" and why counting as closed.
- Joel, 11 Nov 18:4x: "we need to learn from all pain points with all the things and be in a
  constant improvement loop. nothing can be out of spec for this."
- Over costs him: a fault in his agents' system that someone found and nobody fixed.

## The Sessions' Failed Model Calls

- Measures: `calls:failed`
- Target: 100 model calls the sessions made in the hour that stopped on an error.
- Joel, 26 Nov 16:42: "we need some set of cells maintaining the health of mycelium at all
  timees"
- Over costs him: each one is a turn of his sessions that stalls and retries, whatever route it
  took, as a third of them did on the evening of 26 November.

## The Sessions' Failed Call Share

- Measures: `calls:failed-share`
- Target: 2 per cent of the sessions' model calls in the hour stopped on an error.
- Joel, 26 Nov 16:42: "we need some set of cells maintaining the health of mycelium at all
  timees"
- Over costs him: a quiet hour hides failures in its count, so the share says when the way out
  is failing whatever the load.

## The Path to Each Origin

- Measures: `path:tls:*`
- Target: 1 second, the hour's median TLS setup to the origin.
- Joel, 26 Nov 16:42: "we need some set of cells maintaining the health of mycelium at all
  timees"
- Over costs him: a slow path stalls every call and push his sessions make through it, and
  names where the fault is when the calls fail.

## The Model Relay's Origin Resets

- Measures: `relay:origin-resets`
- Target: 400 requests the origin reset in the hour.
- Joel, 26 Nov 16:42: "we need some set of cells maintaining the health of mycelium at all
  timees"
- Over costs him: his sessions' model requests are cut and sent again, slowing every turn, and
  each reset past a retry reaches him as an error.

## The Model Relay Sending Pi Direct

- Measures: `relay:goes-direct`
- Target: 150 requests the relay gave back for pi to make itself in the hour.
- Joel, 26 Nov 16:42: "we need some set of cells maintaining the health of mycelium at all
  timees"
- Over costs him: each one leaves the relay's shared connections, so his sessions open their
  own and meet "other side closed" when the origin drops them.

## The Model Relay's Reset Share

- Measures: `relay:reset-share`
- Target: 2 per cent of the requests asked of the relay in the hour reset by the origin.
- Joel, 26 Nov 16:42: "we need some set of cells maintaining the health of mycelium at all
  timees"
- Over costs him: a busy hour hides resets in its count, so the share says when the origin is
  failing whatever the load.

## The Model Relay's 502s

- Measures: `relay:answered-502`
- Target: 50 requests the relay answered pi with a 502 in the hour.
- Joel, 26 Nov 16:42: "we need some set of cells maintaining the health of mycelium at all
  timees"
- Over costs him: "502" on his own screen mid-turn, as he saw at 16:38 on 26 November before
  anything else did.

## The Node's Site Coming Live

- Measures: `site:live`
- Target: 2 seconds, the hour's median wait for the three watches the site's page waits on to
  answer: its cells, its machines and the ties it lays its map by.
- Joel, 26 Nov 16:42: "we need some set of cells maintaining the health of mycelium at all
  timees"
- Over costs him: the page he reads the mycelium by lays no map until the slowest of those
  answers, as at 22:40 on 26 November, when the message watch, waited on then, took 3.5 s.

## Broken on Main

- Measures: `broken`
- Target: 0 checks a merge broke in the last day that still fail.
- Joel, 14 Nov: "delivering insane quality, both functionally, and by maintaining clean zones"
- Over costs him: every change after waits on a red main or lands without the check.

## Reverts

- Measures: `reverts`
- Target: 0 merges the net reverted or quarantined a test for in the last day.
- Joel, 14 Nov: "delivering insane quality, both functionally, and by maintaining clean zones"
- Over costs him: work that landed broken and came out again, done twice.

## Quarantine Undated

- Measures: `quarantine-undated`
- Target: 0 quarantined tests with no date to come back.
- Joel, 14 Nov: "delivering insane quality, both functionally, and by maintaining clean zones"
- Over costs him: a test switched off for good without anyone saying so.

## Rulings With No Word of His

- Measures: `rulings-unsourced`
- Target: 0 messages on the mesh in the last day saying Joel ruled or wants something with, in
  that sentence or the one either side, no date or clock time beside his name or he with only
  words of saying between and tied to his saying, and no answer from their sender to cadence's
  ask about it. Each is asked of its sender, for his dated words or the claim dropped.
- Joel, 22 Nov 15:49: "i have said multiple times that security is not acceptable if it blocks us
  from getting stuff done."
- Over costs him: a cell's own caution held against the work as if he had ruled it.

## Lines Citing No Owner

- Measures: `lines-uncited`
- Target: 0 lines to him in the last day giving a live or switch time, or asking him to act or
  decide, with no message from a cell other than the writer cited before them, and 0 items the
  morning note puts to him naming no such message. A time counts as cited only when the message
  cited says it, and a switch time only from the cell running the switches. A message sent more
  than two days before backs nothing. A log, citation or message that can't be read leaves the
  hour unjudged.
- Joel, 25 Nov 09:04: "2 - you should not be presenting me with this, a cell concerned with
  this should."
- Over costs him: a time nobody running the work gave, or a decision nobody who owns it put to
  him, which he acts on as if they had.

## Questions Already Answered

- Measures: `questions-answered`
- Target: 0 lines to him in the last day ending in a question that a cell other than the writer
  had answered on the mesh in the 6 hours before, by a message, not itself a question, naming
  two of the names the question names, or its one beside a word of what it asks: a whole word
  of five letters or more, letters alone, and not a common word that points, joins, hedges or
  frames an ask, as "please", "which" or "today". A name holds a letter and a digit, or is a
  number after a hash.
- Joel, 27 Nov 23:51: "... meaningless qusitions you should be able to answer. we have a
  mycelium, use it to figure that out"
- Over costs him: a question the mesh already answered, which he stops to answer again.

## Budgets Billed Under Logged

- Measures: `budgets-billed-under-logged`
- Target: 0 budgets billed under half what their sessions logged.
- Joel, 6 Nov 20:5x: "we need to treat token budgets as first class citizens ... this can't be
  a dirty hack, it needs to be clean and integrated and work for all the things"
- Over costs him: a team's work billed to his own key.

## Budgets Left Unresolved

- Measures: `budgets-left-unresolved`
- Target: 0 budgets sessions asked for and couldn't draw on.
- Joel, 6 Nov 20:5x: "we need to treat token budgets as first class citizens ... this can't be
  a dirty hack, it needs to be clean and integrated and work for all the things"
- Over costs him: a team's work going on his default key from the hour it starts.

## Machines List Stale

- Measures: `machines-list-stale`
- Target: 0 lists of rented machines over an hour old.
- Joel, 15 Dec 00:05, of rented machines left idle and costing: "I have been shouting about
  this for weeks."
- Over costs him: hours in which what the rented machines cost is said nowhere, and nobody
  is asked why. The measure is left unmade only where a pass of spend-watch's, under a
  watch that beats, says it rents nothing; a stopped watch's last file and a hold's word
  leave it unjudged.

## Spent Landing Nothing

- Measures: `spent-landing-nothing`
- Target: none, shown and never filed.
- Joel, 7 Nov 20:3x: "we need to constantly refine and improve it. along effectiveness, cost,
  and its ability to get shit done for me and remove frictions."
- Over costs him: nothing judged. It shows which quests spent today and landed nothing.

## Cells Left Standing

- Measures: `cells-idle`, `cells-parked-done`, `quests-without-cells`, `quests-cells-ended`,
  `quests-parked-past-start`
- Target: 0 sessions idle with work they could do, or parked on finished quests, and 0 moving
  quests with no cell, with their cells ended, or parked past a step's start. A parent's
  children that no cell took up count once, as one line to the parent's cell, which starts,
  benches or closes each. A quest whose cell is listed nowhere an hour after one sat on it
  waits one read, since a machine starting again drops its cells from the list until each is
  back. A session the node holds under no hold, which no host's roster on its machine holds
  any more, has ended, whatever its last presence says: nothing is left to wake or to end.
- Joel, 23 Oct: "i need for them to all run autonomously ... make as much progress as possible
  ... without stopping unless they literally have nothing left to do"
- Over costs him: work he expects done overnight that nobody is doing.

## Sessions by How They Stand

- Measures: `cells-by-class`
- Target: none, shown and never judged.
- Joel, 6 Dec 18:43: "why do we have so many idle cells? it worries me that we have a lot of
  work that got auto-paused and is slowing down progress."
- Over costs him: nothing judged. It shows what a count of idle sessions is made of: those
  between turns, waiting, holding a step, a day without a turn, parked, or on a benched quest.

## Idle Sessions Asked

- Measures: `idle-asked`
- Target: none, shown and never judged.
- Joel, 16 Dec 20:22Z: "work should be constantly moving towards done. we need flow, not
  scheduling"
- Over costs him: nothing judged. It shows how many idle sessions each machine's tick asked
  in the last whole hour and how each ended: at work, parked, answered and sat, or
  unanswered, a row a machine.

## Open Work Nobody Carries

- Measures: `open-work-uncarried`, `asks-uncarried`
- Target: none, shown and never judged. The keeper of the open work counts them and holds
  them to its own target.
- Joel, 6 Dec 19:00: "we have to not drop any balls"
- Over costs him: nothing judged. It shows the plan items and the asks of his that were left
  open on quests no live session carries, which a count of idle sessions never names.

## The Open-Work Counts Read

- Measures: `open-work-unread`
- Target: 0 hours whose count of open work nobody carries said nothing: its file missing,
  torn, undated, more than two hours old, dated ahead, no plain file, far past its size, or
  naming no such count. Shown each hour a file is named, so the hour it is read again says so
  and closes its ask, with no fix to name: the sweep writing again is the fix. Each stop
  after a read is asked of anew, up to three in a day; a stop past those is owed, its line
  open, and asked of once one of the day's asks is a day old. It never leads the hour's drag.
- Joel, 6 Dec 19:00: "we have to not drop any balls"
- Over costs him: the sweep that counts dropped work has itself stopped, and the two lines
  above say unread, which asks no one.

## Cells the Map Draws Wrongly

- Measures: `map-cells`
- Target: 0 cells the map's check says it draws wrongly, each named with the check's reason.
- Joel, 24 Nov 13:15: "no way for me to go from there to the agent needing me ... no feedback
  at all"
- Over costs him: he can't find, from the map, the agent that needs him.

## Reports Nobody Put to Him

- Measures: `reports-unasked`
- Target: 0 finished reports and reviews no look on his list asks him about. One whose
  own "Needed from you:" line says only "nothing" or "none" lays no look and isn't
  counted: a row that only reports, he said on 16 and 17 Dec, wastes his time. Only the
  bare word, on that line under "For the Reader", is read so: a line left empty, as the
  template laid it, or with any word more is counted. The hour says which reports it
  left off, the first three by name and the rest by their count.
- Joel, 22 Nov 18:10: "don't wait till monday to ask on shit."
- Over costs him: a decision a finished report waits on that he never hears about.

## Clean Zones

- Measures: `clean:*`
- Target: set where it's read: each measure's own, as code-health writes it in its hour.
- Joel, 14 Nov: "delivering insane quality, both functionally, and by maintaining clean zones"
- Over costs him: code that gets harder to change, so every later fix is slower to land.

## Clean Zones Read Long Ago

- Measures: `clean-zones-old`
- Target: 2 days since code-health last read the repositories.
- Joel, 14 Nov: "delivering insane quality, both functionally, and by maintaining clean zones"
- Over costs him: the card goes on saying an old read's figures as now's, so a zone getting
  messier isn't asked of anyone. The read is made once a day and a start a call stops ends
  unfailed, so nothing else says when reads have stopped.

## Repositories Left Out of the Read

- Measures: `clean-zones-left-out`
- Target: 0 repositories code-health's last read left out.
- Joel, 14 Nov: "delivering insane quality, both functionally, and by maintaining clean zones"
- Over costs him: a repository left out has no figures at all, so none of its lines says it is
  getting messier, and every later start that day reads all the others again for it.

## Red Lines Falling

- Measures: `red-lines-falling`
- Target: set where it's read: fewer measures past their targets than at the hour nearest a
  week back, or none where none were; unjudged until a week of hours is kept.
- Joel, 26 Nov 11:30: "we need to make sure we have various self improvement loops built in"
- Over costs him: a loop that only counts shows the same red lines every hour for a week, and
  nothing he asked to get better does.

## Red a Week Running

- Measures: `reds-a-week`
- Target: 5 measures out of spec at every hour for a week, at most; unjudged until a week of
  runs is kept.
- Joel, 26 Nov 11:30: "we need to make sure we have various self improvement loops built in"
- Over costs him: about 40 measures stayed red on every card from 04:00 to 10:00 on 26
  November, and none of them changed what a cell did next.

## Causes Recurring

- Measures: `causes-recurring`
- Target: 0 classes of cause found on 3 or more changes in the last week.
- Joel, 26 Nov 11:01: "we need to not have so many rounds ... tackle things at root causes ...
  detect patterns of issues and just nip them in the bud."
- Over costs him: the same fault comes back change after change, each paid for with another
  review round, with nobody fixing its cause.

## Measures Undefined

- Measures: `measures-undefined`
- Target: 0 measures on the card with no section here, or a target here they aren't held to.
- Joel, 11 Nov 18:4x: "we need to learn from all pain points with all the things and be in a
  constant improvement loop. nothing can be out of spec for this."
- Over costs him: a figure with no reason behind it, pushing work he doesn't want or passing
  what he does.
