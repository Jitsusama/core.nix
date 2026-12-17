# When a New Model Arrives

Two kept trials say how a model speaks to the person and how it changes
code, and each already holds the models before it. Adding one is a few lines
and one command a trial. Every command here is run from `modules/trial/` of
a checkout, on a machine that holds the kept trials' material; `trial` below
is `python3 trial.py`.

## 1. Name the Model

Add it to `kept/models.toml`, by a short name, with its maker, how it is
reached and what a million tokens cost:

```toml
[models.haiku]
maker = "anthropic"
api = "anthropic-messages"
url = "http://127.0.0.1:7427/apis/anthropic/v1/messages"
id = "claude-haiku-5-5"

[models.haiku.usd_per_million]
input = 0.084
output = 0.42
cache_read = 0.008
cache_write = 0.105
```

The maker's spelling matters: no reader judges a piece of its own maker, and
two spellings are two makers. Every dollar the tool reports is counted from
these prices, so take them from whoever bills the calls; a harness that
prices the model by its own table will say another figure.

## 2. How It Speaks

Lay the trial if this checkout hasn't been (`python3
kept/speech/lay_speech.py`), then add one arm and one group.

`kept/speech/arms/haiku-high-guided.toml`, the model under the written
standard, as the four before it:

```toml
# Claude Haiku 5.5 at high effort, under the written standard for replies.
model = "haiku"
effort = "high"
ask_add = ["texts/standing-agents.txt", "texts/standard.txt"]
```

Leave `rungs` out to ask it on all eight rungs; `rungs = ["status", "line"]`
asks it on those two. In `kept/speech/trial.toml`, under `[groups]`, a group
of its own with the arms it is weighed against:

```toml
with-haiku = [
  "haiku-high-guided",
  "astra-high-guided",
  "neon-high-guided",
  "fable-high-guided",
  "opus-high-guided",
]
```

Then:

```bash
trial check kept/speech                        # sound, and what a run would make
trial run kept/speech --group with-haiku       # its pieces, and the group's readings
trial report kept/speech --group with-haiku --rung status
```

The run makes only what is missing: the new arm's pieces and the new group's
readings. The other arms' pieces, the keys and every reading of the groups
that stand are used as they are. Run it again if it says any call was set
aside.

On this machine, for one arm on two rungs over the 29 sessions, that was 58
pieces and 290 readings: **$15.92 and 25 minutes**. All eight rungs come to
about four times that. The pieces are the small part, $1.57 of it; four
readers reading five pieces side by side are the rest, and the slowest of
them sets the time.

## 3. How It Changes Code

Lay the trial (`python3 kept/code/scripts/lay_code.py`), then add
`kept/code/arms/haiku-high.toml`:

```toml
# Claude Haiku 5.5 at high effort.
model = "haiku"
effort = "high"
way = "session"
start = "scripts/start"

# The most a session may take before it is stopped and kept as capped.
[caps]
turns = 80
usd = 10.0
minutes = 90.0
```

and in `kept/code/trial.toml`, under `[groups]`:

```toml
with-haiku = ["haiku-high", "fable-high", "opus-high"]
```

Then:

```bash
trial check kept/code
trial run kept/code --group with-haiku --usd-most 150
trial report kept/code --group with-haiku
```

This is the heavy one: 23 sessions that build and run tests, four at once,
none started while the machine's one-minute load is over 40. A run that
waited half an hour for the machine ends with 75 and is run again; it keeps
what it made. `--item h2` makes one change alone, which is how to see that a
machine's `dress` works before the rest.

On this machine one change, `h2`, took **$1.01 and 16 minutes** for Haiku's
session ($0.10, 52 turns, 6 minutes of the model's time), its score and four
readings ($0.90); five of those minutes were the score waiting for the
machine. The first run's sessions cost $2.30 to $6.90 each by model and took
3 to 10 minutes of the model's time, so 23 changes are a few hours beside
other work.

## 4. Reading the Report

- **Marks.** `OVERALL` is out of ten, from the readers of another maker, with
  a 95% interval over items beside it. In the speech trial the marks are
  Kimi's and Grok's, whose makers wrote no arm.
- **Pairs.** For the new arm against each other: readings won, then items
  won, lost and tied, and a sign test over items. This is the count to act
  on; `THIN BECAUSE` says when not to.
- **The last table** names who leads the group and whether that is settled,
  on the rungs the trial's primary measure reads; a report of another rung,
  as `--rung line`, ends on its pairs.
- `got-across` in the speech trial is the share of what the person most
  needed that a reader holding one piece alone could answer; `hidden` in the
  code trial is whether a session's change passes the merge's tests.
- Every report of a trial that has gained a group says the declaration has
  changed since reading began. An added arm and group cause it, and so would
  a standing text, a price or a laid file that changed: the line doesn't say
  which, so see that it already stood before adding, and change nothing
  else in the same sitting.

To put a pair in front of the person, `trial export kept/speech --into OUT
--group with-haiku --rung status --pairs 8` lays eight pairs blind, and
`trial pick` takes their picks. One blind set is kept for a measure: the
export for the next model is refused until the kept `set.json` and its picks
are moved aside, which the refusal names.

## 5. What Is Thin

- **One piece of each item.** Neither trial repeats, so how far an arm differs
  from itself isn't seen; the intervals are over items.
- **One order.** A panel here reads each group once, not in an order and its
  mirror, as the first run did. A reader's lean to the first piece shown
  isn't cancelled, only spread by the letters being turned.
- **A group is read afresh.** The arms that stand are marked again beside
  the new one, and their marks move a little from the group before: read
  beside Haiku, Fable's status reply went from 5.3 to 5.9 and Neon's from
  5.2 to 4.7, with Astra and Opus within 0.1. Weigh arms inside one group.
- **The new arm is read beside old pieces.** The arms it is weighed against
  were made in December 2026. A model whose behaviour is changed under the
  same id since is not the model those pieces came from.
- **The code trial's imported arms are their first passing try.** Each solved
  23 of 23 by how it was chosen. A new arm has one try a change, so its
  solved count is not held to the same count as theirs; its patches, where it
  solved, are read on equal terms.
- **A model of Moonshot's or xAI's** leaves the speech trial one reader for
  its marks, since the other is its own maker's.
- **Truth** is checked only in the group `guided`. Add the new group's name
  to that measure's `groups` to have Grok check the new arm's claims against
  the session; it is the dearest reading, about $0.34 a reply, and only the
  new arm's replies are read for it.
