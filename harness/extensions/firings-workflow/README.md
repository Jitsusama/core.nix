# Firings Workflow

Counts how often a harness mechanism fired beside how often its
condition held, in one file for the machine, so a mechanism that
silently stops running shows as a zero. The cache warmer is the one
mechanism counted so far.

## Why It Exists

A mechanism that never runs leaves nothing to read. Its tests pass,
its log is empty of faults, and no proof or bound can show an act that
did not happen. On 15 December 2026 a study of ten days of one cloud
machine's sessions found three of them:

- Neither cache warmer kept an idle session's cache. pi's own sent 7
  warms in 2,243 rests, none of them at rest between runs. Idle
  warming keeps only an entry asked for with an hour's life, and the
  machine's pi asked for five minutes. 2,039 wakes each wrote their
  whole conversation to the cache again, $3,283 more than reading it
  would have cost, 22 percent of the machine's spend.
- The compaction classifier ran in none of 1,335 compactions, for want
  of credentials.
- The commit gate could not read 597 of 1,208 commit commands.

None of the three said so. So the times a mechanism should have run
are written down beside the times it did, and none at all in a day is
said to the person, once. The cache warmer's are; the classifier's and
the commit gate's are not yet.

## What Is Counted

- **The cache warmer** (`warmer.ts`). Held: an idle session was
  still resting, the machine awake, a little after a warm of its
  cache fell due under the lifetime its last request asked for: 4
  minutes 45 seconds after the request for a five-minute entry, 54
  minutes 30 seconds for an hour's, which is before idle compaction
  ends the rest at 55. Fired: the warms sent since that request, idle
  warming's and pi's own, read from the session's log as the rest
  ends. Nothing excuses a rest: a warmer switched off, or a machine
  whose pi asks for a cache no warmer keeps, is the fault this is
  for. A line that did not fire says what idle warming said of itself
  as the warm fell due, and as the rest ended where that differs.

  What holds nothing: a rest that ended first; a rest whose run
  settled after the last moment a warm could go out, since the cache
  was gone before any warmer could act; a rest the machine slept past
  that moment in, told by a timer that ran late, since a warmer's own
  late timer rightly gives up; a session that ends with its run, a
  subagent; a session killed as it rests. A reload ends no rest.

  Known wrong: a session too small for a warm to pay is counted as
  held and not fired, though pi's warmer leaves it rightly. It thins
  the count, and raises no notice on a machine where any session was
  warmed that day. A warm that found no cache to read, and so wrote
  one, counts as fired all the same: this counts warms sent, not what
  they saved.

## The File

`~/.local/state/pi/agentic-harness.pi/firings/firings.jsonl`, one for
every mechanism and every session that shares that state folder: an
account's sessions on a machine, a cloud node's rooms where they share
a home. A line each time a mechanism's condition held:

```json
{"at":"2026-12-15T19:02:11.412Z","mechanism":"warmer","fired":0,"session":"01a27b01-be11-74b3-95cf-ead2622970f1","why":"not warming: the request did not ask for an hour's cache"}
```

- `at`: when the holding was judged, as an ISO time.
- `mechanism`: `warmer`.
- `fired`: how often the mechanism fired for this holding, 0 when it
  did not. Held is the count of lines, and fired the count of lines
  whose `fired` is above 0.
- `session`: the session's id.
- `why`: only where it did not fire, what the mechanism said of
  itself, in one line of at most 160 characters with no control
  character in it.

Past 1 MiB the file moves aside to `firings.jsonl.1`, replacing the
one there, so at most 2 MiB stays on disk, 7,000 lines or more. Both
are the account's alone. A file grown past 2 MiB is not this
extension's writing and is not read. A line that can't be written is
lost and nothing says so: a count that cannot be kept is itself
silent.

## The Notice

Three holdings of one mechanism in 24 hours with no firing among them
are a silence. The session whose line completes it makes
`firings/<mechanism>.silent`, a file made only where none is there, and
raises the notice: as a line in its own window, and on the desktop. A
firing removes the file, so the next silence is raised afresh. However
many sessions rest, and however long the silence lasts, it is said
once a machine.

A session with neither a window nor a desktop can tell nobody. It
removes the file again, so the next session to find the silence raises
it.

One holding is not enough, because one rest can go unwarmed for a
reason that is no fault: a warm held back for a call, an event loop
that stalled. Three are reached once three rests have ended, since a
rest is kept as it ends.

The notice ends by saying there is nothing to press and that a
session can be asked to mend it: the notice carries no act of its
own, and the cause it quotes is for whoever looks.

A machine with no desktop shows the notice only in the one window.
There the file and the mark beside it are what a program that watches
the machine reads.

## What It Costs

Nothing a model sees: no tool, no command, no prompt text, no session
entry, no message, no model call. Each rest sets one timer, which
keeps no process alive and, where it runs, asks idle warming's status
on the bus `/compaction-status` asks on. A rest that held costs one
append of at most 300 bytes, under a millisecond, and one that did
not fire, until its silence has been raised, a read of the file
besides, 11 milliseconds with the file near its bound, both off the
turn's path; only a shutdown waits for them. A file that can't be
written loses its line and breaks nothing.

## Files

- `index.ts`: registration.
- `warmer.ts`: the cache warmer's rests, heard from pi's events and
  timed by one timer each.
- `notice.ts`: what a silence says to the person, and the road it
  takes.

The file and its bound are `lib/internal/firings/kept.ts`, a silence
and its mark `silence.ts`, and a rest's judging `rest.ts`, beside it.
