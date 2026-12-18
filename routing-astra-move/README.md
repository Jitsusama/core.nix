# Letting a Finding-Out Session on Astra Move Up to the Building Model

The routing round starts a session on the model its kind of work runs
on, and moves one started on a weaker row up to the build row's model
at a compaction once its work has turned to building. The move is
named by a last line the summariser writes. The harness's own
summariser asks only a model on the Anthropic messages API, so a
session on GPT-6.3 Astra, which the `find` row would name first, has
every summary written by pi's summariser and was never asked. This is
the measure of whether pi's summariser, run on Astra, names the kind
well enough to carry the same rule, and the check that the move it
causes is safe. It is a replay of the same week of real sessions as
[the drift measure][drift], on the same labels. Nothing here is read
by any module, and no session text is kept here: scripts and counts
only.

[drift]: https://github.com/Jitsusama/core.nix/tree/qest-20261215-nw0krt-routing-drift/routing-drift

## The Answer

Build it: ask pi's summariser for the line through its focus, read it
from the part of the summary that covered more of the stretch, and
name Astra first for `find` again.

- The bar was set before any result, from Opus's own figures on the
  drift measure's 210 moments: building stretches missed in no more
  than 10%, stretches that were not building called building in no
  more than 40%. Astra in its own summary is inside it there by one
  moment: 17 of 178 missed and 12 of 32 wrongly called, where Opus
  in its own summary has 14 and 11. Astra is a little behind Opus on
  every count taken.
- Over every stretch of the week that was not building and that
  Astra could be asked, 279 of them, Astra says building at 161
  (58%), over the bar's 40%. Opus was asked at 91 of those: Astra 26,
  Opus 23. The other 188 lie in sessions the rule never asks, started
  for building or already moved, and no reader does well there: a
  side call on the summary says building at 41 to 56% of the 225
  beyond the two samples.
- The rule moves the same sessions. Of the seven finding-out
  sessions of the week that compacted, by the label of their first
  run, Astra moves all seven at the same compaction Opus does. By
  their starting words both move two of five, one of them a
  compaction later with Astra. Over every session started on a row
  other than building, Astra moves 13 and Opus 12, and the stretch
  after the move was not building at 7 of Astra's 13 and 5 of Opus's
  12.
- A second, cheaper reader does not pass. Opus, Astra and Haiku,
  each asked apart with the written summary, miss 52, 45 and 64 of
  the 178 building stretches.
- The move is safe. In a sealed copy of the machine reaching real
  models, a session started for finding out came up on Astra, did
  three building asks, was named building at its compaction, moved
  to Fable 5.2 once and stayed there through three restarts and a
  second compaction. With the move switched off it was asked no line
  and stayed on Astra.

A needless move costs money alone, and little: Fable and Astra are
priced within 3% of each other. A miss is asked again at the next
compaction.

## Which Line Is Read

pi's summariser takes no instruction but a focus, so the ask is the
last paragraph of the focus. Where the messages pi keeps open in the
middle of a turn it writes two parts, one of the history before that
turn and one of the turn's opening, each with the same focus and so
each ending on a line. That happened at 357 of the 474 moments, and
where both parts were written their lines name the same move at only
200 of 356: each names the work of its own part.

Four readings were scored on the 210, and the table holds all four:

| Reading | Building missed | Not building, called building |
|---|---|---|
| The text's last line, which is the opening's | 68 of 178 | 8 of 32 |
| The history's line, always | 18 of 178 | 12 of 32 |
| The line of the part that covered more messages | 17 of 178 | 12 of 32 |
| Building where either line says it | 11 of 178 | 14 of 32 |

The last line is not read because it names only the turn in hand,
and misses 68. The larger part's line is the one built: it is the
line of whichever part saw most of the stretch. It differs from the
history's line at one moment of 249, where the history held 74
messages and the opening 119, and that one moment is what puts it
inside the bar. It was chosen after the scores were seen.

## The Moments

The drift measure's 250 moments (a base sample of 210 and 40 picked
for being mixed), then every other compaction of the week whose
stretch was not mostly building, 244 more. Each was rebuilt from the
session's log and given to pi's own `compact()` (pi 1.5.2) on Astra
at high, with the settings the harness gives it and the kind
paragraph as the focus. 474 of the 494 were written. The other 20 are
stretches of 589k to 843k tokens, past Astra's window of 272k, whose
summary ran to the token cap: an Astra session could not have reached
them. The 39 sessions holding the stretches that were not building
are uneven: four hold 158 of the 279.

`tables/naming.md` has every reading and reader over each group, by
kind and by session. `tables/rule.md` is the rule walked over the
week, compaction by compaction until the namer first says building,
with the week's labels, Opus and Astra; it asked Astra 11 moments
more, those the walk reached.

## The Sealed Runs

`tables/sealed.md`, four runs in the drift measure's sealed copy of
the machine, the session reaching only the model relay. Each drives
one pi over its RPC door with the scripts in `sealed/`: three
building asks, a compaction, then the session ended and started
again on its own log with the words it was started with, three
times, more asks and a second compaction.

| Run | Harness | What it showed |
|---|---|---|
| `pre` | as installed | Fable takes up a session Astra began, the model set by hand |
| `full` | the change, reading the history's line | started on Astra, named building, moved once, held |
| `full-2` | the change, reading the larger part's line | the same |
| `off` | the change, `PI_MOVE_UP=off` | no line asked, never moved |

## Limits

- One week of one person's sessions on one machine, all run on Fable
  but one. The stretches are the ones Fable's compactions cut, and
  run longer than an Astra session's would.
- The truth is the money helper's label for each run, read by a
  model from the run's words, and a stretch is called by where most
  of its dollars went.
- The pass on the bar's own sample is by one moment, on a reading
  chosen after scoring four.
- Opus has no figure at 188 of the 279 stretches that were not
  building, so how it would name them is not known.
- The focus in the replay is the kind paragraph alone. A real
  session's focus may hold what other extensions add before it.
- A park was stood in for by ending pi and starting it on its log.
  No real holder ran, and no session ran on Astra for a working day.
- Only a session on a model the harness's own summariser can't ask
  is asked through pi's. A summary pi writes for an Anthropic
  session, as when its cache has expired, is still asked no line.
- Astra at high is the one model asked. Any other model off the
  Anthropic messages API is asked the same way, unmeasured.
- Finding-out sessions are few: seven that compacted by one reading
  of the start, five by the other.

## Spend

| Part | Requests or runs | $ |
|---|---|---|
| Astra's own summaries, the 494 moments (20 not written) | 494 | 470.13 |
| Astra's own summaries, the rule's walk | 11 | 9.64 |
| Opus 5.5 at high, a side call on the summary | 474 | 24.96 |
| Astra at high, a side call on the summary | 476 | 31.99 |
| Haiku 5.5 at low, a side call on the summary | 481 | 0.63 |
| sealed runs | 4 | 7.30 |
| trials of the rig before the measure | 4 | 1.78 |
| review council over the change, four readers | 1 | 10.25 |
| all | | 556.68 |

About $3 of cache writes in the first trials were not metered. This
session's own turns, by the harness's ledger as this was written,
were about $29 more, on Fable 5.2. Nothing was asked to stay under a
budget.

## Files

- `rig/pick.py`: the moments, from the drift measure's index of the
  week.
- `rig/own.mjs`: each moment rebuilt and summarised by pi's own
  `compact()` on Astra, both parts' lines kept.
- `rig/side.py`: the three side calls on the written summary.
- `rig/score.py`, `rig/rule.py`: what prints `tables/naming.md` and
  `tables/rule.md`.
- `rig/sealed.sh`, `rig/inner.sh`, `rig/relay.py`: the sealed copy
  and its one door to the model relay, after the drift measure's.
- `rig/sealed_run.py`, `rig/full.sh`, `rig/sealed_table.py`,
  `sealed/*.json`: the driver, the full run's steps, what prints
  `tables/sealed.md`, and the scripts each run was driven by.
- `rig/records.sh`: what laid this folder from the scratch folder.

The rig reads the money helper's week, the drift measure's moments
and answers and the switch helper's driver. The summaries, answers
and session logs stay in the scratch folder.
