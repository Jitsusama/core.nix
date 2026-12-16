### An Ask That Outlasts Its Session

Nothing here is built. An ask put to the person lives today in the
presence of the session that asked, and goes from the person's list
when that session moves, ends, or runs on a machine that was
stopped. This page says what a node would keep of each ask, whom it
would tell, and how an answer finds the work that asked, so that
what waits on the person waits where the person is and can be
answered there whatever became of its session.

#### How an Ask Stands Today

A session says what it wants of its person in its presence: a
want, with its choices, or a look. A machine that shows the person
lists what the presences it hears say, and answers by a `Steer`
into the session's inbox (`Steer`, The Socket). So the ask is as
long-lived as the presence. A session that ends takes its asks with
it; one carried to another machine says them again only if its
harness wrote them into the carry and the harness it lands on reads
them; and a machine that is stopped says nothing, so its sessions'
asks leave the list though the work still waits on them. An answer
given in any of those moments is a file in an inbox no session
reads, and one given to a session that runs but no longer holds the
want, or raised it again, is refused by the session and reaches
nothing.

#### What a Node Keeps of an Ask

A node keeps one record for each ask laid at it, in a book of its
own beside the book of starts. A record holds:

- `session`, the id of the session that asked, and `id`, the ask's
  own: a want's `<kind>@<since>` or a look's id, as its harness
  wrote it when the ask was first said. The two are the record's
  key, `ask:<session>/<id>`. A session's id is the same on every
  machine it runs on and the ask's is carried as it was written,
  so the key names no machine and a move doesn't change it. A
  roll to a fresh log does: it gives the session a new id, and the
  node moves the key with it, below. An id that holds a `/` is
  refused.
- `quest`, the quest its session says, and `address`, the first its
  presence lists.
- `kind`, `said`, `asked` and the `ask` it may be answered by, each
  as a presence's want says them and held to the same lengths (The
  Socket), and `grants`, `true` where its session says the answer
  grants what the session may not grant itself, as an approval
  does.
- `raised`, the harness's count of its raising as last laid, which
  a session holds an answer to and which begins again with each
  process; and `raisings`, the node's own count, which goes up by
  one each time a lay's `raised` is another than the one held and
  never begins again. A `Steer` answers by `raised`; a list rings,
  and puts a row off, by `raisings`.
- `digest`, the SHA-256, in 64 lowercase hex digits, of `kind`,
  `said` and `asked`, then the count of the choices and each
  choice's `value` in order, each of them written as its length in
  bytes in decimal digits, a colon, then its bytes, and the count
  as its digits and a colon. An ask that says no `asked` writes it
  as of no bytes.
- `laid`, when the node it was first laid at kept it, in
  milliseconds since the epoch by that node's clock. It never moves
  after, on that node or another.
- `keeper`, the machine whose node keeps it now.
- `ended`, when its session ended, once it has, as the keeper's
  node read its hold's end.
- `state`, exactly one of four, below.
- `replaced`, where it took the place of a record the person had
  answered or cleared: that record's state and its `at`, so a list
  can say the ask changed since the person last met it.

A record is one `laid` of its key. A lay under a key the book holds
is the same record where the record is `standing` and the digest is
its own: its `raised` becomes the one laid, and its choices'
labels and descriptions, which the digest leaves out, become those
laid; where any of them moved it is told. A lay under a key whose
record is `answered` and not yet read moves nothing and is given
the answer, below, so no lay loses what the person said. Any other
lay under that key, of another digest while the record stands or
of any once it is read, cleared or taken back, is a new record
that takes the old one's place. A node gives such a record a
`laid` later than the old one's by a millisecond at the least,
whatever its clock says.

A look is laid by its id and its `raised` alone. What its row
shows is the look's own, which a machine that shows the person
keeps already and past its session; where a look and a record say
one id, the row shown is the look's and the record's state is its
state.

A secret ask is never laid, so no book holds a line of one and no
list shows one from a record: its value goes by its own road
([A Worker's Secret Ask](../the-socket/a-workers-secret-ask.md#a-workers-secret-ask)).

#### How an Ask Is Laid, Read and Taken Back

A process in a hold asks its own node, on the worker socket. The
node finds the hold and its session as `AnsweredOwn` does, so no
session lays, reads or takes back as another
([The Person's Answer](the-persons-answer.md#what-a-session-asks)).

`{"AskOwn": {"lay": RECORD}}` lays an ask, where `RECORD` holds
`id`, `kind`, `said`, `raised` and, where it has them, `asked`,
`ask` and `grants`; the node fills in the rest. It is answered
`{"Ok": {"AskOwn": {"state": "standing"}}}`, with one case apart.
Where the book holds, under that key, a record `answered` that no
session has read, the lay is given the answer in its place,
`{"Ok": {"AskOwn": {"state": "answered", "digest": "<digest>",
"answer": ANSWER}}}`, with the digest of the ask it answered, and
moves nothing; the session takes the answer or leaves it, says it
read it, and lays again what it still asks. An answer to a record
that `grants` is so given only to a lay of the record's own digest
and within twelve hours of its `at`; any other lay is a new record,
so a yes is used once, for what it was given to, and never long
after the person gave it.

`{"AskOwn": {"read": "<id>"}}` says its session took the answer;
the record gains `read`, the session and when. A session asks it of
every answer it takes, whether it still held the want or not.

`{"AskOwn": {"back": "<id>"}}` takes one back.

`{"AskOwn": "mine"}` is answered with each record the book keeps of
its session: `id`, `digest`, `raised`, `state` and, where it is
`answered` and not read, the `answer`. A session started again asks
it once, takes what it hasn't read and takes back what it no longer
asks, since what it held of them went with its process.

`{"AskOwn": {"rolled": "<session>"}}` says its session was rolled
to a fresh log and names the id it had. The node moves each record
it keeps under that id to the session's new one, its `laid`, its
`raisings`, its state and all else of it as they were, and tells
it as one record that moved, so a list keeps one row and rings no
bell for it. It moves only records of a session that ran in the
hold that asks, by the node's own list of what it held, so no
session takes another's by naming it. A session asks it once, as
its first word after a roll, and `mine` after.

A session is named its worker socket by `MYCELIUM_WORKER_SOCKET`.
A hosted conversation is named none, since the person is behind
it, and lays no ask.

A presence goes on saying its wants as it does today, and a node
from before the ask answers `AskOwn` as no ask of the worker
socket; the session then stands as it stands today. Where a record
and a presence say the same key, whatever lists them shows one row,
the record's.

#### Whom It Is Told

The node that keeps a record tells it over each link it holds to a
machine that shows the person: as it is laid, and each time its
state, its `raised`, its `keeper` or its `ended` moves. As such a
link opens it tells the whole of its book: each record that isn't
settled, and by key, `laid` and state each that is settled and not
yet let go. The telling's first frame says the name of the book, 32
hex digits drawn when the book was first written, and how many
records the telling holds. So a link that was down is told all it
missed as it returns, and nothing is sent again on a clock.

A machine that shows the person keeps what it was told, in its own
book, by keeper and key. It lists a record whether or not it hears
the keeper: a machine that was stopped, or a link that is down,
takes no ask from the person's list. Of such a record it says
beside the ask that its machine isn't heard, and since when.

What a keeper tells as a link opens is the whole of what it keeps,
so a record the told machine holds under that keeper and that book,
and that the telling doesn't name, was settled and let go while the
link was down, and is let go there too, with a line in its log. It
lets none go until it holds as many records as the first frame
said: a telling cut short lets nothing go, and is told whole again
as the link next opens.
Where the book's name is another than the one it was told them
under, the keeper lost its book: the told machine keeps every
record it held of it, `standing` still, and says of each that its
keeper keeps it no longer.

Today a machine that shows the person is the machine that made the
keeper's, and no other: a machine's own word that it shows the
person is believed of none, or an ask's words would go to whichever
machine said so. And today the telling has no road. A worker
machine's link is dialled by the machine that made it, and its end
on the worker runs apart from the worker's node, which hands that
end nothing of its own. The telling waits on a node handing a
proved end its records, one road for biddings, arrangements and
asks.

No machine is the one place asks are kept. Two machines that show
the person are each told by the keeper and each keep the record;
which is believed where they differ is the state's own order,
below.

#### The Four States

`standing`: laid, and neither answered, cleared nor taken back.

`answered`: the person answered it. The record gains `answer`: the
choice's `value`, or `words`, the hash of the person's words as The
Person's Answer reckons it; `at`, when; `on`, the machine answered
at; and `raised`, the showing answered. Where the person gave
words, the node answered at keeps them beside the hash, and they go
with the answer wherever it is handed, until a session has read it;
then each node lets the words go and keeps the hash. An ended
session has no inbox to hold them, and an answer that said it was
given must reach the work whole. They are 16,384 bytes at the most.

`cleared`: the person took it from the list without answering. The
record gains `cleared`: `at` and `on`, and `bound`, `true`, where a
node cleared it at its bound and no person did.

`back`: its session took it back. The record gains `back`: `at`.

A record leaves `standing` once and never returns to it. States are
held against each other only between two tellings of one record,
the same key and the same `laid`; of two records of one key the
later `laid` is the record, whatever the earlier's state. Where two
nodes say different states of one record, `answered` is believed
over `cleared`, `cleared` over `back`, each over `standing`, and of
two of the same state the one with the earlier `at`, then the one
whose `on` is first by its bytes; so the person's first answer
stands, and an answer is never lost to a session that gave up
waiting a moment later.

#### How the Person Answers and Clears

Whatever shows the person asks the node of the machine it runs on:
`{"Ask": {"answer": {"key": "<key>", "laid": N, "value":
"<choice>"}}}`, or `other` with the person's words, and `raised`;
and `{"Ask": {"clear": {"key": "<key>", "laid": N}}}`. Each is the
person's alone and proved so as an answer's `Steer` is (The
Person's Answer); a `Steer` whose `act` is `answer` and whose
`want` a record keeps is taken the same road, whether or not any
presence says the address it names. The node writes the
state into its own book and answers, waiting on no link, so the
write is answered in the time its own disk takes. It then tells the
keeper over its link.

The keeper writes the state and lays the answer in the session's
inbox as a `Steer`, which carries, beside what an answer carries
today, the record's `said`, `asked` and `laid`, so a session that
no longer holds the want is still told what it asked, when, and
what the person answered. It lays no answer to a record that
`grants` past twelve hours of its `at`, nor to any session but the
one that asked: it makes the record new, `replaced` saying it was
answered, and tells it, so the row comes back to the person. Where
the keeper isn't heard the answer stays with the node answered at,
which hands it on when the link opens, or to whichever node next
keeps the record.

The records a node keeps are listed as the `ask` kind of the daemon
interface, each by its key, and on a machine that shows the person
by keeper and key. A record says `kind`, `said`, `asked`, `ask`,
`address`, `quest`, `laid`, `grants` and `replaced`, since a row is
drawn from them; its live fields are `state`, `raised`, `raisings`,
`keeper`, `ended` and `carried`
([The Daemon Interface](../the-socket/the-daemon-interface.md#the-daemon-interface)).

#### A Session That Moved

A carry takes its session's records with it. The node left hands
those that are `standing`, or `answered` and not read, to the node
arrived at, node to node over a link, each `laid` as it was; that
node takes them into its book as it admits the session, names
itself `keeper`, and tells the machines that show the person. None
goes by the handover's files, which any command of the quest may
write: a record read from there could say the person answered what
nobody asked. The node left then keeps of each only its key, its
`laid` and `carried`, the machine it went to and when, and tells
that. A record carried is in none of the four states at the node
left and is settled there. A machine that shows the person lists
it under the node it went to, as not yet heard from it, until that
node tells it, so the ask stands on the list through the whole of
the move.

Where it lands, the session asks `mine` before it lays, and lays
again nothing its node holds by that id. A carry scrubs and cuts
the words of a want it takes along, so the session's copy may read
another digest than the record; the record, carried node to node,
is the one the person was shown, and it stands. A harness that
lays its copy anyway makes a new record in the old one's place,
by the rule above, and a yes given to the old one is not its.

A look's record is carried as a want's is. The look itself goes
by the handover: the harness names there the session's own
standing looks, the newest 16, and writes each where the session
lands before it places the log, so its row there shows the look's
own words. Four kinds stay behind, and of each the row where the
session lands has only the record's words: a look written over
two lines, one only its own machine opens, any past the 16, and
one another session of the quest laid. A want that was asked by a
look is carried without its tie to that look.

A node that can't take records, or that no link reaches from the
node left, refuses none of the carry: it says no `takes_asks`
among what it declares of itself, a word of the node's own and not
its harness's, the node left stays their keeper, and the answer,
when it comes, is handed to the session by a `Steer` over the link
as today.

#### A Session That Ended

A record whose session ended stays `standing`. It is still the
person's to answer or to clear, and no clock ends it. What the list
says of it is that its session ended, and when.

Its answer is kept for the work, and given once: to a session that
runs again under the record's `address`; where none does, to the
session whose presence says the record's `quest` as its own; where
none does, to the newest that says the quest. Only a session in a
hold of its own is given one, and no pi a fleet or a council runs
under the quest. The keeper lays it in that session's inbox as it
lays any, and the record is read by that session. Where that
session runs on another machine than the keeper, or the keeper
keeps the record no longer, the node answered at hands the record
to that machine's node over its link as it hears the session's
presence, and that node is the keeper from then on.

#### What Stands in Its Place Today

Until a node keeps a record, one program on one machine keeps what
it can of an ask: the agents daemon on the machine the person works
at, from the presences its node hears. Each row below is on main,
and each closed one way an ask was lost. Together they are the
cases a node's record must hold before it takes that program's
place, and none of them reaches an ask whose machine was released
or a person at a second machine.

| What stands, from December 2026 | What it does | What it leaves |
| --- | --- | --- |
| An unheard session's ask keeps its row | The daemon keeps what a session asked while no node says that session, and the row takes an answer or a putting off; the answer is given once the session is heard again | Kept on the one machine, 64 answers at the most, by a program that is no node |
| His own words for an ask that offers no answers | The row of an unheard session's ask with no choices takes what he types, and says it is kept until the session is heard again | The same keep, and the same bound |
| A kept answer handed on as words | Where the session comes back no longer asking, his answer is handed to it as a talk marked as a program's; a gate's yes is never worded | A yes to a gate that its session no longer holds reaches nothing, by design |
| A lost answer is said | The answer is kept in the daemon's memory alone, so that no program that writes its file can forge a yes; its file keeps that he answered and when, never what, and the ask comes back saying when he answered and to answer again, on an unheard session's row and on a returned one's | The answer itself goes with the daemon each time it stops, as at every update |
| What waits on the person goes with a move | A carry takes a session's waits and its newest sixteen looks to the machine it lands on, where its presence says them again | Only where the harness at both ends is new enough to write and to read them; a want asked by a look arrives without its look's name |

#### The Order It Is Built In

Five steps, each landed by itself and each proved on real machines
before the next begins. No step takes a road away before the one
that replaces it is live, so an ask is never worse off than today.

1. The record and its book. A node takes `AskOwn` at the worker
   socket, keeps the book beside the book of starts within the
   bounds below, and says each lay in its log. A harness lays
   beside its presence and reads `mine` as it starts. Nothing the
   person sees changes. Proved by a session started again that is
   given by `mine` what it laid before.
2. The telling. The keeper tells each machine that shows the
   person, whole as a link opens and by one line as a record
   moves, and that machine's list reads records where its node
   says them and presences where it doesn't. It waits on the first
   unsettled row below, the road a worker's node tells its maker
   by. Proved by an ask that stays on the list through its
   machine's stop.
3. The answer. The machine answered at hands the answer to the
   keeper, which writes it and gives it to the session by a
   `Steer`, or to the next lay. The daemon's keep in memory, its
   bound of 64 and its word for a lost answer go in the same
   change. Proved by an answer given while the keeper's node is
   down and read once it is up.
4. A session that moved or ended. The keeper hands its record to
   the node of the machine the session lands on, and an ended
   session's answer is given to the work as this page says. The
   carry's own copy of a want goes then. Proved by a move between
   two cloud machines with an ask standing and answered after.
5. The presence says no wants. Once every machine that shows the
   person reads records, a harness stops saying its asks in its
   presence, and a node refuses none that still does.

Steps 1 and 2 need a node on every machine a session runs on that
is at or past the step; a node from before it leaves its sessions
as they stand today, and the list says both.

#### What an Ask Costs

These are what the page asks of the code; RETRIES.md says them once
it is built.

| What | Bound |
| --- | --- |
| Records a node keeps, not settled, of sessions that run or rest on its machine | 512; a lay past it is refused and no older record is let go |
| Records of one session that aren't settled | 64; nothing bounds the looks a session holds today, one to a target, and a presence says its newest 16 |
| Records a node keeps, `standing`, of sessions that ended | Counted apart, so they refuse no lay; 1,024, past which the oldest is `cleared` by the node, saying `bound`, with a line in the log, and told |
| One record, as written | 16,384 bytes; a lay past it is refused. Each is a file of its own in the book's folder, so a lay writes its own record and no other |
| A keeper's book | 1,536 records that aren't settled, so 24 MiB at the most, and the person's words beside each answer not yet read |
| Lays and takings back of one session that move a record | 120 an hour; refused past it until the oldest of the hour passes |
| A record `answered` and `read`, `cleared`, `back` or carried away | Kept 24 hours after, then let go |
| A record `answered` that no session read | Kept 30 days, then let go with a line in the log |
| What a machine that shows the person keeps | What each keeper it holds a link to may keep, 24 MiB a keeper and so 480 MiB of twenty; of keepers not heard for 30 days, 8,192 records in all, past which the oldest is let go with a line in the log, and never one of a keeper it hears |
| A telling as a link opens | The keeper's whole book once, in whole records, in as many of the link's frames as it needs, the first saying how many |
| A telling as a record moves | One line to each link that shows the person; none again |
| An answer the keeper didn't hear | Handed on once as its link opens; no clock |
| The log | One line, by key, for each lay that moves a record, each state a record takes, each handing on and each letting go; a lay that moves nothing says none |

A lay past a count is refused as `NAME keeps 512 asks put to its
person, the most it keeps; take one back, or ask again once one is
answered`, the same with `64 of this session's`, or `NAME takes 120
lays an hour of a session; ask again in MINUTES minutes`; one past
the bytes as `NAME keeps an ask of 16,384 bytes at the most and
this is BYTES; ask in fewer words`.

#### What Is Not Settled of an Ask

| Question | What stands today | What would settle it |
| --- | --- | --- |
| The road a worker's node tells its maker by | The end of a link on a worker runs apart from its node and is handed nothing | A node handing a proved end its records, for biddings, arrangements and asks alike |
| Which machines show the person | The machine that made the keeper's, alone | A machine's word that a person works at it, which a link can prove |
| Two machines that show the person, neither of which made the other | Each is told by the keeper, and neither tells the other | An answer told from one to the other, by the keeper or a link between them |
| A keeper that was released, not stopped | Its book is gone; the machines that show the person keep what they were told | The node answered at handing the record on, as for a session that ended |
| A record of more bytes than one of the link's frames | No frame's size is said for it | The link's word on a frame, in RETRIES.md |
| An ask a session lays for the person of another realm | No link crosses a realm with it | Realm Flows' word on an ask |
| An ask's id through a carry | A carried want's `since` is kept where it lies within thirty days before the clock of the machine it lands on and not after it, and spelled afresh past those, as where the machine left runs ahead; its id then moves and the ask is two rows, so of a question raised within the two clocks' difference of the move | The harness's own id, written once and carried untouched |
| A roll to a fresh log | Whether a node's list of a hold keeps the id its session had is not read | The node's read of it, or the harness's own id for the ask, which no roll moves |
| A session on a machine that shows the person | A session on the home machine is named no worker socket, so it lays no ask and stands as it does today, by its presence, until it moves | The same asks at that node's own socket, or a worker socket named to the sessions that node holds |
| A look laid from a machine that keeps no look of it | Its row has only the record's words | The look's own words carried in the record, or its file told as the record is |
| A want asked by a look, through a carry | The want is carried without its look's name | The look's name carried with the want |
| The key of a list that clears | A list holds a row out until its ask changes, and clears none | The list's own word for it, which asks `clear` |
