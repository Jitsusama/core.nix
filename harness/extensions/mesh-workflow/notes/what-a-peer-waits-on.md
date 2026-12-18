# What a Peer Waits On

A peer that has asked its person something, is held at an
approval, or ended an unattended run blocked can do nothing
until he answers, and its presence would say only that it is
idle. So while it waits, its presence carries `wants`:

```json
{
  "id": "question@2026-10-22T08:00:00.000Z",
  "kind": "question",
  "since": "2026-10-22T08:00:00.000Z",
  "said": "Which launcher?"
}
```

`kind` is `question`, `approval` or `blocked`; `since` is when
it began waiting; `said` is what it asked or said, on one line
of at most 120 characters. `id` is its kind and `since`, which
stay put while `said` changes with a count of calls held, so a
launcher keys its notice by `id` and posts it once. `asked`, where
there is more to say than the line holds, is the whole of what it
asked, its paragraphs and indentation kept: the reply a run ended
asking or blocked on, the ask tool's questions, or the calls held
while the person was away. It is at most 4000 characters; a longer
one keeps its start and its end, where the questions are, and says
how many characters its middle cut. A credential it quotes is put
out of sight before it is said, since every peer reads a presence.
A reader shows it in full and falls back to `said`; an older
harness leaves it out, and a reader ignores one past 4000. `held`,
present only as `true`, says an `approval` is calls held while the
person is away, which nobody can answer until they are back: a
launcher that rings for an approval can leave it be. It comes and
goes under one `id` as an approval somebody can answer is raised
over it and lowered, and an older harness says such a want with no
`held`. `answer`, present only as `true` and only on a `question`,
says the want is a reply that answered a line the person wrote and
asks only to be read: a launcher can sound it otherwise than an
ask. An ask raised over it is a want begun anew, with a start and an
`id` of its own, and the answer is said again as it was once that
ask ends; a session that asks anything else says that one first. An
older harness, and a session reloaded onto this code and not yet
restarted, says an answer with no `answer`.

`unanswered`, present only as `true` and only on an `approval`
that offers no `ask`, says the panel this want stood for went
unanswered and was taken back: it marks the session and asks
nothing new. Its session refuses calls that need a yes until the
person is seen there, so a launcher lists the session as wanting
them and rings nothing for the mark. It comes up under the `id`
and `since` the panel's ask was said under and says no count,
and it ends once the person is seen. A session started again in
another process says it again under that `id` and `since`, read
from the session's file of kept rows, so a harness laid afresh
takes no mark off their list. It ends too as a run of its session
ends that leaves no ask of the person standing, and is said again
under that `id` and `since` at the next call the session refuses
for nobody being there. An older harness, and a
session reloaded onto this code and not yet restarted, says such
a mark with no `unanswered`, as any approval; a reader that names
an ask by its want and its count together then takes it under
another name than the panel's.

Each kind stands until it is
settled, and while more than one stands, presence holds the
one that has stood longest. The field is absent when nothing
waits. The desktop reads it to mark a session that wants Joel, and
posts the one notice for it;
a peer can read it, and `mesh_groups` lists it, so none is
waited on as though it were free.

`writtenTo`, present only on a `question` the session itself asked
and on a `blocked`, is when a line of the person's came for it, as
an ISO time. Their line ends no such ask: the want stays as it was,
`id`, `since` and `ask` unmoved, and carries this from their line
until it ends. From that second a reader shows it as answered then
and never as waiting on them, and rings nothing for the field. Only
the session's reply settles it, and every reply ends the want: one
that asks the same again raises a want anew as it ends, with a new
`since` and `id` and with `firstSince`, when the ask first stood,
which a reader shows as asked again and rings for once. A run that
ends with no reply (stopped, wordless, or ended with its process)
leaves the want as it is, mark and all, so the field never leaves
a want that goes on standing. `mesh_groups` lists such a peer as
answered by its person, not as waiting on them. An older harness
says the want without the field as such a run ends, or as a reply
ends on the same ask, and one older still ends the want at their
line and never says it.

`ask`, where the want has one, is what it offers for an answer:
its `choices`, the one it would choose, and whether it takes the
person's own words (`allowOther`). A look's ask also says which
lay of the look it is (`lay`, twelve hex made where the look is
laid anew and kept where it is laid again in place), so an
answer kept for one look meets no later look in the same words;
a look laid before looks carried one says none, for as long as
it stands. A reply marked `Needs you:`
and a run ended blocked say an `ask` of no choices that takes
words (`lib/internal/session/line-ask.ts`), so a launcher can
offer the person a place to write where they are; the mesh hands
those words on ([Steer](steer.md)). A panel still open says its
own ask or none, an answer kept to be read and a held call say
none, and neither does an older harness: a reader offers words
only where the want says so. A session reloaded onto this code
with such an ask standing says none for it until it asks or
starts again.

Beside it, `wanting` lists every want standing, oldest first,
each with `forPerson`. Every want is the person's but a secret
ask sent home, which their own machine answers. Until 10
December an orchestrated session's question was listed with
`forPerson` false, as its orchestrator's to answer, and never
made `wants` or the `waiting` state; the person asked that each
session speak for itself, so it is theirs to see whoever is
above the session.

A session its node says was started as a rehearsal
(`lib/internal/session/rehearsal.ts`) says each question and each
run ended blocked with `rehearsal: true` on the want, in `wants`
and in its entry of `wanting`, written only where true. It is a
rehearsal's want: the person's machine keeps it off every list,
bell and count of theirs. The mark is the session's own word, so
a reader honours it only where its node says that session's start
was a rehearsal too; where the two disagree the want is shown as
any want is. Peers read such a session as stopped on its want, as
any other: `mesh_groups` and `mesh_send` name it among those
waiting. No other kind bears the word. An approval and a secret's
ask are refused as they are laid there, and one raised all the
same is said in no presence. What such a session lands is told to
its repository's network and kept out of its presence's
`landings`, which the person's list reads. A line the person types
in its window ends the rehearsal for good: each want that stands
is said again at once with no mark, under the start and the
raising it had, and none after bears one, so a reader shows them
as any session's though its node still says the start was a
rehearsal.

The session says each want as it starts and ends, over the bus
(`session:wants:v1`, see `lib/internal/session/wants.ts`): a
panel left unanswered (after five seconds where somebody may be
at its window, at once where its window says nobody is), calls
held while away,
a run ended blocked, or a reply marked `Needs you:`. A
want is never read back from a presence file, only heard from
the process that raised it, so a session restarted waits on
nothing but what its own file keeps and its start says again: a
row held for the person's word, and the mark of a panel left
unanswered. The mesh listens from the moment it loads and holds
what it heard until its peer is made, since a reload with a
panel still open says its wants again as the session starts.

A session about to rest an unattended run blocked asks what will
wake it (`session:wakers-ask:v1`, see
`lib/internal/session/wakers.ts`), and the mesh names what of its
own is out ([`wakers.ts`](../wakers.ts)): a hold it waits on, a question it asked
in the last two hours that a peer it named has yet to answer, and
a Needs You item it filed that is not yet settled. Away mode sends
a blocked run with none of these, and no job of its own, back once.

A spawn that has its machine's node start a session tells the node
which cell asked, by the address the spawning session signs with.
Only the mesh knows that address, so the spawn asks for it
(`session:signing-ask:v1`, see `lib/internal/session/signing.ts`)
and the mesh says its peer's, read afresh, before the ask returns:
its hypha's while it holds it, and its own where another live
session of the hypha does.

What a session lands is its status, so presence keeps it
rather than leaving it to be sent. Each change merged through
`review_offer merge` and each plan item ticked with `hypha tick`
is said over the bus (`session:landed:v1`, see
`lib/internal/session/landings.ts`), and presence carries the
newest five from the last day as `landings`:

```json
[{ "at": "2026-11-01T15:00:00.000Z", "ref": "agentic-harness.pi#920", "what": "Carry Background Jobs Across a Rollover" }]
```

`ref` names a change as `repo#number` or a plan item as
`DOCUMENT#item`; `what` is one line; an optional `person` says
what it means to the session's person, which a merge carries
when `review_offer merge` is given `person`; and an optional
`url` is where a person opens it, which a merge fills with the
change's web page, since `ref` drops its owner. A ref landing again takes
the earlier one's place, and an unticked plan item is taken back
(`session:unlanded:v1`). Landings are read back from the
session's own presence at start, and from the one it rolled over
from, so they outlast a reload and a rollover.

A session takes a landing it said by mistake back from its
person's list with the away tool's `withdraw`, as
`landing:` and the ref. The tool asks the peer over the bus
(`session:landing-withdraw-ask:v1`, see
`lib/internal/session/landing-withdrawn.ts`), and presence says
which of its `landings` are taken back as `landingsWithdrawn`:

```json
[{ "ref": "agentic-harness.pi#920", "at": "2026-11-01T15:00:00.000Z", "withdrawn": "2026-11-01T15:20:00.000Z" }]
```

`ref` and `at` are the landing's own, letter for letter, and
`withdrawn` is when its session took it back. The landing stays
in `landings` and in the month's history: a reader that lists
landings for the person leaves a withdrawn one out and marks
nothing read. A mark is said for as long as its landing is, so
after a reload and a rollover too, and nothing takes one away;
a ref that lands again is another landing and carries none.
Only the session's own landings are in reach, and never an
approval or its posts on a change. An ask put before the peer
is made is left unfilled, and the tool says nothing was
changed.

A change merged is also told, once, by the mesh itself, to its
repository's network: `agentic-harness.pi#920` goes to
`#repo/agentic-harness-pi` as one fyi naming the change, what it
is, the `person` line and the `url`, signed by the session that
merged it ([`landing-notes.ts`](../landing-notes.ts)). A merge that
said its change alters nothing the person meets keeps no line, and
its note says "For the person: nothing." in the line's place. The
note then says what the merge said of its own landing, a sentence
each where it said one: "Merged as" the first twelve characters of
the `commit`, "Undo:" its `undo` and "Known wrong:" its `wrong`,
so no writer says them in a line of its own beside the note. A
merge the mesh found says none of the three, and a hypha kept home
none of its session's words. The sessions working in that
repository are the ones who rebase over it, so they hear it,
rather than an orchestrator above them all; the person reads it
in the launcher's Landed. A ref already in presence tells nobody
again, a landing said before the peer starts is kept but not
told, and a plan item ticked tells nobody.

A quest that has spent past a bar with nothing of it on a machine
the person works at is told too, once a bar, to the quest's own
web: the one line the spend ledger's extension read
(`lib/mesh/past-the-bar.ts`) goes as an fyi to the session's
`#quest/` group, which reaches the sessions on that quest and the
quests under it on any machine, and nobody wider. It says the mesh read it and
the session did not write it, starts no turn, and goes neither to
the person nor to an orchestrator. A session on no quest tells
nobody.
