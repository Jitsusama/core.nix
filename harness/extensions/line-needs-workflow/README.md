# Line Needs Workflow

A line the person types that asks for something beyond the mission of
the session it was typed to goes to the mesh as a need, in their words
whole, sent by the harness and not by a model.

## Why It Exists

A line the person typed lived only in the session it was typed to.
Where it asked for something that session's quest was not for, the
session reworded it smaller into a plan line or a message to a peer, a
compaction cut it again, and the cell that did the work read a summary
of a summary. On 16 December 2026 Joel asked where his repeated stated
desires had got lost, and the same day ruled out the mend tried twice
before, a cell that listens and a ledger for the whole system: "I
really don't want to have to rely on dedicated cells that the system
maintains keeping the system in check either. Those won't scale."

So the carrying is a behaviour of what every session runs on. No cell
listens, and nothing system-wide is kept.

## What Happens to a Line

1. **It is recognised** by the rule the record of the person's lines
   uses (`lib/internal/session/own-lines.ts`): typed at the session's
   window or said from outside it. A start's words, a skill's name, an
   answer picked from a list, a sprout's opening and any text that
   holds a mark a carried line is framed with are left alone, so a
   need that comes back as a cell's first words makes no second need.
   So is every line of a pi with no window and no host, as a script's
   run is.
2. **It is judged** off the session's own loop, so the session reads
   the line with no delay. The judge is given the session's mission
   (its quest's title and summary, read then), the end of what the
   session last said, and the line. The lightest model of the
   session's provider reads every line; a line it would send is put
   to the session's own model, and both must say it asks beyond
   (`judge.ts`; `lib/mesh/line-judge.ts` has the prompt and the
   measure behind the pair). A model says only whether, and at most
   six words of what the work is about. Each is asked by name and no
   other model in its place: the prompt holds the person's line.
3. **It is carried** where it asks beyond: `lib/mesh/line-need.ts`
   builds the need's text from the record (the words whole between
   two marks, when, the session and quest typed to, the machine, how
   it came, the sha256 of the words) and the need's road
   (`lib/mesh/need-road.ts`) sends it as a finding to the one live
   cell that works on what it is about, the road `mesh_send` takes
   for a need. It goes once: the same words that went already, from
   this session at any time or from any session of the machine in the
   last day, are held back, and the session is told to send nothing.
4. **The session is told**, in a note behind the line: where the need
   went, or that it asks beyond and nothing took it, so it is the
   session's to pass on whole. The note names the line by its time
   and never says it again. It is steered into a run under way; at
   rest it starts a turn only where the session has the line to pass
   on, and never while pi compacts or the session ends.

A line within the session's mission stays there and nothing is said.

## Where Lines May Be Carried

A need carries the person's words to other machines of the session's
realm, so a machine says which realms' lines travel:

```json
{ "sections": { "line-needs": { "realms": ["NAME"] } } }
```

- With `realms`, only a session in a realm it lists is judged.
- Without it, lines are carried only from a room, a worker machine
  lent to one realm, where a session's lines already stand on that
  realm's machine. On a machine a person sits at, nothing is carried
  until its config names the realms.
- A session that names no realm sends nothing.
- A quest that keeps its documents home has none of its lines read
  for a need.
- `"off": true` stops it; `"judge": "PROVIDER/MODEL-ID"` names the
  model that reads every line first.
- The config is read at each line, so a change holds from the next
  line typed. A section written beside `sections` rather than in it
  settles nothing, and nothing is carried.
- A session whose quest's record can't be read has none of its lines
  read either: it may be a quest kept home.

That is the harness's own test, and a harness is not what guards a
machine's edge. So the message a line goes in says it bears one,
`bears: "typed-line"` (`lib/mesh/message.ts`), set by this road alone
and never by a model's send, and kept when a need is sent on past a
cell. A node that reads the word asks its own judge of what leaves a
machine before it carries the message over a link, and refuses where
the session isn't shown to be work; the line then stays with its
session as any need the mesh refused. A node from before the word
carries the message as any other.

A line that holds what reads as a secret, by the scrub every tool's
answer passes (`lib/internal/secrets/secrets.ts`), is carried
nowhere and kept in no quest's record, typed here or carried in: a
need lands in a mesh message on other machines and in another
cell's log, and a record travels wherever its quest is read. The
session is told the line is its own to pass on with the secret left
out, and the count says why.

One session sends at most 8 lines as needs in an hour, lines on
their way counted with those sent. A line past that goes nowhere, and
the session is told to say so to the person and to send nothing.

## Where a Line Is Kept Whole

The quest whose work a line is holds it, in its own record, and
nothing system-wide does (`held.ts`,
`lib/internal/quest/documents/person-lines.ts`). The harness writes
it as the message is read, so no session's summary stands between
the person's words and the quest:

- **A line that stays** with the session it was typed to is kept in
  that session's quest: one judged its own, one nothing could judge,
  and one that asked beyond and went nowhere.
- **A line that went** is kept by the quest whose cell it reaches,
  when that cell is handed the need by the mesh or is started with
  it, read back from the need's own text with its sum checked. A
  cell started for a need reads the line before it has a quest, so
  the line waits, eight at the most, until the session has one.
  Beside it goes the mesh's own word of who sent the message that
  brought it, and that message's id, read from what the delivery
  carries and never from the text; `quest lines` says the sender
  after the session the line names.

Each is an entry in this machine's file for the day beside the
Journey's, `attachments/journey/lines-DAY-from-MACHINE.md`: its
sha256, when and to which session it was typed, how, by what it came
and the words in a fence. A line is held once in a quest, by its
sum. No session writes the file by hand: the record's gate refuses
it. The quest's cell sets one thing beside a line, a state, with
`quest lines`: `live`, naming the machine a behaviour was read on,
when, and the check that read it, or `dropped`, naming why and whose
word. `quest show` says how many lines the quest holds and how many
have nothing live against them.

A line typed to a session with no quest, to a quest kept home, or to
a session whose lines may not be carried is kept nowhere.

## What Is Counted

Two mechanisms in the machine's firings file
(`extensions/firings-workflow`), each line named by the sha256 of its
words in `ref` and never by a word of it:

- **`line-judge`**: held at every line typed to a session whose lines
  may be carried, and at every line that stayed for want of a realm
  or a readable config; fired where the models answered.
- **`line-need`**: held at every line judged to ask beyond; fired
  where the mesh took the need. A line that went nowhere keeps the
  mesh's reason, without the words of what the need was about, which
  are drawn from the person's line. A line held back because its
  words went already leaves no row: its need has gone.

So the lines the record keeps for a day can be counted against the
lines judged and carried, and the time between a line and its need
read from the two `at`s. Each line judged also leaves a `line-judged`
entry in its session's log: the verdict, the models, the need's id
and whom it reached.

## Known Wrong

- The judge misses. Measured on 121 lines typed on one cloud machine
  and 19 moved between missions, the pair sent 13 of 20 that ask
  beyond and none of 110 that don't; the lines it misses mostly ask
  where work stands rather than for work. A missed line stays with
  its session, as every line did before.
- The need proves nothing of who typed. Any session can send the same
  frame, and the quest it reaches keeps it among the person's lines;
  a reader weighs it by who the mesh says sent it, kept beside the
  session it names. The two differ for a true line too where its
  session signs with its quest's address, since the line names the
  one a session always has, and a need passed on shows who passed
  it. A line a cell was started with has no sender to keep.
- A need nobody works on is refused by the mesh unless the machine
  can start a cell for it, and the session is then told the line is
  its own to pass on.
- A script that drives a pi with a window, as one over RPC does, has
  its prompts read as typed: nothing in a message says who typed it.
- The same words typed to two sessions in the same moment can go
  twice: each reads the machine's count before the other has written
  to it.
- A session's end, a reload among them, waits ten seconds on lines
  still on their road. A line whose judges take longer leaves no
  count and no note, and stays with its session as every line did.
- What the need is about is said to the session in its note, in the
  judge's words, which are drawn from the line.
- A quest holds a carried line only where its cell was handed the
  need whole. One the mesh showed it as a glance, cut short, is not
  kept, and neither is one that reached a session that never came to
  have a quest.
- A cell that passes a need on as not its own holds the line still,
  until it sets it dropped.
- A secret is known by its shape or by being one the machine holds.
  One of a shape the scrub does not know goes as any word does.
- Live is checked for its three parts, not for its truth: nothing
  runs the check a state names.
