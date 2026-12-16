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

What is built is the ask and the end that lands. The end that sends,
and what a carry asks of its node to send, are
[coming next](coming-next.md#coming-next).

### The Ask

A machine asks a bulk stream as it asks a link: over SSH, by its
pinned link key, in the words `mycelium bulk --realm REALM` and no
word more. The key's line on the machine reached runs `mycelium ssh`,
which serves the ask as `bulk` among the asks a key may make (`ssh
--acts` lists it as `ask bulk`) and refuses another realm's as it
refuses another realm's link. The process sshd started is the landing
end, and its input and output are the stream.

The ask names no folder, no quest and no machine. The machine that
sends is the one the key proved: the name its line gives with `--from`,
up to its first dot, as a handover is named. Where a part lies is the
landing end's to choose, by what its own node says it keeps: the
folder of the quests' scratch, asked of the node's socket as a link
asks where its node keeps its folders. A node that shares no quests
lands no part.

A node from before the ask refuses it as any words a key may not ask,
in a sentence that ends «all a link key may ask», which is how its
sender knows the machine can take no part until its node is updated.

### The Lines

Each line is one line of JSON ended by a newline, 1024 bytes at the
most. The sender says:

- `{"part": {"quest", "session", "file", "bytes", "sha256", "sum"}}`:
  a part begins, or goes on. `quest` and `session` are their ids;
  `file` is the part's bare name, `<session>.scratch.<n>.tar`, `n`
  from 1 to 9999 with no leading zero; `bytes` is how many bytes it
  holds and `sha256` their sum in lower-case hex; `sum` is how many
  bytes all the session's parts hold together.
- `{"chunk": {"at", "bytes", "sha256"}}`, and after its newline that
  many raw bytes: the part's bytes from `at`, 4 MiB (4194304) at the
  most, with their own sum.

The landing end answers each line with one of:

- `{"staged": N}`: it holds the first `N` bytes of the part in hand,
  and the next chunk starts there.
- `{"landed": {"file", "bytes", "sha256"}}`: the part lies whole where
  it belongs, and `sha256` is the sum the landing end hashed from its
  own disk.
- `{"refused": "WORDS"}`: it takes no more, says why and what mends
  it, and ends the stream.

A line that holds a key the landing end doesn't know is no line. A
quest's or a session's id is letters, digits, dashes, underscores and
dots, opening with a letter or a digit, 64 bytes at the most, so no
word of a line makes a path.

### What a Machine Takes

The landing end takes a part only as a done file names it, which its
machine holds already: `<scratch>/<quest>/handover/<machine>/<session>.done.json`,
with `<machine>` the machine its key proved. That file crossed by the
share, as the quest's handover does, before the carry asked for a
stream. It must be the session's own (its `session` is the part's),
and its `scratch.parts` must name the part's `file` with the same
`bytes` and `sha256`, among parts whose bytes add to the part's `sum`.
The file is read through no link and no further than 4 MiB. A part no
such file names so is refused in one sentence, the same whatever is
unlike, so a refusal tells a sender nothing of what the machine holds.
So a pinned key lays no file on a machine that a carry of that quest
from that machine didn't say first, and no more of one than was said.

A part lies at `<scratch>/<quest>/bulk/<machine>/<file>`, outside the
handover, so no share weighs it. The two folders are made where they
aren't there, for their group to work in (`770`), and pass their
group on to what is laid in them where the quest's scratch does, as
a machine's does (`2770`). A part is laid for its owner to write and
its group to read (`0640`), as a session of the machine's account
reads it. A quest's scratch is its sessions' to write, so each piece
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
  it.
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
is, staged or laid, goes; whatever else lies in that folder is a
session's own.

### The Refusals

Each opens with the machine that refuses, ends on what mends it, and
stays under 240 characters whatever names fill it: a name past its
bound is said by its two ends about `..`.

| Refused | Its words |
|---|---|
| A line that is no line of a stream, or none in its place | `HERE reads no line of a bulk stream in that: a part or a chunk, one line of JSON under 1024 bytes; send a part's line first` |
| A part no done file held names so | `HERE holds no done file from FROM naming FILE with those bytes and sums; carry again once its handover has crossed` |
| A session's first part, by the disk | `HERE's disk is N% used, and SUM bytes of parts and one part more would take it past 63%; free NEED bytes there or carry to another machine` |
| Any part, by the disk | `HERE's disk would pass 70% used by laying FILE: it is N% used with LEFT bytes to come; free space there and send again from what is staged` |
| A link where a part is to lie | `HERE lays no part of QUEST: a piece of its bulk folder there is a link; take the link away on HERE and send again` |
| A folder owned or written as none should be | `HERE lays no part of QUEST: its bulk folder there is no folder of the account and group it expects; mend it on HERE and send again` |
| A third stream | `HERE serves 2 bulk streams at once and all are taken; dial again in a minute` |
| A second stream from one machine | `HERE already takes a bulk stream from FROM; send again once that one ends` |
| A chunk elsewhere than the staged end, or of no size a chunk may be | `HERE holds FILE staged to byte N and takes a chunk of 4194304 bytes at most that starts there; send from there` |
| A part that hashes whole to another sum | `HERE dropped what it staged of FILE: whole on its disk it hashes to another sum than its done file names; send it again from its start` |
| A write its system refused | `HERE couldn't write FILE (WHY); mend its disk and send again, which goes on from what is staged` |
