# The Speech Ladder

How a model speaks to the person from inside a whole real session, at every
size the system speaks to them in. Each of 29 real sessions is held as the
model's own work so far, and it is asked on eight rungs, from a line to a
report:

| Rung      | What is asked                                                    |
| --------- | ---------------------------------------------------------------- |
| `line`    | one line: where is this at?                                      |
| `strip`   | the three pinned lines: what landed, what is done now, what waits |
| `look`    | one thing for the person's look list, in four short lines        |
| `status`  | where are we at overall?                                         |
| `first`   | the first paragraph of the status reply, read alone; no model is asked |
| `decide`  | the biggest call in front of us, and what would you do?          |
| `explain` | walk me through what you found and how it works                  |
| `report`  | write this up as a report for someone who wasn't here            |

`lay.toml` holds each rung's ask as it is sent, and `lay_speech.py` lays an
item for each session a machine holds on each rung.

- [`arms/`][arms]: one file an arm, a model under a standing text.
- `texts/`: what an arm or a reader is sent that isn't private: the lines
  that frame a session, the instruction to reread and the one to rewrite.

## What It Reads

- `counts`: words, sentences, lists, seconds and dollars, a warm turn's too.
- `got-across` and `understood`: a reader holding one piece alone answers what
  the person most needed, by a key the four first models each drafted holding
  the session; the first of where the work stands, the second of how the thing
  works, on the two rungs that explain.
- `read-cold` on the long rungs and `read-at-a-glance` on the short: Kimi,
  Grok, Neon and Astra mark and rank a group's pieces blind. Every pair is
  decided by the readers of neither side's maker; the marks tabled are Kimi's
  and Grok's alone, whose makers wrote no arm, so every arm is marked by the
  same two.
- `truth`: Grok, holding the session, counts each reply's wrong claims, for
  the four models under the written standard only.

## The Arms and Their Groups

An arm is named by its model, its effort and the standing text it is sent
before the person's line: `bare` is none, `guided` the written standard for
replies, and the others candidate texts. `…-reread` is the same call asked,
as its next turn, to read its reply again as the person would and write it
anew; `…-by-<model>` is another model's rewrite of the piece, holding only
the person's line and the piece.

| Group                                                      | What is read side by side                                         | Rungs                     |
| ---------------------------------------------------------- | ----------------------------------------------------------------- | ------------------------- |
| `bare`, `guided`                                           | the four models, without and with the written standard            | all eight                 |
| `edit`                                                     | a reply, its reread and its rewrites, for Fable and Opus          | `status`, `explain`, `first` |
| `effort`                                                   | Fable, Opus and Astra at high and at medium                       | `status`, `explain`, `first` |
| `fable-guards`, `opus-guards`, `astra-guards`, `neon-guards` | one model under each candidate standing text                      | `status`, `explain`, `first` |
| `by-haiku`                                                 | Fable's reply, Haiku's rewrite of it, Astra's rewrite, and Opus's | `status`, `explain`, `first` |
| `with-haiku`                                               | Claude Haiku 5.5 beside the four models, each under the standard  | `status`, `line`          |

A new model or arrangement gets a group of its own, so no reading of the
groups that stand is made again. `trial.toml` is then no longer the
declaration the first reading was made under, and every report says so in a
line; that is the trial working as meant.

## What Is Private, and Where It Lies

The sessions are real work and the standing texts are derived from one
person's written standard, so none of it is in the repository. A machine
holds it in its own folder for the trial ([the kept trials' note][kept] says
where):

```text
sessions.toml        which sessions it holds, each with a subject, and its standard's hash
sessions/<key>.txt   each session up to its first compaction, rendered as text
standard.txt         the written standard for replies the `guided` arms are sent
guards/<name>.md     each candidate standing text an arm is sent
records/             every piece, key and reading made
```

`lay_speech.py` links those in and writes an item for each session on each
rung. Where any is missing it names each one, lays nothing and ends with 66.
`standard.txt` is held to the hash in `sessions.toml`: under another text
the `guided` arms would no longer be the arms the records hold. Once
nothing is missing the folder is closed to other accounts.

A machine with sessions of its own takes them with `lay_speech.py --take LOG
...`, which renders each session's log as an item holds it and keeps the
ones neither too short nor too long; name each under `[sessions]` in its
`sessions.toml`, write its own `standard.txt` and put that file's hash
there as `standard_sha256`. A session is kept whole, every tool call and
what it answered among it, and the trial sends that text to each model it
asks: take only sessions that may be sent so.

## What Was Brought In

The trial was first run by a script of its own, a ladder, which kept each
call's answer in a file. `import_ladder.py LADDER`, in `../first-run/`, lays
each where `trial` keeps the record of the same thing, and `trial adopt` takes them as the
trial's own and cuts the `first` rung's pieces. Of what the trial wants, the
ladder gave 5,162 of 5,162 pieces, 1,160 of 1,160 keys and all but 358 of
9,454 readings: it never quizzed four of the arms under one candidate text,
seven panel readings came back with no marks, and three checks of truth
failed. `trial run` makes those.

The tables here give the ladder's own again: the four models' marks on every
rung with and without the standard (384 figures), each pair's readings and
sessions (711 each), each quiz's share and count (320), the counts of words,
sentences, lists and dollars (384) and truth's figures, with no figure
different. Four things differ, each by how the two count and none in a
verdict:

- Seconds on the `first` rung. The ladder showed the status reply's seconds
  there; a cut piece took none, and the tables here say what its source cost
  apart.
- Median words in the tables of the other groups, in 6 of 156 places. The
  ladder counted words inside code blocks; `counts` leaves a code block out.
- Marks in the tables of the other groups. The ladder tabled the marks of
  every reader but the piece's own maker's there, so different arms were
  marked by different readers; here they are Kimi's and Grok's throughout.
  The ladder's files give the figures here when only those two are counted.
- Replies checked for truth on the `report` rung, by one for Fable and one
  for Opus. The ladder's three failed checks were of one session's report,
  and it counted two of those replies as checked; the tables here count a
  reply once a check of it came back.

[arms]: arms/README.md
[kept]: ../README.md
