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
- Target: 6 hours with no hour read.
- Joel, 19 Nov: "have everything be very quick to respond ... run insanely high quality video
  and audio while the machine is totally under all the pressures"
- Over costs him: nothing watches his apps, so a call or a window going slow under load goes
  unseen until he finds it himself.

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
  that rate.

## Sessions Here

- Measures: `sessions-here`
- Target: none, shown and never judged.
- Joel, 23 Nov 17:52: "i want to distribute load until we have the cloud ready"
- Over costs him: nothing judged. The count shows him how much runs on the machine he works
  at, which slows everything he uses while the cloud isn't ready.

## World Cells Here

- Measures: `world-here`
- Target: 0 busy World cells on this machine while a World node is live; with none live the
  count is shown and not judged.
- Joel, 23 Nov 17:52: "i want to distribute load until we have the cloud ready"
- Over costs him: World work loading the machine he works at while a node made for it sits
  idle, as 30 cells did here and none on the node on the evening of 27 November.

## Ask to First Slice

- Measures: `ask-to-first-slice`
- Target: 4 hours, the median from his ask to a first piece he can use.
- Joel, 11 Nov 16:4x: "i need for you to make faster progress. i don't understand why so much
  has not been completed."
- Over costs him: half a working day or more before anything he asked for reaches his hands.

## Ask to First Slice, Set by the List

- Measures: `ask-to-first-slice-derived`
- Target: none, shown beside his own asks and never judged.
- Joel, 11 Nov 16:4x: "i need for you to make faster progress. i don't understand why so much
  has not been completed."
- Over costs him: nothing judged. It shows whether the list's own work moves as fast as his.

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
  rather than of the train that merged them on time.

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
- Target: 0 machines over their room while another has room.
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

## Core's Merge Train

- Measures: `queue:trains`
- Target: 1200 seconds for the day's p90 wait, from boarding to landed.
- Joel, 20 Nov: "what is better than a queue is when work just works without one. when a queue
  is still needed, the best queue is self regulating and allows maximal flow."
- Over costs him: a change ready to land rides for over 20 minutes before it does.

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

## Work-System Findings

- Measures: `symbiosis-findings`
- Target: 0 findings open past a day with no fix running, one its owner or the orchestrator
  answers with "None:" and why counting as closed.
- Joel, 11 Nov 18:4x: "we need to learn from all pain points with all the things and be in a
  constant improvement loop. nothing can be out of spec for this."
- Over costs him: a fault in his agents' system that someone found and nobody fixed.

## Slips

- Measures: `slips`, `slips-derived`
- Target: 0 dates that passed in the last day without landing, or passed since with no landing,
  meeting or move from their owner, nor the ask put down or parked on a ruling.
- Joel, 11 Nov 16:4x: "i need for you to make faster progress. i don't understand why so much
  has not been completed."
- Over costs him: a date he was given passed, and what was promised isn't there.

## Dates at Risk

- Measures: `dates-at-risk`, `dates-at-risk-derived`
- Target: 0 dates still to come that wait on a merge whose change shares files with what main
  has changed since the two parted, unless the change landed or its piece or ask was put down.
  Only core.nix changes and the zone's branches are judged. A date whose change can't be read
  is counted apart as unread, and with none at risk beside it the hour goes unjudged.
- Joel, 14 Nov: "something constantly evaluating how we can ship more and faster"
- Over costs him: a date is said to stand while its change will be refused or checked again,
  so it slips with no warning.

## Slips Parked

- Measures: `slips-parked`, `slips-parked-derived`
- Target: none, since an ask parked on a ruling waits on that ruling, not its owner, and each is
  named by the ruling's message id so the parking itself is read.
- Joel, 22 Nov 15:2x: "WE NEED TO FOCUS ON SPREADING LOAD NOW! WE NEED TO QUICKEN MOVING STUFF
  INTO THE CLOUD!"
- Over costs him: nothing judged. An ask parked and forgotten would never slip, so the count
  by ruling stays on the card.

## Dates Told Late

- Measures: `dates-told-late`, `dates-told-late-derived`
- Target: 0 dates moved later in the last day with 15 minutes or less left before them, unless
  landed or met before the move, or parked on a ruling or put down. A date that passes before
  it moves is a slip, counted there.
- Joel, 22 Nov 18:10: "don't wait till monday to ask on shit."
- Over costs him: whoever waits on a date learns it moved only once it was too late to plan
  around.

## Asks Unproven

- Measures: `asks-unproven`
- Target: 0 of his own asks landed over two hours ago whose probe hasn't passed here since it
  landed, its latest run deciding and a pass counting only on a switch whose core holds each
  change's merge, or pins it for mycelium, and only while the switch running now does too; a
  part naming no change found, or the harness's beside another, counts on a switch since it
  landed. A run is judged on the switch of the generation it names, and can't be judged where
  the record names none; one naming no switch is judged on the last before it ran. What runs
  now is judged on the switch the record names for the generation running. A core change
  core's main holds no merge of is a wrong `pr`, asked of its cell to mend, while core's clone
  fetched main within two hours; past that it can't be judged, and the stale fetch is logged.
  One that can't be judged, as when the generation running isn't in the record, even after a
  pass, isn't live, nor counted, nor asked of its cell, nor due on it, as it's the hour's to
  mend, and it lets go of nothing; while nothing else counts, it goes unjudged. While the
  measure can't be read, no ask's clock runs. A cell's why holds while its line's state says
  the same, a failure's note that cadence can't tell what runs now aside.
  A harness change counts at once, as its install carries it. One he confirmed, or closed in
  any way, is out. One naming no probe counts, once any ask names one; until then, or while the
  probe runs or the switch record can't be read, it goes unjudged. Each landed in the last week
  is asked of the cell its `answers` names, saying when the switch running doesn't carry it;
  older ones count on one line, left to the probes' backfill.
- Joel, 26 Nov 11:30: "we need to make sure we have various self improvement loops built in"
- Over costs him: an ask is called landed when it merged, so he finds for himself that what he
  asked for doesn't work, or never reached him.

## Asks Unproven Unread

- Measures: `asks-unproven-runs-unread`, `asks-unproven-switches-unread`
- Target: 0 hours with the probe runs or the switch record unread while an ask names a probe,
  each asked apart of its writer with why, the probe runs of the probes' keeper and the switch
  record of who runs the switches, as while either is unread no ask is judged and every cell's
  clock stops. Before any ask names a probe no record is owed, and probe runs none has written
  are no tear until a probed ask landed over two hours ago; cadence's own blindness is neither
  writer's. While the probe runs are unread, the switch record's measure is unjudged, so its
  ask is neither filed nor closed.
- Joel, 26 Nov 11:30: "we need to make sure we have various self improvement loops built in"
- Over costs him: the loop proving his asks reached him goes blind with nobody asked to mend
  it, so an ask that never reached him stays unasked for as long as it lasts.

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
- Target: 2 seconds, the hour's median wait for the four watches the site's page waits on to
  answer.
- Joel, 26 Nov 16:42: "we need some set of cells maintaining the health of mycelium at all
  timees"
- Over costs him: the page he reads the mycelium by lays no map until the slowest of those
  answers, as at 22:40 on 26 November, when the message watch took 3.5 s.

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

## Holds Undated

- Measures: `holds-undated`
- Target: 0 live holds on the mesh with no ask dating the fix that ends them. A stop's hold, which
  his safe word puts on and only he resumes, is parked on his ruling, not undated.
- Joel, 24 Nov: "I need my agents to be able to get work done, they can't be neutered."
- Over costs him: agents stopped from working with nobody saying when they start again.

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
  benches or closes each.
- Joel, 23 Oct: "i need for them to all run autonomously ... make as much progress as possible
  ... without stopping unless they literally have nothing left to do"
- Over costs him: work he expects done overnight that nobody is doing.

## Cells the Map Draws Wrongly

- Measures: `map-cells`
- Target: 0 cells the map's check says it draws wrongly, each named with the check's reason.
- Joel, 24 Nov 13:15: "no way for me to go from there to the agent needing me ... no feedback
  at all"
- Over costs him: he can't find, from the map, the agent that needs him.

## Reports Nobody Put to Him

- Measures: `reports-unasked`
- Target: 0 finished reports and reviews no look on his list asks him about.
- Joel, 22 Nov 18:10: "don't wait till monday to ask on shit."
- Over costs him: work finished for him that he never hears about.

## Clean Zones

- Measures: `clean:*`
- Target: set where it's read: each measure's own, as code-health writes it in its hour.
- Joel, 14 Nov: "delivering insane quality, both functionally, and by maintaining clean zones"
- Over costs him: code that gets harder to change, so every later fix is slower to land.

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
