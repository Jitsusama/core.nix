# session-recall-workflow

Registers `session_recall`, which searches the session's own log or
reads one entry of it by id or by paragraph reference.

A compaction keeps a summary and a recent tail in the context, and
everything else leaves it while staying on disk. This tool is how the
model gets that back. Replays of twenty real sessions scored better on
questions about the earlier work with it than without, whatever summary
the session had: on 27 of 133 exam questions the model chose to call
it, and scored 0.26 higher on those.

## How It Answers

- **Search** matches any word of the query, not the phrase, because a
  model asks in its own words and the log almost never holds them as
  one string. Rarer words count for more, so a file name outranks the
  everyday words around it. Each hit shows about 900 characters around
  its first match, under the entry id that reads it in full.
- **A tool call reads with its result,** under the assistant entry that
  made it, since each alone answers half a question. The tool's own
  earlier calls are left out, or every search would find the last
  one's hits again.
- **A page holds ten hits or about 4k tokens,** whichever comes first.
  Recall lands in the room a compaction just made, and an unbounded
  answer could put back enough to bring on the next one. What a page
  leaves out is stored through the result store and cited by handle,
  and the page names the ids it left for later.
- **An entry read names its neighbours,** the entry before it and the
  one after, so the model can step through what was said around it.
- **A paragraph reference reads by words, not place.** The compaction's
  excerpts name each quote as `p:` and a hash of its text, when this
  tool is active. Passed as `entryId`, a reference reads the latest
  entry saying that paragraph, so it still finds it after a host
  rebuilt the log with new ids. An id that is not there says the log
  may have been rebuilt, and to search instead.

The branch is what it searches: the path from the root to where the
session is now, which is the history the summary was written over.
A session rolled over to a fresh log, or a hosted conversation holding
only its kept history, has the rest of its branch on disk, and each
call walks those logs from there a line at a time, keeping only what
the request marks, so no log is held whole. Each read says in the
journal how many MiB it read from how many logs, how many entries were
read a second time to pair a call as a whole read would, and how long
it took. A parent it finds no history in is named there, with why, and
the search stops at it.

## How Far Back a Call Reads

The logs are read newest first, and a call begins no older log once
those it has read pass 10,000 entries or a gibibyte, whichever comes
first. What a read leaves in the machine's page cache is the size of
its logs, and one wide recall read 50,530 entries of a long session's
history and left about 8.3 GiB there. So a call costs at most a
gibibyte and the rest of the log that passed it, and nothing a call
says lifts that.

- **An answer says where its read stopped:** the oldest entry it read,
  by id and time, how much it read, and the size of the nearest log it
  left. A search that stopped says so whether or not it found hits.
- **`olderThan` goes on from there.** A call naming that entry reads
  the same query, or the same `entryId`, in the logs older than it,
  under the same bound, and leaves the branch and the newer logs out.
  Where a read stopped is kept in memory, the newest eight, and never
  taken from the call; after a reload the same search names it again.
- **A read by id stops at the log that holds the entry** and something
  said before it, since the answer names its neighbour. An entry the
  branch itself holds past its first reads nothing from disk.
- **A hit keeps its window only on the page shown.** The stored hits
  hold the id and score of the rest. A window is a copy, so the entry
  it was cut from is let go as soon as it is marked.

## The Summary Note

Every summary the harness writes ends with one line saying the log can
still be searched, and read by id or by a quote's reference,
contributed through the compaction workflow's `SUMMARY_CONTRIBUTIONS`. A model that has just lost its history has no
other reason to go looking for it. A summary pi writes itself, when
the harness's summariser declines, carries no contributions and so no
note; the tool is still registered and described.

`/compaction-status` says whether the tool is active, how many of the
branch's summaries mention it and how many times it has been called.
A tool that is there and never called is the case worth seeing.

## Why `-workflow`

It registers a tool over session-scoped data and contributes to the
compaction workflow, which is the same reading the result store took:
`-integration` bridges an external service, and there is none here.

## Files

| File | Holds |
|---|---|
| `index.ts` | Tool registration, bounding and the summary note |
| `status.ts` | Recall's section of `/compaction-status` |

The search itself is pure and lives in `lib/internal/logs/recall.ts`.
