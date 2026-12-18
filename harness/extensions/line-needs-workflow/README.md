# Line Needs Workflow

A line the person types that asks for something beyond the mission of
the session it was typed to goes to the mesh as a need, in their words
whole, sent by the harness and not by a model.

## Why It Exists

A line the person typed lived only in the session it was typed to.
Where it asked for something that session's hypha was not for, the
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
2. **The machine's node is told and asked** (`marks.ts`,
   `lib/mesh/typed-mark.ts`). Where pi's own terminal's input gave it
   the line, the harness says so to the node, `Typed`, by the line's
   sum, its session and the time: never a word of it. A script's
   prompt, a host's, an extension's and a steer from the inbox each
   say what they are as pi takes them in, and none is said. Then,
   for every line on this road, the node is asked `WasTyped` of the
   sum and the session, and its answer is held only where the mark
   is this session's and no older than the line. A node that holds
   none, refuses, isn't there or is from before it kept marks
   changes nothing of where the line goes: its answer is said in the
   session's note and counted.
3. **It is judged** off the session's own loop, so the session reads
   the line with no delay. The judge is given the session's mission
   (its hypha's title and summary, read then), the end of what the
   session last said, and the line. The lightest model of the
   session's provider reads every line; a line it would send is put
   to the session's own model, and both must say it asks beyond
   (`judge.ts`; `lib/mesh/line-judge.ts` has the prompt and the
   measure behind the pair). A model says only whether, and at most
   six words of what the work is about. Each is asked by name and no
   other model in its place: the prompt holds the person's line.
4. **It is carried** where it asks beyond: `lib/mesh/line-need.ts`
   builds the need's text from the record (the words whole between
   two marks, when, the session and hypha typed to, the machine, how
   it came, the sha256 of the words) and the need's road
   (`lib/mesh/need-road.ts`) sends it as a finding to the one live
   cell that works on what it is about, the road `mesh_send` takes
   for a need. It goes once: the same words that went already, from
   this session at any time or from any session of the machine in the
   last day, are held back, and the session is told to send nothing.
5. **The session is told**, in a note behind the line: where the need
   went, or that it asks beyond and nothing took it, so it is the
   session's to pass on whole, and whether the machine's node holds
   the line's mark. The note names the line by its time
   and never says it again. It is steered into a run under way; at
   rest it starts a turn only where the session has the line to pass
   on, and never while pi compacts or the session ends.

A line within the session's mission stays there and nothing is said.

The node's word goes in no need and in no entry of the log a peer
reads: a sender's claim of it would be the sender's to forge. A cell
that is handed a carried line asks its own machine's node instead,
and only where the line says it was typed on that machine, since a
node answers for its own machine's terminals and asks no other. A
line typed on another machine is kept as «typed on MACHINE, not
asked here». A line said into the void was typed to no session, so
no node holds a mark of it: none is asked, and it is kept with no
word of a node.

## Where Lines May Be Carried

A need carries the person's words to other machines of the session's
realm, so a machine says which realms' lines travel:

```json
{ "sections": { "line-needs": { "realms": ["NAME"] } } }
```

- With `realms`, only a session in a realm it lists is judged, and
  on a machine a person sits at only where the session is shown to
  be of that realm as well, as the next section says.
- Without it, lines are carried only from a room, a worker machine
  lent to one realm, where a session's lines already stand on that
  realm's machine. On a machine a person sits at, nothing is carried
  until its config names the realms.
- A session that names no realm sends nothing.
- A hypha that keeps its documents home has none of its lines read
  for a need.
- `"off": true` stops it; `"judge": "PROVIDER/MODEL-ID"` names the
  model that reads every line first.
- The config is read at each line, so a change holds from the next
  line typed. A section written beside `sections` rather than in it
  settles nothing, and nothing is carried.
- A session whose hypha's record can't be read has none of its lines
  read either: it may be a hypha kept home.

None of this settles what the machine's own node is told and asked:
a line's sum never leaves the machine by it, so every line on the
road is said and asked of, switched off, in a realm left out or to
a session shown to be of no realm too. Only a session whose record
can't be read says and asks nothing.

## A Session Shown to Be of Its Realm

A machine a person sits at may be in two realms, and every session
started there with no realm asked lands in the first: its
environment names that realm like one started there on purpose. So
a listed realm alone says nothing of whose a session is. Until 17
December 2026 a line typed to a session of the person's own that
had only landed in a listed realm was read by two models, kept
whole in that session's hypha, whose record crosses to that realm's
other machines, and carried as that realm's; where the cell that
took the need sat on the same machine no link was crossed, and the
node's judge of what leaves was never asked.

So where the config lists realms, on a machine that is no room, a
line is read only where its session is in a listed realm and is
shown to be of it (`shown.ts`), one of two ways, each by a
starter's word and each read as the line arrives:

- **By its starter.** The session's own presence on this machine
  says a starter chose its realm, `realmChosenBy`
  (`lib/mesh/presence-realm.ts`): the launcher where the person
  pressed a start that showed the realm, and a start a chosen
  session made of another. It holds on no hypha, and on a hypha
  whose README can be read and says no other realm
  (`lib/internal/carry/above-realm.ts`), as the machine's node
  reads such a session before it lets its words leave (mycelium's
  `shown_to_leave`).
- **By its hypha.** The README of the hypha the session extends
  names that realm as its own and says a starter chose it:
  `realm:` and `realm-chosen-by:`, each on one line of its front
  matter. A hypha says the second from its making, where a starter
  chose the realm of the session that made it or the hypha above
  it says so of the same realm
  (`lib/internal/quest/fields/realm-chosen.ts`).

A hypha whose README names the realm and no more shows nothing,
though the node takes it as shown. A hypha is stamped at its making
with the realm of the session that made it, one that only took the
realm its machine starts in among them, and every hypha open when
the stamp came was stamped by its folder. So on a machine in two
realms nearly every hypha names the first, the person's own among
them, and the name says nothing of whose a session is without the
word of how it came. A hypha made before that word was written
says none, and reads as one whose realm was only taken.

A session shown by neither only took the realm its machine starts
in. Its line is read by no model, kept in no hypha's record, sent
nowhere and left out of its session's log; it is counted once,
`line-judge` fired 0, with why in plain words: that no starter
chose the realm for it, nor for its hypha where it extends one, or
that one did and its hypha's README names another or can't be
read. The session reads the line as it always did, and the person
talks to it as ever.

The machine's node is still told and asked of such a line, as of
every line on the road: the mark is the node's own proof of what a
terminal gave a session, it holds a sum and never a word, it is
kept in the memory of a node on the same machine and crosses no
link, and a line left out of it here would read to the node as one
no terminal gave. So such a line leaves a `line-mark` row beside
its `line-judge` one.

A room is lent to one realm and holds no session of another, so on
a room the list alone settles it, as it did, and a room with no
list is unchanged.

That is the harness's own test, and a harness is not what guards a
machine's edge. So the message a line goes in says it bears one,
`bears: "typed-line"` (`lib/mesh/message.ts`), set by this road alone
and never by a model's send, and kept when a need is sent on past a
cell. A node that reads the word asks its own judge of what leaves a
machine before it carries the message over a link, and refuses where
the session isn't shown to be work; the line then stays with its
session as any need the mesh refused. A node from before the word
carries the message as any other.

A link reads that judge's answer and a cell on the machine itself
doesn't: it reads the message from the folder, marked or not. So the
session a carried line reaches asks before it keeps the line
(`let-by-node.ts`, `lib/mesh/may-leave.ts`), since a hypha's record
travels wherever its hypha is read:

- A line typed on another machine is kept unasked. It crossed a link
  to come, and a link sends only what its node marked to leave.
- A line typed on the session's own machine is kept only where that
  machine's node says the message it came in may leave: its record
  of the kind `leaves` for that message, asked for in the node's
  daemon interface. One the node marked as staying is kept by
  nothing. One the node says nothing of is asked of again, five
  times two seconds apart, since a node judges a message as it
  reads it and a session can be handed it first; still unsaid, it
  is kept by nothing, and asked of again when the session next
  reads the message.
- A line that came in no message the mesh names, as the words a
  session was started with, can be asked of nowhere and is kept by
  nothing where it was typed on the session's own machine.
- A room, a worker machine whose config lists no realm, asks
  nothing and keeps as before: its node judges no message it holds,
  and its worker socket serves no such record.
- A line said into the void is another road's, bears no such word,
  and is kept as before.

A line that holds what reads as a secret, by the scrub every tool's
answer passes (`lib/internal/secrets/secrets.ts`), is carried
nowhere and kept in no hypha's record, typed here or carried in: a
need lands in a mesh message on other machines and in another
cell's log, and a record travels wherever its hypha is read. The
session is told the line is its own to pass on with the secret left
out, and the count says why.

One session sends at most 8 lines as needs in an hour, lines on
their way counted with those sent. A line past that goes nowhere, and
the session is told to say so to the person and to send nothing.

## Where a Line Is Kept Whole

The hypha whose work a line is holds it, in its own record, and
nothing system-wide does (`held.ts`,
`lib/internal/quest/documents/person-lines.ts`). The harness writes
it as the message is read, so no session's summary stands between
the person's words and the hypha:

- **A line that stays** with the session it was typed to is kept in
  that session's hypha: one judged its own, one nothing could judge,
  and one that asked beyond and went nowhere.
- **A line that went** is kept by the hypha whose cell it reaches,
  when that cell is handed the need by the mesh or is started with
  it, read back from the need's own text with its sum checked. The
  mesh says on the session's bus what it hands
  (`lib/mesh/handed.ts`), and the line is taken from that, since pi
  tells an extension of a message only where a run reads it: one put
  in while the session rests with its turn held, as a pause holds
  it, or shown as one line among others, is told to none. Where a
  run reads the message as well, the line is taken once. A
  cell started for a need reads the line before it has a hypha, so
  the line waits, eight at the most, until the session has one.
  Beside it goes the mesh's own word of who sent the message that
  brought it, and that message's id, read from what the delivery
  carries and never from the text; `hypha lines` says the sender
  after the session the line names.

Each is an entry in this machine's file for the day beside the
Journey's, `attachments/journey/lines-DAY-from-MACHINE.md`: its
sha256, when and to which session it was typed, how, by what it came,
what the machine's node said of it where one was asked (`node`: its
mark, that it doesn't vouch and why, or the machine it was typed on)
and the words in a fence. A line is held once in a hypha, by its
sum. No session writes the file by hand: the record's gate refuses
it. The hypha's cell sets one thing beside a line, a state, with
`hypha lines`: `live`, naming the machine a behaviour was read on,
when, and the check that read it, or `dropped`, naming why and whose
word. `hypha show` says how many lines the hypha holds and how many
have nothing live against them. `hypha lines` says the node's word
beside each line and counts them: marked, not marked, not asked.

A line typed to a session with no hypha, to a hypha kept home, or to
a session whose lines may not be carried, one shown to be of no
realm on a machine a person sits at among them, is kept nowhere.

## What Is Counted

Four mechanisms in the machine's firings file
(`extensions/firings-workflow`), each line named in `ref` by its sum
keyed under a secret the machine keeps, never by a word of it and
never by its plain sha256:

- **`line-judge`**: held at every line typed to a session whose lines
  may be carried, and at every line that stayed for want of a realm,
  a readable config or anything that shows its session to be of its
  realm; fired where the models answered.
- **`line-need`**: held at every line judged to ask beyond; fired
  where the mesh took the need. A line that went nowhere keeps the
  mesh's reason, without the words of what the need was about, which
  are drawn from the person's line: the phrase and each word of it,
  wherever the reason says one. A line held back because its
  words went already leaves no row: its need has gone.
- **`line-mark`**: held at every line the machine's node was asked
  of, before its judge is; fired where the node holds the line's own
  mark. A line it doesn't vouch for keeps why: it holds none, the
  mark is another session's or from before the line, it refused,
  none answered, or it is from before it kept marks. A line with no
  such row was not asked of.
- **`line-leaves`**: held at every carried line a session asked its
  machine's node of before keeping it, in the session it reached;
  fired where the node says its message may leave. A line kept by
  nothing keeps why: the node marked it as staying, said nothing of
  it, or the mesh named no message to ask of.

So the lines the record keeps for a day can be counted against the
lines judged and carried, and the time between a line and its need
read from the two `at`s. Each line judged also leaves a `line-judged`
entry in its session's log: the line's `ref` as the count has it, the
verdict, the models, the need's id and whom it reached.

The plain sha256 of a short line is the line to whoever tries a few
likely ones against it, and neither the count nor a log's entry read
by itself has the words beside. So both name a line by an
HMAC-SHA-256 of its words (`lib/internal/firings/line-ref.ts`) under
a key made once in the machine's state, in
`line-needs-workflow/line-ref.key`, a file its account alone reads,
in another folder than the count's. The key is never said, sent or
logged. On the machine a line's rows join to each other and to the
record of what was typed; a copy of a row or an entry elsewhere joins
to nothing. The plain sum goes only where the words are whole beside
it, in the need and in the hypha's record, and to the machine's own
node, which is told nothing else of a line.

## Known Wrong

- A line typed to a session begun in a plain terminal on a machine
  a person sits at, on no hypha or on one made before a hypha said
  how its realm came, is read by no model and goes nowhere: no
  starter said a word for it. Every hypha made before 17 December
  2026 is such a one, and nothing stamps the word on it after.
- A hypha made below one whose realm was only taken, by a session
  a starter chose that same realm for, says the realm was chosen.
  So a hypha of the person's own that such a session makes below
  another of theirs, stamped with the first realm by default, shows
  every later session on it.
- The node's judge of what leaves still takes a hypha whose README
  names its realm as shown, so what a session's own tools send from
  such a hypha leaves as before. Only the typed line's road is held
  to the starter's word.
- Any starter's word in a presence shows a session, where the node
  counts only one that says the person chose. Each word is handed on
  only from a session whose own realm was chosen, so each is rooted
  in such a choice; a need such a session sends still crosses a
  link only where the node's own judge lets it.
- A presence and a README, its `realm-chosen-by` line among it,
  are files the session's account can write, a fenced command
  among it for a README, so neither is proof against a session
  that means to lie.
- A line read before its session's first presence is on disk reads
  as one whose realm nobody chose, and is counted and not read.
- A session that only took a listed realm and does that realm's
  work has no line of the person's read for a need or kept. Nothing
  in the count tells such a session from one of the person's own:
  the reason is the same.
- The cell a carried line reaches still reads it: the mesh hands it
  the message, and what its model then writes of the line, in a
  journal or a plan, is the model's. Only the harness's own keeping
  heeds the node's word.
- A node holds its judge's answers in memory alone, the newest 4,096,
  and judges again only the newest messages it reads as it starts.
  A carried line whose answer is gone is kept by nothing.
- A session whose machine names a worker socket asks there, and a
  worker socket serves no record of the kind. On a machine whose
  config lists realms such a session keeps no line typed on that
  machine.
- A line typed in a session's first moment can be judged before the
  node holds the session's presence, and is then marked as staying
  for that node's life.
- A row or an entry written before lines were named by a keyed sum
  holds the plain one, and stays until its file moves aside or its
  log is removed. A need such a row counts as sent is not matched by
  the same words typed again, so those could go a second time within
  the day after a machine takes this.
- Where the key's file can't be read or made, or holds something
  else, a session names its lines under a key of its own for its
  life: nothing is learned from a copy, but its rows join to no other
  session's, so the same words could go from two sessions, and the
  day's count reads its lines as judged by nothing.
- The key lies in the same account's state as the count. Whoever
  copies that whole state has both.
- The judge misses. Measured on 121 lines typed on one cloud machine
  and 19 moved between missions, the pair sent 13 of 20 that ask
  beyond and none of 110 that don't; the lines it misses mostly ask
  where work stands rather than for work. A missed line stays with
  its session, as every line did before.
- The need proves nothing of who typed. Any session can send the same
  frame, and the hypha it reaches keeps it among the person's lines;
  a reader weighs it by who the mesh says sent it, kept beside the
  session it names. The two differ for a true line too where its
  session signs with its hypha's address, since the line names the
  one a session always has, and a need passed on shows who passed
  it. A line a cell was started with has no sender to keep.
- A need nobody works on is refused by the mesh unless the machine
  can start a cell for it, and the session is then told the line is
  its own to pass on.
- A script that drives a pi with a window, as one over RPC does, has
  its prompts read for a need still, as a line said from outside is.
  The node is told `Typed` of none of them, so its answer is what
  tells them from the terminal's.
- What reads as the terminal is pi's own word of where its input came
  from. A program that types at the terminal pi runs in, or a host's
  viewer that hands a line in as its window's, is the terminal to pi
  and is said `Typed`. The node's own proof of which process owns a
  session, and of whether a terminal was joined, is what weighs that.
- The terminal's line is matched to the message pi reads by its sum.
  A line an extension rewrites as input, or pi expands from a
  template's name, is read as other words and never said `Typed`.
  Its sum, and that of a line that never became a message, is kept,
  32 at the most, until the same words come by another road in the
  same load: those would then be said `Typed`.
- The words pi was started with on its command line are no line of
  this road, and neither is a line typed later in the same words.
- A mark is held in the node's memory since its start, 4096 at the
  most. A line asked of after the node restarted, or past that
  bound, is not vouched for though it was typed.
- On a worker machine a mark is never fenced: the worker socket
  can't say whether the session's commands were fenced away.
- A cell can't ask of a line typed on another machine, so most
  carried lines are kept as not asked.
- A node from before it kept marks refuses both requests. The line
  goes as it did before, the session is told so once, and every row
  says why.
- A carried line typed on this machine is kept once the node has
  answered, or a second on where it says nothing. A pi killed inside
  that second keeps none of it; a session that ends waits on it, as
  below.
- The node is asked before the judge and whether or not the line
  goes, so a line within its session's mission costs one more
  request of the node, a second at the most where none answers.
- The same words typed to two sessions in the same moment can go
  twice: each reads the machine's count before the other has written
  to it.
- A session's end, a reload among them, waits ten seconds on lines
  still on their road. A line whose judges take longer leaves no
  count and no note, and stays with its session as every line did.
- What the need is about is said to the session in its note, in the
  judge's words, which are drawn from the line.
- A carried line that reached a session that never came to have a
  hypha is kept by none.
- A carried line is kept as the mesh hands the need over, not as it
  arrives: a cell at rest is handed it with the turn it takes for
  it once the mesh has settled (`lib/mesh/attention.ts`), and until
  then its hypha holds nothing of it.
- A cell that passes a need on as not its own holds the line still,
  until it sets it dropped.
- A secret is known by its shape or by being one the machine holds.
  One of a shape the scrub does not know goes as any word does.
- Live is checked for its three parts, not for its truth: nothing
  runs the check a state names.
