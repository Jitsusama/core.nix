### Hyphae

A hypha is a quest itself, there while its folder is, whether or not
any cell works on it. The node serves one for each quest this
machine's quest store holds, as the kind `hypha`, keyed by the quest's
id, `hypha:<id>`: an index of what there is to ask for, which holds
and says no body of any document. A node with no quest store holds
none.

| Field | What it is |
| --- | --- |
| `id` | the quest's id, the name of its folder |
| `title` | its README's first heading, a line opening with `#` and a space outside any fenced block, drawn on one line as a share's `for` is and cut to its first 120 characters, or null |
| `status`, `priority` | as its README's front matter says each, such as `active` and `driving`, or null |
| `parent` | the quest it sits under, by id, or null |
| `documents` | each of its documents, by name: its `name`, the path from the quest's folder, and its `size` in bytes |
| `more` | only when there are any, how many documents aren't named: those past the first 128 by name |
| `shared` | whether the node keeps a ledger of the quest, as a node does while it shares one: true or false, and left out where the node can't tell |

A quest is a folder of the store whose name is a plain one, of at
most 64 letters, digits, `-` and `_`, and whose `README.md` is a
regular file. Its documents are that `README.md`, its `JOURNEY.md`,
and each regular file in `plans/`, `research/`, `briefs/` and
`reports/` named as plainly and ending `.md`, such as
`plans/PLAN-20261116-KESTRL.md`. Nothing else is a document:
scratch, sessions and memory are never named, and no record names an
attachment, which is asked for by a name of its own
([A Quest's Attachments](#a-quests-attachments)). Nothing is
read through a link, so a quest's folder, a README, a documents'
folder or a document that is one is passed over: each is looked at
and opened from the folder that holds it, never by a path, so one
swapped for a link while the store is looked at leads nowhere. A
document is measured and never opened.

Every word a record says is the README's own writing, so each is
bounded. A `status`, a `priority` or a `parent` that isn't one plain
word, as a quest's id is, says nothing, as does one left as YAML's
null. Nor does a title or any of those three that is shaped like a
token ([One Document of a Quest](#one-document-of-a-quest)): a README
holding one is kept when it is asked for, and its record goes to
every reader of the index and with every answer, a kept one's too, so
the record says no more of it than the document would. A heading is
judged whole, before it is cut. The shapes are a document's, so a
plain title that reads as one is left unsaid too, as `Basic` before a
word of twenty letters is; the node's log names the quest, the word
and the shape when it reads such a README, since a record with no
title reads as a README with no heading. A folder or a file named as
a token is no quest and no document. The front
matter and the heading are looked for in the README's first 1 MiB; a
README is read again only once its length or time changes. A heading
is a line opening with `#` and a space, after at most three spaces,
so a comment in a fenced block, which is the README's body, is none:
a fence closes only on a line of its own letter, at least as long,
with nothing after it. A mark of byte order opening the file is none
of its words. A line that is no text ends what is read of a README,
as its end does; a read that fails part way says nothing of it, and
is a fault met at its quest, sorted as any is below. A record is heard
when the newest of the documents it names last changed. One dated
ahead of the node's clock, read once the quest's documents were
measured, isn't counted until the clock reaches it, so a record
stands still from look to look; a quest whose every document is
dated ahead is heard at 0 until then.

`shared` is the node's own word and none of the README's. A node
shares a quest while its own folder keeps a ledger of it
([A Shared Quest](../a-shared-quest.md#a-shared-quest)), whatever
the quest's status says. On a worker machine that folder is the
node's account's alone, so a session there reads the word in this
record. A look lists the ledgers once, before it walks the store,
and opens none, so a record says what stood as its look began. A
look that can't list them says `shared` of no quest rather than
false of one, and a node from before this word says it of none, so
a reader takes a record without it as one that may be shared.
`mycelium hyphae show ID` says it as `shared yes` or `shared no`
after the quest's status, priority and parent, and
`mycelium hyphae list` says it only as JSON. A record that a worker
machine's node read from another machine says `shared` as that
machine's node said it.

Whoever writes the store decides how much there is to walk, so what
a look costs is bounded too. The node holds the first 16,384 quests
by id, walking no more than 65,536 entries of the store, in the
order its file system lists them: a quest the walk didn't reach is
in no list, and watchers are told one went that was in the list
before. Of one quest's documents' folders it walks 4,096 entries: a
quest past that names its README and journey alone and says `more`
as 4,096, since which are first by name can't be known without
walking them all.
Across every quest's folders one look walks 262,144, the first by
their quests' ids, and a quest past them names its README and
journey alone and says `more` as the entries the look had left for
it, one at least. Every entry counts but a folder's own `.` and `..`,
whatever it is named, and only one that may name a document is
measured. The whole index names 65,536 documents, the first by their
quests' ids, and a quest past them names fewer or none and counts
the rest in `more`. One look reads 64 MiB of READMEs, charging each
it read and reading none further than it measured: one changed past
that says what was last read of it, and one never read is in no
list, until a later look. The node's log
says, once while it stays so, whether a store holds more entries
than were walked, how many quests it holds past those held, how many
a look left unread, how many it left unwalked, and which folders it
left out for a fault of the disk under each, with the fault.

A documents' folder that opens and can't be listed is passed over as
one that isn't there, so one quest's folder stops no look at the
rest. Anything else that fails as one quest is read, at its folder,
its README or its documents, is a fault, in one of two lists, so the
next fault met is put in one on purpose. A fault of the disk under
the quest leaves its folder out of the look, and the look goes on:
`EIO`, what it holds can't be read, and `ESTALE`, it is no longer
what the file system that served it holds. The quest is then in no
list, and watchers are told it went where it was in one before,
until a look reads its folder again, which lists it by what was last
read of its README. A fault of the node's own says the node can't
read now and nothing of that quest, so it stops the look, the log
naming the quest, and the index stands as it was: `EMFILE`, `ENFILE`
and `ENOMEM`, and any fault not yet named in either list, as
`EUCLEAN` and `EBADMSG` are not. A read of a README that fails and
names no fault of the system's is taken as `EIO`.

One look leaves out 8 folders. A ninth such fault is the store's own
and stops the look, the log naming the eight before it: a disk that
fails under every quest, while the store's own folder still lists,
says nothing of which quests there are, and each fault may be one
the disk was slow to say, so a look waits on nine at most. A look
that left a folder out and read no quest is the store's own fault
too, however few folders the store holds, and stops, the log naming
each folder with its fault: where nothing reads, nothing tells one
bad folder from a bad disk, so a store of one quest whose folder
faults is refused whole. A look that left no folder out is read as
it stands, whatever it found. A README read whole is charged to the
64 MiB above though its quest is then left out for a fault at its
documents. What is charged to no most is a README whose read failed
part way and the entries walked before a fault, of the folders left
out and of the one more that stops a look: 9 MiB of READMEs and
36,864 entries at most.

The store's own path is the node's to say and is followed as any
path the node is given, and a file with two names is the file
itself: whoever can make a link to one in the store can read what it
names.

The store is looked at only as it is asked for: before a get or a
list of the kind takes its turn, where it wasn't looked at within the
second before, so a reader whose look ends within its wait is
answered from the store as it stood within that second; as a watch
of the kind begins, or once the look before it is a second old; and
every five seconds while any watch of it stands. A watch's first
answer is what the node last held, which is nothing on a node not
asked before, and what the look then finds follows as a change. A
node nobody asks reads no quest. Each look measures every quest's README
and documents and reads only the READMEs that changed, on a thread of
its own, so nothing that asks is held to how long the store takes. One
look is made at a time. The reader whose ask begins one waits on it
no longer than five seconds from when it began, as does one that
finds the first look at a store under way, before which there is
nothing to answer with; any other reader asking while the store is
being looked at is answered with what the look before it found. A
look under way past those five seconds goes on, the log saying so
once while looks stay so slow, and what it finds is held when it
ends; the reader that waited them out is answered as the others
are, with what the look before it found, which is nothing where
there was none. A look under way a minute is a store that stopped
answering: until it ends, what is held reads as a store that can't
be read. A look that stops short is one too, and the next is made.
A store that is there and can't be read, as one whose own folder
can't be listed, or whose disk fails under more folders than a look
leaves out or under every quest a look reached, leaves the index as
it stood and is said in the log once while it stays so: only a store
that isn't there holds no quest.

The kind is the node's own socket's. The worker socket lists it to
nobody as a kind, and answers a session that reads the realm by an
ask of its own, `Hyphae` ([The Worker Socket](the-worker-socket.md#the-worker-socket)).
No link carries it: each node indexes its own store.

#### One Document of a Quest

What a document holds is said only when it is asked for, one document
an ask, and never sent unasked. On the node's own socket
`{"Hypha": {"quest": "QEST-20261116-KESTRL", "document":
"plans/PLAN-20261116-HOVERS.md"}}` asks for one by its quest's id and
the `name` the quest's hypha lists it under, and is answered
`{"Ok": {"Hypha": {"record", "document"}}}`: the quest's hypha as
the kind holds it, and the document, one of those below. An ask that
names no document, `{"Hypha": {"quest": "QEST-20261116-KESTRL"}}`,
is answered by the quest's record alone, `{"Ok": {"Hypha":
{"record"}}}`, and is refused, given its turn and said in the log as
one that names a document is. A `document` said as null names none,
and nor does one under a key this ask doesn't know, which the node's
own socket skips in this ask, though not in every one: an answer
holds a `document` only where one was asked for, so its asker tells
which it was answered. A node from
before this refuses an ask that names none, as one it
can't read. A worker machine's session asks for a document
of the worker socket, as `Hyphae` with a quest and a document, and
is answered the same.

A quest this node's index doesn't hold is asked of other machines at
this socket for a session here and for no other asker: one in a
hold, or one in none that the node proves is the one that asks, as
sessions are on a machine whose node serves no worker socket, a
person's own machine among them. The ask names a quest, or a
document of it, with no piece and nobody who asked; the node hangs
from no machine and a link of its reaches one; and the process that
asks is judged an agent in a fence looser than the strict one, as
this socket judges any asker, by the strictest fence any session
that claims it says. It runs in one hold the node keeps, which it
started in no strict fence; or it runs in no hold the node keeps and
the node proves one session of it, as it proves the session a run's
work trees stand for: the one session of its own pi, or the session
its pi host said its pi-spawner serves, as a conversation of a pi
host is proved, and never the session the process names nor the
nearest that claims it. That session is said to each machine asked
by its id, with no hold, and the log says of it `the session ID, in
no hold here`. The machines its links reach
are then asked as a worker socket's reader has them asked
([The Worker Socket](the-worker-socket.md#the-worker-socket),
`Hyphae`): the same round under the same bounds, remembered the same
minute where none of them held the quest, and refused in the same
words. The answer says which machine's copy it is,
`{"Ok": {"Hypha": {"record", "document", "from"}}}`, `from` the
machine's name as the link that answered knows it, and left out
where this node's own index answered. A round may take its ninety
seconds, so a reader of one quest waits on this socket as long as on
a worker's. Every other asker is answered by this node's own store
alone: a strict session, a process in no hold that no one session is
proved of, the end of a link, which names who asked, and the
person's own login. Known wrongs: a person's own shell on such a
machine is read its node's own index alone; so is every conversation
of a pi host there while one of that host's sessions says the strict
fence, and a command a host runs below no spawner where the host
holds more than one session; and on a Mac, where the node takes no
host's word for a spawner, so are a pi host's conversations.

| `document` | What it says |
| --- | --- |
| `{"Said": text}` | the document whole |
| `{"Kept": "Home"}` | its hypha keeps its documents home |
| `{"Kept": "Token"}` | it holds something shaped like a token |
| `{"Kept": "Long"}` | it is longer than an answer may be |
| `{"Piece": piece}` | one piece of it, to an ask for a piece |

`quest` is the quest's whole id or its tag, the six letters or
digits that id ends in, the letters capitals:
`{"Hypha": {"quest": "KESTRL"}}` is answered as the ask by the id
is where one id this node's index holds ends in `-KESTRL`, its
record saying the whole id, and each document and view of it is read
by the tag as by the id. An id is one lookup of the index; a tag is
a look at each key it holds, which only an ask by a tag pays. Where
more than one id ends in the tag, a folder the last look left out
counted among them, nothing says which was meant and the ask is
refused in words that name the machine and them:
`<machine> holds 2 hyphae whose ids end in -KESTRL:
QEST-20261116-KESTRL, QEST-20261201-KESTRL. Ask for the one meant by
its whole id`, four ids at most and then `and <count> more`. The log
says of it only
`<asker> asked for a hypha by a tag that 2 of the ids held here end
in`, the count and no id. Where none does, the tag stands as an id
the index doesn't hold does.

`quest` may be the id of a document too, as a plan's:
`{"Hypha": {"quest": "PLAN-20261116-HOVERS"}}` is answered with the
record of the one hypha whose record names a document by it, as an
ask by that hypha's id is. Each record held is looked through for
it, a cost only an ask by a document's id pays. Where two records
name it, and where none does, it is answered as an id the index
doesn't hold is.

A kept document stays where it is, and the record says it is there,
for its reader to ask whoever owns the quest. A later node may keep
one for a reason not listed here, which a reader takes as kept all
the same. An ask is refused, `{"Err": why}`, for a quest this node's
store doesn't hold, for a document the quest's hypha doesn't name,
and for one that isn't text, as one written two bytes a letter isn't.
One the node can't answer now is refused as one to ask again, each in
words ending `ask again`, and never as a quest or a document that
isn't there: where the store can't be read, as where a document its
hypha names isn't this account's to open; where the store holds the
quest and the index doesn't, as while its first look is under way;
where no turn to read came within ten seconds; and where the read
didn't end within ten more. A quest the index never holds, as one
past the most it holds, or one asked for in another case of a store
that folds case, is answered so each time. These are the terms a
document is sent on, which hold for every way
one is asked for:

- Only a document the quest's hypha names is ever opened, or a file
  of its attachments asked for by the name their list gives
  ([A Quest's Attachments](#a-quests-attachments)), so nothing else
  is sent: no scratch, no session and no memory.
  The quest's folder, the document's folder and the document are each
  opened from the folder holding them, as what they are and none
  through a link, so one swapped for a link or a pipe since the store
  was looked at leads nowhere. A document past the 128 a hypha names
  can't be asked for.
- A quest whose README's front matter says `documents: home` keeps
  its documents home: whatever document is asked of it, one it names
  or not, is answered `{"Kept": "Home"}` with its record, and its
  record asked alone is answered as any quest's is. Over a link
  such a quest is answered only to an end it was given ([A
  Link](../a-link.md#a-link)). A quest whose README says a realm
  that is not its node's keeps them as one so marked does, whatever
  it says of the mark, in its node's own answers and in what the
  node's links and its share read of the store: what follows
  `realm:` on any line that begins so, in a front matter that opens
  on the README's first line, closed or not, is read to the letter,
  and a README that says the key on no such line, or names its
  node's realm on each, is read by its mark alone. For the mark, the
  front matter is found where a person reading the README sees one:
  it opens at the first line that isn't blank where that line is
  `---`, each read with what can't be seen taken off it: a control
  other than a tab, a mark of which way the text runs, and what
  draws as nothing (a mark of byte order, a space or joiner of no
  width, a soft hyphen, an invisible operator, a filler, a variation
  selector, a tag, a braille cell with no dot raised). A line of any
  spaces is blank. The README is read first with lines ended as
  written, at a line fed or a return, and no further than the line
  that closes its front matter, or than its first line that isn't
  blank where that opens none. Other readers of text end a line
  elsewhere too: at a line or page fed, a file, group or record set
  apart (U+001C to U+001E), a next line (U+0085), or a line or
  paragraph set apart (U+2028, U+2029); and some end none at a
  return with no line fed after it. Where one of those stands in
  what was read, the README is read again with lines ended at each
  of the first, again with lines ended where a line is fed alone,
  and again with lines ended at each of the first and at no return
  alone, and a front matter or a mark under any reading stands. So
  a letter nobody sees above or on the opening hides no front
  matter, and a mark laid in it after is a mark. A reader may keep
  some of those line ends and not others, so there, where no
  reading finds a mark, a whole line that says one keeps the
  documents home all the same. A front matter that closes with none
  of them through its closing line reads alike to every such
  reader, so nothing below it is read for the mark, whatever line
  end stands there. The line that closes a front matter is read as
  written. What a worker's README would land as is read
  as written throughout ([A Shared Quest](../a-shared-quest.md#a-shared-quest)): a mark
  only this wider reading sees is none to a machine on another
  build.
  The mark is
  looked for in each of its lines, as written and with what can't be
  seen taken off, through no reader of
  YAML, which would pass over a key written another way than it
  expects. A mark misspelt, quoted, set in, in any case or said on
  the line below its key is a mark still, so any word said for
  `documents` keeps them; only a quest that says none, or null, sends
  them. So does a README whose front matter doesn't close in its
  first 1 MiB; one that runs past that whose front matter closes on
  the last line read, or whose first line that isn't blank is the
  last line read, with no line end read after it, since that line
  may be cut short; one that holds
  nothing, as one caught being written does, and one written two
  bytes a letter, since what each would have said can't be known.
- A document that holds anything shaped like a token isn't sent: one
  whose file's name says it holds a secret, as a carry judges a
  handover's files ([Carrying a Quest](../carrying-a-quest.md#carrying-a-quest)), such as
  `research/the-tokens.md`; or whose text holds one of the shapes
  below.
- An answer is capped. A document past 256 KiB isn't sent whole, and
  none is ever cut short unsaid, since half a plan reads as a whole
  one: it is sent only to an ask for a piece of it, each piece saying
  where it begins and how long the whole is ([A Long Document, a
  Piece an Ask](#a-long-document-a-piece-an-ask)). One past 4 MiB
  isn't sent.
- The node's log says who asked for which document of which quest and
  how it was answered, and never a word of what the document holds:
  one line an ask, the same line said once a minute however often it
  is asked. It names a quest only where the index holds it, and a
  document only where the hypha names it, so no name of either that
  an asker made up is written there. A kept token is said by its
  shape, in the node's own words. A client of the node's own socket
  is named as the kernel names it, by its process, its account and
  its control group.
- The end of a link is such a client, and the kernel names it alike
  for every machine it answers, so it says with its ask who asked:
  `asked_by`, the machine at its other end and who asked that
  machine's node. The node writes the two beside the end, as
  `, for "5e551011" of "tern" by its link's end's word,`. They are
  the one thing in the line an asker chose, so each is cut to one
  line of 64 letters and quoted, and they are counted: thirty lines a
  minute say them for each machine named, and past those that
  machine's asks are said as
  `, for one of "tern" past 30 lines a minute by its link's end's word,`,
  once a minute for each thing asked for, as they were said before a
  link's end said who asked: by the log's memory of the lines it last
  said, which holds 64. A line said within the minute isn't said again
  and takes no place.
- The node writes them only for an asker that is a link's end: a
  process of the node's own account that is the node's own process,
  as the end of a link it dialled is; or, where no person works and
  sessions run as an account of their own, one that speaks for a link
  as a relayed start's asker does ([A Link](../a-link.md#a-link), `Relayed`), as
  the end SSH started would be on a worker machine whose node is started
  `--unattended`, which none is yet: on a worker machine as it runs that
  end is believed no more than a session. A session is neither. Said by
  any other asker they are dropped, the line reads as it would without
  them, and a line of its own says why:
  `names who asked, which this log leaves out: <why>`. It errs
  towards dropping them: where a person works a session runs as the
  node's account and can shed every mark of what it is, so the end
  SSH started there is believed no more than it, nor is any asker but
  the node's own process on a machine whose kernel proves no link's
  end, as a Mac. They decide nothing: who is answered, and what, is
  the same with them and without, and said once, as JSON of a shape
  a node doesn't read, they are taken as absent, never as an ask it
  can't read. A node older than the field ignores it, and an end older
  than it says none.

The shapes of a token, few, and each told in one walk of the text
however it was written:

- a private key's opening line, `-----BEGIN` … `PRIVATE KEY`;
- a token minted with a prefix: a letter or digit, a `_`, then thirty
  or more letters and digits unbroken with both among them;
- at a word's start, a token told by how it opens: `sk-` and twenty
  or more letters, digits, `-` and `_`; `sk_live_`, `sk_test_`,
  `rk_live_` or `rk_test_` and sixteen or more letters and digits;
  `xox`, a letter, `-` and ten or more; `AKIA` or `ASIA` and sixteen
  or more capitals and digits; `AIza` and thirty-five or more;
  `ya29.`, `glpat-` or `pypi-` and twenty or more;
  `AGE-SECRET-KEY-1` and twenty or more capitals and digits; `ghp_`,
  `gho_`, `ghu_`, `ghs_`, `ghr_` or `npm_` and thirty-six or more
  letters and digits, `hf_` and thirty-four, `github_pat_` and
  twenty-two, none needing a digit;
- a signed web token: two runs of ten or more each beginning `eyJ`,
  a `.` between them;
- what a request's header carries, at a word's start: the word
  `bearer`, a space, and twenty or more letters, digits and `-._~+/=`
  unbroken with a digit among them; or the word `basic`, a space, and
  twenty or more letters, digits, `+`, `/` and `=`;
- a web address carrying a password, `://name:word@` with a name or
  none, the password holding anything but a blank, a `/` and an `@`,
  or carrying for its name twenty or more unbroken with a letter and
  a digit among them.

A commit's id, a checksum and a store's path standing alone are none
of these, so a plan that names them is sent. One joined to a word by
a `_`, as `rev_` and forty letters and digits are, reads as a token
minted with a prefix, and an address written out with a password
reads as one though the password is nobody's: nothing tells either
from a token, and a document kept for it is asked of its owner. The
shapes catch what is minted to be told apart; a token of a kind not
listed, and a password written out in words, are caught by none, so a
quest that holds such things is marked to keep its documents home.

A document is read on a thread of its own, four at once and the rest
in their turn, after the store is looked at as a get of the kind
looks at it. A turn is held until its read ends, whoever still waits
for it. An ask that finds none within ten seconds is told to ask
again, and so is one whose read hasn't ended ten seconds after its
turn came, so a store that stops answering holds four threads and no
asker.

#### A Long Document, a Piece an Ask

A document past 256 KiB is answered `{"Kept": "Long"}` to an ask for
it, and is read by asking for it a piece at a time. On the node's own
socket `{"HyphaPiece": {"quest": "QEST-20261116-KESTRL", "document":
"plans/PLAN-20261116-HOVERS.md", "begins": 0}}` asks for the piece
that begins `begins` bytes into its text, with `asked_by` beside them
where the end of a link asks, as `Hypha` has it. It is answered as
`Hypha` is, `{"Ok": {"Hypha": {"record", "document"}}}`, the document
`{"Piece": {"text", "begins", "of", "hash"}}`:

- `text`: the piece, which is the text from `begins`, as much of it
  as is written as JSON in 256 KiB, ended after the last line's end
  within that, or between two letters where no line ends there;
- `begins`: where the piece begins, in bytes into the text, as asked;
- `of`: how many bytes the text is, whole;
- `hash`: the BLAKE3 hash of the text whole, in hex. It says what the
  text holds and no time, so a text written back as it was hashes as
  it did.

The piece after it begins where it ended, at `begins` and the bytes
of `text` together, and the text is whole once that comes to `of`.
Each ask past the first says the hash the first piece gave, as
`"hash"` beside `begins`. The node keeps nothing between pieces: for
each ask it reads the text whole, judges it whole on every term above
and hashes it, and sends no piece of a text that hashes otherwise
than the ask says, so no reader puts half of one text beside half of
another. The first piece is answered beside the quest's record, and
each later one beside `"record": null`.

Three refusals are a piece's own, `{"Err": why}`. Each names the
document and its quest, and each ends
``ask again with `begins` 0 and no `hash` ``, by which a reader knows
to begin again from the text's start:

- `<name> of <quest> was written since its first piece was read, so
  no piece of the older text is sent`, where the text hashes
  otherwise than the ask says, and where it is 256 KiB or less by
  now and the ask isn't one at `begins` 0 that says no hash;
- ``a piece of <name> of <quest> past its first is asked with the
  `hash` its first piece gave, and this ask says none, so no piece
  is sent``;
- `no piece of <name> of <quest> begins at byte <begins>, so none is
  sent`, where `begins` is the text's end or past it, or inside a
  letter.

A document that is 256 KiB or less by now is answered whole,
`{"Said": text}`, to an ask at `begins` 0 that says no hash. One past
4 MiB is answered `{"Kept": "Long"}` to an ask for a piece too. One
kept for its quest's mark or for a token's shape is kept from an ask
for a piece as from any, wherever the token stands in it. An ask for
a piece waits its turn to read and is told to ask again as an ask
for the document is, and the log says it as it says that ask, with
where the piece began and never a word of its text:
`…, of which the piece from byte 262144 was sent`, or
`…, of which no piece was sent: it was written since its first piece
was read`. The word of a quest's open view, `open`, names no document
a piece is of: asked a piece of, it is refused as a document the
hypha doesn't name.

`mycelium hyphae show QUEST NAME` asks for the document by `Hypha`
and, answered `{"Kept": "Long"}`, asks `HyphaPiece` from `begins` 0
and on from where each piece ended, one ask at a time, and prints
the text whole or none of it; its waits and its bounds are a row of
RETRIES.md. A node from before this ask answers it `not a request:
…`. The command then prints nothing of the document and says, in
words of its own, that it is longer than one answer holds and that
the node asked is from before a long document was read in pieces,
ending on `mycelium hyphae show QUEST --open`, which reads what the
quest leaves open. A worker machine's session asks its worker socket,
by `Hyphae` with `begins` and `hash` beside the document. No worker
socket knows the two words yet, so no worker machine's session reads
a document past one answer: its socket refuses the ask as none of
its own, and the command says that refusal in the same words.

#### A Quest's Attachments

The name `attachments`, asked for as a document is, reads as the list
of what that folder of the quest holds, and `attachments/NAME` or
`attachments/FOLDER/NAME` reads as that file. Each is asked for by
`Hypha` and by `HyphaPiece`, and by a worker machine's session of its
worker socket, and each is held to every term a document is sent on:
a quest that keeps its documents home keeps both home, nothing is
reached through a link, and a text past one answer is read a piece
an ask.

The list is a text the node makes as it is asked and never keeps: a
line a file, each line one JSON object,
`{"name": "attachments/NOTES.md", "bytes": 7}`:

- `name`: the name an ask for that file says;
- `bytes`: how many bytes the file holds.

The lines stand in order by name, byte for byte. The last line names
no file, `{"unsaid": 0, "past": 0}`:

- `unsaid`: how many files that were looked at are not said;
- `past`: how many entries lie past the 4,096 looked at, counted to
  4,096 and no further, so 4,096 there reads as that many or more.

A later node may say more keys on a line, which a reader passes
over. The folder and each folder in it are listed and none deeper,
and neither is read where it is a link; a quest with no such folder
lists none, by the last line alone. A file is not said where its
name, or the name of the folder it stands in, isn't text, holds a
control letter or says it holds a secret, as a carry judges the name
of a handover's file; where its name whole is shaped like a token;
or where its line would be past 1,000 bytes, which takes a name most
of whose letters JSON writes as two. So no line is longer, and a
list at its longest, 4,096 such lines and the last, is under
4,096,100 bytes, within the 4 MiB a text is sent in. A list past
256 KiB is answered `{"Kept": "Long"}` and read a piece an ask as a
document is, and a file that came, went or changed its length under
the read makes it another text, begun again.

A file is asked for by the name the list gives. A name of more than
two parts below `attachments`, one with a part that is empty, `.`,
`..` or past 255 bytes, one that holds a control letter and one
shaped like a token are refused as a document the hypha doesn't
name, and so is a name of no file there, or of a link. A name any
part of which says it holds a secret is answered
`{"Kept": "Token"}`, unopened. A file that isn't text is refused
`the attachment isn't text, and no ask sends one that isn't: tell
your orchestrator, as a finding`. The log says the list and a file
of it as it says a document, as `…'s attachments, which was sent`.

A node from before attachments were read refuses their list, and
each file of it, as a document the hypha doesn't name; a worker
machine's node from before refuses both as
`no quest's hypha names a document so` and asks no machine. A node
that reads them never refuses the list so. Refused so,
`mycelium hyphae show QUEST attachments` says in words of its own
that the quest's attachments are not listed and that a node asked is
from before, ending on `mycelium hyphae show QUEST --open`. Asked
for one file and refused so, the command says that either the quest
holds no attachment so named or a node asked is from before, and
ends on `mycelium hyphae show QUEST attachments`, which lists them
or says that a node is from before.

#### A Hold That Reads as Here

An end of a link asks its own node whether a session on the machine
at its other end would read a quest here, before it hands on that
machine's ask for a quest it was not given:
`{"ReadsAsHere": {"machine", "held", "session"}}`, the machine, the
id of a hold on it, left out where the session runs in none, and
the id of the session that machine's node says runs in the hold,
left out where it says none. The pair is the
asking session's own or that of the hold it grew below, and the node
is not told which. Of a session that machine's node proved is the
one that asks, and that runs in no hold there, as a conversation a
pi host runs does, `held` is left out and the session alone is
said. It answers `{"ReadsAsHere": "Yes"}` or
`{"ReadsAsHere": {"No": why}}` by its own book of starts
(`starts.jsonl`) and by no word of the other machine's:

- The starts found are those that began as that hold on that
  machine, none where no hold is said, and, where a session is
  said, those that began on any
  machine and say `carried`, `resumes` or `reopens` of it, or keep
  it as a `session` that named their hold. A start that failed or
  was refused began no hold, so it is none of them.
- Where none is found the answer is `Yes`: the machine is the
  person's whichever book began the hold, and the ask opens a read.
- Each start found says a fence: its asker's own, which is none
  where the person asked it, or the one the start declared where
  that is stricter, which is what the machine that took the start
  was told. Where the strictest of them is the strict fence the
  answer is `No` with `that hold was started strict`, whichever of
  the starts is the newer.
- Else the answer is `Yes`.

The node reads the book it holds in memory, its 2,048 newest starts
and up to 40,960 held past them, opens no file and writes nothing.
An ask that says a word this node doesn't know is refused whole,
naming the word, and a node from before this ask refuses it as a
line it can't read, as a node from before a line with no `held`
refuses that one: an end hands nothing on by any of them. The answer
says nothing of any quest. What a quest whose README keeps its
documents home is answered stays the asking end's to hold back.

What the book doesn't say: it says the fence a hold started in, so a
hold whose session turned strict since is known to its own machine's
node alone, which refuses it there. A fence a start declared that
this build can't read is read as none declared. A start's line
keeps the sessions that named its hold while this node held their
presences, eight at the most (The Socket, of `starts.jsonl`), so a
session a worker machine's node carried on to another machine is
found by the start that began it; one this node held no presence
of in that hold, one let go for a later session of the hold, and
a ninth of a hold whose eight are each present or whose start
began strict, are found by no
start here. A session is kept on the hold it named first, and on a
start of a hold it names later only where that start says
`carried`, `resumes` or `reopens` of it: so a presence written
under a session's id, naming a hold started strict, makes that
session strict in no other hold, and a session begun again by hand
in a hold started strict is strict while it is asked of in that
hold and no longer once it has left it.
Known wrong: a session found by no start is answered `Yes`, so
one a start of this book began strict reads here once it runs in
a hold the book holds no start of and is found by none, where
its own machine's node doesn't hold it strict. Where the
hold is in the book the strictest of the hold's starts and the
session's stands, so no id loosens a hold started strict, and a
session strict by its own machine's node is refused there before
this is asked.

#### A Quest's Open View

A cell that has none of a quest's files can still ask what the quest
leaves open. It asks as it asks for a
document, with the word `open` where a document's name would stand:
`{"Hypha": {"quest": "QEST-20261116-KESTRL", "document": "open"}}`.
The word is no document's name, having no `.md` and no folder, and
only the word whole and as written asks for the view: `Open`,
`open.md`, `open/` and `plans/open` each name a document and are held
to every term a document is. The answer is
`{"Ok": {"Hypha": {"record", "document": {"Open": view}}}}`, the
quest's record, whole but of a quest kept home as the bounds below
say, and a view of these fields:

- `summary`: the first paragraph under the README's `## Summary`
  heading, on one line and cut to 600 letters; null where it has
  none.
- `documents`: each document the record names but `JOURNEY.md`, as
  `{"name", "stage", "items", "kept", "dropped"}`. `stage` is the
  word its front matter says for `stage`, where that is one plain
  word of letters, digits, `-` and `_`, or null. `items` holds each
  line that opens `- [ ]` outside a fenced block, as
  `{"line", "heading", "text", "cut"}`: the line it stands on counted
  from one, the heading it stands under cut to 160 letters, that
  first line alone cut to 160 letters, and whether it was cut. No
  line under an item is said. `kept` is null, or why nothing of the
  document is said, as a document's own answer says it (`"Token"`,
  `"Long"`). `dropped` counts the unticked items that aren't said.
- `holders`: the sessions the answering node knows work on the
  quest, at most 64, as `{"address", "machine", "state", "since",
  "last_turn"}`: `state` is `busy`, `idle`, `ended` or
  `unreachable`, `since` is since when it has stood so, and
  `last_turn` is when its last turn ended where the node holds that.
  Neither is when the session was last heard, which says nothing of
  whether it works. A node knows the sessions of the machines it
  hears, so the machine a worker machine hangs from names more than it
  does. A session writes its own presence, so each time is said as the
  node reads it, a session whose address is no address isn't named,
  and one that names a quest is said to work on it on its own word.
- `home`: whether the quest keeps its documents home.
- `more`: whether more stood than the answer says: more open items,
  as the bounds below say, or more holders than 64.

Nothing else a document says is in a view. These bounds hold for
every way one is asked:

- Every document read is one the node's own record of the quest
  names, opened inside the quest's folder and never through a link,
  as a document asked for by name is. No name or path comes from the
  ask.
- A document whose name or text holds something shaped like a token
  says no item and is `kept` as `"Token"`. An item whose line holds
  such a shape is dropped whole and counted in `dropped`, a heading
  that does is left unsaid, and a Summary that does is null, each
  before any cut, so no cut leaves part of one. The shape is looked
  for in the line as it was written and as it is said, on one line
  with each mark that turns it taken out, so none hides a token
  written around it.
- A quest that keeps its documents home (`documents: home` in its
  README's front matter, or a realm said there that is not its
  node's) has none of them opened or named: its view
  says `home` and nothing else, naming no holder, and the record
  beside it says the quest's id alone, with the `key` and `kind`
  that say no more than the id does: no title, status, priority or
  parent, and no document. A session's own row says its quest's
  title, so naming who works on such a quest would name it. The
  node that answers cuts it so, and so does the link's end that
  writes it on, of any view that says `home`, whatever its node
  said: a node of a build from before this bound says the title
  and the holders. A quest whose title or open items carry words
  not meant for every cell of the realm is marked so.
- A view holds at most 96 KiB of items, each counted with its
  heading. The document that reaches the bound counts its remaining
  items in `dropped`, no document after it is read, and `more` is
  true. It is true too where the quest holds more documents than its
  record names, and where one the record names is gone, isn't text
  or couldn't be read, which fails no view.
- The log says who asked for which quest's open view and how it was
  answered, as it says a document asked for, and never a word of
  what the view held.

A view is answered of more quests than a document is, since it is
the node's own bounded words and no file. Over a link, an end that
may ask this machine for a quest at all is answered a view of any
quest this machine's node holds, with no mark asked whether it
reaches the quest ([A Link](../a-link.md#a-link)); every other ask keeps that
reach. Since no mark was asked, the link lets only a view cross for
a view's word: a node that answered one with a document's words,
with a record alone, or with a record beside why a document is
kept, has that refused at the link, as what a node of a build from
before the view gives, and never written to the end. The quest's
record rides
with its view, as it rides with a document, so such an end learns of
any quest that keeps nothing home what a record says: its id, title,
status, priority and parent, and the names and sizes of its
documents. Of a quest kept home it learns the id alone, as the
bounds above say, since a record that says more is answered only to
an end the quest was given ([A Link](../a-link.md#a-link)). On a worker machine's
worker socket a view is asked by a session in a hold, as every read
is, so a strict hold reads none ([The Worker
Socket](the-worker-socket.md#the-worker-socket)). What a session is handed is said as the
answering machine's words, `read from MACHINE`, and never as its own
quest's text.

A node from before this view refuses the ask as a document its
record doesn't name, or as a name no record lists, in those words;
of a quest kept home it answers the record and that the documents
stay home, which a link of this build lets cross to no end. A link's
end from before this view can't read one, so one is asked and
answered only between ends that say `views` ([A Link](../a-link.md#a-link)); an
older end that answers for a node of this build says its node gave
no answer. What a document or a view is said as, `Said`, `Kept` or
`Open`, may be joined by kinds a later build says: an end or a node
reads one it doesn't know as `"Otherwise"`, which is no view, and a
link's end that answers for its node writes none to the other end,
refusing it as `<machine>'s node answered what <machine>'s link is
too old to read`. So `views` says an end reads the frame a later
view rides in, not that it carries one. A view past what a link
writes in one line crosses as nothing, refused as `the quest's view
is past what a link answers in one line`.
`mycelium hyphae show ID --open` prints a view, and with `-o json`
the answer as the node gave it. A view read of a copy ([The Worker
Socket](the-worker-socket.md#the-worker-socket)) is printed under a first line that says
so: whose copy it is, when its newest change was there, which machine
gave no answer, and that who works on it is said only as the copy's
machine knows. In the answer itself only `asked` tells a copy from the
quest whole.

#### A Cell's Open View

A cell on a worker machine reads of a far cell only what its own
machine's node was told of it: of the machine that one hangs from with
no last turn, of a machine it has no link to nothing at all,
since it hears of those sessions only as stubs, and of none whether
it still holds a process. So it asks, as it asks for a quest's open
view, with a word where a document's name would stand and a name
where a quest's id would:
`{"Hypha": {"quest": "kestrel", "document": "cells"}}` for each cell
of a machine, and `{"Hypha": {"quest": "7WRKR1", "document":
"cell"}}` for the one known by that id or address. Only the word
whole and as written asks for the view, and the name is letters,
digits, `-` and `_`, 64 at most, or the ask is refused as
`no machine is named so` or `no cell goes by an id or an address
so`. The answer is
`{"Ok": {"Hypha": {"record": null, "document": {"Cells": view}}}}`:
it is of no quest, so no record rides with it. The view holds:

- `machine`: the machine whose node answered.
- `cells`: each session asked for that the answering node holds a
  whole presence of, 256 at most, those that run before those
  ended, then by machine and id. A session a stub alone tells of is
  no row. Each is `{"id", "addresses", "machine", "state", "since",
  "last_turn", "title", "process", "memory"}`. `addresses` lists
  those its presence lists that are addresses, eight at most.
  `state`, `since` and `last_turn` are as a quest's view says them
  of who works on it. `title` is its title on one line, cut to 120
  letters as a stub's is, or null. `process` is whether its hold
  still runs a program and `memory` the bytes that program and
  every process below it hold resident, added up; each is null
  where the answering node can't say it of its own knowledge.
- `more`: whether that node holds more of them than it said.

Nothing else of a cell is in the view: not its quest, its log, its
folder, its fence or the line it tells its peers. These bounds hold
for every way one is asked:

- A session writes its own presence, so each time is said as the
  node reads it and never as it was written, a cell whose id or
  machine holds something shaped like a token is no row, and a
  title that does is null.
- Which process is a session's is never the session's to say.
  `process` and `memory` are said only by the node of the machine
  the cell runs on, of a hold that node keeps: the program is the
  one the holder's own record names, and it is said to run only
  where the kernel names that holder as its parent as the answer is
  made, so a number the kernel has since given another is unsaid.
  A status the node can't read is unsaid too, never said gone:
  `process` is false only where the hold is parked or the kernel
  holds no such program. A hold says only the one session found in
  it that runs still, or the one found in it at all where none
  does, as a parked one is: where two that run are found in one
  hold neither is said, whichever is asked for, and one that ended
  there says nothing once another runs. A session that says a host
  runs it, in any shape, is never said, since its process is the
  host's and the hold that joins it to a window runs none of it;
  nor is any on a machine whose kernel tells none, as a Mac. On a
  worker machine, which hold a session runs in is the node's own word,
  read from the peer the kernel names on the session's socket. On a
  machine where sessions run as the node's account it is matched
  from the presence against the holder's record. A session there
  that says another's hold blanks both where that one's own
  session runs; where the hold has no session of its own, as one
  that holds a host or a plain program, it is told that hold's
  program runs and what it holds resident, a number of that
  machine said to a session already on it.
- What runs below a hold's program is the session's to choose, so
  at most 8,192 of the kernel's processes are read to add it up,
  off the thread the node serves on: past that `process` is said
  and `memory` is null, never nought, as it is where any listed
  process can't be read. Each look takes one of the turns the node
  reads its documents in, four at once, and an ask no turn comes
  for is told `this node is reading as many documents as it reads
  at once; ask again`.
- The log says who asked for which view and how it went, never what
  it was asked of, which is the asker's to choose, nor a word of
  the answer.

A node says how cells stand to whoever may ask it a quest's view on
its own socket or its worker socket ([The Worker
Socket](the-worker-socket.md#the-worker-socket)), and over a link only to its own
workers and the machines it made, which hang from it ([A
Link](../a-link.md#a-link)): no unit and no machine beside it. So the road is
one hop. A worker machine's node answers for its own cells; every other
cell it asks of the machine it hangs from, which answers from what its
own node holds and passes nothing on. That machine holds the own
word of each session on a machine it links, so a cell on a machine
the worker machine has no link to is said by it, naming that machine,
with its state and last turn, and with `process` and `memory` null:
only that machine's own node could say those, and nothing is asked
of it through another.

A node or a link's end from before this view knows neither word:
it takes one as a document's name, and refuses the ask in the words
it refuses a quest it doesn't hold or reach. Such an end hands on no
`Cells` answer either, which it reads as `"Otherwise"`. So a worker
machine reads a cell's view of the machine it hangs from only once both
run a build that says it, which `views` in a hello doesn't tell; an end
from before `views` is asked none. `mycelium hyphae show NAME cells`
draws a machine's cells a line each, `mycelium hyphae show NAME
cell` the one, and with `-o json` either prints the answer as the
node gave it.
