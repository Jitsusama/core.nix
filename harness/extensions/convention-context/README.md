# Convention Context Extension

Injects a compact, resident reminder of the authoring
conventions into the system prompt at the start of every turn.
The reminder names the rules the guardians and gates enforce so
the AI gets a PR, issue, commit, review comment or Slack message
right the first time, and the gates have less to block.

## Why It Exists

A skill loads its body into context only when read, and
compaction later evicts it. The conventions then drift out of
the model's working memory mid-session, which is exactly when it
reoffends. This block rides the resident prompt coordinator, so
it is resident and compaction-immune: it is reapplied every turn
and survives the eviction the gates exist to backstop.

The gates still enforce regardless of context. This block is the
always-on baseline that reduces how often they have to fire, not
the enforcement itself.

## What It Does

On every turn, when the working directory is inside a git work
tree, it appends a short block to the system prompt that names:

- the prose rules (Canadian spelling, no emdashes, no curly
  quotes or Unicode ellipsis, no decoration in prose);
- the closed PR and issue section sets, built from the same
  constants the section gate enforces so they cannot drift;
- the commit shape and the Slack formatting rules.

The block is scoped to a git work tree because that is where PR,
commit, issue and Slack authoring happens. An unrelated working
directory does not pay the token cost.

## Design

- `rules.ts` builds the block. The PR and issue section lines
  come from `PR_SECTIONS` / `ISSUE_SECTIONS`, so the reminder,
  the gate and the skills all trace to one source.
- `scope.ts` decides whether a directory is inside a git work
  tree via `git rev-parse --is-inside-work-tree`, failing closed
  so the block is omitted rather than injected on a guess.
- `index.ts` registers the two as a prompt contributor at the
  top of the resident block, via `lib/prompt`. The
  prompt-coordinator extension owns the single
  `before_agent_start` hook that appends the frozen block.
- `reply-note.ts` opens each run of a switched session with
  the reply note, whose words and switch format are in
  `lib/prose/reply-note.ts`.
- `reread.ts` has a switched session read each finished reply
  again before its person sees it; the ask's words are in
  `lib/prose/reread.ts`.
- `switched.ts` reads a switch's file and keeps the ids a
  session has been known by, for both.

## The Reply Note

Off unless a switch names the session. The authoring rules above
are about text that goes to other people. This is about the
replies a session writes to its own person, which fail mostly by
where they start: from the session's last step and its own
labels, not from what the person asked and already knows.

When a run starts in a switched session, a standing note on
writing to that person is said as a message, kept out of sight
in the terminal and kept in the session's log as `reply-note`.
On 10 December, over 40 replies a person had rejected, replayed
from logs no wording was tuned on, the note after every message
that opened a turn headed off 33 in 100 of his complaints by two
of three auditors from different model families, the same
guidance in the system prompt 20, and nothing 10; on 20 replies
he had acted on, it took away nothing he then used.

It is a message, said once and never taken back, because the
place that measured as well was unsafe. A note that rode at the
end of every request, and was gone from the next, cost the model
its thinking at every step of a turn: thinking is bound to
everything sent before it, so a block written after the note was
dropped once the note had moved. Said as a message, the note
stays where it was sent, and the cached prefix and the thinking
after it stay whole.

What it costs is its own length, about 440 tokens, for each run
until a compaction folds them into the summary. A run is every
start from idle, a wake by a peer or a finished job as much as
words a person typed, so a session woken often pays often; words
sent into a run already under way start no run and get no note.
`session_recall` passes the note over, since the same words at
every run would crowd a search.

It opens by saying it is no signal to stop: a note without that,
read mid-turn at the end of a request, ended the turn early at 6
of 40 points where the model had gone on to call a tool.

It says which choices are the session's and which its person's.
A choice of method, wording, order or look that the evidence and
the person's own words can settle is the session's. One that
changes an outcome they care about or cannot be undone, or that
they or the session's instructions say to ask about, is asked
before acting: the session's choice first, then one question.
Its first words asked for what the session needed, put as a
question, and replies took that as a call to ask: over 20
replies the person had simply acted on, the replayed reply
opened on a question 14 times with the note and once with
nothing.

The words of 12 December were measured by one auditor, beside
the same guidance in the system prompt. Together they opened on
a question 5 times in those 20 and headed off 25 in 100 of the
complaints, where the guidance alone headed off 23 and nothing
7: beside that guidance, the note was not shown to add anything.
Over 24 replies that had put to the person a choice that was
his, the replayed reply still put it to him at 20 with both and
at 21 with nothing. The figures at the head of this section are
for the first words. Not measured: the new words without the
guidance beside them, a second auditor, and a live session.

The ask sits in the first paragraph, with detail below it, so a
reply seldom ends on its question. Where a harness lists a reply
as needing its person by its last line, that line still has to
be written; the note does not say so.

A session that was given the first words keeps every note
already said until its next compaction, and reads the new words
beside them until then.

The switch is
`~/.local/state/pi/agentic-harness.pi/convention-context/reply-note`.
Each line is a session's id, or `all`, then the name the note
calls its reader by. A session's own line is taken before `all`,
and a `-` for its name leaves that session out:

```text
all Ada
01a25e2d-038d-773b-bd9e-836658332b4a -
```

`all` is every terminal session and every hosted conversation,
the ones another session started among them; a subagent and a
print run are never given the note, since they write to no
person.

The switch is read when each run starts, so one session can try
the note before the rest, and a change needs no restart. Taking
a line out stops new notes; the ones already said stay until the
next compaction. A session named by its id keeps its line when
its log rolls over onto a fresh id, and loses it at `/new` or a
fork, which start another session.

A name is three words at most, of letters, hyphens and
apostrophes, since it becomes words the model reads as the
harness's own. A line about the session whose name doesn't read
that way is passed over and said once in that session as a
warning. With no line that reads, or a switch that won't open,
no session is given the note; a `reply-note` message at the start
of a run in the session's log is how to see that one was.

## Reading a Reply Again

Off unless a switch names the session. A reply fails its reader
mostly by what its writer could not see while writing it: a name
the reader was never given, a point that leans on one said later,
the whole left out because the writer held it in mind. Guidance
said beforehand moves that little at the reasoning effort a live
session runs at. So when a run in a switched session comes to its
end on a reply, the session is asked once, in a message kept out
of sight and kept in its log as `reread`, to read its draft as
its reader will and write it again. The second reply is the one
the person reads.

On 17 December, over 70 replies a person had rejected, replayed
from his logs with two models, drafts written under guidance in
the system prompt headed off 19 and 21 in 100 of his complaints,
and the same drafts written again after this ask headed off 27
and 34, by one auditor. Against its own draft the second reply
was better at 17 of the 140 and worse at 2. On 40 of the 70
nothing was tuned; there the drafts headed off 7 and 10 and the
second replies 20 and 20. On 20 replies he had acted on, the
second reply kept what he then used at 17 and 18, where the
drafts did at 18 and 18.

The same ask said beforehand, as guidance to draft in thought,
reread and send the mended reply, headed off no more than the
guidance alone: it has to be a turn of its own, over a draft
that stands finished.

Only some replies are read again:

- one in a session pi runs in a terminal of its own. A hosted
  conversation's replies are left as they are: its host's agent
  does not go on to the second reply. On 18 December two asks in
  one got none; each draft was shown after all, but the run
  settled as one that said nothing, which kept on its person's
  list an ask their line had answered;
- one in a run that a line the person typed started or joined,
  since a run a peer or a finished job woke writes to nobody
  waiting. A line typed in the session's terminal counts, but
  not words a program wrote. A typed line that starts no
  run, as a command's, marks no later run: a run is the person's
  when it starts within ten seconds of their line;
- one of 60 words or more, about four lines, since on a short
  answer a second pass costs more than it mends;
- one that closes on no line a harness reads, `Needs you:`,
  `Done:`, `Blocked:` or `Waiting:`, looked for in its last six
  paragraphs. What such a line says is acted on, so a second
  reply may not be the one to change it, and the ask's words did
  not hold it: on 18 December a draft that closed `Needs you:`
  came back closing `Done:`. On the replays 26 of the 140 drafts
  closed so, and held 3 of the 15 complaints the second replies
  headed off beyond their drafts;
- one the run would end on: not words said before a tool call,
  not a reply cut short, not one written while another line of
  the person's waits, and not where the run goes on for another
  reason;
- once in a run, so the second reply is never read a third time.

The draft is kept off the screen, since a reply that is read and
then changes is worse than one that takes longer. While prose
streams in such a run a line saying it is being written stands
in its place, and each piece shows whole when it is done. A
draft that was read again draws nothing, in the session that
wrote it and in any that opens the log later, where a
`reread-replaced` entry names it and keeps its words. That entry
is written when the second reply has come, so a pi that dies
while it waits leaves none, and the draft shows when the log is
opened again. With the screen's entries expanded the entry shows
the draft above the reply that took its place, so what a draft
said and its second reply left out can still be read. The log
and the model keep both replies: nothing a request has sent is
taken back.

Until the second reply is written the session calls no tool:
each call it makes is refused with a line saying the turn is for
writing the reply again. A call another tool made is never
refused: a script or a background job the session started
earlier is no part of that turn, and on 18 December one's calls
were refused and its job died. An ask nobody wrote may change words and nothing else,
and on 18 December one session, asked to write its reply again,
went back to work, nine tool calls and a session started among
them, before any reply. A line of the person's or a peer's
message that reaches the session meanwhile makes the run theirs
to answer, and its tools run again. The reply that follows
answers them, so it takes no draft's place: the draft is shown
before it.

A second reply takes its draft's place when it has at least half
the draft's words; on the replays none had under nine tenths. A
shorter one is likelier a remark on the ask than the reply
written again, and the draft is then shown as well. A second
reply that says the draft again word for word is shown as any
reply is.

A draft held back whose second reply never comes is shown after
all, as a `reread-kept` entry of its own: when the person stops
the run, when it fails, when it goes on without the ask, when
another extension's entries at the run's end took the ask's
place, or when the next run starts and the last was never seen
to settle.

A session opened from a log draws a draft by the entry it is
read from, which pi says from 1.5 on. On an older pi a draft
that was read again shows beside its second reply once the log
is opened again.

What it costs is a second reply, which the person waits for, and
one more request. The request reads the session again, mostly
from the cache the draft's request wrote, and writes about as
much as the draft: on the replays, about 900 output tokens with
one model and 1,500 with the other, half of them thinking.

The second reply runs longer than its draft, by about a third
where nothing was tuned, and that is where its gain is. The
same words with "no longer than the draft" added held the
length and headed off 15 and 12 there, not 20 and 20. A rewrite
by another model shown only the draft also held the length and
headed off 15: it can make a draft plainer, and cannot say what
the draft left out.

The ask tells the session to close on the same line where the
draft closed on one a harness reads (`Needs you:`, `Done:`,
`Blocked:` or `Waiting:`). With earlier words that did not say
so, over 24 replies that had put to the person a choice that was
his the second reply put every one the draft had, and 40 of 41
kept such a closing line; one kept its asks and dropped the
label.

The switch is
`~/.local/state/pi/agentic-harness.pi/convention-context/read-again-3`,
its third name. A session goes on running the harness it started
on, so a line in a file an older harness reads switches the pass
on there as it then was: one that reads `reread` could go back
to work in the turn the ask gave, and one that reads `read-again`
asks a hosted conversation and refuses the calls of a script
under way. The name changes with each mend no session should run
the pass without. It is read as the reply note's is: each line a session's id, or `all`,
then the name the ask calls its reader by, a `-` leaving a
session out. It is read when each run starts, and a line for the
session that names no reader is passed over and said once on
the screen. A pi is asked nothing until it has been seen to
settle one run, so one too old to say when a run settles holds
no draft back; a session's first run is therefore never read
again.

Not measured: a live session, a second auditor, and how the
screen reads to a person watching a reply being written.
