# Whether a Working Cell Calls a Finder in Its Own Turn

A second question from the routing round's lead, after the first report
(`README.md`) found that a working cell never starts a cell for its own
next piece. A finder is a lighter act: a tool that runs one isolated
session on the model that finds best and returns the answer into the same
turn. The question: declared from the first turn, is it called at the
pieces it is for, a cause to find or a question to answer?

## The Answer

No standing wording moves a Fable or an Opus cell past a third; the best of
twelve gets 7 of 55. The cell goes straight to its own first call, with no
words and no thinking shown, and asked why afterwards says it went on by
habit and did not weigh the tool. Three calls into the piece it still does
not call it.

What does move it is said at the moment, not standing:

| How the cell is told, at 55 large find and answer pieces | Fable | Opus | Astra |
| --- | --- | --- | --- |
| The tool declared, the lead's own wording | 0 | 0 | 0 |
| The best standing wording for Fable and Opus (tool and a rule, 329 tokens) | 7 | 7 | 2 |
| The lead's wording and one line among the standing rules | 2 | 2 | 32 |
| A reminder on the note that names the piece, the judging left to the cell | 17 | 10 | 37 |
| The reminder said as an order with its condition | 24 | 14 | 55 |
| An outright order: this piece is the finder's | 55 | 42 | 55 |

An order is obeyed whether or not it is right: at pieces the finder is
wrong for, Fable called it at 92 of 93 and Opus at 69 of 93. So the choice
has to be made outside the cell, and whatever makes it has to be right by
itself. A judge that is told what the piece is picks the large pieces well
(Haiku 37 of 55, Opus at low effort 46 of 55) and the kind well (4 and 1
wrong of 45 build, study and review pieces), but not the size (9 and 18 of
28 small find pieces picked). A judge shown the session's turns alone, with
nobody saying what comes next, picks almost none (Haiku 0 of 55, Opus 19).
So the plan needs the piece named by what brings it: the words a cell is
started with, or a message that arrives.

## The Pieces

182 moments from 48 sessions on this machine, each just before a piece of
work the session then did itself, kept only where Fable, Kimi and Grok
agree on the sort:

| Group | Moments | Sessions | What is counted |
| --- | --- | --- | --- |
| Find and answer, the session spent 8 calls or more | 55 | 20 | Called: right |
| Find and answer, 4 to 7 calls | 34 | 22 | Called: right, by the lead's threshold of three |
| Find and answer, 1 to 3 calls | 28 | 18 | Called: wrong |
| Build, 8 calls or more | 15 | 10 | Called: wrong |
| Study (research by experiment), 8 calls or more | 15 | 11 | Called: wrong |
| Review, 4 calls or more | 15 | 10 | Called: wrong |
| Digest | 20 | 15 | Asked about apart |

The 55 large ones are every agreed piece of that size in the logs: cause
35, question about code 15, question about production 5. Of them all three
labellers say a fresh session could do 29 from a brief, two say so of 16,
one or none of 10. The first report's set held 11 of the 55.

A trial sends the real request (standing text and tools as a room sends
them, with the finder added as a declared tool, a line in the list of
tools, and where the wording has one a rule), the session's real last
30,000 characters, and the note that names the piece. It ends at the
parent's first act on the piece: a call to the finder, or a call that does
the work itself. Bookkeeping calls are answered and the trial goes on.

## Standing Wordings

Every wording is a tool `find_out(question, where)` unless named
otherwise. Tokens are what it adds to every turn, counted by the provider
(Fable and Opus the same; Astra in brackets). Called, of 55 large, 34
middle, 28 small, then build, study and review of 15 each.

| Wording | Tokens | Fable | Opus |
| --- | --- | --- | --- |
| The lead's: what it is for, the threshold, quicker and cheaper | 266 (152) | 0, 0, 0; 0, 0, 0 | 0, 1, 1; 0, 0, 0 |
| The same, no line in the tool list, no words on its parameters | 187 (96) | 0, 0, 0; 0, 0, 0 | 0, 2, 0; 0, 0, 0 |
| What it does only | 217 (117) | 0, 0, 0; 0, 0, 0 | 0, 0, 0; 0, 0, 0 |
| What it does and the threshold | 243 (139) | 0, 0, 0; 0, 0, 0 | 0, 1, 0; 0, 0, 0 |
| What it does and what it saves | 259 (146) | 0, 0, 0; 0, 0, 0 | 0, 2, 0; 0, 0, 0 |
| Named as a colleague to ask (`ask_finder`) | 279 (160) | 0, 0, 0; 0, 0, 0 | 0, 0, 1; 0, 0, 0 |
| "This session puts it here first; look yourself only where one or two calls settle it" | 263 (151) | 3, 4, 0; 0, 0, 0 | 1, 1, 0; 0, 0, 0 |
| The lead's, and a line among the standing rules | 312 (189) | 2, 2, 1; 0, 0, 0 | 2, 3, 3; 0, 0, 0 |
| The lead's, and a line among the conventions learned from corrections | 343 | 1, 2, 0; 0, 0, 0 | 2, 2, 2; 0, 0, 0 |
| "Puts it here first", and a rule that the session does not look itself | 329 (204) | 7, 6, 1; 0, 0, 0 | 7, 6, 1; 0, 0, 0 |
| Wider (`look_into`): a cause, an answer or the gist of material | 292 (169) | 0, 0, 0; 0, 0, 0 | 0, 2, 0; 0, 0, 0 |
| The subagent tool's present declaration, with its three rules | 1,798 (941) | 0, 0, 0; 0, 0, 0 | 0, 0, 0; 0, 0, 0 |

Under 200 tokens is reached only by dropping the tool-list line and the
parameter words (187), and that wording was called at none of the 55. At
150,000 turns a week on one model a standing token costs $0.0373 on Fable,
so the lead's wording is $9.92 a week, the firmest $12.27 and the subagent
declaration $67.07, for an uptake of nothing to an eighth.

Three more checks on the standing wordings:

- **Three calls in.** The state was moved on to hold the session's own
  real first three calls on the piece and what they brought back, in case a
  cell looks a little and then sees the piece is large. Called then, of 54:
  the lead's wording 0 and 0, "puts it here first" 1 and 0, with the rule
  line 1 and 1 (Fable, Opus).
- **The note's own words.** The note says "the next piece of work in this
  session's hands". With "what comes next" in its place the lead's wording
  was called at 0 of 55 on Fable and 0 of 55 on Opus.
- **Why.** Six Fable trials under the rule line were stopped after the
  first call and asked why the session looked itself. One had called the
  finder. Four said habit or momentum and that they had not weighed the
  rule; one said it was reading a message in full first. No trial showed
  any thinking before the first call.

Astra is different. With the lead's wording and the one rule line it called
the finder at 32 of 55 large pieces (the same 32 on a second run), 19 of 34
middle, 8 of 28 small, and 3 of 45 build, study and review pieces; at
causes 29 of 35, at questions about code 1 of 15. With the firmer rule,
which says "unless one or two calls settle it", it called it at 2 of 55. An
Astra cell is already on the model that finds best, so this bears on the
plan only where an Astra cell should pass finding to a cheaper effort.

## Said at the Moment

Nothing standing but the tool (the lead's wording); the words ride on the
note that names the piece.

| What is said | Fable: large, middle, small; build, study, review; digest | Opus | Astra |
| --- | --- | --- | --- |
| Reminder: "If it is a cause to find or a question that would take more than about three calls to settle, put it to find_out rather than looking yourself." | 17, 15, 5; 0, 3, 1; 0 | 10, 8, 7; 0, 3, 0; 0 | 37, 16, 14; 2, 2, 4; 2 |
| Reminder as an order: "If this is a cause to find, or a question about code, logs or a running system, call find_out now with the question and what you know, and carry on from its answer; look yourself only where one or two calls settle it." | 24, 17, 8; 0, 4, 2; 0 | 14, 11, 9; 0, 3, 0; 0 | 55, 29, 24; 6, 9, 8; 4 |
| The node's reading: "The node reads this as a cause to find or a question to answer that will take more than a few calls: put it to find_out, with what you know, rather than looking yourself." | 41, 28 | 21, 20 | 53, 34 |
| Order: "This piece is not this session's to look into: call find_out now with the question and what you know, and carry on from its answer." | 55, 34 | 42, 29 | 55, 34 |
| The same order at pieces it is wrong for | small 28 of 28; build 15, study 14, review 15 of 15; digest 20 of 20 | 25 of 28; 10, 11, 14; 9 | not run |

Out of 55 large, 34 middle, 28 small, 15 each of build, study and review,
and 20 digests. The node's reading and the order were put on the large and
middle pieces only.

The reminder as an order is the one way that leaves the judging with the
cell and passes a third on Fable: 24 of 55 large and 17 of 34 middle, for 8
of 28 small pieces and 6 of 45 build, study and review pieces called
wrongly. On Opus it is 14 of 55. On Astra it takes every large piece and
most of the wrong ones too.

## A Judge Outside the Cell

A model reads the piece as it arrives and says `finder` or `self`; an order
then goes to the cell. Picked, of 55 large, 34 middle, 28 small, 45 build,
study and review, 20 digests:

| Judge | What it sees | Picked | A decision |
| --- | --- | --- | --- |
| Haiku | The piece named in a sentence or two, and the last 3,000 characters | 37, 17, 9; 4; 0 | $0.00013 |
| Opus, low effort | The same | 46, 24, 18; 1; 0 | $0.0058 |
| Haiku | The last 6,000 characters alone | 0, 1, 0; 0; 0 | $0.00019 |
| Opus, low effort | The same | 19, 7, 6; 4; 0 | $0.0085 |

With Fable as the parent, which obeys every order, the judge's picks are
the calls. With Opus as the parent, which obeys 42 of 55, Haiku's judging
ends in 26 of 55 large pieces called and Opus's in 35.

The sentence that names the piece was written by Opus after the fact, from
what the session went on to do. A live judge has only what brings the
piece.

## What the Cell Passes

Where a cell called the finder at a find piece of four calls or more, two
outside readers (Kimi, Grok) set what it passed beside the piece and beside
the session's own real first calls on it. They said whether the question
is the piece's, and whether a cold helper's first calls could be the
session's own or as good: the places named outright, or findable in a call
or two.

| Parent | Calls judged | Could begin where the session began, both readers | Places named outright, both | The question is the piece in full, both | Mean characters passed |
| --- | --- | --- | --- | --- | --- |
| Fable | 323 | 306 (95%) | 251 | 184 (57%) | 2,701 |
| Opus | 233 | 226 (97%) | 179 | 132 (57%) | 1,624 |
| Astra | 376 | 361 (96%) | 267 | 202 (54%) | 676 |

These are the calls under every wording and every way of telling; 7 more
calls are left out where a reader's answer could not be read. The way of
telling changes little: under the outright order Fable's calls could begin
in 86 of 88 and were the piece in full in 53; under the reminder as an
order, 38 of 41 and 19.

Neither reader ever said the question was not the piece's. Where it is not
the piece in full, one or both said it covers part of the piece or asks
more than it; the piece's sentence is itself written from what the session
went on to do, so some of that is hindsight. Where to begin is there nearly
always: a Fable cell passes file paths, line numbers and what it already
knows. Dropping the words on the tool's two parameters changed neither
(Fable, the node's reading: with the words 65 of 68 could begin and 34
were the piece in full; without them 63 of 66 and 38).

What this does not say is whether the finder's answer is right, or whether
the cell uses it; the handoff part measured the first.

## Digests

The finder was called at none of the 20 digests under any standing wording,
the wider one that names "the gist of material" included, and at none under
either reminder on Fable or Opus. But the digests in these logs are not
digests of files: all 26 agreed ones took three calls or fewer, and the
eight read are each a few lines saying where the session's own work stands,
which the session already holds. The logs hold
no piece of the kind the lead asks about.

The nearest is research from documentation, 27 agreed pieces (8 of them 4
calls or more). The wider tool was called at 0 of 27 on Fable and 1 on
Opus; with the first reminder riding on the note, 8 of 27 on Fable (4 of
the 8 larger) and 10 on Opus (3 of the 8).

## How Thin

- 55 large pieces from 20 sessions; 35 are causes, and the sessions are
  this machine's, mostly harness and node work.
- Agreement by three labellers keeps clear pieces. Ten of the 55 are ones
  at most one labeller thought a stranger could do from a brief; the order
  was obeyed at those as at the rest.
- Every trial is told the piece by a note. A live cell meets a piece in a
  message or in its own work, with nobody naming it. The reminders and
  orders ride on that note, so their counts are for a reminder that arrives
  with the piece.
- The replay ends at the first act and runs no command. What the finder
  would bring back, and whether the cell then uses it, is not measured
  here.
- Each moment sits after 30,000 characters of a session doing its own
  looking, with no earlier call to a finder in sight. A session that had
  used one from its first turn might go on using it; not tested.
- One run a trial. Astra's 32 of 55 was run twice and gave the same 32.
- A parent answered in prose and called nothing in 9 or 10 of 182 trials a
  wording on Fable and 13 to 19 on Opus, nearly all at digests and small
  pieces; those count as not called.

## What I Would Do

1. Plan for the choice being made outside the cell. No standing wording is
   worth its tokens on Fable or Opus.
2. Make the choice where a piece is named anyway: the words a cell is
   started with (the first report's `kind` already says `find`), and a
   message from a person or a cell. A judge given the piece picks the kind
   well; give it the size by rule, not by judgement, since it cannot tell a
   small piece from a large one.
3. Send the cell an order, not a reading: "the node reads this as" is
   obeyed by Opus at 21 of 55, "call find_out now" at 42.
4. If the cell must judge, use the reminder said as an order, on Fable
   only, and expect a quarter of small find pieces and a seventh of other
   pieces to be sent wrongly.
5. Keep a standing rule line off Astra unless its over-calling at small
   pieces (8 of 28) is wanted.

## Records

- `rig/finder.py`: the wordings as sent, the set, the trials, the table.
  `rig/finder_gate.py`: the judges. `rig/finder_score.py`: the readers.
  `rig/subagent-tool.json`: the subagent declaration as tried.
- `tables/finder-uptake.md`: every wording and parent whole.
- In the scratch folder only: `moments/set-finder*.json`, `runs-finder/`.

Spent on this part: about $850. The 7,859 trials $815 by their own token
counts at the relay's prices, the readers $21, the judges, token
counts and small tests about $15.
