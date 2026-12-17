---
name: trial
description: >
  Compare models, efforts or standing instructions on real work with the
  `trial` command, and design the comparison so it isn't fooled. Use when
  asked which model, effort or instruction is better at something, whether a
  change to a prompt or a standard helps, to evaluate or benchmark writing,
  replies or explanations, to set up readers or judges for model output, or
  to read a trial's tables and say how far they can be trusted.
---

# trial

`trial` runs a comparison declared in a folder: each **arm** (a model at an
effort, with what it is given besides) makes a **piece** of each **item**
(real material and a line of the person's), and each **measure** reads the
pieces. Its guide draws the folder and the records
(`modules/trial/README.md` in core.nix); this says how to design one whose
answer can be trusted, and how to read it.

## The Commands

```bash
trial new DIR                 # a small trial to fill in, each key explained in place
trial check DIR               # everything wrong with it, what it argued, what a run would make
trial run DIR --dry-run       # how many pieces, keys and readings a run would make
trial run DIR                 # make what is missing; run again to fill what was set aside
trial run DIR --usd-most 25   # start nothing more once this run has spent that much
trial run DIR --group NAME    # only what one group's tables rest on, as for a new model
trial adopt DIR               # take records another program laid there as the trial's own
trial status DIR              # made and missing, and dollars on pieces, keys and readings
trial report DIR              # the tables; --format markdown to quote, --json for rows as facts
trial report DIR --rung R --group G   # one cell's tables, of a trial with many
trial export DIR --into OUT   # a blind set of pairs for the person to pick from
trial pick DIR --from FILE    # keep their picks; with no --from, asks at the terminal
trial publish DIR --into OUT  # the report and the declaration, nothing private
```

From a checkout of core.nix with no install, `python3 modules/trial/trial.py`
is the same command, on Python 3.11 or later. A run is resumable: it makes
only records that are missing, and a call that failed, was cut off at its
limit of tokens or answered what couldn't be read is set aside with why, never
counted, and made again by the next run. A piece made again takes every
reading of the old one with it: they are stale, left out of the tables, and
the next run makes them anew. Exit 75 means the machine was too loaded for a
session, or another run holds the folder: run it again. Nothing here names a
model: write `models.toml`
from what the machine can reach, with each model's maker and its prices for
fresh input, output, cache read and cache write.

When a model arrives, don't design a trial: two stand whole in the command's
own folder, `modules/trial/lanes/` in core.nix, one of how models speak to
the person and one of how they change code, and `lanes/new-model.md` there
says the few lines to add and the commands to run.

## Designing One That Isn't Fooled

Write the question, the primary measure and when the trial stops before
anything is read. They are kept with the first reading, and a report says so
when they change after: a measure chosen once the tables are seen proves
nothing.

**Use real material, and enough of it.** An item is something that really
happened: a session up to the point the person wrote, a thread, a source and
a brief. Say where each came from in `from`. The item is what a result rests
on, not the reading: forty readings of six sessions are six looks at the
arms. Under twelve items a cell every table says THIN, and with six only a
sweep of all six rules out a coin toss. Six is a first look; twelve or more
is a finding.

**Give a reader only what the real reader would hold.** Anything the person
reads is read cold: their line and the piece, nothing else. A reader that also
holds the evidence rewards dense text only a holder of the evidence can
decode, and has put the hardest reply to follow first. That is the default,
and a measure leaves it only by saying why under `[measure.argued]`. Whether a
piece is true is a separate question with a separate measure, `truth`, whose
reader does hold the context; its table is never mixed with the cold ones.

**Keep a maker from judging itself.** Pick readers from makers that wrote no
arm. Where one must share a maker with an arm, its readings of that maker's
pieces are dropped and it decides no pair with that maker on a side; `trial
check` refuses a panel that would leave a piece or a pair with nobody to
judge it. A piece really written at the time (`[real]`) names its maker too.

**Read both orders.** Each reader meets the pieces in an order and then its
mirror. A verdict that flips with the order is a tie. The readers' table says
how often each put the first piece shown first and how often it flipped: a
reader flagged there is telling you about itself, not the arms.

**Measure what got across beside what was liked.** A panel says which piece
a reader would rather read. A quiz says what a reader holding only the piece
could answer of what the person most needed. They disagree often: the
easiest reply can be the thinnest. Report both and never fold them into one
number. Counts (length, first paragraph, words a sentence, ids and paths a
hundred words, lines in lists) need no reader and explain the other two.

**Ask for checks before marks.** A yes-or-no check a reader can observe ("its
first sentence answers what was asked") is steadier than a mark from one to
ten. Use marks to say where a piece is weak, pairs to say which is better.

**Repeat where an arm may differ from itself.** With `repeats = 1` a report
notes that an arm's own spread isn't seen. Two pieces an item is the least
that shows it.

**Where the work is code, let tests decide.** An arm whose `way` is `session`
works as a whole headless session in a fresh tree, under caps of turns,
dollars and minutes, and a `tests` measure runs the item's hidden tests over
what it left: the tests the real change made pass, and the ones it mustn't
break. Take an item from a merged change: its `prepare` script checks out the
parent, its `score` script lays the change's own tests over the tree and runs
them. A run stopped at its cap is not a finished one: it is tabled apart and
counts as unsolved, and one that ended by an error is set aside, not tabled
as work that failed. Pin the harness in the arm's `start` script, by the path
of one build, so every arm runs the same one. A session is scored from its
change alone, laid on the tree made anew, so `prepare` has to make the same
tree each time and `score` does any build. Don't let the answer into the
tree: a clone's history holds the merged change, so check the parent out
without it. A session runs as you do and can read what you can, so confine
it in `start` if the tests it is scored by must stay hidden from it. With
`--usd-most`, a session starts only where its own cap fits under what is
left. The guide's Sessions section says what each script is given.

**Compare cost on the same footing.** Dollars are tokens at the prices in
`models.toml`, with cache read and write priced apart. Two arms that share a
long context share a cache: the first to ask pays to write it and the next
reads it cheaply, so a cost column can show the order of asking, not the
models. Say so beside it, or give each arm a context of its own.

## Reading the Tables

Every table's title says what it rests on, as "48 readings of 6 items", and
why it is thin. Take these in order:

1. The **pairs** table of the primary measure: how many readers' verdicts and
   how many items each side won, the first side's share with its interval
   over items, the sign test, and "thin because". A pair whose interval takes
   in an even split, or whose readers split on which side wins, is not a
   result yet, whatever the count.
2. The **readers** table: a reader that leans to the first piece shown,
   flips, or lifts its own maker is discounted before anything is concluded.
3. **What got across**: the share answered right, and wrong, which is worse
   than not said; right answers a hundred words says what the length bought.
4. **Counts**, for why: a piece nine lines in ten a list reads as a log.
5. **Truth**, apart: wrong claims a piece. An arm that reads well and says
   wrong things has not won.
6. **Tests** and **runs**, for sessions: the share solved breaking nothing,
   with its interval over items, how many runs a cap stopped, what a solved
   run cost counting the runs that solved nothing, and each habit a run.
7. **Good enough** and **best in each scenario**: what a piece that will do
   costs from each arm, and who leads each scenario with "settled" or why
   not. A lead that isn't settled is a direction: say it as one.
8. **The person's picks**, once they have picked: on how many pairs each
   reader chose as they did. Trust the count over the evenly drawn pairs, and
   a reader only once it clears a coin; one that doesn't isn't their stand-in.
9. **Spend**: what the pieces cost beside what reading them cost, what is
   stale, and what was set aside and still fails.

Then read a sample yourself. Open a few pieces where the readers split and a
few where they agreed, and say whether you see what they saw. A panel that
agrees with itself is steady, which is not the same as right: only the
person's own picks say whether it reads as they do.

## Asking the Person

Ask for their picks once per trial whose answer they will act on. Run
`trial export DIR --into OUT`, then put the pairs in front of them the way
they read best: `trial pick DIR` at their terminal, or a page built from
`OUT/set.json`, which holds each pair's ask and its two pieces and no arm's
name. Twenty-four pairs is one sitting. Tell them only that each pair is two
answers to the same line and to pick the one they would rather have been
sent; never which arm is which, nor what the readers said. Feed the picks
back with `trial pick DIR --from FILE`, the `picks.json` that was laid, filled
in. Never show a model reader the person's picks as examples: a reader tuned
to them can't then be checked against them. `OUT` is as private as the
records: it keeps itself out of git, and is removed once the picks are in.
Trust a reader by its count over the evenly drawn pairs, which is the one
held against a coin, and less where the pairs come from few items.

## Publishing a Result

`trial publish DIR --into OUT` is the only way results leave a trial's folder
for a repository. It lays the report and the declaration and refuses when a
sentence of the private material is found in them. Read what it laid before
committing it all the same: the check finds copied lines, not a paraphrase,
and a `question` or a mark's meaning written from the material can carry it.
Name a file under `public` in `trial.toml` only when the whole of it holds
nothing of the person's or anybody's that wasn't already public, and write
`private = false` in an item only where the person's line in it may go out.

When you report, give the count beside every share ("5 of 6 items"), say
what is thin and why, name what was argued, and say what the trial did not
measure. Nothing private goes into git: records hold the pieces' text, and
`trial new` lays a `.gitignore` that keeps `records/` and `work/` out. An
item's context is sent to every model the trial asks, so use only models the
material may go to.

## What It Doesn't Do Yet

Nothing reads pictures. Pairs are tallied by readings and by items with a
sign test; no model is fitted over all the pairs at once, so three arms that
beat each other in a ring show as three pairs, not a ranking. A reader's
agreement with the person is a count beside a coin's chance, not a corrected
coefficient. The blind set is pages of text and a terminal prompt: a page to
pick on is the session's to build from `set.json`.
