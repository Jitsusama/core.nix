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
trial run DIR --usd-most 25   # start nothing more once that much is spent
trial status DIR              # made and missing, and dollars on pieces, keys and readings
trial report DIR              # the tables; --format markdown to quote, --json for rows as facts
```

From a checkout of core.nix with no install, `python3 modules/trial/trial.py`
is the same command. A run is resumable: it makes only records that are
missing, and a call that failed is set aside with why, never counted, and
made again by the next run. Nothing here names a model: write `models.toml`
from what the machine can reach, with each model's maker and its prices for
fresh input, output, cache read and cache write.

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
6. **Spend**: what the pieces cost beside what reading them cost.

Then read a sample yourself. Open a few pieces where the readers split and a
few where they agreed, and say whether you see what they saw. A panel that
agrees with itself is steady, which is not the same as right: only the
person's own picks say whether it reads as they do.

When you report, give the count beside every share ("5 of 6 items"), say
what is thin and why, name what was argued, and say what the trial did not
measure. Nothing private goes into git: an item is private unless it says
otherwise, and records hold the pieces' text.

## What It Doesn't Do Yet

An arm is one call to a model. A headless session with the harness pinned,
scored by a change's hidden tests, isn't a way yet, nor are the person as a
reader, pictures, or a step that copies out only what holds nothing private.
