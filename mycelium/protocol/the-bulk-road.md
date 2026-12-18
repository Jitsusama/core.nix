## The Bulk Road

A byte stream of its own between two machines, beside the link and the
share, by which the parts of a carried session's scratch cross at any
size. A share frames each 64 KiB of a file as base64 in a line of the
link, which every other message of the two machines waits behind, and
the end that takes a file holds it whole in memory until it is laid; a
scratch of gigabytes needs neither. So a carry's harness cuts the
scratch into parts, names them in its done file, and the parts cross
here as raw bytes over a stream that carries nothing else, while the
link goes on carrying messages.

What is built is the ask, its two ends, the one that lands and the
one that sends over one stream after another, the node that sends as
it is asked at its socket, and the step of a carry that asks it: its
answer step, once the machine the session goes to holds the done
file that names the parts (Carrying a Quest). A session's harness
packs parts only where the steer that orders its carry says `bulk`,
which its node lays where the machine carried to declares
`takes_bulk` and a way the node keeps to it carries a stream. Built
too is the fetch, by which the end that asked lands and the end it
reached sends. Nothing asks a node to fetch, and no ask at its
socket does: no session moves yet toward a machine that only dials.
And one file more crosses here that is no session's part: the file
an act hands its asker, which the node that ran the act sends ([A
File an Act Hands](#a-file-an-act-hands)).

Built as well is the word the landing end says to its machine's node
as a session's last part lands, on which that node asks the
session's lay (A Landing Told to Its Node).

### The Ask

A machine asks a bulk stream as it asks a link: over SSH, by its
pinned link key, in the words `mycelium bulk --realm REALM` and no
word more. The key's line on the machine reached runs `mycelium ssh`,
which serves the ask as `bulk` among the asks a key may make (`ssh
--acts` lists it as `ask bulk`, and each line a key may say on the
stream as `bulk part`, `bulk chunk` and `bulk fetch`) and refuses
another realm's as it refuses another realm's link. The process sshd
started is the landing end, and its input and output are the stream.

A machine reached by a provider's program asks through it, as it
links through it: `PROGRAM bulk --realm REALM PLACE`, the words its
link is dialled with but for the one that names the ask. The program
reaches the place as it does for a link, asks `mycelium bulk --realm
REALM` there by the same pinned key, and carries the stream on its
own input and output; what it and the far machine say on its error
output is read into the log, escaped and bounded, and never passed
on. The word is the program's own to have, and its provider's to
add.

The ask names no folder, no hypha and no machine. The machine that
sends is the one the key proved: the name its line gives with `--from`,
up to its first dot, as a handover is named. Where a part lies is the
landing end's to choose, by what its own node says it keeps: the
folder of the hyphae's scratch, asked of the node's socket as a link
asks where its node keeps its folders. A node that shares no hyphae
lands no part.

A node from before the ask refuses it as any words a key may not ask,
in a sentence that ends «all a link key may ask», which is how its
sender knows the machine can take no part until its node is updated.

A provider's program from before the ask says in words of its own
that it has no such word, which no node can know. What is read is
how it ends: having sent nothing on its output, with a code that is
neither 0 nor 255, which SSH ends with where a machine is out of
reach and a program hands on. A far machine's own end hands its code
on through a program the same way, where its node is down, shares no
hyphae or is from before the ask in words that are no key's refusal.
So the send ends at that stream, and the words its part is given up
in say what was seen, name no one cause and tell nobody to change a
program.

Nothing is kept of such an end, so every send through such a program
or to such a node pays one run of the program, at no pace of its
own. Were that ever a machine's load, the pace would be by program
and place, never by program alone: one machine's node that was down
must not end the streams to every other.

### The Lines

Each line is one line of JSON ended by a newline, 1024 bytes at the
most. The sender says:

- `{"part": {"quest", "session", "file", "bytes", "sha256", "sum"}}`:
  a part begins, or goes on. `quest` and `session` are their ids;
  for a file an act handed, which is no session's, `session` holds
  the name the act handed it by. `file` is the part's bare name,
  `<session>.scratch.<n>.tar`, `n` from 1 to 9999 with no leading
  zero, a pass ahead's `<session>.ahead.<pass>.<n>.tar`
  ([A Pass Ahead](#a-pass-ahead)), or a handed file's
  `<name>.handed`; `bytes` is how many bytes it holds and `sha256`
  their sum in lower-case hex; `sum` is how many bytes all the
  session's parts hold together, of a pass ahead all that pass's
  parts, and a handed file's own `bytes`, since it is all there is.
- `{"chunk": {"at", "bytes", "sha256"}}`, and after its newline that
  many raw bytes: the part's bytes from `at`, 4 MiB (4194304) at the
  most, with their own sum.

The end that asked sends, unless its first line asks the end it
reached to ([A Fetch](#a-fetch)). Whichever end sends, the other
lands.

The landing end answers each line with one of:

- `{"staged": N}`: it holds the first `N` bytes of the part in hand,
  and the next chunk starts there.
- `{"landed": {"file", "bytes", "sha256"}}`: the part lies whole where
  it belongs, and `sha256` is the sum the landing end hashed from its
  own disk.
- `{"refused": "WORDS"}`: it takes no more, says why and what mends
  it, and ends the stream.

A line that holds a key the end that reads it doesn't know is no
line. A hypha's or a session's id is letters, digits, dashes,
underscores and dots, opening with a letter or a digit, 64 bytes at
the most, so no word of a line makes a path.

### What a Machine Takes

The landing end takes a part only as a done file names it, which its
machine holds already:
`<scratch>/<quest>/handover/<machine>/<session>.done.json`, with
`<machine>` the machine its key proved. That file crossed by the share,
as the hypha's handover does, before the carry asked for a stream. It
must be the session's own (its `session` is the part's), and its
`scratch.parts` must name the part's `file` with the same `bytes` and
`sha256`, among parts whose bytes add to the part's `sum`. The file is
read through no link and no further than 4 MiB. A part no such file
names so is refused in one sentence, the same whatever is unlike, so a
refusal tells a sender nothing of what the machine holds. So a pinned
key lays no file on a machine that a carry of that hypha from that
machine didn't say first, and no more of one than was said.

A part lies at `<scratch>/<quest>/bulk/<machine>/<file>`, outside the
handover, so no share weighs it. The two folders are made where they
aren't there, for their group to work in (`770`), and pass their
group on to what is laid in them where the hypha's scratch does, as
a machine's does (`2770`). A part is laid for its owner to write and
its group to read (`0640`), as a session of the machine's account
reads it. A hypha's scratch is its sessions' to write, so each piece
of that path from the scratch down is opened by its bare name within
the folder before it, following no link, and what is written is the
file that was opened: a link set where a part or its folder is to lie
is refused, and nothing is written through one. Nor is a part added
to a staged file that bears another name as well, since a session can
give a file it may not write a second name there. A folder there that
anyone may write, or that belongs to neither the landing end's
account nor the scratch's owner in the scratch's group, is refused
too.

### The Disk

The landing end reads how full the disk under the scratch is before
it takes a byte of a part, as `df` reads it: the bytes in use against
those and the bytes its account may still write. Two lines are held,
since they guard two things:

- **63 hundredths, before a session's first part.** While its parts
  are laid a session's scratch stands on the disk once whole and one
  part over, as each part is unpacked and then taken away. So where
  the machine holds nothing of the session's parts yet, it is refused
  if the bytes in use, `sum` and the largest part its done file names
  together pass 63 hundredths of the disk: the line the disk's keeper
  holds a machine under, so a carry never starts what would end past
  it. The first part of each pass ahead is judged so, by that pass's
  `sum` and the largest part its ahead file names, where the machine
  holds nothing of that pass.
- **70 hundredths, at every part.** A disk can fill for other reasons
  after the first part was judged. A part is refused where the bytes
  in use and the bytes of it still to come would pass 70 hundredths:
  the line the keeper never lets a machine cross.

Each refusal names the figure that refused it. Nothing is staged for
a part refused so, and what was staged before stays. The disk is read
at each part and not held between two, so two streams landing at once
can together pass a line by less than the two parts in hand.

### Staging and Going On

A part is staged beside where it is to lie, as `<file>.partial`. A
chunk is taken only where it starts at the byte the part is staged
to, holds from one byte to 4 MiB, and ends within the part; any other
is refused before a byte of it is read. Its bytes are added only once
their sum holds: a chunk whose sum fails is left out and answered
with the same `staged`, and is its sender's to send again. One chunk
is all of a part either end holds in memory. What is staged is synced
to its disk each 64 MiB.

Whatever ends a stream, what is staged stays. The next stream's
`part` line is answered with how much is held, and goes on from
there: a stream that drops costs the chunk in hand and no more. A
part staged whole is hashed from the disk, and only where that sum is
the one its done file names is it moved in under its own name, said
in the log with its bytes and its sum, and answered `landed`; where
it is another, what was staged is dropped and the part refused, to be
sent again from its start. A part that lies whole already, its sum
held, is answered `landed` at its `part` line and sent no more, so a
carry asked again sends nothing twice.

A machine lands two streams at once and one from any one machine;
one more is refused in words before a line of it is read. Each is a
lock in its node's own folder that goes with the process.

A part staged or laid that nothing wrote to for a day is taken away
as the next stream from its machine opens: what a carry that failed
before its session started left behind. Only a file named as a part
is, a carry's or a pass ahead's, or as a handed file is, staged or
laid, goes; whatever else lies in that folder is a session's own.

### The Sending End

The end that asked sends the parts its own done file names: the one
in its machine's own handover of the hypha, read as the landing end
reads the one it was sent. It says a part's line, and from the answer
on it sends only what is asked for: chunks from the byte the landing
end says the part is staged to, each read from the part's file as it
is sent, one in memory at a time. A chunk answered with the `staged`
it started at was left out by its sum and is sent again; left out
three times running, its part is given up. A part answered `landed`
is sent no more, and the next part's line follows on the same stream.
What the sender keeps of each part is what the landing end answered:
how many bytes it holds, the sum it hashed once the part lay whole,
or the words the part was given up in.

A part is given up, and no part after it sent, where the landing end
refuses it, in that end's words, and where its own machine can't
send it, in the sender's: its file holds another length than its
done file says, bears another name as well, or can't be read. A
refusal counts though the landing end said it and ended before it
read a line. A refusal that asks to be dialled again, as a third
stream's does, ends the send like any other: the carry is asked
again.

A stream that ends with parts still to land is dialled again: 5
seconds after the first, and after each that follows twice as long
as the last, 60 seconds at the most. Each dial waits its turn among
its node's dials, and gives the turn on as the stream's first line
is answered, or once the landing end has said nothing for 3 seconds,
as a link's dial does. A stream on which the landing end held more
staged than on the one before begins the count again; five running
that staged no more end the send. It ends at once where no stream
can be: the node keeps no way to the machine, the way it keeps
carries none, the way is a provider's program that ended with a code
of its own and none of a stream said, or the machine's node is from
before the ask.

A line of a file of SSH links carries a stream, and so does a
provider's program, each asked by the words its link is dialled with
but for the one that names the ask. The node pins the name its
machine first said over such a way, so a stream sent to a machine by
name reaches the machine a key proved under that name. A provider's
program whose machine has said no name over it yet carries none
until it has, the way a node's own start names pins none, and the
machine that keeps copies of the hyphae runs no session to take
parts for.

A stream says no hello, so a place remade as another machine takes
a stream until the link's next hello refuses it; it lands or serves
only what its own done files name.

### A Fetch

A machine that nothing can dial is sent nothing: a person's own
machine dials the workers a provider lent it, and none of them keeps
a way back. So the end that asked may land. Its stream's first line
is then:

- `{"fetch": {"quest", "session"}}`: the end reached is to send the
  parts of this session's scratch. Both are ids, and the line holds
  no other word: no path, no file and no machine.

The end it reached then says what a sender says, `part` and `chunk`
with its bytes, and the end that asked answers each as a landing end
does. A `fetch` is a stream's first line and no line after it: said
later it is no line of a stream. The end reached may also say
`{"refused": "WORDS"}` and end the stream, where it refuses the
fetch and where its own machine can't send a part, in
[the sender's words](#the-senders-words) for that.

The end reached sends what a send would have sent that machine, and
no more. The parts are those a done file in its machine's own
handover names,
`<scratch>/<quest>/handover/<here>/<session>.done.json`, the
session's own; and only where the carry that wrote it is marked as
going to the machine the key proved, by the mark a node sends on
([A Send Asked of a Node](#a-send-asked-of-a-node)):
`<session>.going` beside the done file, no older than it, read
through no link and no further than 1024 bytes, whose second line
is that machine's name as the key proved it, up to its first dot,
and whose third is the done file's hash. What a fetch serves passes
the same judge of what leaves a machine that a send passes: a carry
is marked as going only once its node's judge let it be made, and a
fetch serves nothing that no such mark names. The mark and the done
file lie in folders the hypha's sessions write, so a session that
writes both itself has parts it laid there fetched by the machine
it marked, unjudged.

Each part is read from `<scratch>/<quest>/bulk/<here>/<file>`
through no link, a plain file that bears no other name. Whatever is
unlike is refused in one sentence, the same whether the session, its
done file or its mark is missing or another's, so a refusal tells
the asker nothing of what the machine holds.

The end that asked lands as any landing end lands: only what a done
file it holds in the handover of the machine it dialled names, by
the same two lines of the disk, staged and gone on from as above. A
machine it fetches from lays no file on it that a carry didn't say
first. Each end is counted among the streams its machine lands, two
at once and one a pair of machines, and one more is refused in
those words.

A fetch is dialled again as a send is, by the same waits and the
same count, and ends at once for the same reasons. A node from
before a fetch reads the `fetch` line as no line of a stream and
refuses it in those words, which is how the end that asked knows
its parts can't be fetched until that node is updated.

No node says `fetch` yet: a node sends as it is asked at its socket
(below), and no ask there has it fetch, since no session moves
toward a machine that only dials. A machine serves a fetch all the
same, to whichever machine a carry's mark names.

### A Send Asked of a Node

A node sends a session's parts as it is asked at its socket, by two
asks that say the same three names and, of a pass ahead alone, which
pass ([A Pass Ahead](#a-pass-ahead)), and no key more:

| Asked | Answered |
|---|---|
| `{"BulkSend": {"quest", "session", "to", "pass"?}}` | `{"BulkFared": {"parts": [{"file", "bytes", "sent", "landed"?, "refused"?}]}}`, the send taken: each part the session's done file names, in its order, `sent` 0 |
| `{"BulkFared": {"quest", "session", "to", "pass"?}}` | the same answer, each part as it fares now |

`quest`, `session` and `to` are each a plain name: letters, digits,
dashes, underscores and dots, beginning with a letter or a digit, 64
bytes at the most, and `pass` a number from 1 to 9999. An ask that
says another key, lacks one of the three, or names what is no plain
name or no such number is refused whole. An answer says 9999 parts
at the most, a part's `file` in 84 bytes at the most, and a
`refused` in under 240 characters. A node from before the two
asks answers each `not a request: unknown variant`, naming it.

A send taken is answered at once and sent apart from whoever asked.
The node reads the done file in its own machine's handover of the
hypha and answers the parts it names, so the answer's count is how
many parts the node read, and whoever asked holds it against what it
knows the done file to name. `BulkFared` then says how far each has
come: `sent` is how many of its bytes the landing end has said it
holds, `landed` the sum the landing end hashed of the part once it
lay whole, there only once it does, and `refused` the words the part
was given up in, there only where it was. A send is over once every
part landed or one was given up; no part after one given up is sent.

A node sends a session's parts only where the carry is marked as
going there: the mark the carry's share step lays beside the done
file names the session, the machine, and the hash of the done file as
it stands, and is no older than that file. That is the word the share
sends the machine the handover's files on, so an ask reaches no
machine the done file was not bound for already, whatever asks it.
The landing end still takes a part only where it holds that done
file.

One stream at a time goes to a machine, since its landing end takes
one from a machine. A second session's send to the same machine is
taken all the same, answered with its parts each `sent` 0, and begins
once the sends asked before it to that machine are over, in the order
asked. A send to another machine waits behind neither. Each stream is
asked over a way in the node keeps whose machine said that name over
it this run, and takes its turn among the node's dials as a link's
does.

A send asked again while it is in hand, or once every part landed,
starts nothing and is answered as it stands. One that was given up
is begun again, and goes on from what is staged.

That kept answer is one carry's, asked twice, and never the next
carry's. A session can be carried to a machine it was carried to
before, and each carry lays its mark anew for a done file of its own.
So the node keeps, with a send that landed, the hash its mark bound
and when that mark was written. An ask that finds a mark laid since,
for another done file or the same one written again, is the next
carry's: its done file is read and its send begun in the place of
the one kept, so a session holds one place among the sends a node
answers for. An ask that finds the same mark, or none, is answered
as kept. A carry asked while the send of the one before it is in
hand is answered as that send, and no second is begun beside it.

The node keeps its
sends in memory alone: 64 in hand at the most, and how the last 256
that ended fared, the one that ended first forgotten first. A node
started again holds none, answers `BulkFared` that it holds no such
send, and is asked `BulkSend` again, which lands nothing twice.

A send in hand is one of the `holds` its machine's record says, from
the moment it is taken until it is over, a send that waits behind
another included: a machine that sends is not read as holding
nothing, so no node rests its links or stops it under a send, and it
is placed on as a machine with that much in hand. The record says
the count as the machine is next measured: within the minute, or
sooner as a session there is held or let go. Each send is a locked
mark in the node's folder of holds that goes with its process, so a
node that died leaves none counted. A send that can't be counted is
refused rather than sent uncounted.

A node takes away nothing it sent: the parts in its machine's own
bulk folder are its session's harness's to take away. On the machine
sent to, what a stream staged or laid and nothing wrote to for a day
goes as the next stream from the sender opens (Staging and Going On),
and a part laid is the arriving session's harness's from the moment
it unpacks it.

### A Pass Ahead

A session's scratch crosses before any carry of the session is
ordered, so the carry itself brings only what changed since: a pass
at a time, each the parts its harness packed of what the pass before
left out. No done file stands before a carry is ordered, and no
carry's mark, so a pass crosses on two files of its own in the
session's handover, which this road reads and never writes:

- **The ahead file**, `<session>.ahead.json`, which the session's
  harness writes as it packs a pass. It names its `session` as a
  done file does, the pass it stands at in `ahead.pass`, and in
  `scratch.parts` that pass's parts alone, each
  `<session>.ahead.<pass>.<n>.tar`, the pass and `n` from 1 to 9999
  with no leading zero. It is read through no link and no further
  than 256 KiB.
- **The mark of where a pass ahead is bound**,
  `<session>.ahead.bound`: three lines, the session, the machine,
  and the hash of the ahead file as it stands, no older than that
  file. It lies in the handover, where the session's account writes
  as it writes a carry's mark, so it binds as a carry's mark does
  and no tighter. It is laid anew after each pass, since each pass
  writes the ahead file again.

A node sends a pass as it sends a carry's parts, by the same two
asks with `pass` said. It takes the send only where the ahead file
in its own machine's handover stands at that pass, names parts of
that pass alone, and is bound by its mark to the machine asked; any
other is refused in one sentence, the same whatever is unlike. So an
ask reaches no machine the node itself did not bind the pass to. An
ask that says no `pass` is a carry's, and neither answers for the
other.

A pass is a send of its own among those in hand, counted among its
machine's `holds` as any is. It waits its turn to the machine behind
the sends asked before it, so a carry ordered while a pass crosses
is sent behind it, and no ask ends a send in hand. Once a pass is
over the node answers for no pass of that session to that machine
that was over before it, so a session sent ahead many times
keeps one place among the 256.

A session's passes are numbered from 1 again once the machine it was
bound to dropped what it held of them. A pass that landed is kept as
a carry's send is, with what its mark bound, so the same number asked
under a mark laid since, with the ahead file standing at that pass,
is sent anew. Where the ahead file reads and stands at a later pass,
the pass asked was sent, and the kept answer stands. An ahead file
bound since, which names that pass's parts in no shape a pass is
sent in, is refused in the words any such file is.

The landing end takes a part of a pass only where the ahead file it
holds from the machine its key proved stands at the part's pass and
names the part's `file` with the same `bytes` and `sha256`, among
parts whose bytes add to the part's `sum`. A done file names no part
of a pass, and an ahead file none of a carry. The part lies beside a
carry's, at `<scratch>/<quest>/bulk/<machine>/<file>`, staged, hashed
and moved in as one. Each pass is held to the disk's first line anew
([The Disk](#the-disk)), whatever lies there of the pass before it:
the passes lie side by side until the session's harness there has
unpacked each and taken it away, which is that harness's to do as it
is of a carry's parts. A part of a pass nothing wrote to for a day
goes as a carry's does.

A pass is never fetched: a fetch names a session, and is served its
carry's parts alone.

A landing end from before this takes no pass: it refuses its part as
one no done file names. A node from before it reads no ask in one
that says `pass`, and sends nothing.

### A File an Act Hands

An act answers in what it writes, which crosses a link a line at a
time, so it answers in no file of any size. An act whose row says
`hands` (The Socket) leaves one file in the folder its run is given,
and the node that ran it sends that file by this road to the machine
that asked the act: a repository's bundle, for a session on a
machine its host won't serve.

The file is no carry's, so no done file names it, no mark says where
it goes and no ask at a socket sends it. The node that ran the act
says where it goes, and nothing else does: the machine whose own
link brought the ask, and the hypha the node holds of the asking
session there. It crosses as one part, `<name>.handed`, `<name>` the
plain name its act handed it by, read from the folder the run left
it in and from no scratch.

The landing end takes a handed file only where a session of that
hypha wrote that it awaits it. The word is a plain file,
`<scratch>/<quest>/awaited/<machine>/<name>`, `<machine>` the
machine the file is awaited from, as its key proves it: one line,
the most bytes the session takes, in plain digits. A session writes
it before it asks the act, since it names the file first. Each piece
of that path is opened by its bare name through no link, as a part's
is, and the landing end makes nothing there. A file nobody awaits
from that machine is refused in one sentence whatever is amiss with
the word, and one of more bytes than was said in its own. So a pinned
key lays
no file on a machine that a session of that hypha there didn't say
it awaits, and no more of one than it said. The file lies at
`<scratch>/<quest>/bulk/<machine>/<name>.handed`, staged, hashed and
moved in as a part is, held to the disk's two lines as a session's
first part is, and is the awaiting session's to check against what its
act answered and to take away, with the word it wrote; one nothing
wrote to for a day goes as a part does.

The node takes a handed file as a send among those it has in hand:
one stream at a time to a machine, behind any asked before it, 64 in
hand at the most, counted among its machine's `holds` until it is
over. A file handed by a name that is still in hand for the same
hypha and machine is refused, since each run of an act leaves a file
of its own and the one crossing is not the one its asker's run
wrote; once that send is over, landed or not, the next of the name
is sent anew. `BulkFared` says how it fares to whoever asks by its
hypha, its file as `session` and its machine. What the landing end
refuses once the stream runs is kept there and said to nobody else:
the session that awaits the file sees only that it doesn't come, and
asks the act again. The run's folder, with the file, goes once the
send is over; a node started again holds no such send, and the act
is asked again.

A landing end from before this takes no handed file: it refuses its
part as one no done file names.

### A Landing Told to Its Node

The parts of a scratch cross after their session has started on the
machine they go to, and that session's harness lays them as a turn
of its own begins. A session at rest has no turn, so its parts would
lie unlaid for as long as it rested. So the landing end says to its
own machine's node, at its socket, that the last part landed:

| Said | Answered |
|---|---|
| `{"BulkLanded": {"quest", "session", "from"}}` | `"Noted"`, the session's lay taken in hand; an `Err`, in The Node's Words, where the node asks none |

The landing end says it each time a part comes to lie whole, landed
over its stream or found laid by it, and every other part the done
file names lies whole beside it. It says so once it has answered
the part, whether or not that answer reached the end that sent, so a
stream that ended there tells again as the next finds the part laid.
The end that fetched tells the node of the machine it lands on the
same way. `quest`, `session` and `from` are plain names as a send's
are, `from` the name the handover is kept under, and a word that
says another key, lacks one of the three, or names what is no plain
name is refused whole.

Nobody who says the word is believed. It tells the node when to
look: the node reads the done file its own machine holds from `from`
and the folder the parts lie in, each part a plain file of the bytes
the done file names and none hashed again, and asks a lay only where
it reads every part whole itself. What it asks is the harness's own
lay of that session, `pi-carry lays --session ID`, as a laid run on
its own machine ([A Laid Run](the-socket/a-laid-run.md#a-laid-run)):
for the session's hypha and vouched as that session; in the fence
the session's arrival was vouched in there, never looser than the
agent fence; told where the hyphae's scratch lies
(`PI_QUEST_WORKSPACES`) and the worker socket its sessions speak
through (`MYCELIUM_WORKER_SOCKET`); and given a life of 600 s and
120 s more for each GiB of its parts, begun or whole, 14400 s at the
most. The run is laid under a word made of the parts the done file
names, so a second telling of one landing lays no second run while
the first's record is kept, and is answered `"Noted"` too.

The fence is read from the node's own book of starts and not from
its list of sessions, since a scratch of one part lands before its
session is listed, and a session that rests is listed late or never.
The node finds the hold on its machine whose command is that
session's arrival from `from`, and takes the fence the book says an
agent's start began that hold in: the one the machine the session
left vouched it in, which the launcher the hold went through doesn't
say, since an arrival's hold raises itself to strict past the agent
fence's launcher. The book keeps that start, with the hold it began,
as the hold's holder answers, which is before the machine the
session left hears that its arrival started and so before it sends a
part. What the session claims where the node lists it,
and the strictest fence it was seen in, each raise that fence where
it can be read and say nothing where it can't. Where no such hold
stands, or the book keeps its start as the person's, which says no
fence, the fence is the stricter of what a session listed there
claims and was seen in, and strict where it isn't listed or either
can't be read. A strictly fenced run writes no hypha's scratch, so
where the fence comes to strict the node asks no run: its log says
that the lay wasn't asked, that the session's own turn lays the
scratch, and which of the two readings made the fence strict. So a
scratch whose parts land where no hold of its arrival stands, and
one whose arrival the book keeps as the person's, are laid by the
session's own turn unless the node lists the session in a looser
fence as the word comes: nothing asks the lay a second time once
the session is listed.

The node's log says what it read and that it asks the lay, then the
laid run's name, then how that run ended and the last line it said.
The end is said by the harness's codes: 0 laid, laid already, or no
arrival of that session there; 75 not every part had landed as the
lay read them; 1 not laid whole, or laid with its record unwritten;
64 asked wrongly. A lay takes a part away as it lays it and keeps one
it couldn't lay whole or take away, and a harness from before a lay
said how it went ends 0 whatever it did. So a run that ended 0 is
said as laid only where no part the done file names still lies where
it landed; where one does, the log says how many and reads nothing
more by it. The node keeps nothing of a lay but that run's own
record, as any laid run's, and a node that stops says no end of a
lay it was waiting on.

The word costs nothing where it is lost. A node that is down, one
from before the word, which answers `not a request: unknown
variant`, and one that refuses it are each said in the landing end's
log, and the stream goes on: the session's own turn lays its
scratch, as under a node from before the word, and the harness
keeps a lay a node asked and one a turn began apart. Nothing asks a
lay by the clock, and no node asks one of a machine other than its
own.

The landing end waits for its node's answer before it reads the next
line of its stream, and gives up on each write of the word and each
read of the answer after 4 s. It says the word on a thread of its
own, apart from the one that lands the stream; where it can start no
such thread, or that thread stops before an answer is read, its log
says so as it says a word no node took, and the stream goes on.

### The Refusals

Each opens with the machine that refuses, ends on what mends it, and
stays under 240 characters whatever names fill it: a name past its
bound is said by its two ends about `..`. A fetch's refusal says
two machines twice, each cut to 23.

| Refused | Its words |
|---|---|
| A line that is no line of a stream, or none in its place | `HERE reads no line of a bulk stream in that: a part or a chunk, one line of JSON under 1024 bytes; send a part's line first` |
| A part no done file held names so | `HERE holds no done file from FROM naming FILE with those bytes and sums; carry again once its handover has crossed` |
| A part of a pass ahead no ahead file held names so, at its pass | `HERE holds no ahead file from FROM naming FILE with those bytes and sums; send that pass again once its ahead file has crossed` |
| A handed file no session awaits from its machine | `HERE takes no FILE from FROM: no session of that hypha awaits it; say it is awaited, in the hypha's scratch, and ask the act again` |
| A handed file of more bytes than it is awaited at | `HERE takes no FILE: it holds BYTES bytes and is awaited at MOST at the most; await more and ask the act again` |
| A fetch of parts no carry marked as going to its asker | `HERE holds no done file of its own naming parts of SESSION for a carry going to FROM; carry it to FROM from HERE and fetch again` |
| A session's first part, by the disk | `HERE's disk is N% used, and SUM bytes of parts and one part more would take it past 63%; free NEED bytes there or carry to another machine` |
| Any part, by the disk | `HERE's disk would pass 70% used by laying FILE: it is N% used with LEFT bytes to come; free space there and send again from what is staged` |
| A link where a part is to lie | `HERE lays no part of QUEST: a piece of its bulk folder there is a link; take the link away on HERE and send again` |
| A folder owned or written as none should be | `HERE lays no part of QUEST: its bulk folder there is no folder of the account and group it expects; see its owner, group and mode on HERE and send again` |
| A third stream | `HERE serves 2 bulk streams at once and all are taken; dial again in a minute` |
| A second stream from one machine | `HERE already takes a bulk stream from FROM; send again once that one ends` |
| A chunk elsewhere than the staged end, or of no size a chunk may be | `HERE holds FILE staged to byte N and takes a chunk of 4194304 bytes at most that starts there; send from there` |
| A part that hashes whole to another sum | `HERE dropped what it staged of FILE: whole on its disk it hashes to another sum than its done file names; send it again from its start` |
| A write its system refused | `HERE couldn't write FILE (WHY); see its bulk folder and send again, which goes on from what is staged` |

### The Sender's Words

What a part is unsent in, or unfetched, where the end that dialled
and no word of the far one gave it up. Each stays under the same 240
characters, a machine's name said twice beside a file's cut to 28
and a program's file name to 14.

| Unsent | Its words |
|---|---|
| The machine's node is from before the ask | `TO's node is from before the bulk ask, so no part crosses to it; update TO's node and carry again` |
| The only way to the machine is the one the node's start names | `TO is reached only by the name this node's start gives, which no key proves, so no bulk stream is dialled to it; link TO by a way passed on or a line of the SSH file and carry again` |
| The machine's node is from before a fetch | `TO's node is from before a bulk fetch, so no part is fetched from it; carry it by a machine both reach, or again once TO's node is updated` |
| The way to the machine is a provider's program that ended with a code of its own and none of a stream said | `TO is reached by PROGRAM, which ended with code N before any of a bulk stream crossed, as a program with no word for one or a node down or older would; carry again, or to a machine linked over SSH` |
| The way to the machine is a provider's program its machine has said no name over | `TO is reached by a provider's program its machine has said no name over yet, so no bulk stream is dialled to it; carry again once TO's link stands` |
| The node keeps no way to the machine, or only the dial of the machine that keeps copies | `this node keeps no way to TO, so no part crosses; link TO and carry again` |
| The machine holds no done file of its own that names parts | `HERE holds no done file of its own that names parts of SESSION; carry again, so its session writes one` |
| The machine that fetches holds no done file from the far one that names parts | `HERE holds no done file from TO naming parts of SESSION; carry again once its handover has crossed` |
| A part's file holds another length than its done file says | `HERE holds N bytes of FILE where its done file says BYTES; carry again, so its session packs it again` |
| A part's file can't be read | `HERE couldn't read FILE (WHY); carry again, so its session packs it again` |
| Five streams running ended with no more staged | `the bulk stream to TO ended 5 times with no more of FILE staged; see that TO is in reach and carry again, which goes on from what is staged` |
| A chunk left out by its sum three times running | `TO refused a chunk of FILE 3 times by its sum; carry again, which goes on from what is staged` |

### The Node's Words

What a node asked at its socket refuses a bulk ask in. Each opens
with its machine and stays under the same 240 characters.

| Refused | Its words |
|---|---|
| An ask that names what is no plain name | ``HERE's node reads no send in that: `quest`, `session` and `to` are each a plain name of 64 bytes at most; ask again with the three as the carry names them`` |
| A send no carry's mark names the machine for | `HERE sends no part of SESSION to TO: no carry of it here is marked as going there; carry it there, which marks it, and ask again` |
| A pass ahead whose ahead file doesn't stand at it, bound to the machine | `HERE sends no pass ahead of SESSION to TO: no ahead file of it here stands at that pass, bound there; send it ahead again and ask again` |
| A send past the most in hand | `HERE's node has 64 sends in hand, the most it takes at once; ask again once one of them is over` |
| A file an act handed by a name still in hand for that hypha and machine | `HERE's node sends FILE to TO for that hypha already, so this one isn't sent; ask the act again once that send is over` |
| A send that can't be counted among the machine's holds | `HERE couldn't count a send among what it holds (WHY), so it sends nothing that could be stopped under; see that folder's owner, group and mode on HERE and ask again` |
| How a send fared that this run of the node never took | `HERE's node holds no send of SESSION to TO: none was asked since it started; ask the send again, which goes on from what is staged` |
| A send asked of a node that shares no hyphae | `HERE's node shares no hyphae, so it keeps no scratch to send parts of; carry from a machine whose node shares them` |
| A landing that names what is no plain name | ``HERE's node reads no landing in that: `quest`, `session` and `from` are each a plain name of 64 bytes at most; the session's own turn lays its scratch`` |
| A landing said to a node that shares no hyphae | `HERE's node shares no hyphae, so it keeps no scratch a part could have landed in; ask the node of the machine the parts landed on` |
| A landing the node reads no done file of with every part whole | `HERE holds no done file from FROM with every part of SESSION landed, so its node asks no lay; the session's own turn lays its scratch` |
