# Reply So Far Workflow

While a reader follows a session's log, the session keeps the message
its model is writing, as far as it has got, in a file beside that log.
The reader says it, so a page of the session's record shows a long
reply as it is written.

## Why It Exists

A session's log gains a model's message only whole. A window that
follows a session's record by `scripts/pi-record.ts` therefore showed
an empty page for as long as a reply took to write, minutes for a
long one. The session has the message at every word. Until now it
said the reply so far only into the talk file of a steer that carried
an id, and only that steer's first text
(`extensions/mesh-workflow/talks.ts`), which no record's reader
takes.

## What It Does

At each word the model writes, and no more than once a second, the
session looks for a follower's mark beside its log. Where the mark is
fresh it writes the message so far to a file there, whole, by a
rename. Where the message has not changed since the last write it
only sets the file's time, which says the file is still its own.
`lib/internal/logs/so-far.ts` has both files, their names and what
the session's holds; `lib/internal/logs/so-far-said.ts` has what the
reader says of it.

- **No reader, no writes.** A reader that follows lays the mark and
  lays it again every five seconds. The session writes only while the
  mark is no older than fifteen. With no follower, a session looks at
  one name a second while its model writes and writes nothing, so
  hundreds of sessions with no page open write no file. A mark whose
  time ran out is taken away by the session that finds it.
- **Where it lies and who reads it.** The file lies in the log's own
  folder, named for the log, with the log's own mode. Whoever can read
  it can read the log, and it holds nothing its message's entry will
  not hold: the text, the model's own thinking and never a thought its
  provider withheld, and the newest tool call's name with none of what
  it was called with.
- **Its bound.** Of the text, and of the thinking, the newest 256 KiB
  are kept, cut on a whole character, and the file says `cut` where a
  start was dropped. The largest file is about three megabytes: both
  bounds, where every byte is a character JSON writes as six.
- **When it goes.** The session takes the file away when the message
  lands in the log, when the run is stopped or ends, and when the
  session ends: a quit, a park, a reload and a log left for another
  all come by pi's `session_shutdown`, the one place it listens for
  an end. At its start a session takes away a file an earlier run of
  it left.
- **After a crash.** A session that is killed leaves its file. The
  reader says a message so far gone once its file has not been
  touched for thirty seconds, and never says one last touched before
  the newest model's message in the log.

It registers no tool and no command, adds nothing to any prompt,
writes no session entry, lays no row for the person and moves no ask.

## What It Does Not Do

- A reply is not shown while it is written where the reader can lay
  no mark beside the log, as one run by an account that can't write
  the sessions folder: such a reader says the record as before.
- A model that writes nothing for thirty seconds mid-message, as a
  provider that stalls, reads as gone until its next word, when the
  message so far is said again whole.
- A follower that is killed leaves its mark. The session takes it
  away at its next look or its next start; a session that never runs
  again keeps one empty file beside its log.
- A session whose log is not yet written, one that has taken no
  message, has no file a follower can lay a mark beside, so nothing
  is shown of a reply written before its first entry.
