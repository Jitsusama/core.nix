### Chemosense

A cell that lacks context asks which quest's record holds it, without
a file of that quest. A chemosense asks the swarm's own quest records
which of them say a need's words, and watches nothing: it is no sense
of a source outside
([Receptors](receptors.md#receptors)).
Each node answers of its own machine's records, and a worker
machine's node asks the machine that made it besides, and the
workers beside it where that machine says nothing; a machine asked
passes the ask to no other. No document crosses a machine to be
searched,
since a store sent whole is more than a network carries: what is
said is a few rows, each a quest, a document's name and a short
passage.

An ask reaches two machines while the machine that made a worker
answers: the asker's own, and that machine, which holds what its
workers keep. Where that machine says nothing the workers beside the
asker are asked in its place. One asked on a person's own machine
reaches that machine alone, so of a person's two machines and three
workers an ask at a worker reads two of the five, or its own and the
two workers beside it while their maker sleeps, and an ask at home
one.

On the node's own socket
`{"Chemosense": {"words": ["night", "repack", "pr-42"], "most": 5}}`
asks. Its bounds are its own, and one past a bound is refused whole,
`{"Err": why}`, never cut, in words that name the bound and end on the
ask that keeps it:

- `words`: 1 to 12 words, each 1 to 32 characters, so 128 bytes at the
  most, of letters, digits, `-` and `_` with a letter or a digit among
  them. They are matched without case. A word of parts joined by `-`
  or `_` is said where its parts stand one after another, joined by
  one `-` or `_` or with only blanks between them, so `pr-42` is said
  by `PR 42`; a part alone says none of it.
- `most`: 1 to 5, the most rows a machine answers. It is never left
  out.

A key this ask doesn't know refuses it whole, naming the key, and a
node from before the ask answers `not a request: …`.

The answer is `{"Ok": {"Chemosense": {"machines": [one, …]}}}`, one
for each machine asked, the asking node's own first. Each is
`{"machine", "said"}` or `{"machine", "silent"}`, never both. A
reader takes the rows of one that says `said` alone: one that says
both, or neither, is no answer of that machine, and no row of it is
read.

- `machine`: the machine, by the asking node's own name or the name
  the link that answered knows it by. It is the asking node's word.
- `said`: what that machine's node said of its own records, below. It
  is the answering node's words.
- `silent`: why that machine said nothing, on one line. It is the
  asking node's word.

What a node says of its own records:

| Field | What it is |
| --- | --- |
| `rows` | at most `most`, one a quest: `{"quest", "title", "document", "passage"}`, below |
| `more` | how many more quests hold a document that says two or more of the words, or the one where one was asked, than `rows` say; left out where none |
| `kept_home` | how many quests the node holds and reads for nobody, since they keep their documents home |
| `unread` | how many documents of the quests it reads the node passed over: not text, past 4 MiB, shaped like a token, or yet to be read |
| `quests` | how many quests it read |
| `saying` | for each word, in the order asked, how many of those quests say it |

A row names one quest whose record says the words:

- `quest`: its id, as its record says it.
- `title`: its title as its hypha says it, its first 200 characters
  on one line, or null.
- `document`: the document, by the name the quest's hypha names it or
  the list of its attachments does.
- `passage`: at most 360 characters of that document on one line, the
  stretch where the most of the words stand together, the first such
  where several hold as many. Blanks are said as one, and a letter
  that doesn't show as a blank.

A later node may say a key more of its records, which a reader passes
over. `quests` and `saying` are for whoever ranks the rows: a word
that few quests say weighs more. The ranking is the asker's: a node
matches plainly and orders its rows by how many of the words each
passage says.

One judge decides what is matched, and no second: a document is
matched, and a passage cut from it, only where an ask for it by name
would be answered with its text, whole or a piece an ask
([One Document of a Quest](hyphae.md#one-document-of-a-quest)). So
what is read is a quest's `README.md`, each document its hypha names,
its `JOURNEY.md` among them, and each `.md` file of its journey under
`attachments/journey`, which an ask by name sends on a document's
terms ([A Quest's Attachments](hyphae.md#a-quests-attachments)).
Nothing else is read: no scratch, no session's log, no memory, no
waiting file and no other attachment. A document that isn't text, is
past 4 MiB or holds something shaped like a token is passed over and
counted in `unread`.

A quest that keeps its documents home is matched for nobody, and its
id is said to nobody. Were a node to say its id to an ask whose words
its documents hold, twelve words an ask would read those documents out
by yes and no. So such quests are only counted, in `kept_home`, and
that count and `unread` are of all the node holds and the same
whatever words are asked: a count that moved with the words would say
what the id was kept from saying. For the same reason `more` counts
only quests whose rows could have been said. A README that can't be
read keeps its quest's documents home here too.

The node keeps a map of which words each document says and none of its
text: for each word a small key, so two words of one key are taken as
one, which costs a document opened for a passage it then doesn't hold
and no more. A document is read into the map only where its length or
its time changed since it was last read, 64 MiB an ask at the most,
the rest at the asks after and counted `unread` until then. A node
nobody asks reads none. An ask is then answered from the map, and
opens at most 16 documents for their passages: those that say the most
of the words, the shorter first. Each is read anew and judged anew as
it is opened, its quest's mark with it.

One ask is answered at a time, whoever asks. An ask that finds no turn
within ten seconds is refused `this node answers one chemosense at a
time; ask again`, and one whose reading hasn't ended ten seconds after
its turn came is refused as a store slow to answer, to ask again; the
reading goes on to its end, holding its turn (RETRIES.md). The node's
log says who asked, how many words and how many rows were answered,
once a minute for the same line, and never a word that was asked or
answered.

A session on a worker machine has no node socket to ask, so it asks
the same line of the worker socket
([The Worker Socket](the-worker-socket.md#the-worker-socket)), as the
first and only ask of a connection of its own, and is answered the
same letters: this node's own machine's records, under its name. Who
asks is no word of the ask's. It is judged as a read of the quests is
there, by the hold the kernel's word names and the fence this node
said it started that hold in, before the ask's bounds or the store are
looked at. A hold that reads the realm is answered, and a strict hold,
which reads strangers' text, is answered none, in the words it is
refused a quest's document in: a passage is a quest's own text. An ask
after a presence is refused, and nothing asked so starts, ends or
steers anything. A hold is answered 12 asks in any minute, counted by
the hold the node proved and never by a word of the ask, and one more
is refused `this node answers one asker 12 chemosenses a minute, and
this is one more; ask again in N s`; an ask refused for anything isn't
counted. The node's own socket counts none: its clients are the
person's own programs.

A worker machine's node, asked so, asks the machine that made it the
same words at the same time, over the link that machine dialled
([A Link](../a-link.md#a-link), frame 39), and that machine is the
second of `machines`. It tells it the hold the asking session
runs in and the one session it lists there, by which that machine's
own book of starts judges whether the session reads its quests; a
session it started strict is answered none of them. The node waits
45 seconds on it, once, and while it answers asks no other machine.
Where that machine says nothing, `silent` says why in the asking
node's words: its refusal, its first 200 letters on one line, that no
link reaches it, that its link is from before the ask, or that it
gave no answer in time. The node's own rows are said all the same,
and its own refusal still refuses the whole.

A node whose maker said nothing then asks the workers beside it the
same words, each machine a link of its own reaches, once, inside
what is left of those 45 seconds: 32 at the most, the first by name,
8 at a time. Each is told the hold and the session as the maker
was, and answers by its own book of starts. They stand after the
maker in `machines`, 6 at the most: those that named a quest first,
then those that named none, then the silent with why, each in the
order of their names. A maker that took the whole wait leaves none
for them, and none is asked.

What the other machine says is held to these bounds before a session
reads any of it, and one answer past any of them is said as
`MACHINE answered a chemosense past its bounds, so none of it is
said`: one machine and no more, which says `said` and no `silent`
beside it; no more rows than `most`; each
`quest` shaped as a quest's id; a `title` of 200 characters at the
most; a `document` of 1 to 255 bytes; a `passage` of 360 characters
at the most; none of those holding a letter that doesn't show; no
more counts in `saying` than words asked; every count within 32
bits; and the whole within 32,768 bytes as written. `machine` is the
name the asking node's link knows that machine by, whatever the
answer called itself. An answer that is no chemosense's is said as
`MACHINE answered a chemosense as none is answered`.

A node asked on its own socket asks no other machine.

Known wrong: a worker asks the workers beside it only where its
maker says nothing, and names six of them at the most, so a record
a seventh alone keeps goes unnamed. A machine answers no chemosense
for the machine that made it or for the person's other machines, so
a person's two own machines don't answer each other, and a session
at home is told nothing of a record only a worker holds. A worker
made by a worker asks its own maker and no further.
