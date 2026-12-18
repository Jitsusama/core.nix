### Chemosense

A cell that lacks context asks which quest's record holds it, without
a file of that quest. A chemosense asks the swarm's own quest records
which of them say a need's words, and watches nothing: it is no sense
of a source outside
([Receptors](receptors.md#receptors)).
Each node answers of its own machine's records, and a worker
machine's node asks the machine that made it besides, and the
workers beside it where that machine says nothing; a node that
hangs from no machine asks each machine its links reach, for a
session in a hold or one it proves in none; a machine asked passes
the ask to no other. No
document crosses a machine to be searched,
since a store sent whole is more than a network carries: what is
said is a few rows, each a quest, a document's name and a short
passage.

An ask reaches two machines while the machine that made a worker
answers: the asker's own, and that machine, which holds what its
workers keep. Where that machine says nothing the workers beside the
asker are asked in its place. So of a person's two machines and
three workers an ask at a worker reads two of the five, or its own
and the two workers beside it while their maker sleeps. An ask a
session in a hold, or one its node proves in none, puts at a machine
that hangs from none reaches that machine and each machine its links
reach, all five where it links the other four; one any other process
puts there reaches that machine alone.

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
- `of_realm`: `true` where only the quests that say they are of
  this node's realm are read
  ([Of the Realm Alone](#of-the-realm-alone)), and else left out.
  The end of a link says it, for a machine its link proves that
  this machine gave nothing; an ask that says it is passed on to
  no machine.

A key this ask doesn't know refuses it whole, naming the key, and a
node from before the ask answers `not a request: …`. A node from
before `of_realm` refuses an ask that says it so too, naming the
key.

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

#### Of the Realm Alone

An ask that says `of_realm` is put for a machine this one gave
nothing, so no word shows a quest to be its realm's but the quest's
own. The node reads for it only the quests whose README names this
node's realm and no other, on one line of a front matter that
closes, and surely bears no mark that keeps its documents home. A
README that names no realm may be the person's own, and is read for
no such ask; a node of no realm reads none. Each other quest the
node holds is counted in `kept_home` with those that keep their
documents home, and `quests`, `saying`, `more` and `unread` are of
the quests read alone, so every count is the same whatever words
are asked. A quest is judged again as its document is opened for a
passage.

The node keeps a map of which words each document says and none of its
text: for each word a small key, so two words of one key are taken as
one, which costs a document opened for a passage it then doesn't hold
and no more. A document is read into the map only where its length or
its time changed since it was last read, 64 MiB an ask at the most,
the rest at the asks after and counted `unread` until then. What a
quest's README says of its mark and its realm is read to bring the
map up only where the README was written since it was last read for
them, and at each ask while it is less than two seconds old. A node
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
and `hyphae that name its realm` of an ask that says `of_realm`,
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
counted. The node's own socket counts only the asks it sends on to
other machines, below: its other clients are the person's own
programs.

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

A node whose maker said nothing reads what it kept of the quests it
read from that machine for the same words, as it reads its own
records ([The Worker Socket](the-worker-socket.md#the-worker-socket)),
and says what that says under its own name once more, next after
the maker's silence: so `machines` may name the asking node twice,
its own records first and what it kept of its maker's third. Where
it keeps nothing, no such entry is said. A kept quest found to keep
its documents home is counted in that entry's `kept_home` and let
go. Known wrong: what is kept is as old as when it was kept, and
the entry says neither that nor that it is a copy.

The end of a link, asking at the node's own socket for a session on
its machine, is answered of what the node kept too, whatever the
node's maker says, in the one entry a link lets cross: the node's
own rows first and the kept ones after them, a quest named once,
`most` rows at the most, each row past them counted in `more`, and
every other count the two's together. So a recall on a worker beside
names a quest only this node kept. Known wrong: rows of the two
stand in no order by how much of the words each says, and nothing
in the entry says which rows are of a copy.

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

A node that hangs from no machine holds what its workers share with
it and no more, so a record a worker alone keeps is no file there.
It asks each machine its links reach the same words, once, at the
same time as it reads its own records: 32 at the most, the first by
name, 8 at a time, all inside 45 seconds. It tells each the hold
and the session as a worker tells its maker, or the session alone
where that runs in no hold, and each answers it as
a machine its link proves that it gave nothing
([A Link](../a-link.md#a-link), frame 39): by its own book of
starts, and of the quests that say they are of its realm alone.
They stand after the node's own in `machines`, 6 at the most, in
the order the workers beside a worker stand in, and each answer is
held to the bounds above.

Such a node asks so for a session here and for no other asker.
On the worker socket that is every ask it answers. On its own
socket, which sessions ask where the node serves no worker socket,
it is the asker a quest is asked of other machines for
([One Document of a Quest](hyphae.md#one-document-of-a-quest)): a
process judged an agent in a fence looser than the strict one, in
one hold the node keeps, which it started in no strict fence, or in
no hold and proved the one session that asks. Such
an asker is answered 12 asks in any minute there too, a hold's
counted with what it asks on the worker socket and a session's in no
hold by that session, and one more is refused in
the words above. Any other client of the node's own socket is
answered of this machine alone and counted as nothing: a strict
session; a process in no hold that no one session is proved of, the
end of a link among them, which
asks there for another machine; the person's own login; and an ask
that says `of_realm`. A node that hangs from a machine asks no
other machine on its own socket.

Known wrong: a worker asks the workers beside it only where its
maker says nothing, and a node names six of the machines it asked
at the most, so a record a seventh alone keeps goes unnamed. A
quest whose README names no realm is read for its machine's own
sessions, its workers and the workers beside it, and for no other
machine. A process in no hold that no one session is proved of, as
a person's own shell, is told
nothing of a record only another machine holds. A worker made by a
worker asks its own maker and no further.
