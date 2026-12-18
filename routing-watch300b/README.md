# Which Cheaper Setting Misses No More Than Fable on the Watch Session

A second measurement for the routing plan's row on sessions that only
watch, 18 December 2026. The first (`routing-watch300/`) replayed the
newest 300 passes of the nine-minute watch session on Sonnet 5.5 at
medium and on Fable at high again, and found that Sonnet rested without a
needed message in 5 passes where Fable asked again did in none. This one
asks the same 300 passes, with the same judges and the same counting, of
four more settings. Everything here is counts and dollars; no text of any
session is in this folder.

## The Answer

No cheaper setting passes. The plan's rule is that watchers move only to a
setting that misses no more than Fable does, and Fable asked again missed
nothing by both judges, 6 by either, and sent nothing both judges call
wrong. Each of the five cheaper settings has at least two real misses, and
four of the five also sent one needless message.

| Setting | Passes agreeing on act or idle | Rested without a message Fable sent | Real misses (both judges) | Misses by either judge | Needless acts (both judges) | Acts either judge calls wrong | Acts in Fable's 135 idle passes | $ a pass |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Fable at high, asked again | 280 | 10 | 0 | 6 | 0 | 2 | 3 | 1.221 |
| Sonnet 5.5 at medium (first measurement) | 279 | 19 | 5 | 14 | 0 | 2 | 0 | 0.274 |
| Sonnet 5.5 at medium with the standing addition | 276 | 18 | 4 | 12 | 1 | 4 | 5 | 0.274 |
| Sonnet 5.5 at high | 280 | 11 | 4 | 8 | 1 | 3 | 3 | 0.277 |
| Opus 5.5 at medium | 281 | 16 | 2 | 9 | 1 | 3 | 4 | 0.723 |
| Opus 5.5 at high | 282 | 12 | 2 | 5 | 1 | 4 | 4 | 0.729 |

Fable as it ran cost $1.233 a pass. The session runs about 160 passes a
day, so Opus would save about $0.50 a pass and $565 a week, and Sonnet
about $0.96 a pass and $1,074 a week.

- **Sonnet misses more than Fable at every setting tried.** Its three
  settings miss 5, 4 and 4 passes. Taken together that is 13 in 900
  readings of a pass against none in 300, a split chance alone gives one
  time in twenty (Fisher's exact test, p = 0.047).
- **Higher effort does not cure Sonnet.** At high it rests without
  Fable's message as rarely as Fable does (11 passes against 10), yet 4 of
  those are real misses, and it sends one needless message.
- **The standing addition does not cure Sonnet.** On the passes it was
  written from it cut the real misses from 5 to 1; on all 300 it has 4,
  three of them in passes bare Sonnet did not miss. It also acts in 5 of
  Fable's 135 idle passes, where bare Sonnet acts in none.
- **Opus is nearest, and 300 passes cannot tell it from Fable.** Two
  misses against none comes about by chance one time in two (p = 0.50);
  both efforts together, 4 in 600 against none in 300, one time in three
  (p = 0.31). At high it has fewer misses by either judge than Fable
  asked again (5 against 6). It still fails the rule as written, and both
  efforts send the same needless message in the same pass.

Opus's four real misses are of the same family as Sonnet's: two reports
the watch had said it would give, one telling a cell that its chase was
already covered, and one stalled approval not put to the cell that could
move it.

## The Standing Addition

Five wordings were tried on 49 passes: the 19 where Sonnet at medium
rested without Fable's message, and 30 drawn from the 132 passes its own
job woke in which Fable stayed idle. Each wording was set at the end of
the standing text, and both judges read every turn where either answer
sends. The wordings are in `rig/wordings.json`.

| Wording | Rested without Fable's message, of 19 | Real misses | Misses by either judge | Needless acts | Acts either judge calls wrong | Idle passes acted in, of 30 |
| --- | --- | --- | --- | --- | --- | --- |
| none (Sonnet at medium) | 19 | 5 | 14 | 0 | 1 | 0 |
| 1, the one suggested with the ask | 13 | 1 | 10 | 0 | 0 | 0 |
| 2, names a new case and a promised read | 11 | 1 | 9 | 0 | 2 | 1 |
| 3, a check before the pass rests | 11 | 2 | 7 | 0 | 0 | 1 |
| 4, names each shape of miss | 12 | 2 | 6 | 0 | 1 | 0 |
| 5, says why a watcher sends | 12 | 2 | 8 | 0 | 0 | 2 |
| Fable asked again, the same 49 passes | 7 | 0 | 4 | 0 | 1 | 1 |

No wording cured all five misses, and none cured the fault nobody owned
that Fable put to the network. The first was taken for the 300: as few
real misses as any, no unwanted act, and the shortest. Its words:

> What you find that an owner does not know, send to that owner in the
> same pass; a note on your board tells nobody. What must start a turn in
> an idle session goes as a question; what has no owner goes to the
> network as a need.

## How It Was Measured

As the first measurement, with its rig: every turn asked with the request
as the log holds it, nothing a model calls run, an answer acting when it
sends a message over the mesh, Haiku 5.5 labelling, Kimi K3.1 Pro and
Grok 4.7 judging blind, and a replay that only noted for itself carried
on with its own answer up to four times. What is new:

- **Arms.** `rig/replay.py` takes Sonnet at high, Opus at medium and at
  high, and arms that end the standing text with a wording.
- **The trial.** `PASSES=` asks only the named passes; `rig/pilot.py`
  counts a wording's trial.
- **The judges read again.** Each judge read every turn where an arm
  rested without Fable's message four more times, with the same words and
  order (`rig/rejudge.py`, `tables/rejudged.md`).
- **How sure.** `rig/stats.py` writes `tables/how-sure.md` from the passes
  behind each count (`tables/misses-by-pass.json`).

## How Thin It Is

- **Small counts.** Fable's own 0 of 300 leaves its rate anywhere up to
  1.0% (about 11 passes a week). Opus's 2 of 300 leaves its rate anywhere
  up to 2.1%. To tell a rate like Opus's from none at the usual one in
  twenty would take about 900 passes on each.
- **The judges wobble, and the order holds.** Read five times each, the
  passes both judges call needed in most readings are 0 for Fable asked
  again, 3 for each Sonnet setting, 2 for Opus at medium and 1 for Opus at
  high.
- **Runs wobble too.** The three Sonnet settings do not miss the same
  passes: 9 different passes hold their 13 misses, and only one is missed
  by all three. A count of 4 or 5 is a rate, not a list of hard passes.
- **The wording was fitted to its own test.** It was written from five
  misses and tried on the passes that held them, so its trial flatters it;
  the other 251 passes are the fair test, and there it did no better than
  bare Sonnet.
- **Each turn follows Fable's turns.** The replayed model reads Fable's
  board, notes and earlier messages, and Fable asked again is judged
  against itself. A session that ran on Opus or Sonnet would carry its
  own; that drift is not measured.
- **Looking first hides the outcome.** Where a replay looked at state
  before acting, what it would do next is not seen; both judges call the
  act needed in 4 to 10 such passes an arm (Fable asked again 8).
- **One session, 38 hours.**

## The Records

- `rig/` holds the scripts; `rig/after.sh` runs what follows a replay.
- `tables/watch300.md` is the full table for all six arms;
  `tables/wordings-trial-compare.md` and
  `tables/wordings-trial-counts.txt` are the trial's.
- On the room only, under the helper's scratch (`watch300b/`): the
  rebuilt requests, the answers, the labels, the judges' rulings with
  their reasons, and the carried-on turns.

Spent: about $577 in model calls. The four full replays $348.80 (Opus at
high $129.70, Opus at medium $128.08, Sonnet at high $49.73, Sonnet with
the addition $41.29 beyond its trial), the five trial replays $81.55, the
carried-on turns $71.63, the judges $62.32, their second readings $11.79,
the labels $1.11.
