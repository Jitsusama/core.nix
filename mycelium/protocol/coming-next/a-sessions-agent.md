### A Session's Agent

Nothing here is built. No node starts an agent that has no screen,
and no call of the socket carries an agent's lines. This page says
the words a node and a surface would speak of a session's agent, and
what stands today that each would read, so that the words are
mycelium's own and an agent is swapped by changing one adapter.

An agent is the program that does a session's work: it takes what
its person says, asks a model, runs tools and says what came of it.
A surface is anything that shows a session to its person or speaks to
it for them: a window, a page, a list. Today the agent draws its own
screen on a terminal a hold keeps, and a surface joins that terminal.
Here the agent draws nothing. It takes lines and says lines, the node
keeps it, and every surface asks the node, never the agent.

#### What Stands Today

Five roads carry a session to a surface, and none carries its agent's
lines:

- **The presence:** what a session says of itself in a file its
  node reads: how it stands, what it wants of its person, with an
  ask's choices, and its standing lines.
- **The steer:** words left for a session, which it reads at its
  next turn (`Steer`, The Socket).
- **The talks and the messages:** what sessions say to each other.
- **The record:** what a session's agent wrote of each turn, read
  entry by entry (`Entries`, The Socket). It is whole, it is kept,
  and it reads the same on every machine that holds the session.
- **The hold:** a terminal a holder keeps for a program
  ([A Held Session](../a-held-session.md#a-held-session)). It carries
  the program's life: its process, its end, a park and a wake. Of
  what the program shows it carries bytes as they come, kept for
  nobody who joins late.

A hold's terminal is one stream both ways: what is typed is said
back, a line's end is rewritten, and what the program says of its
faults is mixed with what it shows. It hands a reader pieces of
8192 bytes, not lines, and one that falls behind loses pieces. Two
who type into it may land their words between each other's. The
holder writes words of its own into what the program shows, as when
it parks. What wakes a parked program is taken by the wake and never
reaches the program. So a hold as it stands carries an agent's life
and can't carry its lines.

#### The Shape

The node starts a session's agent in a hold whose program has no
terminal: one way in, one way out, and its faults a third way that
goes to the hold's journal alone. Each way carries whole lines, a
JSON object a line, ended by a line feed and by nothing else.

The hold's program is the adapter, one for each kind of agent, and
the adapter starts its agent below itself. It reads the agent's own
lines and says mycelium's; it reads mycelium's asks and says the
agent's own. So the holder speaks mycelium's lines alone and learns
no agent, and nothing past the adapter knows which agent runs. A
word below that an agent has nothing for is left out by its
adapter, never made up, and a surface draws what it is told.

A surface speaks on the node's socket, or across a link to the node
of the machine that holds the session, as it reads a session's
entries today. It never opens the hold itself.

#### What a Session Says

A surface asks `{"Hear": {"session", "after"}}` and is answered
`"Hearing"`, then lines, for as long as it stays. Each line is
`{"n", "at", "part", "says"}` with what its word carries beside
it. `n` counts the session's lines from 1, never again from 1 while
its hold lives. It is the holder's, carried beside the line and
never written into what the adapter said. `at` is when the line was
said, in milliseconds, so a surface that joins late knows how long a
turn has run. `part` is on each line of something the record will
keep as one entry: a reply, what a tool said, words taken up. The
adapter counts parts from 1, and a line the record keeps nothing of
has none. `says` is one of the words below.

| `says` | Beside it | What it tells |
| --- | --- | --- |
| `stands` | `as`, `model`, `waiting`, `filled`, `spent` | How the session stands: `as` is `idle`, `working` or `parked`; `waiting` counts what was said to it and not yet taken up; `filled` is the share of its model's window in use, in hundredths; `spent` is what it has cost, as its agent words it |
| `heard` | `id`, `act`, `text`, `by` | The agent took up an ask: `id` is the one the node gave it, `by` who said it, and `text` the words where the act was `words` |
| `began` | `turn` | A turn began; the adapter counts turns from 1 |
| `piece` | `block`, `of`, `text` | More of a reply as it is written: `of` is `words`, `thought` or `call`; `text` is appended to what `block` held |
| `whole` | `block`, `of`, `text` | A block ended: `text` is all of it, and stands for every piece before |
| `ran` | `call`, `tool`, `with`, `by` | A tool was started with `with`; `by` is said where the person ran it and not the agent |
| `came` | `call`, `text`, `failed` | What a tool has said so far, or all of it once `failed` is said, true or false |
| `ended` | `turn` | A turn ended |
| `kept` | `entry` | The record holds this line's `part` as `entry`, which stands for every line of that part |
| `settled` | `stopped` | The agent will do no more unasked; `stopped` is true where it was told to stop |
| `wants` | `want`, `kind`, `title`, `words`, `choices`, `until` | It asks its person: `kind` is `choice`, `yes`, `line` or `text`; `until` is when it answers itself, where it will |
| `wanted` | `want`, `by` | That want is over: `by` names who answered, or is `itself` |
| `shows` | `where`, `text` | A standing line: `where` names which of them, and no `text` takes it away |
| `notes` | `as`, `text` | Something its person should read once: `as` is `info`, `warning` or `error` |
| `offers` | `text` | Words the agent puts to its person to send or change; a surface lays them in its prompt and sends nothing |
| `named` | `title` | The session's title changed |
| `fault` | `of`, `text` | The agent or its adapter failed at something and says so |
| `hold` | `as`, `text` | The holder's own word: `as` is `starting`, `parked`, `woken` or `ended` |

A reply is told as it is written: a `piece` for each run of text the
agent says, in order, then a `whole` that is the block as the record
will keep it. A surface that drew the pieces draws the `whole` over
them.

No line names its entry while it is written, since an agent gives an
entry its name only as it writes it, after the last line of it is
said. The adapter says `kept` for the part once the record holds its
entry. So the record trails what is heard by one part at most, and
what is heard whole and not yet kept is a wait and never a loss.

Where an agent says less than a word asks, its adapter makes up the
difference from what it sent and read itself, and from nothing
else. It counts the turns. It says `wanted` by `itself` when a
want's `until` passes with no answer sent, since an agent that
answers itself may say nothing of it. It asks the agent how it
stands at each turn's end and after each act, and says `stands`
where that moved, since a model may change with no line said. Of
`stands`, the adapter says `waiting` while the agent runs and the
holder while it wakes. A standing line the agent draws for itself
and doesn't say is left out.

What the holder says of itself is a line of its own kind, `hold`,
and never a word in the agent's mouth.

#### What a Surface Says

A surface asks `{"Say": {"session", "act", ...}}` and is answered
`{"Told": id}` or refused. The id is the node's, made for each ask:
no id a surface makes reaches the agent, so two surfaces joined to one
session can't use the same one. The adapter says `heard` with that
id as the agent takes the ask up, so every surface joined draws what
another said, in its place among the lines.

| `act` | Beside it | What it does |
| --- | --- | --- |
| `words` | `text`, `pictures`, `when` | Says `text` to the session, with each picture of `pictures` as `{"type", "data"}`: `when` is `now`, into the turn that runs, or `after`, once it settles; with neither, `now` |
| `stop` | | Stops the turn that runs, and nothing where none does |
| `answer` | `want`, `value` | Answers a want: `value` is the choice, true or false, or the words; no `value` lets it go unanswered |
| `runs` | `command`, `tells` | Runs `command` for the person where the agent runs; `tells` is whether the agent reads what came of it |
| `does` | `name`, `with` | An act of the agent's own, by the name it listed |

Words go whole or not at all. Where a picture makes an ask longer
than one line may be, the ask is refused with its words, and
nothing the person typed is sent without what they laid beside it.

What the person runs is told as a tool is, `ran` then `came`, with
`by` the person.

An agent takes other acts than these: choosing a model, how hard it
thinks, making its record smaller. What one takes it lists, each
with a name and a line of words, in answer to `{"Acts": {"session"}}`,
and a surface sends one by that name as `does`. So a surface shows what
this agent can do without knowing the agent. Where an agent lists
none of its own acts, its adapter keeps the list.

A want is answered once. The first answer the node reads is the
one, every surface is told `wanted` with who gave it, and a later
answer is refused as answered already, naming who.

An ask to a parked session wakes it and reaches it. The holder
keeps what is said while the agent wakes, sixteen asks at most, and
hands them over in the order they came; a seventeenth is refused
with how many wait. It keeps the same sixteen while an agent that
runs is slow to read.

#### History and the Edge

A session's history is its record, and the hold keeps no second
copy of it. The hold keeps the edge: a run of its newest lines,
numbered, whole, in memory and in no file, bounded in lines and in
bytes. The holder reads no line's words, so the run may hold more
than the record lacks.

A surface that joins reads the record to its newest entry, then asks
to hear with an `after` of 0, which is the run from its oldest line.
It draws no line of a part that a `kept` names, since the record
holds that part, and reads the record on where a `kept` names an
entry it has not read. It draws every other line. So it draws
nothing twice. The first word of a session is reached by reading
its record back, as it is today.

A reply longer than the run has lost its start for a surface that
joins while it is written. That surface draws what the run still
holds and the reply whole once it is kept.

A surface that falls behind is not handed half a line. Past the run's
bound the node lets it go with one word: the number of the oldest
line still kept. It then reads the record again and asks from
there. The numbers the run is bound by, in lines and in bytes, are
RETRIES.md's to hold once the run is built; a line longer than the
bound for one is refused at the adapter and told as a `fault`.

A record is read while a turn runs: each entry is written whole, in
one line. It is not only added to. A session begun again may have
its record written anew, and going back in a talk adds entries that
follow an older one. Neither happens while a turn runs, and a
surface that finds an entry it drew gone reads the record again.

#### Who Is Behind a Session

Today a person is behind a session while a terminal of theirs is
joined to its hold (`Joined`, The Socket). An agent with no screen
has no terminal to join. Here a `Hear` held open from the person's
own login counts as a join for as long as it is held, and one from
a session never does.

#### A Yes That Is the Person's

Some wants are the person's alone to answer: a yes to something a
session may not grant itself. Today such a yes is given at the
session's own terminal, which only its person joins. Here an
`answer` to such a want is taken only from the person's own login
on the machine the surface runs on, as a join is (`Joined`, The
Socket), and one from a session is refused. Where the surface and
the session are on two machines, the session's node takes the
answer only from the machine that made its own, over a link whose
key proved that machine, as it takes who asked a start (a start's
`asked`, The Socket). From any other machine it is refused, and
how two machines neither of which made the other would prove it is
not settled. That is the case of a surface on one of the person's
machines showing a session on a machine another of theirs made:
there the answer is given from a surface on the maker.

#### What Falls Away

A hold of an agent with no screen has no size, no title of its
terminal, no modes and no focus, and holds back no echo. What a
surface drew by joining a terminal it draws from the lines above. A
hold of any other program stays as it is.

#### What Is Not Settled

| Question | What stands today | What would settle it |
| --- | --- | --- |
| A yes of the person's between two machines neither of which made the other | A node takes who asked a start from its maker alone | A proof a node gives another that its asker is the person |
| Panels an extension draws, and lines an agent draws above its prompt | An agent with a screen draws them itself; with none, an ask for a panel fails and a drawn line is not said | A line of its own for each kind of panel, or the panel left out and said so |
| The run's bound | Nothing shown is kept | Its figures, measured on a long reply |
| A host that runs many conversations in one process | Each is a session of its own to its node, and one program holds them all | Whether each has an adapter of its own, or the host is one |
| More than one agent a session | One program a hold | Nothing yet asks for it |
