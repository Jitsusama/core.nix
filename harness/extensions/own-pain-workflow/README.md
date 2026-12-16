# Own Pain Workflow

Every session reads its own finished calls for a pain, a call that was
refused or a tool that failed, and keeps each as a line in one file
for the machine. The session whose call makes a pain sore is told,
once, and puts it to the network as a need, so a cell takes up the
cause. A program with no session in it says its own pain into the
same file, and the next session on the machine is told of one gone
sore. No cell watches for it and no person says so.

## Why It Exists

Until 16 December 2026 what slowed or blocked the sessions was found
by one watcher cell, reading the laptop's logs every twenty minutes
and putting each cause to its owner, and by Joel. He ruled that out
that day: "I really don't want to have to rely on dedicated cells
that the system maintains keeping the system in check either. those
won't scale. the system has to somehow know when it is lacking a need
and materialize those sorts of cells around their area of concern."

The record was already there to be read where it happens. On one
cloud machine, in 53 session logs of 7 to 16 December:

- a pull request's description was refused for its shape 93 times in
  15 sessions;
- an edit was held for another session's 188 times;
- a search failed 9 times in 7 sessions for want of a lent token.

Each session met its own share and went on. Nobody was told. So each
session now counts what it meets into one file, and the count itself
says when a pain has become the machine's.

The learning sensor (`scripts/learning-sensor.ts`, in the daily
measure) already adds refusals up from the logs, a day or a week
after, into a report its reader acts on. This is the other half: read
as the call ends, and put to a cell with no reader between.

## What Is Read

As each tool call ends, a rule reads it (`lib/internal/pain/met.ts`):

- **refused**: a guard, an interceptor or a lease stopped the call
  before it ran; or a tool other than `bash`, `codemode`, `read`,
  `edit` and `write` ran and its answer opens with the harness's mark
  for no, `⊘`, or the mesh's "Not sent:".
- **failed**: a tool ran and answered with an error. `bash`,
  `codemode`, `read`, `edit` and `write` are left out: a failing test
  and an edit whose old text was not there are the work's own answers.

Four things that look like a pain are none:

- a call the run's stop ended, before or as it ran;
- the person's own no at a gate, as "User rejected the commit.";
- the model's own slip, answered before any tool runs: a call cut at
  the output limit, arguments that fail their check, a tool that is
  not there, a call a restart cut;
- what `bash`, `codemode` and the file tools print, however it opens:
  a file whose first line is `⊘` is content, and often a stranger's.

A pain is known again by its signature: its kind, its tool and the
first six words of its answer's first line, with quoted text, paths,
addresses, ids and numbers made alike. Those six words are all that
is kept of an answer; they can still hold a bare name it opened with.

Known wrong: a guard that words one refusal two ways counts as two
pains, and two refusals that open alike as one. A tool the harness
does not own that prints `⊘` first is read as refusing. A bash that
fails for the machine's reasons is not read from the call: the
program it ran says so itself, where its owner has it do so (below).
Nor is a wait on another cell, a retry of a call that then passed, or
work done twice: a refused call and a failed tool are the first kinds
moved here from the watcher.

## What a Program Says of Itself

A unit that failed, a machine's update whose try did not take and a
gate red for a reason not its change's have no session in them: the
watcher read them off one laptop's journals every twenty minutes. The
program says each as it happens:

```sh
node scripts/own-pain.ts met failed machine-update "The first copy failed: a path is gone"
```

The kind is `refused` or `failed`, then the program's own name, of
letters, digits and `. _ : -` alone, then what it would tell a
person. The line is kept as a session's is, the first six words with
what differs made alike, under `program` where a session's id is. It
runs as the account whose sessions are to read it, exits 0 whatever
became of the line and 2 only where it was asked wrongly, so no
program's own work fails on its count.

Known wrong: nothing has a program say its pain until its owner adds
the line to it, so each such kind still has to be moved by the cell
that holds the program. Six words are all a need's taker gets of what
the program said; the rest is in the program's own record on the
machine the need names.

## The File

`~/.local/state/pi/agentic-harness.pi/own-pain/pains.jsonl`, one for
every session that shares that state folder. A machine in two realms
keeps one for each, as it keeps their meshes apart. A line for each
pain:

```json
{"kind":"refused","tool":"review_offer","words":"⊘ This pull request body is","sign":"pain-3f0c9a1b2d","at":"2026-12-16T12:00:00.000Z","session":"01a27d62-fbd4-70a1-80a3-93083554e3a0"}
```

Past 1 MiB the file moves aside to `pains.jsonl.1`, replacing the one
there. Both are the account's alone. A line that can't be written is
lost and nothing says so: no call waits on its count. A line read
back counts only as the pain its own words sign, so a session is told
nothing of a line that is not whole. What writes there is the
account's own, a session or a program it runs.

## When a Pain Is Sore

Five of one signature in 24 hours on the machine, in whatever
sessions, make it sore (`lib/internal/pain/sore.ts`). The session
whose call is the one that makes it so is told within its run, in a
message that starts no turn: the count, the newest of the lines behind
it, and the one thing to do, which is to put the pain to the network
with `mesh_send` to `need`, as a question, with the pain's signature
in the text. The session writes the need itself, since it holds the
refusal whole and a need is routed by words of the work, which no
rule can choose.

The pain's mark, `own-pain/<signature>.sore`, read and written by one
session at a time, is what has one session of many told. It keeps
what became of the finding:

- **put**: a session sent a message, or started a cell, whose words
  hold the signature: the told session, or any other. Nothing more is
  said of the pain for a week.
- **given back**: the told session's run ended with nothing put, so
  the next other session to meet the pain is told in its place. After
  three the pain is left, and counted as found and not put.
- **run out**: a session told and then killed gives nothing back, so
  thirty minutes on the next to meet the pain is told. So is one whose
  telling waits behind a call that runs longer than that.

A session is told of a pain once while its mark lasts. One whose run
had ended by the time its call was counted is not told: the telling
is unmade, and uses none of the three.

A session with no `mesh_send` among its tools, a subagent, is never
the one told: its line is kept, and the pain is left for a session
that can put it.

A program's pain gone sore is kept as a mark with nobody told, since
a program can put nothing to the network. A session that could looks
for one as a call of its own ends that met no pain, no oftener than
every five minutes, and the first to look is told in words that say
it met none of it. From there the mark goes as any other: put, given
back, or run out, three sessions at most. A program's pain that fell
back under five in a day by the time a session looks is told to
nobody.

A mark lasts a week. A pain still sore after that is found afresh and
said again, which is the check on whatever was done about it.

Known wrong: a mark is a machine's, so a pain sore on twenty machines
is put twenty times, once from each. A need is routed by the words
its session chose, and may reach a cell that says it is not its own.
A program's pain waits on a session being at work on the machine: on
one with none, it stands in the count as found and not put.

## The Record of Strains

Each move of a sore pain is also a line of the mesh's record of
strains (`lib/mesh/strain.ts`, a file a UTC day in the mesh's folder),
so the day's count of the mycelium's strains reads a pain beside a
cell overloaded and a cell at rest. The strain is the pain's kind and
signature, `strain/refused/pain-3f0c9a1b2d`, and its moves are
`stands` as it is found sore, `putting` as a session is told,
`needed` with the cell the need reached, and `unneeded` where the
told session's run ended with nothing put. Nothing decides by these
lines: the mark is what the sessions go by.

## The Count

`node scripts/own-pain.ts [YYYY-MM-DD] [--json]` says one UTC day of
the machine it runs on: how many calls met a pain, how many of those
lines a program said of itself, which pains went sore, how many of
those a session put to the network, and the median minutes from a
pain's first call to its put. The daily measure says the same count
as a section, a row for each of the seven whole days before it.

## What It Costs

No tool, no command, nothing in any prompt, no session entry and no
model call. A call that went as asked costs one test of how its answer
opens and, once in five minutes, one listing of the pains folder. A pain costs one line appended and, for a session that could
put a need, one read of the day's file. A sore pain costs its session
one message of about 300 tokens and one send. A day with nothing sore
costs no token.
