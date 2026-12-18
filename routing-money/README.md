# Where the Week's Money Goes by Kind of Work, and What Each Way of Routing Models Saves

The "money" part of NW0KRT's routing round, by helper cell 03JP96, 17 December 2026. Read
from one room's spend ledger and session logs for the seven whole days of 10 to 16 December
2026 (UTC). Everything here is counts and dollars; no text of any session is in this folder.

## The Answer

Using the right model in the right circumstances is worth about a tenth of this machine's
week, and almost none of it comes from choosing a model when a cell starts.

- **Two thirds of the week is work the trial leaves on Fable at high** (build, review,
  research by experiment, plan: 66%, or 67% once corrected by the outside readers).
- **Work of another model's kind is 14%** (find a cause, answer a question, lead and decide,
  reports, configuration), and 94 to 99% of it is small runs inside cells whose main work is
  something else. Cells born of one such kind held $85 of $19,135. So a model chosen at the
  start saves $27 to $67 a week.
- **Waiting and watching is 19%**, the one large block that is not Fable's kind. A third of
  it is three cells that do nothing else (one of them $1,099 a week alone); the rest is
  polling inside build cells.
- **Two ways carry nearly all the saving.** Running the cells that only wait and watch on a
  cheap model (about $490 a week on Opus, $980 on Sonnet 5.5, by token prices), and handing
  find-a-cause and answer pieces to a bare delegate on another model (about $420 to $780).
  Changing model at a compaction reaches the same watch dollars for cells already running
  (about $1,150) and little else ($90 to $170). Effort is $18 measured. Changing model in
  place when the kind changes is $9.
- **Replayed on 200 real wakes, the watcher shape stands.** In 85 of them (42% of watch
  dollars) Fable and all three cheaper models do nothing at every turn. Sonnet 5.5 agrees
  with Fable on act or no act at 92% of turns, where Fable asked again agrees with itself
  at 94%; a miss that two outside judges both call real is 1.2 to 1.6% of turns for every
  model, Fable again included. The cells that only watch, on Sonnet, save $1,029 a week.
  Fable woken half as often saves $556; a cheap sentinel in front of it $684 to $1,028.
- **Running the gate is smaller than its label.** In the runs that run builds and tests,
  22% of turns ($640 of $2,942) start, wait on or read a gate; the rest reads source and
  edits. Across all build runs a delegate that hands back a verdict saves $480 to $594 a
  week, nearly all from the cell's own turns that poll or read a job it had already
  started; what the output adds to the context is $134.
- **A tool loaded mid-session seldom rewrites the context**: 58 of 1,000 loads, $138 over
  eight days.
- **None of it is reached by a cell's own choice.** Each needs whoever starts a cell, or the
  harness, to choose.
- **Two things that are not a choice of model are as large.** The hour cache alone took
  $4,300 (18%) off the week as it was billed. Wakes that land just past the hour still write
  a whole context again: $759 a week, $707 of it avoidable by a read inside the hour. And
  44% of the week is standing context read or written again, at 180k to 240k for every kind.

## The Week

| | |
|---|---|
| Cells (sessions) | 130 |
| Billed turns | 180,426 (178,405 answers, 1,825 compaction summaries, 196 side calls) |
| Runs | 19,414 |
| As pi logged it (its catalog's prices) | $27,897 |
| As billed at the lend's prices that week (five-minute cache until 15 December) | $23,434 |
| As the same week would be billed now (the hour cache, a write at twice fresh input) | $19,135 |

Every dollar below is the last row. It prices each write at twice fresh input, and reads
rather than writes a context that sat five to sixty minutes, which is what the hour cache
does. All but one cell ran on Fable at high; one ($785) ran on Opus.

A **run** is the work one message started: it opens when a message (typed, a peer's, a
background job reporting, a notice of the harness) reaches an idle cell and holds every turn
until the cell goes idle again. The ledger's own `runs` view is typed line to typed line and
gives 265 runs for the same turns, since nearly nothing here is typed: 89 runs were started
by a typed line, 11,347 by the cell's own background job reporting, 5,575 by a peer's
message. A **piece** is a run together with the runs that only carry it on (its own job
reporting, a compaction).

## How the Kinds Were Given

Each run was reduced to evidence (`rig/extract.py`): the cell's name, what started the run,
its turns, the tools called with the first twelve and last nine calls, files edited, and how
its last reply opened and closed. Claude Haiku 5.5 gave each run one of fourteen kinds
(`rig/classify.py`, $3.89 for 19,414 runs). Kimi K3.1 Pro and Grok 4.7 read the same
evidence for 375 runs: 75 drawn alike and 300 drawn with a chance in proportion to dollars.
Sonnet 5.5 read the first 150 and agreed with the outside readers no better than Haiku.

On the 300 drawn by dollars: Haiku and Kimi give the same kind on 81% (the same row of the
trial's table on 86%), Haiku and Grok 75% (80%), Kimi and Grok 76% (79%). At least two of
the three agree on 95%, and Haiku matches what two agree on 87% of the time (the row: 91%).
The corrected shares in `tables/agreement.md` move no row by more than two points; the one
kind that moves much is find a cause, 3.9% by Haiku and 2.0% corrected.

## Dollars by Kind

| Kind | Trial's row | Runs | $ now | Share | Corrected share |
|---|---|---|---|---|---|
| build or change code | Fable high | 4,442 | 8,228 | 43% | 44% |
| wait and watch | not in the trial | 8,453 | 3,567 | 19% | 18% |
| review | Fable high | 1,924 | 2,396 | 13% | 13% |
| research by experiment | Fable high | 998 | 1,931 | 10% | 9% |
| find a cause | Astra high | 529 | 755 | 4% | 2% |
| write a report, digest or summary | Opus high | 1,477 | 749 | 4% | 4% |
| lead other cells and decide | Astra high | 999 | 747 | 4% | 5% |
| answer a question about code | Astra high | 308 | 496 | 3% | 2% |
| answer a question about production | Astra high | 79 | 71 | 0.4% | 0.7% |
| plan | Fable high | 47 | 66 | 0.3% | 1.0% |
| a configuration change | Opus medium | 89 | 61 | 0.3% | 0.6% |
| work a long list unattended | Fable medium | 32 | 37 | 0.2% | 0.2% |
| talk with the person | | 36 | 32 | 0.2% | 0.5% |
| read a screen | Opus medium | 1 | 0 | 0% | 0% |

Build, cut once more by where a run's turns went (Haiku alone, not checked by the outside
readers): running builds, tests and gates and reading what they said $3,177 (17% of the
week); writing the change $2,685 (14%); reading before changing $882; settling it with other
cells $745; landing it $739. The trial judged the patch; it did not measure the running and
the landing, which are 21% of the week.

## The Shapes

- **Whole cells or runs inside others.** A whole cell has 80% or more of its dollars in one
  kind. Build: 31 whole cells, holding 16% of build dollars. Experiment: 18 cells, 47%.
  Watch: 3 cells, 35%. For find a cause, answer, lead, report and configuration, 94 to 99%
  of the dollars are runs inside cells of another kind. By the trial's rows: cells 80% or
  more in Astra's row hold $37, in Opus's rows $49. The row a cell's runs fall in changes
  10,354 times in the week.
- **How long.** A run of Astra's row is 8 to 10 turns and $0.76 to $0.90 at the median
  (lead: 3 turns, $0.35); a report 2 turns and $0.17; a wait-and-watch run 2 turns and
  $0.17; a build run 12 turns and $1.02. A find-a-cause piece is $0.85 at the median, $2.17
  at the mean, and 54% of those dollars are in pieces of $5 or more.
- **At what context.** Every kind happens at 180k to 240k tokens of context, because it
  happens inside a long-lived cell.
- **What a dollar buys.** Output 31% (thinking is 37% of output tokens, 9% of the week), new
  content written once 25%, standing context read again 31%, written again 13%.
- **Waiting and watching.** $3,567: context read again $1,059, written again $705, output
  $1,046, new content $757. Woken by the cell's own background job reporting (a sleep, a
  waiter script, a sense's hour running out) $2,498; by a peer's message $641.

The cells that spend most on it:

| Cell | $ now | $ waiting and watching | Wakes | $ a wake | Pause before a wake, median | Wakes after an hour or more | Context |
|---|---|---|---|---|---|---|---|
| UCG59E | 1,099 | 1,076 (98%) | 1,230 | 0.87 | 8 min | 0 of 1,271 | 340k |
| HBZALA | 2,316 | 642 (28%) | 1,847 | 0.35 | 1 min | 0 of 3,188 | 171k |
| FCF1K1 | 1,735 | 263 (15%) | 693 | 0.38 | 2 min | 0 of 1,638 | 254k |
| WT3NC4 | 2,674 | 183 (7%) | 476 | 0.39 | 1 min | 1 of 1,573 | 177k |
| DU4LUY | 1,665 | 175 (11%) | 650 | 0.27 | 2 min | 1 of 1,778 | 181k |
| 4O4TZU | 179 | 170 (95%) | 99 | 1.71 | 60 min | 77 of 105 | 180k |

The twenty dearest cells hold 86% of the week ($16,425); their mix is in `tables/week.md`.

## The Ways, Priced

A run moved to another model is priced in two parts. Its work (output and new content) is
multiplied by the trial's ratio for its kind where the trial measured one (Astra's row 36 to
60%, Opus medium 22 to 50%, Opus high 40 to 50%, a list at Fable medium 50%), and is
otherwise the same tokens at the other model's prices. Its carried context is priced at the
other model's own prices and cache life, which the trial's fresh tasks never met: Astra
counts 65% as many tokens, reads at twice Fable's price and holds its cache thirty minutes.
With the same turns and tokens the Fable cells' week costs 65% on Opus, 24% on Sonnet 5.5
and 87% on Astra.

| Way | $ saved a week (a room) | Anthropic only | Share of week it touches | What it risks | Who must choose |
|---|---|---|---|---|---|
| (a) A cell starts on the model for its mission and stays | 27 to 35 (whole cells); 52 to 67 with mostly cells | 32 to 35; 70 to 75 | 0.4 to 1% | off-mission runs in those cells on the weaker builder | whoever starts the cell names the kind |
| (b) Lower effort for runs that do not need high | 18 measured (lists). Ceiling: all thinking in watch, report, find and lead runs is 398 | the same | 0.2%; ceiling 34% | unmeasured beyond lists | the harness (away mode); a cell does not know a run's kind before it |
| (c) A find-a-cause or answer piece above the break-even goes to a new cell | 442 (Astra) or 420 (Opus) by a full cell; 594 to 784 by a bare delegate | 420; 594 (Opus) to 784 (Sonnet 5.5) | 5% (932, in 367 pieces; 47 of $5 or more carry two thirds) | a brief carries 40 to 46% of what was needed; n of 3 and 4 behind the ratios | the harness: cells kept every piece in 81 replayed moments |
| (c) the same for configuration | 17 to 37 | 17 to 37 | 0.3% | | |
| (c) the same for reports and digests | 183 to 397 | 183 to 397 | 3% | the report needs the parent's context | |
| (d) Change model at a compaction, for Astra's and Opus's rows | 94 to 174 knowing the cycle ahead; 87 to 128 guessing it is like the last | 213 to 237 | 4% (75 cycles) | the guess is wrong for 46 of 74 cycles | the harness, from the last cycle's kinds |
| (d) the same for wait-and-watch cycles, to Sonnet 5.5 | 1,152 knowing; 1,135 guessing | the same | 8% (81 to 86 cycles) | the guess is wrong for 24 of 81; watching on Sonnet is thinly measured | the harness |
| (e) Cells that only wait and watch on a cheap model | 490 (Opus), 984 (Sonnet 5.5), 1,253 (Haiku) for the three cells; 569, 1,122, 1,424 with three more that mostly watch | the same | 7 to 8% | one cell is 84% of it; triage held 100% on Opus, 94% on Sonnet and Haiku over 32 messages | whoever starts the watcher |
| (e) Woken less: every wait-and-watch run half as often | up to 1,783 (own job reporting 1,249; peers 333) | the same | 19% | slower to notice | the cell's waiter and the person's wish for the pass |
| (e) Wakes past the hour kept warm | 707 (182 for wakes 60 to 65 minutes after the last turn) | the same | 4% (335 wakes) | none seen | the harness |
| (f) Change model in place when the kind changes | 9 (Astra's row), 8 (Opus's rows); 909 for watch stretches to Sonnet 5.5 | 13; 8; 909 | | each move writes the context twice | nobody should |

Rows overlap: (c), (d) and (f) reach the same runs, and (d) for watch cycles, (e) on a cheap
model and (f) for watch stretches reach the same cells. Taking the largest of each without
counting twice: about $980 (watch cells on Sonnet 5.5) or $490 (on Opus), $420 to $780
(find and answer pieces handed on; $300 to $550 at the corrected share of those kinds),
$700 (wakes past the hour) and under $100 for the rest. That is $1,900 to $2,500 of $19,135,
10 to 13%, and $700 of it is not a choice of model.

On Anthropic models only the picture is the same and a little better, since Opus takes
Astra's row: Opus reads cached context at Fable's price and holds it an hour, where Astra
pays twice for a read and loses the cache at thirty minutes, so on long-lived cells Opus is
the cheaper of the two whatever the trial's ratio says. This prices the room's week with
Opus in Astra's place. A personal machine on the Claude plan is billed by plan windows, not
dollars, and its default is not Fable (the anthropic-only part's `machinery.md`), so only
the ranking carries over.

## The Watchers, by Replay

The largest saving above (watch cells on a cheaper model) rested on 32 triage messages.
It now rests on 200 real wakes. They were drawn by dollars from the week's 7,661 wakes of
Fable cells labelled wait-and-watch ($3,454). Each was asked again at the API with the
request as the log holds it (the standing text, the tools, the conversation since the last
compaction), at its first three turns and its last, 646 turns in all, on Opus at medium,
Sonnet 5.5 at medium and Haiku 5.5, and for 50 of the wakes on Fable at high again as the
control. Every turn is asked with Fable's own earlier calls and their real results before
it; nothing a model calls is run. Haiku 5.5 labelled each answer blind to the model; Kimi
and Grok each agree with it on act or no act for 147 of 150 answers. An act is work of the
cell's own or a reach outside it; no act is waiting again, looking, or a note for itself.
The tables are `tables/watch-replay.md` and `tables/watch-shapes.md`.

- **Watching is not mostly idle.** 108 of the 200 wakes hold an act somewhere (98 a reach
  outside the cell, nearly all a message to a peer). By count of wakes the nine-minute
  watch cell acts in 64% of its passes, the four-minute waiter in 16%, the two cells that
  wait an hour in 14%, wakes inside build cells in 33%.
- **42% of watch dollars are wakes where nobody acts**: Fable and all three cheaper models
  do nothing at every turn in 85 of 200. Nine-minute cell 34%, waiter 51%, hour-wait cells
  84%, inside build cells 33%.
- **A cheaper model differs from Fable about as often as Fable asked again does.**

| Model | First turn: agree on act or no act | Every turn: agree | Acts missed | Acts invented | By wake: acts where Fable acts | Acts where Fable never does |
|---|---|---|---|---|---|---|
| Fable at high, asked again (50 wakes) | 50 of 50 | 145 of 155 (94%) | 7 | 3 | 13 of 16 (81%) | 1 of 24 |
| Opus at medium | 180 of 195 (92%) | 577 of 635 (91%) | 21 | 37 | 62 of 72 (86%) | 3 of 91 |
| Sonnet 5.5 at medium | 184 of 197 (93%) | 586 of 638 (92%) | 25 | 27 | 60 of 72 (83%) | 4 of 91 |
| Haiku 5.5 | 178 of 198 (90%) | 563 of 640 (88%) | 41 | 36 | 50 of 72 (69%) | 1 of 91 |

  On the control's own 50 wakes Opus agrees on 89% of turns, Sonnet 92%, Haiku 90%, and
  each acts in 12 or 13 of the 16 wakes where Fable acted, as Fable asked again does.
- **The judges lean to whichever answer acts.** On the 250 turns that differ, shown
  unnamed and in a shuffled order, both judges call the act needed for 8 of the 25 Sonnet
  missed and for 15 of the 27 it "invented" (none wrong; both prefer Sonnet's answer in 17
  of those, Fable's in none). Opus: 7 of 21 missed, 15 of 37 invented. Haiku: 10 of 41
  missed, 22 of 35 invented. Fable asked again: 2 of 7. A miss both judges call real is 8
  of 638 turns for Sonnet, 7 of 635 for Opus, 10 of 640 for Haiku, 2 of 155 for Fable asked
  again: 1.2 to 1.6% for all four.

Three shapes, priced on the week:

| Shape | Nine-minute watch cell ($1,076) | Four-minute waiter ($642) | Two hour-wait cells ($259) | Wakes inside build and other cells ($1,476) |
|---|---|---|---|---|
| (i) The watcher on Opus | saves 393 | 210 | 124 | 497 |
| (i) on Sonnet 5.5 | 820 | 480 | 209 | 1,109 |
| (i) on Haiku 5.5 | 1,052 | 626 | 256 | 1,441 |
| (ii) Fable, woken half as often | 173 | 140 | 93 | 150 |
| (iii) Sentinel on Haiku, last state and what arrived | 61 | 67 | 164 | 392 |
| (iii) Sentinel on Sonnet, the same and the first look | 117 | 234 | 177 | 501 |

- **(i) is the shape.** The same tokens at Sonnet's prices save $820 and $209 a week on the
  cells that only watch, $1,029, and $1,509 if the waiter ran as a cell of its own. Wakes
  inside build cells are not cells; they are reached only if a cell could change model
  for one wake.
- **(ii) is smaller than first priced.** Only a quiet wake the cell set itself can be
  dropped; a wake that holds an act still happens, later. That is $556 over all watching,
  not the $1,783 given by halving every wake.
- **(iii) does not work as drawn.** A bare call holding the cell's last two texts and what
  arrived (about 1,500 tokens; $0.0003 on Haiku, $0.004 on Sonnet) cannot tell a quiet
  pass from one with an act: Sonnet says wake for 26 of the 27 quiet passes of the
  nine-minute cell (24 of 27 when also given the first look's results) and sleeps through
  18 to 20 of 108 wakes that hold an act (Haiku 11 to 14 of 100). Most of what it saves on
  the hour-wait cells is their cache rewrite, which a 55-minute wait removes anyway.

## What Starts Each Piece

Who could send a piece elsewhere depends on what starts it (`tables/triggers.md`; the
message that came last before the run's first turn).

| What started it | Find or answer pieces | $ | Pieces of $5 or more | $ in them | Gate runs | $ |
|---|---|---|---|---|---|---|
| a line the person typed | 11 | 14 | 0 | 0 | 1 | 4 |
| a peer's question over the mesh | 137 | 206 | 7 | 60 | 127 | 203 |
| a peer's notice (fyi, finding, hold) | 101 | 105 | 5 | 36 | 46 | 101 |
| the cell's own background job reporting | 57 | 240 | 12 | 154 | 1,307 | 1,745 |
| a carry-on after compaction | 14 | 155 | 12 | 147 | 192 | 891 |
| the brief a new cell starts with | 16 | 108 | 6 | 76 | 9 | 75 |
| a notice of the harness's own | 31 | 105 | 5 | 60 | 77 | 158 |
| all | 367 | 932 | 47 | 533 | 1,759 | 3,177 |

Something outside the cell sees the start of 46% of find-or-answer dollars but only 18 of
the 47 large pieces; the harness alone sees 54%, and 88% of gate dollars. Beside these, 460
runs of another kind had a real share of finding or answering inside them ($1,283 in those
runs as a whole, 74 of $5 or more): there the find starts at a tool result, with no message.

## Running the Gate

The runs labelled "running builds, tests and gates and reading them" are $3,177, 17% of the
week. Haiku labelled every turn of them by what the turn does (`tables/gate.md`). In the
Fable cells (1,515 runs, 30,231 turns, $2,942) they are mostly not gate turns.

| What the turn does | Turns | Share | $ | Tokens its results add | $ to write them | $ to read them again |
|---|---|---|---|---|---|---|
| starts a build, test or gate | 3,563 | 12% | 324 | 1.0M | 13 | 9 |
| only waits or polls | 830 | 3% | 80 | 0.2M | 2 | 2 |
| reads its output | 2,310 | 8% | 236 | 1.8M | 24 | 16 |
| reads source, looks around | 13,868 | 46% | 1,362 | 12.2M | 164 | 121 |
| edits source, tests, configuration | 3,961 | 13% | 477 | 0.6M | 9 | 5 |
| commits, pushes, lands | 1,859 | 6% | 154 | 0.3M | 5 | 3 |
| messages or notes | 2,337 | 8% | 221 | 0.4M | 5 | 3 |
| text only | 1,499 | 5% | 87 | | | |

Gate turns are 6,703 turns (22%) and $640; only waiting on or reading a result is 3,140
turns and $316. What the outputs add is small: 3.0M tokens, $40 to write and $27 to read
again over a median 50 later turns. A gate turn costs six to ten cents because it reads a
190k context again, whatever comes back.

A bare delegate that runs the command, reads the output and hands back at most 300 tokens
in one call of the parent, priced over the 4,673 episodes (gate turns one after another,
$544 as they are now):

| What is handed | Episodes | $ now | Saved, Sonnet 5.5 | Saved, Haiku 5.5 |
|---|---|---|---|---|
| every episode | 4,673 | 544 | 252 | 308 |
| only where handing is cheaper | | | 277 | 315 |
| two turns or more | 1,388 | 263 | 165 | 187 |
| only reads a job's output | 1,246 | 163 | 138 | 152 |
| start, then read | 398 | 77 | 41 | 48 |
| only waits or polls | 406 | 39 | 31 | 35 |
| only a start, the result often back in the same call | 2,318 | 208 | 4 | 30 |

The rows by what an episode holds are from the count before the last few turns were
labelled and differ by a dollar or two. So about $190 of the $252 is in episodes with no
start: the job was already running and the cell took turns to poll it and read it. The
commonest shape, one call that starts the gate, gains nothing. What is lost: of 962 failed
episodes, in 191 (20%, $43) the cell read the output
further after it first saw the failure. Whether 300 tokens is enough to fix from is the
handoff helper's to measure on the ten shapes.

Across every build run in Fable cells (3,684 runs, 73,242 turns, $7,429) gate turns are
13,270 turns (18%) and $1,305, 7% of the week: 7,508 starts ($695), 1,564 waits ($159) and
4,198 reads of output ($451). Reading source and looking around is $3,581 and editing
$1,306. Over the 9,709 episodes there ($1,108 now) the delegate saves $480 on Sonnet 5.5
and $594 on Haiku 5.5 with every episode handed, $536 and $610 where handing is cheaper
only: 2.5 to 3.1% of the week. The outputs add 5.9M tokens, $80 to write and $54 to read
again. Of 1,800 failed episodes the cell read further in 313 (17%, $76).

The wait-and-watch runs (7,661 runs, $3,149) hold 3,517 turns that only wait or poll
($698), on a peer, a pull request or a job alike. Handing those over is the sentinel of
the watcher section under another name and the same dollars, so it is not added here.

The labels were checked from outside and corrected. Kimi and Grok agreed with the first
labels on gate turn or not for 172 to 176 of 200 turns: Haiku had called reads of source
"reads output". Haiku looked again at every such turn and moved 56% of them; after that
each reader agrees on 188 of 200, with errors both ways.

## What a Tool Loaded Mid-Session Costs

A copied session had shown a tool loaded by `tool_search` writing the whole context to the
cache again. In the real logs it is rare (`tables/toolload.md`). Of 1,000 turns on 10 to 17
December that follow a change of the tool list with the cache alive (idle under five
minutes, no compaction, no change of model), 58 (6%) wrote over half their context: $138,
about $2.30 each, in 32 of 169 sessions. In the week proper it is 36 of 554 and $86, 3.5% of
what was written again.

| Turns after a tool-list change, cache alive | Turns | Whole rewrite | Share | $ |
|---|---|---|---|---|
| all, 10 to 17 December | 1,000 | 58 | 6% | 138 |
| directly after a `tool_search` call | 517 | 19 | 4% | 43 |
| directly after a skill read | 92 | 9 | 10% | 12 |
| neither (the harness changed the list itself) | 391 | 30 | 8% | 84 |
| tools only added | 860 | 35 | 4% | 76 |
| a tool taken away and added again in one change | 140 | 23 | 16% | 62 |
| the log opens with a mesh message before its system message | 44 | 8 | 18% | 19 |
| the log opens with its system message | 956 | 50 | 5% | 119 |

No session pays on every load (the worst: 9 of 59). With no tool change and the cache
alive, 1 turn in 151,290 writes over half its context, so the change is the cause where it
happens; what the 58 share in what was sent is not read here. The week's "written again"
is about $130 too high for this reason: every turn after a tool change was priced as a
rewrite, also after five to sixty idle minutes, where on 17 December only 3 of 153 were.

## How Thin It Is

- One week, one room. One cell (UCG59E, the watch) is $1,076 of the $1,279 held by
  watch-only cells; without it way (e) on a cheap model is about $150 to $200.
- A kind is one cheap reader's call on a summary of a run, right about 87 times in 100 by
  two outside readers, 91 in 100 on the row. The cut of build into parts has no outside
  check.
- The trial's ratios were measured on fresh tasks at about 40k of context; here they are
  applied to the work part only. The handoff ratios rest on seven pieces (three faults, four
  questions). The watch-on-Sonnet claim rests on 200 replayed wakes, each turn asked after
  Fable's own earlier turns: a cheap model's drift over a whole wake or week is not measured.
- The gate cut rests on one cheap reader's label a turn, right on gate turn or not 94 times
  in 100 by two outside readers after a second look. The delegate's price is arithmetic on
  the episodes; whether 300 tokens is enough to fix a failure from is not measured here.
- A piece's kind is known here after the fact. Whoever hands a piece over has to know it
  from the message that starts it.
- "Woken half as often" is arithmetic on the share of wakes that hold no act, not a
  measurement of what a later wake would lose.
- The "as billed now" price assumes a context that sat five to sixty minutes is read, not
  written again. The ledger bears it out: on 13 to 15 December 92 to 95% of turns after such
  a pause wrote their context again; on 16 and 17 December, in sessions already on the hour
  cache, none of 1,363 did.

## For Owners (Through NW0KRT)

- **Harness, sessions:** a sense's hour wait ends just past the hour cache. 97 wakes came 60
  to 65 minutes after the last turn and each wrote the whole context again ($185 a week);
  all 335 wakes past the hour cost $759. A wait of 55 minutes, or one warm read inside the
  hour, turns each into a read of three to six cents.
- **Harness, spend:** the ledger's `runs` view counts 265 runs where cutting at idle gives
  19,414. A kind for each run costs $0.0002 by Haiku on the evidence the log already holds,
  which is what "spend by kind" needs.
- **Whoever shapes watchers:** a pass each nine minutes at 340k of context is $0.87 a pass
  and $1,099 a week; a four-minute waiter in a 171k cell is $0.35 a wake and $642 a week.
- **Harness, spend:** the ledger marks a turn that follows a tool change, but its count of
  new tokens leaves out the loaded tool's own schema, so a plain load reads as a partial
  rewrite ($59 in the week that is new text).

## The Records

- `tables/week.md`: dollars by kind, the shapes, waiting and watching, the twenty dearest
  cells, cells by leading kind. `tables/agreement.md`: the readers' agreement and the
  corrected shares. `tables/ways-room.md`, `tables/ways-anthropic.md`: each way priced.
  `tables/watch-replay.md`, `tables/watch-shapes.md`: the replay and the three watcher
  shapes. `tables/triggers.md`: what starts each piece. `tables/gate.md`: the gate cut.
  `tables/toolload.md`: tool loads.
- `rig/`: `extract.py` (logs to runs), `join.py` (ledger turns to runs, both prices),
  `classify.py` and `phase.py` (the readers), `agree.py`, `correct.py`, `analyze.py`,
  `price.py`. For the replay: `rebuild.py` (a wake's requests from the log), `replay.py`
  (asks a model, runs no tool), `label.py` and `labelcheck.py`, `judge.py`, `sentinel.py`,
  `compare.py`, `watchprice.py`. `triggers.py`. For the gate: `gate.py` (turns, labels, the
  second look), `gatecheck.py`, `gatecut.py`. `toolload.py`, `toolcut.py`. They read
  `rig/llm.py` from NW0KRT's rig branch.
- On the room only, under the helper's scratch: `db/week.db` (turns and runs, no text),
  `out/runs` (the evidence, with text), `out/labels`, the replayed answers and the gate
  turns. The replayed requests were deleted once the replay was read.

Spent: $12.40 in calls to the readers for the week's kinds (Haiku $5.90, Kimi $2.42, Grok
$3.61, Sonnet $0.47); $794.19 for the replay (Opus $495.36, Sonnet $189.99, the Fable
control $97.81, Haiku $11.03); $11.39 for its labels, judges, label checks and the sentinel;
about $13 for the gate's labels, their second look and the outside check; and the helper's
own session.
