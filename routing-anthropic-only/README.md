# The Role Table on a Machine With Anthropic Models Only

The "Anthropic only" part of NW0KRT's routing round, by helper cell AREIU0, 17 December
2026. Sonnet 5.5 at high and at medium, Haiku 5.5 at high and Opus 5.5 at medium where it
was missing were run through the trial's own lanes, rig and pinned harness (pi 1.5.2,
harness `799da826`), beside the trial's standing runs of Opus 5.5, Fable 5.2 and Astra 6.3.
What a personal machine's pi runs on was read from source; nothing was run on one.

## The Answer

On a machine with Anthropic models only, five of the eight rows stand as NW0KRT guessed
them and two change. `list` and `side` were not run and stand on the trial's own results.

- **What changes.** `config` goes to Sonnet 5.5 at medium for a configuration change and
  a digest, at about a quarter of Opus at medium's price with nothing measured lost;
  reading screens stays on Opus at medium. `line` should not be a call to Haiku where a
  person reads the result: the session's own model with the standing text about one-line
  surfaces is marked 1.2 to 2.5 points of 10 higher, for 5 cents a line.
- **What stands.** `build` (Fable at high, else Opus at high), `find` and `report` (Opus at
  high), `side` (Haiku) and the default.
- **What Sonnet 5.5 is.** In every lane where the answer is checked against a key or a
  test, Sonnet at high is as right as Opus at high for 27% to 42% of its price. In every
  lane where a person reads what it wrote, cold readers put Opus's write-up above
  Sonnet's, by 33 readings to 3 on production questions and 102 to 14 on reports. So
  Sonnet is the model for work whose result a cell or a check reads, and not for work
  whose result the person reads.
- **What is lost with no Astra.** On `find`: Astra's answers to production questions were
  marked 1.78 of 2 on the cause with no flagged claim, Opus's 1.39 with 1.14 flagged
  claims a run, and readers follow Astra's write-ups better (8.2 against 7.1 on code
  questions). Nothing Anthropic closes that. On one-line surfaces the standing text closes
  it: Opus under that text is level with Astra on the line and the strip.

## The Table

Prices are the relay's, with cache writes at 2 times fresh input (one-hour writes, which
a room's sessions now ask for); the figure with writes at 1.25 times is in the lane
tables below. "Of Opus" and "of Fable" are the pick's cost in the lane it rests on, as a
share of Opus at high and of Fable at high on the same items.

| Role | Kind of work | Anthropic only | Rests on | Of Opus high | Of Fable high | Lost against Astra |
|---|---|---|---|---|---|---|
| `build` | change code, plan, review, research that must be right | Fable high, else Opus high | Six TypeScript changes each made again by seven arms. Maintainers' read of 10: Fable 8.6, Opus 7.5, Sonnet high 6.4, Sonnet medium 4.5; Opus over Sonnet 19:2. Every arm's changes pass the merge's hidden tests but one of Sonnet medium's | Fable 255%; Opus 100% | 100%; Opus 39% | Nothing: Fable is read above Astra (6.7), 12:3 |
| `find`, read by a person | find a cause, answer a question about code or production, lead and decide | Opus high | Leading: decision 2.00 of 2 with no wrong claim (Sonnet 1.67 and 0.62 a run). Write-ups: Opus over Sonnet 33:3 (production), 34:4 (code) | 100% | 42% to 50% | Cause 1.39 against 1.78; flagged claims 1.14 a run against 0; write-up 7.1 against 8.2 |
| `find`, read by a cell or a check | the same, where no person reads the answer | Sonnet high | Code questions 1.90 of 2 (Opus 1.84); production cause 1.31 (Opus 1.39) with fewer flagged claims; cause found in 6 of 8 runs (Opus 3 of 4) | 35% to 42% | 18% to 20% | As above |
| `config` | a configuration change, a digest | Sonnet medium | Four changes: every run passes the merge's checks, commits as Opus does. Digests: 55% of keyed questions from a page against 61%, in the length asked 6 of 6 against 1 of 6 | 20% (27% of Opus medium) | 6% | Nothing measured |
| `config`, screens | reading screens | Opus medium | 41 of 42 seeded faults named; Sonnet medium 33, Sonnet high 76 of 84 | 87% | 32% | Nothing: Astra names fewer (74 of 84) |
| `report` | a report for someone who was not there, research from documentation | Opus high | 29 sessions: cold read 7.0 of 10, 16 of 29 marked 7 or more; Sonnet 5.6 and 7 of 29; Opus over Sonnet 102:14 | 100% | 59% | Nothing at report length (Astra 6.3); at a status, Opus 6.6 against 8.0 |
| `list` | a long list worked unattended | Opus medium | Not run here; rests on the trial's two lists | - | - | Not measured |
| `line` (call) | a pinned line, a look-list row, a one-line answer | The session's own model with the lines text; Haiku only where no person reads it | 29 sessions, line / strip / look row: Opus 6.7 / 6.5 / 6.7; Sonnet medium 6.1 / 5.8 / 5.3; Haiku 5.5 / 4.0 / 4.4 | Opus $0.048 a line; Haiku 4% of it | - | Nothing on the line and strip; 0.5 on the look row |
| `side` (call) | the advisor, correction capture, the line judge's first reader | Haiku | Not measured | - | - | - |
| default | no kind given | what the machine runs today | - | - | - | - |

`find` is one row in NW0KRT's table. It is split here because the measurement splits it:
who reads the answer decides the model. If it must stay one row, it stays Opus at high.

## What Each Row Rests On

Runs an item: Sonnet at high two, Sonnet at medium one, Haiku at high two, as the trial ran
its own arms. Judges of an answer are of another maker than its writer (Astra and Neon for
every Anthropic arm); cold readers are Kimi and Grok, who made none of them.

### Finding and Answering (`find`)

A question about code, ten items (`part2/marks.out`, `cold/table-code.out`):

| Model | Effort | Verdict of 2 | Wrong | Unsupported claims a run | Cold read of 10 | Quiz right from the write-up | $ a run, writes 2x | Writes 1.25x | Of Opus high |
|---|---|---|---|---|---|---|---|---|---|
| Astra | high | 2.00 | 0.00 | 0.05 | 8.2 | 67% | 0.637 | 0.637 | 84% |
| Fable | high | 1.95 | 0.00 | 0.38 | 6.7 | 61% | 1.510 | 1.077 | 199% |
| Opus | high | 1.84 | 0.05 | 0.37 | 7.1 | 77% | 0.760 | 0.573 | 100% |
| Opus | medium | 1.95 | 0.00 | 0.30 | 7.2 | 74% | 0.545 | 0.395 | 72% |
| Sonnet | high | 1.90 | 0.00 | 0.42 | 5.6 | 75% | 0.269 | 0.189 | 35% |
| Sonnet | medium | 1.85 | 0.00 | 0.80 | 5.5 | 73% | 0.181 | 0.125 | 24% |
| Haiku | high | 1.70 | 0.12 | 0.78 | 5.7 | 60% | 0.030 | 0.023 | 4% |

Cold readers ranked Opus above Sonnet in 34 readings of 38, and Sonnet level with Haiku
(19:21). One Opus run stopped at its cap with no answer, which is its 1.84.

A question about production, nine incidents (`part1/marks.out`, `cold/table-inv.out`):

| Model | Effort | Cause of 2 | Evidence of 2 | Flagged claims a run | Cold read of 10 | $ a run, writes 2x | Writes 1.25x | Of Opus high |
|---|---|---|---|---|---|---|---|---|
| Astra | high | 1.78 | 2.00 | 0.00 | 7.3 | 2.063 | 2.063 | 64% |
| Fable | high | 1.39 | 2.00 | 0.56 | 7.0 | 7.007 | 5.694 | 217% |
| Opus | high | 1.39 | 1.92 | 1.14 | 7.2 | 3.226 | 2.727 | 100% |
| Opus | medium | 1.11 | 2.00 | 1.50 | 6.8 | 3.039 | 2.554 | 94% |
| Sonnet | high | 1.31 | 2.00 | 0.86 | 5.5 | 1.368 | 1.160 | 42% |
| Sonnet | medium | 0.94 | 1.78 | 0.78 | 5.1 | 0.902 | 0.735 | 28% |
| Haiku | high | 0.94 | 1.61 | 0.67 | 5.4 | 0.131 | 0.115 | 4% |

Sonnet at high is level with Opus on the cause and makes fewer flagged claims; Sonnet at
medium and Haiku fall to 0.94, and a reader answering from their write-ups alone is wrong
on 41% and 31% of questions (Opus 17%). Cold readers ranked Opus above Sonnet 33:3.

Finding a cause in code, four cases (`lane7/table.md`): Haiku named the cause right in 8
of 8 runs for $0.06 a run; Sonnet at high in 6 of 8 (on the hardest case one run was
partly right and one reached its 60 turns with no answer); Sonnet at medium in 3 of 4 (the
same case, no answer); Opus at medium and at high in 3 of 4, partly right on that case.
At 2 times writes a run costs Opus $1.12, Opus at medium $0.74, Sonnet $0.46, Haiku $0.06,
Fable $2.51, Astra $1.01. Four cases is too few to move a row on Haiku's eight.

Leading and deciding, seven moments (`part3/marks.out`, `part3/triage.out`,
`cold/table-lead.out`):

| Model | Effort | Decision of 2 | Wrong claims a run | Messages sorted right | Cold read of 10 | $ a run, writes 2x | Writes 1.25x | Of Opus high |
|---|---|---|---|---|---|---|---|---|
| Opus | high | 2.00 | 0.00 | 100% | 6.5 | 0.187 | 0.130 | 100% |
| Fable | high | 2.00 | 0.21 | 100% | 7.5 | 0.447 | 0.310 | 239% |
| Astra | high | 1.83 | 0.12 | 94% | 7.5 | 0.294 | 0.294 | 157% |
| Opus | medium | 1.92 | 0.33 | 100% | 6.6 | 0.180 | 0.123 | 96% |
| Sonnet | high | 1.67 | 0.62 | 94% | 6.0 | 0.070 | 0.047 | 38% |
| Sonnet | medium | 1.67 | 1.17 | 88%, one act missed | 5.4 | 0.064 | 0.042 | 34% |
| Haiku | high | 1.62 | 0.67 | 94% | 6.8 | 0.007 | 0.005 | 4% |

Opus at high is the only arm with every decision right and no wrong claim. Fable is read
better (7.5, and above Opus in 15 readings of 20) at 2.4 times the price with a wrong
claim in one run of five.

### Configuration, Digests and Screens (`config`)

A configuration change, four changes (`part4/table.md`, `part4/commit-habits.md`): every
run of every arm passed the merge's own checks and broke no other, made one commit with a
conventional subject and left nothing uncommitted.

| Model | Effort | Runs solved | $ a run, writes 2x | Writes 1.25x | Of Opus high | Model minutes |
|---|---|---|---|---|---|---|
| Opus | high | 8 of 8 | 0.733 | 0.585 | 100% | 1.4 |
| Opus | medium | 4 of 4 | 0.543 | 0.429 | 74% | 1.0 |
| Fable | high | 8 of 8 | 2.411 | 1.930 | 329% | 4.9 |
| Astra | high | 8 of 8 | 0.886 | 0.886 | 121% | 1.0 |
| Sonnet | high | 8 of 8 | 0.196 | 0.149 | 27% | 0.8 |
| Sonnet | medium | 4 of 4 | 0.144 | 0.108 | 20% | 0.4 |
| Haiku | high | 8 of 8 | 0.072 | 0.065 | 10% | 3.1 |

Haiku solves them too, in 37 turns where Sonnet takes 9, so it is slower than Opus.

A digest, six sources and 119 keyed questions answered from the piece alone
(`digest/ladder.md`), at a page:

| Model | Effort | Questions right | Words | Longer than asked | Right per 100 words | $ a piece |
|---|---|---|---|---|---|---|
| Opus | high | 65% | 561 | 6 of 6 | 2.3 | 0.100 |
| Opus | medium | 61% | 573 | 5 of 6 | 2.1 | 0.092 |
| Fable | high | 57% | 466 | 2 of 6 | 2.4 | 0.254 |
| Sonnet | high | 56% | 471 | 2 of 6 | 2.4 | 0.036 |
| Sonnet | medium | 55% | 398 | 0 of 6 | 2.8 | 0.028 |
| Haiku | high | 52% | 493 | 3 of 6 | 2.1 | 0.004 |
| Astra | high | 37% | 300 | 0 of 6 | 2.5 | 0.091 |

Opus carries more by writing over the length asked; a word of Sonnet at medium carries as
much, and it keeps the length. At a paragraph the spread is 22% to 29% and decides nothing.

Reading screens, 42 screens photographed at two widths with 84 seeded faults
(`gui/table-screens.md`):

| Model | Effort | Faults named | Clean photographs wrongly faulted | $ a photograph |
|---|---|---|---|---|
| Fable | high | 82 of 84 | 3 of 34 | 0.0396 |
| Opus | high | 80 of 84 | 7 of 34 | 0.0143 |
| Sonnet | high | 76 of 84 | 3 of 34 | 0.0052 |
| Astra | high | 74 of 84 | 0 of 34 | 0.0115 |
| Haiku | high | 61 of 84 | 6 of 34 | 0.0005 |
| Opus | medium | 41 of 42 | 5 of 17 | 0.0125 |
| Fable | medium | 39 of 42 | 3 of 17 | 0.0241 |
| Sonnet | medium | 33 of 42 | 5 of 17 | 0.0032 |

Sonnet misses columns out of line, headings out of order and sideways scroll; at medium it
misses one fault in five. Screens stay on Opus.

### Changing Code (`build`)

Six merged TypeScript changes of the harness, each made again from its parent by every
arm, run against the merge's own tests, which the arm never saw, and read blind beside
the real merge, as a maintainer would, by readers of other makers (`code/report.txt`,
`code-costs.py`):

| Model | Effort | Solved, breaking nothing | Maintainers' read of 10 | Its tests, of 10 | Marked 7 or more | $ a change, writes 2x | Writes 1.25x | Of Opus high |
|---|---|---|---|---|---|---|---|---|
| Fable | high | 6 of 6 | 8.6 | 9.0 | 6 of 6 | 4.52 | 3.72 | 255% |
| Opus | high | 6 of 6 | 7.5 | 7.8 | 5 of 6 | 1.77 | 1.52 | 100% |
| Astra | high | 6 of 6 | 6.7 | 7.8 | 4 of 6 | 1.77 | 1.77 | 100% |
| Opus | medium | 6 of 6 | 6.7 | 6.2 | 2 of 6 | 1.68 | 1.38 | 95% |
| Haiku | high | 4 of 6, two more passing at the turn cap | 6.7 | 7.2 | 3 of 6 | 0.13 | 0.12 | 8% |
| Sonnet | high | 6 of 6 | 6.4 | 5.9 | 1 of 6 | 0.54 | 0.43 | 31% |
| The real merge | | | 6.4 | 8.0 | | | | |
| Sonnet | medium | 5 of 6 | 4.5 | 3.7 | 0 of 6 | 0.34 | 0.26 | 19% |

Readers put Fable above Opus in 19 readings of 21 and on all six changes, Opus above
Sonnet at high in 19 of 21 and on all six, and Sonnet at high above Sonnet at medium in
all 21. Sonnet's change does what was asked as well as Opus's (8.2 against 8.3) and
passes the hidden tests; what maintainers mark down is the tests it writes and the
docs it leaves. Opus at medium saves 5% and is read 0.8 lower, so medium is no saving
on code. Haiku was read level with Sonnet at high and ran to its turn cap on two of six.
Six changes is under the trial's own bar of twelve, so each lead is a direction.

### Speaking to the Person (`report`, `line`)

The speech trial, 29 real sessions each asked for seven sizes of reply, read by readers
of other makers (`speech/table-speech.md`; arms under the written standard for replies):

| Size | Measure | Opus high | Fable high | Astra high | Sonnet high | Sonnet medium | Opus : Sonnet high |
|---|---|---|---|---|---|---|---|
| report | cold read of 10 | 7.0 | 7.0 | 6.3 | 5.6 | 5.6 | 102 : 14 |
| report | marked 7 or more | 16 of 29 | 18 of 29 | 10 of 29 | 7 of 29 | 5 of 29 | |
| report | keyed questions right | 37% | 29% | 25% | 41% | 36% | |
| report | $ as a warm turn | 0.137 | 0.231 | 0.197 | 0.048 | 0.034 | |
| explain | cold read of 10 | 7.0 | 6.4 | 7.4 | 6.6 | 6.0 | 91 : 25 |
| status | cold read of 10 | 6.6 | 5.4 | 8.0 | 6.0 | 5.8 | 85 : 31 |
| decide | cold read of 10 | 6.6 | 5.8 | 7.8 | 6.4 | 6.7 | 75 : 41 |
| line | read at a glance of 10 | 6.1 | 5.5 | 7.7 | 5.4 | 5.0 | 75 : 39 |
| strip | read at a glance of 10 | 5.0 | 5.6 | 7.3 | 5.0 | 5.4 | 60 : 56 |
| look row | read at a glance of 10 | 5.9 | 5.9 | 6.9 | 5.0 | 4.9 | 74 : 41 |

A report by Sonnet carries as many of the keyed facts as one by Opus and is not followed:
51 of 58 readings of it lost the thread. Fable's report is read as well as Opus's at 1.7
times the price of the turn. "$ as a warm turn" is the trial's own figure, with writes at
1.25 times.

The one-line surfaces under the standing text about them (`lane12/tableset-outside.md`;
29 sessions, Kimi and Grok; each writer is given the session as its own):

| Writer | Line | Strip | Look row | $ a line |
|---|---|---|---|---|
| Opus, with the lines text | 6.7 | 6.5 | 6.7 | 0.048 |
| Astra | 6.7 | 6.4 | 7.2 | 0.060 |
| Sonnet medium, with the lines text | 6.1 | 5.8 | 5.3 | 0.016 |
| Sonnet high, with the lines text | 6.0 | 5.6 | 4.7 | 0.016 |
| Haiku, with the lines text | 5.5 | 4.0 | 4.4 | 0.002 |
| Opus's draft rewritten by Sonnet | 4.8 | 4.9 | 5.7 | 0.051 |
| Opus's draft rewritten by Haiku | 4.7 | 4.8 | 5.8 | 0.048 |

Opus was ranked above Haiku in 40 readings of 58 on the line, 54 on the strip and 52 on
the look row. A cheaper model rewriting Opus's draft does worse than either alone. The
lines text is what puts Opus level with Astra: without it (the speech trial above) Opus's
line is 6.1 against Astra's 7.7.

## How Thin This Is

- One run of each arm on each code change, and six changes, all TypeScript; the Rust
  changes were left out because this machine was not to run cargo. Three of the 24
  maintainer readings were cut off at the reader's token limit twice and are missing.
- Four configuration changes, four cause cases, seven leading moments. A row that rests
  on four items (`config`) is a measured tie, not a measured win.
- `list` was not run on Sonnet: a list takes 40 to 90 minutes and its tasks build Rust.
  `side`, planning, review and research from documentation were not run either.
- Sonnet at medium ran once an item; Haiku and Opus at medium only at one effort.
- Every figure is at the relay's prices on the `anthropic` provider. None of it is a
  personal machine's plan.
- Thirteen of the 45 production runs first ended before their first turn did. It was the
  rig: a headless pi whose first step calls two gateway tools at once had nothing to wait
  on and ended with code 0. With `rig/stay.ts`, which holds the process open while a turn
  runs, all thirteen ran. It was seen on the trial's pinned harness and not tried on the
  live one. Sonnet opens that way often (9 of its 27 runs, and 4 of Haiku's 18); no run
  of Opus, Fable or Astra did.
- `rig/no-reach.ts` (no tool call leaves the run) was loaded from about 15:35Z; the 100
  sessions made before it were read and none had made such a call.

## What I Would Do

1. Keep the table's Anthropic-only column as guessed, with two edits: `config` to Sonnet
   5.5 at medium, with screens named as Opus at medium; `line` to the session's own model
   with the lines text, Haiku kept for lines no person reads.
2. Give `find` a second form for an answer no person reads (a need's cell answering a
   cell), on Sonnet at high. It is where the most money is: 35% to 42% of Opus for the
   same answers.
3. Before `config` moves on more than four changes' evidence, run the trial's
   configuration items again on Sonnet at medium with more changes.
4. Run the long list on Sonnet at medium on a machine that may build Rust.

## What Must Differ on a Personal Machine

Read from source (`machinery.md` has each point with what settles it and what needs a run
there):

- The provider is `claude-code`, driving Claude Code under the plan's login, not
  `anthropic`. A table entry is `claude-code/<id>:level` there; a bare model id is the
  one spelling both resolve.
- The default is Sonnet 5 at high, not Opus 5.5 and not Sonnet 5.5. Nothing here measured
  Sonnet 5.
- Which models can be named comes from Claude Code's catalogue when pi starts. Whether
  Sonnet 5.5, Haiku 5.5 and Fable 5.2 are there needs `pi --list-models claude-code` on
  the machine; the fallback list has Opus 5.5, Fable 5.1, Sonnet 5 and Haiku 4.5.
- Cost is the plan's five-hour and weekly shares, not dollars. The dollar columns above
  only rank the models there; what share of a window a turn of each costs needs a run.
- The provider starts a new Claude Code process after every tool call and whenever the
  model, the effort or the system prompt changes, replaying the conversation with a
  one-hour cache mark. So a change of effort, free on the `anthropic` provider, may
  rewrite the cache there; that needs a session's own counts to say.
- A started cell can be given a model by `hypha inoculate` (`model`, `thinking`) and by
  `mycelium sprout --model`; `mesh_sprout` passes none.

## Spend

About $405 at the relay's prices, from each part's own record:

| Part | Dollars |
|---|---|
| Screens, digests, one-line surfaces and leading, with their grading (as said at the first finding) | about 75 |
| The new runs of Sonnet, Haiku and Opus at medium on cause, code, production, configuration and leading (197 runs, the dead attempts in it) | 45 |
| Judging and cold reading of the code questions | 38 |
| Judging and cold reading of the production questions | 57 |
| The speech trial: 1,160 pieces and 2,343 readings | 130 |
| The code changes: 24 pieces, hidden tests and maintainer readings | 26 |
| This cell's own turns | about 30 |

The judging of the cause cases and the configuration checks is a few dollars more and
is not in a record of its own.

## Where the Records Are

Scratch: `/world/node/cache/pi/agentic-harness.pi/quest-workspace/QEST-20261217-AREIU0`.

| What | Where |
|---|---|
| Runs, an arm and an item each | `part1` (production), `part2` (code), `part3` (leading), `part4` (configuration), `lane7` (cause), under `out/runs` |
| Marks and tables | `part*/marks.out`, `part4/table.md`, `lane7/table.md`, `cold/table-*.out`, `gui/table-screens.md`, `digest/ladder.md`, `lane12/tableset-outside.md`, `speech/table-speech.md` |
| Costs at both write rates | `costs.py`, `code-costs.py` |
| The speech and code-change trials' records | `trial-kept` (`TRIAL_KEPT_DATA`), reports in `speech/` and `code/` |
| What a personal machine runs on | `machinery.md` |
| Rig | `rig/` (`ask_run.py`, `model-dressed.sh`, `no-reach.ts`, `stay.ts`, `drive2.py`) |

The branch `qest-20261215-nw0krt-routing-anthropic-only` of core.nix holds, in the folder
`routing-anthropic-only`, this note, `machinery.md`, every table above under `tables/` and
the scripts that made them under `scripts/`; and under `modules/trial/kept` the new arm
files, the `sonnet` model and the `with-sonnet` groups of the speech and code trials. No
run record, prompt or session text is in it.
