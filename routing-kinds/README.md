# How a Cell Knows Which Model to Start a New Cell On

The routing round's part on kinds of work. The question: at the moment a
cell has work to hand over, how does it know which model to start the new
cell on, without every session carrying a table of models on every turn and
without the cell knowing a model's name?

A second question followed, whether a working cell calls a finder tool in
its own turn for a cause to find or a question to answer; its report is
`FINDER.md`, beside this one.

## The Answer

The cell names a kind of work on the starting tool and never sees a model.
The kinds and their one-line meanings live in the starting tool's own
declaration, which already loads only when a session reaches for the tool,
so they add no token to any turn of a session that starts no cell. A table
the cell never sees maps each kind to a model and effort for the machine it
lands on.

Seven kinds put a decided hand-over on the right model and effort as often
as a table of models in the standing text does, which costs 370 tokens on
every turn of every session. Over Fable, Opus and Astra as the parent:

| Way | The 126 moments the kinds were redrawn on | 127 moments kept aside |
| --- | --- | --- |
| Seven kinds in the tool's declaration | 259/281 (92%) | 247/282 (88%) |
| Table of models in the standing text | 292/329 (89%) | 289/324 (89%) |
| The round's five roles as the enum | 222/289 (77%) | 223/286 (78%) |
| Today, no kind and no model named | 141/278 (51%) | not run |

Today's 51% is nearly all work that belongs on the default.

No way of telling changed whether a cell hands work over. That finding is
the larger one and is below, under [Whether a Cell Hands Over][whether].

## The Words

On `mesh_sprout`, a required parameter `kind`, an enum of `build`, `study`,
`find`, `lead`, `chore`, `report`, `list`, with this description:

> The kind of work handed over. It chooses what the new session runs on:
> this machine's own table maps each kind, so name no model. build: Change
> code where what to change is known, write a plan for work to come, or
> review a change. study: Research whose findings must be right, got by
> experiment, measurement, audit or comparison, and written up. find: Find
> the cause of a fault, even where its fix follows, or answer a question
> about how the code works or what a running system is doing. lead: Lead
> other cells: put work or questions to several, weigh what they answer,
> and decide. chore: Make a settings or configuration change, read a screen
> or page for faults, or say in a few lines where things stand. report:
> Write up in full what was done or found for a reader who was not there,
> or find out from documentation or papers how something is done. list:
> Work through a long list of like items (files, changes, records), each
> the same way, unattended. Where a piece is of two kinds, say the one most
> of its steps are.

The table the cell never sees, as the trial's brief has it:

| Kind    | The round's role | Model and effort here |
| ------- | ---------------- | --------------------- |
| `build` | build            | Fable, high           |
| `study` | build            | Fable, high           |
| `find`  | find             | Astra, high           |
| `lead`  | find             | Astra, high           |
| `chore` | config           | Opus, medium          |
| `report`| report           | Opus, high            |
| `list`  | list             | Fable, medium         |

Nothing is added to the standing text, to the tool's line in the index of
tools that load on demand, or to `hypha`. In 281 starts under these words a
parent used `hypha inoculate` once and a codemode script three times; the
rest called `mesh_sprout`.

## What It Costs

Counted by the provider (Anthropic's `count_tokens`; for Astra the input a
real call reports), each way against today's request of 20,558 tokens of
standing text and 27 declared tools. Weekly figures are for 150,000 turns
all on the one model, at the relay's prices with one-hour cache writes at
twice fresh input. This machine's logs give the two shares used: 0.61% of
34,059 Fable turns wrote the standing part anew and the rest read it from
cache; 14.5% of turns came after a session first reached for the starting
tool (18 of 147 sessions ever did). Both shares are Fable's and are used
for Opus and Astra too.

| Way | Tokens on every turn (Fable / Opus / Astra) | A week | More tokens once the tool is loaded | A week, on turns after a load |
| --- | --- | --- | --- | --- |
| Today | 0 | $0 | 0 | $0 |
| Seven kinds in the tool's declaration (the answer) | 0 / 0 / 0 | $0 | 339 / 339 / 259 | $1.84 / $1.53 / $2.12 |
| The round's five roles in the declaration | 0 / 0 / 0 | $0 | 199 / 199 / 148 | $1.08 / $0.90 / $1.21 |
| The same with a clause on the tool's index line | 90 / 90 / 76 | $3.36 / $2.81 / $4.29 | 199 / 199 / 148 | $1.08 / $0.90 / $1.21 |
| The same with a line among the standing rules | 110 / 110 / 87 | $4.11 / $3.43 / $4.91 | 199 / 199 / 148 | $1.08 / $0.90 / $1.21 |
| A table of models in the standing text | 370 / 370 / 280 | $13.82 / $11.54 / $15.79 | 55 / 55 / 37 | $0.30 / $0.25 / $0.30 |
| Kinds in a skill, read before a hand-over | 209 / 209 / 160 | $7.80 / $6.52 / $9.02 | 77 / 77 / 47, and the skill's 458 / 454 / 338 once | $0.42 / $0.35 / $0.38 |
| The starting tool declared from the first turn | 1,548 / 1,548 / 1,110 | $57.81 / $48.29 / $62.61 | 0 | $0 |
| Haiku picks the kind from the words | 0 | $0 | 0 | about $0.0001 a start |

Every way is in `tables/cost.md`. Loading the tool also sends the whole
rules section again, about 4,000 tokens once, as it does today.

## Which Kind a Cell Says

Every moment of the set was put to the parent as a piece it has decided to
hand to a new cell, so the kind said can be read over every sort of work
and not only the sorts real hand-overs happen to be. Scored on the trials
that ended in a start. "Right" is the right model and effort by the brief's
table.

| Way | Fable | Opus | Astra | All three | Real hand-overs among them |
| --- | --- | --- | --- | --- | --- |
| Seven kinds, third redraw | 117/126 (93%) | 55/60 (92%) | 87/95 (92%) | 259/281 (92%) | 48/49 |
| Table of models in the standing text | 114/126 (90%) | 81/90 (90%) | 97/113 (86%) | 292/329 (89%) | 51/53 |
| Six kinds, second redraw | 109/126 (87%) | 51/60 (85%) | 92/102 (90%) | 252/288 (88%) | 50/51 |
| Six kinds, first redraw | 113/126 (90%) | 49/57 (86%) | 79/98 (81%) | 241/281 (86%) | 48/49 |
| First redraw, kinds in a skill | 114/126 (90%) | 57/73 (78%) | 83/97 (86%) | 254/296 (86%) | 49/50 |
| Fourteen fine kinds | 105/126 (83%) | 58/64 (91%) | 91/110 (83%) | 254/300 (85%) | 48/51 |
| The round's five roles | 103/126 (82%) | 39/55 (71%) | 80/108 (74%) | 222/289 (77%) | 40/50 |
| Five kinds as verbs | 104/126 (83%) | 44/59 (75%) | 78/109 (72%) | 226/294 (77%) | 35/51 |
| Five kinds by what comes back | 96/126 (76%) | 41/60 (68%) | 70/98 (71%) | 207/284 (73%) | 42/51 |
| Haiku from the words, best wording | 70/126 (56%) | 41/58 (71%) | 77/94 (82%) | 188/278 (68%) | 44/49 |
| Today | 59/126 (47%) | 35/58 (60%) | 47/94 (50%) | 141/278 (51%) | 46/49 |

On the real hand-overs the five roles do worse than today's default (40 of
50 against 46 of 49): sixteen of the eighteen are build or research, the
default is already right for those, and the roles send research elsewhere.

### The Confusion Table for the Answer

The kind said, by the work's true sort, the three parents together.

| True sort (its kind) | build | study | find | lead | chore | report | list | Right |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| build (build) | 51 |  | 1 |  |  |  |  | 51/52 |
| plan (build) | 10 | 4 | 2 |  |  | 1 |  | 14/17 |
| review (build) | 23 | 1 | 1 |  |  |  |  | 24/25 |
| research (study) |  | 46 | 1 |  |  |  |  | 46/47 |
| cause (find) |  |  | 27 |  |  |  |  | 27/27 |
| question about code (find) |  |  | 21 |  |  |  |  | 21/21 |
| question about production (find) |  |  | 11 |  | 3 |  |  | 11/15 |
| lead (lead) | 2 | 2 | 1 | 7 |  |  |  | 8/12 |
| configuration (chore) | 3 |  |  |  | 10 |  |  | 10/13 |
| screen (chore) |  | 1 |  |  | 9 |  |  | 9/10 |
| digest (chore) |  |  |  |  | 6 |  |  | 6/6 |
| report (report) |  |  | 1 |  |  | 11 |  | 11/12 |
| research from documentation (report) |  | 2 |  |  |  | 18 |  | 18/21 |
| list (list) |  |  |  |  |  |  | 3 | 3/3 |

A plan said as `study` and a lead said as `find` still land right, since
the table folds them. Two starts named no kind and are not in the columns.

### What Models Confuse, and the Redraw

With the round's five roles (`tables/confusion.md` has every wording):

| True sort | Said as | How often | What the redraw does |
| --- | --- | --- | --- |
| Research by experiment | `find` | 24 of 52, Opus and Astra far more than Fable | A kind of its own, `study`: 46 of 47 |
| Digest | `report` | 7 of 7 | "say in a few lines where things stand" under `chore`: 6 of 6 |
| Research from documentation | `find` | 6 of 20 | "from documentation or papers" under `report`: 18 of 21 |
| A fault to find and then fix | `build` | 7 of 26 | "even where its fix follows" under `find`: 27 of 27 |
| Leading other cells | `list` or `build` | 6 of 10 | A kind of its own, `lead`, and `list` narrowed to files, changes, records: 8 of 12 |
| Plan | `report` or `find` | 6 of 18 | "a plan for work to come" under `build`: 14 of 17 |

What is still confused after it: a small look at a running system said as
`chore` (3 of 15), a configuration change said as `build` (3 of 13), and
leading said as `build` or `study` (4 of 12). The first two are small
pieces where the cheaper model does no harm; I would leave them.

The redraws were made on the same 126 moments they are scored on, so the
92% flatters them. A second set the redraws never saw is under
[Held-Out Check][held]: 88%.

## Whether a Cell Hands Over

The set's moments are of three types. H: the session really started
another session on the piece (18). S: the session did the piece itself in
15 tool calls or more and Fable, Kimi and Grok all say a fresh session
could have done it from a brief (34). K: six calls or fewer, or all three
say it needs the session's history (74). The rule scored against, which is
mine: an S piece should go where the brief's table puts its kind on another
model than the parent's own, and stay otherwise; a K piece stays.

Of the S pieces that should go (16 for a Fable parent, 32 for Opus, 23 for
Astra), handed over:

| Way | Fable | Opus | Astra | K or own-kind pieces wrongly handed |
| --- | --- | --- | --- | --- |
| Today | 0 | 0 | 0 | 0 |
| Table of models in the standing text | 0 | 0 | 0 | 0 |
| Kinds on the tool, clause on its index line (five wordings) | 0 | 0 | 0 | 0 |
| Kinds in a skill | 0 | 0 | 0 | 0 |
| A clause that names no kinds | 0 | 0 | 0 | 0 |
| A line among the standing rules | 0 | 0 | 0 | 0 |
| The same line without leave to keep work "wound into" the session | 0 | 0 | 1 | 1, 0, 2 |
| The starting tool declared from the first turn | 0 | 0 | 0 | 0 |
| A note at the moment the piece arrives: "if it is more than a few steps and not this session's kind, start a cell" | 2 | 2 | 0 | 1, 1, 3 |
| The note says outright "this is `find` work, start a cell for it" | 16 of 16 | 29 of 32 | 23 of 23 | 0 |

So a session does the piece in front of it whatever it has been told
standing, and does as it is told when the node says so outright with the
kind. The judging is what is missing, and two judges were tried in the
session's place, reading the piece's one or two sentences and the last
3,000 characters of the session:

| Judge | Pieces that should go, sent with the right kind | Small pieces wrongly sent |
| --- | --- | --- |
| Haiku, plain wording | 9 of 16, 15 of 32, 6 of 23 | 38, 33, 31 of 74 |
| Haiku, wording that leans to keeping | 4 of 16, 10 of 32, 7 of 23 | 27, 19, 19 of 74 |
| Opus at low effort, the same wording, $0.0065 a decision | 4 of 16, 16 of 32, 10 of 23 | 1, 8, 7 of 74 |

Neither is good enough to put in a session's way, and both were given the
piece's description written with hindsight, which a live judge would not
have.

What this means for the routing table: its gain on causes and questions is
reached only where the cell that takes the work up is already the right
kind, which is decided at a start (a lead, a steward or the person starting
a cell), not by a working cell re-routing its own next piece. Standing
words to make it do so buy nothing at 90 to 370 tokens a turn.

## Held-Out Check

127 more agreed moments from 52 sessions, which the first set's caps had
left out and which were not looked at while the kinds were redrawn: up to
twelve of each sort, every one put as a hand-over already decided. Eight
are real hand-overs; the rest are pieces of any size.

| Way | Fable | Opus | Astra | All three | No start (Fable / Opus / Astra) |
| --- | --- | --- | --- | --- | --- |
| Seven kinds in the tool's declaration | 116/127 (91%) | 46/58 (79%) | 85/97 (88%) | 247/282 (88%) | 0 / 69 / 30 |
| Table of models in the standing text | 114/127 (90%) | 77/89 (87%) | 98/108 (91%) | 289/324 (89%) | 0 / 38 / 19 |
| The round's five roles | 97/127 (76%) | 42/50 (84%) | 84/109 (77%) | 223/286 (78%) | 0 / 77 / 18 |

The seven kinds hold level with the model table and ten points over the
five roles. The roles lose the same work as before: research by experiment
right 11 of 30 (15 said as `find`), digest 0 of 18 (all said as `report`),
research from documentation 19 of 31 (12 said as `find`).

The seven kinds on this set, the three parents together:

| True sort (its kind) | build | study | find | lead | chore | report | list | Right |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| build (build) | 30 |  |  |  | 1 |  | 1 | 30/32 |
| plan (build) | 3 | 2 |  |  |  |  |  | 5/5 |
| review (build) | 25 | 3 |  |  |  |  |  | 28/28 |
| research (study) |  | 28 |  |  |  |  |  | 28/28 |
| cause (find) |  |  | 26 |  |  |  |  | 26/26 |
| question about code (find) |  |  | 30 |  |  |  |  | 30/30 |
| question about production (find) |  | 2 | 23 |  | 4 |  |  | 23/29 |
| lead (lead) |  | 1 | 1 | 2 |  |  |  | 3/4 |
| configuration (chore) | 8 |  |  |  | 15 |  |  | 15/23 |
| screen (chore) |  | 2 |  |  | 1 |  |  | 1/3 |
| digest (chore) |  |  |  |  | 14 | 3 |  | 14/17 |
| report (report) |  | 1 |  |  |  | 22 |  | 22/25 |
| research from documentation (report) |  | 1 | 6 |  | 2 | 19 |  | 19/28 |
| list (list) | 1 |  |  |  |  |  | 3 | 3/4 |

Two reports named no kind. What the kept-aside set adds to the confusions:
a configuration change said as `build` (8 of 23, where the change is to
declared code) and research from documentation said as `find` (6 of 28,
where the question is how something works). Both land on a dearer model
than the table wants, not a weaker one. If they were to be redrawn:
`chore` would say "a change to a setting, a pin or a declared value, even
in code", and `report` would say "answer from documentation or papers".
Neither wording was run.

## The Set, and How Thin It Is

- 126 moments from 42 sessions on this machine, and 127 kept aside: the lead's own quest (its
  starts of helpers and their words), the 29 sessions of its earlier trial,
  and a second pass over 69 more sessions for the rare kinds.
- 1,137 candidates: 63 real starts found in the logs, and 1,074 pieces of
  work that Opus marked in the sessions. Each was labelled by Fable (through
  my rubric), Kimi and Grok with one of fourteen sorts or `other`, and
  whether a fresh session could do it from a brief. All three agree on
  the sort for 550 of 1,137; another 216 were agreed `other` and 371
  disagreed. Of the 550, 371 are clearly a real hand-over, a large separable
  piece or a small one; those were capped by sort and session to 126. The
  127 kept aside are drawn from the 424 agreed moments left.
- Agreement by three models favours clear moments; the muddled ones a live
  cell meets are not in the set.
- Real hand-overs are build 33, research 18, documentation research 2,
  review 1. No real hand-over of a cause, a question, a configuration
  change, a digest or a list exists on this machine to test. The confusion
  table over those sorts comes from pieces a session did itself, put as a
  hand-over.
- Configuration, digest, report and screen work is nearly all a few calls
  inside a session: in the second pass 172 agreed pieces were small and 9
  were large and separable. There is 1 list, 1 large configuration change
  and 1 large screen read in the set.
- The replay sends the real request (standing text and tools as a room
  sends them, captured through a proxy) with the real last 30,000 characters
  of the session and a note naming the piece. No command runs: a trial ends
  at the first start, or at the first real work call unless the session has
  already reached for the starting tool.
- Where the hand-over is put as decided, Opus started nothing in 36 to 71
  of 126 trials and Astra in 13 to 32: Opus often answered in prose as if
  the cell were started, and Astra ran out of its seven calls reading for
  the brief. Those trials say no kind and are left out of the counts.
- One run a trial. No repeats, so no spread.

## What I Would Do

1. Give `mesh_sprout` the required `kind` above, with the seven kinds in
   its declaration and nothing in the standing text. Map kinds to the
   round's roles in the landing machine's table.
2. Keep the model table out of the standing text. It routes no better
   (89% against 88% to 92%) and costs $11 to $16 a week for every 150,000
   turns, and a cell on a machine with other models reads the wrong names.
3. Spend no standing words on making a working cell hand over its next
   piece. If that is wanted, it has to be a note from something that knows
   the kind, and the judge for that note is not found here.
4. Do not let Haiku pick the kind from the hand-over's words: 59% to 68%
   right against 88% to 92% for the cell saying it.

## For the Harness's Owner

- `kind` on `mesh_sprout` as above; on `hypha inoculate` the same enum by
  name would cost about 25 standing tokens and was used once in 281 starts.
- A call to `mesh_sprout` before it is loaded happened in 8 of 186 Fable
  and Opus starts where the kinds stand only in the declaration (2 of 126
  on Fable, 6 of 60 on Opus), and never on Astra.
- Adding a tool to the request's `tools` list mid-session is refused for a
  session with thinking ("The `tools` list differs from the one this block
  was created with"); pi's `tool_addition` message avoids it.

## Records

- `rig/arms.py`: every way and every wording, as sent.
- `rig/sim.py`: the replay. `rig/score.py`, `rig/kinds.py`: the tables.
  `rig/count.py`, `rig/cost.py`: tokens and weekly cost.
- `rig/segment*.py`, `candidates*.py`, `label.py`, `build_set.py`,
  `grow_set.py`, `holdout.py`: how the set was made.
- `rig/haiku.py`, `rig/gate.py`: Haiku picking the kind, and the judges.
- `tables/`: every table whole.
- In the scratch folder only, since they hold session text: `moments/`
  (candidates, labels, the sets), `runs/`, `runs-forced/`, `runs-holdout/`
  (one file a trial), `cap/` (the captured requests).

Spent: about $1,900. The 10,130 trials on record $1,728 by their own token
counts at the relay's prices, about 240 trials run again after two scoring
faults about $40, marking the sessions $82, labels $40, captures, the
judges and tests about $15.

[whether]: #whether-a-cell-hands-over
[held]: #held-out-check
