# Firings Workflow

Each harness mechanism counts its own firings beside the times its
condition held, in one file for the machine, so a mechanism that
silently stops running is seen the day it stops.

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

Each had been silent for weeks. So each mechanism now writes down the
times it should have run beside the times it did, and none at all in a
day is said to the person, once.

## What Is Counted

- **The cache warmer** (`warmer.ts`). Held: an idle session rested
  past the latest moment its first warm could go out, under the
  lifetime its last request asked for: 4 minutes 45 seconds after the
  request for a five-minute entry, 57 minutes for an hour's. Fired:
  the warms sent since that request, idle warming's and pi's own, read
  from the session's log. A rest the machine slept through holds
  nothing, since a warmer's late timer rightly gives up. A session
  that ends with its run, a subagent, rests never. Nothing excuses a
  rest: a warmer switched off, or a machine whose pi asks for a cache
  no warmer keeps, is the fault this is for. A line that did not fire
  says what idle warming last said of itself.

  Known wrong: a session too small for a warm to pay is counted as
  held and not fired, though pi's warmer leaves it rightly. It thins
  the count, and raises no notice on a machine where any session was
  warmed that day.

## The File

`~/.local/state/pi/agentic-harness.pi/firings/firings.jsonl`, one for
every mechanism and every session on the machine. A line each time a
mechanism's condition held:

```json
{"at":"2026-12-15T19:02:11.412Z","mechanism":"warmer","fired":0,"session":"01a27b01-be11-74b3-95cf-ead2622970f1","why":"not warming: the request did not ask for an hour's cache"}
```

- `at`: when the holding was judged, as an ISO time.
- `mechanism`: `warmer`.
- `fired`: how often the mechanism fired for this holding, 0 when it
  did not. Held is the count of lines, and fired the count of lines
  whose `fired` is above 0.
- `session`: the session's id.
- `why`: only where it did not fire, what the mechanism last said of
  itself, in at most 160 characters.

Past 1 MiB the file moves aside to `firings.jsonl.1`, replacing the
one there, so at most 2 MiB stays on disk, 7,000 lines or more. Both
are the account's alone.

## The Notice

Three holdings of one mechanism in 24 hours with no firing among them
are a silence. The session whose line completes it makes
`firings/<mechanism>.silent`, a file made only where none is there, and
raises the notice: on the desktop, and as a line in its own window. A
firing removes the file, so the next silence is raised afresh. However
many sessions rest, a silence is said once a machine.

One holding is not enough, because one rest can go unwarmed for a
reason that is no fault: a warm held back for a call, an event loop
that stalled. A machine whose mechanism is off reaches three within
the hour.

A machine with no desktop shows the notice only in the one window.
There the file and the mark beside it are what a program that watches
the machine reads.

## What It Costs

Nothing a model sees: no tool, no command, no prompt text, no session
entry, no message, no model call. A rest that held costs one append
of at most 300 bytes, under a millisecond, and one that did not fire
a read of the file besides, 11 milliseconds with the file near its
bound, both off the turn's path; only a shutdown waits for them. A
file that can't be written loses its line and breaks nothing.

## Files

- `index.ts`: registration.
- `warmer.ts`: the cache warmer's rests, heard from pi's events.
- `notice.ts`: what a silence says to the person, and the road it
  takes.

The file and its bound are `lib/internal/firings/kept.ts`, a silence
and its mark `silence.ts`, and a rest's judging `rest.ts`, beside it.
