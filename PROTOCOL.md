# Protocol

What mycelium keeps, what crosses between machines, and how a client
speaks to a node. Each seam below is a trait in the code, with one
implementation today and room for the next.

## Words

- **Machine:** one computer, whether Joel's, one on his network or one in
  a cloud. Every machine runs the same node.
- **Node:** mycelium's program, one per machine and realm.
- **Realm:** a set of machines that link, such as work or personal.
  Nothing crosses between realms, not even presence, but the text a
  flow lets through one way (Realm Flows, below).
- **Link:** two machines' nodes joined, carrying what each holds to the
  other.
- **Session, peer, group, address:** as the harness mesh means them. A
  session is a session wherever it runs; one on another machine is a
  session whose machine is elsewhere.
- **Fold:** a provider's asker cut to lowercase letters and digits, at
  most 16, as a made machine's name holds it. A fold is held for one
  asker until its VM end, so no two askers share one.
- **VM end:** the second a made machine's run ends, which its provider
  keeps and tells the machine, so it can declare when it leaves.
- **Logged image:** the image a provider boots, named by the id its image
  maker logged, so a machine is never made of another of the same name.
- **Openings:** a provider's record of each run on a made machine, and
  each one refused, with its time, place and asker.

## What Is Kept

Every record has one of these shapes, and its shape says how it crosses
between machines:

| Shape | Records | How it crosses |
| --- | --- | --- |
| Written once by id | messages | each machine holds the union of all |
| One writer | a session's presence, what a machine is | only its own machine writes it; others hold copies |
| Shared files | a shared quest's record | each machine holds the same, settled as below |
| This machine's own | read markers, the queue, what is said to `#machine`, held sessions | never |

Since nothing has two writers, no machine waits on another to agree, and
a machine asleep only means its records arrive when it wakes.

A message to the mesh's machine-wide group (`#machine`, or its older names
`#all` and `#global`) stays on its machine, and so does an answer to one:
a hold before skiff reboots means nothing to the Mac's sessions.

A machine has one mesh, so it belongs to one realm, recorded in
`~/.local/state/mycelium/realm` the first time a node or one of the
machine's own commands runs there. A link from another machine settles
none, since its key pins a realm of the dialler's choosing: it joins only
the realm already recorded. Where none is, an empty record included, it
waits for this machine's node to record one, for what is left of the
twenty seconds it gives that node to say where it keeps its folders, since
a room's link can come in before its node has started and a link refused
before its hello is dialled again up to ten minutes apart, and is refused
if none is by then. A link that waited, and was given no name, waits out
the rest of the twenty for the name its node records. A node records it
before its realm, so such a link finds it at its first look where its
node settled the realm. Where one of the machine's own commands did,
no node may have recorded a name yet: the link looks again, and goes
by the system's name if none is recorded by then, as a link that never
waited does. Another realm is refused at once, so nothing
of one realm reaches another but the text a flow lets across (see Realm
Flows).

## The Store

`store::Store` is where a node keeps messages and presence on its machine.
Today that is the harness mesh's own folders (`store::folders`), so pi
sessions go on reading and writing them unchanged while the node carries
them between machines:

- `messages/<id>.json`, one per message, the mesh's own shape.
- `presence/<session>.json`, one per session.

Every file is written whole, through a dot-file renamed into place, as the
mesh writes its own.

The mesh's folder may be shared with another account, as a worker
machine's is with the account its sessions run as, which can then put a
link anywhere inside it. So only the folder itself is reached by its
path, through any link its machine made, and only where no other
account can put something in its place: each folder a name on the way
is looked up in, links followed, may be written by no group nor anyone,
unless it is sticky and that name is the account's or the system's,
and the folder holding it is the account's or the system's; else the
mesh isn't read. Every folder and file inside is
opened from the one holding it, never through a link nor waiting on a
pipe, and only a plain file of at most 8 MiB is read. A link in place of
a message, a presence, a holding or a folder is read as nothing there,
and a write takes the link's place by rename rather than writing what it
names.

Inside such a folder a file's name and words say nothing of who put it
there: the other account can lay a file in `presence/`, write over one
of the node's own, or take it out of the way and put it back later. So
where another account may write in `presence/` or in the mesh's root,
whoever writes a presence as the node's account, the node or the end
of a link that came in, writes it in `presence/` as before, a plain
file of one name there, as every build reads one, and as a copy under
the same name in a folder of that account's alone, `presence-own/`
beside the claims. What that account reads back of a session is its
copy, whatever stands in `presence/` under the name since: a file laid
over it, another of its own given that name, or nothing. The copy goes
as the presence is let go, and the file in `presence/` with it where
that is the account's still; another's is left where it lies. Both
files are staged before either is put in place, so a write that fails
for want of room in either folder replaces nothing. The copy is put in
place first, so whoever is told of the change in `presence/` reads the
copy that goes with it; where the file in `presence/` can't then be
put in place, the write is told as failed and the copy is put back
as it stood, with its time, or let go where none stood: no copy says
what the account was told it didn't write, and the words before it
are read still.

A file no copy is kept of is read, vouched for and let go only where
it is a plain file of one name, the node's account's own, and says
what a presence does: its `session` is the one its name is of, and it
says no list of `leases`, which a holding says and no presence does,
since one put with such a list is written without it. A presence's own
`leases`, an object, is kept and read as before. One of the account's
own that reads as nothing at all, as a file cut short does, is left
out of the reading as in any folder. Any other file, one of the
account's own that was given a second name or written on past what a
file here holds among them, is read as none
from the first, whatever else it is, leaves nothing out of the
reading, and the log says so once, whichever file it is. That
allowance is for an end from before this rule, which keeps no copy,
and it stands until no machine runs one. While it stands an account
that may write in `presence/` can still write such a file in place
where its mode lets it, and can put back under its own name a file
the node's account wrote and has since let go: each then reads as that
account's word. That is open, and closes as the allowance goes. It
could move in a message the node's account wrote in `messages/` for a
far end that said a `session` at its top, too; a message is written
without that word now, whoever said it, so only one written before
this rule can be moved in so, for the week it is kept. Such an
account can also put a folder under a session's name, which no write
takes the place of: no new word of that session is then written here,
as before this rule, and the copy of its last one is read until one
is. An end from before
this rule also reads and writes `presence/` alone. A presence it puts
over a session this account keeps a copy of isn't read here, and is
written over at this account's next word of the session, or goes with
the copy as this account lets the session go, being a file of the
account's own. On a worker machine taken while its image runs an older
build, the end of each link that came in is such an end, run as the
node's account, and the stub it writes for a session that lived here
and was carried away is such a presence. A session an older end
lets go keeps its copy, which is read here until this account lets the
session go too, as a link does at its next start for what its far end
no longer says. So a machine that runs an older build again empties
`presence-own/` first, leaving the folder.

Whether a folder is closed is judged each time it is opened, since an
account that may write in the mesh's root can put another folder in
its place at any time: `presence/` is read as it stands only where it
and the root are both the node's account's alone to write in, and the
log says each time it is newly found otherwise. Found the account's alone
again, it is read as it stands, a file another account left there
before with the rest, and the copies kept of it are let go, so none
stands again later for a session let go since. Where the account's own
folder can't be had, as where it or the claims that hold it are
another account's to write in, `presence/` is read as nothing and
written by nobody until it can, and the refusal names that folder. So
a folder closed this way carries no session that writes its own file
there and nothing else, as a pi host's parked presence is written on a
worker machine: it reads as none, so it holds no place against a
presence put for its session, which a park read as it stands does,
and that presence is written over its file. A
machine of one account keeps both folders writable by that account
alone: closed there, a file its own sessions write over a copy isn't
read.

`leases/` is closed the same way where another account may write in
it or in the mesh's root, its copies kept in `leases-own/` beside
the claims and let go once it is found the account's alone again:
a holding is written as a presence is there, its copy put in place
first and then the plain file of one name in `leases/` as before,
and is let go as a presence is. Where the node's account keeps a
copy of a name the copy alone is read, whatever stands in `leases/`
under the name since, so a holding another account wrote over, gave
another name or took away reads as it was written until that
account's next word of the session. A file no copy is kept of is a
holding only where
it is the node's account's own, a plain file of one name, and says
what a holding does: its `session` is the one its name is of, its
`leases` are a list, and it says nothing more but the `machine`
it was carried from. One of the node's account's that says anything
else is none from the first. Another account's is never read for
what it says; but it may be a session's own, written by a harness
that doesn't say its leases to the node, and reading that session as
holding none would have its lane told idle. So for ten minutes from
a store's opening each such file reads as the session its name says
holding one heavy lease, its subject `background command not known`
and its `until` the end of those ten minutes: that session is told
idle by no node, no orphan's end passes it and no easing carries it,
and nothing of it crosses a link. Past ten minutes it reads as none,
so a file laid there keeps no session at work for good. Ten minutes
is how long a harness lets a run's lease stand unrenewed, and one
that says its leases says its whole list on each connection it opens,
trying again five seconds after one closes and sixty after one is
refused. Each file read as no holding is named once in the log by
each store, the first sixty-four of them, and refuses the node
nothing: what the node keeps under the name is written over it,
and a session's word that it holds nothing takes it away, written
over first where it is another account's. A folder laid under a
session's name is no file: no write takes its place, as in
`presence/`, so that session's holding is not written while it
stands, and what is read of it is its copy as last written, or none.

What that leaves open stands until the allowance for an end from
before this rule goes. An account that may write in `leases/` can
move there, under its session's name, a presence from before this rule
that says only its `session` and `leases`, and can put back under its
own name a holding the node's account wrote and has since let go:
each reads as the node's word where no other account may write it in
place. One it may write in place, as a worker machine's files from
before were, is no holding of the node's account's past the first
opening told of below. An end from before this rule reads
and writes `leases/` alone, so a holding it writes over or lets go
under a name this account keeps a copy of reads here as the copy until
this account's next word of the session. So does the copy of a
session that ended while its node was down: it is read until this
account next lets that session's holding go, and taking its file out
of `leases/` no longer does. A session whose harness only
writes its own file reads as holding none on such a machine from ten
minutes after its node starts; and a hand's holding, which the hand's
own process lays, is none there until its session says the hand's
leases within its own list, so a hand's change leases cross no link
from such a machine until then. Where the account's own folder can't
be had, every session reads as holding none and no holding is written,
until it can; the log says so once, as one of the sixty-four lines it
says of that folder.

`messages/` is closed the same way, by `messages-own/` beside the
claims. Whoever puts a message as the node's account writes it in
`messages/` as before and as a copy there, as a presence is written, and
reads it back from the copy alone, whatever stands in `messages/` under
its name since or whichever day's folder its file was moved to: a file
laid over it, or taken away, changes nothing that account reads or
lists. A copy goes when its message is a week old by the node's clock:
at the node's own tidy and, at most hourly, as a message is listed, put
or taken, so an end that tidies nothing lets its copies go too. One kept
under a name no tidy reads a stamp from, as a far end may name a
message, goes a week after it was written. A write left staged among the
copies goes an hour after it was: where a file system renames nothing
without replacing, a copy is kept by a second name, and a writer that
died between the two leaves a copy of two names, which reads as none,
and what it vouched for as not judged yet, until the staged name goes.
None goes while no message stamped within the week is kept or, in a
folder of the account's alone, stands there, since nothing then says the
clock is right; one name stamped far ahead says so for any clock, as it
does for the tidy. So for its week a message the account put is on disk
twice, once in the node's account's own state beside the claims, which
must have room for a week of messages; each listing reads the names in
both folders; and what is owed hourly is done on the thread that listed,
put or took. Whether `messages/` is closed is judged at each opening, as
for `presence/`, and the log says so when it is first found closed.
Found the account's alone again it is read as it stands, a file another
account left there before with the rest, but for a message a copy is
kept of still: that one is read from its copy, and is put as said
already, until the copy goes by its week. So nothing laid over a message
while others might write there is read as it the moment they may not,
and one process's finding at one opening lets go of nothing. A message
whose file was taken away meanwhile is read by its copy and not listed.
A machine that runs an older build again empties `messages-own/` first,
as it does `presence-own/`: that build lets no copy go, and a later one
would list each as a message held. It removes `presence.first-closed`,
`leases.first-closed` and `messages.first-closed` beside the claims with
them, which say the first opening below was done, with
`messages.first-judged`, which says what other accounts laid was taken
as it stood, and
`ends.keep-copies`, which says the stricter rule below stands: left,
what the older build writes for its group to write reads as another
account's once a later build runs. Nothing checks that these were done.
A later build run after them opens each folder as for a first time, so
it takes what stands then whoever laid it, a file it had refused before
and left lying among them: what isn't wanted is cleared from `messages/`
first.

In a closed folder the file every end reads, a message's, a presence's
or a holding's, is opened for its account alone to write in place and for
any to read: no mask the node runs under gives another account leave to
write it, and a mask may take the others' leave to read it, as it may of
any file the node writes. An end from before wrote each for its group to
write. A file of the account's own that its group or any other account
may write in place says nothing of who wrote its words, since an account
that may write in the folder could have given it any, and a name to go
with them by a rename. So such a file with no copy is none of the
account's own, a message, a presence or a holding: a message or a
presence is judged as another account's is, and a holding reads as none.

That stricter rule, and the first opening below, stand only on a machine
where the answering end of a link, of a build that keeps copies, has
answered. Such an end writes `ends.keep-copies` beside the claims before
it first serves, holding when it did, having first taken what stands in
each closed folder as below. Ends answer several at once, each in a
process of its own, so an end does both with `ends.keep-copies.lock`
beside the claims locked, one end after another, and one that waited
finds the mark laid. The lock is the account's alone to open, since an
account that may open a file may hold its lock: it is made so, made so
again where it stands looser, and opened without waiting and never
through a link. An end waits for it no longer than is left of the twenty
seconds it gives its node to settle the realm, which fit within what its
dialler waits on a hello, and two seconds at most; past that it lays no
mark and serves as it is, and holds the stricter rule from the opening
that first sees another end's mark. The end that holds the lock takes
whether or not a taking is marked: no mark stands, so an end before it
took and laid none, or stopped part-way, and what the account wrote
meanwhile was read as its own all along. It writes that taking's marker
over and never takes it away. A folder that is the account's alone holds
nothing to take and gets no marker, and one an end before left of it is
taken away, which the log says, `messages.first-judged` laid first where
that marker alone said other accounts' files were judged: given to
others later, its first closed opening takes what stands then, as on a
machine no end marked. A folder in whose place stands what the end can't
open as one, a link or something else that is no folder, a folder it may
not open, or nothing, is marked as taken with nothing taken, the marker
holding why, and the log says so: what stands there after is judged as
any file laid is, what other accounts laid in `messages/` before theirs
were judged too, so an account that may put a link or a folder of its
own in a folder's place holds no mark off. A folder that can't be opened
for any other cause, as where the account's own copies can't be had, may
be opened yet: the end marks nothing of it and lays no mark, and the
next end tries again. The end lays the mark only where each closed
folder is marked so. A file a taking couldn't read or keep, or a folder
it couldn't list, is counted in the taking's line and judged from the
mark on as any file laid is. Where a taking couldn't be marked, a marker
couldn't be taken away, or what other accounts laid in `messages/` isn't
marked as taken, the end lays none, the log says why, and the stricter
close stays off until an end can. The mark is never taken away but by a
machine that runs an older build again. Each of the account's processes
looks for the mark as it opens a closed folder, until it sees it, and
holds the stricter rule from that opening on, with no start. Until the
mark stands, a file of the account's own that its group or any other
account may write in place is read as its own where it bears its kind's
mark, as before this rule, only what other accounts laid in `messages/`
is taken as it stood, as below, and the log says at most hourly that the
stricter close is off; it says once, in each process that held it off,
when the rule comes on. The cause is an end from before: on a worker
machine made before its image let the answering end follow what the node
took, that end is the image's own build at every dial, whatever the node
took. It runs as the node's account and writes each message and presence
a far machine sends for its group to write, with no copy, and nothing in
the folder tells such a file from one another account wrote in place:
taken as another's, every line from a sender held elsewhere would be
left unread there, and every presence would read as none. All else of
this rule holds on such a machine: another account's file is judged as
below, a copy is kept of each file the account writes, and its files are
opened for it alone to write. So there an account that may write in the
folder can still write a file of the node's account's in place where its
mode lets it, as before this rule: that is open, and closes on each
machine as an end of a build that keeps copies first answers it. A
machine no link ever comes in to lays no mark, and stays so. The mark
says only that an end of such a build has answered here: on a machine
whose links are answered by builds of both kinds, as where one far
machine's key names another program, what the end from before writes
after the mark is left unread until an end that keeps copies is sent it,
which from that far machine may be never. That is open too.

An end from before can answer after the mark stands, as where a machine
falls back to its image's build for a while. What it writes for a sender
held elsewhere is then left unread, as above, and is mended by the link
and not the file. A listing judges each message whose file is the
account's own that others may write in place, with no copy kept, as a
reading of it would, by one look at each file with no copy: one taken is
listed by the copy kept of it then, and one left unread is left out, so
a far end that holds the message sends it again, through the next end
that keeps copies. That put writes it over the file with a copy, so the
node is told of a file it reads; it wakes no session, since the end from
before woke the message's sessions as it wrote it, and where this
machine heard a message is no part of its words, so the line sent again
by another far machine wakes none either. A presence such an
end writes reads as none until an end that keeps copies writes that
session's next.

What a folder held before the account first opened it closed at its
strictest, on a build that holds this, is taken once, as it stood. Until
then every file there was read as it stood, whoever laid it. So of
`messages/` a copy is kept of each file that bears a message's mark and
stands at the top or in its own day's folder, stamped no more than a
minute past the node's clock, whatever its mode: each is read from then
on as it stood at that opening, whatever is written to its file since,
by its name or through what an account held open. The account's own are
taken at this opening, at the top and in each day; another account's at
an opening of their own, as below, and only where each holds no more
than the 256 KiB a laid file may. A presence is written again in place,
so no copy of it would stay true: each file in `presence/` that is the
account's own, reads as a record, bears a presence's mark under its name
and may be written by its group or by others is made the account's alone
to write, and each holding in `leases/` the same. A file that stood then
under another name, in a folder that is no day's, in a day that is not
its own or stamped further ahead is left as it is, and is judged as any
file laid is once it stands as a message, a presence or a holding: so
nothing kept aside then can be given words later and brought in as the
account's. Nothing a room held then goes unread. The log says how many
it took and how many it couldn't, which are judged as any file laid is.
`presence.first-closed`, `leases.first-closed` and
`messages.first-closed` beside the claims keep it from being done again,
so a file found for its group to write at any later opening is left as
it is. Each is written before anything is taken, saying when the opening
began, and again once all is taken, saying it is done. It is laid only
where none stands, so of two processes that open at once one alone
takes. Where it can't be written first, nothing is taken, the log says
so, and the next of the account's processes to open the folder tries
again: it takes what stands then, a file laid or refused meanwhile among
it. One that says it began over ten minutes ago and never that it was
done was cut short, as by a node stopped part-way. The next start says
so in its log, once, and takes nothing, since a file found then may have
been laid since: each file the opening hadn't reached is judged as any
file laid is, and a message refused so is sent again or lost. A marker
that can't be read is taken as one that stands. The opening runs before
anything else of the node's is read or written in that folder, what it
reads or writes in the other closed folders waits on it too, and the log
says when it begins. What another account wrote into a file before that
opening is read as the node's account's word, as it was until then: that
closes with the opening. So for their week the messages a room held then
are on disk twice, as those the account puts are.

What other accounts laid in `messages/` is taken apart from the
account's own, at the account's first opening of it on a build that
holds this, mark or no mark, the once: a copy is kept of each of theirs
that stands as above, by the same bounds, said and marked the same way
under `messages.first-judged` beside the claims. On a machine whose
answering end is of a build from before, no opening at the strictest
comes, and without this a line a session let go since laid for itself
would be left unread there for good. The opening at the strictest takes
the account's own alone, whenever it comes: what another account laid
since the first was judged as it came, and a file refused then is not
taken after all. Theirs goes first of the two, so where
`messages.first-closed` stands and `messages.first-judged` doesn't,
theirs were judged since and none of theirs is taken. Where
`messages.first-judged` can't be laid, the log says so and neither is
done by that process: both wait for an opening that can mark them,
which takes what stands then, a file refused meanwhile among it. That
is open while the claims can't be written.

Past that opening these stay open:

- an account that had a presence or a holding open for writing at that
  opening writes it still through what it holds open, for as long as it
  holds it;
- an end from before that runs on past it, as a command of the node's
  account left running may, or that answers a dial after the mark
  stands, writes files for its group to write, which read as another
  account's from then on: a message so written is judged as it is
  listed, left out where it is left unread and written over when it is
  sent again, as above, and a presence
  reads as none until a later end writes it;
- a folder found the account's alone and closed again later is not
  opened as for a first time, so what its sessions wrote there meanwhile
  for their group to write reads as another account's;
- on a machine of one account whose folders are closed only because its
  group may write in them, a file one of its own sessions writes for
  that group reads as another account's;
- whether another account may write in a day's folder is not asked: what
  was found of `messages/` and the root stands for each;
- leave given by an access list, as a Mac may keep beside a file's mode,
  is not read;
- nothing bounds how many copies an account's lines add up to but the
  size of each and the week it is kept, nor how many files the first
  opening keeps a copy of;
- a first opening is not done again for a folder the older build wrote
  into meanwhile unless its marker was removed, and one done again takes
  what the later build had refused.

A file in `messages/` that no copy is kept of is judged once, by
whichever of the account's processes reads it first, and a copy is kept
of what is taken, so it reads from then on as it did that once. Where a
file of the account's own stands at the top or in its day's folder, that
is the one judged, whatever another account laid under its id in the
other. One of the account's own, which no other account may write in
place, is taken where it bears a message's mark: its `id` is the one its
name is of, and it says no `session`, which a presence and a holding say
and no message does, since one put with that word is written without it,
in every store. That allowance is for a message an end from before this
rule wrote, and it stands until no machine runs one; while it stands an
account that may write in `messages/` can still put one back under its
own name, before it is first read. One stamped over a week ago is taken
each time it is asked for, its copy let go within the hour. Another
account's file is taken only where all of these hold:

- it bears that mark;
- its `from` is the sender its id names, however either is cased;
- its id is stamped as a tidy reads a stamp, in thirteen digits or more,
  no more than a minute past the node's clock, the drift a worker's node
  allows a message said through its socket, and no more than a week
  before it, since a copy goes by its message's stamp;
- it holds no more than 256 KiB, since a copy of it is kept in the
  node's account's own state;
- it says no more than the home end of a link lets a worker's session say,
  nor than a worker's socket takes: nothing of a shape the mesh does not
  know, as an `intent` that is none of its words or a `to` that is no
  list of words; no `from` that reads as a receptor's name; no hold,
  pivot or end of a hold; nothing to the whole machine or answering what
  was; no group beyond a worker; no more than 64 targets, nor one longer
  than 128 bytes; no `supersedes` of another sender's message; an `omni`
  only within a worker's bounds; and none of `worker`, `heardFrom`,
  `fromRealm` and `forRealm`, which only a node writes. A message it
  answers is read only where the account vouches for it, by its copy or
  by a file of its own that bears the mark, so judging one file never
  judges another; where that one can't be read this once, the file is
  left for the next ask;
- a session held here answers to that sender, by its id or an address
  its presence lists, however cased: a presence the account keeps a copy
  of in a closed `presence/`, that names no machine. Where `presence/`
  is the account's alone nothing vouches, since a file there may be a
  session's own writing;
- no session held elsewhere answers to that sender too, by a presence
  copy that names a machine, as the home end of a link takes such a
  name;
- it says an `invite` only to the quest its session's presence names, as
  a worker's socket lets a session invite.

So a harness's line for its own session is read, and it speaks as no
session held elsewhere and as nobody. It can speak as any session held
on its own machine, since every seat of a room is one account: that is
open, and closes when no harness lays a message of its own. Its `pid`,
`at`, `hosted` and `proposes`, and any field the mesh does not name, are
read as the file says them, where a worker's socket writes a message
again with its own: that is open the same way.
A copy of a presence vouches until the node lets it go, so a session
that has ended is spoken as until the node judges it ended. A harness
reads `messages/` itself, so what the node refuses is kept only from
those that watch its socket and from its links; the home end of a
link judges a worker's message again.

Any other file is left where it lies, unread and not listed again: one
that reads as no record, is no plain file of one name, holds more than a
file here may or is one the account may not open, among them. The log
names the first file refused for each cause, and after that says at most
hourly how many that cause refused since and the latest of them, as the
next is refused or as a message is next listed, put or taken: so a file
refused today is named today without a line a file, and a burst within
the hour is told though nothing like it is refused again. A file in a
day's folder that is not its own day's is read as none and never listed.
A refusal is kept while the process runs and no copy is kept of the
message. It is not looked at again should a session answering to its
sender come later, so a line read before its session's presence is said,
or after the node let that session go, is lost to the socket's watchers
and the links. It is forgotten once the node's own word is put under its
name, which is written over the file, or another of the account's
processes keeps a copy. The node keeps the last 16,384 it judged; one
judged before them is judged again when next asked for, and listed until
it is, and the log says when the first is forgotten: from then on each
full reading judges again as many as stand past the bound, until they
are cleared from the folder or go by their week. A file that couldn't be
read or judged this once is left for the next ask: where the presences
can't be listed, or the copy of one, or of a message the file answers,
can't be read. So is one no copy could be kept of, which is never taken
with none: a read of a file with no copy needs room to write one. The
log says each at most hourly while it lasts, and those watching the
store are told of each file left so again, at once and then at most once
a minute while it is left, as any folder of the mesh's is next opened,
so the node asks again where a harness would not. Where two of the
account's processes take one file at once, the first copy kept stands
and both read it. A process that starts again judges afresh each file
with no copy, so one refused for want of a session is taken then if one
is held by then.

Opened first on a machine that ran an end from before this rule, a copy
is kept of each message that stands in `messages/`, as above: the week's
messages, once. A file a process refused is no longer among the messages
a link it runs says it has, so a far end that holds that message sends
it again; a process that never judged the file says it still, but for a
file of the account's own that others may write in place, which under
the mark above a listing judges first and leaves out where it is left
unread. Put in the very words its file holds, it is kept as that file's
copy and is not new, so nobody is told of it a second time, a session by
a wake or a watcher of the socket by a telling, until each lists again:
what a room held before its folder was closed, sent again after, wakes
no session. Such a file under the mark is written over besides, so the
node is told of a file it reads, and still wakes none: the end from
before that wrote it woke its sessions then. A `session` at the top of
the file is none of its words there, since no put says one: an end from
before wrote a far end's as it came, and such a file, passed over at the
first opening and refused after, is kept so when its message is sent
again. Put in any other words it is new, and written over the file. So
an account that may write there and knows a message's id and words
before it comes can lay it first, and have it come as not new: that is
open, and does no more than taking the file away after would. Nothing
else standing in `messages/` decides a put. A day's folder that can't be
opened, a file or a link under a day's name, a link under the message's
own, or a file there that can't be read for what it is, each reads as
nothing there, since any account that may write in the folder can lay
one and a put that failed for it would keep no message of that day. So a
message an end from before wrote into a day's folder that can't be
opened now is put again, and wakes its session twice. A folder laid
under a message's own name still fails that message's put, by an account
that knew its id first. The tidy still moves and lets go of the files in
`messages/` by name and age, whoever wrote them, and reads one there
only to know a hold that stands.

A copy is placed before its file, so a node stopped between the two
leaves a message the account reads and lists and no harness reading the
folder sees, as a file another account took away does. Nothing puts
such a file back yet: that is open.

The mesh moves a message out of the top of `messages/` once it is six
hours old, into `messages/<YYYY-MM-DD>/`, the UTC day its id says it
was sent on, and lets it go a week after it was sent, with its day's
folder once that is empty. A hold that stands stays at the top, with
every message that answers or replaces it, until a message that ends
it is six hours old too: one answering or replacing it that says
`endsHold` or is from its holder, at the top or among its holder's
later files in the day folders, judged by its sender and never by the
process that wrote it. The harness's own sweep does this where its
sessions may write the folder. A node that serves a worker socket does
it too, as it starts and each hour after by its own clock, since it
writes most of what a worker machine's folder holds: both may run,
each moves or lets go of what the other hasn't, and neither needs the
other. The node touches only a file named as a message whose id says
when it was sent, and a day's folder once it is empty; it follows no
link, and leaves a file that reads as no message at the top until its
week is over. An id says when only where it is of the mesh's whole
shape, `<millis>-<from>-<pid>-<tail>`, its stamp of thirteen digits
or more and no zero before them: a name that merely opens with a
number, as one for a date, a count or a time in seconds does, is no
message's and is left. The shape is read one way wherever the node
reads it, as it keeps a worker's message and as it tidies: digits
alone for the stamp, with no zero before them, and for the process,
whose number is one a machine gives, a sender that is all between
the two and isn't empty, so may hold `-`, `@` or `_`, and letters or
digits after. No harness or node mints a signed stamp or process,
or a zero before a stamp, so a worker's message whose id holds one
is refused. A file at the top whose name opens with such a
stamp yet is of another shape is never moved or let go, and the log
says how many there are and the first by name, once and again where
either changes. A hold a week old goes with the rest, ended or not.

The node's week is counted by its own clock. Where the newest message
the folder holds was itself sent over a week before that clock, the
node moves nothing and lets nothing go, and its log says so, with
the newest's stamp and how many messages the top holds, as it first
finds it and again each day it stays so: either no message was sent
for a week or the clock is ahead, and it can't tell which, though a
count that grows from day to day is the clock's. The newest is of
those at the top, or where that one is as old or none is there, of
the latest day's folder that holds any. A day's folder the node
can't list on the way leaves the newest unknown, so nothing goes
and the log says that refusal in its place, as often, and that
nothing is tidied.
The bound holds only until a message stamped by that clock is kept:
a clock that stays ahead while sessions go on sending reads as a
week gone by, and what was kept before it goes. What a tidy is
refused the reading, moving or letting go of it leaves, and the log
says how many and the first with its reason, once while the same
stands and again where it changes; a file gone since the tidy listed
it is no refusal.

With the messages go what was left beside them. A read marker,
`.read-<ADDRESS>`, holds the id of the last message its session read,
whole and with nothing after it, a node's own among them, and goes
once that message is a week old, so older than any message kept;
one that holds no id of that shape is left, and a node says so
once, sixteen more of them each tidy up to 256. A write
staged and never renamed into place goes once it was last touched a
week ago: a plain file in `messages/.writing/`, or one at the top of
`messages/` whose name ends `.tmp`, as older code and a node stage
theirs. A folder is never taken, nor anything through a link, nor
anything else in the folder however old.

A message a link carries in wakes each session parked on this machine
that it gives a turn, as its sender would on its own machine: a pivot
reaching it, a question or hold to its own address, a question to a
named group it is in, or an answer to a message it sent, never one it
sent itself. The parked sessions are those whose markers in
`~/.local/state/pi/agentic-harness.pi/park-workflow/parked/` were
written this boot, beside the steer inboxes; each is woken by writing
`{"session", "messageId", "at"}` whole as the file its marker names as
`wake`, as the harness does. Only a marker this account wrote, in a
folder no other account may write, is read, and a wake is written only
in such a folder, so a marker another account wrote can't name a file
of this one's to be written over.

A worker machine's sessions run as an account of their own, so a
message a worker's link carries in wakes less: only a question or hold
to a session's own address, or an answer to a message it sent, never a
pivot nor a question to a group, so one session there can't start a
turn in every session of a group here. A worker's link wakes at most 6
sessions a minute; the rest read theirs at their next start, and the
node's journal says how many were left and from which machine.
Only the launcher such a machine declares for a fence drops a start to
that account, so a fenced start it declares no launcher for is refused
in one line before anything begins, never started as the node's own
account under pi's fence alone.

A session's own machine judges whether it lives, from its process, and is
told the moment it ends: on Linux the node holds each session's process
by a pidfd, which wakes it as the process exits, so nothing is judged on a
timer; a Mac judges every session again each few seconds until it has a
way of its own. A process that has exited but not been reaped has ended.
A process that holds a `Present` connection to its node (see The Socket)
is told ended the moment that connection closes, on either system, since
the kernel closes it however the process ends; without one, or between
one closing and the next, it is judged by its process as before.
The node reads presence once for each change to it, and every link shares
that one reading rather than reading the folder again for itself.
The presence of a session elsewhere is kept with its process taken out, which
the mesh takes as there, and with `machine` naming where it runs. It never
goes over a session of this machine's or of a third machine's.

The node judges its sessions apart from what asks of it, one judgement at
a time, so it answers while a contended disk holds a judgement back. An
ask can be answered from the judgement before one still in flight: a
client that writes a presence and asks at once may not see it yet, and
one that must waits until a watch sends it.

One link at a time carries a machine's sessions into a store: it claims
that machine first, by a lock in `~/.local/state/mycelium/claims/`. A
second link to the same machine asks the first to let it go, by writing
in that machine's `.newer` file there the time, or a millisecond past
the last written where that is as late, so no two asks share one, and
asks nothing where that file is there but can't be read. The first,
looking each second, ends at an ask later than the last it read before
it claimed, not by its clock, so an ask in the claim's own millisecond
counts too; the second is refused only when it isn't let go within ten
seconds. Where the first couldn't read the file as it took the claim,
the first time it reads after stands for it, so a failed read never
ends a link no newer one asked for. A newer link from a machine means
the older one's other end is gone, though it may not have heard so, as
when that machine's node restarted while its end of the link waited on
a write. Two of one node's own ways in to one machine, as its
provider and a line of its links file, are no newer and older link
but one machine named twice, and each would take the other's link
over for as long as both were named. So a node dials a way only while
no other of its ways carries the machine that way reaches, once a
link over it has said which machine that is: the second gives way,
said in the node's log as it starts to and as it is dialled again. A
way whose link stood carries its machine on through its next dial,
so which way carries a machine doesn't change at each drop; one
whose dial fails, or brings no link to stand, as where its hello is
turned away, lets the machine go, and the
way that gave way is dialled at once, so a way that no longer works
keeps no machine from one that does for longer than one dial of its
own. A way whose machine no link has yet said is dialled to learn
it, and may take a link over once before it gives way. A way that
never keeps its machine's name, as the node's own `--ssh`, is
dialled as ever, so such a way and any other to one machine still
take each other's link over. Two rooms beside each other, each told
of the other, are a third case: each dials the other, and each dial
would take the other's link over, about once a minute for as long as
both stood. So of two such rooms the one whose name sorts first
dials, and the other, before each dial, looks whether that room's
claim here is held: by that room's own dial, served here, or by a way
of this node's that never keeps its machine's name. While it is held
it doesn't dial; it looks again each second and dials once the claim
is free, said in its log as it starts to rest and as it dials again.
Such a pair holds one link, dialled by its lesser name. What a room
asks of the other is let by what proves the other's name at the end
that hears it: the key the link came in by, at the end serving it,
and the dial of a line of its SSH file, at the end that dialled. A take
goes by neither end alone: it crosses the pair's one link from either
end, the dialled end handed it by its node on the `Carry` connection, so
between such a pair each room asks the other; a room takes a sibling's
build only where the take says the sibling's node proved it and passes
it on (The Socket). A room beside is a machine this node was given and
didn't make,
no worker of it by its way in, that said it declares itself a worker
as this machine does, where the record of which machine made this
one names another than it and wasn't kept on the first word of an end
that said it made this machine: a maker always dials its room, and
nothing rests a room's dial of its maker. That is read once before
each dial, not at each look. A way whose machine no link has yet said
rests on nothing, as none has when its node starts, so its first
dial after each start may take the other room's link over once, as
that room's takes this one's when it comes again after a drop: the
room that rested dials within a second of the claim going free, and
the other dials again two seconds after its drop or later, so a drop
of a pair's link may cost one more link made and taken over. A claim
that can't be looked at rests nothing. The
link
lets go of what it carried when the session ends. When the link drops,
it keeps what it carried but marks each `unreachableSince` the drop, in
milliseconds since the epoch, since a dropped link says nothing of
whether those sessions still run; what a link killed outright left is
marked by the node as it starts and stops, since that machine was last
linked. Each mark also says, as `unreachableSeen`, when this run of the
node first saw that machine gone: the drop of a link the node keeps, or
the node's start, never before the drop. A link another machine dialled
runs apart from the node and may drop while it is stopped, so it marks
only `unreachableSince`. As the node stops, under each machine's claim,
it adds the time from then to the stop to the mark's
`unreachableSeenFor`, how long earlier runs saw it gone, and drops
`unreachableSeen`, so its next start sees the machine gone afresh with
what came before kept, and the time it was down unseen; a machine
another link claims is left to that link, and one whose claim fails is
passed over while the rest are still marked. A node killed rather than
stopped keeps its `unreachableSeen`, so its time down counts as seen. A
mark with no `unreachableSeen`, left by a stop, a dialled link or an
older node, gains one as the node starts, and one a dialled link left
while the node ran is seen, as it stops, from the drop or from when that
run began, whichever is later; a node killed before its stop loses that
run's sight of a dialled drop. Such a mark, or one the start couldn't
see afresh, is timed meanwhile from its drop, so its lanes may go, then
count again from the next start for what is left of the hour. A start
that can't claim a machine says so and runs on. The next link to that
machine settles
them: the far end's `Have`
names its living sessions, those are carried again and unmarked, and the
rest are let go. While a link stands it touches each file it carried
once a minute, and a mark keeps the file's time, so a copy whose time
has stopped moving is one no link still vouches for. A machine whose
record is gone, taken away by something other than the node as for a
room long deleted, may never link again to settle them, so each minute
the node lets go, under its claim, each of its sessions out of reach
over a day, kept among those gone; a machine a link claims is left, and
any link puts its record back as it comes up.

A presence is carried only between the two machines it links, so every
pair of machines that should see each other's sessions links directly;
messages, being a union, reach every machine linked by any path, but a
link holds back one whose every peer is known to live elsewhere, as A
Link says, so such a message crosses only the links to where they live.

## A Link

`link::run` runs one end of a link over any byte stream. Both ends run the
same code, each line a JSON value.

A link's first line is at most 64 KiB, its ending apart, since a hello
is read before any membership has admitted the end that sent it. An end
sent a longer one, ended or not, ends the link, and the link's failure
says the most and how the line began, unless the other end also closed
before it took this end's hello, which is said as that is. A link ended
by its first line never stood, as one whose hello is refused. A hello
can so never grow past 64 KiB: an end built since ends the link at a
longer one before it reads what version it says.

That most bounds only what an end that never ends its first line has
this one keep. A membership checks only what an end says of itself, and
each end says its realm first, so an end that reaches a link can say a
hello that is admitted and then send a line that never ends. Nor does
the reading wait on admission: lines after the first are read as they
come, until an end turned away has its reading dropped.

No line after the first has a most length yet. One frame an end
sends as it should has no largest: a `Holds`, which a look cuts at
4 MiB of keys and states, but which is longer where one file's state
is, where it answers with the deletions an end took, and where a
worker's settled versions are joined into it. A `Have` names no more
than 48 MiB of message ids and 8 MiB of its machine's living
sessions, so its line is under 57 MiB. A `Replies` says no more than
4 MiB of a talk at a look, the rest at the looks after. A `File`
sent whole, to an
end built before files crossed in pieces, carries no more than 32 MiB
of the file, so its line is under 45 MiB but for the file's state,
which is as long as the machines its version names. A most over every
line would end the links that carry those, so each is to be bounded
where it is made, and only then is every line held to a most, an end
failing its own write of a longer one.

The lines are:

1. `{"Hello": {"machine", "realm", "version", "facts", "starts",
   "steers", "releases", "updates", "runs", "carries", "shows",
   "ends", "ends_starts", "ends_orphans", "lends", "reopens",
   "parks", "plain_runs", "hands", "patches", "takes", "hyphae",
   "senses", "ways", "many"}}`,
   first, from each end. Each end's
   membership admits the other or refuses it, and nothing else crosses
   until it has. `facts` says the end hears and says what a machine is; an end
   older than it says nothing of machines and is sent nothing. `starts`
   says it carries starts, and `steers` steers; an end older than either
   is asked none of it. `releases` says the end's way to the other
   end's machine can release that machine, as a provider's program can;
   only such an end is told the machine has handed over. It is a word
   of the sayer's own dial, so it stands only from the end that
   dialled the link: said by an end this machine's node dialled, which
   has no way in here by that link, it is taken as unsaid by all that
   reads the hello, and the log says so. `updates` says
   it carries update asks, `runs` runs and `carries` carry asks; an end
   older than any of them is asked none of it. `shows` says it tells of
   the carries its node ordered and keeps those the other end tells of;
   an end older than it is told none. `ends` says it carries an end of a
   session held there; an end older than it is asked none.
   `ends_starts` says it takes an end asked for a start's starter, as
   below; an end older than it is asked none, since it would read
   that asker as no frame it knows and close the link.
   `ends_orphans` says it takes an end passed, once a start's starter
   has ended, to that starter's orchestrator, as below; an end older
   than it is asked none, for the same reason. `lends`
   says it carries lends, as below; an end older than it is asked none.
   `reopens` says its node judges a reopening relayed to it
   (`"Start"`); an end older than it is asked none. `parks` says it
   keeps a session parked on the other machine as parked, its process
   gone and its address there to send to, which wakes it; only such an
   end is told of one, since an end older than it would take it as
   running. `plain_runs` says its node runs the person's run sent to it
   as an agent's (`asked_by`) through a shell that reads no profile of
   its home; an end older than it would drop `asked_by` and run it
   through the login shell, so none is asked of it. `hands` says it
   hands a lend it is handed to its node, as below; an end older than
   it is handed none. `patches` says it takes a presence as what moved
   of it (`Patch`, below); an end older than it would skip one and keep
   the presence it had, so it is sent each whole. `takes` says it is
   asked to take a signed build (`Take`, below); an end older than it
   is asked none. `hyphae` says it answers a quest asked of its node
   (`Hypha`, below), or refuses it saying why; an end older than it
   would skip the frame, as one it can't read, and its asker would
   wait on an answer that never comes, so it is never sent one.
   `senses` says it answers what a room asks to be told of an outside
   source its machine reads (`Senses`, below), or refuses it saying
   why; an end older than it would skip the frame, so it is never
   sent one. `ways`
   says it says the ways its machine holds to the other end's and
   keeps those it is said (`Ways`, below); an end older than it would
   skip the frame, so it is sent none. `many` says that, a worker, it
   tells another worker up to 256 of its machine's sessions and keeps
   as many of that one's (Presence, below); an end older than it keeps
   64, so it is told no more.
   `machine` is the name the end's machine goes by, one name for every
   command there: the node's `--machine`, else the system's name up to
   its first dot, which the node records in its folder's `machine` file
   as it starts, before it records its realm: the realm is what lets a
   link in, so a link that finds the realm its node settled finds the
   name, a name that can't be recorded leaves no realm, and a node of
   another realm than its machine's is refused before it records one.
   The order holds no more than that: a realm one of the machine's
   own commands settled has only the name a node left there before,
   if one did, a realm that can't be recorded leaves the name
   standing, and where the realm stood before, a link dialled before the node
   records its name goes by the one the last node left. Any other
   command takes its own `--machine`, else that
   record, else the system's name, so a link the other end starts with
   no `--machine` goes by the node's name. A name that isn't a mesh name
   (letters, digits, `-`, `_` and `@`), as a guest's `(none)` isn't, is
   refused, saying to pass `--machine`.
2. `{"Have": {"messages": [ids], "living": [sessions]}}`: the messages
   the end holds within the link's reach, all of them up to a most
   said below, and its machine's living
   sessions, with, to an end saying `parks`, those parked this boot: a
   park whose presence names an earlier boot has no holder left to wake
   it, and one naming no boot is taken as this one's. A hosted session
   its pi host woke this boot is living too while its presence names no
   owner and says neither `parked` nor `ended`, as a host writes it
   until its pi's first publish; its top-level `boot` bounds it as an
   owner's does a park, and one naming no boot stands only if its `at`
   is since this boot began. No other machine's word is kept for it
   meanwhile, nor does a worker take its names. An end older
   than `living` names none, and every session of its machine out of
   reach is let go, to come again as it sends each.
   The reach goes back to ten minutes before the end last heard the
   other, as long as an end notes a line a far end holds, and never
   past the mesh's week, so a link never hands back what the other
   end has let go. So a line an end kept minutes late, by another
   machine, while no link stood is sent over the next link or named
   in the other end's `Have`; one so kept that is stamped more than
   ten minutes before the other end was last heard crosses no link,
   unless the last link held it back. An end of a build that reaches back one
   minute is sent again, as each link opens, what it holds of the
   nine before, and keeps each once. A link whose other
   end fell silent
   stands for minutes before it ends, so what was sent into it is
   offered again. A link that drops again before the other end is heard
   a minute after this end sent what it lacked leaves the reach where
   that link began, as does one that fails as it opens, or a node
   stopped or killed in that minute, so a quick second drop loses
   nothing either. A
   first link reaches back to nothing, since a
   session takes every message that arrives as new, and a week of talk
   from before the machines were linked was never its to hear. The
   link after it reaches from where the first was last heard, so up
   to ten minutes of what was said before the machines were first
   linked crosses then.
   A `Have` names at most 48 MiB of message ids, over a million as
   the mesh writes them: the newest that fit, by the time each id
   says it was sent, an id counted at the most it could take written
   escaped, and one stamped more than ten minutes ahead of the end's
   clock taken as the oldest. The rest go unnamed, and the end's log
   says how many, and how many it took as the oldest for their
   stamps. Below the most nothing changes.

   Past it the cost is this. An end sends each message in its reach
   that the other's `Have` didn't name and that the other can use,
   whole, in the order its store gives them, before it takes the
   other's next frame. So each end sends the other what it holds that
   the other left unnamed, though the other holds it, and each is
   kept no second time. Both send at once, so each holds what the
   other sent in memory until it has written its own. That comes
   again at each opening until the reach moves on, which it does once
   a catch-up has crossed and the link has stood a minute past it; a
   link that drops sooner sends them again. An id stamped far ahead
   is in the reach for as long as its message is held, so past the
   most that message is sent again at every opening. And a `Have` at
   the most has to cross inside the three minutes any line has, some
   270 KiB a second, or 320 where its living sessions are at their
   most too, so a slower link to a machine that holds as much doesn't
   open, as it didn't before there was a most.

   A `Have` names as living at most 8 MiB of its machine's sessions'
   ids, counted as the messages' are: those of the shortest ids that
   fit, each as long as it is counted, and of ids as long the first,
   so an id too long leaves out only itself. The end's log says how
   many it left, the first of them, from which every one as long that
   follows by id and every one longer was left, and the longest, each
   cut short. That is over 200,000 sessions as the mesh names them,
   so it is a ceiling over the line that no machine is meant to
   reach. One left unnamed is, to the other end, one that ended: what
   an earlier link kept of it there is let go with its leases, which
   a session there may then take, and kept among the gone, or has its
   end held 20 seconds where that end is a worker's home node. A
   presence of it has it kept anew, and the presences of those left
   unnamed are the first an end sends of those it tells the other of,
   in the order they would have been named; the other end takes them
   once its own catch-up to the `Have` is written, so each is ended
   there that long at the least. A worker's home node holds back a
   message for a session it counts as gone, as it counts one left
   unnamed until its presence comes: one over an hour old, held back
   across a minute's keep that falls in that wait, is set aside and
   not sent. A worker's end telling another worker few of its
   sessions sends a presence only of those, and says the rest ended;
   one yet to hear what the other end is tells it few too, and those
   left unnamed keep their place until it tells of them.
3. `{"Message": {"id", "body", "path"}}`: a message the other end
   lacks, first for each the Have didn't list, then each new one as
   it lands, and each minute any since the link began that it hasn't
   yet sent or heard, which a watch that missed a write would
   otherwise leave behind for good. Only a worker's end says `path`,
   and only of a word of its own machine's session that it sends an
   end that is no worker to it, whole or judged: the machines it links
   itself, sixteen at most, that a session answering an address the
   word is sent to lives on, as its store knows then, the far end's
   own aside. It names none for a word sent to more than sixteen, and
   writes no `path` where it names none. An end that hears a worker
   notes each machine named as a far end the line was sent to, which
   its node reads (below), and only for a line that frame is the first
   to bring it, which it keeps as said on that worker. A `path` of
   more than sixteen names, or holding one that is no machine's name
   or longer than 64 bytes, or that is no list of names at all, is
   passed over whole and the line kept all the same; the worker's own
   name and the hearing machine's count for nothing. Its log says each
   minute, and as the link ends, whose word it took, of how many lines
   and for which machines, and of how many it passed a `path` over.
   The word is of where the worker sends the line, never that it was
   read there, and a worker that names a path falsely costs its own
   sender the telling and nobody else. A line that waited for its
   sender's presence, or that this machine held already when the
   worker said it, is kept without its `path`. An older end writes
   none and passes one over. A machine that declares itself a worker,
   or whose node has yet to say what it declares, marks each message
   it hears over a link as it keeps it, with the machine it heard
   it from (`heardFrom`), as a machine that hears a worker keeps
   that one's word as a worker's (`worker`). The mark is the
   keeping machine's own word alone: set by the link's own name for
   the other end, struck from whatever arrives over a link saying
   one, and taken off whatever goes over a link. A session can't
   say it through its node, whose worker socket and `send` write a
   message again with only the fields the mesh reads. A file
   written straight into the messages folder is read as written,
   so one saying it keeps only its own word from crossing. An end
   of a worker passes no message so marked, nor one kept as a
   worker's word, to the end that made its machine or to one that
   declares itself a worker too: each is its own machine's to send,
   or that machine's home's. A room that linked its home and its
   siblings said back to each every word it had heard, 161,907
   times in a day by its home's log, each refused there as one a
   worker can't write over. It passes each on to an end it reached
   as a worker, which may link no other, and to one that didn't
   make it and declares no worker. While its node has yet to say
   what its machine declares, or the other end has, a message
   heard so waits, held back as one the other end can't use is and
   judged again each minute. As both have said, each is judged as
   any other message is, or let go where it is never this end's to
   send. One sent over an hour before is set aside until then,
   read no more each minute, so an end that never says costs an
   hour of reads a word and no more. A machine that has said it
   declares no worker marks none, as an end with no node behind
   it marks none, and each passes on all it holds, marked or not;
   so does a node that tells of other machines' sessions. Three
   costs stand. A word a worker kept before this
   rule carries no mark, so it is still passed on until it is past
   the reach. A word of a machine a worker reached as a worker
   stops at that worker for its home and its siblings, which hold
   no session of that machine's to take it by. And a word a worker
   heard from a lasting machine that didn't make it stops there
   too, so it reaches that worker's home and siblings only over a
   link of that machine's own with each. A message goes only
   where the other end can use
   it: where a peer it is sent to (`@` and an address) or a member of a
   group it is sent to (`#` and a group, a quest's reaching the quests
   under it) lives, as the presences that end sent say; where it
   answers (`re`) a message from a peer there; or where its addressing
   can't be judged, as when it names no target or a target that is
   neither. One for a peer no presence this end holds names goes over
   every link but a worker's, since that end may pass it on; a worker
   passes no message on, so there it is held back until a session of
   the worker's own says it is reached by that address, as one its
   presence is judged by, the first 64 it lists that are spelled as
   an address, or as its own id, or as the address it always has
   wherever it lists that one: the last eight characters of its id,
   dashes aside. What the session said counts,
   whatever this end kept of that presence: one kept without a name
   another session holds, held back to be judged, or not taken, is
   heard by its address on its machine all the same. A session the
   worker's Have says still lives counts as saying what its presence
   kept here from before says, so what was sent to it while the
   worker was out of reach goes as the link catches up. A message held
   back so goes only if the session says so within the hour after it
   was sent, as below; until this rule it went to every worker at
   once, of use to none. One for a group no presence names goes over
   every link. A presence of a machine no link has
   reached for ten minutes names none, so a message for its peers goes
   as one for a peer no presence names does; one out of reach for less
   counts where it was, since every machine reads so just after a node
   starts, while its links come back. A group is
   judged only over a link to a worker, which passes no message on;
   over any other link a message for a group goes, since presences
   cross one link and that end may pass it to members this end never
   heard of. A group is matched as the mesh spells it, however a
   presence or a message spells it: each `.` read as a `/`, then in
   lower case as Unicode lower-cases it, which is not case folding.
   That is one rule for every word a presence lists as a group or a
   message is sent to as one, a group to the mesh or not. A peer's
   own group spelled as a group (`#peer/` and its address), or one
   under it, is the one exception: a worker's session may list
   none, so none is ever named there, and a message for one is
   judged over a worker's link as one for that peer's address is.
   It goes where a session of the worker's is that peer, or says it
   is reached by that address while no presence names it, and until
   this rule it went to every worker at once, known nowhere as a
   group. `#peer` alone, every peer's, is judged as any group.
   One more goes whoever it is sent to: a word a session of this
   machine's own said, where this machine declares itself a worker,
   goes to each machine a person works at that it links, as that
   machine's node last said of itself over the link (`attended`, in
   its `Machine`), and to none it sends to as a worker: one it
   reached as a worker by its way in, or one that declares itself
   a worker or has yet to say its machine, whatever else it says
   of itself. What an end declares and whether a person works at
   it are that end's own words, trusted as far as the key that
   let its link in, as its word that it is no worker already is.
   Rooms that link each other say a word
   for a session of the room beside over their own link, and every
   other end was kept from it as one it can't use, so a question
   one room's session put to another's lay at no machine a person
   reads. The word still reaches its peer by the rooms' own link,
   with that machine in reach or not; this copy waits for a link
   to it as any message does, and goes at the first after while
   the reach holds. The other end's `Machine` comes after its
   `Have`, so what an opening held back of this machine's own is
   judged again by its file as that word first comes, with what
   the last link kept as held back and what a keep set aside past
   the hour, and again where this machine says later that it is a
   worker. Each judging reads every file held back, and the other
   end chooses how often its word moves, so only the first on a
   link comes with the word: a later one waits for this machine's
   next keep, a minute apart at most. The log says each judging,
   with how many held back it reads, and as an end so judged stops
   being sent each line, with which of the three holds no longer;
   a word that comes back between keeps is said at the keep, each
   line going whole from the word on.
   What the last link kept reaches back an hour, so the first link
   of a build with this rule carries the last hour's and none
   older. The machine a person works at
   keeps it as any word of that worker's and sends it on where it
   can be used, to the room its peer lives on among them where
   that room's `Have` didn't name it, since it can't know the
   rooms' own link carried it: that room keeps the one copy it
   has, whichever came first, and says nothing of the other. A
   word this machine keeps marked as heard over a link is never
   sent so, being its sender's; one it kept unmarked, as a machine
   that declares no worker keeps what another such says, is sent
   as its own once it declares one, while the reach holds. An end
   that says no person works at it, or has yet to say, or runs a
   build too old to, is sent as before, and a lasting machine
   sends as before. The
   rest are
   held back, and judged again each minute and
   when a presence there arrives that is a session's first or moves
   its `addresses` or `groups`; one is judged again at once when a
   message from there answers it, since an answer proves that end saw
   it, not that the peer it names is there. A link keeps of each held
   back what it judges it by, so judging it again reads no file: as
   much as 4 MiB of that a link. One held past that, or sent to more
   than 64 or naming over 4 KiB, is judged again by its file, each
   minute and when a message from there answers it, never as a
   presence arrives; and a held reply whose answered message this
   machine lacks has it looked for once a minute. Two workers that
   link each
   other send as to a worker too, whatever the way in: where an end's
   machine declares itself a worker and the other end declared the
   same, or has yet to say its machine, and didn't make it (the count
   of sessions told, below, holds between the same two), a group is
   judged by its members there and one for a peer no presence names
   waits for a session there to say that address. Until this rule a
   room that linked its siblings sent each of them every such line it
   held. An end told few sessions names the rest by no presence, so a
   line for one of those, or for a group only they hear, is held from
   it as well, and reaches it through a machine told every session,
   as the one that made both is. What was held from an end so, and
   what a minute set aside of it past the hour, is judged again at
   once when it says a machine that declares itself no worker, or one
   that declares nothing, which is sent as any other machine is until
   it declares. A Have gets every
   message
   within reach it didn't list that the other end can use, judged the
   same way. What is held
   back is kept for the next link to that machine, written each minute
   and as the link ends, and judged again there, as its Have is
   answered and each minute after, though it was sent before that
   link's reach, while the mark stays at the last word heard. So one
   held back for a peer whose machine then stays out of reach goes,
   over a link not a worker's, within a minute of the ten, if it was
   sent within the hour. One
   sent over an hour ago is held, judged
   and kept no more, since a worker's link holds back nearly every
   message. One let go stays kept, within the week, until a later
   link's Have lists it, since a link dropping as it was sent may not
   have delivered it. An older end sent every message.

   A sender is told when its line reached nobody. A node looks at
   each line it keeps as a change, not one read as it starts, a
   minute after keeping it, where every target is a peer's address
   or a peer's own group (`#peer/ADDR`, counted as `@ADDR`), the
   sender is no node and the line was stamped within five minutes
   of the node's clock, before or after.
   Where no link of this node sent it on, no far end is known to
   hold it, and no session standing here, living or parked,
   answers to an address it
   names, the node says a `finding` from `mycelium@<machine>` to the
   sender alone, its `re` the line's id, naming each address and
   which it is: no presence anywhere in the realm names it; the
   session known by it here has ended; its session's machine isn't
   in reach; or its session's machine is in reach and no link has
   sent it there. A line is judged by who stands at the minute, and
   on one machine nothing marks it as read. So a node's look, each
   five seconds, notes of every line it watches which addresses a
   session standing here answers to. Where one stood at any look
   and none does at the minute, the finding says the session
   has ended since and may have read the line, and that no session
   is left to answer it, never that it reached nobody. Where the
   node can say neither, it tells nobody: of a line whose first
   look read the presences short or came over ten seconds late,
   for an address a session known here no longer stands for; and
   of a line for an address one stood for here, or may have, that
   a session on a machine in reach now answers to. The line
   stays kept, and a link still sends it on if a session where it
   leads comes to answer within the hour. A sender is told at most
   once a minute by each node, in one finding, and of every line:
   its lines judged at one look are told together, the finding's
   `re` the first of them, and those judged within the minute after
   are held and told together once it is up, whether or not the
   sender says more. A held line is judged again as it is told, so
   one a session came to answer meanwhile is told of to nobody. A
   finding names eight lines, each with its own reasons, and counts
   the rest, of which it says only that they wait as the first does.
   A line that ends at two nodes is told of by each. A node
   watches 1,024 lines at once and paces 256 senders;
   a line past either is told of to nobody, and the node's log says
   how many were. A node that can no longer say what
   the far ends had, having noted more than it keeps, tells nobody
   for fifteen minutes. A line that stays on its machine is never
   told of, nor one a node says itself.

   A node judges only by the links it runs itself. On a machine
   another dialled, its end of that link runs apart from its node,
   which can't read what the link sent. So a node tells nobody of a
   line for a session on a machine in reach by a link it doesn't run,
   nor, where such a machine is in reach, of a line for an address no
   session here ever went by, which a link sends on. Nor does it
   tell of a line whose worker named a machine as its path (`path`
   in its `Message`): the link notes each as a far end the line was
   sent to, whether this node ever saw the session there or not.
   A far end a line was sent to stands for the whole of it: a line
   for two addresses, one down a path its worker named and one
   known nowhere, went on, and is told of for neither. Nor is one
   told of that the node keeps as said on a worker machine for a
   session
   on a machine that worker last said it links itself (`links` in
   its `Machine`), in reach of this node or out of it for less than
   ten minutes as the line was sent: the worker's own link with that
   machine, which this node doesn't run, sends it on where the
   session still is. The log counts those passed over so at each
   look. The worker's word is of the machine, so a session this node
   last saw longer ago is told of as out of reach, carried or not,
   and one that began there since is told of as known nowhere,
   where the worker named no path for the line, as one too old to
   name one. A
   worker that says it links none, as one too old to say, is judged
   as any machine's line is, and so is a line due after the worker
   said it links that machine no longer. Every dialled
   machine tells nothing of a line bound past its own store that
   its end of the link said nothing of (below), each room among
   them; the node that dialled it, whose end of the link is its
   own, tells of one that ends there.

   A link that drops leaves its far machine's sessions reading out
   of reach, so the presences alone don't say a link apart from the
   node ever stood. Such a link writes the time to `.apart`, beside
   the claims, as it begins, each minute while its node takes no
   word of it (below) and as it leaves, and a
   node tells nobody of a line bound past its store that was sent
   since two minutes before that mark. Nor does it tell of a line
   that is due while the presences read short, or of one the far end
   of a link to its session's machine holds, in reach or not. A
   message a worker's link withholds counts as held at that far
   end: the machine that said it, or that machine's home, sends it
   there over a link this node doesn't run. Where it was heard from
   a lasting machine that didn't make the worker, that far end may
   have no other way to it, and its sender is told nothing all the
   same. Not so one the worker keeps as the word of a machine its
   node has reached as a worker since it began, heard from no
   other: it is taken to stop there and counts as held at no far
   end, so its sender is told, though no link sends such a one on
   as the telling says one may. Whether it stops there the node
   sees only by what that machine says it links: where it says it
   links the far end itself, as one given a sibling's line does,
   the word went and its sender is told nothing, as above; where it
   is too old to say, its sender is told all the same. The mark of
   a worker stays until the node starts again, however that machine
   links after. The sender
   of one that waits past the minute on what an end declares is
   told too, though it may yet go.

   The end of a link that runs apart from its node says to it how
   each line fared there, on the node's socket and apart from the
   link's other work: `{"Fared": {"machine", "lines": [[id,
   fare]], "made"}}`, where `machine` is the link's far end, `fare`
   is `"sent"`, `"there"` for a line the far end holds already, or
   `"held"` for one the end held back, as one nobody there answers
   to, and `made` is when the end made the word, by the wall clock
   in milliseconds. It says a word as it begins and each minute,
   naming no line
   where none moved, and one with what is new as soon as the last
   is answered, 512 lines a word; a line it still holds back is
   named again every 30 seconds at most, and one whose id says it
   was sent over ten minutes ago is left out, as a catch-up's are.
   The link never waits on its node: one word is out at a time, its
   answer is waited on five seconds, and what moves meanwhile goes
   in the next, of 4,096 lines at most, the oldest dropped. A word
   the node doesn't take is lost, but for what it said was sent or
   there, which the next says again, and the next goes ten seconds
   on. The node answers `"Noted"` only to a process that may speak
   as a link's end at all, as one that relays a start must, which
   no session's or fenced one is, and that holds its claim on
   `machine` as it asks, open and locked whole, where the kernel
   names the claim's own file in the lock it says is held: both as
   the kernel says of the process at the socket's other end, and
   nothing in the word does. Any other is refused, and the node's
   log says so once an hour at most. It notes a line sent or there
   as a link of its own would, and takes the link as its own for a
   line that end said it held back within two minutes, while the
   process that said so holds the claim still and started when it
   had: so the sender of a line the end held back is told as above,
   by what else the node knows. An end that sends a line it said it
   held back, or hears its far end holds it, writes `.apart` before
   that frame goes and until its node takes a word that says so,
   and the node counts no word of a line held back from before the
   time `.apart` holds: so the word that it was sent, come late,
   has no sender told that no link sent it. The node counts a
   line held back from the word's `made`, the clock `.apart` is
   written by, or from when it took the word where that is sooner
   or the word says none, as an end from before this does: so a
   word that the line was held back, still on its way as the line
   goes, counts as from before that time though it is taken after
   it. A node from before this counts each word from when it took
   it, whatever the end says, and a wall clock that steps back
   between a word and its mark leaves the word counting until the
   one that the line was sent is taken: under either, that
   ordering is open still. The end writes `.apart` so for three
   minutes too where a bound made it drop such a word. Nothing is
   read from what an end
   didn't say: a line it named in no word is told of to nobody
   while that end said anything since two minutes before the line
   was sent, as under `.apart`, and a word that comes once a line
   was judged changes nothing told. While its node takes its word
   the end writes `.apart` no more, and puts back the time it found
   there where no other link wrote since; it writes it again at
   once when a word isn't taken, as by a node from before this,
   which answers `not a request`, and always as it leaves, since
   its last word may not be heard. Its standard error says once
   each way its node took no word, and once that it takes them
   again. The node keeps the words of 64 such ends, of 4,096 lines
   each, and takes 1,024 lines of a word; an end past those is
   refused, and a line past them is judged as one no word named.
4. `{"Presence": {"session", "body", "leases", "held", "started_by"}}`:
   a living session of the sending end's machine, or one parked as the
   Have counts it. It goes again at once when its leases, its `held`
   id or its starter change, or the `addresses`, `groups`, `stops` or
   `wake` messages reach and wake it by, or the `fence` or `quest` far
   authorisation reads, or the first change a far end reads since its
   leases changed, since they may have gone with the body said before
   them; when what else a far end reads of its body changes, at most
   once every 10 seconds; and when only what none
   reads changes (its `at`, its `owner`, and of its `usage` all but
   what the launcher's lists show), at most once every 60 seconds, so
   a far `at` lags by about a minute at most. To a worker, which acts
   on none of them, such a change goes at most once every 10 minutes,
   so there a far `at` lags by about ten minutes at most. A change held
   back goes as its body then reads, once its time comes, and before
   the session is said to have ended; one a far end reads goes on its
   own pace though a refresh is held. An older end sent a presence
   again whenever any of it changed. `held` is the id a
   holder there keeps it by, which the other end writes into the carried
   presence as `heldAs`. `started_by` is the cell that machine's node's
   book of starts says asked for that hold, which the other end writes
   into the presence as `startedByAs`, only where it is an address, the
   presence names a `held` id, and the sending end is no worker, whose
   node is whoever runs on the machine lent. Either field a presence
   says of itself is dropped first, by the sender and again by the
   other end, so neither is ever the session's own word. The end asks
   its node with `{"StartedBy": [held]}` apart from the link's other
   work, sending each presence with the starters known
   so far and again once one more is named; a hold named none is asked
   about again after 30 seconds, with the next presence or the next
   minute's keep, and a node that can't say is told of once on the
   end's standard error, and told again once it answers. A link opened
   afresh knows no starter until its node first answers, so the other
   end says none for that long: about 5 seconds, or for a node that
   can't answer, until it can. An end older than `started_by` says none.
   `leases` are the mesh's `change` leases it and its hands hold on a
   repository's files, named as `core.nix:flake.nix`, so a session in
   another clone there is told it overlaps; one named by an absolute
   path names the sender's disk and stays, as does its `checkout`. The
   other end keeps them as one holding of the session's, marked with
   `machine`, never over a holding of its own machine's, and lets it go
   with the presence. An end older than `leases` sends none. A session
   carried from one machine to the other keeps its id, and its first
   machine keeps its file after it ends there: that file, ended, gives
   way to the presence from where it runs now, and its holding with it,
   while one whose process still lives there never does.
   To a worker, a body goes only as far as the worker reads it, so
   that what a machine says of its sessions doesn't grow as sessions
   times workers. No worker runs the person's launcher, so none is sent
   `trees`, `usage`, `hosted`, `landings`, `shares`, `questInfo`,
   `repo`, `paused` or `strip`, and a change of those alone sends
   none of them: a worker reads `hosted` only of its own sessions,
   and none reads the lines another machine's session pins above
   its window. Beyond
   that, a session goes so only where one of the worker's own
   sessions shares its quest (the same `quest`, or a
   `#quest/` group at or under one of the other's, each group read
   by the rule a message's group is matched by, in 3 above) or names
   one of its addresses or its id as its `orchestratedBy` or
   `stewardedBy`.
   Every other goes as a stub of who it is, keeping only `session`,
   `machine`, `addresses`, `groups`, `stops`, `worksOn`, `subjects`,
   `driven`, `wake`, `state`, `busy`, `since`, `at`, `title`,
   `quest`, `owns`, `wants`, `orchestratedBy`, `stewardedBy`,
   `orchestrates`, `joined`, `cwd` and `signsSince`: what mesh and
   need routing, pivots, hubs from use, the node's hubs, carries,
   wakes and a start bringing it back read, and who it
   is. A session a worker's session comes to want goes whole at its
   next pace. Both cuts are the
   sender's alone, so a worker of any build takes them, and they save
   bandwidth rather than keep anything from a worker, which says its
   own sessions' groups. One thing is kept from it: neither form
   says the session's `fence` to a machine linked as a worker, by
   its way in, since a worker is lent, nothing on one decides by
   another machine's fence, and which sessions here run unfenced
   says where a word of its own would land hardest. A fence that
   moves alone so sends a worker nothing; a lasting machine is told
   it as it moves.
   To an end saying `patches`, a session this link has sent goes again
   as `{"Patch": {"session", "set", "unset", "leases", "held",
   "started_by"}}`: `set` holds each field at the top of its body that
   is new or changed since the body last sent, as it now reads, and
   `unset` names each field gone. `leases`, `held` and `started_by` go
   as in a `Presence`. A field that moved goes whole, so a tick goes as
   its `at` alone. The end keeps, of each session, the body last heard
   over the link, until it ends, and makes each patch whole against it
   before weighing it as the presence it stands for. A patch of a
   session it holds no body of ends the link, as a line unread does,
   since the two ends no longer agree on it. Both ends begin with no
   bodies at each link, so a session's first presence over a link
   always goes whole, and the redial sends every one whole again.
5. `{"Ended": {"session"}}`: a session of the sending end's machine has
   ended.
6. `{"Share": say}`: talk about shared quests, as below. An end that
   shares nothing sends none, so it still links with an end older than
   sharing.
7. `{"Machine": machine}`: what the sending end's machine is, measured
   as it is sent, as a node answers `"Machine"`: after the Have, before
   its sessions, and again each minute. The other end keeps it only if
   it names the sending machine, as ready while the link stands and as
   unreachable, with what it last said, once the link drops. Nothing
   an end says is heard ahead of the first `Machine` it says, though
   much goes ahead of the later ones, as below, and of the shares
   before that first one by the same list: what that declares
   decides how all it says after is weighed, and a lasting machine's
   sessions heard ahead of it were weighed as a worker's by a worker
   it never made. Nor is anything heard ahead of a later one while a
   worker refuses what the end that said it asks, having yet to hear
   what it declares, as below: a steer said with the `Machine` that
   declares its end would otherwise pass it and be refused.
   So what an end says of its sessions may be heard before the
   `Machine` it said ahead of them, but for its first, and for a
   later one while a worker refuses its asks as above: a session is
   then weighed by the `Machine` already heard, not the one it was
   said after.
   An end
   fallen behind what it hears keeps, of the `Machine` frames waiting
   before the next `Share` or `HandedOver`, only the newest, since each
   says the machine whole. It takes every other frame in the order it
   came, but that one waiting only behind `Share` and `Machine` frames
   goes ahead of them where it reads nothing a share brings. That is a
   `Message`, `Presence`, `Patch`, `Ended`, `Replies`, `Ran`, `Taken`,
   `Lent` or `Started`, which are what the sending end says of its
   sessions and its answers; a `Follow` or a `Carries`; and what it
   asks, but for a `Start`, a `Carry` and a `Run`: a `Steer`, an
   `Update`, a `Take`, an `End`, a `Hands`, a `Lend`, a `Hypha`, and
   the `Unrun` or `Unlend` that stops a run or a lend. Until 5 December 2026 every
   ask kept its place, so a steer waited behind each share said before
   it, and each is an act on the disk. Shares and `Machine` frames
   keep their order between them, since what a machine declares
   decides which shares are heard. What keeps its place behind both is
   a `Start`, since a carried start must find the shares said before
   it; a `Carry`, which hands a quest on as the end that hears it then
   holds it; a `Run`, naming a quest or none, since it is judged by
   what the shares before it leave heard of its quest and of the
   quests whose sessions hold the tree it runs in (see `Want`), and
   the end that hears pays no pace to wait for them; `HandedOver`,
   since it lets the machine go once those shares are; a `Have`; a
   second `Hello`; and a line that isn't a frame, so a link ends where
   it broke. Only the first frame that is neither a `Share` nor a
   `Machine` is ever taken ahead, so those are heard in the order they
   were said, a `Steer` after the `Start` of the session it is to, and
   one that keeps its place holds those said after it: a `Steer` said
   after a `Start` waits for the shares before that one. A `Run` alone
   is passed. Where it is that first frame and a `Share` is said
   before it, the first after it that is no `Share`, `Machine`, `Run`,
   `Unrun` or `Unlend` goes ahead of them all if it is a `Steer`, a
   `Follow`, a `Carries`, a `Hands` or what the sending end says of
   its sessions and its answers: a run begins no session a steer could
   be to, a steer is written for its session to read in its own time
   whoever asks it, a link says its `Follow`, its `Carries` and its
   `Hands` by itself, and a `Started` kept waiting is given up on. A
   `Run` with no `Share` before it is taken in its turn. Every other
   ask follows the `Run`, as the
   `Unrun` that stops it does though it is looked past, and nothing
   passes the first `Machine` an end says, nor a later one while a
   worker refuses what that end asks, as above. Between
   two ends that both say `facts`, an end that has heard nothing at all
   for three minutes by the wall clock ends the link, so one left from
   before its machine slept gives way to its dialler's new one. Any end
   whose write the other end takes none of for three minutes ends too.
8. `{"Start": {"ask", "start"}}`: start a session held on the other
   end's machine, as a `"Start"` request says it. The other end hands it
   to its own node's socket as `{"Relayed": {"from", "start",
   "proven", "made"}}`, `from` the machine that asked, with a need for
   its own machine added, and `proven` true only once its link is
   proven, or, for a start a room takes of a sibling room, once this
   node's own dial of a line of its SSH file reached it (below), left
   out otherwise. `made` is true, and left out otherwise, only where
   a key proved the link and this machine's record of the machine
   that made it (`made-by`, A Shared Quest) names `from`: what that
   machine relays, its node has judged, counted and booked, its
   person's and its agents' alike, and by this word a node may tell
   it from any other machine's relay, a room beside it's among them.
   A record that can't be read, or that names none or another, says
   it of none; where none is kept as a link opens, the first end a
   key proved to say it made this machine is kept, as for a carry
   said `proven`. A worker's node that keeps such a record reads
   `made`, whatever it says of who works there: it takes a relay
   as the person's only where it is said `made`, and starts that as
   a machine a person works on starts its link's relay, in the fence
   it declares and no other, booked as relayed from its maker and
   said in its log. It believes the word only of an asker that may
   say it: where a person works, its own process or one it judges
   the person's; where none does, one it can tell speaks for a link
   (below), its sessions running as another account, and never of a
   carry's arrival, whose look before it was judged its asker's.
   Where none works the word buys the person's starts and runs, so
   there the node believes it only on what it reads for itself: its
   own read of the record names `from`; the record bears no mark of
   having been kept on an end's first word (`said-made-by`, A Shared
   Quest); and what its machine declares was read and is a worker's.
   A record or a declaration it can't read still denies every other
   machine's relay, and grants its maker's nothing: such a relay is
   an agent's too, and the log says what the node read, once for
   each thing read while the node runs. What its
   maker relays is taken so whoever asked it there, an agent of the
   maker's as its person: that machine's node judged, counted and
   booked it, so this node holds against it neither the person's
   stop on agents here, nor its count of an agent's starts, nor its
   raising of a start to no looser a fence than its asker runs in.
   Every other relay to such a machine is an agent's, a strictly
   fenced one where its link's end was judged the person's, and is
   taken as a machine no person works on takes one (below), a
   person working there or not: counted, limited, booked and charged
   there, its declared fence kept only as there. A refusal of one
   says the link's end didn't say it came from the machine that made
   this one. A node that keeps no such record, or declares itself no
   worker, reads nothing in `made`: an end may say first that it
   made the person's own machine, and that word turns nothing its
   other machines relay there into an agent's.
   That node takes `"Relayed"` as a linked node's only from its own
   process or one it judges the person's, as a link's end is: none in
   an agent's unit, below a pi or a session's claim, or barred or
   mounted apart as a fence's. A relay from any other process is taken
   as an agent's start, so it gains an agent nothing its own start
   wouldn't: counted, limited and booked here as any agent's is, never
   read for a carry, and logged; it starts there or nowhere, never on
   a machine made for it, and waits for no room, since the asking node
   stops waiting on its answer within 90 seconds. Where no person
   works, an agent's SSH login can't be told from a link's end, so
   every relay but its own process's is taken so, and its own
   process's too where marked `proven`, as a sibling room's start is
   over a link this node dialled, whose end it holds itself. A machine made
   from a basin still takes the starts placed on it, where its strict
   fence declares `runs` (The Socket). An agent's start relayed there
   starts strict, whatever fence it declares, but for one: where the
   node's sessions run as a worker account of their own
   (`--worker-uid` naming another account than the node's), and its
   agent fence declares no forge and no secret, accepts none from
   another machine and has a launcher, a relay marked `proven` takes
   the fence it declares, never looser than the agent fence. Only one
   whose session is told keeps it: the person's pi by a path in the
   system's or the person's profile, opening a new session given only
   first words and `--model`, `--provider` or `--thinking`, each with
   its value, or reopening one by a bare `--session` and its id, which
   comes back no looser than the strictest fence it was seen to run in
   there or the node's book says a start there ran it in, and strict
   where it was never seen. A bare `pi` opening a new session is told
   too, as a sprout's own command word for word or a harness's held
   spawn opens one: `pi` alone or `sh -c pi`, after at most `env` and
   `PI_SANDBOX` set to `fence` or `strict`, `PI_FENCE_DECLARED=1`, a
   `QUEST_WORKFLOW_FIRST_TEXT` reading as a prompt past any space, and
   `QUEST_WORKFLOW_AUTOLOAD_ID` and `QUEST_WORKFLOW_FIRST_WORDS` set to
   a plain word. It reopens nothing, so no strict run of a session can
   come back looser through it; any other bare `pi` starts strict,
   since the login finds it on a path a session there may write. A
   carried session's arrival is told too, where it is word for word
   the start a carry asks, names the machine relaying it, letter for
   letter, as the one it left, and names its session in an id's
   letters: that machine's node declared the fence the session ran in
   there, and the arrival keeps it, no looser than the strictest
   fence the session was seen to run in here or the node's book says
   a start here ran it in. One only shaped as an arrival, one naming
   another machine or the same in other letters, one whose session is
   a path, and the arrival of a quest's own trees, which opens no
   session, start strict. First
   words beginning `@`, `/` or `!`, past any space, or only spaces,
   which pi may read as a file, a command or a shell line, any other
   flag, such as `-e`, `--session=`, `-c` or `--continue`, a pi by any
   other path, which an agent may have written, and any other
   program, `sh -c`, `env` or the realm's `agent`, which may run pi
   itself, start strict. A pi a session runs runs within that
   session's fence. So this judges only what a relay opens: a looser
   session there resuming a strict one's id itself, or reading a
   folder a strict one wrote, is a known limit it doesn't close.
   The node logs each it so takes, with the machine
   that relayed it, what it runs, its name, the session it holds, how
   it judged the link's end and the cell it charged, and why it kept
   no looser fence one declared. Only a link's end can mark a relay
   so: the node keeps the mark only from the asker that connected, its
   start read again once it is judged, that no pi, pi host, agent's
   unit or session's claim holds and no fence marks, by privileges it
   can't gain or mounts of its own. So a strict session pi fenced as
   the node's account, which can open its socket, can't, even forked
   away from its pi. Nor can one the account's service manager runs
   outside the node's own unit, as `systemd-run --user` starts it with
   neither mark, nor one whose group can't be read: an end below SSH's
   login session, or within the node's own unit, as the links a node
   run as a user service dials are, can;
   where sessions run as the node's account, nothing is kept. Elsewhere, a
   link's end an agent ran is taken so too, as is one whose owner the
   kernel can't tell, but one marked as the person's carry is refused,
   so the person hears the carry failed rather than finding its
   session standing as a cell nobody knows. The end passes a start's
   `"carries"` mark only once its link is proven, and clears it
   otherwise, so a carry arrives as its cell only where the leaving
   machine dialled the arriving one, whose end its key proves. A
   sibling room's arrival of a carry its maker told of keeps the
   mark over a line the arriving room dialled too (see what a
   worker is asked, below). The
   node places a relay from its own process or the person's pinned to
   its own machine, so its facts as they are then still refuse it and
   count it as load, and starts it there or nowhere, never elsewhere
   and never on a machine made for it. One it takes as the person's it
   neither counts nor books, since the asking node did. The end
   doesn't start it itself, since a process SSH started sits outside
   its person's login session.
9. `{"Started": {"ask", "reply"}}`: the other end's reply to the ask
   of that number: its node's, as its socket answered, for a start, and
   its own for a steer.
10. `{"Steer": {"ask", "address", "steer", "checked"}}`: put what the
    person says into the inbox of the session going by `address` on the
    other end's machine, as a `"Steer"` request says it. The other end
    writes it there itself, since a steer is only a file. `checked`,
    left out when false, says the sending end's node saw the person's
    own process ask; without it the other end refuses a steer that
    claims the person, saying so. A steer with an `id`
    opens a talk, which the other end follows from then on. Words with
    `"now": true` go into the session's turn under way; without it,
    they wait for that turn to end. A steer may be heard ahead of the
    shares said before it, where nothing said between them keeps its
    place (see `Machine`), and an end pacing what it shares sends one
    ahead of the files it has yet to send (see `Want`). So a steer
    naming a quest's file shared before it can wake its session
    before that file is written there.
11. `{"Follow": {"talks": [{"address", "id", "has"}]}}`: after the
    Have, the talks the sending end follows that no stage has ended and
    that were written within a day, with how many bytes of each it has,
    so the other end carries on with those whose files are on its
    machine, across a dropped link. An end no worker by its way in
    is told them as the link opens only where the word is sure to
    be wanted: it made the sending machine, or that machine is no
    worker by what it declares, or the other end has said it is
    none. A machine that declares itself a worker says none to
    another that does, which would drop them, and the names of a
    room's talks are no sibling's to hear. Where either has yet to
    say what it is the telling waits for that word, and is made at
    the next look once the other end says it is no worker. A
    machine's own end with a node behind it, linked with an end
    that didn't make it, opens waiting on its node, so where that
    machine is no worker its telling too comes at the first look
    after its node answers, not as the link opens. An end
    whose hello takes no facts never says what it is, so it is
    told only by a machine that is no worker or one it made. Two
    limits stand. An end whose node answers that it declares
    nothing is taken as no worker, so a sibling room whose
    declaration reads as nothing as the link opens is told once,
    before it says it is a worker. And each of these words is the
    other end's own of what it is, which nothing here proves.
12. `{"Replies": {"address", "id", "from", "lines"}}`: what a
    session on the sending end's machine added to a talk's file, from
    byte `from` on to the end of a whole line, looked for each second:
    at most 4 MiB of a talk at a look, the rest at the looks after. A
    line longer than that crosses in parts, each ending with a
    character, so `lines` may begin within a line and end without a
    newline, and the other end's copy may stand within a line until
    the next part comes. The other end adds only what its copy lacks,
    and only to a talk its own machine opened. A `replied` or `failed`
    stage ends the following once a look finds all the file holds
    carried, as does a day with nothing written. What a file holds
    past such a stage crosses only while the link that carried the
    stage stands: the other end asks for no more of a talk whose copy
    holds one as a link opens. One it asks for again within the
    link, for a reply that left its copy short, is carried on with
    from where it asked; where the file holds such a stage before
    there, only until a look finds all the file holds carried. The
    file is read up to there for the stage by the first look whose
    reads of it work.
13. `"HandedOver"`: the sending end's machine has handed over, sent at
    each minute's Machine to an end that `releases`, once that machine
    declares `leaves_at` before the year 3000, no work runs there, and
    some ran there since the link came or its handover has begun. A
    `leaves_at` from 3000 on says the machine is kept for good, as a
    provider says it with 9999, so it never hands over, and nobody on
    it is told it leaves. Work is a session living
    there or a program held there, such as a build; a start this end
    answered counts as some having run, however soon it ended. The
    sender first says all it holds of the quests it shares, and
    doesn't send this while it holds something of them it can't say:
    a path its look passed over because its node may not read it
    (A Shared Quest, below), which may be a file no other machine
    holds, or all its last look would have said, where that failed.
    The end told it had handed over would let the machine go with
    that. It says why in its log, naming the end not told and each
    quest by one path and how many more, once for as long as the
    same stands, and says once when nothing is held back for that
    any longer; the lines of a machine dialled through a provider's
    program are said in the dialling node's own log, as
    `link to PLACE:`, so whoever would let the machine go reads why
    it isn't. That log carries a line's first 4096 bytes, so the
    line names at most eight quests, and only those whose words fit
    in 3072 bytes together, and counts the rest. The word is sent at
    a later minute's Machine, once each path can be read or is taken
    away. No word lets such a machine go unsaid: with neither, it is
    let go as the node that made it lets any go at its `until`, and
    what it alone held goes with it. The other
    end takes its word only where what it last heard the machine
    declare is such a leaving, saying in its log the leaving it took
    the word on; otherwise it says in its log, the first time and each
    60th time after on that link, that the machine isn't let go. Frames
    cross in order, so if the
    other end then waits on no file from it, it holds all of them: its
    link ends, and its node releases the machine and dials it no more,
    but for a room made for agents with more than ten minutes left,
    which it dials again and keeps while cells run there.
    An end older than this never hands over, so it is never released.
14. `{"Update": {"ask"}}`: update the other end's machine to its
    configuration's main, as an `"Update"` request says it, answered by
    `Started`. The other end takes it only if its membership proved
    which machine asked, as a pinned link key does, and hands it to its
    own node's socket; otherwise it refuses, saying why. No time limits
    the answer, since an update takes minutes; a switch there restarts
    the link, which then ends the wait.
15. `{"Run": {"ask", "run"}}`: run a command on the other end's machine,
    as a `"Run"` request says it. The other end takes it only if its
    membership proved which machine asked, as for an update, or, for
    a run a room takes of a sibling room, once this node's own dial
    of a line of its SSH file reached that room (see what a worker
    is asked, below). It hands it to its own node's socket pinned to
    its machine, its `from` the asking machine and, where it says no
    `by`, as a strictly fenced agent's, a sibling room's so whatever
    it says; otherwise it refuses. Its `quest`, where it says one, is
    the quest of the session the asking node proved asks, handed on as
    said; the node running it takes it only for a quest it shares with
    the asking machine. Its `proven` is dropped as it is heard:
    only the end that hands a run to its node says it, and only of
    a sibling room's run it let (see what a worker is asked,
    below). Its `made` is dropped as it is heard too: the end that
    hands a run to its node says it only of one the machine kept as
    having made this one asked over a link a key proved, by the
    record and the test a start it relays is said `made` by (frame
    8). A worker's node that keeps that record reads it as it
    reads a start's: a run said `made` runs as that machine's node
    judged it, the person's as theirs and an agent's in its fence,
    where no person works too; a run any other machine asks runs
    strictly fenced where a person works, whoever it says asked,
    and not at all where none does. A run
    saying `asked_by` is asked
    only of an end saying `plain_runs`. Either end asks a run: the
    dialled end, whose link runs outside its node, asks one its node
    hands it over the `Carry` connection (The Socket). The end asked
    answers `{"Ran": {"ask", "ran"}}` a line for
    each `Ran` the run says, the last its `Exited` or `Failed`; a
    `Failed` for what its node refused names its machine first, as
    `"osprey refused the run: "` and the node's why. It sends
    at most eight pieces of output ahead of `{"Taken": {"ask"}}`, which
    the asking end sends as its asker takes each, so a run writing
    faster than its asker reads waits rather than filling the link.
    `{"Unrun": {"ask"}}` says the asker let go, and the run is stopped;
    a link that drops stops every run it carried. Where a run's
    `Failed` opens with the other machine's name and says its node
    knows no such request, as a node older than its link's end
    answers, the asking node keeps it for ten minutes, or until a
    link it keeps to that machine says another hello in the words
    its own build reads, and meanwhile answers each run asked for
    that machine itself, sending none. One answering so again once
    that wait ends is kept ten minutes more. The asking node's log
    says so as it first keeps a machine so, and not again while
    the machine answers so within ten minutes of each wait's end.
16. `{"Carry": {"ask", "quest", "to", "checked"}}`: carry `quest`'s
    sessions off the other end's machine to machine `to`, for the
    person, answered by `Started` with `Carried`. `checked` says this
    end's node saw the person's own login ask, and is left out when
    false. The other end takes it only if its membership proved which
    machine asked and `checked` is true, then runs the carry's steps
    against its own node's socket, as `mycelium carry` does; otherwise
    it refuses, saying why. No time limits the answer, since a carry
    waits minutes for its sessions to end.
17. `{"Carries": {"carries": [carry]}}`: the carries the sending end's
    node ordered or settled within the last day, newest first, after
    its Machine and again whenever they change, so the person sees each
    from every machine (see A Carry an Orchestrator Orders). Each holds
    `at`, `by`, `session`, `address`, `quest`, `from`, `to` and `why` as
    kept, `settle` once it settled, `left` saying whether its session's
    done file was written here since, and `refused` saying why once it
    wrote a refusal since. Those it asked another machine's node to
    make and kept a line of (see A Carry an Orchestrator Orders) are
    among them, each `left`, since that node answered that it carried.
    So is each it is asking another machine's node to make, from
    before the ask is sent until that node answers or the link to it
    ends, a day at most: `at` when it asked, `by` `person`, `quest`,
    `from`, `to` and
    `left` false, with no `session`, since which sessions go is that
    node's to answer. It is kept in neither of the node's carry files,
    so a node started again tells it no more, and an end that reads
    carries by their sessions passes it over.
    At
    most 200 cross at once, coming to at most 256 KiB as JSON; a sender
    with more sends its newest that fit, and an end told more refuses
    them and keeps what it held. They cross only where both hellos say
    `shows` and neither says `releases`, or says it to an end whose
    record of which machine made it names another, which takes the
    word as unsaid (see A Shared Quest), and never to or from a worker,
    since quest ids and reasons aren't work. So a lent machine's link
    and a worker's carry none either way, and a frame sent otherwise is
    refused, but one way: where both hellos say `shows`, an end whose
    hello says `releases` and whose other end's doesn't tells that end,
    whose machine it made and may reach as a worker, of the
    carries that go to that machine from another than its own
    which its node asks of that other's still, and no more of
    one once that node answered or the ask ended. It tells of
    each only when it was ordered and by whom, its quest,
    the two machines and its reason: all that an arrival there is
    held to. It tells only where those differ from what it last
    told over that link, so it says nothing while none goes there
    and tells of none once those it told have gone; it looks as
    its node's carries change and each minute besides, since a
    change may go unseen, and carries it can't read it says in
    its log and tells as nothing new. The machine told
    keeps them with a `maker` field of true where that end is the
    one it keeps as having made it, the first whose hello said so
    over a link it dialled that a pinned key proved (see A Shared
    Quest), and each is an object
    whose `to` is its own name; one that names another machine is
    refused with all told beside it, and what it kept stays. What
    it kept of an end whose hello says `releases` it lets go as
    a link to it next opens, whichever end it keeps as having
    made it, since that end tells again at once of any that
    still go there; while no link to it stands, what it was
    told stays kept, and lets an arrival within its hour. Not so
    an end its record names another against: that one's word is
    taken as unsaid, so what it tells is kept as any machine's
    beside it is, with no `maker` field, by which nothing
    arrives. It tells as the end that made a machine does all the
    same, only as what it tells changes, so what was kept of it is
    let go as its link next opens too. Each end
    sends only its own node's: one it was told it never passes on, and
    none is taken as an order. A carry told with a `maker` field,
    whatever it is set to, is refused with all told beside it, and
    what that end told before is let go: that mark is the receiving
    machine's own, for what the end that made it told, by which alone
    a sibling room's arrival starts there (see what a worker is
    asked, below).
18. `{"End": {"ask", "held", "by"}}`: end the session held on the
    other end's machine as `held` for good, answered by `Started` with
    `Ended`. `by` is who this end's node judged asks: `"Person"` for the
    person's own login, `{"Session": address}` for the session asking,
    or `{"Starter": address}` for the cell this end's book of starts
    names as having asked that start, proved to be asking, or
    `{"Orphaned": {"starter", "ender", "hypha", "tree"}}` for that
    starter's orchestrator `ender`, once the starter has ended, with the
    quest its work returns to and what the ender says of its tree
    (`handed_back`, `pushed`, `clean` or `drop`). The other end
    takes it only if its membership proved which machine asked, as for
    an update, and `by` is the person or the starter, since a session's
    orchestration is proved only where both run; otherwise it refuses,
    saying why. A room takes of a sibling room a starter's end alone,
    by the proofs its whole start goes by (see what a worker is
    asked, below). A starter's end is sent only where both hellos say
    `ends_starts`, and the other end's node ends the hold only where its
    own book took that start as relayed from this end's machine, an
    agent's or, over a link its key proved, the person's, refusing one
    asked there or relayed over a link no key proved, as its log says.
    An orphan's end is sent only where both hellos say `ends_orphans`,
    and its link hands it to its node as `EndOrphan`, which a node too
    old to bar it refuses. It is ended as a starter's, the asking node's
    word naming `starter`, since that node's book booked the start's
    asker and this one booked only the link's end; but it is refused
    while `starter` stands on this machine, while no presence here shows
    the hold, and while the session held is at work or steers wait
    unread for it, as `holds <id> end` below says.
    It ends the hold itself, as `"End"` on the socket does.
    No time limits the answer, since the session has ten seconds to
    save what it holds and what is killed past them two more to go.
19. `{"Lend": {"ask", "lend"}}`: answer a model call through the other
    end's lender, as a `"Lend"` request says it (Borrowing a Lend).
    The other end takes it only where this end is its worker, or a
    machine its node made, such as one made for the person, which its
    way in releases, each known by the link alone, and its node was
    started with `--lend`; otherwise it refuses 403, saying why. Its
    lender names the borrowing machine by the link's other end, never
    by what the lend says. A room takes it as well from a room beside
    it that a pinned key or a line of its SSH file proved, and lends
    it of what it was handed alone (A Room Lends a Room Beside It).
    It answers
    `{"Lent": {"ask", "lent"}}` a line for each `Lent`, the last its
    `"Done"` or `"Refused"`, at most four ahead of `{"Taken": {"ask"}}`,
    which the asking end sends as its asker takes each, as for a run.
    `{"Unlend": {"ask"}}` says the asker let go, and the lend is let
    go; a link that drops lets go every lend it carried, and the
    asking end hears nothing more of them, which it judges itself.
20. `{"Hands": {"lend", "key", "feeds"}}`: lend the other end's
    sessions from this, in place of all handed before (Borrowing a
    Lend), and feed it the tokens it carries (Tokens Fed Beside a
    Lend). An end
    whose node lends to the other end, its file naming a budget it
    `hands` that machine, sends it to an end saying `hands`, as the
    link comes up and every ten minutes after. The other end hands its
    node the last it was handed alone, and again each time it reaches
    its node anew: as `{"Hands": {"from", "hands"}}` from the node's
    own process, `from` the link's other end, for a link its node
    keeps, or as `{"hands"}` over the `Carry` connection, for one the
    other machine dialled. A worker's end drops one, since only its
    maker hands.
21. `{"Take": {"ask", "from", "kind", "path", "passed"?}}`: take the
    signed build at the store path `path` on the other end's machine, `kind`
    `mycelium` or `harness`, as a `"Take"` request says it, answered by
    `Started`, its reply `{"Taken": taken}`. `from` is the machine whose
    node was asked it by its own client, or which passes on a build it
    proved, which the asking end says as its own. `onward`, sent only as
    `true`, is the take's own word that its build goes onward once
    proved (The Socket): the end that hears it hands it to its node as
    it was said, and one older than the word passes over it. The other
    end takes it
    only if something proved which machine asked and `from` is that
    machine; then it hands it to its own node's socket. A pinned link
    key proves it. Between two rooms, each declaring itself a worker and
    neither the other's maker nor its worker by its way in, this node's
    own dial of a line of its SSH file proves it too, for the machine
    that line's far end first said it is: of two rooms only one dials,
    and the room that dialled is passed a build over the line it
    dialled, which proves a place and no name. A line proves less than a
    key, and the end it proves gains this much: it has the room fetch a
    path its nix's caches serve before nix is asked who signed it, one
    take at a time, which a take from the machine that made the room
    waits behind; and a build the room's own key signed, no older than
    its floor, goes on trial there, which holds off every other take
    until the trial ends. Nothing that key didn't sign runs. A sibling
    proved either
    way is taken a build of `mycelium` alone, which the node holds to
    its own key and floor whoever asked, and only where the take says
    `passed`, which a node says, as `true`, of a build its own health
    proved as it passes it on and of no other take: one a process asked
    at a room's socket says none, so the room beside it refuses it,
    `HERE takes a build of mycelium from OTHER, a room beside it, only
    where OTHER's node says it proved the build and passes it on, which
    this take doesn't say: one asked at OTHER's socket is none, and a
    node older than that word says it of none`. Its `harness` is
    refused, as no room passes one on, and a sibling nothing proved is
    refused every take and told which proof it lacked. Each take an end
    refuses a sibling is said with why in the log of the node that
    dialled their link: the refusing room's own where it dialled, and
    the asking room's where that room did, since the end a machine
    dialled says its lines to that machine's dial, which says them on in
    its own log. `passed` is
    heard of a sibling alone, and of any other end changes nothing; an
    end older than the word passes over it, and takes a keyed sibling's
    take whether or not it is said. That a sibling is a room is its own
    word, so this narrows what a room's node asks and nothing a holder
    of its key may: an end a key proved that declares itself no worker
    is taken either kind, as any lasting machine a key proves is, and a
    lasting machine takes nothing over a line it dialled. Any other
    worker is refused as before. No end hands a take on, and `from` is
    there so that one written to later, keeping the first asker's name,
    is refused: what
    proves the asker is never its word. It is sent only to an end saying
    `takes`, by either end of a link: the dialled end, whose link runs
    outside its node, sends one its node hands it on the `Carry` connection,
    where it said `takes` as it connected (The Socket), so of two rooms each
    passes a build to the other. No time limits the answer, since a fetch
    takes minutes. A machine that takes mycelium restarts its node, which
    may end the link before the answer crosses; where the other end asked
    its node and the node went before answering, it answers for it that the
    machine restarts. An end kept in the node that restarts goes with it,
    and the asker of a take whose link dropped before its answer hears that
    no answer came and not a refusal (The Socket).
22. `{"Hypha": {"ask", "quest", "document", "by"}}`: answer the quest
    `quest` the other end's node holds: its record, and its document
    `document` where one is named, as a `"Hypha"` request says it
    ([One Document of a Quest](#one-document-of-a-quest)), answered by
    `Started`, its reply `{"Hypha": {"record", "document"}}`. A quest
    is pulled when asked and never pushed. `by` is who asked the
    asking end's node, in its words, which the answering end's log
    says and nothing weighs; the answering end hands it to its node
    with the asking machine's name, for the node's own log
    ([One Document of a Quest](#one-document-of-a-quest)).
    The other end answers where this end is its worker, or a
    machine its node made which its way in releases, as for a lend.
    A machine that declares itself a worker refuses it, as it does
    whatever else is asked, of an end that didn't make it and has
    yet to say what its machine declares.
    Where both machines declare themselves workers and neither made
    the other, as two rooms that link each other, the other end
    answers this one as a machine beside it: only for a quest it
    shares still in its own right which the machine that made it
    said this end was given, or reaches without being given it
    ([A Shared Quest](#a-shared-quest), `given` and `reaches`), by
    that record on its own disk and never by this end's word. That
    covers a quest it holds still which its maker serves it no
    longer and said this end was given. An
    end named only as one that reaches the quest is answered none
    whose copy there keeps its documents home, as the machine that
    made both answers none such to an end that only reaches it. The
    record is read
    under this end's name, so the name must be more than its
    hello's: its link came in by a key pinned to it, or the
    answering machine dialled it by a line of its SSH file, which
    on a room its maker told it. Between two rooms the larger name
    dials, so the key alone left that room answering the other
    none. Such a dial proves a place and no name: the record is
    read under the name that line's far end first said, which the
    line is held to after. So a room takes each machine its SSH
    file names at its own word for its name: a room beside it that
    says another's name there is answered the quests their maker
    said that other was given and this room holds. A link neither
    proved is refused, and says so.
    The asking end holds itself to the same proof. Where its
    machine declares itself a worker, it sends this frame only over
    a link that came in by the other machine's key or that its node
    dialled by a line of its SSH file, the machine that made it
    included: that an end made this machine is that end's own word
    wherever no record names a maker, so it lets no ask through.
    Over any other link its own node is answered with nothing sent,
    `<machine> is a worker, and neither a key nor a line of
    <machine>'s SSH file proves this link is <other>'s, so no quest
    is asked of it`. Until its node has said whether it is a
    worker the refusal opens
    `<machine> has yet to say whether it is a worker, and` in place
    of its first words, and ends `yet; ask again`.
    The node knows each by its last words
    ([The Worker Socket](#the-worker-socket)), so neither is
    reworded without it. So a worker whose maker's link came in by
    no key reads no quest from that maker, and a lasting machine
    asks as it did. What an end answers is read as its machine's
    copy under the name it says, and a room asks rooms no record
    names. An end started by a build older than this holds none of
    it until it ends, which a newer build's install brings about
    within a minute or so where the end can say what it runs. And
    an end holds whether its machine is a worker as its node last
    said it, each keep at the latest: one whose machine's
    declaration couldn't be read, or wasn't yet written, as it was
    said sends as a lasting machine's until the next.
    Nothing under or above such a quest is reached through
    it, a record the answering machine can't look at, or last kept
    with a fault, is no yes, and any other quest is refused in one
    line, the same whether it is held there or not. Until the
    answering machine's own node has said what it declares, it
    refuses a machine beside it as one to `ask again`. So a room
    reads a quest it was given, and one under a quest it was
    given, from a room beside it that holds it while the machine
    that made them both can't be reached. Any other end is
    refused.
    A worker, or a machine made, is answered only for a quest it
    reaches by the answering
    machine's own marks, never by the id it asks with alone: a quest
    it was given that is shared still in its own right, and one under
    such a quest that no worker began, as the READMEs there name each
    one's parent. A quest a person stopped sharing is answered
    nothing, whatever mark stands and whatever is shared under it,
    and nor is what hangs under it; one shared for its README alone,
    as the quest above another, is none shared in its own right. The
    walk up from a quest reads no README the answering machine knows
    may be a worker's word: none of a quest this end was given, none
    of a quest any worker began, and none its quest's ledger says a
    worker wrote, so a quest under this end's that another worker
    writes is answered until that worker writes its README, and not
    after. A mark of a quest a worker began that the answering
    machine can't look at is read as a mark, so nothing is answered
    through a quest it can't say no worker began, and its log says
    which and why. Nothing above a quest is answered yet: a parent is a
    README's word, the store keeps no lasting record of whose word a
    README is, and a worker that once wrote one could name any quest
    above it. What a ledger says a worker wrote ends with the ledger,
    and a quest a worker began through another machine carries no
    mark, so such a README is read as the person's: where it names
    this end's quest above its own, its quest and what hangs under
    that are answered, and nothing more. The quests above come back
    once the store keeps that record.
    A quest that keeps its documents home
    ([One Document of a Quest](#one-document-of-a-quest)) is answered
    only where it was itself given to this end and is shared still:
    its record names its documents, and the share already sends that
    end the record. Reached only as under another, it is a quest this
    end doesn't reach, its record and a document alike, and nor is
    anything reached through it: a quest answered under it would say,
    by the parent it names, that the quest between is kept home. The
    answering end reads the mark itself, in the README its own
    machine holds and as its node reads it, before its node is
    asked, so the rule holds whatever its node was built to say, and
    a README it can't read keeps its quest's documents home. The
    mark is read as the ask is answered: a README marked after that
    read and before the node's answer, which may be 25 seconds on,
    is not caught for that one ask, whose record crosses. And the
    mark is a README's word as a parent is: where a worker's README
    is read as the person's, as above, one that worker wrote without
    the mark has its quest answered.
    Any other quest, held there or not, is refused in one line that
    names no quest, the same for one held and one not, and says to
    ask for a share of it, and the answering machine's node never
    hears of it. That bound is where the rulings stand (KP0L6A, 5
    December 2026) and not where the design ends: any quest of the
    realm is a wider reach, a rule to loosen by a ruling of its own.
    What its node refuses is answered in the node's words; a node
    that gives no answer, or none in time, is said so in words that
    tell nothing of where it is. The answering end's log says, of
    each ask it judges, which end asked for which quest, for whom and
    how it went, never a document's name or what was answered: a
    quest by its id only where that is shaped as one, `by` as one
    line of at most 64 letters, the same line once a minute, and no
    more than 30 lines a minute a link of the asks its node heard and
    10 of those refused before it, the rest counted and the count
    said with the next line of its kind, or as the link ends. An ask
    refused for who asks before it is judged, as that of an end yet
    to declare is, is answered and not said.
    An answer is one line, sent straight: it waits behind no share
    and no pace holds it. So an end answers two at a time a link,
    each from its ask until its line is written, and refuses a third
    as one to ask again rather than keep it waiting; two such lines
    may cross at the wire's speed whatever the pace says. No reply is
    written past 320 KiB, the frame's own few words over that: a
    document whose reply would be longer is answered
    `{"Kept": "Long"}` with its record, and a record past it alone
    is refused. The answering end waits 25 seconds on its node, and
    an ask the node holds past that keeps its turn until the node
    lets go.
    An end asks it for its own node, and only of an end saying
    `hyphae`: one too old to know that word is never sent the frame,
    and the node's asker is told that machine's mycelium is too old
    to answer a quest asked of it. The asking end waits 90 seconds
    for the answer, from when its node asks: the 25 the answering
    end gives its node, and twice the crossing of the two longest
    lines that end may hold to write, some 13 seconds each over a
    slow link, since it hears no ask while it writes one and so may
    write two before it hears an ask and two before that ask's
    answer has crossed. Then it tells its asker the machine didn't
    answer, and an answer that crosses later is dropped; an ask kept
    behind a start or a carry this end still sends waits on the same
    90 seconds. It takes a refusal, or an answer whose record is the
    quest asked, with a document where one was asked and only there,
    and tells its asker of any other that it is another quest or
    document than was asked, or that no quest is answered so. How
    long the answer is, the answering end bounds, and the asking end
    takes it as bounded. The ask needs no file to be there, so it
    goes ahead of the shares this end has yet to send, as a steer
    does.
23. `{"Ways": {"ways": [{"way", "at"}]}}`: the ways the sending end's
    machine holds, as its node keeps them (Discovery, below): each
    `way` the one line of a machine's way and `at` when that machine
    said it, the sender's own first. An end sends it only to one
    saying `ways`, and only where one of the two machines made the
    other, or both declare themselves workers, as two rooms that link
    each other do; one heard over any other link is let go, which the
    log says once a link. An end made the other's machine where its
    own way in releases it, and the other's made this one where it is
    the machine `made-by` keeps (A Shared Quest), the first that said
    so and no other; a machine whose node shares nothing keeps no such
    record, and takes none for its maker. Any end can say that word,
    and a machine nobody made keeps the first that does, so a maker's
    ways cross only where the machine it made declares itself a
    worker, as every machine made does: a frame heard while that
    machine's node has yet to say what it declares waits for its
    word, which the log says as the first waits, and is let go where
    it declares none. What waits is each machine's way as last said,
    the other end's own first, 256 machines' at most, the longest
    waiting of the others let go past that; one that is no way, or
    is longer than a way's file is read within, is let go as it is
    said, which the log says. Nor does it cross a
    link the other machine dialled by a key pinned to no
    machine, where the far end is whichever machine its hello says.
    An end looks each second whether the folder of ways changed, and
    every hour whether or not it did, and says each way it holds that
    it hasn't said over this link, or that its machine said an hour or
    more after what was said; never one naming the other end's
    machine, nor one it heard from it. It is answered by nothing, and
    goes ahead of the shares this end has yet to send.

    The end that hears one keeps each way by these rules, in the
    order said, the first 256 of a frame. A way naming this machine
    is let go: its own is the one its node is told. A way naming the
    other end's machine is that machine's own word: it replaces what
    is held for it, and is kept as heard from it now. Any other is one
    passed on, kept only from the machine that made this one, or from
    a machine whose own way is held as its own word, which is why it
    says that first; and then only where none is held for that name,
    as heard from the end that said it, at the time its own machine
    said it. One naming the machine `made-by` keeps, in whatever
    case its letters are said, is refused from
    every end but that machine's: a maker that says no way of its own
    leaves its name free, and whatever lets keys in by these ways
    would let in as the maker the key a room said under it. Where
    `made-by` can't be read, or reads and names no machine, every way
    passed on is refused, as the log says; where no
    end has yet said it made this machine, or its node shares
    nothing, the name is unknown and none can be refused for it,
    which the log says once a link as a way is passed on. One kept so
    before the maker was known stands until its day is out or the
    maker says its own. Where the same way is held, its time moves to
    the later of the two; where another is held, the one said is
    refused, whoever said it, so only a machine's own word over its
    own link changes the way kept for its name. A way said from more
    than an
    hour ahead is refused, one a day old is let go unsaid, and one
    more than the 256 a node holds is refused. Each refusal is said
    in the log once a link, the first 64 of them. A machine whose own
    way is held is so taken at its word for a machine none is held
    for: whatever lets keys in by these ways lets in the key it said,
    under the name it said, so a way is as true as the machines that
    pass it on.
24. `{"Senses": {"ask", "source", "units", "after"}}`: tell the
    sending end's machine, a room, what the units it names hold of an
    outside source the other end's machine reads (Sensing, below).
    `units` is the room's whole cover of that `source`, the units its
    own cells sense, and nothing of which cell wants one, of a term
    or of a field; `after` is the count it has read up to, none where
    left out. An end sends it only to one saying `senses`, and one
    heard from an end that didn't say it is dropped unanswered, which
    the log says once a link. An end sends it as its own node asks,
    a room's of the machine that made it. Where the other end didn't
    say `senses`, the first ask over the link whose asker still
    waits is answered that its mycelium is too old to tell a room
    what it senses, which the log says, and each ask after it is
    held unanswered until the link ends or its asker gives up: the
    node is told once a link, and asks again of the link that opens
    after. The asking node waits 62 minutes on an answer, the hour
    and a minute the other end may hold it and one for its
    crossing; takes only an answer to it within the counts below;
    and asks a machine of a source no sooner than a minute after
    the ask of it before, however many ask and whatever became of
    that one, or a second after where that one was handed to no
    link, none reaching the other machine, or was answered with
    what moved: a count past the one asked after, or a unit asked
    of shut. One its link refused or answered itself, unwritten,
    holds its minute. So an ask held there longer than a minute
    holds the next
    back no time at all. No node asks one yet. A link the other
    machine dialled carries one as it carries the other asks its
    node hands it (The Socket, below). Its end can't tell that its
    node's asker gave up, so over such a link an ask held as above
    is let go only as the link or its node's connection ends, and
    the one telling goes to the first ask whether or not its asker
    still waits.
    The other end takes it only where the
    asking end is a worker of its machine by its way in, or a machine
    that way in releases, one its node made, as for a lend; where
    that way in pinned the asking end's name, by a key its link came
    in by or by this end's own dial, which holds its far end to the
    name first said over it; where `source` is a source's word,
    `units` are at most 1,024 and each is a unit of that source by
    the grammar; and where the link holds asks of fewer than eight
    other sources. One that misses any of these is refused whole,
    saying which and never a unit back, and the log says each reason
    once a link. One taken is handed to the
    answering end's node as `{"RoomSenses": {"room", "source",
    "units", "after", "ask", "opened"}}`: `room` is the name the way
    in pinned and never a word of the frame, `ask` the frame's own
    number, and `opened` when this link opened, in milliseconds of
    the answering machine's wall clock. A link's numbers start over
    as it opens again, so `opened` tells one link's asks from the
    next's, unless that clock was set back between the two or both
    opened within one millisecond; and an
    end that asks is to count its asks upward over one link, so of
    two asks of one room and source the later is the one whose link
    opened later, or over one link the one numbered higher,
    whichever reaches the node first. Both read nought where left
    out, as an end built before them leaves them, and then tell
    nothing apart. So a node is to order by them only the asks it
    holds at once, and to keep neither word past the ask that said
    it: a mark kept longer would, once a clock was set back, leave
    a room told nothing of a source until that clock passed it.
    `opened` is the node's own machine's clock, so a node may refuse
    one ahead of it. It is answered by `Started`,
    its reply
    `{"RoomSensed": {"lines", "count", "shut"}}` as that node said
    it: at most 1,024 lines, the count to ask after next, and at
    most 1,024 units shut, in a line of at most 1 MiB, its end
    counted. An answer within the counts can still pass the line's
    bound, so the node is to cut what it answers to fit. Where the
    node answers more, or what is no answer to it, the asking end is
    told so and nothing of what the node said; where the node refuses
    it, the asking end is told that and why; and where the link
    reaches no node, or the node can't be reached or hangs up, the
    asking end is told that. The node holds the ask until
    something moved, its own hour at most, and the end waits on it a
    minute longer, then answers that it gave none. One ask is held a
    source: a later ask of that source
    takes its place, the one held answered that it was let go, and
    as an ask is let go or its link ends the end hangs up on its
    node, which ends that wait. A node answers `RoomSenses` only to
    its own process, where the end of a link it dialled runs, as its
    link to a room it made does: the ask proves nothing of who sends
    it, so any other client of the socket is refused, the end of a
    link the other machine dialled among them, which runs in a
    process of its own; the log says the first such ask of each
    process a run, naming it, for sixteen processes at most, the
    sixteenth said as the last. And it
    answers only for a machine a link it keeps in its own process
    reaches as the ask comes, by the name that link took, whoever
    carries the node's asks of that machine meanwhile: `room` is
    the ask's own word, and a link another process carries to the
    node proves at most the end of a link, and never a room, which
    makes no machine a room and unmakes none. So an ask naming any other
    machine is refused, with no name back, and nothing is kept for
    it. A link another process carries still takes the node's own
    asks of its machine while it stands, and as it hangs up leaves
    them unreached until a link next takes them: another that a
    process carries, or one the node keeps that opens then, which
    nothing here brings about while the kept link stands. The node
    tells a room only of a unit
    its table opens to every cell, however fenced, and names each
    other unit asked in `shut`, each once. A line is `{"unit",
    "fields", "ends"}` of `changes` and `{"unit", "fields"}` of a
    source the table says, each as its source's reader says a
    line: a unit the node holds beneath one asked that
    moved after `after`, as the file at rest says it, lowest count
    first and each once. A change held with a state its ending
    disagrees with is told without `state`: one ended and still
    open, as one its reader ended with no state is, and one merged
    or closed and going on, as only a file at rest can have a node
    hold one. That reader says neither, so the asking end's would
    refuse the line. Every other field is told
    whole, a change's
    failed checks by name among them: which cell of the room wants
    what isn't asked, so the room's node cuts what each of its cells
    is told as it takes the line, as it does a line of its own
    reader's. `count` is the last line's where the answer
    was cut, to the lines or the bytes one holds, and the node's own
    where it wasn't; the first line is told however long, the link
    refusing one past its bound. A unit moves at a count no other
    moved at, so asking on after `count` misses none and tells none
    twice; an `after` past the node's own count reads as nought,
    that count having begun again. The node refuses, saying why and
    never a unit back, an ask that comes before it has read its
    table, one of a source it keeps nothing of, one of more than
    1,024 units, one naming what is no unit of the source, one
    that would have its room ask of more than 1,024 units over all
    its sources, and one that would have its rooms ask of more
    than 4,096 between them, over every source together; and a
    node whose own tray lanes say into refuses every such ask, a
    line carrying no mark of whose word it is. A room past a bound
    is told the bound, in words that say no count. That keeps what
    other rooms ask of out of the words and not out of a room's
    reach: whether an ask of so many units fits tells a room how
    near the others are to the rooms' bound, once they hold three
    quarters of it. A refused ask takes no place of what its room
    asked of before, which lapses as it would have. A room's share
    is judged by what stands as the ask comes, so an end at its
    share that moves units from one source to another is to ask
    of fewer of the one before it asks of more of the other. The
    log says the lanes' mark once a run, naming the room and the
    file the mark rests in. It says the rooms' bound when an ask
    is refused by it an hour or longer after it last said so,
    naming the room, how many would be asked of, how many of the
    ask's units the table opens to a room, each once, and in place
    of how many, and what the sixteen rooms
    that ask of most ask of, the most first, with how many more
    rooms there are. And it says a room past its own share once an
    hour for each room, with the same counts of that room, for
    sixteen rooms an hour at most, the sixteenth said as the last.
    What a
    room asks of a source that the table opens to it
    the node keeps for five minutes past the ask, in place of what
    the room asked of that source before; of two asks of one room
    and source it keeps the one that reaches it last, whichever
    was sent first, the room's next ask mending it. A line a
    receptor says of
    a unit so kept is held as one a cell senses is, and tells no
    cell; a tray with no room left lets it go no sooner than what a
    cell senses, and says, where it keeps a unit out for want of
    room, how many it holds for rooms alone. That is all a node
    keeps of a room: it tells by `after` alone and marks nothing as
    told, so an answer lost on its way costs the room nothing, the
    end asking again after the count it holds. What that count
    doesn't cover is the asking end's to know: one that comes to ask
    of a unit it didn't ask of before, or whose link opened anew, is
    to ask after nought, and is told all the node holds of what it
    asks of. The five minutes pass as time awake does, so an end is
    to ask more often than that for what it asks of to go on being
    held. Nothing of a room rests. No
    receptor is asked yet to read a unit only a room senses; and as
    yet the node answers at once, holding no ask, so an asking end
    is to wait before it asks again; the five minutes run from
    the ask's arrival, and a node that comes to hold an ask is to
    run them from that ask's end. Nothing
    of a source is sent a room unasked, and nothing queues for a
    room: while the machine that reads a source sleeps, or its
    link is down, a room is told nothing of that source, and it
    is told what moved meanwhile only as it next asks. What it
    asked of stays kept its five minutes though its link ends,
    and no longer: a line said after that of a unit no cell and no
    other room senses is held for no one, so a room whose asks
    stopped longer is told the unit as it stood, until its reader
    says it again.

Two ends of one `version` link whichever of them is newer, for as
long as each change keeps to three rules. A new field is optional, so
an end older than it reads the frame without it, and an end newer
reads a frame that lacks it. A new frame, or a new kind within one, is
sent only to an end whose hello says it knows of it, as each flag
above says. And after the first frame, an end skips a frame of a kind
it doesn't know, or a `Share` of a kind it doesn't, saying so once a
link for each of its first eight kinds, rather than ending the link.
A frame of a kind it knows whose body it can't read still ends the
link, as a hello it can't read does, a line that isn't JSON or holds
no frame's shape, and a frame naming its kind twice: such a frame may
be the answer an ask waits on, which only the link's drop then
answers. A link that skipped a share may have missed a file it names,
so it never takes the other end's `HandedOver` as holding all it said.
A change that can't keep
to the rules, as one changing what a frame means would be, raises
`version`, and ends of two versions are refused, saying which to
update (Membership, below). An end older than skipping ends the link
at any frame it can't read, so the rules hold fully only between ends
that skip.

Only one link joins two machines, and whichever dialled first holds it,
so each end carries what its own node asks of the other machine: starts,
steers, updates, carries, ends, lends, quests and runs, and takes
from the dialling end only. The
dialling end runs in its node and takes them there. The dialled end runs
in a process SSH started, outside its node, so it holds a `Carry`
connection to its node's socket (see The Socket), asked again half a
second after it ends or while the node can't be reached, and, each
time its node refuses to let it carry, after twice the wait before,
from a second up to thirty. SSH starts it in a
plain login, whose environment needn't be the one its node's unit
named, so before it says hello it asks that socket where its node
keeps its folders (`Keeps`, The Socket) and keeps those: its steers,
parked and held sessions, mesh, state and what it shares, sharing
nothing where its node says no `shares`. A folder it is told itself
(`--mesh`, `--steer`, `--state`) stands. A node from before the ask
leaves it the folders its own environment places, as every link had
then. It asks only a socket in a folder its own account alone can
enter, as a node's is made, since a login naming no runtime folder
looks in the temporary one. Where no node serves there yet it looks
again every quarter second for up to twenty seconds, under the thirty
its dialler waits on a hello, since a room's link can come in before
its node serves and a link ended before its hello is dialled again up
to ten minutes apart; its node's answer is waited on for what is left
of those, and so is its realm (What Is Kept). A node that answers has
recorded its realm and its name, so only a link told a state folder
of its own waits on either. Where no node serves by then, or the node
answers nothing, refuses, or says a folder that isn't whole from the
root, the link ends saying so, having said no hello, and its dialler
dials again. Its node
joins a session there, or one it started, over the way its own dial to
that machine reaches it, or else over SSH by the machine's name.

Three seams shape a link:

- **Dialling** (`link::dial::Dial`): how a machine reaches another's end,
  and how a terminal here runs a command there. SSH (`--ssh`): the
  other end is `mycelium link` run there, over the SSH session's pipes,
  and SSH has proved which machine it is. A machine's link key may be
  pinned in the other's `authorized_keys` to `mycelium --realm REALM
  ssh --from NAME`, which reads what was asked from
  `SSH_ORIGINAL_COMMAND` and runs only `mycelium link --realm REALM`,
  `mycelium --realm REALM attach ID` (or `holds ID attach`, as it is
  spelt now) or `mycelium --realm REALM attach --host HOST --session
  ID`, each in plain words. That link
  admits only NAME, since the key proved it, and refuses an end saying
  it is another; anything else asked is refused, said to the asker, and
  kept as a JSON line in `refused-keys.jsonl` in mycelium's folder.
  More machines over SSH may be named in `--ssh-file PATH`, a
  destination a line as `--ssh` takes it, each dialled with the node's
  `--ssh-option`s and `--remote-command`, so machines beside each other
  link to each other without the node starting again. The flag may be
  given more than once, so each file may have a writer of its own. The
  files are read in the order given, and a destination two of them
  name is dialled once, for the one given first: give first the file
  whose word is to stand, as a room gives the one written from its
  maker's list before the one written from the ways it holds. A
  destination a later file was dialled for stays that file's until it
  names it no longer. Once the file a destination was dialled for
  names it no longer, it is the first other file's that names it at
  that read, its link going on, and the log says whose. A file that
  can't be read then takes none. Where no file takes it its link
  ends, and should a file come to name it, the next read dials it
  afresh. A file that isn't there, or can't be
  read, is said once in the node's log and passed over until a read
  finds it, and holds up no other file's links. Each is read,
  refused and taken out of as a `--vias-file` is (below), and a line
  starting `-` or holding a space is said once and never dialled, since
  SSH could read it as a flag of its own. A line's machine is held to
  the name its link first says, as a vias line's is, so it leaves the
  realm when its line is taken out, and an end saying another name
  over that line is refused. Or a provider's program
  (`--via PROGRAM:PLACE`, or a line of `--vias-file PATH`, which the
  node reads again every 30 seconds and dials each line it hasn't
  dialled yet, so a machine added there links without the node
  starting again; a line taken out ends its link once two reads
  running don't name it, whatever else changed, since one may catch
  a write part-way, and is dialled afresh if put back, while a file that
  can't be read takes nothing out; a link so ended counts as one that
  dropped, and its machine leaves the realm's machines, the sessions it
  carried with it, since nothing names it to come back, until a line
  put back links it again; blank
  lines and lines starting `#` are passed over, a last line with no
  newline is dialled once two reads find it the same, and a file
  owned by a user other than the node's or root, or that its group
  or anyone may write, or that isn't a plain file, is refused, since
  each line names a program
  the node runs; root may own it, as Nix's store does), for a machine
  SSH can't reach: run as
  `PROGRAM link --realm REALM PLACE`, it carries the link over its own
  input and output to `mycelium link` on that machine, let in there by
  a key pinned to this machine's name, as `ssh --from NAME` pins it,
  where that machine is to keep this one as the machine that made it
  ([A Shared Quest](#a-shared-quest)), and run as
  `PROGRAM run PLACE -- WORDS` from a terminal, it runs `WORDS` there,
  and run as `PROGRAM release PLACE` once that machine has handed over,
  it lets the machine go, as its provider destroys a machine it lent;
  a release that fails leaves the machine dialled again, so the
  program keeps its own pace. An end over SSH has 30 seconds to say
  hello, but a program's is waited on as long as the program runs
  while its machine is not yet named, since it may first make the
  machine and put the far end there, and it ends when it can't. Once
  the machine is named, as one linked before is, its end has 5
  minutes to say hello, and is dialled afresh if it doesn't. Its error
  output is passed on, escaped, and a
  line saying the other end "turned this machine away" is taken as a
  refused SSH key is, only where no link came up: SSH refuses a key,
  naming in brackets the ways in it would take, before any link. A line
  starting `mycelium-gone:`, from a program whose
  far end closed without saying hello, whether or not it had taken
  ours, says the machine no longer exists, as one its provider took
  back: a machine the node made leaves the realm's machines at once
  and is released, asked again up to three times if that fails, all
  within nine minutes, then booked as let go, released or not, so
  what a release that failed left is its provider's to clear, rather
  than being dialled until its time; one it was
  given is dialled again as any link that dropped, since the node
  can't let it go. Once a link came up, the line may be the far
  machine's own, so it counts for nothing. A provider writes it only
  when it knows, never for a machine merely out of reach. A refusal
  said too is taken over it. A line starting `mycelium-stopped:`,
  read the same way, says the machine exists but is stopped, as a
  cloud machine someone stopped keeps its disks: it is never
  released, since what lanes left there is kept, and isn't dialled
  again until it is named afresh, since a dial before only fails
  again. One the node made reads stopped among the realm's machines,
  since when and on what words, and takes no start, but stays in the
  book, so a node started again before its time dials it again, and a
  start it alone would take has it started again, as a start says. One a
  `--vias-file` line names is dialled again at the first read that
  finds the file changed in any way, and one given by `--via` once the
  node starts again, so a provider that starts such a machine again
  rewrites its line, or it reads stopped until the node starts again.
  Until then it too reads stopped, the sessions it carried let go, so a
  machine stopped on purpose that declared what it is never reads as
  one out of reach. A node reads a machine stopped, in health, the
  machines and placement alike, only on what its own way in said since
  it began; a stop from before reads out of reach. Anything else its
  way in says of it, a dial turned away or a hello refused, ends the
  stop, so its refusal is said. One that declared nothing has no time of leaving
  to say it by, so it reads out of reach, its sessions let go; one
  another link holds, as one that dialled in, stays as that link says;
  and one whose name no link has said since the node started reads as
  it last did. Either way its next link's word of it stands. A machine
  gone is said over one stopped.
  A machine reached so is a worker, but for one the node made for
  the person, whose make was told `person` (`MYCELIUM_ASKER`), which
  is theirs and links as any machine of the realm does. A worker is
  asked and asks nothing back. Its end's starts, steers, updates,
  carries, ends, runs and takes are refused (what it asks: a carry to a
  worker is Carrying a Quest's to judge), its follows are ignored,
  and a presence of its
  naming another machine isn't kept, nor one whose own id a session
  living or parked here or through another link answers to. Any other
  is kept listing only the addresses judged of it (the first 64 spelled
  as addresses, ASCII alone), less each such a session answers to, so
  a second lane of one quest on another room is kept and reached by its
  id. A session on another machine holds its names so only until
  this node has seen that machine out of reach for ten minutes, and
  its id for as long as it stands: a machine stopped or retired may
  never leave the realm's records, and a session there says and
  hears nothing here, so a worker's session that says the name then
  is kept with it, its messages are taken, and other workers are
  told of it with the name. One kept without the name meanwhile is
  judged again as those minutes end, or, where this end was told
  nothing of the mark, as where a watch lost it, no later than the
  second minute's keep after they end whose reading of presence
  settles: a keep that reads presence still moving, or can't read
  what it carries, leaves it to the next. They are of time the node saw
  the machine gone, so a node started after hours down gives a
  machine that was linked as it stopped ten minutes to link again;
  one out of reach before a node was killed, or one this run never
  marked, is counted by the clock. Should the machine link again,
  its session holds its names again where its presence is taken as
  said: a worker's session kept with one meanwhile lists it until
  its presence is next said, and a message it signs with it is
  refused and the session told at its own address, as one kept
  without it is. A worker's session that comes back is judged as
  any worker's is, so a name another worker's session was kept with
  meanwhile stays that one's. A session kept without a name is
  judged again as presence here changes, by a reading nothing
  moved presence through, so no session parking as it is read
  loses its name. Where presence moves through each of three
  readings, or a reading fails or comes up short of a file it
  couldn't read, no name is given back and it is judged again at
  a look: after two, then four, then each eight, until a whole
  reading is made, since what moved presence need tell this node
  nothing more; the log says so as that begins, and again about
  hourly while it lasts. A holder out of reach whose ten minutes
  end meanwhile is judged at the same looks, no sooner. A reading
  is whole again once the store gives a file up, as it does one
  unread alone for half a minute, and that file's session then
  reads as none. It is kept listing only
  the groups a worker's
  session may
  list, too, as the worker's own node counts them of what its
  session says (the worker socket, below): the first 64 of the
  mesh's shape, each of at most 128 bytes and none a peer's own or
  one under it, each as the mesh writes it and once; groups that
  are neither a list nor nothing are kept as none. That node cuts
  them so already for a session that speaks through its worker
  socket, and this end cuts them again, since a worker's node may
  be older than the rule or not what it says it is, and a session
  may write its presence past that socket. A worker's reply is kept
  only in a talk of a name that a session kept through its machine
  answers to, by its id or an address it is kept listing, and that
  no session living, parked or woken elsewhere does: judged as each
  reply comes, as a word it signs is. Of the talks this node follows
  a worker is told, as its link opens, only such, so a talk a
  dropped link left open is carried on with; one of a session the
  node keeps no presence of by then is not, until a steer in it
  comes. A reply dropped so leaves the worker's end past it, so
  once the talk's name is the worker's own this end tells it of
  that talk again, from where its own copy ends, at its next look
  after presence moved. It keeps 64 such talks a link, each one
  this machine has open, and a 65th takes the place of the one kept
  longest, which then waits for the next link. A reading of
  presence that came up short judges no talk a worker's own: a
  reply is dropped by it, and what it would have told of as the
  link opens is told at the first look a whole one is read by,
  however many talks are open. A reading that fails outright is
  judged by no more: a reply is dropped by it, the telling and the
  asking wait for one that is made, the log says so once, and no
  look at talks ends the link by it; a reading made to say presence,
  as a change, a keep and a link's opening make, ends it still. A
  reply that leaves this end's copy short of what it
  carried, as one that began past the copy's end or one this end
  couldn't write, has its talk asked for again the same way,
  whatever the other end is, so the talk doesn't go silent while
  the link stands; while the writing in a talk fails the next ask
  for that talk waits a look, then two, doubling to eight, counted
  for 64 talks a link: one more takes the place of the one whose
  wait is up soonest, which is asked for at the next look, so
  while the writing fails in more than 64 talks a look still asks
  for one or two. It is asked for so though the copy holds a
  `replied` or `failed` stage, and the other end, whose file holds
  that stage, then carries what the copy lacks and follows the talk
  no further. A link
  judges a message to a group by the presences kept, so a worker is
  carried one that a session within reach lists only where a
  session of its own is kept listing it; a group no presence names
  still goes over every link, a worker's too, so the cut closes no
  more than that. A peer's own group is no such group: with none
  kept listing it, a message for one goes to a worker only as one
  for that peer's address would, as the link's messages say above.
  A presence is cut as it is said from then on: a record an
  earlier build kept stands as it was until its session is said
  again, as each is when a link begins, and one never said again
  stays out of reach and counts nowhere ten minutes on. The log
  says how many groups it read a presence without, how many of
  them a peer's own, and the first three, a peer's own first, each
  cut to 40 characters and with why, and the session cut likewise
  where its id is none the mesh writes; the machine's own names and
  a group listed twice are left out unsaid. It says what that means
  of the worker's node, which let them through: older than the
  rule, to be updated, or its session writes its presence past the
  worker socket, or it is not what it says it is. It says so when
  either count is more than this link ever said of the session and
  it said nothing of it in the last minute, or said none of that
  count of it before, so a peer's own first listed after more of
  other words is said at once. It remembers the counts, not which
  were listed, so as many of other words later are said no more,
  and a rise inside the minute is said at the session's next
  presence past it. It remembers the latest 64 sessions it said so
  of, each by the first 128 bytes of its id, from when the link
  began, and says no more than 64 such lines in a minute, counted
  from the first said in it, as the worker's own node does. So
  where more than 64 sessions list such groups, the one said of
  longest ago is forgotten for each new one and said again at its
  next presence, within those 64 a minute.
  Nor is a reply to an ask it wasn't
  sent, nor what it tells of carries. It is said and served only the
  quests it was given, each by a `mycelium share --to` naming it,
  which gives that quest alone and none above it, and nothing it says
  of a quest is taken unless that quest was given to it to write, as
  one it began is once taken up: what it writes to one it was given
  to read stays on it. Its `Ended` for a session this node
  keeps through its machine's link is held 20 seconds by a node that
  is nobody's worker, counted from the first said, before it is
  carried out, and dropped where the session returns first: a
  worker's node can say a session ended and say it again a moment
  later, and every machine told would see it go and return. Its
  `Have` is taken the same way there: each session kept through its
  machine that the `Have` doesn't name is held as one it said ended,
  counted from the `Have`, rather than let go at once, since a
  worker's node replaced as it runs opens its link naming none, and
  its sessions say their presence again 12 to 14 seconds on. What is
  kept so is this node's record of the session: while no link with
  its machine stands the record reads out of reach, as any does, and
  a stub of it told to other machines stands 20 seconds from the
  link's drop, or a little longer from a link let in with its
  machine since, as said of stubs below, then goes, and comes back
  with the session's presence. A session returns by a presence
  of it that this node keeps, whole or without a name another session
  holds, said since its end, or, while the link that heard its end
  stands, by a `Have` naming it as living. A
  presence refused is no return; one held back to judge again is
  none until it is kept, and while it waits its session's end isn't
  carried out. Until then the session's record stands, so its id,
  names, leases and holds free 20 seconds late, and a message sent
  to it in that time goes to its machine as before any end was
  known, where a session that truly ended takes none of it. The end
  is carried out at the first look after, up to a second on. One
  that can't be carried out stays held and is tried again 2, 4 and
  then every 8 looks on, which this node's log says as it first
  fails and as it clears; one the link left is tried so for ten
  minutes. Ends held as the link ends outlive it:
  each is carried out at its time, counted as before, unless its
  session has said its presence again by then or a link with the
  machine stands then, which holds each session its `Have` doesn't
  name; so one is carried out at the first moment past its time that
  no link with its machine stands, where no link held it its whole
  time. One a later link held again from its `Have` and left in
  turn is the same end, due as it first was. A machine has one
  watch for what its links left, these ends and the messages that
  waited (below), however many of its links ended, so its record is
  read once a look for them all, whenever each fell due: an end is
  carried out within a look of its time, or of its link's end where
  that came later. A home node stopped inside
  a hold leaves them as any session of a machine out of reach, for
  the worker's next `Have`. A session
  that returns after its end was carried out at its time went and
  came back, and this node's log says how long that took and how far
  past the hold it was, for ten minutes after, where the link that
  carried the end out hears the return. An end carried out with no
  link standing is named in the log as it goes, and its session's
  return is a new presence to the next link. A node gone more than
  15 seconds has its sessions' next try past the hold of an end it
  said; one whose link dropped with it, having said no end, has its
  sessions held from its next link's `Have`, so their next try is
  past the hold only where it was gone more than 31 seconds. The
  sessions a `Have` left out are said in one line once the last is
  settled, or as the link ends, with how many were still held then.
  While an end is
  held its session stands, so another worker's presence of that
  session, as one carried from the one to the other says, waits and
  is kept once the first one's goes, rather than dropped for the id
  it shares. It waits 45 seconds at most from when it is first said,
  so the first worker's end may come up to 24 seconds after it; said
  again past that it is let go as it comes, unsaid, while the
  session stands so, whatever ends the worker says of it between. A
  presence of a session standing through a
  machine that is no worker never waits. A message of its is kept
  only when it
  names as its sender a session it holds a presence for now, by an
  address that presence lists or by its id, and no session living or
  parked here or through another link answers to that name. One whose
  sender holds no presence through it waits, up to two minutes, and
  is judged again, whole, as each of its presences comes and at each
  look: a worker's node can say a session ended and say it again a
  moment later, and a worker says a message once to a link. At most
  64 wait for one link, the oldest let go for the next, and one
  whose body is more than 65536 bytes as this node would write it,
  or names another id than the one it came under, doesn't wait: it
  is let go, and this node's log says so, which only that log does.
  One that waits is in no list of what this end has. As the link
  ends, by dropping or by a newer link taking over, what waits is
  kept in this node's memory for the worker's next link, which takes
  it up unsaid and judges each by the time it first came. Links
  take turns, each taking up all that is kept as it begins, so what
  is kept is one link's; should a link ever end with some kept
  still, what it leaves is kept beside that, never over it, and the
  link that finds more than it holds takes the newest 64 while
  this node's log names the rest. One no link of the worker's
  comes for in its own time is let go then, and this
  node's log names it. A home node that ends the link itself, as
  when its line leaves the links file, keeps what waits as a link
  that drops does, for a line put back. As it lets go a machine it
  made, no link comes for what waited, so that goes with the
  machine, named in this node's log, and a machine made under that
  name after takes none of it up. Where one was made under that
  name already and stands, what waited through the link the node
  ends as it lets the old one go still goes with it, and what its
  links left before stays for its time, kept by the name alone, so
  the newer machine's link may take that up. What is kept is in the
  node's
  memory, as the line
  that names it says: a home node that stops keeps none of it, so
  the worker says again over the next link what it sent in the
  ten minutes before it was last heard, and each waits afresh, its
  time begun again. So does one let go in those minutes for want of
  a presence, which may be taken then; one refused in them is
  refused and logged again, and its sender is told again where the
  new link has written no telling for that name yet. A link that
  drops again before it has stood a minute leaves the reach where it
  was, so the next brings all of that again. Those said again count
  toward the 64 that may wait, and past it the one that came first
  is let go: one kept from the link before, where any was. One whose
  name
  a session elsewhere has taken since it
  came
  waits on, within its time, until a session of the worker's is kept
  without that name, so whichever judges it first, a look or that
  presence, its refusal is then told. Where none is so kept within
  its time it is let go untold, and this node's log names a session
  that holds the name if one still does; where the name comes free
  first, it is judged as its sender's once a session of the worker's
  lists the name within that time. When one is
  refused for a name another session answers to, each session there
  kept without it is told: a finding from
  `mycelium@<machine>`, naming the
  message but not who sent it, which a message doesn't say, so its
  sender can say it again as itself. It goes to the session's own
  address, the last eight characters of its id, dashes aside, where
  its presence still lists that, since a harness gives up a name only
  on a word sent to that address alone; else to the first address the
  session still lists, or its id. Sessions heard by one address are
  told there once. Each such message sent since the link opened, by
  the time its id opens with, is told by its id, since a send on the
  worker reads as sent whatever became of it here, and one said again
  within a minute is told once. A link writes no more than 64 such
  tellings a minute, since a worker says what it likes and each is
  written here, and only one that was written counts. What was sent
  before comes all at once as the link catches up, and is told once
  for each such name while the link stands, as is what comes past the
  64 and a message whose id isn't as the mesh writes ids. A message is
  never kept when it
  steers this machine's sessions: a hold, a pivot, the end of a hold,
  or anything to the machine-wide group or answering what was. Nor is
  one kept unless its `intent` is one of the mesh's five, exactly, and
  any `to` is a list of words, `endsHold` true or false, and `re` and
  `supersedes` words, so no reader can take it for a steer where the
  node didn't. One kept opens its `text` with
  `[said on <worker>, a worker machine]` and a space, and gains
  `"worker"`, the
  machine's name, both from the link's own name for it, never from
  what the worker says, so each session reads it as the worker's word.
  One this node holds already is never written over: other words
  under its id are let go and named in the log, and the words it
  holds under that id as the worker's, said again, are let go unsaid,
  as when its next link says again one that waited here and was taken
  meanwhile, or when another machine passed the worker's word on
  before the worker said it here itself: where this node heard what
  it holds is no part of its words. One still waiting here whose
  words this node came to hold is let go too once its sender's
  presence stands, and the log
  says it waits no more; before that it ends as any that waits does.
  Its sessions' presence crosses as any machine's does. Since each
  link carries only its own machine's sessions, a node that is
  nobody's worker tells each link it keeps of the sessions living
  through its other links where either end is a worker: a worker's to
  a machine that isn't one, and that machine's and every other
  worker's to a worker, each as a stub (`link::stubs`). Two workers
  seldom link each other, so what a session on one says to a session
  on another crosses this node, which judges it as it judges any word
  of a worker's. Never one machine's that is no worker to another such,
  which link each other themselves. A stub is built field by field:
  `session`, the `addresses` no other session living, parked or woken
  goes by, which may be none, `relayedFrom` naming the machine it lives
  on, and `state` and `title` shown as a log line shows them, cut
  to 120 characters, with `fence` where it is `none`, `fence` or
  `strict` and the machine told isn't linked as a worker, so a
  machine that lasts can read what ground a room's lane runs on. A
  machine linked as a worker, by its way in, is told no `fence` of a
  session living through another link: it is lent, and the field
  told it only which lanes of other machines run unfenced. This
  node's own sessions go to it without theirs too, whole or cut
  to who they are. It
  says no `at`, and one told with it is kept without: a stub that
  said an address and the time it was written would read, at the node
  it lands on, as a session of the machine that relayed it, and each
  would be told again as that time moved, up to 256 a link, where a
  stub is read by what else it says. It
  is in no group, and says so as `groups`, a list of none: the mesh
  reads a presence only where it lists its `addresses` and its
  `groups`, so a stub that listed none at all read as nobody where it
  landed, and a send to its address was refused there. It holds no
  lease and has no
  holder, so no group send and no hold's count reaches it. A stub left
  with no address is still told, reached by its id. Any past 64 of one
  machine or 256 in all is left unsaid, said once in the node's log
  with which cap. None is told of a machine the end told says it
  links itself (`links`, Facts), which tells it of each session by
  its own word, the nearer of the two: two rooms that link each other
  heard of each other's sessions twice, from the room and from this
  node. One told ends there as its machine is said, and is told again
  once the end says it links that machine no longer. A machine with
  more than 64 sessions here keeps its stubs all the same, since over
  their own link the end may be told fewer of them than this node
  tells it, and other ones; each counts while its stub stands, so a
  machine this node reaches no longer keeps them through the hold
  as any other does. What an end says it links only ever
  lessens what that end itself is told: no other link's stubs are
  chosen by it, and nothing is told for it. Those of machines that
  are no worker go first, so
  many rooms never crowd a laptop's lanes out of what a room is told:
  a laptop's new lane at a cap takes the place of another worker's,
  which the far end then sees end. Among each kind, those the link
  was told already keep their place first, so a new one of that kind
  never ends a living one at the far end. Every link to a worker
  hears who lives on the machines that aren't and on the other
  workers, up to those caps, whatever its sessions read. Two workers
  that do link each other are held to a count too, with no node
  between them: an end whose machine declares itself a worker tells
  an end that declared the same no more than 256 of its own machine's
  sessions, those it told already first and the rest by their ids,
  and names each left out once in its log. The first 64 of them it
  tells whole. Each past them it tells as who it is, cut to the
  fields a worker is sent of a session it doesn't want (Presence,
  above), `groups` among them, and with no lease: a room's seats past
  its first 64 were otherwise told to no sibling, and the harness
  writes to no address its store holds no presence of, so with home
  out of reach nothing on another room could write to one. A room
  tells a sibling its own machine's sessions and no other room's, so
  a seat on a room this one holds no link with stands here only as
  home's stub of it: with home out of reach, no room that doesn't
  link its room writes to it. Those told
  whole keep their place, and the rest go by their ids, so one told
  as who it is goes whole only once one told whole ends, for as
  long as the link stands: a link made again tells by ids. One told
  so that only ticks is told again each ten minutes, as to a worker,
  which acts on no far `at`. An end whose hello doesn't say `many`
  keeps 64, and is told 64, each whole. One left out that this
  link never told is said ended to that end once as well: a link
  before it may have told it, and the Have that opens a link names
  the sessions living, up to its most, so that end would keep it,
  out of reach, until a later link opened. That end is said only
  once the other
  end says a machine that declares itself a worker: one that turns
  out lasting is told the session instead, and an end said ahead of
  its word had it let go a living session and its leases each time
  a link was made again. One that ends here as it waits is said
  ended at once, whatever the other end is, since its end is true.
  It holds to 64, each whole,
  while the other end has yet to say its machine, so no link between
  two workers opens with more told, and none is told as who it is
  alone to an end that turns out lasting, which would let go its
  leases and what it kept of it: it tells the rest once that end
  says its machine, as who they are to a worker and whole to one
  that declares itself none.
  The end that made a worker is told every session, whatever it
  declares. The end that hears holds to the count too, whatever it
  is told: a worker keeps no more than 256 of another worker's
  sessions, or 64 of one whose hello doesn't say `many`, whole or
  not as each is told, the first by their ids, those an earlier link
  left
  among them, and leaves out each past them, saying so once in its
  log. One told whose id comes before the last kept takes its
  place, as the teller's own count has it when it links again and
  tells by ids ahead of the end of what it now leaves out. What was
  kept before both ends were heard to be workers, as what an end
  told ahead of its machine, is let go past that count once they
  are.
  A machine its way in makes its worker, or releases, is no
  such other: its maker keeps every session it tells. One left out
  is kept when it is told again after another has ended, and what
  it says it is reached by counts all the same.
  One told and left out since ends at the far end, as one that ended
  does. Each of two such ends is a worker to the other too, whatever
  its way in: where a machine declares itself a worker, or its node
  has yet to say what it declares, an end that declared itself one
  and didn't make it is asked and asks nothing back, and what it
  says is refused, judged and labelled as a worker's is above. So
  is one that has yet to say its machine, by a machine that declares
  itself a worker. An end that takes facts says its machine as the
  link opens, ahead of anything it asks, so the machine a worker
  works for is refused nothing by this, and a lasting machine weighs
  a worker by its way in alone. So no room steers or updates
  anything on another room, follows its talks, holds its
  sessions, or speaks as a session it holds no presence for there.
  A start, the end of one for the cell that asked it, a run and a
  quest it was given (frame 22) are all a room is asked by a
  sibling. Two
  starts are taken. One, once each machine has said it declares itself a
  worker, is the arrival of a
  session carried from it, or of that quest's own trees, where all
  of this holds. Its command is word for word what a carry gives
  an arrival's start (see Carrying a Quest) in this machine's own
  build, so two rooms whose builds word it otherwise start none,
  its quest and its session each an id's letters, 64 at most. It
  names the room that asks as the
  machine left, and a pinned key proved that room: the key its
  link came in by or, where this room dialled it, the host key SSH
  held the far end to over a line of this room's SSH file, the
  two proofs any other start of a sibling's goes by (below), so
  either room of a pair can ask the other an arrival; an end that
  answers gates lets one all the same. It needs this
  machine by name and nothing else, and says no more of its start
  than a carry does but the fence it declares, whether it starts
  strict and its mark as the person's carry, which go on as they
  were said, whichever key proved the room, for this machine's
  node to judge as it does any start relayed to it: the word that
  lets it is its maker's. Whether it may cost isn't held either: the
  person's carry says so as it names a machine, and this end takes
  that back from each start it hands on. It is asked under a name,
  so one asked again under it joins its start. And the end that
  made this machine told of a carry of that quest from that room
  to this machine, ordered no more than an hour before and no more
  than five minutes ahead of this machine's clock, and ordered as
  the arrival says: by the person where it names nobody, else by
  the cell it names for the reason it gives. That is read from the
  carries kept here with the mark `maker` (see `Carries` above)
  that the machine kept as the one that made this told (see A
  Shared Quest), so a line so marked of any other end lets
  nothing; where no machine is kept as that, or the link shares
  no quests and so reads none, the start is refused. They are
  records in this machine's state, so whatever can write there as
  its node's account can write such a line. A told carry is
  matched by its quest and machines, not by its session: which
  sessions arrive is the leaving room's word, as their files are,
  so how many start on one told carry is the two nodes' to bound,
  not this rule's. Such a start is handed to this machine's node
  as one relayed from that room, and the log names the room that
  asked and the end whose word let it. Before it is, this end
  marks that quest as taken from that
  room for a carry (see A Shared Quest), so that room's handover
  of it crosses their own link. The mark is made
  again at each such start let, so within the told carry's hour
  the room's ask puts back one taken away, and it stands though
  the start then fails. One that
  misses any of these, or whose mark can't be made, is refused
  saying which, and none is started narrower.
  A carry is told only by
  a node that runs, so with
  the machine that made two rooms asleep no new carry between them
  starts, while one told before it slept still arrives within its
  hour. Any other start is taken of a sibling only where a pinned
  key proved it: the key its link came in by, or, where
  this room dialled it, the host key SSH held the far end to over a
  line of this room's SSH file, since of two rooms one dials and the
  other has no key that came in to go by. Such a start goes whole to
  the room's node as one relayed from a proven machine, so the fence
  it declares is weighed there as that machine's word, and never as
  the person's carry; it is pinned to that room, which makes no
  machine for it. That node takes it as an agent's start whichever
  room dialled: stopped where the person stopped agents' starts,
  counted and limited, and strict but where the room keeps a proven
  relay's agent fence (above). The dialled half proves a place and
  not a name: the name is the one that line's far end first said,
  held to its line after, and SSH holds a far end to a told host key
  only as the options the node dials with say, which it neither sets
  nor checks. A line may be the word of whoever made the room, its
  host key told by the same hand, or be written from a way another
  machine passed on, with the address and host key of the one machine
  that way names. So the name a line's far end says is held, as its
  link opens, to the ways the node keeps (Discovery): the dialled
  half holds where the way kept under that name is at the address
  dialled, whatever other name's way is there too, and where no way
  is kept under that name or at that address, the line being then
  its writer's word alone. Where a way kept says otherwise, the
  name's at another address or, the name having none, another
  name's at that one, or the name's way can't be taken, the far end
  is a sibling nothing proved, and the node's log says which, and
  again where that changes, four times a link and once more to say
  it is said no more. It is linked on under the name it said,
  but no way it says over that link is kept while it is so, since
  its own word of its way would prove it at its next dial. So
  nothing it says can mend the ways, and it is judged again over the
  same link: at each look where the folder of ways has changed, or
  had within two seconds of the last judging or reads changed ahead
  of the clock, and once a minute where it hasn't, as a way lapses
  by its time alone. Once the ways
  kept say nothing against it, it is the machine its line reaches
  from then, as the log says, and ways cross, those it said while
  unheld, each machine's way as it last said it, its own first,
  heard then as if said then: a room given an address
  a room gone within the day held is a sibling proven once its own
  way is kept. A far end held is never judged again, so a way passed
  on since proves nothing against it. A sibling that says a wrong
  way first under a name none is kept for so holds unproven here,
  from its link's next opening until a day after that way was last
  said, that name's machine, and any machine no way is kept for that
  a line reaches at the address it said. Being judged again gives it
  no more than a way kept does (Discovery). A way a day unsaid is
  none kept, and another name's way
  that can't be taken is passed over as at no address. An address is
  held by its numbers, so a line that names a host by name is at no
  way's address: one to a machine that says a way of its own names
  that machine by its numbers, or its far end reads unproven from
  the dial after that way is kept. Only a line of that file is held
  so. A dial by a provider's program, as a home's of a room it made,
  and one by the node's own `--ssh` are held to no way, and ways
  cross them as they did. An end that answers gates for
  its workers, as only one its node dialled does, answers a sibling
  by them alone but for the arrival of a carry its maker told of
  (above), so a link that came in to a room takes a sibling's
  start whole whatever gates that room answers. A sibling no
  pinned key proved is refused its start, told that, and a start
  that opens as an arrival is weighed as an arrival alone. A run
  is weighed as a sibling's once each machine has said it declares
  itself a worker, and taken where all of this holds. A pinned key
  proved the sibling, as for its start: the key its link came in
  by proves its name, and this node's dial of a line of its SSH
  file proves the place reached and no name, so there the name
  the record below is read under is the far end's own first
  word. The run is an agent's, or
  says nobody: never the person's, nor one they asked. It needs
  nothing of a machine, or this one by name, prefers and tolerates
  nothing, and names no folder; whether it `may_wait` and how long
  it `lasts` go on as said. And it names a quest that the
  machine kept as having made this one said that sibling was
  given, the record `siblings/<machine>/<quest>/given` (see A
  Shared Quest): its maker's word, never the asking room's, and
  not the wider word that the sibling reaches the quest. Where no
  such record is kept, or the link shares no quests, none is
  taken. Such a run is handed to this machine's node as a strictly
  fenced agent's whatever fence it said, declaring none, pinned to
  this machine, its `from` the sibling and its quest as said, and
  marked `proven`, by which a node can tell it from any other run
  asked from another machine; the log names the room, the quest
  and how the command begins as the run is handed on, whatever
  the node then answers. One that misses any of these is
  refused saying which, a record that can't be read said only as
  that with the fault in the log, and none is run narrower. A
  node that keeps which machine made it takes the mark only of a
  link's end. Where a person works that is an asker it judges the
  person's. Where none does, as a node started `--unattended`
  says, it runs nothing asked from another machine but the one
  that made it (frame 15) and a run so marked, and believes the
  mark only of an asker that speaks for a link, where sessions
  run as an account of their own, as it believes that its maker
  asked, and on no looser reading of which machine made it,
  saying which of these held where one did. Either holds the
  run to more. One that names a folder or no quest, is said
  asked by the person, needs other of a machine than that it is
  this one, prefers or tolerates anything of one, or declares a
  fence runs nothing, and none is mended to fit. Its quest
  counts on the word of the end that let it, which held the room
  to its maker's word, where this machine shares that quest
  itself, not aside and not only as one above another: no
  exchange writes a room beside into a quest's ledger. It begins
  in the scratch of that quest, `<scratch>/<quest>/tmp`, which it
  is told as its temporary folder, and nowhere where the quest
  doesn't count, keeps no scratch there, or the folder the run
  entered proves another than that one. Four go at once for one
  room and eight for all the rooms beside, counted apart from
  what is asked on that machine, and one past either is refused;
  a run keeps its place until nothing of the process group its
  node started is left. And one that says more than 16 MiB on
  its two outputs together, or goes two hours, is stopped and
  its asker told which as its end, as it is stopped once its link
  drops. What it started and left going in that group is killed
  as the process the node started ends, whether or not it holds
  the run's outputs still; what left the group is its fence's to
  end. What of the group the node's account may not signal, as
  another account's, is not killed: it is waited out, its place
  kept. The dead no parent reaps keep a place ten seconds past
  the kill at most, twenty past the word to stop.
  Either end asks a run (frame 15), so each of
  two rooms asks the other, whichever dialled. One end is taken of
  a sibling: of a start, for the
  cell the asking node's book names its starter (frame 18,
  `{"Starter": address}`), where a pinned key proved the sibling by
  either proof its whole start goes by and this end answers no
  gates. It is handed to this machine's node as a starter's end
  from that room, and that node ends the hold only where its own
  book let the start go ahead as relayed from that room, so a room
  ends on its sibling only what it began there. Each steer and
  update is refused as before, and so is an end for the person, or
  for an ended starter's orchestrator, and any end of a sibling
  nothing proved, of a worker by its way in, or of one an end
  answering gates hears.
  What such an end
  tells the other still goes by
  the way in. All of it goes by what each end says of itself, so it
  holds between two machines that keep to it and binds none that
  says otherwise, as a way in does. An end that says its machine
  with nothing declared yet, as one whose node is slow to answer
  does, has its words taken as a peer's until it says what it
  declares, a hold, a pivot and a word to the whole machine among
  them: it may be the machine a hold must come from, and a word
  dropped is lost where an ask refused is asked again. What it asks
  meanwhile, a start, a steer, an update, a build to take, a carry,
  an end or a run, is refused by a machine that declares itself a
  worker and that it didn't make, as a worker's ask is, naming it
  and saying it has yet to say what it declares, whether or not it
  has spoken of a quest since: it may be a worker, and a room is
  asked nothing by one that may be a sibling and has yet to say so.
  A start is refused whole, the gates that machine answers its
  workers among it. The talks it asks to
  follow, said once as a link opens, wait: they are followed once it
  declares itself no worker, and let go where it declares itself
  one. The end that made a worker is refused nothing by this, nor is
  any end by a machine whose own node has yet to say what it
  declares, which doesn't know itself a worker. An end
  whose own node has yet to answer hears a declared worker as one, a
  lasting machine's end too, and what it refused or let go by then
  isn't asked for again on that link. Two of the person's own
  machines that each declare themselves workers are held to it as
  two rooms are. And a session left out of the count above is told
  to no worker, so its word to one waits there and is let go, though
  through a home linked to both it still crosses. A session a
  link ends, a stub
  or not, has its presence file removed and is kept for a week in the
  node's claims folder as `<machine>.gone`, one JSON object written
  whole, keyed by session id: `{"<session>": {"at": MILLIS, "presence":
  BODY}}`, its presence as its machine last wrote it. A harness reads it
  to tell a session gone from one never told, and its shape changes
  only as this protocol does. Where the claims folder holds
  `.gone-told`, a link to a folder, each such file is written
  there too as a session of that machine is let go, whole and for
  its group to read (mode 0640), by the node and by a link that
  runs apart from it alike: where the claims are the node's
  account's alone, as on a room, a session reads them from that
  folder. Whoever makes the machine makes the folder and the
  link, since who may read there is theirs to say: on Linux a
  file takes its folder's group only where the folder is setgid,
  so the folder is made so (mode 2750) with the group that reads.
  The node writes there only while the folder is its own
  account's and no other may write in it, and one it can't write
  to, or a file it can't, is said in its log and is in the way of
  nothing. Each machine's file the folder lacks, or holds a copy
  of that is behind the claims' (another size, or written before
  it), is written with the next. So a folder made anew holds them
  all once one more session is let go, and none until then, and
  a copy a failed write left short is mended by the next session
  let go, whichever machine's. A stub ends
  when its session does, or once the link that carried its session
  has been down 20 seconds, as long as a worker's word of an end is
  held above: a stub told stands through a shorter drop, as a
  worker's node replaced as it runs makes, so its session neither
  ends nor begins again at the machines told of it. Where a link is
  let in with that machine before the stub has ended, the stub
  stands 22 seconds from then instead: the hold this node began at
  that link's `Have`, and two looks more, so a session that returns
  inside that hold stands wherever its stub was told, and one that
  doesn't ends there as its record goes here. A link let in past
  the first 20 seconds counts as let in at their end, so no stub
  stands more than 42 seconds from the drop, however often its
  machine links again without saying its sessions. A link let in
  once the stub has ended
  still has its sessions end and begin again where their stubs were
  told, and so has a session this node holds past its hold, a word
  of it waiting to be judged. A mark of being out of reach dated
  more than a second
  ahead of this node's clock stands for nothing, and where two
  machines carry one session, one of them out of reach, the stub
  told is of the one a link carries. A machine linked while the
  link is down is told no stub of the session until its presence
  comes again, and a session that went with its machine reads as
  living that much longer where its stub was told. A node says in
  its log how many sessions a link is told ended so. What is said to
  a stub
  crosses this node, judged as ever, and waits here for the link
  where none carries its session. Stubs come from what the link's
  own store holds, so only sessions of this realm cross, and no flow
  between realms widens. A link's far end that is a worker telling of
  a session as `relayedFrom` anywhere is a word it can't say, dropped,
  and no node tells a stub again, so a stub is one hop. Where a
  machine is told a stub of a session and links that session's own
  machine too, that machine's own word is the one kept, whichever
  came first. It takes the place of a stub that names it, and the
  leases held with the stub are let go first. A stub that names the
  machine whose word is held waits behind it, in reach or out of it:
  the link that told it holds it and puts it again as the store's
  presences move, so it lands once that word is let go, and the log
  is told nothing of its wait. One refused outright after it waited,
  its session come to be held under a third machine, is said once.
  A worker that speaks for a session a stub names as living on its
  machine takes no other session's name by it, the stub being a
  node's word of that very session; nor does a word of the worker's
  signed with that session's name, which waits for the worker's own
  word of the session as one between its presences does. A session
  of this machine's own that says `relayedFrom` is no stub. A stub
  that gave way isn't held, even among those that wait, so where its
  machine's word is let go before the stub is told again, as it is
  when it changes or its link opens again, nothing stands for the
  session until it is. While the machine's word is held, in reach or
  out of it, the session is reached by that machine's own link
  alone: one whose link dropped reads as out of reach here though
  the node that told the stub still reaches it. Most often that word
  is let go by the session ending, and the stub that waited then
  stands for it until its teller says the end too. A machine that
  dials this node, rather than being dialled by it, runs its own end
  and is told none. The name it
  first says hello as is the one it
  is held to: a redial of the same place saying another is refused.
  A first name the node's store already knows, as a machine that
  said what it is, as one a session held there runs on or as one a
  stub says a session lives on, is refused with nothing kept where
  another way in keeps that name, since a machine new to its way in
  would else be let in as that one, to speak for its sessions and,
  as a worker, to take the place of stubs of them; so is a known
  name said over a way that keeps others and not it. Only a way in
  that reached that machine before says its name again, by its
  program's file name and its place, which a way named ahead keeps
  as well: two of a node's ways by one program and place so reach
  one machine, and the second gives way as above. A way keeps each
  name first said over it, the eight said last: two programs of one
  file name at one place, or a place given out again, so say each
  of their machines' names again once the node has started again.
  The names are kept by the way's words, so any of a node's ways by
  that file name and place may say any of them, and of two such
  programs each far end may say the other's machine's name.
  A kept name goes as the ninth said longest ago, though its link
  may have stood since, and with a machine this node made as that
  leaves the realm's machines, let go: the way it was dialled by
  forgets its name and keeps what else it reached, and a way that
  keeps none after keeps no file. The name is kept on, as one this
  node let go, under words that are no way in's, in a file as a
  way's names are: a known name no way keeps would be the first
  way's that keeps none, the old place among them. So it is another
  way's to each way in that says it but a line of `--ssh-file`,
  past the node's starting again and under a build from before
  this, until the node next books a make of that name. A name no
  machine said it is, as that of a make that never linked, is
  refused so too where another way is read to keep it, as let go
  or from its booking; where a way can't be read it is let in, as
  a new name is. That
  make is kept by the way it is dialled by from its booking, ahead
  of its first hello, and the name is then let go no more. A newer
  make of the name standing as the old one ends is dialled at
  another place, so its own way keeps it and the old place, given
  out again, is refused that name; the name is kept as let go
  beside it all the same, since that a make is booked doesn't say
  its way keeps the name, and its own dial is let in by the name it
  was made under. A name let go under a build from before this
  stays its way's, until eight said after take it away. A way that
  said the name since the node started, as a links file's line for
  a machine its provider made, is let in by it still until the
  node starts again, and keeps it no more: a name a way keeps no
  more that another way keeps, or may where one can't be read,
  isn't written back under it, whether that is the name's keeping
  as let go or the way of a machine made since under it. A make's
  own dial is held to the same, so one whose name couldn't be kept
  as it was booked, while another way kept it as one let go is
  kept, is kept by its way only once the node starts again. One
  dialled
  again, as by a node
  started again while its book keeps it standing, is kept anew by
  the name its provider said. Where the name can't be kept as let
  go, or the way's file can't be read, as its machine is let go,
  its way keeps it still and the log says so. Nothing else takes a
  kept name away, so
  what a place reaches later may say a name kept under it. A build that
  kept one name reads a way's two or more as none. A way's names
  are a file of the node's `claims` folder, named by a hash of the
  way's words and ending `.way`, that holds one name or a list of
  them, the one said last coming last. Where that file can't be
  opened or read, a known name is refused over its way, the node's
  log naming the file, and it is left for a hand to mend rather
  than written over. While any way's file stands unread, a known
  name no way is read to keep is refused over every way that
  doesn't keep it, the log naming the file, since the unread one
  may keep it. Where the `claims` folder itself can't be listed, a
  name known by a session or a stub is refused so too, and so is
  a machine known only by its own word there: its record is asked
  for by its name, not found in a listing, so one that doesn't
  read is a machine's all the same, and where even that can't be
  told the name is held known. A name no presence read names,
  while a reading of presence came up short or read a file still
  there as none, as one shut to the node's account or cut short
  is, may be one a session or a stub names: it is refused over a
  way where another way keeps it or a way's file stands unread,
  which one cause, as a want of descriptors, may bring with the
  short reading, and is else let in as a name new to the node is,
  whatever else its way keeps, since a reading may stay short for
  as long as its folder fails and a name no way keeps is nobody's
  to lose. So a name a session left unread does name, which no
  way keeps, is let in over a way that keeps another, where read
  known it is refused. A file cut short is left out until it is
  written anew or taken away. The node never takes it away, and
  writes it anew only as the machine its session runs on says
  that presence again, so a new name is refused past an unread
  way for as long as both stand. No machine's word brings that
  about: a presence said of more than a mebibyte as this node
  would write it, by a link or by a worker's socket, isn't
  written, which keeps each far under the 8 MiB a file of the
  mesh's is read to whatever marks the node writes into it, and
  one whose body reads and says no session's facts leaves nothing
  out. Taken away, a way's
  file leaves the way keeping none, so the first
  known name said over it is taken and each other it reached is
  refused until the list is written back. One that reads and holds
  neither a name nor a list is a way that keeps none, and is
  written over. A known name no way
  keeps is pinned over a way that keeps none, and kept, which the
  node's log says the once: its machine may have linked last with a
  build that kept no names, so the first way to say it is taken for
  that machine's, and it is no other way's from then on. A machine
  whose way in changes either, or a second way to it by another
  program or place, is refused at each dial, as the node's log
  says, for as long as the store knows its name and a way keeps it;
  the far end of a second way has by then heard this node's hello,
  and takes the standing link over each time. A line of
  `--ssh-file` is held to none of this: its far end is proven by
  its host key.
  Either way, the far `mycelium link` looks each minute at
  the `mycelium` its search path names, and once that is another build
  than the one it runs, as after its machine's configuration changes,
  it ends, so its dialler starts the new one. What a search path
  names may be a program that starts another build, as a room's
  starts the one its node took once that take has proved itself: read
  alone, such a path names another build than any end there runs, and
  each end would end a minute in, each time it was dialled. So before
  it ends, the end asks that program which build an end started now
  would run as, `mycelium ssh --runs`, which prints the path of the
  build it is and does nothing else, and it stands for as long as the
  answer is the build it runs. It asks at each look where its path
  names another build, and at none where it names its own, giving the
  program its search path, home, user, login name and shell and
  nothing else of its environment, and ten seconds at most, reading
  no more of its answer than a path is long. Where the program says
  another build, or says nothing, as a build from before the word
  does, the end ends as it did before the word, its log saying where
  it wasn't told and why: a program that couldn't be started, was
  still running when its time ended, wrote too much or no whole path,
  ended in failure with its code, which is 64 from a build from before
  the word, was ended by a signal, or whose answer couldn't be read.
  An end whose search path names its own build's folder first,
  however that build came to be started, sees none installed after
  it and asks nothing, as before the word: what a
  machine starts its ends with is what lets them follow a take. A
  refused link isn't dialled again until its record in the node's
  `refused/` folder is removed, which the node's log names, so no
  retry of ours shows the other machine a failed login. A node given
  `--refused-again-after SECS`, as a room's is, since its links go only
  to rooms whose keys are let in as each is made, dials it once more
  when the record has stood that long, timed from when it was written,
  and again after each try refused, saying so in its log; the record
  stays until a try is let in.
- **Discovery** (`link::discovery::Discovery`): which machines to link
  with, as they are found. Today, a list given to the node.
  A node told its machine's own way (`--way FILE`: one line, `NAME
  ADDRESS KIND KEY KIND KEY`, its name, the address it is dialled at
  in numbers, then the key its links are let in by and the key its
  host answers with, each as SSH writes a key's kind and the key)
  reads it every 30 seconds, refused as a vias file is and where it
  names another machine than its own. It keeps a way for each other
  machine as a file under that machine's name in `ways/` in
  mycelium's folder: a line `# heard from NAME at TIME`, the machine
  it heard it from and when the way's own machine said it, over the
  way's line. A way stands a day from that time, and then its file is
  removed. One said from more than an hour ahead of this node's
  clock, one that isn't six words of those shapes with one space
  between each, and one naming another machine than its file does are
  passed over, as the node's log says the once. A way's file is read
  within 4,096 bytes, so no way longer than that with its line of who
  it was heard from is written: a link that hears one says in its log
  that it can't be kept. Told `--ways FILE`,
  the node writes there every way it holds, its own and at most 255
  more, the first by name where more are kept, each under its line of
  who it was heard from: whole, and again only where the ways or who
  they were heard from changed, so a time there may be older than the
  one kept. The node dials none of them and lets none in: what keeps
  the machine's links and its let-in keys reads the file and judges
  each way itself. The node goes by them only to hold what a line of
  its SSH file reached to the name it says (A Link). The node keeps
  its own way there too, under its own name and written again every
  ten minutes, and each of its
  links says the ways held there to the machine it reaches and keeps
  those that machine says, by the rules of a `Ways` frame, above. So
  a machine that can't reach the one that made it still hears of a
  machine made since, from any other that heard of it, and that one
  hears of it. A new machine's first word is still its maker's,
  which alone links it as it is made: nothing here has one room make
  another. What the rules don't hold: a machine that passes ways on
  can keep one alive whose machine is gone, by saying a later time
  for it, and can be the first to say a way under a name no machine
  holds, or one that lapsed, which is then kept as heard from it
  until it lapses; and the key a way lets in is bound to no address
  by this, so what reads the file binds it.
- **Membership** (`link::membership::Membership`): which machines to admit,
  and whether the far end is proven to be the machine it says. Today, a
  realm: any machine of the same realm speaking the same version, never
  the machine itself, proven only when a pinned key let the link in. A
  machine refused says why, naming both versions and which machine to
  update when they differ, and the node keeps it until a link is
  admitted, so `health` gives it as the link's why.

  A machine can be held off for a while as well, so two rooms can
  show they carry a line with their home out of the path without
  anyone stopping a node. `mycelium hold-off MACHINE --minutes N`
  writes the time the hold ends, to the second as RFC 3339 says it
  and N at most 30, to the file `held-off/MACHINE` in the folder its
  machine's node says it keeps as its own (`Keeps`, The Socket), and
  says it: `osprey is held off until 2026-12-05T20:25:03Z`. Until
  then every membership on that machine, its node's and each dialled
  end's, refuses that machine's hello as `osprey is held off until
  TIME by a word said on kestrel (mycelium hold-off)`, kept and given
  by `health` as any refusal's why. A link that stands as its other
  end's machine is held off, whichever end dialled it, looks every
  two seconds and ends with the same words, leaving as any link that
  ends does: the machine held off reads out of reach from then, and
  its sessions with it. A dialled end that ends so, or that refused
  the hello so, says nothing more to its other end, which reads that
  as the link's end and hangs up; what the end was asked before then
  is finished before its process ends, as at any end of a link.
  Said again while a hold stands, the word names the time
  that stood and sets the new one from now, so none reaches further
  than 30 minutes from the last word; `--end` or `--minutes 0` takes
  the file away and names the time that stood. A time that has passed,
  that doesn't read, or that is further off than 30 minutes holds
  nothing, so a hold ends by itself through any restart and no file
  written there by hand holds longer than a word could. Nothing else
  changes: the machine's sessions run on, its links with every other
  machine stand, and the machine held off dials again as after any
  refusal, from 2 seconds doubling to a minute, and is admitted at
  the first dial past the time. Four limits.
  The far machine isn't told why: an end that hangs up so says its
  words only once its other end has let go, so that machine's log
  says a link ended and its `health` that the link is down, and the
  words are read on the machine that said the hold alone. An end
  says its own hello before it hears
  the other's, so the machine held off hears a hello at each dial and
  takes each for a link that stood and dropped at once. The word
  asks nothing of who says it: whoever may write the node's own
  folder holds a machine off, which on a room is the node's account
  alone and on a person's machine is every unfenced process of
  theirs. And no record but the refusals kept
  says a hold was set or lifted.

  A node says where it reads its holds, as `holds` in the answer
  that says its folders, and the word says a line in error after
  its own, ending well all the same, when that isn't the folder it
  kept the hold in; two folders are one where they resolve to one,
  every link followed. A node that says none may still read them, as
  one started by a build from before it said so does, so the line
  claims no more: `this machine's node doesn't say it reads holds,
  as one started by an older build doesn't: if it is from before
  holds were read, the links it runs itself stand and are admitted
  until it is started again`. A node that says another folder, as
  when the word is told a `--state` that isn't its node's, leaves
  the hold to an end told that folder, since each dialled end keeps
  its node's: `this machine's node reads its holds in X, not in Y
  where this one is kept: no link reads it but an end told that
  folder`. Lifting a hold, the word says only of the second: `this
  machine's node reads its holds in X, not in Y: a hold kept there
  stands`.

## A Shared Quest

`mycelium share QEST-...` shares a quest from this machine, and each link
carries it from its next look. The line it prints says so, and where
it lists a folder of the quest's scratch, that a worker given the
quest only to read is sent none of its scratch unasked. A quest is
shared while its ledger,
`~/.local/state/mycelium/shared/<QUEST>.json`, says so; the ledger keeps
each file's version, counted per machine, and its content's hash.
`mycelium unshare QEST-...` stops a share at once, with no node restart:
it takes the ledger away, and each file a machine asks is judged as it
asks, so nothing more of the quest is sent and a crossing begun stops at
its next piece. With `--from MACHINE`, only that worker is given it no
more, as its mark in `given` goes. Nothing is deleted at either end, and
sharing it again starts it again. A quest a person unshares stays
unshared on that machine, which keeps a mark of it,
`shared/<QUEST>.unshared`: a machine still sharing the quest doesn't
share it there again, which the node's log says once a link, until
`mycelium share` names it there or a carry from that machine shares
it, which lifts the mark, as `mycelium share` does even where the
quest's record isn't on that machine and it shares nothing. A carry
to that machine lifts no mark: what it hands over of the quest waits
at the machine it left until the quest is shared there by name. The
mark holds the quest's ledger as
it stood, and a share by name starts from it again: each file there
at the hash and version it had, so one changed there while the quest
was unshared is newer than what any machine holds of it and crosses,
and the scratch folders and clones it shared, so none is moved aside
as new. Its README starts from what its share last stopped at,
which is newer than the mark's where the quest was shared since as
one above. A file taken away there meanwhile, its README too, is left
out, so it is no deletion to the machines sharing the quest and comes
back from one that holds it, and one written at its path after starts
at nothing, so a machine's older copy stands over it; what the other
machines held is said by each again. A mark that holds something no
ledger can be read from is said by whatever shares the quest, the
command to the person or the node in its log for a carry it runs, and
the share starts every file at nothing. A mark that can't be read for
now, as a fault of the disk leaves it, stays: the share is refused,
saying why and naming the mark, and starts from the mark once it can
be read. Where the quest's record is there, the mark is lifted only
once the ledger started from it is written: a share whose ledger
can't be written is refused and leaves the mark with what it holds,
and one cut short between the two, or whose mark can't be taken
away, leaves both, which a link's next look ends as it does a stop
cut short, so the quest is to be shared there by name once more.
Neither write is synced to the disk first, so a machine that loses
power between them may still keep neither.

A ledger the stop left behind that is no quest above's, as one cut
short between its mark and the ledger's going leaves, is ended at a
link's next look, which the log says, the mark holding it from then.
A file of the quest asked for or waiting its turn before the person
stopped it may still be written before that look, and nothing else
of it is taken. What the other end said it holds of the quest while
the mark stands is kept by the link, whether the quest is untaken or
shared as one above, up to 10,000 files, one past them left out
unsaid, and while the other end names the quest, and heard at the
first look after the mark is lifted, where a quest not shared here
yet is taken up as that end shares it, and the scratch folders that
end names that the quest's ledger doesn't. So a link made while the
mark stood brings what was kept of that end's as the mark lifts, and
one that stood through the stop brings what that end said since,
the rest as it is said again: as a file changes there or the link
is made again.

Two things don't lift the mark. A quest under it shared there shares
its README alone, as any quest above one, and leaves it marked, and
marked it carries its README alone even where the other end shares
it by name; a machine naming it as the quest above one it shares has
it taken up so only where the marked machine holds no record of it,
since one there would be moved aside for that machine's README. And
a share one machine stops by itself, as of a quest ended or one
above with none under it left, leaves no mark, so that one is shared
there again as another machine shares it anew. `unshare --from`
leaves no mark either.

The quest's record crosses: its README, journey, log, documents and
attachments, never a lock, a staging file or a copy kept beside. Of its
scratch, only the folders named cross, as `mycelium share QEST-...
--scratch notes` names `notes`, since a scratch can hold gigabytes of
clones and data. A folder holding more than 10,000 files or 4 GiB, or a
file over 512 MiB, is refused when named, and so are `tmp/` and build
output. Within a named folder, hidden files, links, `target/` and
`node_modules/` stay home, and below a quest's record or scratch folder
the node follows no link it finds as it reads or writes a file, whether
the file is one or a folder it is in: such a file reads as absent, and a
write to one is refused. The node checks each path as it comes to it, so
a link a process on this machine makes between that check and the read
or write isn't caught. A folder once named stays shared. The
scratch's `handover/` crosses whenever it is there as the quest is
shared, named or not, under the same limits, since a carry or a spawn
leaves there what the other machine needs to start; a worker given
the quest only to read is sent none of it, nor of any folder named,
as said below. A worker is sent no
scratch file over 16 MiB but one a carry it may yet need names: a file
in `handover/<machine>/` that a done file beside it,
`<session>.done.json`, says is its session's file or the bundle or patch
of one of its trees, unless `<session>.started` beside it, of at most
1,024 bytes and no older than that done file, names in its second line
a machine other than the worker, by the name it goes by in the realm,
and in its third the hash of that done file as this end holds it. A
handover keeps every carry made through it; a mark is made before the
session arriving has read its bundle, so one naming the worker
withholds nothing from it; a session carried again writes its done file
afresh, which the mark of its start before is older than and names no
longer; and a mark of one line, naming no machine, withholds nothing,
as does one this end's ledger doesn't hold or one that isn't a plain
file of that length as it is read, which is without waiting or
following a link, so a pipe under a mark's name holds nothing. A
worker is also
sent one it holds as this end does: one it said it holds, or a gate's
bundle it sent here, which the node enters as held by it once a look
finds the file, since the worker's own word of it came before this end
held it. A gate's request or bundle, or a lend's request, taken on a
link that ended before a look found it is entered so on the next,
once the worker says again that it holds it, and said held at the
look after, unless this end's ledger holds the file under another
hash than the worker says. A done file over 1 MiB, or one that isn't
JSON, names nothing, nor does one that isn't a plain file of 1 MiB
or less as it is read for what it names, which is as a mark is
read, so a pipe under a done file's name holds no ask for a file
beside it. An ask for the pipe itself, under the done file's own
name, is read by that name still. One
withheld so is said once in the node's log for as long as it is,
with each done file beside it that names nothing and why, and once
more when it is withheld no longer; it is never said to the worker
nor sent it for a
`Want`, and is said to it once a carry names it, which is judged as a
done file or a start's mark beside it is written or the link starts
again, or once the worker asks for it by name. One said to a worker
before its carry's start elsewhere was
marked is judged again as a look finds the mark's words changed, and
withheld from then: what the worker asks of it is answered nothing
for as long as it is withheld. A mark written again with the words it
had is found by no look, so a file said since it was first written is
still not sent when asked, but with no line in the log. The mark's
and the done file's times are this machine's own, so on a machine
the handover crossed to they are when each arrived. A worker's
`Name` of a path in the scratch that the link carries, a file there
or not, has that file said to it and sent whatever its size while the
link stands, which the node's log says with the worker and the file.
A worker's `Want` naming no `at` of any file over 16 MiB, named or
not, is answered from its first piece, so none but the record's own
`.md` and `.log` text, which is read whole for each piece as its
places are made portable, is read whole to be sent. A file crossing
in pieces is still read whole to be hashed: as it starts to cross,
at most twice a minute while its size and time stand, and at each
`Want` of it while they change. A worker older than `at`, if one is
linked, is so sent a `Piece` of such a file where it was sent the
file whole.
At most 16 paths a link are named so, and one named again is said
again at the next look. One the link doesn't carry, a file of a quest
shared only for those under it among them, one of a gate's
that no worker is sent, one of a quest the worker wasn't given, and
one past the 16 are refused in the log, 16 lines a link at most, and
nothing is said back to the worker. The ask is the link's alone: a
link made again withholds the file until it is named again, unless
the worker has said it holds the file as this end does, which it can
say once it was named, having the file or not. A wait for the worker
still names it `withheld` while it crosses, unless it is of the
scratch of a quest the worker was given only to read, which a wait
for it leaves out uncounted and unnamed. A file within a git clone
under a shared folder or among the record's attachments, or in a
shared folder that is one, is sent no end for a `Want`, and a `Name`
of one is refused as one the link doesn't carry: a clone crosses as
its remote and branch, so no look walks into one. No build sends a
`Name` yet. Sharing a quest
shares each quest above it too, up its README's `parent` while each is
on this machine, so a session on the other machine can tell what
orchestrates it. One shared only so carries its `README.md` alone, none
of its attachments, journey, other documents or scratch, and no
`Shares` names its scratch or clones; it carries its whole record once
either end shares it on its own. Nothing above is carried to a worker,
and an end is taken for one until its `Machine` frame declares it is
not, so an end that takes no facts, saying no `Machine` frame, is sent
none, and the node withholding logs so unless it links that end as a
worker. A hold lifted takes up what the other end said of its scratch
while withheld. One shared only so stops being shared, at both ends,
once no quest either end shares names it above and the other end
doesn't share it on its own; one shared on its own as well stays. Only
a quest shared in its own right keeps a quest above it, so parents
naming each other can't keep each other. A parent shared before ends
said `above` carries no mark, so it never stops.

A worker is served only the quests given to it, and nothing it writes
of one is taken, unless it was given to write: `mycelium share QEST-...
--to MACHINE --wait --write` marks it so in `given`, and sharing it
again to that machine without `--write` leaves it marked so, since a
share that says nothing of writing takes none back: `--read` in
`--write`'s place takes the writing back and leaves the quest to
read, and `mycelium unshare QEST-... --from MACHINE` takes the quest
back, writing and all. `--read` takes the writing back before it
shares the quest, so one refused or held up after has taken it back
all the same, and what the worker wrote that this machine hadn't
taken by then comes no longer. The share's answer says which stands,
as `writing`, and a share with neither flag that finds a machine
writing says on stderr that it leaves it so. A worker given a quest
to write so is given it whole, its scratch and each attachment with
its record, as a carried session starts from its handover. `--seat`
in `--write`'s place gives it a seat: its mark in `given` holds the
one line `seat`, ended as a line is, what it writes of the quest's
record is taken as a writer's is, and it is sent what a worker left
to read is, as the rest of this paragraph says of one, so a session
seated there to work the quest writes its record home and is sent
no handover. `--seat` is taken with none of `--write`, `--read` and
`--attachments`, and its mark is written over one that gave the
machine the attachments whole, which stderr says. A share that says
nothing of writing leaves a seat
as it leaves a writer, saying so on stderr, and `--read` takes its
writing back the same way. A machine given the quest whole stays
given so by a `--seat`, which never narrows a writing: stderr says
that it stands and that `--read` takes it back. `--write`, and a
carry of the quest to that machine, give a seat the rest: the mark
is written over where it stands, never empty between, a line on
stderr says the quest is given whole from then, and the worker is
said what stayed home at the next look that stands. A build from
before the seat's mark reads it as a reader's, takes nothing that
worker writes, and writes it empty at its next share to that
machine. A
worker given a quest, but not to write, reads it, and is sent
nothing of the quest's scratch, its handover or a folder named,
which holds the carries of the seats that write it and what they
work in, and no attachment larger than 256 KiB, the source's
`READER_LARGEST`: neither is said at a look nor sent for a `Want`.
It is told in `Shares` the folders named, so a file it asks for by
name has a shared folder to land in, and none of the clones in
them, so it makes none. Three such files are sent it all the same:
a gate's or a lend's result, since its ask waits on it; a scratch
file it asked for by `Name`; and one it has said it holds as this
end does, as it does the request and the bundle of a gate it
asked. So what stays home is what it is sent unasked, and no bound
on what a worker given the quest may read. A share with `--to`
whose answer lists a scratch folder as shared, named by it or by
an earlier share, or the handover, and whose machine only reads
the quest as it answers, says on stderr once the answer is printed
what that machine is left without: of one this machine's node
reached as a worker, that it is sent nothing of the scratch
unasked and the folders listed stay here; of one a link reaches
that is no worker, nothing, since it is sent the scratch whatever
its mark; and where the node says neither or doesn't answer, what
a worker would be left without. It says too that `--write` sends
a worker the scratch and takes home what it writes of the record.
Of a machine given a seat it says the same, as a seat, and that
`--write` sends the scratch as well.
A share refused, or of a quest stopped or ended, says none of it.
A file of over 16 MiB
that stays home so is judged by this rule alone, and the log says
nothing of its size. The node's log says how many of a quest's files
stay home and their bytes in all at the first look that leaves one
home, and nothing of those that join them later, until the link
ends, says the quest to that worker no longer, or has said them to
it, given the quest to write, or given its attachments where those
were all that stayed. Of a worker given a seat the line says so,
in place of that it only reads. Given the quest to write, as a carry
and a lane's start give a seat its own quest, the worker is said
each of them at the next look that stands, as any worker given it
to write is, so one of over 16 MiB that no carry names is withheld
still; and with them each it asked for while it only read. Such an
ask is answered nothing, and the node's log says the first, naming
the file and the worker, and no other of the quest on that link
until a look says the quest to that worker no longer or has said it
what stays home so. What it held of them before is kept up no
longer, so an attachment that grows past the bound once it has
crossed is a stale copy there, unsaid and sent for no ask as the
rest are, and it is taken away only by a deletion here, which is
said to a reader as any other, sending nothing. An attachment that
shrinks to the bound is sent again. A reader whose mark in `given`
holds the one line `attachments`, ended as a line is, is given the
quest's attachments whole: each past the bound that stayed home is
said it at the next look that stands and sent when asked, as one
that changes is from then, and the scratch stays home all the same,
which is then all the log's line counts and names. That line is
said again at the first look that leaves a file home with the
attachments given where the last look that left one home had them
not, or the other way, as it names which kinds stay: given and
taken back with no look leaving a file home between, it is not
said again, unless the attachments were all that stayed. A look
reads once whether the attachments are given, so a mark written
as it runs can't split what that look leaves home. Whether the
quest is given to write it reads apart, before, so a mark written
between the two is taken at that look as it stood at each, and at
the next as it stands. An ask is judged by the mark as it then
stands.
`share QUEST --to MACHINE --wait --read --attachments` writes that
mark once the quest is shared, and `--attachments` is taken with
`--read` alone, never with `--write`. Where the machine was given
the quest to write while that share waited to share it, as a carry
of the quest gives it, the share leaves that writing and writes no
mark of its own: a writer is sent the attachments all the same. It
reads the mark and then writes it, so a writing given between the
two is written over. A share to that machine that
says neither `--read` nor `--write` leaves the mark, as it leaves
writing. One with `--read` and no `--attachments` takes the
attachments back before it shares the quest, as it takes writing
back, so one refused after has taken them back all the same, and
they stay home from then as before. One that can't take them back
is refused, saying that they stay given and why. One with `--write`,
and a carry to that machine, writes the mark of writing over it, and
`--read` after that leaves a plain reader, the attachments not given
again.
They go with the quest by `unshare --from` too.
A build from before the mark reads it as a reader's, and writes it
empty at its next share to that machine. Of a quest given to write,
the files of its record the worker holds other than this machine's
copy are asked for whole, eight at a time and the
rest each in its turn as one comes, and nothing it sends unasked or
past 16 MiB is staged. No more than 10,000 of a quest's files wait
their turn, and one past that is asked once the worker says it again.
What a worker writes of a quest's record in all is bounded too, at
1 GiB a worker and a quest: the quest's ledger counts each file it
wrote, `written`, by worker and path, as the bytes this machine's
disk holds of it once written, a copy put beside under its own path,
a merged file as it then stands, a file written again once, and each
as 4 KiB at least and 4 KiB more for each folder its path names. A
file that would take the count past the bound isn't taken, those the
worker wrote that are on this machine no longer forgotten first and
the ledger kept so. The node's log says so once a link with the
file, and the quest's sessions are told once a link without its
name, which is the worker's word; from then nothing of the quest is
taken from that worker, whatever room there is, nor asked of it in
its turn, until the link is made again. The file refused as the quest
filled is waited on all the while, so a worker leaving is held, its
handover saying the quest is past what a worker may write here,
rather than let go with files only it holds. A worker's file at a
path longer than 512 bytes, or with a name in it longer than 128,
isn't taken either, so no write fails for its path's length with its
folders made and nothing counted: 512 is half what a Mac takes of a
whole path. One the worker says it holds is never asked for, and is
waited on as the file of a full quest is, until the worker says it
holds it no longer, no more than 10,000 of a quest on a link, those
past them neither asked for nor waited on; one that is only the copy
of this machine's the worker last held, changed here since, is no
file of the worker's, and is said newer as any is. The log names the
first of a quest on a link, and
the quest's sessions are told once a link, without its name. Neither
is waited on once the writing is taken back from the worker, nor once
the quest is shared here no longer, whatever stopped it, another
link's look or a person's unshare among them; a ledger that can't
be told to be there or not is waited on as one there. Where the
quest is shared here no longer and this link found the worker
waited on for it, as it refused a file or at a look since, the
node's log says that the worker is waited on no longer for what
was refused, with this link's count of those files, and that what
the worker holds of the quest that this machine didn't take stays
on that worker alone: after the stop's own line where this link
stops the quest, judged as it stops; or, where another stopped it,
at this link's next look or as the worker's hand-over is next
judged, whichever is first, so before the worker is let leave; and
so too where that stop took the writing back, as an ended quest's
does. It is said once until the wait stands again; not of a quest
this link found with its writing taken back while it was shared,
the worker let go then, of which nothing is said; not where the
worker has since removed or renamed every file refused of it; and
not while the quest's ledger can't be told to be there or not. The
count is one for a quest that filled, however many files the
worker wrote past it. This link keeps what it
refused, so a quest shared here again while the link lives is
waited on for it again. A file is judged by the
bytes that crossed and counted by what is written, so the count may
pass the bound by one file. The count goes with the ledger as the
share stops, and a gate's, a lend's and an outbox's files aren't
counted.
A worker names the hash each piece is staged under, so what it has
staged here is held to a bound: a first piece under another hash takes
the place of what was staged of its file, and with 16 of its files
staged in pieces, a gate's among them, each that no ask awaits now is
dropped as the next begins, which the node's log says: what a quest
stopped, a writing taken back, a gate's file refused or an ask lapsed
left. An ask lapsed whose pieces go so is made again from its start
in its turn, and what the worker sends of a file whose ask waits its
turn isn't taken, which the log says as that and not as sent unasked.
So a worker's pieces fill no more of this disk than 16
files, or as many as this machine asks of it at once, none of which is
ever turned away: 8 files of each quest given it to write, each gate's
file it says of a quest given it while this machine's gates name it,
and each outbox's file it says of one while the node's outbox list
names it. How many gates' files are asked at once has no bound yet,
an outbox's are held to the most its folder takes, and an ask of
either never lapses, so a worker the gates name can still have this
machine stage as many as it names.
One it says again while pieces of it are staged under another hash
changed there since, so it is asked again from its start, as a node's
is; with none staged, the ask already out brings it as it is, and
should that ask go unanswered, its answer lost or refused, the file is
asked again in its turn. One whose ask went unanswered is waited on
until the worker says it again, and no longer where it is then said
deleted, or as this machine holds it, or is outranked rather than
asked for. Once the writing is taken back, none is asked
or waited on any longer, nor of a quest the worker names no more; its
saying what it shares again, as it does each time that changes, lets
go nothing asked of a quest it still names. Whether one was built on
this machine's copy is judged by this machine's own record of the
copy the worker last said it held, never by the version it sends, and
of that version only the worker's own changes are kept. One built on
the copy as it stands is taken, landing as a file nobody may run,
whatever mode the worker says and whatever file it lands on: read and
written as the file it replaces was, and as any new file is where there
was none. One that is the copy of this machine's the worker last said it
held, this machine's having changed since, holds nothing new: it is
neither asked for nor put beside, and this machine's is said newer
where the worker's version isn't older already. That holds only while
the worker's version doesn't follow this machine's: one that does was
written on this machine's copy, a return to those bytes on purpose,
and is asked for as any change is. A copy of this machine's it sent
the worker since that one is read the same way: this machine keeps,
in the quest's ledger, the hash of each copy it sends a worker of a
file that worker may write, the last eight a file, one sent again
kept once as the one sent last, and drops those sent before the one
the worker says it holds, so a file written here twice before the
worker's word of the first write comes back isn't read as the
worker's writing. Such a copy that comes anyway, asked for under
another hash, is let be, even where this machine has gone back to
the copy the worker last said it held. A copy sent is read so only
while this machine's version has seen every change the worker says
it made itself: under one this machine hasn't seen, the worker went
back to those bytes on purpose, apart from this machine's writing,
and its copy is asked for as any is. Those hashes are this machine's
record alone, and go with the file once this machine holds it no
longer, and with the worker once the realm lets it go for good,
whether or not it ever said what it holds; what a worker says of its
version can only have a copy read as its writing, never as behind.
What this machine keeps of the copies a worker last said it held
goes with the worker then too, so a machine that later takes its
name starts with none. The bytes that worker wrote stay counted,
as the files do: they say a README is a worker's word, and count
against what a machine of that name may write.
A copy older than the eight is read as the worker's writing, as is
one a carry gave the worker rather than its own ask. One written
apart from this
machine's copy is read whole, and folds in where it only adds to it.
The worker's journey is merged by
entry against this machine's journey as the worker last said it held
it on this link, adding the worker's new entries and taking none of
this machine's out, so an entry taken out or reworded here since stays
as it is here. That copy is kept with the link: of a journey written
apart while no link stood, each end's entries are all kept, one taken
out here since among them. A journey whose text above its first entry
isn't this machine's, or that ends short of a line's end, isn't merged.
Its README is merged as two nodes' is, where only sessions and trees
differ and neither copy is past 256 KiB. Where a file isn't merged and
one copy only begins the other, both holding something, the longer
stands, which reads a copy cut short as one not yet appended to. A
merge that would make a file larger than 16 MiB isn't made. Where the
worker's copy adds nothing, this machine's stands, said in the node's
log, and is said again, newer than the worker's.
Anything else is put beside this machine's copy and said, never merged
in, though a copy already beside as it came, its places read as this
machine names them, is neither written nor said again. Whichever way
it settles, the version this machine then holds is newer than the
worker's by this machine's count and the worker's own, and it is said
to that worker over every count the worker said of the copy settled,
another machine's among them, none of which is entered or said to any
other machine. So the worker takes this machine's copy up whichever
end's name sorts first and whatever counts it holds, as one that took
the file from another of the person's machines holds a count this
machine lacks, and the two hold one copy; a worker whose name sorts
first settles its own end as a node does meanwhile, and may keep this
machine's copy beside its own. Each later version of that file is said
to the worker so too, for as long as the link stands, and so is each
of a file the worker said it holds as this machine does under a
version this machine's doesn't hold; a file the worker says again is
said so again only once that copy is settled, so nothing it wrote and
hasn't sent is said over. A version naming more than 16 machines, or
one by a name past 255 bytes, is said over no further. A file of a
quest the worker is given only to read, or one it may not write of a
quest it may, as its harness log and a scratch folder's are, held
other than as this machine holds it, is not said over yet, and stays
as it is on the worker. A copy this machine's stands over, said
again by the worker as it is, is answered with this machine's said
newer once more, and isn't asked for again on that link until the
worker has held this machine's copy or this machine's has changed: the
same bytes said after that are a change like any other. Its harness
log and a deletion are never taken, nor
anything of its scratch or clones, and the worker is kept apart from the
machines sharing the quest, so none of its runs reaches this machine's
trees. Each file taken, written over this machine's or merged into
it, is said in the node's log, with the worker that wrote it: `took
FILE of QUEST from WORKER, a worker given it to write`. One put
beside is said as that, with where it is, and never as taken: `put
FILE of QUEST from WORKER, a worker given it to write, beside this
machine's copy of it, as PATH`.

A quest a worker began is taken up, so what a lane on a room makes
reaches the machines this one shares with. One a worker names in
`Shares`, for the first time on a link, under an id shaped as a
quest's, of which this machine has no record and no ledger, is marked
in `given` as given to that worker to write, by the node itself, and
shared from here. Its
files then come as a worker's of any quest given to write do, each a
new file, and it is served on as any quest here is; the node's log
says once which worker began which. Only an end that is a worker by
its way in, or that declares itself one, begins a quest. One served
as a worker for speaking of a quest undeclared, as below, begins none
while that link stands, even once it declares itself a worker: the
mark is for good, and its node may yet answer that it is none. At most
64 quests one worker began
stand here at once, each marked in `begun` for good: one stands while
this machine shares it, and for a day after it was begun, so a worker
ending each it began begins no more for that. The next is refused and
said, and waits for the next link, as does one that couldn't be taken
up and one this machine comes not to know later on a link, since a
worker says a quest whole only when it is new to a link; others new
to the link are judged still. A quest this machine knows is refused
as ever: one whose record is here, shared or not, one this machine
gave that worker by a person's act, and one that worker began that
was taken up, which its mark in `begun` says for good, so one a
person here took back, stopped and took away stays away. Known is
judged on this machine
alone, so a worker that names the id of a quest another machine holds
unshared has that machine, served the quest from here, set its own
record aside in `before-share/` and take the worker's. That machine's
log says the move, where the copy lies and which machine it took the
quest from, though not that a worker began it, which this machine's
log alone says; nothing takes a copy set aside away. No gate or lend
is started, and no gate's file and no outbox file taken, of a quest a
worker began, since those run this machine's commands and such a quest
is here by the worker's word alone. For the same reason no group of
sessions is told a finding of one, which names its group by its own
README: the node's log says it. A begun quest whose README says it
ended is shared here no longer once that README lands, as any ended
quest a worker names no more is, so files of it not yet come stay on
the worker. On the worker, `mycelium share
QEST-... --to MACHINE --wait` shares the quest and waits until this
machine holds each file the worker does, so it ends `behind` where the
worker holds a harness log or a file past 16 MiB, though the rest is
here.

A machine that declares itself a worker, as a room does, shares quests
only over a link whose other end has declared itself none, as the
machine it works for does, whichever end dialled, or whose other end
made it: the end that dialled it and said in its hello that it
`releases` the machine, with which a worker shares whatever that end
declares, be it
nothing, as a home with no declaration written does, or that it is a
worker, as a room that makes a room does. Rooms link with one another,
and a quest given to one room is given to no other by that link: two
rooms carry between them only a carry's handover, as below. Until
the other end's `Machine` comes saying what it declares, a worker's
end says nothing of a quest and takes nothing said of one, and an end
that takes no facts is never taken to have declared anything, so a
worker shares nothing with it; not so the end that made the worker,
with which it shares from the link's opening. Every dial through a
provider's program says `releases`, whichever node made the machine,
so that word says no more than that the way in can: a node given
such a way in to a machine another node made is taken for its maker
at both ends, and lets the machine go on that machine's word that it
has handed over, whatever its maker has yet to take of it; but only
at its own end where the machine's record of which machine made it
names another (A Shared Quest), since the machine then takes the
word as unsaid, weighs that node by what it declares and never tells
it of a handover, and nothing says so at that node's end. Two
workers so share nothing with each other but a carry's handover
unless one reached the other through a provider's program, as the
node that made it does. A
machine that is no worker takes no hello's word for who made it: it
goes by what the two declare. A worker whose declaration
comes to read as nothing, as one that can't be read does, stays one,
to itself and to the end that heard it declare itself one, while
their link stands; with the end that made it, it so goes on sharing
whatever either declares until that link ends, where the same machine
linked anew would go by what the two declare.

Two machines that each declare themselves a worker, neither of which
made the other or reached it as its maker does, as two rooms of one
home are, carry between them only a carry's handover. An end says, of
each quest given to the other end as a quest is given to any worker,
that it shares it, with `handover` its one scratch folder where that
folder is shared, no clone, and neither as ended nor as shared for
the quests under it; and it says and sends of that quest only the
files under its own folder of the handover, `handover/<machine>/`,
named by its machine's name up to the first dot as a leaving machine
names it, each held to the sizes a worker is sent. The other end
takes that only of a quest marked as taken from this end for a carry:
an empty file `siblings/<machine>/<quest>/carry` in the shares'
state, made on the word of the end that made the taking machine and
never on the sending end's, which stands until the quest is taken
back from that machine (`mycelium unshare --from`). Of a marked quest
it takes the files under the sending end's folder of the handover and
nothing else, whatever that end says: no file of the record, no other
scratch, no clone, no word that the quest ended, and no deletion, so
a handover swept away where it was left stays where it was taken. It
says back what it then holds of those files, which the sending end
keeps apart as it keeps a worker's word, so a carry waiting for its
handover to reach that machine reads it there, and no deletion waits
on either end for the other. A quest an end speaks of that isn't
marked is refused whole; what it said is kept, the quests it named,
1,024 at most, and what it holds of their handovers, 10,000 files in
all at most, and heard at the first look after the mark is made,
since that end says nothing twice; what it says it holds between the
mark and that look is kept for it the same way. Where its shares
were said again first, what is kept of a marked quest is heard
with that end's next word of the quest, under it, or at the next
look, whichever comes first. While its mark stands, what is kept of
a quest is never let go unheard: where a look can't hear it, as
where the quest's ledger
can't be read, the quest is refused as any whose Holds can't be
heard is, with what was kept of it held for the next try, a minute
on and then as refused quests wait, and the log says each refusal.
The rest are heard all the same, and no look between hears again.
What was kept so of a quest whose mark is taken back before that
try goes with the mark: a mark made again finds none of it, and
that end's handover waits for the link made again.
An ask is answered
only for a file under
the asked end's own folder of the handover of a quest given to the
asker, and an ask by name never. The log says the first of each kind
refused of a quest, once a link, of 1,024 at most. A file half
crossed as the link drops is asked on from where it stopped when the
link is made again, as any file crossing in pieces is. Neither end
takes the other's word that its machine has handed over: what a
machine holds beyond a carry's handover is never said between them,
so an end that took the word would let the machine go with its other
files untaken.

The taking end holds a marked quest's handover to what a scratch
folder named for sharing may hold, so no room fills another's disk
and what was taken can be shared on. It takes only a file it asked
for, and stages no piece of a file said to hold more than 512 MiB.
It takes no file that would leave the quest's handover on
its machine, every machine's folder of it counted, holding more than
10,000 files or 4 GiB, each other file of the quest begun on the
link and still asked counted by the length it is to hold. And it
hears of no more than 10,000 files of the handover named on one
link. Past any of these, or where its handover can't be measured,
the quest is refused whole for the rest of that link: nothing more
of it is taken or asked, the next look hears that end's shares once
more, without it, and the log says why once. A link made
again hears it afresh. The pieces staged of a room's files are held
to sixteen files, or as many as are asked at once, as a worker's
are. A file sent unasked is said once a link for its quest. So is
a piece that ends past the length it says its file is to hold, or
that says another length than the file's first piece on the link
did: it is dropped, the length the first said being the one the
file was weighed by, and nothing else of the quest is refused for
it, since an end whose file is written as it crosses sends such a
piece, then says the file anew and is asked for it from its start.

A room's file is taken as a worker's is in three more ways. It lands
as a file nobody may run, whatever mode that end says. A file named
at a path longer than a worker may write is not asked for, said once
a link for its quest. And a file that twice doesn't hold what its
hash says is only logged, so no name that end chose reaches a
session as mycelium's word. Unlike a worker's, a file that end
wrote again apart from the copy here is taken over that copy on
either end, never merged with it or put beside it: the folder is
that end's alone to write, a copy beside is counted by no bound
here, and its name would be told to sessions. Taking a quest's
handover up from a room
moves nothing aside: what this machine and its home left in that
handover stays where a carry reads it.

An end on a
build before this one shares nothing with another worker and lets go
what one says of a quest. Two things this leaves as they are: a
machine whose hostname differs from the name its link gives it hands
nothing over so; and a taking end that held no
ledger of the quest shares it from then, so says it to its home,
which takes nothing of a quest it never gave that worker. A home
that asked the carry itself gave that worker a seat first, as A
Carry an Orchestrator Orders says of a carry the person's own login
asks; a carry ordered on the room itself leaves its home giving
none.

An end whose own node has yet to answer it what the machine declares,
as one a node that is restarting or slow leaves so, says its machine
with nothing declared and waits one keep, the 60 seconds between two
sayings of its machine, before it says anything of a quest. It waits
no longer once the other end speaks of a quest, as an end on a build
before this rule does as the link opens: where that end has declared
itself no worker, what it said is heard and not let go. An end linked
with the one that made its machine waits on no keep. Once its node
says it is a worker, it shares with its maker whatever either
declares. Until then its machine may be no worker, so it takes the
hello's word only of a maker that declares nothing, and shares with
one that declares no worker as any end does; what a maker that
declares a cost says meanwhile is let go, and the link ends to begin
again once that node answers. A node that answers at that keep
has its end begin as the
machine declares. One that doesn't has its end taken for a worker's
from then until it does.

A machine that is no worker shares over every link, each end given
only what is shared with it, once the other end has said its machine,
which an end that takes facts does as the link opens. An end that said
its machine with nothing declared, and nothing of a quest, is waited
on: nothing is shared with it until it declares itself or speaks of a
quest. Not so an end a machine reached by a way in that makes it a
worker, as a maker reaches a room through a provider's program: it is
served what it was given from the link's opening, as that way in
served it before this rule, whatever either end declares or comes to,
the maker itself a worker or its node yet to answer: a new room's
node is often slow to answer as its first link opens, and a machine
that makes rooms may itself declare a cost. A machine the node made
for the person is reached as no worker, so its maker goes by what
the two declare; where such a machine declares itself a worker and
its maker a cost, the made end shares, and says it has handed over,
to a maker that takes none of it. A made machine takes what such a
maker serves it only as a worker: one that declares itself none, or
nothing, serves that maker as any machine serves a worker, and takes
up a quest that maker names which it has no record of as one a
worker began, the quest given to it among them, which it so holds
with its maker given it to write. Where the maker declares a cost,
or has yet
to say what it declares, both ends must run a build with this rule:
against an end on an older one, the newer end shares and the older
takes none of it, and a leaving room stands until its make runs out.
Elsewhere an end
that declares itself a worker, or speaks of a quest
having never said what it declares, is served as a worker is, though
its way in makes it none: only the quests given to it, and of what it
says of one
only what it was given to write is taken. So a room that dials the
machine it works for takes no more through that link than it was
given. Only what is shared is narrowed so: what a worker may not ask
of this machine goes by the way in, and between two workers by what
both declare, and the gates a worker is given go by the way in alone.
An end that declares itself no worker, or declares nothing, or
takes no facts, is shared with as any machine of the person's is. A
machine on a build older than this rule serves a room that dials it as
it serves those; a room's links go only to rooms today.

The end that made a worker, the one whose hello says its way in
`releases` it while the other's says no such thing, names with each
`Shares` the other machines it gave each of those quests, in `given`,
by the quest's id: at most 32 a quest, since a quest's lanes sit on a
few rooms and each name is a folder the hearer keeps. Where more were
given it, the machines a link of its node reaches now or did lately
are named first, and then the first by name. A mark stands for every
machine
ever given a quest and a room made later is named later, so the first
by name alone were the oldest, stopped or gone as they may be, and
the rooms that answer today went unnamed. Only an end its node keeps
in its own process knows which machines are linked, and counts those
its node keeps a link to in that process, none whose link another
process carries to it; any other end names the first by name. A
machine it made for the person is served every quest and is named
none. It looks at who was given what as the link opens, when it first
says a quest, and every tenth look after, so a set that changed is
said again, whole, within ten looks. Which machines are linked it
reads on every look, and a set cut by others than are linked now it
cuts anew at once, as it last found it and with no mark read: a room
that links later is named on the next look to the rooms that had
their names, not ten on, since a node that starts again dials its
rooms one after another and may go before the first of them is told
the rest. A machine whose link went counts as linked for two minutes
and a half more: past two of the waits a node leaves between its
dials of a machine, with 28 seconds over for the dials between them.
A room's node that starts again, or a link dialled anew within them,
so moves nothing, and a node that stops tells no room the fewer
links it had left; after them the machine gives its place back. The
node counts the time from when the last link it kept to the machine
went, so a link made or dialled anew meanwhile counts the machine
as linked for as long as any other does; a node that starts again
knows of none that went before. A set that names the same
machines is not said again, so where 32 or fewer were given a quest
a link that comes or goes says nothing. What a room is told so says
which of the machines beside it its maker's node keeps a link to or
did lately, and by when it is said, when one linked. The machine made
keeps them
under its shares' state, an empty file
`siblings/<machine>/<quest>/given` a pair, so the record stands while
its maker can't be reached: whole as last said, a name left out taken
out, and none left by a `Shares` that names none, as an end older than
this says. Only a name that is a machine's and a mesh name both is
kept, never the hearer's own nor the sayer's, of a quest that `Shares`
names, 32 a quest; what isn't is logged once a link. A mark that can't
be taken out or written stops no other, and the log says that what is
kept isn't as said.

That end also says what a worker can't judge while its maker is away:
which machines reach a quest. It judges as it answers a quest asked
of it ([A Link](#a-link), `Hypha`): a quest given, or one under such
a quest that no worker began, none kept home on the way. With each
`Shares` it names, in `reaches`, by the id of each quest it shares to
the worker, the other machines it made that reach that quest without
being given it, at most 32 a quest, cut as those given it are. And
`given` names, beside the quests it shares to the worker, each quest
the worker reaches and isn't served, with the machines given it, at
most 32 and cut the same way: at most 256 such quests, the first by
id, and one past them is asked of the maker alone, as all were
before. Both are looked at on the looks `given` is and said again,
whole, as either changes, though a look that only a link's coming or
going brought reads no mark and judges nothing, and cuts anew the
sets the last look at the marks found. Each cut is logged once a
link, for the first quest by id it is made of: of the machines given
a quest, of those that reach one, of the quests reached, and of the
machines given one of those. A cut of machines is logged again each
time the counts it says move: how many of those named a link
reaches and, where more are linked than named, how many are.

Every machine with a quest given, whether or not this end made it or
it stands still, since a mark goes only as a quest is taken back, is
judged for every quest said that it wasn't given, and the worker for
every quest given to another: a walk up the READMEs each, on the
thread that holds the link's share. So an end judges at most 4,096 a
look and a link. Past that the rest wait for the next such look,
which starts after the last judged and goes round, so of n to judge
each is judged again within n / 4,096 of those looks, rounded up, ten
looks apart. One that waits reads as it was last judged, and as
reaching nothing where it never was, and the log says once a link how
many wait. A look that judged 4,096 took about a third of a second
where it was measured, on an unoptimised build over a few hundred
quests three deep, and the looks between judge none. An end holds at
most 16,384 to judge for a link, four such looks' worth: the worker's
own first, then each machine's in the order of their names. One past
that is never judged and reads as reaching nothing, and the log says
once a link how many and from which machine's on, so marks of machines
long gone can be taken back. A link judges anew from its start, so where
there are more
than 4,096 to judge, a link that opens again first says fewer than
the last did, and the machine made keeps those alone until the rest
are judged. What a worker is told so is ids and names alone, of quests
it reaches: the ids of up to 256 quests under its own with who holds
each, and who reaches its own, a machine given a quest above it among
them.

The machine made keeps who reaches a quest beside who was given it,
an empty file `siblings/<machine>/<quest>/reaches`, only of a quest
that `Shares` names, since it answers for no other. Who was given a
quest that `Shares` doesn't name it keeps for the first 256 by id. On
every other term both are kept as `given` is: mesh names alone, 32 a
quest, whole as last said, by its maker's word alone, and what isn't
kept is logged once a link, for each word and for the quests past the
256. An end older than `reaches` reads a `Shares` that carries it as
it reads any and loses nothing it knows; it keeps who was given a
quest only of the quests `Shares` names. A `Shares` with no `reaches`
leaves none kept. A machine taken back to a build older than
`reaches` neither reads nor removes the marks kept by that word, so
its `siblings` folder is removed with the build, and its maker's next
`Shares` writes it again.

Any end that dials in can say `releases` in its hello, so a machine
keeps as the one that made it the first that does over a link a
pinned key proved, one let in by a key pinned to that end's name as
`ssh --from NAME` pins it ([A Link](#a-link)): by name, in `made-by`
under the same state. It takes `given` by that machine's word alone
after: an end that says it later is one that made no machine, and the
log says whose word is kept as its link opens. An end that says it
first over a link no such key let in is not kept and made no machine
either, and the log says so as its link opens: a provider's way in
must let the maker in by a key pinned to its name for its word to be
kept: that line says it is kept from its next link once such a key
lets it in or the record names it, since the record raises no link
that stands: it is read again while one does only to end it, as
below. Where the record already names it, such an end is the
maker as it was before the first word asked a key, its name as good
as the way in that let it say so; so a record an older build wrote is
as good as the first word then was, and is checked against the
machine that made this one. The name is written through to
the disk before it is put in place, and the log says which end is kept
as it is written. A record that names no machine and holds nothing,
no byte or only blank and zero ones, as a power loss could leave one
an older build wrote, is none kept: the first end a key proved to say
`releases` after is kept in its place, and until one does nothing is
answered or asked by the record. That first is whichever such end
dials first once the machine is up, and two that
write over such a record in the same instant may each be kept as
their links open, the record keeping the later and the other's link
ending within a minute, as below; so the log's line says the record
was found to name none, and a wrong name there is mended by writing
the maker's name in its place with the node stopped, as a machine's
making does, below. So this stays open: a
machine beside this one, let in by its own pinned key, that says
`releases` before the maker has dialled a machine whose record names
none is kept as the maker; and where the maker's way in is let in by
no such key its first word is never kept, so that stands open until
the record names it. It is closed by writing the record as the
machine is made, before its node first starts: a plain file `made-by`
in the node's state folder (`--state`) that the node's account reads,
holding the maker's machine name alone, as its hello says it: ASCII
letters, digits and `-`, a letter or digit first, so no dot, a
newline after it passed over, and put in place whole. A node that
finds one so written keeps it, writes none, and takes no end's first
word over it. A record the node keeps on an end's first word it
marks as said: a file `said-made-by` beside it, written through to
the disk before the record is put in place, so a first word whose
mark can't be written is kept as nothing, where a person works
too; one written as the machine is made has no such mark. Only
that the mark stands is read: the name in it is the last end's
that said the word where none was kept, which two that say it at
once can leave another's than the record's. The mark changes
nothing a maker tells, and nothing where a person works. Where
none does, a record so marked grants its maker's starts and runs
nothing (A Link, frame 8) and names no home a carry is told to or
arrives at as the person's (The Socket, below), since a machine
beside this one may have said the word first: a hand that knows
the maker checks the record's name, writes the maker's there
where it names another, and removes the mark, with the node
stopped. A record a build older than the mark kept on a first
word bears none and reads as written at the making, as does one
kept while the node ran such a build again, or copied without its
mark, so a room's record is checked against its maker's own
record of making it before its node runs `--unattended`. A record
that
holds anything else names no machine and
is a hand's mistake, not a power loss: it is written over for no end,
no end is the maker and nothing is answered or asked by the record
until it is mended, and the log says so as each link opens that says
`releases`. The record rules whose `given`, `reaches` and told
carries are kept, whose carry this machine's link says `proven`
to its own node (The Socket, below) and whose starts and runs it
says `made` to it (A Link, frames 8 and 15), and it speaks against
an end that says `releases` where it names another machine: that
end's word is taken as unsaid
from the link's opening, and the log says so, and how a record that
names the wrong machine is mended: by writing its maker's name there
with the node stopped, which that link is weighed by when it next
opens. Over a link the other end dialled that line is the answering
end's, so it is the dialling machine's log that says it, behind the
link's name, and it names the machine whose record it is. A record
that names a machine names another than any end whose own name no
machine is kept by, so it speaks against that end too; where it
names none, such an end's word stands as where the record can't be
read. It is weighed by what
it declares: a worker as any room beside this one, asked nothing by
it, told no more of this machine's sessions than a room beside it
is and carried no quest as the maker is; a lasting machine as any
that didn't make it; and neither is told that this machine has
handed over. Where the record names none or can't be read, and on a
node that shares no quests and so keeps none, the hello's word
stands as it did: what a worker shares from a link's opening goes by
the hello of the end that dialled, as above. So an end let in by no
pinned key that says `releases` to a machine whose record names none
is shared with as the machine that made it is until the record
comes to name another machine: a link whose `releases` stood reads
the record again each minute, and ends where it has come to name
another, so the next one opens weighed by it. A record that can't
be read then, or names none, ends no link. And one let in by its own
pinned key that says it first is written as the record, as above:
from then it is the machine that truly made this one that the record
speaks against, at every link and within a minute on one that stood
by its word alone, with no handover told it and no more
shared with it than what it declares earns, until a hand mends the
record. The same holds of a record a hand wrote with another name
than the maker's hello says. That is what the gap above costs since
the record rules this, where it cost only whose `given` was kept;
writing the record as the machine is made closes it. Said by
any other end, `given` is no record, a sibling's own word of itself
least of all: nothing is kept or taken out, and the log says so once a
link. By that record alone a room answers a room beside it for a quest
both were given, or one it was given that the other reaches
([A Link](#a-link), `Hypha`), so it is as fresh as the maker's last
word: a machine taken out of a quest's set while no link to the maker
stands is answered until the maker says the set again, and so is one
that reached a quest moved under another, marked to keep its
documents home or written by a worker since.
By that record too a room's node takes a worker beside it for one a
lane of its sessions may be sprouted on
([The Worker Socket](#the-worker-socket)): any mark `given` or
`reaches` under a machine's name, whichever quest it is of, names
it. The record keeps the quests this room is served or reaches and
no other, and keeps any machine such a quest was given, one lent
where a person works among them, so it tells no room from such a
machine by itself: the sprout asks more of the machine it names.
A record kept with a fault leaves a file `siblings-unkept` beside it
until one is next kept with none, and no ask is answered by the record
while that file is there, nor while `made-by` can't be read or names
no machine; a folder of the record that is a link is no record. Where
the disk takes no file at all, the record stands as it was.

Nothing is kept of what the other end says of a quest while none is
shared with it. A link ends, and is dialled again, where its ends
would come to share quests after something said was let go, or would
share them otherwise than they began: a worker's home that didn't
make it declares itself a worker, or what it declared goes (it stands
through 10 minutes of its node's silence, as above, and no longer); a
machine shared with as the person's own declares itself a worker, or
one served as a worker for speaking of quests undeclared declares
itself none; or the machine's own declaration turns. Each end then
says all it shares anew, where an ask let go is never asked again and
a file is said again only as it changes. The node's log says why an
end shares no quest with another, the first thing let go on a link,
when a worker's end begins to share and whether the other end declared
itself no worker, made the machine or was reached as a worker, when a
machine is served as a
worker and whether it declared itself one or spoke of a quest
undeclared, and, as a link ends for any of this, how quests were
shared, how they would be now, and what each end was last taken for.

A worker about to leave says `HandedOver` only to the end whose
hello said it `releases` the machine, as the end that made it does,
and only while it shares quests with that end, since it handed the
other nothing; it shares with it whatever either declares, so a maker
that declares a cost is told. A node that reached the machine through
a provider's program without having made it is told as its maker is,
unless the machine's record names another as the one that made it,
and releases the machine on that word, having been handed whatever
it gave that machine to write, and having taken up each quest that
machine named which it had no record of as one begun there, as a
maker must of a room it lets go, the quests another node gave that
machine among them. An end that shares no
quest with a machine doesn't let it go on its `HandedOver`, since it
heard nothing of what that machine holds.

Here alone an end takes the other end's word for what it is, where
everywhere else a machine is a worker by its way in. That is bounded
by the link's key, which lets the end in, and by nothing more. An end
saying falsely to a worker that it is no worker, or that it made the
worker where that worker's record names no other, is heard as the
worker's home is: it reads the quests that
worker shares and writes into them, as the home does, and the worker
says what was written on to its home as its own, where a worker's
files are taken only of a quest given to it to write, as a quest that
end plants on the worker is once the worker names it to its home, as
one the worker began. An end saying
falsely to a machine that is no worker that it is none either, or
that it declares nothing, as a room on a link it dialled could, is
shared with as the person's own: it is sent every quest that machine
shares, and what it writes of them is taken, which is what any end
let in by that way got before this rule.

A git clone, named or within a named folder, crosses as its `origin`
and branch, never file by file, since two machines writing one `.git`
break it. The other end clones any it lacks with `git clone`, beside
its link rather than in it, and never into a folder already there; one
that fails is told in the node's log and tried again at the next link.
Only a remote over the network crosses (`https://`, `ssh://` or
`user@machine:path`): a local path names a disk the other end lacks, and
a transport such as `ext::` runs a command. A clone with no such
`origin` is refused when named and stays home within a named folder.

Once a second, each end looks at its shared quests and says what changed,
as `Share` frames. A look walks a quest's record, or a named scratch
folder, only when a watch heard it change, when it is first looked at or
newly named, or when it can't be watched; a watch that fails or
overflows has every record and folder walked.

A look passes over a file it may not read and a folder it may not
list, as one a session made for its own account alone is to a node
that runs as another, and shares the rest of that quest, and every
other quest, as before. What the ledger last held of such a file
stands, and so does every file under such a folder, and every clone
it held at or under one: none is said deleted or gone, since whether
it is there can't be told. A file never held is not entered, and not
shared until it can be read; one whose size and time stand as the
ledger holds them isn't read, so it isn't passed over. What the
other end says it holds at a path this machine can't look at is
passed over as it is heard, too: the `Holds` that names it settles
every other file it names, the quest isn't refused for it, and what
was said of the path is kept, and heard again before each look again
until the path can be looked at. The log names the quest and each
path, up to eight and then a count, once for as long as the same ones
are passed over, and says once when none is any longer: each read,
gone, or in a folder shared no longer, which holds nothing passed
over, as a quest shared no longer holds none. Nothing is heard of a
path's bits changing, so the quest is walked whole again two seconds
after a look first passes over one, and then twice as long after each
such walk that finds the same ones, to once a minute; a look that
heard a change moves none of that. A folder that couldn't be listed
was never watched, so once a path is passed over no longer the quest
is watched anew. Each link keeps this of its own, so each link
sharing the quest names it in the log. A machine about to leave
doesn't say `HandedOver` while any path is passed over (A Link,
above).

Only a look and what it hears pass over. Naming a scratch folder for
sharing, counting what a handover folder holds, and telling what of a
quest reached a machine each fail at a folder that may not be listed,
naming it, and the last at a file that may not be read too: each must
have looked at all of it. A look that fails for another cause, as one
that can't read its ledgers or walk a folder, still fails whole for
that link, at each look, and says so. What it found changed before it
failed is said by the next look that stands, and the quest it failed
at is walked whole by each look until one looks at it to the end.

A change found while hearing the other end is said at the next look:

- `{"Shares": {"quests", "scratch", "clones", "ended", "above",
  "given"}}`: every quest it shares, the other machines given each
  where the end made the other's machine (`given`, above), the scratch
  folders named of each, by quest, the
  clones in them, each `{"remote", "branch"}` by its path and none
  to a worker given the quest only to read, the quests
  whose README says `concluded` or `retired`, and those it shares only
  as quests above others, which the other end shares so too and doesn't
  take up once none is under them. The other end starts sharing
  any quest or folder it didn't, moving its own copy aside to
  `~/.local/state/mycelium/before-share/<when>/<QUEST>/`. Where that
  folder is on another filesystem, as a scratch kept as a subvolume of
  its own is, the copy moves beside itself instead, under a name
  starting with a dot that no end shares. A scratch folder's copy is
  kept when the node takes the rest of an ended quest's scratch away,
  though a session concluding the quest on that machine takes the whole
  scratch, the copy with it, and where the scratch is a filesystem of
  its own, that copy is the only one. A record's copy lies beside the
  record in the mesh's quests folder, which no sweep goes through, so
  it is never swept, as copies in `before-share` aren't. A quest whose
  own copy, of its record or of a scratch folder, can't move aside is
  refused, logged with its id, and the rest are still taken up; what of
  it crossed before stays. The quests refused, a scratch refused as
  a Holds brings an ended quest back included, are taken up again
  a minute on, with what the other end last said it holds of them,
  and while any is refused again the next try waits twice as long as
  the last, to half an hour; each Shares the other end says tries
  them all again, and the wait starts over at a minute. What is
  asked of one taken up again is said with the next look that stands,
  so a look that fails loses none of it.
  A quest's own record moves only once the first of the sharing end's
  files comes to be written in its place; until then it stays where it
  was, neither read nor said, so a link that drops first leaves it
  there.
  A scratch folder named moves aside as it is named. It is said
  before the files, so a folder's files are carried once heard of.
  An ended quest's record still crosses, so the README saying it ended
  reaches the other end, but its scratch is let be. Once a quest has
  ended at an end and the other says it ended there too, or no longer
  names it, that end takes its own scratch away, as concluding did
  where the quest ended, then stops sharing it and isn't taken up
  again, its record left as it is. Where the README that ended it is
  one a worker given the quest to write wrote, taken as its writing
  is or merged with the one here, over a README here that didn't say
  the quest ended, the end stops
  sharing it the same but takes none of its scratch away, and the log
  says whose writing ended it and, where there is scratch, where it
  is kept: a worker may end a quest it was given to write, never have
  that machine's files of it swept at its word. Whose writing ended
  it is kept in the quest's ledger before that README is written, so
  an end started again between the two keeps the scratch still. A
  README that is no text says nothing of the quest's end, and a
  worker's that is no text isn't taken, which the log says. Whose
  end it is is forgotten as a worker's README saying the quest live
  is taken, and at the first look that reads the README here as
  text saying it live, never one that finds none or can't read it,
  so a quest a person sets live again and ends after such a look is
  swept as any is, while one set live and ended between two looks
  is kept as the worker's end; a README a worker writes of a quest
  already ended here that says it ended still changes nothing of
  whose end it is. It goes with the ledger as the share
  stops, so a quest shared again while its README still says it
  ended is swept as one a person ended: by a person, or as a quest
  above one shared or carried. A file, a file's last piece or a Want
  shares no quest again that a link stopped the moment before: each
  is judged holding the quest's ledger, and one that finds it gone
  is let be, nothing of it written into the quest, kept or answered,
  since a ledger kept anew would share the quest again with nothing
  of what the stop took, whose end it was among it. All the link
  asked of that quest is forgotten then, so none of it is asked in
  its turn or waited on. An earlier piece is judged with nothing
  held, so one may be staged as the share stops, where it stays at
  the longest until a link to that machine starts over a day from
  when it was last written to. Only the taking up of
  a quest starts a ledger, as a Shares or a Holds from a machine of
  the person's does, and a worker's word does only where a file it
  was given to write was refused here and is heard again. Each link
  looks on its own, so the
  ended README
  crosses on to another machine sharing the quest wherever its link
  looks before the worker's stops the share, which a worker that
  never says what it shares puts off as long as it likes; that
  machine, hearing the quest ended from a machine of the person's,
  still takes its own scratch away.
  An end that names it live after
  that brings it back, as reopening it there does, unless its README's
  changes are this machine's alone: one only this machine wrote, as a
  laptop away while the quest ended holds, is no newer than the one
  that ended here, so the ended record stays. So it does for a README
  another machine once changed that holds no change this machine's
  lacked as it stopped sharing the quest: the version its README stood
  at then is kept in `<quest>.stopped` beside where its ledger was, and
  only a copy holding a change that version lacks, as one written since
  does, brings the quest back. Kept with it are the machines that had
  said they held the README as it ended: a README of another hash from
  one of them, every change it counts that machine's own, is one it
  changed since, as a machine that stopped sharing the quest begins
  its ledger anew, while one counting another machine's changes is a
  copy it took, held to the version kept; and a quest shared again
  from a machine that kept its version, on its own or for a quest
  under it, starts its README from it, so a change made since is
  newer than the end wherever that was kept. A machine that kept
  nothing, and that this one never heard hold the end, brings a quest
  it reopens back only with a change this machine's version lacks,
  and a quest brought back from one that kept nothing starts from
  that machine's version, not the one kept here. What is kept
  outlasts a second stop of a quest shared no longer. What can't be
  kept or read is said, and counts as nothing kept, an earlier stop's
  with it. A scratch where a
  process has its working folder or an open file is let be, with the
  quest still shared, and tried again a minute on; one that can't be
  removed, or read through to find its copies aside, is left and said,
  and one that is a link is only unlinked. Linux's `/proc` says what works
  where, and `lsof` does on a Mac; where neither answers, the scratch
  counts as in use.
  An end older than `ended` names none, so a quest stays shared with
  it.
- `{"Holds": {"quest", "files"}}`: each changed file's state. What a
  look says of a quest is one `Holds` where its files' keys and
  states are written in 4 MiB or less, and otherwise as many as hold
  that much each, a file longer alone in one of its own, so the line
  doesn't grow with the quest. The README is in the first, whatever
  sorts before it, as an end where the quest ended takes it up again
  by the README of the `Holds` it hears; the rest are heard as any
  later `Holds` is, each naming only some of the quest's files.
  Where such an end brings no record back, its log says why at the
  first `Holds` of the quest on the link that brings none back, and
  again only of one that names the README, so the rest say nothing
  of a README they don't name. Where it keeps a `Holds` back, as
  while the quests above are withheld, a later one is joined to
  what was kept and so names the README it kept. An end built
  before this says it of each. Only
  what a look says is cut so: the `Holds` an end answers one with,
  of deletions it took, is as long as what it heard, and as all it
  kept of the quest where it kept several to hear as one; and a
  state grows where a worker's settled version is joined into it.
- `{"Want": {"quest", "file", "at"}}`: a file whose state is newer
  there, from offset `at`. An end older than `at` names none and is
  sent the file whole, but a worker one over 16 MiB from its first
  piece, and any other end no file over 32 MiB: sent whole, a file
  is one line, so one that large on disk is refused by its size
  before it is hashed or read, one found that large only once read
  (grown since, or a record's text longer as it crosses) is refused
  then, a worker's ask for it whole too, and nothing is said back.
  The node's log says it once for each name a file is asked by, for
  as long as the link stands, 16 names a link at most, with the
  file's size, the most, and that an end asking in pieces is sent
  it. An end pacing what it shares reads the file once
  all it was asked for before has gone, so what it sends is the file as
  it stands then, and nothing if it no longer shares it. A `Start` or
  a `Carry` such an end asks of the other keeps its place behind a
  share of its own not yet gone, and waits on no pace there: a file's
  bytes said before it go with it at once, and count against the files
  after. A `Carry` sends only its own quest's shares so, with any
  `Shares`, and goes ahead of the other quests'. Whatever else it asks,
  a `Run` or a `Lend` and the `Unrun` or `Unlend` that stops one, a
  `Steer`, an `Update`, a `Take`, an `End`, a `Hypha` or a `Hands`,
  needs no file to be there: it goes ahead of the shares not yet gone
  and sends none with it, behind only an ask kept before it, and but
  for a `Run` the end that hears it takes it ahead of the shares it has
  still to take (see `Machine`). An `Update` and a `Take` are among these
  because the other end serves each from what its own store fetches,
  so nothing said before one on this link is needed for it. A `Run`
  naming a quest needs that quest's `Holds` heard, since the other end
  takes the quest only for a machine it has heard holds it. While this
  end's `Holds` of the quest, the first of them still to go where a
  look said several, is not yet gone, with no file of the
  quest's before it, such a `Run` keeps its place as a `Carry` does
  and sends ahead the quest's shares up to that `Holds`, with any
  `Shares`: none carries a file's bytes. That `Holds` is not always
  enough: an end that kept a record of its own of the quest takes the
  quest for no machine until the first file of this end's record is
  written there, and a work tree is judged by the quests of the
  sessions holding it, which the `Run` may not name. A `Run` asked
  before then runs without its quest's scratch, or is refused the tree
  and told so. A `Run` asked after this end stops sharing its quest
  may still be taken for it: the other end goes by its ledger of the
  quest, and a `Shares` no longer naming the quest takes no machine
  out of that. Eight of a quest's files are asked at once, and the
  rest in their turn as those come. One left unanswered gives its turn
  to the next once two minutes pass in which the other end answers no
  ask of this end's, with a file or a piece of one, so an end that
  answers slowly keeps its turns and one that says nothing back holds
  none. One given up is still waited on, taken if it comes late, and
  asked again as the other end next says it holds it.
  Nothing a `Holds` names is asked where a `Shares` of the other end's
  named its quest on this link and its last names it no longer, though
  what it says is still taken where this end shares the quest, as a
  whole file of the quest is: a `Carry` or such a `Run` sends a `Shares`
  ahead of the other quests' shares, so one that stops naming a quest
  may come before what was said of that quest ahead of it, and no ask
  of a quest no longer shared is answered. A piece of such a quest's
  file may still ask for the next, which goes unanswered. A `Holds` of
  a quest no `Shares` has named yet is asked of as ever: an end holds
  a quest it has just taken up before it next says what it shares. So
  is one of a quest stopped longest ago, once the other end has
  stopped naming more than 1,024 on a link: no more are kept as named
  no longer, and the log says once that the bound was reached. A
  worker's `Holds` is still asked of, where the quest is given it to
  write.
- `{"Name": {"quest", "file"}}`: a worker's ask, by name, for a
  scratch file withheld from it for its size. The end serving the
  worker says the file to it at its next look and sends it for a
  `Want` from then, while the link stands. From an end that is no
  worker it is let go with nothing said. No hello says yet that an
  end hears it, and no build sends it: an end on a build before it
  skips the frame as a share it can't read, and so lets no machine
  go on its `HandedOver` on that link after.
- `{"Piece": {"quest", "file", "state", "at", "len", "body", "mode"}}`:
  for a file over 64 KiB, the 64 KiB of it at `at`, of `len` in all
  (1 MiB from an end built before pieces shrank). The receiving end
  takes a piece of any length and asks next from where it ends. It
  stages it under `~/.local/state/mycelium/pieces/<machine>/` and asks
  for more, so the link's messages pass between pieces. What is staged
  is its account's alone, whatever mode the file is to land at: the
  file at 0600, in that folder at 0700, under a `pieces/` at 0700.
  Both folders are set so as a piece is staged and as a link to that
  machine starts, which shuts what an earlier build staged wider of
  every machine, those that link no more among them; a file of it is
  set so by the next piece of it. As the first
  piece comes it asks the next few at once, one for each of the
  quest's eight turns that no asked file or piece holds, and the one
  that many past each piece after, so a lone large file keeps eight
  pieces in flight rather than one. Asking ahead takes a file's
  pieces to share the first one's length, so a first piece over
  64 KiB keeps one in flight. The pieces come back in the order asked.
  Once whole, it is taken as a `File`; a piece that doesn't follow
  what is staged is passed over. What a link leaves staged of a file
  is kept for the next link to that machine, so a file that takes
  longer to cross than a link stands still crosses: said again under
  the hash its pieces were staged under, it is asked on from where
  they end, `at` their length, and its first piece then asks the
  next few at once as a file's first does. Said under another hash,
  or begun from its start by any ask of the new link, it is asked
  from its start and what was staged of it goes. The whole is hashed
  as it lands, as any `File` is, so staged pieces that weren't the
  file's are found out there and it is asked again from its start,
  the once a link asks a file again that missed its hash.
  A file is asked on once a link: one whose ask lapses is begun again
  from its start when it is said again, as a late piece of the lapsed
  ask may still come. A link's start clears what was last written to
  over a day from now, behind or ahead as a clock set wrong dates it,
  and what isn't a file's pieces. What it can't remove is said in the
  log and left, the rest judged as before. No link to another
  machine clears it, so what a machine that links no more left
  stays; and where a worker's staged files reach their bound, those
  an earlier link left that no ask awaits yet go with the rest, and
  are asked from their start.
- `{"File": {"quest", "file", "state", "body", "mode"}}`: the file, in
  base64, or no body once deleted, and its mode's permission bits, so a
  secret at 0600 lands at 0600. Its hash is checked before it is written,
  and it is made at its mode before anything is written to it. One
  asked for and not holding what its hash says isn't taken, and is
  asked once again from its start. A second off the same hash isn't
  taken nor asked again on this link, even from a `Holds` naming that
  hash, until the other end says another hash of it, and its quest's
  sessions are told, once a link until one is taken; of a worker's copy
  they are never told, since the worker picks its name, and it is only
  logged. It is still waited on, so a machine handing over isn't let
  go without it. One asked for and sent with no body under a hash, as
  an end sends of a file its ledger holds and its disk doesn't, which
  a file of a scratch folder taken away whole stays, isn't taken, nor
  asked again under that hash on this link for an hour, even from a
  `Holds` naming it: then it is asked once more, since that end says
  nothing anew of one it holds again under the same hash. Said under
  another hash, or deleted, it is held so no more; another link asks
  it once more; and it is no doubt of that end's hash. It is still
  waited on, and the log says those of a quest together, with how many
  came so and the first: at the first look since which none came, or
  as the talk ends. A file said, or a copy or piece sent, under what
  isn't a hash (64 lowercase hex digits) is passed over: asked no more
  under it, not waited on, and only logged, since no node writes one.
  A sender hashes a whole file again as it
  sends it if what it reads doesn't hold the hash it holds, and a file
  crossing in pieces again at its first piece, at most twice a minute
  so that a doubt's one ask again is hashed too, whatever its size and
  time say, so a file replaced under the same size and time crosses as
  it now is once it is asked for; one nobody asks for isn't hashed
  again. A copy already beside as it came, under any of its names,
  isn't written again, nor asked for on this link while it is still
  there; one that can't be read is written over, readable by its owner.
  A file with no mode, as from an end older than `mode` or a merged journey,
  keeps its own. A change of mode alone waits for the file's next write.

A node started with `--pace-shares FILE` sends the bytes of the files
it shares, a `Piece` or a `File` with a body, only as one allowance
over all the links it keeps earns them. A link another machine
dialled in is served by a process of its own, which is given no pace
and sends unpaced. On a paced link a file asked for with no `at`
still goes whole, and the bytes said before a `Start` or a `Carry`
still go with it at once (see `Want`). FILE is JSON,
`{"bytesPerMinute", "awayBytesPerMinute", "afterSeconds", "mark",
"seen", "call"}`, and only `bytesPerMinute` must be there: the rate
while the person is at the machine, then the rate while they are
away, none sending unpaced then. They are there while any of three
says so: the file `mark` names is there; the last line of the record
`seen` names, a time in seconds since 1970, is within `afterSeconds`
of now, 600 where none is said; or the program `call` names, with
its words, exits with anything but 1, can't be run or takes past ten
seconds. A mark or a record that is there and can't be read counts
as there too. Where none of the three is named, or none says so,
they are away, so a FILE of `bytesPerMinute` alone sends unpaced.

The node reads FILE again as it runs, two seconds after each read,
so a rate changed there takes hold within a few seconds on the links
it already keeps, with no restart, and its log says the rates it
then goes at. Until 5 December 2026 a node read it only as it
started. A link whose next share was already told how long to wait
sends no file's bytes until then, whatever the rate has become. So a
rate set far too low by mistake holds such a link for the wait it
was told, and only that link made anew, or the node started again,
frees it sooner.

At a start and read again, FILE is held to what a links file is,
since it names a program the node runs, and to 64 KiB, which is its
own. One that isn't a plain file,
that a user other than the node's own or root owns, that its group
or anyone may write, or that is longer than 64 KiB is refused, as is
one that isn't these settings or names a rate of 0. Only the file
opened is judged, not the folders on the way to
it, nor the `mark`, the `seen` and the `call` it names, which are
used as named: all of those must be the person's own. FILE is best
written whole, by
renaming a new file into its place: one whose mode is put right
where it lies can still be written by whoever had it open. A file
refused, and one taken away, leaves the pace last read, which the log
says once two reads running refuse it. It says so again only once
the file or the reason has changed, or a file was taken between, and
it is refused still: no sooner than ten seconds after the last, then
twenty, doubling up to an hour. A file taken with anything changed,
or after a refusal said, is said at that read. So where the log
names no rates within some seconds of a change, the file was refused
or the node couldn't read it.
A file taken that changes a rate alone leaves how the person is
asked after as it stands; one that changes a `mark`, a `seen`, an
`afterSeconds` or a `call` has the next send ask anew, a path
written another way among them. A read the
node couldn't make for a fault of its own, as being out of open
files or of memory is, is said apart from a refusal of the file, and
leaves how long one goes unsaid as it was. It is said once two reads
running meet one, then as a refusal is, twice as many reads after
the last each time, for as long as the bout runs and into the next;
the first read made after one said says the file is read again.

A node starting ends at once, naming the file and why, where a
running node would refuse it: there is none, it is refused as above,
or it isn't these settings, a rate of 0 among them. It ends too
where it couldn't read the file for a fault of its own, which a
running node only says. It opens the
file without waiting, so it waits on no pipe, though a read from a
mount that hangs is waited on, at a start and by the task that reads
again, which then tells the pace nothing more. So a file a running
node refuses, or finds gone, stops that node's next start. Until the
change after 5 December 2026's a start took a file that was these
settings whoever owned it or might write it, and waited on a pipe
until something was written to it.

A file changed on one end is taken by the other. One changed on both is
settled by the machine whose name sorts first, so the two never chase
each other: the journey and the log keep both ends' entries, and any
other file keeps the far end's beside it as `<file>.from-<machine>`,
written and told once for each copy that comes. Where one copy only
begins the other, both holding something, the shorter is behind the
longer and not apart from it, as a room's copy of a day's journal is
that home has added to since: the longer stands on both ends, nothing
is put beside and no session is told, and where it is the settling
node's own that stands, its log says so once. Where it is the other
end's, that end holds it from then at the version the settling node
took it at, said back, so a wait for the quest to reach it reads the
file held, and what it changes next is a change to that one copy. A
copy cut short on one end reads as one not yet added to, so it comes
back whole. A copy beside from an
earlier clash may be the only one of what it holds, so a later copy is
written over it only where it begins with it, and so holds all it held;
any other goes beside under a name of its own, `<file>.from-<machine>.2`,
then `.3`, up to 16 names, none of which crosses back, and one past
those is written over the last of them, said in the node's log. A copy
that one already beside holds, being the same or beginning with it, is
neither written nor told. The
settling node tells the quest's sessions of a copy put beside: a `finding` from
`mycelium@<machine>` to the quest's whole group, such as
`#quest/wcjqsg/4uhc5q`, named from the README's parents outermost first.
A deletion gives way to a write. A scratch file is taken as deleted only
while its named folder is there: a folder gone whole, as concluding a
quest takes a machine's whole scratch, is no word on another machine's
copy. Record text crosses with the home folder
marked, so a path under `/home/jitsusama` reads `/Users/jsama` on a
Mac. Each write takes the quest's lock as the harness does and lands by
rename, so a session never reads half a file.

Each end keeps, in the quest's ledger as `theirs`, what the other said
it holds in its `Holds`, and what it sent and was seen to take: an end
that takes a file says `Holds` of it even when it now holds just what
was sent, so the sender knows. Only files an end holds itself are kept
there, and of a file it holds deleted, only the other's deletion.

A ledger forgets a deletion once every machine in its `theirs` is known
to hold that file deleted at the same state or newer, so a scratch whose
files come and go keeps no deletion of each. An end that takes a
deletion, or hears one of a file it holds deleted at another state or
never held, says `Holds` of it back at the state the two now share, so
the other end learns it. An end hearing a deletion at the state it
holds says it back once, where it hadn't heard that of the other, so
the end that told it learns it too, and an end that forgot a deletion
at that state or newer answers one with nothing, so two ends holding
no entry of it stop. Until then the deletion is kept: a machine that held
the file and was away is still told of it when it links again. A
machine that asks for a file is named in `theirs` from then on, so one
that took it and dropped before saying so is waited for too. A machine
whose link carries the README alone is waited on for the README's
deletion alone.

An end that deletes files because the other end said it holds them
deleted says so in its log, so files lost to another machine's word
can be traced to it: one line for all a `Holds` named of a quest, and
one a quest for the files sent as deleted since the last look, said at
the next look or as the talk ends, whichever comes first. Each names
the quest, the machine linked whose word it was, which may have had it
from another, how many files went and the folders they went from, each
quoted, eight at most and the rest counted. Only a file that was there
to go is counted: a deletion both ends hold already says nothing, nor
does one of a file whose folder was taken away whole here. The line is
said though a later file of the `Holds` fails. A node stopped part-way
through a `Holds`, or killed before a talk ends, says none of what it
had deleted by then.

A file that would go so is kept instead where the other end's machine
holds no living session of the quest: what took it away there was no
work on the quest, as a disk guard's sweep isn't. It is moved to
`~/.local/state/mycelium/before-share/deleted/<QUEST>/<when>/`, under
`record` or `scratch` at its path there, a record's file under the
quest's lock, and with `.1` after its name, then `.2`, where one is
kept under that name already: nothing kept is written over. The
ledger takes the deletion as before, and the line says how many are
kept, where, and why. `<when>` is the second the first file told
deleted or empty of the `Holds`, or of those sent since the last
look, was come to. What a node stopped part-way had kept by then
stays there, though no line says so. A session counts only as this
node knows it by that machine alone: one held under that machine, its
own or its word of one living through another of its links. One of
this machine's, or one another link here speaks for, counts for
nothing however that machine says it back; nor does one parked there,
which runs nothing; and a node that can't read its sessions takes the
machine to hold none. A machine the other end made keeps nothing, and
a carry's handover goes as before.

A file cut to nothing, held with bytes and told empty, loses what a
deleted one does, so it is kept, counted and said the same, the line
saying how many were `cut to nothing`, and that the other end holds
each `deleted or empty`: it is copied there before the empty one is
written, and the copy is taken away again where that write fails, the
file being whole in its place. One told as a single byte is a change,
and nothing of a change is kept. Where mycelium's folder is on another
filesystem a deleted file is copied there, the copy written through
to its disk, and removed. One that can't be kept stays where it is:
the quest is refused as one whose `Holds` can't be heard is, the log
naming the file and where it couldn't be kept, and its deletion is
taken when the quest is tried again and it can be. One found gone as
it comes to be kept took nothing, and refuses nothing.

What is kept so of a quest is held to 8,192 files and one gibibyte.
As a line says files kept, the oldest `<when>` goes, whole, until the
rest is within both, and the log says each that went; nothing else
sweeps it. The one just made never goes, nor one made after it. One
made within the hour before it stays past that size, since a sweep
heard as several words is kept as several, and goes only once all
older has gone and what is left, every lot counted, is past four
times it, 32,768 files or four gibibytes, the oldest of the hour
first, each whole, and the log says each with both sizes. So a file
cut and written again each second keeps no more of a quest than
that, but for the lot just made and those made after it where they
alone are more; and of a sweep past it only the last words are
kept. A lot made after counts so for as long as it reads as made
after, as one stamped by a clock since set back does until that
clock passes it. A lot that can't be taken away is left and counted
still, which the log says, and the rest are held all the same. A
file kept is brought back by moving it to its place: it is this
machine's write then, newer than the deletion, and is shared again.

Of a deletion forgotten, the ledger keeps the file's key and every
version it was last known at, joined, as `forgotten`. A copy offered
later whose version that holds, from a machine sharing through another
node that this ledger never waited on, is refused, and its end is told
the deletion back, so it deletes the file and forgets it in turn. A
file written again after its deletion was forgotten starts from its own
key's versions, so it is newer than any deletion still kept elsewhere
and never newer than a write of the same path made apart.

Once a minute, off the node's loop, a machine this node made that its
book shows released, made again under no place since, doubted by no
line it can't read and reached by no link, is let go of in every
ledger, from `theirs` and from what workers read. A person's machine,
never made, and one merely unlinked stay. Only the maker's book shows a
release, so other nodes still wait on that machine. A ledger that can't
be read is named in the log and leaves the rest to be let go.

What a worker says it holds of a quest it was given is kept apart, as
`read`, since nothing a worker says is taken: `theirs` would let its
runs into this machine's trees. Only a file the worker holds by the same
hash as this end is kept, as this end's own state, and a worker holding
none is dropped. A quest this end no longer shares isn't shared again
by a worker speaking of it. What a worker says it holds of a quest this
end shares but hasn't given it, as a link opens before the give, is
kept on the link, up to 10,000 files a quest, and heard once the quest
is given, under what it says of it since: a worker already holding it
says nothing new of it then.

`mycelium share QEST-... --to <machine> --wait` returns only once that
machine's node holds the quest, so a session started there after finds
all it needs. It counts every file of the record and of the named
scratch this end holds, but those a wait for a worker leaves out as
said below, and the README of each quest above it, named by
its quest as `QEST-.../record/README.md`, at the version its link's next
look will say, from a copy of the ledger it never keeps, and holds once
the machine holds each at that version or newer. A git clone and a deletion aren't
waited on. It looks four times a second, as long as `--within` says (120
seconds unless told), and prints one JSON line, as the harness's spawn
reads it. The seconds count from before the quest is offered, since
offering waits for whoever on this machine holds the quest's ledger,
as the node's link does while it reads a handover's bundles. The
wait is given what the offer left of them, and is judged by that,
so one told past 120 seconds and left 120 or fewer is waited as one
told so; where the offer left none it looks once and says what
stands then. A share still held
up 10 seconds past its bound says `refused`, and whether it
still waited on this machine to be shared whole or for the wait to
end, so one run under a time of its caller's own, longer than the
bound by more than those 10 seconds, is answered before that time
ends it. What was done of the sharing by then stands, so a quest
said `refused` so may be shared, and given, all the same; the line
counts no file, and its `waited` is all the share took. The wait's
own reasons and its `waited` count from where the wait began, once
the quest was offered:

- held, exiting 0: `{"quest", "machine", "held": true, "files",
  "holding", "scratch", "waited"}`, `files` counting what this end
  holds, `holding` what the machine holds of it, `scratch` the folders
  shared and `waited` its seconds. A wait for a worker counts no
  scratch file withheld from it for its size, in `files` or as lacking,
  and names up to 20 of those it doesn't hold as `withheld`, with the
  size they pass, in bytes, as `larger_than`. A wait for a worker
  given the quest only to read counts nothing of its scratch and no
  attachment larger than 256 KiB either, in `files` or as lacking,
  and names none of them as `withheld`: the scratch holds the carries
  of the seats that write the quest and what they work in, and what a
  reader reads of its attachments, a brief, a rows file or a map, is
  smaller. Every other file is counted for it as for any worker. The
  link sends such a worker neither kind, but a gate's or a lend's
  result, one it named and one it holds already, and the wait leaves
  those out with the rest. A reader marked `attachments` in `given`
  is counted its attachments whole, as the link sends them, and
  still nothing of its scratch;
- not held, exiting 1: the same with `"held": false`, up to 20 of the
  files it lacks as `lacking`, and a `reason`, with `why` in words, also
  said on stderr: `refused` when the quest couldn't be shared, the
  machine is this one, or the share was held up 10 seconds past its
  bound, `no-link` when no link has reached the machine
  for 5 seconds from the wait's start or its link's drop, or by a
  shorter bound, `not-shared` when its node hasn't said it shares the
  quest (too old to share one, or too busy to say yet), either once the
  link standing now has reached it for 30 seconds, a link that drops
  and comes back starting them again, or else at the bound, a link
  having reached it in its last 5 seconds, and `behind` when it says
  it shares the quest but still lacks a file at the bound. Three are
  said of this machine rather than the other: `no-node` when this
  machine's own node hasn't answered a look for 30 seconds, or is
  silent at a shorter bound with no link ever shown, so whether a
  link reaches the machine isn't known; `ended` when the quest ended
  and this machine shares it no longer; and `stopped` when its
  sharing was stopped without the quest ending. The last two are said
  at the look that finds it shared no longer, since nothing more of
  it crosses. Under a
  `--within` longer than 120 seconds, `not-shared` is said only at the
  bound, with no 30 seconds: a busy node, as a room's beside many
  others, may take minutes to say, and whoever told the wait said how
  long one may take. One of 120 seconds or less, told or not, keeps the
  30, and `no-link` is said as ever under any. An end
  older than `theirs` says it shares the quest but never that it took
  a file, so a wait for it ends `behind`. A look this machine's own
  node fails to answer, or takes more than 2 seconds over, neither
  ends a link standing nor shows one. Only the time between two looks
  answered alike is counted, so the time round a silent look counts
  toward neither the 5 seconds without a link nor the 30 with one,
  and starts neither over.

Either line says too what stands of the machine's writing as the
share answers, as `writing`, where there is any to speak of: `given`
where the machine's mark says then that it writes the quest whole,
whether this share gave it so, one before it did, a carry did, or
another gave it again while this one waited; `seat` where the mark
says then that it is given a seat, by this share's `--seat`, one
before it, or a carry asked of another machine; and `taken-back`
where this
share's `--read` took its writing back and the mark says no writing
since. Both are said of a share refused or held up as of any other.
One held up that asked `--write` or `--attachments` ends as it
answers, and may yet mark the machine in that instant, after its
answer was made. A
`--read` that can't take the writing back is refused, saying that it
stands and why. Stderr says writing taken back as well, and writing
a share with neither flag found and left. Where the mark says as a
`--read` answers that the machine writes the quest, given since that
share took the writing back or found none to take, stderr says that
too, with the command that takes it back; the share ends by what its
wait found all the same. A machine that only reads the quest is said
no `writing`, nor is a `--to` that is no one folder's name, for which
no mark is read.

Either line says as `attachments`, `given`, where the machine's mark
says as the share answers that it is given the quest's attachments
whole, by this share or by one before it, and says no `attachments`
of a machine not given them. Stderr says the attachments this share
gave a machine not given them before, and those its `--read` took
back. A share that asked `--attachments` and left a writing given as
it waited says `writing`, `given`, and no `attachments`, and stderr
says that writing as it does for any `--read`. One that shared the
quest and couldn't write the mark is refused, saying that the quest
is shared and its attachments weren't given.

## Carrying a Quest

`mycelium carry QEST-... --to <machine>` takes a quest's work and its
sessions to another machine of the realm, as the person moves from one
laptop to another. The harness does what only it knows; the node puts it
in order and says each step:

1. `find`: the quest's sessions on this machine that can carry their own
   work, those running and those parked this boot. A machine not in reach,
   or this one, is refused. So is one to a worker (The Link) whose
   `declared` doesn't say `takes_carries`, as `tern is a worker that
   doesn't declare it takes carries, so nothing is carried there (a
   worker is lent by a provider's link, reaches aquifer, or leaves
   within 30 days)`.
   For now, so is every carry to a machine a provider's link lent, a
   room for agents and a worker that takes carries included, since a
   session carried to one ended where it ran and started nowhere: the
   node answers `"Takes"` for any arrival there, and refuses a carry
   of its own, with `tern is a room or a worker, where a carried
   session doesn't start yet, so nothing is carried there and each
   session stays where it runs; start a new session there instead`.
   What is said below of a carry to a room or a worker holds again
   once one is shown to start there.
   So is a carry whose sessions' starts the
   machine wouldn't take: the node is asked `"Takes"` once, with each
   session's arrival and the quest's own, and its refusal is said, as
   `HARBOR's sessions can't start on osprey now: this asks as a fenced
   agent, so it starts nothing held on a Mac: ...`, before any session
   is told to carry and end. Asked for the person's own carry, the
   node answers a session's arrival
   from its own machine as the look before a carry of its own does
   (below): refused where the fence it would start in there
   `holds_no_agent`, or where that machine's node may raise it to a
   strict fence that does, as `... the start that brings s-harbour
   back there would be refused: wren doesn't say it keeps the fence a
   carried session ran in, or its node is too old to say, so it may
   start ...`. One declaring the agent or the strict fence is refused
   a Mac whose node doesn't say `fences_held`, and a machine whose
   fence `runs` nothing, as that look refuses them. One declaring
   none is an unfenced session's. Where that machine's strict fence
   `holds_no_agent`, it is read by who works there as its node says
   `attended`: it goes where a person does, and is refused where
   none does or the node doesn't say, since the person's carry
   declares the fence its session ran in and no node raises it.
   Where the node says no person works there, whatever its strict
   fence holds, that node starts the arrival strictly fenced as an
   agent's, so it is asked what that start is weighed by besides:
   refused where the strict fence `runs` nothing or none is
   declared, or on a Mac whose node doesn't say `fences_held`, as
   `... teal's node says no person works there, so it starts this
   one strictly fenced, and teal declares no way to run a command
   ...`. Where the node doesn't say who works there it is asked
   neither, as one too old to say and one just back in reach that
   hasn't said its machine again, so such an arrival may still be
   refused once there. An
   ordered carry's ask, and a session's of itself, are left to the
   look the node makes as it is told each, which raises such a one
   to the agent fence. Where an agent
   not shown unfenced asks, it is judged in the stricter of that
   fence and the agent's own besides. The arrival of a session still
   running here is judged in the fence it runs in now, whatever a
   carry before it kept: the carry told next keeps that fence with
   its line, and the node remembers it while it runs where no line is
   kept, of a carry it proved the person asked, so the start declares
   what the ask judged however soon the session has gone. A machine
   the node
   doesn't carry to, as one it doesn't know, is left to placement,
   which answers for it as it did. The arrival of a quest's own trees
   starts no agent, so it is refused for none of these.
   Some starts are known only after the ask:
   a session that had ended before the carry, found as `pi-carry`
   carries what no running session held, and one an earlier carry left
   unstarted. The ask doesn't weigh those, and the hour's limits may
   still refuse them, so they start last (step 4).
2. `push`: before any is told, the node takes away each
   `<session>.cell.json` in the quest's scratch, under
   `handover/<this machine's short hostname>/` (up to its first dot),
   of a session it won't carry whose `<session>.done.json` is gone or
   started: an earlier carry's, refused or finished. One beside a done
   file not yet started, as a failed carry leaves it, stays, so a carry
   taken again keeps it; a cell beside such a done file is the newest
   carry's to write one for that session, though not always the one
   that wrote the done file. Anything there under a cell's name that
   is a folder is passed over, though one at the name of a session it
   will carry stops the carry, saying so. Then it writes `<session>.cell.json`
   there for each it will carry, replacing whole any an earlier carry
   put there: `{"session", "cell", "ties", "talk", "formed"}`, where `cell` is
   the session's address, uppercase; `ties` every `tie` record it
   holds with the cell at an end and a name a cell could go by at the
   other, whole and unfaded, so none a receptor made; and `talk` its
   `tie:<cell>` record, or null; and `formed` each `formed` record,
   whole, of a tree network the trees its presence holds make, so the
   node it arrives on can keep when that formed: at most 64, earliest
   `at` first, those at one time by name, and one whose `at` isn't a
   whole number last, so one left out forms afresh there. The file
   lies where sessions can write, so that node reads it as a claim,
   keeping at most 64 formed records itself, each only for a network
   the arriving session's own trees make. Nothing else of the cell
   travels, and an address holding `~` brings no ties. The ties are as
   they stood before any session was told, so talk in a session's last
   turn stays behind. Formed networks are asked for only where a
   session's trees make one.
   Where a cell can't be taken away, or the ties or formed networks
   can't be said or written, nothing is carried. A session that refuses
   writes no done file, and the node takes its cell away then, unless
   an earlier attempt's done file not yet started waits beside it; the
   others' cells stay, since they may still be carrying. One that
   doesn't carry in time, or refuses after the node stopped looking,
   keeps its cell until the next carry from here. A session refusing
   an earlier carry's steer still waiting for it is taken as refusing
   this one, and may yet carry without its cell. A handover shared
   already may take such a cell across first, so the reading node
   reads a cell only beside its done file. A cell goes only where its
   done file goes, in the same handover. The handover is the sessions'
   to write too, so a cell is the node's word only as far as the node
   reading it checks its `cell` against the arriving session's
   address as its own records say it, keeps only ties with that cell
   at an end and a `talk` keyed `tie:<cell>`, and takes their counts
   as the sessions' word. Then each is steered
   `{"act": "carry", "to": <machine>}`; the harness puts every tree it
   holds and the session's file into the quest's scratch, in that
   handover, writes `<session>.done.json` there saying what it put (at
   least `session`; the harness adds its folder and trees, within its
   home), and ends.
   Once each has, `pi-carry QEST-... --to <machine>` carries what no
   session held. A cell is read only with the done file it sits beside,
   as that session starts there. A carry taken again here takes away
   the cells of sessions an earlier attempt started, so the node there
   should read a cell as soon as it has the done file beside it.
   The handover is its sessions' to write, so a file there proves no
   carry. The node a session arrives on reads a cell only for a
   session a linked node asked it to start as a carry, within the
   hour, and only in the handover folder that start names, never
   through a link. The asking node marks a start `"carries": true`
   only where the person asked a carry's command, whatever the asker
   said of it, so no agent's start is read for a carry. It reads the
   cell each minute while the session runs there until it stands, and
   keeps it, its file gone or not, for a day after the session last ran
   there, so one resumed within the day stands as it again; a new carry
   of the session reads its cell afresh. It keeps them in memory
   alone, so a restart forgets them, and keeps at most 256, letting go
   the one whose session ran longest ago past that, but never one whose
   session runs. The session stands as that
   cell, its address an alias of it, unless another live session goes
   by the name, as any address, in any case, or two running there say
   it. Each field a tie brings is kept only as the tie kind writes it
   for the record it is, a pair's or a cell's talk: a pair's strength,
   never below none, its hour and today as two counts that fit 32
   bits, intents the mesh has and groups' names, each once, at most 64
   groups; a talk's hour, today and ties as counts. The
   folder a cell is read in is the short name of the machine the carry
   came from as its link names it, and the leaving machine writes the
   folder by its hostname, so a cell arrives only where the two agree;
   the node logs each carry it lets go whose session ran there with no
   cell standing, naming the folder it read. On a
   machine nobody works at, every link's end is judged an agent's, so a
   person's carry there is started as an agent's start: counted among
   the 32 an hour and 128 its asker and the node may start, arriving as
   a new cell, and refused, where the limits or the person's stop
   refuse it, with no word of an orchestrator: it tells the person to
   carry to a machine a person works at, or, stopped, to resume starts
   there. A machine that keeps which one made it takes a room
   beside's relay as an agent's too, a person working on it or not,
   and with it the person's carry of a seat from that room. Its
   start is an agent's: strict, or in the agent fence it declares
   only on a room's conditions (the link's key proved, the asker a
   link's end, the session told, an agent fence that opens no forge
   and no secret), booked as relayed from that room, and counted
   toward the agents of no known cell, 32 an hour on the arriving
   machine, which a packer emptying a room meets. So a seat that ran
   with a forge or a secret on the first room lands without it, and
   one held strict isn't begun, as an arrival begins at home, where
   no strict start may. One that started has its arrival noted all
   the same, so the session stands as the cell it left as once its
   cell is read, where a person works on this machine and five
   things hold together: this machine's end of the link says its key
   proved that room, or its own dial reached it; the asker is a
   link's end; this machine's sessions run as an account of their
   own, so none opens its node's socket to say so; the start is word
   for word that room's arrival of the session; and that room's node
   marked it the person's carry. With any of them missing it is a
   new cell, or refused as above, as an agent's start shaped as a
   carry always is, and so it is where no person works, whose node
   looks at the carry as this step opens by saying; a carry refused
   that would have stood so says that, not that a new cell would
   have come. The note is the node's memory alone: one that starts
   again has forgotten it, and reads the session after as a cell of
   its own. No note is made of a session that stands on this machine
   as its arrival is asked, running or parked, nor of one a cell is
   kept for here, as one carried away and back within the day has:
   each keeps what it stands as, with the ties it first came with,
   the log saying so, since a seat on the room beside writes the
   handover its node reads a carry's sessions from, and the cell
   file read for a note. A carry only waited on, nothing read for
   it yet, gives way to the one noted after, which renews its hour.
   Where a person works on a machine
   that keeps no such record, a carry relayed by a link end
   judged an agent's is refused, saying the session whose claim made
   it one where one did, and otherwise what of its process did: no
   process the kernel names, an agent's unit or pi above it, none that
   can be read, a bar on gaining privileges or mounts of its own; and
   it is logged there too. A tie it brought said heard after its
   carry started or it arrived, whichever was earlier, counts as
   heard then, and stands for a day from when it was heard. A cell
   brings at most its 128 strongest ties, and no more than the most
   ties any one cell has at the arriving node, or one where it holds
   none. Each past the middle tie between two cells the node holds,
   or a message's where it holds none, is made as strong as it, so a
   forged file can't put its cell first among the ties of every cell
   it names. Each strength is weighed as it stands now, faded by the
   two hours' half-life from when it was heard, so an old strong tie
   counts for what it is now, and is weighed once, the first time the
   node weighs it: from then on it fades as a tie held there does.
   The file is the session's to write, so these bound a forged cell
   rather than prove it: the leaving node's own ties would. It is
   weighed as a hub by its cell's talk. Carried on again, it brings
   that cell.
3. `share`: the quest is shared with `handover`, as `mycelium share
   --scratch handover` does; to a worker, as `--to` with `--write`
   does, giving it the quest alone, none above it, to write as well
   as read, since the session arriving there writes the quest it came
   with: its journal, what it attaches. It stays given so until a
   person takes it back (`mycelium unshare QEST-... --from MACHINE`,
   which the carry names as it gives and which stops the machine
   reading the quest as well, or `mycelium share QEST-... --to
   MACHINE --wait --read`, which leaves it reading) or the quest
   ends: a lane on a room writes its own quest's record. A carry of
   the quest to that machine that runs beside such a `--read` may
   give the writing again after it: that share says so where the
   carry gave by the time it answers, and of one that gives after,
   the carry's own line is the only word. Where a link's look stops
   the sharing of a quest that ended, by a person's end or by what
   a worker wrote, the quest is then taken back from every worker
   it was given to, to read or to write, the one that ended it and
   any other, and the node's log names each: so one opened and
   shared again after that is no worker's until it is given again.
   A mark that can't be taken away stands, and the log says whose
   and why: so does one in a worker's folder that is a link, which
   serving the worker follows and taking a gift away doesn't. It is
   tried once, as the sharing stops, and never again, so the same
   unshare, naming the worker, takes it once that is mended. An end
   no link's look has yet stopped takes nothing back, nor does one
   of a quest a person had unshared before it ended, nor one of a
   quest shared only for those under it where it stops for having
   none left there, nor did an end an older mycelium stopped. The
   session's
   leaving the
   worker takes nothing back, since its end can't be told from a
   link that dropped, nor does a carry that
   fails at a later step, and a carry made again leaves it given to
   write throughout. Of what the session writes there, the quest's
   record comes back as any worker's writing does (A Shared Quest);
   its scratch doesn't, but for the gates', lends' and outbox's
   files a worker sends, so nothing else it writes into the handover
   there is seen here. It is given once no file in the whole handover, links passed
   over unfollowed, is named as a secret is: `auth.json`, `.netrc`, a
   private ssh key, one ending `.pem`, `.key`, `.p12`, `.pfx` or
   `.tpm`, or one with the word `credentials` or `token` in its name
   that isn't a bundle, patch, log or done file. One that is refuses
   the carry, naming it. What a bundle or a log holds isn't read. The
   node logs each carried session started on a worker, naming it, its
   quest and the worker. A machine out of reach that no link has spoken
   of since its node began (`heard_this_run`), as after a restart, is
   refused, saying its sessions wait in the handover here; one whose
   link dropped after it spoke this run is shared as its link said, and
   its start waits for the link's redial, as any start does. A node too
   old to say `heard_this_run` refuses every machine out of reach. One
   gone from the node's machines since the find is shared as one of the
   person's own, unscreened, but given nothing; a worker's link serves
   only the quests given to it, so a worker there is served none of it.
4. `start`: each carried session starts again on the machine, held:
   those told to carry first, then the quest's own, then those the find
   couldn't ask of, so a refusal the ask couldn't foresee meets no
   session this carry ended. Each starts as `mycelium start` starts one,
   running `pi-carry arrive QEST-... --from
   <this machine> --session <id>`, which waits for the handover, fetches
   or clones each tree at its path and places the session's file, and
   then `pi --session <id>` in the folder `pi-carry where QEST-... --from
   <this machine> --session <id>` prints: its own where a tree it brought
   holds it, else its quest's scratch, so it never starts in a folder of
   the person's that no tree brought. That folder is entered as it
   stands, never made. Pi starts with `PI_SANDBOX` set to what
   `pi-carry fence` prints from the done file, so it arrives in the
   fence it ran in. Where the node started it with a `PI_SANDBOX` of
   its own, the tighter of the two holds (strict over fence over any
   other), so a done file never loosens the fence it was placed in. It
   doesn't start where that fails, and starts as the node runs where
   an older done file names none. Its first prompt
   saying where it came from and telling it to carry on where it left
   off, so it never waits to be woken. The quest's own done
   file, `<quest>.done.json`, holds the trees no session held; it
   arrives the same way, but no pi starts for it and it isn't among the
   sessions said. Once each has started, `<session>.started` is written
   beside its done file, which stays for `pi-carry` there to read, and
   no carry takes a done file up again until it is written afresh, newer
   than its mark, so neither a later carry nor this one taken again
   starts a session twice. The mark holds a line each: the session's
   id, the machine it started on as the realm names it, and the hash
   of the done file as the carry read it here, before the handover
   crossed. The session there starts from the done file as it arrived,
   so where one is written afresh between the two, the mark names the
   one before it and not the one started from. Where the machine's
   name is empty, or holds a control character or whitespace at either
   end, or the carry read no done file of the session, the mark holds
   the session's id alone and says nothing of where; a mark an older
   mycelium made is that one line too. A done file is named for the
   session it says, and its mark is looked for at that name. One
   filed under another name than the session it says, or whose name
   holds a control character or is no one file's name, could be
   given no mark that stands for it, so it is passed over as the
   carry reads its handover and nothing of it starts. So is one that
   can't be read and one that holds no carry's done file, since
   anything writing in a handover can leave either there. Each is
   read once a look, opened never through a link and without waiting
   on a writer, and no more than 1 MiB of a file is read: a folder,
   a pipe or a link at a done file's name, and a file longer than
   that, are passed over the same, and none is waited on as it is
   read. The carry says each once, whatever its why becomes, naming
   it, escaped, and why, for as many as 16 of them, and what is
   beside it is carried as it would be. A session the carry told
   whose own done file is passed over so is waited on as one that
   hasn't written it, since the session may yet write it afresh over
   what an earlier carry left or what was read half written; a carry
   whose patience ends then says, beside which sessions didn't carry
   in time, why nothing starts from that file. At the carry's last
   look, taken once each session told has carried and, in a carry
   of the whole quest, `pi-carry` has carried what no session
   held, a done file passed over so fails the carry where the
   carry counts on it: that of a session it told, read while it
   was waited on, or, in a carry of the whole quest, the quest's
   own, which names the trees no session held. The carry would be
   said whole without
   them, so it stops, naming each and why, and what else was
   carried waits in the handover. A carry that isn't whole passes
   the quest's own over at every look, as a whole one does before
   its last, where `pi-carry` has yet to write it afresh; and a
   told session's done file that is in the handover no longer at
   the last look, or was marked started by another carry, fails
   none. A person's carry taken again after one that failed so
   tells no session that has ended here, so it passes that
   session's done file over as any other's and goes on without it.
   Whole again, it judges the quest's own again at its last look,
   and stops so again while that starts nothing. The failure says
   both. A carry an orchestrator or a session orders is refused
   when taken again once no session runs the quest here. A
   start that fails doesn't stop the others, since each session
   told has ended here: every one is asked, and the step fails
   naming those that didn't start, which stay in the handover.

   The start's command is these words, each in its place, and no
   other: `sh`, `-c`, the script that runs the steps above,
   `pi-carry`, the quest, this machine, the session's id (the quest's
   for its own done file), the first prompt, and then, only where an
   orchestrator ordered the carry, its address and its reason. The
   script reads those after it as `$0` to `$6`. The first prompt
   opens `[Automated message`, so it never reads as an option or as
   a file to its agent. A machine whose
   launcher makes an agent's session by a road of its own, as one
   whose sessions run as an account of their own may, can't leave the
   script to start pi within it: it reads the words by their place
   and runs the same steps where its sessions begin, `pi-carry
   arrive`, `where` and `fence` with the quest, `--from` the machine
   and `--session` the id (and `--by=` and `--why=` where ordered),
   then `pi --session <id>` told the first prompt, with
   `QUEST_WORKFLOW_AUTOLOAD_ID` naming the quest, and starts no pi
   where `arrive` fails, `where` prints no folder, or `fence` names a
   fence it can't give; for the quest's own done file it runs
   `arrive` alone. It never runs the script itself, so a start
   only shaped as an arrival runs nothing of its own there; a node
   takes a start for a carry's arrival only where it is these words
   exactly (The Socket).
5. `close`: the sessions here are seen to end.
6. `answer`: each session started is seen to run on the machine, its
   own record there reading `busy` or `idle`, since a start that landed
   holds only the arrival, which may still fail before pi takes the
   session up. One seen so on any look has run there, whatever a later
   look reads of it, and so has one parked there under the hold its
   start made, since only a pi that took the session up parks it; a
   park under another hold is left from before. The step fails naming
   each that doesn't, with the words that join its start to see why,
   and one whose record there reads `unreachable` as out of reach,
   whether it runs unknown, not ended; what started stays started.

Each step prints `{"step", "state", "said"}` on a line as it begins
(`doing`) and ends (`done`, `skipped` or `failed`), and the last line is
`{"step": "carried", "state": "done", "machine", "sessions"}`, each
session `{"address", "held", "attach"}`, with `skipped`, the addresses
of the sessions left where they are, where any were: the parked ones an
ordered carry passed over, or the others a session carrying itself left.
A session carrying itself ends instead at `push` once it is told, with
the last line `{"step": "handed", "state": "done", "machine",
"sessions": []}`, since it can't end while the command runs below it.
A step that fails says why, the
command exits non-zero, and nothing after it runs; what was done stays
done, since each step before `answer` can be taken again. A carry that
fails at `answer` has nothing left to carry: its sessions here have
ended and each start there is marked started. A session it names may
still come up there; the words the step named join its start to see
why it hasn't. Its failed line is the one to trust: a carry asked
again after it starts only the quest's trees there and ends `carried`
with no sessions, which is no word that they run there, so `mycelium
sessions` there is where to look. It waits 15 minutes in all for the
sessions to carry and then to end, or an hour for a carry the node
carries on itself, and then 5 minutes of its own for them to run
there, whatever the steps before spent.

A line that finishes a step says how long it took as `ms`, from the
first line that said it was begun, and the last line says how long the
whole carry took here as `ms` and each step's as `steps`, each
`{"step", "ms"}`.

### How Long Each Act Took

Each carry, resume and fork finished on a machine, or failed, is kept
as a JSON line in `timings/<date>.jsonl` in mycelium's folder, a file
for each day of the machine's calendar: `{"at", "act", "subject",
"from", "to", "failed", "ms", "steps"}`, with `act` one of `carry`,
`resume`, `fork`, `handover` and `arrive`, `subject` the quest's or
the session's id and never words of its own, `to` only where the act
went to another machine, `failed` only where it failed, naming the step
it went no further than, and `steps` each `{"step", "ms"}` in the order
they finished. Each line is appended in one write, so lines kept at
once never interleave.

- `carry`: kept by the command that carried, or by the node for a carry
  handed to it, timed from when it was told; its steps are the carry's,
  and a step said only as it ended is timed from the step before it.
  The command's last line names in `handed` each session the node
  carries on, where any were, the whole carry or some of it, and the
  command then keeps none, so each carry is kept once.
- `resume`: kept by a holder each time a parked session it holds is
  woken (never when it starts again by itself or restarts), or one
  waiting its turn is given it, as `turn` (the wait for
  the node's turn, at a first start or once a wake file or a steer
  woke it, where it asks for one), `start` (until its program
  runs) and `drawn` (until the program first draws, failing there when
  it doesn't within two minutes); `ms` is their sum. Its subject is the
  session the program resumes, or the hold's id where it names none.
- `fork`: kept by the node that forked, as `copied` (the source's log
  copied), `spawned` (the new session's start answered) and `present`
  (until the new session's presence is held); its subject is the new
  session's id.
- `handover` and `arrive`: kept by `pi-carry` as it packs a session's
  work and lays it down again, in the same form.

When a day's file is first written by mycelium, the files of days more
than 14 before it are let go. `mycelium timings`
says, over the last day (`--hours` for more), how many of each act there
were, how many failed, how long they took at the middle, the ninetieth
and the worst, the same for each step, and the slowest step.

### A Carry an Orchestrator Orders

An orchestrator carries a session of a quest it orchestrates with a steer
`{"act": "ordered-carry", "to": <machine>, "why": <reason>}`, an act of
its own, so nothing trusting the person's `carry` trusts it. The node
takes it only when it proves, from its own record, that the session
asking orchestrates that session's quest, never from what either
session says of itself:

- Who asks is the client's process, as the kernel names it: its line of
  parents is walked to the pi owning a session running here. A session
  writes its own presence, so its `owner` is believed only where records
  it doesn't write back it: the process `owner.pid` started at
  `owner.startTicks`, by the kernel's `stat`, and either pi's host keyed
  `owner.host` lists the session in its own record,
  `hosts/<pid>-<startTicks>.json` in pi's state, or no host holds it and
  the process is pi's own, with no other session claiming it. Either
  way, that process must hold the session's log open, as pi does each
  it owns: `<time>_<session>.jsonl` in a folder of pi's `sessions`, by
  the real path the kernel gives in `/proc/<pid>/fd`. Any process of
  the person's account may open that file, so this keeps one session
  from being taken for another by confusion, not by a helper set on
  it: the fence is the boundary against that. One filed
  under another session's id owns nothing, and two presences claiming
  one session refuse the carry outright. Where one pi hosts several sessions,
  the asker's own `PI_SESSION_ID`, read from its process, says which,
  and it must be one of them. Where the kernel can't say when a process
  started, as on a Mac, the ask is refused.
- Who orchestrates is the node's own record, `orchestrations.json` in
  mycelium's folder, of what each orchestrator told it with
  `{"Orchestrates": {"heads", "quests"}}`: the session asking, proved as
  above, heads the orchestrating quest `heads` and orchestrates
  `quests`, in place of what it said before. Pi says it as a session
  loads an orchestrating quest and whenever the quests below it change,
  and says it with neither as it unloads or concludes, which forgets
  what that session held; `"Orchestrating"` asks what the session
  asking holds, changing nothing, answered
  `{"Orchestrating": {"heads", "quests"}}`, each left out where it holds
  none. A quest another session holds is refused:
  only that session hands it on, by forgetting it, or by ending once
  continued, as a session whose log's first line, `<time>_<id>.jsonl`
  under pi's `sessions` folder, names it as `parentSession`, by its id
  or, as pi writes it, its log's path, read for the session its file
  name names, else whole as an id, and never opened. Only a plain
  file's first line, up to 64 KiB, is read. Where a lapse would read
  what a session two logs are named for continues, every claim
  lapsing then is kept as it is, since which log is its own can't be
  told, and the node's log says so once; it lapses once one is gone.
  A session
  continuing one that still runs or waits parked, as a fork does,
  takes nothing of its. What a session
  claimed passes, once it neither runs nor waits parked, to the one
  session standing whose log continues its own, through at most eight
  logs, where that session holds no claim of its own; where any other
  number do, it lapses, as the record is next read or changed, so an
  orchestrator started afresh claims its quests again and one ended
  holds nothing; and the person's
  own login, never an agent's, frees a quest from whichever session
  holds it with `{"Free": {"quest"}}`, whole where that session heads
  it. The file is the node's state, never written by hand; a fenced
  session is kept from writing it only by its fence. The
  session's quest is the one whose `sessions` holds its id in the
  quests' record the node serves as `quest`, and the asker must hold
  that quest, or the quest the one holding it heads, and so on up. A
  quest no orchestrator told the node of is the person's alone to carry.
  A presence's `quest`, `orchestratedBy` and a pi's `PI_QUEST` are claims
  and count for nothing.
- The chain is believed only where the quests' record gives the same
  one, by each quest's `orchestrator` address, and the mesh agrees:
  every running or parked session of each quest in it has its
  orchestrator's `#orchestration/<address>` among its presence's
  `groups`, at least one does for each, and so does the asker for its
  own. Pi works both out from the quests' front matter, so they check
  the node's record and never prove it.
- The ground it lands on is at least as firm: `to` is another of this
  realm's machines, in reach, whose `declared` `fence` runs sessions
  in the fence the carried session's presence names as its `fence`
  (`none`, `fence` or `strict`), and this machine's own declaration
  runs that fence too, with no door of it there wider than here: each
  of its `builders`, `forges` and `secrets` is one here's opens, or
  one here's fence `accepts` for `to` by name. A
  session that names no fence, or a machine that declares none for it,
  is refused, since where it lands can't be told. A refusal names the
  doors that are wider, as `tern's strictly fenced session opens
  builders cloud, which here's doesn't`. The start that brings it
  back there is an agent's, the orchestrator's or the node's own, so
  each of `to`'s `fence` and `strict` fences it declares must declare
  its `runs` too, or the carry is refused before any session is told
  to carry and ends (The Socket). It is refused so too where `to`
  declares that the fence it would start in there `holds_no_agent`,
  since that start is the agent's and `to`'s node would refuse it
  once the session had ended here: the fence it runs in, and for a
  session unfenced, or whose fence can't be told, the agent fence
  too, which a machine whose sessions run as an account of their own
  raises it to. It is judged so in the session's fence, and besides
  in the stricter of that and the fence of the agent whose command
  asks the carry, an orchestrator's or the session's own, for the
  ground it lands on too, since that agent asks the start that brings
  it back, which starts no looser than its asker runs; an agent shown
  unfenced, whose start is let through in no fence of its own, adds
  none. A session not strictly fenced is refused besides where `to`
  doesn't say `arrives_as_declared` (The Socket) and its strict fence
  `holds_no_agent`, since its node may then start the arrival strict,
  as `tern doesn't say it keeps the fence a carried session ran in,
  or its node is too old to say, so it may start this one strictly
  fenced, and it declares that no agent's session starts strictly
  fenced there`. Where `to` says it, what an unfenced session meets
  there turns on whether a person works at `to`, which is read only
  as its node last said `attended` (The Socket). Where it says
  `true`, the session goes, since that person's link's end starts
  its arrival as theirs. Where it says `false`, a carry a node is
  asked to make has the arrival declare the agent fence, which that
  node keeps, and the session is judged, and its carry kept, as one
  running in that fence; a node easing itself passes `to` over for
  it, as `... so with no person working there it starts ...`.
  Nobody asked for the carry a node makes to ease itself, so that
  carry raises no arrival for who works at `to` either: where `to`
  came to say `false` only after the look that chose it, the carry
  is refused in the same words, with nothing kept. A room another's
  make booked, named in `agent-rooms`, still takes it in the agent
  fence, as it takes any session carried there; one the session's
  own make booked sets it no such floor. Where `to`
  doesn't say `attended`, as a node too old to or one whose
  link's end measures alone, it is read as neither and the session
  is refused, as `tern keeps only the fence a carried session's
  arrival declares, and this one's declares no agent fence, and tern
  doesn't say whether a person works there, or its node is too old
  to say, so it may start ...`. A session whose fence can't be told
  is refused there whoever works at `to`. A machine a person works at
  whose node is too old to say `arrives_as_declared` is refused a
  fenced session until it is updated.
  A node
  easing itself never chooses a machine refused for its fence's
  `runs`, the fence the session would start in or the strict one its
  node may raise it to, and passes over before any session only a
  machine no session, fenced or not, could be carried to. A
  worker is firm ground only where its `declared` says
  `takes_carries`, and never for a strict session, since a worker's
  strict fence is its own word, which no node holds it to.
  A carry doesn't count a machine in the cloud as a worker, paid for
  or not, where no provider's link lent it, it reaches no `aquifer`,
  and it stays more than 30 days: it is one of the person's own, and
  takes any carry, strict sessions too, under its own fences as the
  Mac does. A machine this node made leaves when its make ends, as
  the node's book says, whatever it declares.
- The fence it names is never looser than its process shows. The
  node reads the proved owner's process: `PI_SANDBOX` in the
  environment it began with (`strict` or `fence`), and, for a pi that
  owns its session alone, a `bwrap` running below it, which shows it
  fenced. Only a `bwrap` reached from the owner through `pi-spawner`,
  `bash` or `sh` alone counts, as the agent fence starts it; one a
  command starts, such as a test suite's, says nothing of the agent's
  fence. That chain is the fence's contract with the node: a fence
  that puts any other program before `bwrap` (`timeout`, `env`,
  `setsid`) reads its sessions unfenced, which costs placement, never
  containment. A presence naming a looser fence than that is
  refused, as `HARBOR says it runs unfenced, but its process shows it
  fenced, so where it may land can't be told`; one naming a stricter
  stands, since the strict fence leaves nothing lasting to show. A
  process that can't be read, one that ends while it is read, or an
  owner that can't be proved, is refused too. Where the kernel tells
  a process's children, what runs below it is read from each of its
  threads: they are listed until two listings running agree, four
  times at most, and each thread any listing named is read, within
  what the look may read in all, since the kernel may leave one out
  of a listing while an older one ends. A look that couldn't make one
  of those reads, otherwise than as the kernel answers for a thread
  or child gone, or that read as much as it may, can't say no `bwrap`
  runs below, though one it did read still counts. Where it found
  none and the session shows no fence otherwise, the fence it runs in
  can't be told, and it is refused as one that can't be read is,
  naming what couldn't be read first.
- A session a pi host runs shows the fence its host's record names for
  it, since the host's environment and commands are every session's:
  the `fence` (`none`, `fence` or `strict`) of its entry in the record's
  `sessions`, which the host rewrites as that session's fence changes.
  The record is read only where nothing but this account could have put
  it there: its folder reached through no link, this account's own and
  writable by no group or other account, and the record a plain file,
  opened without following a link, this account's and readable by it
  alone. Its `owner` must still name the host's process, by `pid` and
  `startTicks`, as it is read and after. A record failing any of that,
  naming no entry for the session, or naming another word, is refused,
  since the fence can't be told. The harness names a session's fence
  in the record only where no fenced command could have replaced the
  record, so one a command could have written names none, and reads
  as untold. It is never looser than its host's `PI_SANDBOX` either.
  At a carry, a `bwrap` below the host, reached so, shows it fenced too,
  unless another session the record names `fence` is proved on that
  host and explains it. The look kept in `fences.json`, below, leaves
  that out where the record names another session, since a sibling's
  `bwrap` can outlive its session, but weighs it where the record
  names this session alone.
- A pi that itself runs inside a fence shows it by its line, whatever
  its environment names, since the harness fences each command of a
  pi and never the pi: one a fenced session's command started, or a
  room's lane, may name no fence. So the node reads the owner's
  forebears up, 64 at most, as it reads an asker's. A `bwrap` among
  them with a session proved on a forebear shows the owner in a
  session's fence, the agent fence at least; a `bwrap` with no
  session above shows the strictest. An owner barred from gaining
  privileges where the node isn't (`NoNewPrivs`), or seeing other
  mounts than the node (`ns/mnt`), with no `bwrap` above it, was
  fenced by something no session's fence speaks for, and shows the
  strictest whatever stands above. With none of those marks it is
  held to the fence of the session proved on its forebear. Where
  that forebear is a pi host holding several sessions, a carry holds
  it to the strictest of them; the look kept in `fences.json` holds
  it to the loosest that could have started it, the loosest fenced
  one where a `bwrap` stands between them, since a sibling must
  never raise what is kept for good. A mark or a forebear that can't
  be read, or a session above whose fence can't be told, leaves the
  fence untold and a carry refused. So does a line deeper than 64,
  unless the owner shows a mark of its own, which reads the
  strictest. An owner whose own process names `strict` is strict
  whatever of its line can be read.
- A fence missing from what a process shows proves nothing: a
  `bwrap` lives only while a command it fences runs, and a session
  may switch its fence on after its pi began. So the node looks at
  its sessions' processes as their presences change, at most every
  two seconds, and keeps the strictest fence each was ever seen in as
  `fences.json` beside `carries.jsonl`, which no session lowers. A
  carry is judged by the strictest of what the presence names, what
  the process shows now and what was seen before, so a session once
  seen strict that later names a looser fence is refused. Where that
  file can't be read or kept, every ordered carry is refused. A
  session here seen fenced says so in its record as `fence_shown`.
- A start that is pi's bare resume of a session (`pi --session <id>`,
  at most with `--model`) declares at least the strictest fence that
  session was seen in here, and strict where `fences.json` can't be
  read, whoever asks. So a session brought back after a restart, as a
  Mac's are by its login agent, which declares no fence, resumes no
  looser than it ran.
- A strict session goes only to a machine whose `system` is this
  machine's, since each system's strict fence reads and writes its own
  way: a Mac's reads more of the home folder than Linux's, so carried
  across it would land looser though both say strict. A machine that
  names no system is taken as another's. This holds for every carry a
  node makes, eased, ordered or a session's of itself; only the person,
  whose carry no node makes, takes a strict session across.

A refusal says why and who could order it, as `OSPHT4 doesn't
orchestrate QEST-... by this node's record, so it can't order its
carry: only WCJQSG's session could`. Taken, the steer names the
orchestrator's address as `by` and `from`, whatever the client gave, so
it never reads as the person's, and before it reaches the inbox it is
kept as a JSON line in `carries.jsonl` in mycelium's folder: `at`, `by`,
the `asker`'s session, the carried `session`, its `address` and
`quest`, the machine it goes `from` and `to`, `why`, and the `chain` it
was taken on, each quest with its `orchestrator`, nearest first, with
the `source` that chain came from, so a forged one is traced. It is proved
only where both sessions run: one on another machine is refused, and a
node never takes one a link carries. As the person's own steers, this
keeps an agent from ordering a carry by habit or mistake, not one set
on it: every record here is a file the person's account writes, so it
holds against a fenced session only where the fence keeps it
read-only.

`mycelium carry QEST-... --to <machine> --why <reason>`, run from the
orchestrator's own session, takes the steps above with the steer
`ordered-carry` in place of `carry`. The node answers each such steer
`{"Steered": {"machine", "by"}}`, `by` the orchestrator it proved, and
the carry is refused if `by` is missing, since a session it started
couldn't arrive as anyone's, or if it differs between sessions, rather
than stamping the last. Where the session told is its quest's only one
standing here, the node answers `"carries_on": true` as well and
carries the rest on itself once the session has carried and ended,
waiting up to an hour for it: the command then ends at step `handed`,
so its own lifetime can't leave the quest half carried. A node too old
to say leaves the rest to the command. Where several of the quest's
sessions stand here, the command tells them in order, and its steer
to the last names those told before it, `"with": [<address>, ...]`.
The node carries them on together, the quest's own trees with them,
and answers `"carries_with": true` beside `"carries_on"`, only where
it told each named one this carry, of the same quest, ordered by the
same orchestrator and going to the same machine, within the last ten
minutes, and has carried none of them on already; otherwise it carries
on none of them, and the command carries the rest. A node too old to
answer `carries_with` means by `carries_on` the last session alone. A
carry naming itself `with` is refused. `with` never reaches the
session's inbox. A blank reason is refused, by
the command and by the node. A parked session its quest's record doesn't hold alone,
as one no record holds, two hold, or another quest's does, is passed
over, never told, since the node would refuse its steer and so stop the
carry over a session asleep: it stays here, and `find` and the last
line name it. One running is told, and its refusal stops the carry.
The quests' records are read only for an ordered carry, which is
refused when they can't be. With no session of the quest here, or only
parked ones passed over, it is refused too: only a session's steer
proves who orchestrates it, so only the person carries what the quest
left. A session that won't go, as one holding a
lease, mid-push or mid-rebase, or with background work running, writes
`<session>.refused.json` in the handover folder, `{"session", "why",
"at"}` and nothing more, with `at` in RFC 3339 and `session` the one
the file is named for, and the carry fails at once with `<address>
refused its carry: <why>`, never waiting it out. The harness writes it
whole, beside the folder's files and renamed into place. Only a file
changed since this carry began, saying a time since, counts; one
changed before is passed over, read only to learn whether one that
named another session has mended, and one that can't be read yet is
read again at the next look. One naming another session than its
file stops the carry. Each session it carried starts with `pi-carry
arrive ... --by=<address> --why=<reason>` after the person's arrival
words, each value joined to its option so a reason opening with a dash
is still the reason, `by` taken from the node's answer, never from the
command line or the session's done file, so it arrives saying who
carried it and why, never as the person.

The node that kept a carry serves it in the daemon interface as a
`carry` record for a day after it was kept, or after it settled, its
id the machine whose node kept it, the carried session's and `at`, as
`kestrel:s-harbour:2026-11-16T08:00:00Z`, holding `machine`, and `at`,
`by`, `session`, `address`, `quest`, `from`, `to` and, where the line
has one, `why`, as kept,
`settle` once it settled, and `state`, judged from what the node sees
itself, never from what a session or its orchestrator says: `refused`,
with `refused` saying why, once the session wrote a refusal
since; `arrived` once it runs on `to` as itself, and only then, as the
carry's answer judges it: seen ended on `to`, or with a session of its
quest running there under another id, the answer fails, so the carry
stands `carrying`, and `stuck` in time, saying which;
`back` once it runs here again after its done file was written since,
or, running nowhere, once a session of its quest runs here and none
runs on `to`; `carrying`
once it is gone from here, by its presence ending or running somewhere
else; and `ordered` until then. A session of its quest counts only
when it was begun since the carry was kept, as its pi session's id, a
UUID of version 7 and of RFC 9562's variant, says, so a sibling
already running on either side says nothing. Its begun time is its
machine's clock and the carry's this one's, with no slack, since the
session a carry brings up begins minutes after it. One whose id says
nothing of when, or says it begins more than five minutes past this
node's clock, or any session of a carry naming no quest, never counts.
Where the session ran elsewhere and was let go, it ended there. A
carry that settled stands `arrived` while its session runs nowhere,
as settling took it, until it is seen back. An `ordered` or `carrying`
carry kept half an hour ago or more stands `stuck` instead, with
`stuck` saying why: still running here, running on a machine other
than `to`, ended on `to`, its quest running on `to` under another
session, or neither it nor its quest seen on `to`. Stuck is for the person
alone: settling, and a session's end, judge a carry as it stands
however long it has taken. Its `state`, `refused` and `stuck` are
live. The chain and asker
stay in the file, which proves them. Each node serves the carries it
kept, and those each linked machine's node told of in a `Carries`
frame while a link carried it within the last day. Of those, `refused`
and `left` are as that node told them, since only its machine's
handover shows them, and where the session runs is as this node sees
it, so an arrival shows at once and a refusal within a minute. Once no
link has carried a machine for a day, what it told is let go.

A carried session leaves its worktrees on the machine it left, so that
machine's node lets them go once the carry is done with them: once a
carry it kept from here stands `arrived` and was kept more than a
day ago, it runs `pi-carry settle <quest> --session <session>`,
off its loop and in its own environment, saying in its log when that
takes over a minute and waiting on it, never ending one part way
itself. A service manager stopping the node ends it too, as it ends
what the node started; a node stopped alone leaves it running. A
carry whose session this node saw arrive stands `arrived` for
settling while its session runs nowhere, as when it ended there or
is on its way somewhere else, until it is seen back here. A node
started afresh has seen none arrive, but takes one with a line in
`settles.jsonl` as arrived until it sees its session back here, since
it stood `arrived` when asked. It looks as presences
change and each minute, at the newest carry of each session kept
within the week; never at one standing `refused`, `ordered`,
`carrying` or `back`. Settling goes by the carried session
alone, never its quest, since another session of the quest on `to`
doesn't show the trees this one left were taken. Settling lets go of each tree holding
nothing the carry didn't take, and otherwise keeps every one, saying
why. `pi-carry` itself settles nothing of a session its own session
record says runs here again, and keeps each tree the work broker's
record says a live session holds or a running process works in. It
reads each of those once, before letting any tree go, taking a record
or a process it can't read as nothing there. So a tree entered or
edited between those reads and the letting go is let go all the same,
its edits with it, whether the carried session came back or anything
else did. The node can't stop a settling it sees the session back
during, and keeps `settled` where `pi-carry` answered so. What it
came to is kept as a line of `settles.jsonl` beside `carries.jsonl`:
`carry`, the carry's id without its machine, `at`, and `did`, which
is `settled` with `let`, how many trees it let go, or `kept` with
`why`. Where `pi-carry` answered and settled nothing, by
its `failed` line, an end saying nothing it settled, or any other
exit, `why` says which, with `again`, `true`. Where its quest or
session begins with `-` and would be read as a flag, or it names
none, `pi-carry` isn't asked and the line has no `again`. Each carry's
newest line stands, even for a node started afresh: one without
`again` for good, so its trees stay, and one with `again` for a day,
when `pi-carry` is asked again while the carry is within the week,
since a shell or an editor standing in a tree may have left it since;
past the week nobody asks. Once a `kept` line is kept, the node tells
the carried session, at the address its carry names, wherever it runs
now: a finding from `mycelium@<machine>` saying its trees stay, why,
as `pi-carry` put it, and whether `pi-carry` is asked again, so the
session takes what's in them or lets them go. Once a `settled` line
follows a `kept` one, it is told they're let go since. It isn't told
where its line says what the one before it said, where the trees were
let go at first, nor where its session came back here, since the trees
are its own again. It is told at most once: a send that fails, or a
node stopped between keeping the line and sending, isn't tried again.
As the node keeps a line, it lets go of each kept more than a
fortnight before, since its carry was ordered before then and is no
longer looked at, and of any torn by a write cut short. One whose
`at` can't be read, or lies more than a fortnight ahead, stays, since
it wouldn't fade by itself, and each time a line is kept the node
names it on standard error, by its carry or else its line's number,
until it is removed by hand. The fortnight is twice the week, so a
clock stepped back by less than a week brings no carry back without
its line. A node keeps one line at a time under a lock on
`settles.jsonl.lock`, which holds too between two nodes given one
state folder, writes the file aside and moves it into place: a reader
sees the old lines or the new. Where it keeps a session seen back,
which it does on its loop, it asks for that lock for two seconds at
most, and once it gave up each such keeping after asks once, until
one has the lock or fails another way: a line not kept so is tried at
the next look, as
one whose file can't be written is. A settling keeps what it came to
off the loop, and waits on the lock for as long as another holds it,
saying so in the log each minute. The file aside is made anew,
through no link left where it goes, and with the mode the file has.
One with
`again` whose session this node sees back here gets a line without
it, `why` saying so, at each look until that is kept, as does an
answer kept once it was seen back, since only a node that saw it come
back knows; a session back and ended again while the node was stopped
isn't seen. Trees let go don't come back if the node or `pi-carry` is
rolled back, though each one's branch still names its commits. What
asked nothing keeps no line: a `pi-carry` that didn't run, or one
that refuses the form as asked wrongly, with its exit 2, as one from
before settling gives, or 64, as core.nix's exit table spells that
refusal. That, and an answer lost, as when a signal ends the settling
or its line can't be kept, is asked again only once the node starts
afresh, which settling allows. Where the
file can't be read, nothing is settled. The carry's record then holds
`settle`, `{"did", "let" or "why", "again", "at"}`, its newest line,
and is shown for a day after it settled as well as a day after it was
kept, on every machine its `Carries` reach.

On a machine where no person works, a carry's line also keeps
`held`, the id of the hold its session runs in here (A Held
Session). Such a session marks that hold parked as it leaves, with
`mycelium holds self park`, so its holder keeps it though the
program ended, and this machine holds the session until the other
does. At each look the node lets go, as `holds <id> end` does, each
hold named by a session's newest carry from here that stands parked
once the machine it went `to` holds that session, and says so in
its log. That machine holds it once two things are so: the session
wrote its done file here since the carry was ordered; and the one
presence this node keeps of the session stands on that machine,
whose node says a holder there keeps it, which its link writes into
the presence it carries as `heldAs`. A presence alone is its
session's word, so it lets no hold go, and one on any other machine,
or back on this one, is all the node sees of the session, so neither
does it. One refused or back keeps its hold, as does a hold another
session stands in here, running or parked. Where carries of two
sessions name one hold, the newest judges it alone, so a session
carried on from it later and held nowhere yet keeps it. So does one
whose program runs: the look passes it over, and the end reads the
hold again as it starts and keeps one whose record no longer says
parked, or
beside which a wake stands, saying so; while that wake stands each
look says both lines again. Only a wake not yet taken keeps a hold:
its holder takes one within a second, its record says parked until
the program it starts has had its turn, and a key or a steer wakes
one with no file. One woken so, or after that read, is ended all
the same, as its session is held elsewhere: a holder told to end
before its program started starts none, and a program just started
goes as its holder ends it or as its terminal goes. A hold being let go
is not ended a second time, and one that couldn't be ended is said
once and left to `mycelium holds <id> end`, until the node starts
again. A carry whose line names no hold lets none go: the person's
own carry keeps none, so a hold parked for one stands until it is
ended by hand. A room that sees its sibling's sessions only as the
stubs a home node relays reads no holder of theirs, so it keeps such
a hold too. A session that marks nothing ends its hold as it leaves,
as before.

A carry the person's own login asks, with `mycelium carry` or the
one-act `carry` ask, is kept in `carries.jsonl` too, as each `carry`
steer reaches a session here, and only where the asker was the
person's own, as this node judged it or, for a carry a link brought,
as the linked node said it checked: `by` is `person`, as the node
judged it, since a steer giving `by` is refused, and `fence` is the
fence its session runs in then, the stricter of what it claims and
the strictest it was seen in, which the start bringing it back
declares at least. It holds no `why`,
`asker`, `chain` or `source`, since the person gives no reason and is
asked by nobody. Its quest is the one whose record the node serves
holds the session running here, never the quest its presence claims.
Where the quest's sessions run on another machine, the one-act carry
is asked of that machine's node through the link, which keeps it so.
Before it asks, a node that shares quests gives the machine the carry
goes to a seat on the quest, where it knows that machine as one its
links serve as a worker, or as a room it names for agents, which
reads as no worker from this node's start until its link is back:
the session carried
there writes the quest's record where it lands, and this node takes
nothing a worker says of a quest it never gave it. Whether that
worker takes carries is the asked node's to judge, so one this node
reads as taking none is seated all the same. A seat or a gift to
write that stands is left; a gift to read becomes the seat. The log
says the gift, and that it stays until the quest
ends or `mycelium unshare QEST-... --from MACHINE`. A seat given to a
machine that was given nothing of the quest is taken back where the
carry can have started no session there: no link took the ask, or
the asked node's refusal opens as its own of this carry, to this
machine, at the step `find`, `push` or `share`. A refusal at a later
step, or worded any other way, and an answer lost once the ask went
to a link leave the seat, since taking it back would leave there
what a session that did start writes of the record. A carry asked to
the machine the quest's sessions run on already leaves it whatever
the refusal, since they are there. Asks of one carry that are out at
once share its seat: one refused while another is out leaves the seat
to that one, and the last of them answered takes it back only where
none of them can have started a session, whichever gave it. An ask
dropped with no answer counts as one that may have. What the asks
found is kept in the node alone, so the ask that gives the carry's
seat first marks the carry as asked: a file
`asking/<machine>/<quest>` in the shares' state, holding the machine
it is asked of on one line, and on the next, where that ask marks
the machine as beginning the quest too, `began it for this carry`.
The mark goes once the last ask of that
carry out is answered, whatever the answer, after the seat is
settled; it stays where the last of them, or the one that gave the
seat, is dropped with no answer, whatever asks of that carry come
after. A node that starts on one
has no answer to that carry, stopped as it waited or having
dropped the ask, and settled nothing: a seat that still
reads as the carry's own is left, since a session may have started
there, and the log says so once, naming the machine asked and
`mycelium unshare QEST-... --from MACHINE`; of one a person gave
anew since, or that stands no more, nothing is said. Where the
mark says its ask marked the machine as beginning the quest too
and that mark stands, the log says once that it is left, and that
taking the seat back by hand leaves it. The carry's mark goes
either way; the folder it lay in stays. The seat given
so is marked as the carry's own: its mark in `given` holds the one
line `seat for a carry`, ended as a line is, and it is served as
any seat is. It is written aside, as `given.new` in the shares'
state, and renamed into place, so no look reads it empty, as a
gift to read. A person's word that gives the machine the quest
writes the mark as their gift from then, whether `--seat`,
`--write`, `--read`, `--attachments` or a share that only names the
machine, and the log says so where it stays a seat. The mark is
read again once the carry is refused, whatever the asks found, and
one that reads as the carry's own no more is left: the refusal says
that it was given anew since, or stands no more, and names no way
to take back what a person gave. Of the carry's own the refusal the
person is answered ends with which it was, and how a seat left is
taken back; the log says the same. The marks in `given` are written
and taken holding a lock on `given.lock` in the shares' state: each
word of a person's that gives a machine a quest or takes it back
holds it, as does the carry's seat as it is given, and as it is
taken back, its mark being read once more under the lock. So a gift
made as the carry is refused stands before that look and is left,
or waits until the seat is gone. A lock another holds is waited on
for five seconds and no longer, by the node and by a person's word
alike, since the node asks for it holding a quest's ledger and its
count of the carry's asks. Where the lock can't be had the
seat is left, and the refusal says how it is taken back by hand.
Whoever holds a quest's ledger too takes that first; reading a mark
holds nothing, nor does a quest's end, nor a node's start as it
says what a carry left. A seat an earlier ask gave, and
one raised from a gift to read, marked as the person's as that gift
was, stand whatever comes. Nothing is shared
with this node's links again for it, so a sharing the person stopped
stays stopped. A seat that can't be marked refuses the carry before
anything is asked. A machine of the person's own is given nothing,
nor is one this node doesn't know. No seat is given on a quest this
machine doesn't share, one that ended among them, since none of it
is served and no end would take the seat back; nor on one a person
stopped sharing here, whatever ledger of it is left, or one shared
here only for the quests under it, since a worker's link is served
neither. Nor is one given while a file of the quest's handover on
this machine names a secret, or while that can't be told: a machine
seated on a quest may ask that handover by name, and a carry made
from here gives no worker such a one. That look is made once, as
the seat is given, and of the handover alone, though a machine
seated on a quest may ask by name any file of a scratch folder the
quest's ledger shares. What is written to the handover after, and
each other folder, is judged by name instead, where the machine
doesn't hold the quest by a person's word, as one whose seat is
the carry's own doesn't, nor one whose mark can't be read: a file
whose name, or a folder's above it, says it holds a secret is
refused as it is asked and stays home at each look and each send,
whenever it was written and whatever gift stood when it was first
named. The log says so as it says any ask by name refused, with
the word that gives the seat by hand. A seat a person gave is sent
what they shared. The quest's ledger is held
from that judging until the seat is marked, so no end or stop of
the quest comes between the two, and the seat is looked for once
more under it, so two asks of one carry begun together give one
seat, the carry's. Where the seat is withheld the
carry is asked all the same, and the log says why and that
what is written where the session lands stays there. A quest a
worker began is here by a worker's word alone, so a machine given
nothing of it is seated on it as one that began it too: this node
marks it in `begun` for that machine, as one taken up, before it
gives the seat, and refuses the carry where it can't. What that
machine writes of the record then comes home, and no gate's file
and no outbox file is taken from it of the quest, nor any gate it
asks of it answered, as of one it began itself. Whether a worker
began the quest is read from this machine's `begun` alone, which
marks those a worker began through a link to this machine: one a
worker began through another of the person's machines reads here
as a quest no worker began, and is seated as such. Where the marks
there can't be looked at, the machine is given no seat and no mark,
since nothing then says by whose word the quest is here; the log
says so, and the carry is asked all the same. The
mark made stands while the seat does, and after: a later gift of
the quest to that machine answers it no gate either, and it counts
among the 64 of that machine's that stand here. Only the carry
whose ask made it takes it away, as its mark as asked says: with
the seat it takes back where it landed nowhere, or where that seat
couldn't be marked. One that stood before the ask is left, as is
one whose seat is left or was given anew by a person; so is one of
a node stopped between making it and the seat. A machine
the person gave the quest to read is seated with no mark. The log
says which.
Once that node answers that it carried, the node that asked keeps a
line too, in `carries-asked.jsonl` beside `carries.jsonl`, of each
session the answer names by address that it saw living there in that
quest itself as it asked: `at` when the answer came, `by` `person`,
`session` the id it holds that session under, never one the answer
gives, its `address`, `quest`, `from` that machine, and `to` the
machine the ask named, whatever the answer names. An address two
sessions went by there keeps no line, nor does a session held under
no id or whose presence doesn't name the one it is held under, nor
any past the first sixteen an answer names, nor one it names by no
address or names again; the log counts those the answer named that
kept none. Once its lines are added, each in one write, the file lets
go of those kept over a day ago, of any that is no line with a time,
and of all but its two hundred newest, since none older is told, nor
more at once. A node keeps one carry's lines at a time under a lock
on `carries-asked.jsonl.lock`, which holds too between two nodes
given one state folder; where any line is to go it writes the file
aside, syncs it and moves it into place, so a reader sees the old
lines or the new and a stop part way leaves those it held, the file
aside made as the settles' is. Where the
file can't be written again the lines added stand; where the lock
can't be had, or another held it each time it was asked for through
a minute, which the carry's answer waits out, they are added without
it and none is let go. The log
says either. A keeping that holds the lock still, stopped part way
through writing the file again, writes over lines added so as it goes
on, which no log says. A carry that failed or was refused
keeps no line, nor does one whose answer never came, as where the
link dropped while it waited, though its session may have gone all
the same. These lines are told with the node's own carries, each by
its time, as `left`, and nothing settles by them; where the file
can't be read none of them is told, the log saying so once.
A carry naming no machine but this one, or of a session no quest's
record holds running here, is carried with no line, since nothing
settles a carry without its quest, and the node's log says why, as
it does for a carry whose asker's process it can't tell as the
person's own login. One that can't be kept isn't carried, so its line
is kept before the steer is delivered: one delivered with no line
would leave its trees to nobody. A steer that then fails leaves its
line, which stands `ordered` while its session runs here, so isn't
settled. A kept one is served, told to linked machines and settled as
one an orchestrator asked is. A one-act carry
asked of a node its quest doesn't run on is kept where it runs: that
node takes the asker as the person's on the word of the node that
asked it over the link, as it takes any steer a link carries, then
steers its own sessions through its own socket, where it is the
person's own login. A steer a link carries to an inbox keeps no line,
since that end knows no sessions or quests.

### A Session Carrying Itself

A session carries itself with a steer `{"act": "self-carry", "to":
<machine>, "why": <reason>}` to its own address. The node proves who
asks as it does for a carry an orchestrator orders, by the client's
process, never by what the session says, and takes it only where the
session asking is the session carried; any other is refused, naming
who asked. It needs no orchestrator and no quest's record to prove it,
and never speaks as the person. Its ground is judged as an ordered
carry's, never looser than it stands on, and it is told to the session
as `ordered-carry` with `by` and `from` its own address, so it arrives
carried by itself for its reason, answered `Steered` with that `by`.
It is kept in `carries.jsonl` with `by` its address, `asker` its
session, `itself` true, and the quest the quests' record holds it in,
or else the one its presence names, since only its own trees settle.
`mycelium carry QUEST --to <machine> --itself --why <reason>`, run
from the session's own pi, asks it for the session `PI_SESSION_ID`
names: the quest's other sessions here stay and are named in the
Find line and in `skipped`, and what none of them held stays with
them, so the quest's own trees aren't carried. The command ends once
the session is told, answering `handed`. The node carries on from
there, in the background, saying each step in its own log. It waits for
the session to carry and end, then shares and starts it on the other
machine, carried by itself. Only that session's done file starts there,
and the quest's where no other session of it runs here. Those steps are
asked of the node as the session was judged when it asked the carry,
while it still ran: who asked, the session its start counts toward, and
whether it was shown unfenced. Its start is judged as a client's would
be on every other count. A node sharing no quest refuses the carry.

### A Machine Easing Itself

A node run with `--eases` looks each minute at what its machine would
do to ease itself, judging only by what it reads, and does none of it
but where `--eases-carry` says to make its carries. It reads the
realm's balance as `mycelium balance --follow` does and holds what
is seen in most of the last ten readings. A machine kept lively is
over there once past its ceiling, as placement judges it, so it
carries to one with room though its queue names no limit it is past;
past its ceiling alone, it puts none to sleep. Once its readings have said
for ten minutes that its machine is over its limits, whether or not
another has room, it would put its sessions that wait to sleep where
they are while it is past its memory limit in eight of the last ten
readings and in the latest, since a sleep frees memory and needs no
other machine. A machine over on its processor alone puts none to
sleep, since a sleep eases a busy processor nothing. A lone reading
saying otherwise, between hot ones, breaks nothing, a sleep before it
or not, though nothing is done on that reading itself; a second in a
row starts the ten minutes again, as does a reading five minutes or
more after the lone one. While it is held over while another has
room, in the latest reading too, and the readings five minutes after
the first sleep of its spell over still say over, it would carry one
session to a peer, or a worker whose `declared` says `takes_carries`
and that the node names with `--eases-onto MACHINE`, once for each
(a worker's word is only its own, so one unnamed takes none),
with room in the watch and in the latest reading, straight away where
it put none to sleep; while none has room it
carries nothing. Sessions that wait anew meanwhile sleep too without
putting the carry off, and once the five minutes are past they sleep
only where nothing is carried; while it is short of memory, one that
has never slept is never carried. It carries the smallest log first,
placed as any work is and onto ground as firm, ground that isn't left
out before placing: on the person's own machines first, and only
where none of them takes it, on the best of the workers, each named
so placement lets it take the work. Rooms and workers alike are ranked
as placement ranks machines: by how each stands, and of those heard, one
kept lively after one that isn't; then one not `cordoned`, which is
being emptied, then the most headroom, then by name. That order is among
the machines one step weighs, and the steps keep theirs: the best of
the person's ground in the cloud, a room or a machine of theirs there,
takes a session before any of their other machines while it is heard,
not saturated and within its limits, kept lively or not. Where it is
unheard, saturated or over, the one of their other machines placement
chooses goes before it only where that one stands better, heard and
within its limits before over, over before saturated and saturated
before unheard, whatever else either says, and the reason says how
the cloud ground stands. A cordon alone reaches across the steps
besides, and only so far: where that best cloud ground is heard, not
saturated,
within its limits and `cordoned`, those of the person's other
machines that carry no taint they would rather not take work for,
`cordoned` among them, are placed for the session first, and the one
placement chooses of them goes before the cloud ground where it is
heard, not saturated, within its limits and not kept lively, and
the reason says the cloud ground was passed over as it is cordoned,
so being emptied. Where none stands so, the cordoned ground still
takes the session: a cordon sends none to a machine kept lively, on
its battery or standing worse. Only the best
cloud ground is asked of, so one kept lively that a cordoned one
ranks before isn't weighed against theirs. Any machine
that takes a session while `cordoned`, one of the person's own too, is
said to take it though it is being emptied, unless it is unheard,
saturated or over, which is said in its place. A worker takes no strict
session, its strict fence being its own word, and one that leaves
takes none, since a carried session lasts. A session in a turn,
on the person's screen, written in by the person (its presence says
`"driven": true`, and only `false` says not), orchestrating other
sessions, holding a lease
or a heavy run, or whose quest runs elsewhere too stays. So does one
it can't tell any of these of. A session waiting on a secret's release
or a password prompt waits inside its turn, so it stays as one in a
turn. What a session is part
way through is told only once its presence says `"leases":
{"background": true}`, its harness keeping a lease for each background
run. After a carry it would carry none for five minutes, nor while a
carry it made to ease itself is still ordered or carrying, by the
carries kept here, since neither machine's readings say what that
carry eased until it lands; one ordered half an hour ago stands stuck
and holds nothing, nor does one its session refused as it was told,
while the node runs on. It would carry at most 48 in a day, or as
many as `--eases-carries-a-day N` tells it, none where that is 0;
the five minutes after each carry hold whatever it is told, so no
count buys more than twelve an hour. Its log says the count its looks
run on once it eases, which is once the carries kept here and its own
lines are read, and whether it makes its carries or only says which.
A carry it only said counts within the day as one it made, so a node
told a small count after a day of only saying may carry none at
first. A build older than the flag refuses it and ends, so name it
only once every build the machine may start, one it is pointed back
to included, knows it.
A node told `--eases-onto-file FILE` carries only onto the machines
the file names, a name a line past blank lines and those opening `#`,
each as a worker named by `--eases-onto` is, and onto no other,
the person's own among them: so a machine lent to work sheds onto
the others lent as it is, and is told which as they come and go. The
file is read at each look, and trusted as the links file is: it is
refused where it isn't a plain file, another user than the node's or
root owns it, or its group or anyone may write it. While it can't be
read, or names no machine, the node carries nowhere. Its log says
what the file names, or why nothing is carried, whenever that
changes. What a look keeps still reads the realm whole. Write the
file whole by renaming, since a look may read one part-way written,
which only leaves machines out until the next. An older build
refuses this flag as it does that one.
A session moved
by anyone stays put for a day, by the carries kept here, and nothing
goes to a machine a session came from within the hour, nor to a Mac
whose node doesn't say `fences_held` but a session shown unfenced
(see The Socket). A strict session goes only to a machine of its own
system, by each machine's `system`, since a Mac's strict fence reads
more of the home folder than Linux's: carried across, it would land
looser though both say strict. A machine that names no system is
taken as another. As with every carry a node makes (see A Carry an
Orchestrator Orders), only the person takes such a session across.
Nor does anything go to a machine whose facts are too old to place by
(the `stale` flag, past 150 seconds), since it may have filled up
since it was heard, or its link may be down.

Each choice to sleep or carry, and each change in why it does nothing,
is a JSON line in the state folder's `eases`, a file each day of at
most 8 MiB but for carries, the folder its owner's alone. Each line
holds `at`, `would: true`, `choice` (`nothing` with `why`, `sleep`
with `sessions`, or `carry` with `session`, `to` and `why`) and the
`reading` it was chosen by. A sleep made only because no carry could
go adds `why`, why none of those already asleep was carried. A
carry's line adds `holds`, what the
session's own process holds where it has one: `memory` resident in
bytes, and `cpu` in cores over the last ten minutes. What it would
have done counts in its memory, and a carry in its lines too, so a
session it would have put to sleep counts as asleep, and one it would
have carried as gone. Nothing reaches the record of carries.

Run with `--eases-carry` too, the node makes each carry it chooses,
as it would an orchestrator's ordered carry and onto ground as firm,
but by `node@<machine>`, its own name, never the person's or an
orchestrator's. The session is found as an order finds it: the one
session here by its address, in capitals, and not in a turn. Its
quest is the one open quest the quests' record holds it in, never
what its presence claims; where the record is unread, holds it in
none or several, names it by more than letters, digits, dashes and
underscores, or names another than the quest its presence claims,
it isn't carried, each said apart. The look judges a session's
fence as the carry does, so one claiming none, or looser than its
process has shown, is never chosen. Carries from here are judged
and kept one at a time. A session carried by anyone within the day
stays, whether this node kept the carry or another machine's node
told of it, and one whose carry was refused isn't chosen again within
the day, across the node's restarts too, and may be once the day
is past. Its record
of carries keeps it first, with `by` and `asker` that name, the
session, its address and quest, `from`, `to`, `why`, a `source`
saying the node chose it by its own machine's reading, and that
`reading`; then the session's inbox is told `ordered-carry` with
`from` and `by` that name. Its line in `eases` then says
`would: false`, and where the carry was refused, `refused` says
why: one refused for ground no firmer, a machine not the realm's,
or a session no longer here is neither kept nor told, and one whose
inbox refused it stays kept. A refused carry still counts as one
made, toward the five minutes and the day's count. It still puts no
session to sleep, so the sleep it would have made only delays a
carry by the minutes it waits to see whether sleeping eased it.
An orchestrator's order after the node's carry still stands, as
one order after another does. A session's harness takes such a carry only from
its own machine's node, and lands it saying which node chose it.

Run with `--eases-sleep FOLDER` too, the node asks the harness to
park each session it chose to sleep, rather than only saying so. The
folder is the harness's: for each session it writes a file named by
the session's own id, as its presence's `session` says it, holding a
line of `at` and `why` for whoever reads it, the file mode 600 and
written whole before it takes its name, never through a link. It
makes the folder mode 700 where it isn't there, and asks nothing in
one there that isn't this account's or that another can write in; it
changes no mode of one there. A session's harness reads only the
file named for its own session. The harness parks such a
session once it is idle and its own park rule holds, so one with
anything running, queued or waiting on the person stays awake, and it
takes the file back once the session wakes or closes. The node asks
for no session in a turn, none of another machine, none whose
presence names no id of its own or one another session it knows of
names too (a session it doesn't know of can't be told apart),
none whose id names more than letters, digits, dashes and
underscores, and none that neither a holder nor a host keeps, since
that is what would wake it. Nor does it replace a file of a session's
name that isn't an ask (a link, a folder, a pipe, a socket or
another's file), nor take one back, and opens none but a plain file;
such a session is refused for good. One there as it looks is caught,
not one made while it writes. It takes back what it asked once its
machine's readings have said for five minutes that it isn't past its
memory limit, however busy its processor, and as its easing task
ends; and as it starts, every file in
the folder that reads as an ask or a half-written one, since what
made an earlier node ask isn't known to hold, leaving any other file
there and saying in its log how many it took. It takes nothing from a
folder that links elsewhere, isn't this account's, or another can
write in. What it can't take back or can't read it tries again at the
next look, but for a start sweep refused whole, which its log says. A
reading whose time can't be told counts toward no five minutes. Only
sessions it asked count as put to sleep, so the next sleep waits its
settling only after one; a session whose ask couldn't be written may
be chosen again by three looks, then is passed over, like one refused
for good, until it is next seen in a turn. A session whose ask was
taken back may be asked again in a later spell
over. The sleep's line then says `would: false`, `asked` by each
session's record id to its own, and why each other was `refused`.
A node no longer run with `--eases-sleep` takes nothing back, so empty
the folder when dropping it, or start the node with it once more.

Whether its own machine is over it judges only from what the kernel
says, read afresh each look and kept in memory: the `some` `avg10`
processor, memory and I/O pressure in `/proc/pressure`, and the memory
free in `/proc/meminfo`. Over is the queue's lines judged by the node:
processor pressure of 70 or more, or memory pressure of 10 or more on
a machine with under a fifth of its memory free. The kernel's pressure
is machine-wide and counts a lane stalled at its own memory cap, so
with more free it is that lane's, not the machine's.
The queue's record, the store's facts and every presence are files or
words a session can write, so none of them moves that verdict. A
machine whose kernel says none of this, as a Mac's, whose files can't
be read, or which runs within another, whose kernel doesn't see its
host's work, is never over: it never eases itself, and its line says
its own pressure can't be felt. Every other machine's room, and so
whether it has room to take a session, is as its own node said it over
the link, from that machine's queue. The queue's record also still
names the sessions holding a heavy run, which can only keep a session
here.

A session orchestrates others where this node's record of
orchestrations holds a claim of its naming a quest, or where the
quests' record names its quest as another quest's `orchestrator`, or
where another session says in its presence's `orchestratedBy` an
address the session goes by, in any case, while that session runs,
waits parked on this machine this boot, or is out of reach and its
link dropped within the hour. That hour is of time this node has seen
it gone, its `unreachableSeenFor` and the time since its
`unreachableSeen`, each marked on this node's own clock, or the time
since `unreachableSince` where this run hasn't seen it, so a doubt lets
the lane go; a clock set behind adds nothing seen. Never from when the
lane's machine says it wrote it, since that clock may be another's and
an idle lane leaves it old. What earlier runs saw is kept, so a node
restarted more often than hourly still lets a gone machine's lanes go.
A lane parked elsewhere never
reaches this node, since links send only the sessions that live. A
machine closed or retired may stay in the realm's records, never
leaving, so a lane out of reach longer holds its orchestrator no
more. A lane is parked this boot where its presence names the
machine's boot; where either names none, as on a Mac, where its
machine wrote it since the boot began. Where neither can be told, or
a lane is out of reach since a time no store marked, whether it counts
can't be told, which keeps its orchestrator here as anything unknown of
a session does, and the reason line names that lane, after any that
counts. One that has ended counts no more, and a
session naming itself orchestrates nobody by it. Where only a lane
says so, the reason line names the lane and where it stands, one
running before one parked, and that before one out of reach. A lane
counts even while the record can't be read. Like `driven` and every
other reason a presence gives to keep a session here, that word is
believed unproven, since all it can do is keep a session where it is.
A claim naming no quest orchestrates nobody, since any session may
make one of itself, where a lane's word is another session's.
An orchestrator is never put to sleep either, since asleep it steers
nothing. While the node's record can't be read, or the node serves no
quests' record, hasn't read it whole or finds its file or folder not
there as it was last read, though it be there since, whether any
session orchestrates can't be told, so none is put to sleep or
carried, and the line says why as `orchestrators_unknown`. A line is
kept whenever that why comes, changes or clears, though nothing else
changed, until the day's file is full. A node with no quests' record
served therefore never eases.

The day's carries are counted twice, and the larger counts. One count is
what the node remembers: what it did since it began, and from when it
began, each carry its own lines in `eases` say it made, or would have,
within the day, and each carry the record of carries keeps `by`
`node@<machine>` and `from` here, a session in both counted once.
Only a node run with `--eases-carry` writes such a carry. Its own
lines are read from each day's file from yesterday's on, a name
that isn't a day's passed over, and a line it can't read, torn
by a stop part way, counting for none; a line kept after a torn one
starts a line of its own, and a carry is kept however full its day's
file is. A torn line in the record of carries counts for none too,
though it end part way into a letter, and the carry kept after it
starts a line of its own. In either file, a line holding a byte no
letter has counts for none, never as some other session's. While a
day's file, or the folder's list of them, is there but can't be read,
easing doesn't begin, saying why in
its lines, or on its standard error where those can't be written
either. The other count is the record's lines by `node@<machine>`
from here within the day, read at each look. That
record is the person's file to edit, so one cut short lifts no limit,
even across a restart while the node's own lines stand; one that can't
be read stops every carry, saying why. A carry kept by
`node@<machine>`, or said in its own lines, also starts the five minutes
after a carry and pins its session, across a restart. A line dated
ahead counts until a day past its time, which can only hold carries
back.

## Realm Flows

Realms are kept apart, but a machine's configuration may open a flow: a
one-way road for text from one realm into another, such as personal
into work, which never opens its reverse. A realm's node is given the
realms its messages may go to (`--flow-to`) and those it takes from
(`--flow-from`); a crossing happens on a machine running a node of
each, between those two nodes, and nowhere else.

Only a message whose sender names the other realm crosses, sent to the
node's socket as a `Send` with a `realm`; nothing crosses by a guess
from an address no session here has. It crosses as text alone: its
`from`, `groups`, `intent`, `text` and `re`, under the id it was sent
with, and only as a `fyi`, `finding` or `question` to peers by address
(`peer.16v6f4`), since a hold or a pivot changes what other sessions do
and a group such as a quest's or `#machine` belongs to its realm. No
share, start, steer, presence, lease, machine or file ever crosses.

Both ends judge it. The sending realm's node hands a message across only
under its flow to the other realm, to that realm's node at
`<runtime>/mycelium/<realm>.sock` as `{"Cross": {"message",
"from_realm"}}`; the receiving realm's node takes it only under its flow
from the first, and only when a session of its realm, on any machine,
goes by an address it names. It writes the message into its realm's mesh
with `"fromRealm"`, so its sender can't pass for a local peer, and its
links carry it on as any message. A message it already holds, as one a
second machine of both realms crossed first, is answered as sent and
not written twice. A crossing made on one machine leaves nothing in the
realm it left.

A machine with a flow but no node of the other realm, as osprey has
none of work's, keeps the message in its own realm's mesh marked
`"forRealm"`, which no session there hears and the node lists to no
client. Links carry it as any message; a node with the flow on a machine
that runs the other realm's node hands it across as it arrives, and
every minute again while that node doesn't answer. One the other realm
refuses is said to its sender in its own realm, as a `finding` from
`mycelium@<machine>` answering it. A message waits at most the mesh's
week.

Nothing crosses back, an answer included: a crossed message can't be
answered on the mesh, since an answer is still its realm's text. Each
node keeps every crossing it judged, taken or refused, as a line of
`crossings.jsonl` in its own folder: `at`, `from_realm`, `to_realm`,
`from`, `to`, `intent`, `id`, `taken`, and `refused` (`code`, `why`)
for one that wasn't. A message judged for good there isn't handed across
again when the node restarts.

## The Socket

Each node serves one unix socket, `<runtime>/mycelium/<realm>.sock`,
reachable only by its account. The runtime folder is `$AGENTS_RUNTIME_DIR`
where that is set, else `$XDG_RUNTIME_DIR`, and on macOS, which has neither,
the account's cache folder as `getconf DARWIN_USER_CACHE_DIR` names it. The
harness's machine queue keeps its record there too.

On macOS the runtime folder was the account's temporary folder, `getconf
DARWIN_USER_TEMP_DIR`, until a fenced command's `TMPDIR` hid it. For one
release, while a node, a holder or a pi host started before the move may
still serve there, each side finds the other in either folder. A client
looks for a socket in the temporary folder when the cache folder has none.
A node also links its socket in there, unless a live node serves there or
it was given `--socket`, so a client started before the move reaches it.
Held sessions stay in the temporary folder for that release, so a node of
now finds what a holder of then holds. None of this applies where
`$XDG_RUNTIME_DIR` names the folder, or `$AGENTS_RUNTIME_DIR` names one
other than the cache folder. The disk guard keeps its status where it
always has: in `$XDG_RUNTIME_DIR`, or on macOS the temporary folder.

It speaks as niri's does: a client writes one request as a JSON line and
reads one reply, `{"Ok": ...}` or `{"Err": "why"}`.

| Request | Reply |
| --- | --- |
| `"Sessions"` | `{"Sessions": [session]}`, this machine's and others' |
| `"Machine"` | `{"Machine": machine}`, this machine as measured now |
| `"Machines"` | `{"Machines": [machine]}`, this machine first, then each other |
| `"Builders"` | `{"Builders": [builder]}`, the builders it sends Nix builds to |
| `{"StartedBy": [held]}` | `{"StartedBy": {held: address}}`, the starter its book names for each held id here, the rest left out |
| `{"Fared": {"machine", "lines": [[id, fare]], "made"}}` | `"Noted"`: how lines fared on its link with `machine`, in a word made at `made`, said by an end that runs apart from the node, and refused from a process that doesn't hold that machine's claim (A Link) |
| `"Offers"` | `{"Offers": {"offers", "unanswered"}}`, asked of each provider now |
| `{"Place": work}` | `{"Placement": placement}`, where the work goes |
| `{"PlaceToStart": work}` | `{"Placement": placement}`, as `"Place"` for a start, counted here as one |
| `{"Start": {"work", "folder", "strict", "command", "may_cost", "once", "title", "owner", "made_by"}}` | `{"Started": {"machine", "held", "folder", "attach"}}` |
| `{"Takes": {"starts", "ordered", "proven"}}` | `{"Placement": placement}`, the last start's, placed as `"Start"` would, or a refusal; starts nothing |
| `{"Sprout": {"words", "folder", "from", "on", "cwd", "needs"}}` | `{"Started": {"machine", "held", "folder", "attach"}}`, as for `"Start"`, or `{"Refused": {"code", "why"}}` |
| `{"Places": {}}` | `{"Places": [{"folder", "name", "kind", "out", "checkOut"}]}`, where work can begin, as the asker sees the disk |
| `{"Keeps": {}}` | `{"Keeps": {"steers", "waiting", "parked", "held", "mesh", "state", "shares", "holds"}}`, the folders the node was started with |
| `{"Hypha": {"quest", "document", "asked_by"}}` | `{"Hypha": {"record", "document"}}`, a quest this node's store holds: its record, and one document of it where one is named, whole or kept and why ([Hyphae](#hyphae)); `asked_by`, `{"machine", "by"}`, is who asked as the end of a link says, for the log alone, and absent where a client asks for itself |
| `{"RoomSenses": {"room", "source", "units", "after", "ask", "opened"}}` | `{"RoomSensed": {"lines", "count", "shut"}}`, what a room this node made is told of the units it senses, as the end of its link asks (frame 24): each unit beneath those asked that moved after `after`, lowest count first; answered only to the node's own process and for a machine a link it keeps in that process reaches, at once as yet |
| `{"Fork": {"session", "words"}}` | `{"Forked": {"session", "address", "from", "started"}}`, the new session, once present, and its start as `"Started"` says it |
| `{"Steer": {"address", "steer", "proven"}}` | `{"Steered": {"machine", "by", "carries_on", "carries_with"}}`, where it was put, who ordered a carry, whether the node carries it on, and whether with those it named |
| `{"Orchestrates": {"heads", "quests"}}` | `"Orchestrated"`, recorded (A Carry an Orchestrator Orders) |
| `{"Free": {"quest"}}` | `"Orchestrated"`, freed, from the person's own login |
| `{"Starts": {"act"}}` | `{"Starts": {"stopped", "newest"}}`, `stop`, `resume` or `list` from the person's own login |
| `{"Rooms": {"act", "machine"}}` | `{"Rooms": {"rooms"}}`, after `add` or `remove` names `machine` a room or takes it out, or `list`, as the rooms below say |
| `{"Update": {"machine"}}` | `{"Updated": ending}`, as its updater said it |
| `{"Take": {"machine", "kind", "path", "from"?, "passed"?, "onward"?}}` | `{"Taken": taken}`, how `machine` took the signed build at `path`, as its `taken` fact says it |
| `{"End": {"held", "tree"?}}` | `{"Ended": {"machine", "held", "ending"}}`, `ending` `gently` or `killed`; `tree` is how the ender says its tree stands, `handed_back`, `pushed`, `clean` or `drop` (A Held Session) |
| `{"EndStart": {"held", "from", "cell"}}` | as `End`, from a link proved to be machine `from`, ending for its starter `cell` a start relayed from there (A Held Session) |
| `{"EndOrphan": {"held", "from", "orphaned"}}` | as `EndStart`, for the orchestrator `orphaned` names of a starter that has ended, barred by what this node sees of the hold (A Held Session) |
| `{"Run": {"work", "folder", "command", "by", "from", "asked_by", "quest", "proven", "made"}}` | `{"Running": {"machine"}}`, then a `Ran` a line |
| `{"Lend": {"budget", "method", "path", "headers", "body"}}` | a `Lent` a line, no reply first (Borrowing a Lend) |
| `{"LendBeside": {"from", "lend"}}` | a `Lent` a line, no reply first, lent of what this machine was handed to `from`, a room beside it a link proved, asked by that link's end alone (A Room Lends a Room Beside It) |
| `{"Hands": {"from", "hands"}}` | `"Handed"`, from a link the node keeps to the machine this one borrows from, asked by the node's own process alone, taking its lend as this machine's own (Borrowing a Lend) |
| `{"Messages": {"groups", "limit"}}` | `{"Messages": [message]}`, oldest first |
| `{"Send": {"from", "groups", "intent", "text", "re", "proposes"?}}` | `{"Sent": message}`, carrying `"proposes": true` where it was kept as a proposal; `proposes` with a missing or empty `re`, or with another realm's `realm`, is refused |
| `{"Send": {"from", "groups", "intent", "text", "re", "realm"}}` | `{"Sent": message}`, or refused |
| `"Flows"` | `{"Flows": {"to"}}`, the realms a `Send` may name |
| `{"Cross": {"message", "from_realm"}}` | `{"Sent": message}`, or refused |
| `{"Watch": {"groups", "recent"}}` | `"Watching"`, then events; no `groups`, no messages |
| `"Present"` | `"Present"`, then held open while its process runs |
| `{"Spawned": {"pid", "started", "session"}}` | `"Spawned"`, from a pi host, of its own spawner (A Hosted Session's Spawner) |
| `{"Carry": {"machine", "reopens", "hyphae", "senses", "runs", "takes"}}` | `"Carrying"`, then what it asks of `machine`, or an `Err` for a process not taken as the end of its link with `machine` |
| `"Health"` | `{"Health": health}`, then another each time it moves |
| `{"Turn": {"session"}}` | `"Turn"`, once a holder may resume `session` (A Held Session) |
| `{"TurnTold": {"session"}}` | `"Waits"` each second while the turn waits, then `"Turn"` |

A `Send` naming another realm, and a `Cross`, may be refused by a flow,
answered `{"Refused": {"code", "why"}}` beside `Ok` and `Err`: `why` is
one line for the sender, and `code` one of `no_flow` (no flow that way),
`not_text` (not a `fyi`, `finding` or `question` to peers by address),
`unheard` (no session of the other realm goes by an address it names)
and `unreached` (the other realm's node here doesn't answer). A message
sent across carries `fromRealm`, and one left waiting for a link to
carry it `forRealm`. A `Send` naming its own realm is a plain send.
A message answering a hold (`re`) on the person's word that it is over
carries `endsHold`, kept as its sender's file says it, and nowhere else.
A message carries the `pid` that wrote its file, `hosted` when its
sender is a conversation in a shared host, and the group it `invite`s
those it names to, each as its file says it and none where the file
says none or something it can't read, so a session reading the mesh
through a watch knows its own messages come back and joins what it is
invited to, as one reading the folder does. The `pid` is a process on
the machine whose file it is: a node's own `Send`, and a message taken
from another realm, carry the node's, and say neither `hosted` nor
`invite`; one a worker's session sent through the worker socket
carries the process the kernel names for its connection ([The Worker
Socket](#the-worker-socket)); one a link carried from another machine
carries a process there. So a session knows its own by `pid` only
beside its `from`, and
only for what it wrote itself. `invite` is the mesh target as written
(`#harness`), not a group's name (`harness`). Every other field its
file says, as a hold's `starts` and `ends`, a watch says as the file
does, beside these, so a field a sender adds reaches those reading
through a node built before it. None of them crosses into another
realm, and a link carries a message's file whole, as it always has.

A `Present` connection counts the process at its other end, as the
kernel names it, present until the connection closes; then every session
that process owns is ended at once. It says nothing more, and a later
`Present` from the same process takes its place, so the earlier one's
close ends nothing. A process no longer there, or one that is present
again, is let go of. A node that can't tell which process connected
refuses.

A `Carry` connection is how the end of a link another machine dialled
carries what its node asks of that machine. Whoever carries them is
handed every ask the node makes of that machine and answers each as
that machine, so the node takes a `Carry` only from a process that
the kernel's own word of it proves the end of its link with that
machine, never a word it says: one that may speak as a link's end,
which none below pi, in an agent's unit or in a fence is, and that
holds this node's claim on that machine, as an end does while its
link runs. No session's claim is counted against it, as one is for
a relay's proof: a session writes its own and may name any process,
so counted here it could cost a machine its links. What it then
hands as `hands` is judged apart, as it was, a session's claim
counted there still. One link holds a
machine's claim at a time, so while a link the node keeps, or
another end, holds it, no other process is taken to carry that
machine's asks. It is judged once, when it asks to carry. The claim
is read under the node's own state folder, so an end told a state
folder of its own (`--state`) holds its claim elsewhere and carries
nothing. Nor does an end barred from gaining privileges, even where
its node is barred too, as one a fence's program starts is, nor one
that sees other mounts than its node does, nor one the account's
service manager started outside the node's own unit, nor one whose
control group can't be read: the refusal names which. Where
the kernel's own folder doesn't tell a machine's processes, as on a
Mac, no claim can be read of one. There, where a person works, the
node takes a `Carry` from its own process or one judged the
person's, as an end an ssh login runs is: it isn't held to the
machine it names, and a process that left the session that started
it is judged the person's too, since the names of its forebears are
all that tell a session's process from the person's there. Where no
person works there it takes
any, as before a `Carry` was judged. Any other process is answered
an `Err` that says why, which the log says once an hour however
many are refused, and is handed nothing: the link that reached the
machine before is the one still asked. The node
writes each ask as
`{"ask", "asked"}`, where `asked` is `{"Start": start}`, `{"Reopen":
start}`, `{"Steer": {"address", "steer", "checked"}}`, `{"Hypha":
{"quest", "document", "by"}}` for a quest asked of that machine,
`{"Senses": {"source", "units", "after"}}` for what a room asks that
machine to tell it of a source, `{"Run": run}` for a command to run
there, `{"Take": {"kind", "path", "passed"?}}` for a build that machine
is asked to take, `passed` being `true` where the node proved the build
and passes it on, or `"Update"`, and the link writes back `{"ask",
"reply"}` with the other end's reply.
The link writes `{"hands": hands}` too, the last lend the other end
handed it, as it connects and each time it is handed another, which
the node takes as `Hands` from that machine (Borrowing a Lend); a
node that refuses it says why in its log, once for each reason.
A link says `reopens` as it connects, since one older can't read a
`Reopen`; to one that doesn't, the node hands none, and answers it
itself as `<machine>'s link here is too old to carry a reopening`.
A link says `hyphae` likewise, since one older can't read a `Hypha`,
and to one that doesn't the node answers a quest's ask itself as
`<machine>'s link here is too old to carry a quest's ask`. A link
says `senses` likewise, since one older can't read a `Senses`, and to
one that doesn't the node answers such an ask itself as
`<machine>'s link here is too old to carry what a room senses`. The
link a room holds to the machine that made it is one that machine
dialled, and its end there is whichever build the room's way in
runs. Where that is the room's image's build, a room asks what it
senses only from an image whose link says `senses`; where it is the
build the room's node took, a room asks from a take of one that
does. That machine's own end is kept in its node, and takes one
where it says `senses` in its hello. A link
that can't read a line ends its connection, and every ask waiting on
it hears the link dropped, so the node answers such an ask and writes
the link nothing of it. A link says `runs` as it connects too,
since one older can't read a `Run`, and to one that doesn't the node
answers a run itself as `<machine>'s link here is too old to carry
a run`. A run's `reply` is the link's own, given as it asks the
other end and before that end says anything:
`{"Ok": {"Running": {"machine"}}}`, or an `Err` where that end is
too old to be asked one or the link drops first. The link writes
`{"ask", "ran"}` a line for each `Ran` the other end says, before
that reply or after it, the last its `Exited` or `Failed`, and no
more than eight ahead of those the node wrote `{"took": ask}` for,
one as each piece goes into the backlog of four its asker reads
from, so a run writing faster than its asker reads waits. Once that
asker hangs up the node writes `{"unrun": ask}` and the link lets
the run go. The node keeps eight pieces waiting to go on, and lets
go the run of a link that writes one more while it does, too; its
asker hears that the run was let go before it ended, as the asker
of a run still going hears once the connection ends. A link says
`takes` as it connects too, since one older can't read a `Take`,
and to one that doesn't the node answers a take itself as
`<machine>'s link here is too old to carry a take`. The link that is
too old runs on the machine that says so, where the named machine's
dial started it, so this machine is the one to renew, not the one
named. A take's
`reply` is the other machine's, as each ask's is, but for one: a
machine that takes a build of mycelium restarts its node, and its
end of a link it dialled is kept in that node, so the link may drop
before the answer crosses, and the link here then answers
`the link dropped before it answered`. The node gives a take's asker no
such refusal: it hears that the machine may have been asked and that no
answer came, as it does where this machine dialled, and the take is
answered by the machine's `taken` fact once its link is back. A link
that dropped as it was handed the take, having written the other end
nothing, answers in the same words, so the node can't say that the
machine was asked, only that it may have been. The connection lasts
until either hangs up, or until another link reaching the machine
takes its place; an ask still waiting then hears that the link
dropped.

A `Health` connection is how the end of a link another machine dialled
says this machine's own health in its facts. The node answers with the
health it keeps, or `null` while it is unknown, then again each time it
moves, until the client hangs up or sends anything more. A node too old
to know the request refuses it, and the link says no health.

A session's `state` is `busy`, `idle`, `ended`, or `unreachable` while no
link reaches its machine. Its `address` is the first its presence lists.
Another machine's session whose presence lists none, as a worker's kept
without each name another session holds may, is listed going by its
`id`, so it is seen where it is kept. An id as the mesh writes one,
with its dashes, is no address a steer takes, so no secret ask is run
for it, and from fenced ground only the person reopens it. Every other
reader takes it as a named session of its machine: a carry of its quest
counts it, a start resuming a parked one finds it by its id, and a steer
takes an id a worker spelled with letters and digits alone. A presence
of this machine's own that lists none is no session. Beside its `id`,
`address`, `machine` and
`groups`, it carries what its presence says of it: its `quest` by id (or,
from an older presence, the quest among what it owns), what it `wants` of
its person (`kind`, `since`, `said` and, where it says more, the
whole text it `asked` in) while it waits, the `landings` it
says it made lately, newest first (each `at`, `ref`, a one-line `what`
and, when it means something to its person, `person`; any it can't read is
left out), what its plan is `doing` (its `plan` by id, the `item` it works
on by number where it says one, the `next` thing it does and what it
`chose` last where it says, each a line of at most 120 characters, and
the `at` it said so; a `doing` it can't read, or whose line is longer, is
left out whole), its latest `events`, newest first and at most 20 (each
`at`, its `kind` as `commit`, `push`, `pr`, `merge` or `stage`, `where`
as a repository's key or a quest's id, and a `title` cut to 120
characters and then, cut or not, ending in no space, no joiner or
non-joiner left joining nothing and no Khmer coeng with no letter to
subscript, so a title of those alone reads as empty, its event kept;
each node cleans a title as it reads the presence, so two running
different versions may say one event's title apart; any it can't read
is left out), and the `window` it
runs in (`terminal`, `id`, `within`, such as a kitty window's id and
kitty's socket, and `app_id`, the app id its window was opened with,
where its opener said so in `MYCELIUM_APP_ID`, which names the same
window in the compositor's list). Only a session of this machine's has a
`window`, since a window is gone to on its own machine. A session a
holder keeps, as one started with `mycelium holds add -- pi` is, says
`held`: the id `mycelium holds ID attach` takes it up by on its
machine. It is
known by the holder's program being the session's own process, which
only its own machine sees, so a link carries it with the presence. A
held session says `started_by` where a book of starts names who asked
for its hold: this node's, for a start asked of it here or relayed to
another machine, else that machine's node's, as its link carried it.
A start relayed is booked only where it was asked, so only that
machine's records name its starter by a book. A held session says
`owner`, `starter_quest` and `made_by` where the same book names them,
as a start's `owner` and `made_by` below say. A
held session of this machine's has as its `window` the latest window
joined to its holder that is still joined, or none. A held session says
`attach` too, the words that join it from a terminal on this machine, to
be run as given: `mycelium` here, or the dial's words for a machine a
link of this node's reaches, and none while no link does. Over SSH,
those are `mycelium --realm REALM attach --on MACHINE ID -- WORDS`,
`WORDS` being SSH's to that machine's own: run here, it runs `WORDS`
and runs them again each time SSH ends 255, as it does when its link
drops. SSH's words are given `-o ServerAliveInterval=5 -o
ServerAliveCountMax=3` after `ssh`, served so and added to words that
name neither, so a way that dies saying nothing, as a dock's address
does when it is undocked, ends within 15 seconds rather than never.
Each time it puts back the terminal modes the program there left set
(the kitty keyboard flags, the alternate screen, a hidden cursor,
mouse and focus reports and bracketed paste) when its standard error
is a terminal, saying `Reconnecting to MACHINE.` and waiting 1
second, then twice as long each time up to 30, back to 1 after a join
that held 10 seconds. Before each try it asks this node's `Sessions`, and once they
list the session `ended` and not parked, it says `TITLE has ended.`
and exits 0; one they don't list, or a node that doesn't answer, is
tried again. It exits with any other code the join ends with, and 130
on Ctrl+C. A provider's program says no code for a dropped way, so its
words are served as they are and run once. A session
that runs among others in one pi host, whose presence says `hosted`
(`host`, the host's own key, and `conversation`, the id that outlives
the host's restarts), says its `host` and `conversation` too, and is
never `held`: its process is the host's, which many share, so the
host's holder is none of its own. A part of `hosted` it can't read is
left out. Its `attach` is `mycelium --realm REALM attach --host HOST
--session CONVERSATION`, or the dial's words for it elsewhere; on
this machine, where its presence says the words that view it
(`hosted.view`), its `attach` is those words in their place, the
session's own text and no word of the node's, which a launcher
opens a window with and `mycelium attach` never runs (A Held
Session). The node's words
join it through its host's socket in the login's runtime folder,
`pi-host/HOST.sock`, or the folder it moved from while only that has
one (The Socket); closing that terminal only leaves, and a frame of
a kind it doesn't know is passed over rather than ending the join. Its
`presence` goes along whole, as its session wrote it, for a reader that
shows more of it, such as the launcher; a session elsewhere's is as
its link last sent it (Presence), with its process taken out.
Whether a session lives is its `state`, never anything in its
presence.

A machine is what its node measures of it when asked, the facts work is
placed by: its `name`, `measured_at`, `state` (`ready` for a node answering
for itself or a machine a link carries, `unreachable` for one no link
reaches now, as of when one last did, and in a node's `"Machines"`
answer for one no link has spoken of since that node began, whatever
its record says, or `stopped` for one its way in said is stopped on
purpose, as a cloud machine someone stopped, which work and carries
never go to, as for one out of reach, but which nothing reads as
lost; a reader too old to know `stopped` fails to read the answer),
`stopped` beside a `stopped` state (`since`, when it was first said
stopped, `said`, when its way in last said so, each in whole seconds
since the epoch, and `by`, its provider's own words; never said by the
machine itself, nor cleared by a timer, but cleared once a link to it
comes up or its way in says anything else of it, as turning this
machine away; a node reads it only where its own way in said so since
it began, and reads any other out of reach; a way in knows which
machine it stops by the name first said over it, which its node keeps
for itself past a restart and an update, so a machine still stopped
when its node starts again is said by name before any link to it
comes up), `os`, `system` (`linux` or
`macos`, `null` from a node too old to say it), `arch`, `model` (a
Mac's is its identifier, such as `Mac14,2`), `model_name`, its kind in
words (`MacBook Air`, absent from a node too old to say it), `cpu`
(`model`, `cores`, and `busy`, the share of its cores' time spent busy
across the last five seconds or more, 0 to 1, absent from a node too old
to count it, which on a Mac is one older than its other facts, and from
any node in its first five seconds or while its system won't say),
`memory`
and `disk` in bytes (the disk holding its
account's home), `disk_free`, how much of that disk its account may
still write, in bytes (absent from a node too old to say), `disk_band`,
how full that disk is as the machine's disk guard bands it (`healthy`,
`filling`, `nearly-full` or `critically-full`, from the guard's
`status.json` while its heartbeat is under two minutes old, and absent
otherwise; the guard's earlier `pressure`, `urgent` and `critical` are
read as those three, and a band a node doesn't know is read as absent;
a disk the guard calls critically full is `nearly-full` where the
guard says all three of its `free` bytes above its `nix_floor` and
`exhausted` false, since the guard may band it so by forecast hours
before it fills, and `critically-full` otherwise, a guard saying less,
or a figure in another shape, being taken at its word; no other band
is changed),
`accelerators` (each a `kind`, `gpu` or
`npu`, and its `driver`), and `power`: `on_battery`, true only with a
battery of its own and nothing plugged in, and `charge`, its own
batteries' mean in percent, `null` for a machine with none. A fact that
can't be read is `null`, never a guess. Its `updated` is how its last
update to main ended, as its updater keeps it in
`/run/update-to-main/last.json` (`/var/run/update-to-main.last.json` on
macOS), and absent where none is kept, as after a reboot. It carries `at`,
when the update ended: the updater's own where it says one, else when it
last wrote that file, to the second. Its `taken` is how the last signed
build it took ended, as its node keeps it in `taken.json` in its state
folder, and absent where it has taken none (`"Take"`, in The Socket).

Its `health` is how the machine stands as its own health daemon says it,
where its node is given that daemon's socket (`--health-socket`): the
whole machine's word, `health`, and `parts`, each part's word by its
name. A word is `good`, `watch`, `bad` or `unread`, and any other, a
node's own or one a link carries, is read as `unread`. A part's name is
at most 32 of `a` to `z`, `0` to `9` and `-`, and there are at most 16
parts; any other part is left out. The node asks the daemon in the
daemon interface, `hello`, then a `watch` of kind `summary` and one of
kind `part`, and keeps from each record only its `health`, and a part's
`part`: never what a part says, nor when it was read, so the health
moves only when a word does, and holds under a kilobyte. A key the
daemon lets go (`summary`, or `part:NAME`) is let go too. The health is
absent, not `null`, while no daemon is given or answers, before one has
said the whole, and from a node too old to say, and absent reads as
unknown. A daemon that goes away having said the whole is asked again
after two seconds, and one that never said it after twice as long each
time, up to a minute. A line past 64 KiB ends the watch, as a daemon
going away does. A word moving is said at once: the node keeps it in
its last measure, and each link says its machine again, a link another
machine dialled hearing it over a `Health` connection to its node.

Its `kit` is its realm's kit as its node was given it (`--kit`): a
folder whose `bin` holds the tools every machine in the realm is to
have, such as a Nix profile built for the realm, which each session and
run the node starts finds first on its path. It carries `path`, where
the folder is with any link to it resolved, which names its version
where it is in the Nix store, and `tools`, the name of each entry in
its `bin`, leaving out any beginning with a dot, in an order nothing
should lean on. Where the node refuses the kit it carries `refused`,
why, with `path` the folder as it was given and `tools` empty, so a
node too old to read why still finds no tool there. It is absent where
the node is given no kit or is too old to say, and absent reads as
unknown. Both the node a machine dialled and the links it keeps say it.

Its `holds` is how many sessions its node holds running, parked ones
aside, whether or not each says it is a session, as a worker's fenced
pi, with no mesh, doesn't. Its node and its links say it each time they
say the machine. A machine's most (`sessions_at_most`, or what its offer
promised) is weighed against the larger of `holds` and the live
sessions known there, rather than their sum, since a held session that
says it is one is in both. It is absent from a node too old to say,
which counts only the sessions known.

Its `heard_this_run` is `true`, in a node's answer to `"Machines"`
alone, where a link was let in with the machine, or stood linked with
it, since that node began, a link it keeps or one the machine dialled;
it is absent otherwise, and from a node too old to say, and nothing
the machine or its record says sets it. The marks it is read from lie
in the node's state folder, where a session on the node's own machine
could write one, so it keeps out a stale record, not a session set on
faking a link.

Its `arrives_as_declared` is `true` where its node could start a
carried session's arrival, relayed over a link its key proved, in the
fence the arrival declares: a machine a person works at that keeps
none as having made it, where the link's end relays it as the
person's, and one where no person works, or that keeps which machine
made it, that keeps a proven relay's fence (see The Socket), whose
kernel can prove a link's end and whose record of the fences its
sessions were seen in can be read. It is absent where the node would start every
arrival strict, and from a node too old to say. It says what the node
could do, not what it will: an arrival is still started strict where
it declares no fence on a machine no person works at, and raised
where its session ran stricter there, so a node carrying a session
judges the fence it would start in as well.

Its `attended` is `true` where a person works at it and `false`
where none does, as its node was started (`--unattended`, see The
Socket): the node alone knows it, and nothing else a machine says
tells it, not what it costs, when it leaves or who lent it. It is
absent from a machine only measured and from a node too old to say,
and absent reads as untold, never as either; so does `null`, and a
word that is neither `true` nor `false`, which costs a record only
the word. A link's end that measures alone, as while its node
restarts, says the machine without it, so it goes untold until the
node next answers. A record that read out of reach and is put back
as ready when a new link is let in says neither it nor
`arrives_as_declared` until its node says the machine again,
however long that node stays silent: what was said before the link
dropped may be another run's. A carry there is judged meanwhile as
to a node too old to say either, so one of a session that didn't run
strictly fenced is refused where the strict fence there holds no
agent's session. Where the record had said either word and its node
has said neither by the link's first keep, a minute on, the node
logs it once, as `tern is back in reach: who works there, and
whether it keeps the fence an arrival declares, go unsaid until its
node says its machine again`; a link that ends within that minute,
left or dropped by its node, logs it as it ends, since no later
link finds a word dropped, whether or not the far node had the time
to answer. A process killed outright within that minute loses the
line, and so does a link another machine dialled whose way went
before it ended, since its log crosses that way. The record is put
back only once a dialled link's wait for its node to take its asks
is over, so a link dropped while it waits has dropped no word. A
link made again with a node that answers as it opens and
stands logs nothing of it; one whose node is slow to answer then,
as while it restarts, may be logged a moment before its words
cross.
What `attended` says tells a node carrying a session there
whose the arrival is judged to be: the person's where one works, and an
agent's where none does. It says how the node was started, not what
it will make of an arrival: a node a person works at still refuses
a carry whose link's end it judges an agent's (see The Socket). It
doesn't change while the node runs, says nothing of whether anyone
is at the keyboard, and is unrelated to the `attended` host a session
is moved to. A worker's is its own word, as all it says of itself
is, and it is said to every end that takes facts, a worker's too.

Its `fences_held` is `true` where its node starts an agent's held
session through the launcher the session's fence declares there, as a
Mac's node does, since pi lifts its own fence on a Mac. It is absent
where the node doesn't, as on Linux, where pi fences itself, or where
the node is too old to say, which starts one through the login shell
alone. A Mac whose `declared` says `pi_fences_itself`, as one whose pi
lays a sandbox profile round each command it runs does, is started as
Linux is, since pi can't reach its own state within the launcher. There,
an agent's held start in a fence that runs the realm's agent program, or
`pi`, named bare, after at most `env` and only these variables:
`PI_SANDBOX=strict`, `QUEST_WORKFLOW_AUTOLOAD_ID` and
`QUEST_WORKFLOW_FIRST_WORDS` (each a plain word), and
`QUEST_WORKFLOW_FIRST_TEXT` (any text but one starting with `!` or
`/`, which pi would take for a command). It runs either directly, with
only `-c`, `--continue`, `--session` and a plain id and a prompt last
starting with none of `-`, `@`, `!` or `/`, or through `sh -c` and a
script that is the program alone or the program, `--session` and a
plain id, word for word. That start, or a carried session's arrival
word for word, starts with
`PI_SANDBOX` set to its fence, beside the fence `PI_FENCE_DECLARED=1`,
so pi fences its commands so. Where the node's sessions run as an
account of its own (`--worker-uid`, The Worker Socket), as a room's
do, pi fencing itself would run as the node's account, which opens the
node's socket; so there every start held in a fence its machine
declares a launcher for, strict as a sprout's or the agent fence,
starts within that launcher, the person's relayed ones too, and one in
the strict fence that names no folder is refused as below. A start
there in no fence, or the unfenced one, whether placement or its caller
chose the machine, as the person's cloud work and carries are, is held
in the agent fence and starts within its launcher, so it ends in a live
session as that account and never as the node's own, which holds the
node's link key. A machine there declaring no launcher for the agent
fence refuses it before anything begins, as
`` skiff can't start this held session unfenced: `` and why. Any other
command an agent holds in a fence starts within that fence's launcher,
as its runs do, or nowhere
where none is declared, since through the login shell alone it would
run as the account does. A start relayed as the person's, as a carried
session is, is held in the fence it was sent declaring, which its
sender placed it in, whether or not its node fences held starts; the
person's own declares none and starts as it always has, except where
sessions run apart, where it is held in the agent fence, as above.

A kit is a whole path holding no colon, which the node refuses
otherwise. Its tools come first for every session and run, an agent's
fenced ones too, so it belongs where no agent can write, such as the
Nix store. The node checks it once, as it starts: where an account but
root could change the way to it, any link on that way among it, its
`bin` or anything in that, hidden entries too, or where a tool leads;
where it resolves to a folder holding a colon; or where it isn't there
or its `bin` can't be listed, the node refuses it, still starting but
putting the kit on the path of nothing it starts, and says why at its
start and in its machine's `kit`. A tool an agent could replace would
otherwise run as every session and run that asks for it, other
machines' among them. A kit it carries goes on each path as the folder
it resolved to when checked, so a link repointed since changes nothing
until the node starts again; a kit the configuration moves is best
named by its store path, so moving it restarts the node. The check
reaches only what the node starts from then on: a session already held
keeps the path it was started with, a kit since refused among it,
until it ends, and one held by an older node keeps the words it was
started with.

Its `room` is the room it has for more work, as the harness's machine
queue says it, since that queue is what starts work there: `said_at`,
`memory_available` in bytes, `pressure` (`cpu`, `memory` and `io`, the
share of the last ten seconds some work waited on each, in percent),
`takes` (how many more `builds` and `vm_tests` it would start now, which
says nothing of a session) and `over`, the queue's limits the machine is
at or past now, as the queue judges them: `memory`, when it starts no
work, and `cpu`, when it starts no build beside a VM test. `over` is
empty when the machine is past none, so `takes` of none with nothing
`over` means a full queue, not a pressed machine, and `null` from a
queue too old to say. Its `saturated` is whether its own node judges
its processors saturated: from processor pressure 85 or more until it
falls under 75, a band about the line of 80, so a machine whose
pressure swings about the line doesn't flip with each reading. A link
the node keeps says the node's one verdict, and one another machine
dialled says it as the node answers; a dialled link whose node doesn't
answer within five seconds measures for itself and says none, so it is
judged by the line. A node with no room to read, or told its host's
verdict, forgets its own, and one restarted starts with none held. It
is left out of a room a node too old to judge says, and placement then
judges the pressure by the line of 80 alone. Its `cpu_minute` is the
share of the last minute some work waited on a processor, machine-wide,
in percent, as its own kernel says it (`some avg60` of
`/proc/pressure/cpu`), which no queue's record carries; it is left out
where the kernel says none, as a Mac's, or by a node too old to read
it. Its `memory_full_minute` is the share of the last minute all work
at once waited on memory, machine-wide, in percent (`full avg60` of
`/proc/pressure/memory`), left out as `cpu_minute` is, and its
`io_full_minute` the same of its disks (`full avg60` of
`/proc/pressure/io`), left out alike; where its `kept_lively` has
`io_full` and names `io_full_from`, control groups as paths below
`/sys/fs/cgroup`, it is the worst of their `io.pressure` instead, since
machine-wide a task held back by its own cap, as a capped survey of the
disks, counts as waiting on them; where one of them says none, as a
misspelt group, one not a name, or one not a path below that root,
the machine's minute is read beside the rest, the stricter, and said
on the node's log with why, those not names in one line as written;
where the machine says none, the rest are read without it, and where
nothing reads, the part holds nothing, which the log says. A ceiling
with no `io_full` says nothing of its groups and reads the machine's
minute. A group that is gone while nothing runs in it reads as one
that says none, since it can't be told from a misspelt one, so a
ceiling names groups that stay, as a slice a unit always runs in.
Its `in_hand` is the heavy runs its queue has in hand, as its harness
counts them in the record's `room`: `running`, those running now, of
every kind; `waiting`, those asked and not yet started; `cores`, the
cores those running said they use, as `said`, the sum, and `unsaid`,
how many of them said none, so `said` is all of theirs only where
`unsaid` is 0; `waiting_cores`, the same of those waiting, left out
by a harness that doesn't say it; and `turned_away`, the runs it
turned away of late for want of cores, as `runs` and `cores`, the sum
they asked, left out by a harness that turned none away, which
leaves it unwritten. It is the harness's count
said as written, for whatever sends a heavy run to the machine with
cores free, and nothing that places a session or eases a machine
reads it: a run that names `cores` is placed by it (`Place`, below),
and no start may name them. The machine's own queue takes
such a run or turns it away
whatever is said here, so a count too low costs its reader a try, and
one too high sends a run elsewhere for as long as the record says so.
It is left out where the record's `running`,
`waiting` or `runningCores` is missing, named twice, a list or no
count, as a harness too
old to count them writes it, where `running` names one kind of run
twice, since which was meant nobody can tell, where the room is the
kernel's with no record told or found, and by a node too old to pass
it on; a
part of it that is no count is left out alone. A node from before
kinds named twice were refused sums the last of each, a count too
low as above. A machine within another says none,
though its room is its host's: the runs are its host's queue's, which
the host says, and said by both they would be counted twice. From a
record the node is told of, it is as old as the record's heartbeat,
which may be two minutes from the node's clock either way, whatever
the room's `said_at`, which is then the kernel's.
Where no queue's record is written at all, as on a room made in the
cloud, which runs no
harness, the room is the one its own kernel feels: `memory_available`
from `MemAvailable` in `/proc/meminfo`, `pressure` from
`/proc/pressure`, `takes` of none, and `over` judged by the node's own
lines, `memory` from memory pressure 10 and `cpu` from processor
pressure 70. These are the readings of the kernel the node runs on, so a
node in a container says its host's. A node is told of a queue's
record another account keeps, as a room's worker keeps one, by
`mycelium node --queue-record FILE`, the file named whole from the
root or the node refuses to start. A build from before the flag
refuses it, so a unit names the file as `MYCELIUM_QUEUE_RECORD` in
the node's environment instead, which such a build reads past; a
node given it there starts itself again with it as the flag and
without the variable, as with a key below, so nothing the node starts
is told of the record. Either left empty tells the node of none, and
so does a name not whole from the root in the variable, which the
node says in its log and starts: a node kept down before its start is
counted could be mended by no take.
A node told of none looks for one at a fixed name, `queue.json` in the
`mycelium` folder of its data home: the folder `XDG_DATA_HOME` names,
or `.local/share` under its home where that is unset or says nothing.
It looks nowhere where it has neither or the folder isn't named whole
from the root, and never in a temporary folder, which any account may
write. Looking nowhere, it says so once in its log as it starts,
naming the folder, or that it has none, and how one is named.
So a room has three records and one speaks at a time: the one
its node is told of, there or not; told of none, the one found once
anything of that name is there; and only where nothing is, its own
login's. One found is read by every rule of a told one below. One
found that is stale, too long, a link, no plain file or unreadable is
not passed over for its login's, so a keeper that stopped never reads
as an idle room, and it speaks so for as long as it is left there, a
restart of the node changing nothing; one behind a fault of its
folder's is taken as there, and one whose name sits below a plain file
as not. So on a machine whose kernel can't say its room, as a Mac,
anything of that name leaves it no room, as a record told would.
Whoever may write the node's data home so says what its room has in
hand, and with that where runs needing cores are sent: on a room its
worker, and on a person's own machine the account whose login's record
says its room already.
Where it is told of one or finds one, the room
is still its kernel's and only `takes` and `in_hand` are the record's,
of none and left out where nobody keeps it: the record is a session's
word, so its memory, pressure and limits are never read. Such a record
is read only as a
plain file of 64 KiB or less, never through a link or a pipe, and is
kept by nobody once its heartbeat is two minutes from the node's clock
either way. One that isn't there, can't be read, is no record or is of
another shape takes none too, and of one it is told of the node says
why in its log, once
when that begins or changes and once when the record reads again; a
fault that differs from the last only in its numbers, as where the
record stops reading, is the same fault. Of one found its log says
what it does, once each time that changes: that it is read for the
room, that nobody keeps it, why it can't be read, by the same rule of
a fault's numbers, and that it is gone and its own login's is read
again. What it last said isn't kept past the node: one started with
none there says nothing until one is, and one started with one there
says what that does. A
node told of such a record or finding one no longer reads its
own login's for its room, so that one gone stale no longer makes the
room `null`; whose work is queued is still read from its own login's.
A link another machine dialled measures by itself while the node
doesn't answer it within five seconds, as while it restarts, and is
told of no record, whatever its node is told of: for that minute it
says the room by one found in
its own data home, else by its own login's, of none on a room.
Untold and finding none, the room is `null` where its own login's
record is of another
shape or unwritten for two minutes, since a harness that stopped is a
fault no reading should hide; told or not, where the
machine runs within another and its host's word has lapsed, since its
kernel doesn't see its host's work; and where its kernel can't say all
of its pressure and memory free, as a Mac's. A machine keeps no reserve
of mycelium's: its own slices keep its person's share.

Its `declared` is what its configuration says of it, which can't be
measured: `reach`, the networks work there always reaches, such as
`internet`; `probes`, the networks it reaches only some of the time,
such as a laptop's `home`, each by a probe: `{"connect": "host:port"}`,
an address a connection opens to only while that network is reached, or
`{"run": [program, words]}`, a command run with no shell that exits 0
only then, for a network no address tells apart, such as one known by
its Wi-Fi or a tunnel's link; `outlives`, what a session held there outlives
(`window_close`, `node_restart`, `sleep`, `reboot`); `costs_money`;
`taints`, what it refuses, each a `key` work tolerates it by, an
`effect` (`never`, or `prefer_not` while anywhere else will do) and
`why`; and, where given, `cores`, how many processors work there may use
when the machine lists more than it is given, as a virtual machine held
to a share of its host does, which its `cpu`'s `cores` then says;
`sessions_at_most`, how many sessions it holds at most, live (busy or
idle) and placed there unshown counted alike, where its room would run
short before its pressure showed it, as a small virtual machine with one
worker home does; and
`agents`, by realm, the command an agent session starts with there, such
as `{"personal": "pi-claude"}`, of which a realm hears only its own; and
`leaves_at`, the time it leaves the realm, as a machine lent for a while
does, in RFC 3339, after which it is no longer one of `"Machines"`, a
leaving the node itself said standing whatever any link, its own or
one the machine dialled in, says of the machine after, until the node
makes a machine of that name again (written to the machine's record
too, but kept in the node's memory and applied as it reads its
machines, so only the memory's word stands over a link's: a record a
session may write is never read back as the node's own leaving, and a
node started again has only the record's word, until a link puts it
anew; the earliest such leaving stands, a machine that declared
nothing reads out of reach instead, and a make of the node's realm
found ended ten minutes on, no link reaching its machine, has that
said left where it is listed, once a run of the node and whatever it
said of its own leaving, but not where a make of the same name was
booked since); from ten minutes
before then, its node puts a steer into the inbox of each session
running there, once, saying when it leaves and to commit and push, to
put what can't be pushed and a note of what's next where its work is
shared, and to stop, with `from` `"machine"` and no `act`.
A machine on its battery below 20% is let sleep, so its node puts the
same kind of steer, once while it stays below, saying to commit and push
and put the rest where its work is shared, though not to stop, since a
session waits out a sleep; once it charges, the next time it runs low
says so again.
Where given, `within` names the machine it runs within, as a virtual
machine does its host, and a file the two share, `{"machine": "...",
"file": "..."}`; its `power` and `room` are then its host's, as the host
last said them there, while that is under two minutes old, since it
reads neither of its own truly. A host declares each machine within it
in `hosts`, in the same shape, and its node writes its `power` and
`room` to each file each minute, whole.
Where given, `basin` names the basin it is one of, as each cell an
Aquifer basin makes says it, so a map can draw the basin once rather
than every cell in it: lower-case letters, digits and hyphens, at most
63, read as no basin in any other shape, which spoils nothing else
declared. It is the cell's own word and only ever drawn, never weighed
in placement.
Where given, `needs_in` says what work sprouted here needs wherever
placement sends it, as `[{"folders": ["src/inner"], "words":
["forge.example"], "needs": [{"reach": "inner"}]}]`: a sprout begun
in one of `folders` or below, each within home unless whole, or whose
words hold one of `words` in any case, needs each of `needs`. Folders
are judged within home as it is on disk too, through any link home is
reached by, and home itself names no work. A rule not in the shape
this build reads is left out, and the node's log says which and why.
A rule naming `cores`, here or in `prefers_in`, is read without them,
and the node's log says which: cores are a run's need, and a sprout
naming them would be refused as it starts (below), in words naming no
rule. The rest of the rule stands, so what else it needs still holds
its work; a rule preferring cores alone then prefers nothing, and is
left out as one that does.
Only a sprout placement chooses for gains them; one naming a machine, asking
needs of its own or staying here is started as asked. A need met only
by a probe is met as the probe last answered, so while no machine's
probe answers, such work is refused, saying why each machine missed,
rather than started where it can't work. A `Start` gains nothing,
since its asker says its work whole.
Where given, `prefers_in` says what work sprouted here would rather a
machine were, and where it then begins, as `[{"folders": ["repo"],
"words": ["forge.example/repo"], "prefers": [{"machine": "tern"},
"cloud"], "begins_in": "repo/trees", "told": "Cut a tree of your
own and push each commit."}]`: a sprout `folders` or `words` name, as
`needs_in` judges them, gains each of `prefers` after its own, so
placement ranks a machine meeting more of them first and spreads alike
work among those meeting as many. A machine `prefers` names by name
is named as work needing it names it, so a worker lent or paid for
takes it; yet it only ranks, so it opens no machine booked for
another, and work asked on a worker stays there unless it needs
another. Preferring
what a worker is, as `cloud`, names none: where every cloud machine is
lent or paid for, `cloud` alone sends work to none of them, and a rule
names the one it means. Only the first rule naming it applies, and
`prefers` names at least one thing. Where it names `begins_in`, going
down from home or whole, the sprout begins there instead, still
strict: a folder each machine it would rather go to has, as the
folder a repository's trees are kept in, where `told` says how to
cut one. It moves only where this machine has that folder too, so
work kept here begins where it can, never where it leads to home or
a folder holding home, however home is named, and it's named as the
rule names it, not where a link here leads, so each machine begins it
in its own. A
sprout naming its own folder with `--in` moves only where that folder
is one of the rule's, never for its words alone; one begun where its
asker stands names none. Each is judged on the disk the sprout was,
so an agent's never begins where it couldn't reach. Its session is
told where it was asked to begin, then `told`, and the node's log
says it moved. Moved, it needs what `needs_in` declares of the folder
it begins in as well as the one it was asked to begin in.
A sprout staying here only because its folder is a tree no other
machine has is set free where its rule moves it and `needs_in`
declares nothing of either folder, so a preference never sets a need
aside; freed, it needs nothing and may still fall back here, beginning
in the rule's folder wherever it lands. A worker keeps the work it
takes, so `prefers_in` moves none there. A preference never narrows
where work may go: where
no machine it would rather takes it, it goes where placement
chooses, or waits or is refused as it would have been anyway. A
sprout naming the judging machine is started as asked. One naming
another, by `--on` or `--need machine=`, has no more of this
machine's folders than one placed, so its rule moves it as it would a
placed one, and it stays on the machine it names; one asking needs of
its own gains them too. A rule not in the shape this build reads is left
out, as with `needs_in`.
Where given, `trees` says how a start here cuts a tree of its own for
the zone it carries (a start's `zone` below), as `{"cut":
"/nix/store/…/bin/room-tree"}`: `cut` is a whole path to a program,
run as `CUT NAME ZONE` within the launcher of the start's fence, as
the same account, from the folder the start begins in, before each run
of its command: the first and every one after a park, so a command
the program names for its next begins in the tree too. It cuts a tree
called `NAME`, a name the node makes afresh for the start and gives
each run alike, with `ZONE` checked out, a path within the checkout
and never a revision or an option, or takes up the one it cut
before by that name, adding `ZONE`, and prints alone the whole folder
to begin in; the command then begins there, where the folder ends, not by
any link on the way. Where it ends non-zero or prints no folder it
enters, the session's error output says no tree was cut for the zone,
and the command begins where it would have; but a start whose
`strict` is set, or that the node judged an agent's, and that is in
its home for want of a folder, naming
no `folder` or one that isn't there, has nowhere else to begin, so
its command isn't run and it ends non-zero, that line its last words,
at its first run and at each after a park alike. An agent's is one an
agent asked of this node, one this node placed in a fence, or a relay
it took as an agent's; a relay taken as the person's, a room's
maker's among them, begins where it would have whatever fence it
declares, since nothing a start says tells a room an agent's from the
person's own. A start whose tree
is cut
needs none of the folders its asker named, strict or not, since the
cut gives it the one it works in: where its `folder` isn't there, it
begins in its home, and a cut that fails leaves one whose `strict`
isn't set there, with the cut's line in its error output.
So a `cut` finds its checkout by its
own paths, never by the folder it runs in. What a start's fence needs
of its folder it still needs: one within the strict fence never begins
at home (below). A start no launcher runs,
one pi fences itself among them, cuts none. A `trees` not in this shape, or
whose `cut` is no whole path, is left out, and the machine cuts none.
Where true, `takes_carries` says a worker takes carried sessions, as
one made to take load off the person's machines does: a carry to a
worker that doesn't say so is refused (Carrying a Quest), and one of
the person's own machines takes carries either way. A carry counts a
machine in the cloud as one of the person's own, though it declares
`costs_money`, where no provider's link lent it, it reaches no
`aquifer`, and its `leaves_at`, or its make's end, is more than 30 days
out (Carrying a Quest).
Where true, `kept` says a machine is never software's to drain or
stop, as the machine a realm's builds are signed on, or one holding
work no other machine can take: what weighs whether the machines that
cost money pack (`mycelium balance`) weighs it as any other, never
names it the one to go, and names it in its `kept`. A machine that
runs within another isn't weighed, so its word keeps nothing, which
its node's log says: its host is kept by the host's own word. A
machine that says nothing of it isn't kept, and one that says it in
any shape but `false` or `null` is, so a word a later build wrote
keeps it no less; a shape that is neither `true` nor those is said on
its node's log each time it is read. It is the machine's own word and
crosses to the weighing typed, so its own node, each link's end it
passes and the command that weighs must each be a build that reads
it, and one built before the word drops it unsaid: the weighing's
`kept` names each machine weighed whose word arrived. That weighing is
its one reader: a node still lets a machine it made go at its `until`,
or a room once it has stood empty, kept or not.
Where given, `fence` says the fences an agent session runs in there, by
kind (`none`, `fence` or `strict`), each with the doors it opens:
`{"strict": {"builders": [...], "forges": [...], "secrets": [...]}}`,
each door by the name the machine's configuration gives it, and with
`runs`, the words that start a command as that fence runs its
sessions, such as its launcher and the fence's rules. With
`accepts`, `{"<machine>": {"secrets": [...]}}`, it names the doors
another machine may open beyond these for a session in that fence
carried from here, or run or started there by an agent here, each
allowed by the person; the machine there still declares every door it opens,
so a gain is said, never hidden.
With `holds_no_agent` true, it says that no session of the realm's
agent starts in that fence there, though a command runs in it, as on
a machine whose sessions have no sandbox so tight. Its node then
refuses a held start of the agent in that fence, in one line and
before anything begins, as `<machine> can't start this held session
strictly fenced: it declares that no agent's session starts in that
fence there, ...`: its launcher would refuse it only in the held
window, which a start from another machine never reads. One the
machine raised to that fence from none is refused as `unfenced`,
saying it raised it, as its other refusals past that raise are. The
agent is the program its `agents` names for the realm, or `pi`, by
its file name whatever path names it, as the command's first word
after at most `env` and the variables set before it, or so in the
script `sh -c` runs, past an `exec` there, whatever its arguments,
and no other shape a script may take; a sprout's command; and a
carried session's arrival, though not the arrival of a quest's own
trees, which starts no session. It is told this wide since telling
one only refuses. Any other command held in that
fence, and every run in it, starts as before, and a node from before
the word reads none and starts the agent as it did. A declaration
that can't be read refuses nothing so: the launcher holds the fence.
Placement elsewhere doesn't yet pass such a machine over, so the
start is refused there rather than sent on; a carry is refused
before any session is told to carry (Carrying A Quest).
A node says a
fence's `runs` in its `Machine` only where its own launcher takes them
(below), and none where it refuses them, so another machine judges it
as a run there is judged. A fence
missing a door, or of a kind this build doesn't know, is read as no
fence, spoiling nothing else declared; a carry an orchestrator orders
lands only where it says one (A Carry an Orchestrator Orders). Only
the machine's own built configuration writes it, as
`~/.config/mycelium/declared.json` (or under `XDG_CONFIG_HOME`), and
the machine enforces its own taints. A node started with
`--declared <file>` reads that file instead, for everything it and the
links in its process say and run, and never the account's own, which
anything running as the account could rewrite. An end of a link another
machine dialled runs apart from the node, so it asks the node for
`Machine` and says that; while no node answers within 5 seconds, it
says only what it measures, with nothing declared. It is `null` where
nothing is declared, or where the file isn't in this shape, which the
node logs. The end hearing it keeps what the machine last declared
over that link while it declares nothing, for 10 minutes at most, so
a node restarting or slow to answer leaves its machine's ground as it
was; past that, the machine reads as declaring nothing. A declaration
said again replaces it at once. Where the node did answer, declaring
nothing, or an end reading its declaration's file itself found it
declares nothing or couldn't read it, the end says
`declares_nothing: true` (left out when false),
and the end hearing it drops what was declared before at once, so only
a silence is kept through. While a declaration is kept, the machine is
still withheld the quests above those shared with it, as one declaring
nothing is.

Its `reached` says whether each probed network answered, by name. The
node tries each probe every 30 seconds, giving each 3 to answer (a
command still running then is killed), and writes the round to
`reached.json` beside its sockets, where each end of a link on the
machine reads it; a record older than 90 seconds says nothing, so a
network is unknown rather than stale while no node probes.

Its `links` names the machines that tell it their sessions themselves
and are in reach of it now: each whose own word of a living session
its store holds, but the machine told, 256 at most, in the order of
their names, left out when there are none. Only a link's end says it,
and only one whose node tells no stubs, as a worker's doesn't. It says
its machine again at once as they move, as last measured, since the
next minute's `Machine` would leave a minute in which the node that
tells it stubs told it of a machine it links. One that leaves them
while this machine's own link with it stands is named still for 20
seconds, the time an end is held, and said gone at the first look
after, looks being a second apart: a session that ends and is said
again within that, as an older end's is, moved them twice, and the
node that tells stubs sent a stub of it and ended the stub for each
return. A link stands where one was let in and none has dropped
since, and no session of its machine is held out of reach. One whose
link drops is said gone within a look, whether or not a presence is
still held through it, since for as long as it is named the node that
tells stubs tells this machine none of its sessions. A link that ends
marking no drop, as one killed outright or stopped with its node
does, is known gone by a session held through it, marked out of
reach; where none was left, its machine is named until the 20
seconds are up. At the 256, a machine found comes before one named
still.
Nothing is held in the store for this: the session's end is carried
out as it comes. The end hearing it bounds them: it keeps the first
256 that are a machine's name as a way's is, of letters, digits, `-`,
`_` and `@`, with the machine's record, and drops the rest, saying so
once in its log for as long as the link stands.

`"Machines"` gives each other machine as its own end of a link last
said it, about once a minute.

`"Builders"` gives the builders this machine sends Nix builds to, which
are no machines of the realm: no session runs on one, and none is in
`"Machines"`, a placement or an offer. The node reads them from Nix
machines files, given as `--builders NAME=PATH` for builders it may
dial and `--lent-builders NAME=PATH` for lent ones it never dials, each
name saying what the file is, such as `standing` or `lent`. Each file is
read whole when its folder changes and once a minute, and one not there
holds nothing; one it can't read is a source `builders NAME` refused in
`health`. A builder is the host of a line's `ssh://` or `ssh-ng://` uri,
in lower case with a last dot and a trailing `.local` dropped, as its
`name`, or `address-` and a number for a host given as an address, which
is never served; a builder several files name is one, its facts from
the first file given that names it, dialled files before lent ones.
One any lent file names is lent, and stays so while the node runs. It
says its `systems`, `jobs`, `speed`, `supported` and `mandatory`
features, the `lines` naming it, whether it is `lent`, its `state`, why
where it says (`said`) and `heard_at`.
No key path, host key or uri query is ever kept or served.

A builder it may dial is heard at most every five minutes: `ssh -G`
resolves its host and port without the network, and it is `answering`
when that port sends an `SSH-` greeting within 3 seconds, never a login
or a build, and otherwise `not answering`. One reached through a jump
host or a proxy command is `unknown` and never dialled, so nothing is
woken, and the jump host isn't named. A builder dialled isn't dialled
again within five minutes, whatever its files say meanwhile. A lent
builder costs while it runs and idles off, so is never dialled: its
lender's health file says how it stands, at the path `--lent-health`
gives with `{host}` for its host, such as `/run/{host}/health.json`, a
JSON object of `at` (seconds since the epoch) and `state`. It is
`running` while that file is under two minutes old and its state isn't
`none`, `not running` otherwise, and `unknown` with no file to read;
neither the file's path nor why it couldn't be read is served. A lent
builder another file names too goes by its lent line's host. A builder
not yet heard is `unheard`.

`"Offers"` asks each program the node was given as `--provider PROGRAM`
what it could make, all at once, as `PROGRAM offers`. The program writes
one JSON line a shape and ends within 30 seconds:
`{"shape", "facts", "costs": {"hourly", "currency"}, "lasts"}`. The
`shape` is the program's own name for it; `facts` says what such a
machine would be, in a machine's own words (`system` such as `linux`,
`arch` such as `x86_64`, `cores`, `memory`, `disk` and `declared`),
and anything left out is unknown; the
hourly cost is a decimal written out, such as `"0.12"`, in a
three-letter currency; `lasts` is the longest one lives, in seconds,
where its provider fixes it. Each offer comes back with the `provider`
that offered it, and a program that couldn't say is in `unanswered`
with why, rather than taken as offering nothing. Beside them, `needs`
lists the needs without a value this node places a `"Sprout"` by,
`["cloud"]`, so a client offers cloud work only where a node says it;
a node from before says none, and drops a sprout's `needs` unsaid,
where a node that says them refuses a sprout field it doesn't know.
An offer is the
provider's promise, never a fact about a machine: it only decides
whether one is worth making, and once made, the machine's own node says
what it is.

`"Place"` asks which of those machines work should go to. The work says
its `needs` and `prefers`, each one of `{"machine": name}`,
`{"system": "linux"}`, `{"arch": "x86_64"}`, `{"reach": network}`,
`{"accelerator": "gpu"}`, `{"tool": name}`, `{"cores": count}`,
`{"other": name}`, `"cloud"` or `"trees"`,
the earliest preference most wanted (a machine is a cloud one where it
declares it `costs_money`, as an offer does, and cuts trees where it
declares `trees`; a machine reaches a network it
declares in `reach`, or one it probes while its probe last answered,
and lacks one whose probe didn't; it has a tool its `kit` lists, lacks
one its kit doesn't, and
hasn't said one where it says no kit, nor has a machine not yet made;
it has `cores`, a count of one or more, where that many of its cores
are free, as below; it is `other` where it is any machine but the one
named, which no machine not yet made is shown to be, so none is made
for it, and that need is met where the work is placed and never asked
of the machine chosen); the
keys of the taints it `tolerates`; whether it `may_wait` for a machine
out of reach; how long it `lasts`, as an ISO 8601 duration such as
`PT2H` (`2h` reads too); and, where its asker says, the `fence` a
session started for it runs in, `{"kind", "from"}`. Its `kind` is
`fence` or `strict`, never `none`. Its `from` is `spawn` (the spawn
that asked), `quest` (the quest's README) or `default` (the harness's
own choice, said for the record). A declaration naming any other kind
is passed over, as an older node passes over the field, rather than
refusing the ask; one naming any other source, or none, keeps its
kind. The
`from` is the asker's own word, which the node doesn't check, and it
moves nothing. A declared fence raises an agent's fence when it is
stricter than the node's judgement of the asker, and never lowers it,
whatever declared it: the node can't tell the harness's start from one
an agent asks itself, so a session started below a strict one runs
strict. It moves only a start's judgement: a `Place` that starts
nothing and a `Run` are judged without it, and a start relayed from
another machine is judged by its link's end, its declaration raising
that judgement but not kept there, though a Mac whose node says
`fences_held` starts one relayed as the person's within the launcher of
the fence it declares (see The Socket). The person's work is judged as
before, and
each start keeps what it declared in its line in the book, as
`declared`. A node older than the field ignores it, judging as before.

Work naming `{"cores": count}` is placed by the heavy runs each
machine's queue has in hand (its room's `in_hand`, above). A machine's
cores are those it declares work may use (`declared.cores`), else
those it shows. Taken on it are the greater of two figures, never
their sum: the cores its runs in hand said, running and waiting, and
its cores busy now, the share `cpu.busy` of those it shows, counted
whole and one below none read as none busy, so a run in hand isn't
counted twice while work nobody said still counts, and part of a busy
core takes none. Where a run running said no cores the two are summed
instead, since the cores busy may all be its own. A machine that
declares its cores counts none busy: its share is of the processors
its host lists, a count it doesn't say. The machine has the cores
where those taken and the count asked are no more than its cores. That
is the rule by which a machine's own queue turns a run away, reading
the cores busy where the queue reads its load, and the queue's word is
still the last: a run placed by this may be turned away there, and one
placed without it is no more likely to be taken.

A machine hasn't said where it says no cores; where its room says no
runs in hand, or wasn't said within three minutes of now, before or
after, so a room dated further ahead than that is no more heard than
one as far behind; where a run running said no cores and the machine
counts no cores busy, as one does that declares its cores, says no
share, or says one measured more than three minutes from now or at no
time it says; or where a run waiting said none, or its harness doesn't
say what those waiting said. Needed, the work is kept off a machine
that hasn't said; preferred, it goes first to a machine known to have
the cores, and otherwise where it would with none named, a machine
known to lack them ranking with one that hasn't said. A machine out of
reach or stopped is passed for that alone, whatever its room last said
of its cores, so work that may wait still waits for it, unless no
return gives it them: it hasn't said where it says no cores or its
room last said no runs in hand, whatever count is asked, and otherwise
lacks a count past all its cores. No machine is made for cores: an
offer hasn't said, since the machine made of it says no runs in hand.
A count of none, or one that is no whole number, is refused as it is
read by the node, and `--need cores=` refuses one written in anything
but digits. The need is met where the work is placed and never asked
of the machine chosen, whose node may be too old to read it. Cores are
a run's need alone: work that starts a session and names them, needed
or preferred, is refused as its node reads it, saying so, at each door
that places one, a `Start`, one relayed, one weighed ahead by `Takes`
and a `PlaceToStart`, since the runs in hand are a record a session
writes, which may move a run and never where a session starts. `Place`
still answers work naming them, and weighs it as the run of that work
is (below), since no start may name them; so an asker that starts
where `Place` tells it names none.

The runs in hand are a record's word: as old as its harness's last
write and the link that carried it, and for a record a node is told
of, as old as its heartbeat whatever the room's `said_at`. Nothing
holds the cores between the placing and the run, so the node that
places a run counts its cores against its machine while the run goes
on and the machine's room doesn't yet show it (the `cores` of its
`loads`, below). The count begins as the run is placed. It ends as
the run ends, as its asker stops waiting, or as it fails to begin; or
once the machine's room is said half a minute or more after the
placing, as a start placed is counted; or after five minutes at most.
Counted are the most cores the run needs, else the most it prefers
that its machine was read to have free, so a run sent where the cores
it prefers weren't counts none. Two runs placed on one machine at one
instant are forgotten together, as either ends.

The count ranks and never refuses. A run that needs cores is kept
only off a machine whose room, by its own word, hasn't them free. Of
the machines left it goes first to one that has them free of the
cores counted there as well, the two summed: each count of cores it
needs is weighed as its first preferences are, met where the machine
has them so, and cores it prefers are met only so. Runs placed
together by one node so spread over the machines with room, rather
than all going to the last cores of one. Where no machine has the
cores free of those counted, the run still goes to one whose room
says them free, whose queue takes it or turns it away, as before
there was a count. A room may already show a run still counted, which
is then counted twice until the count ends: that sends a run to
another machine first, and keeps none from a machine. A record the
node is told of may be older than the room's `said_at`, so a run may
stop counting before its room shows it. An ask of where places
nothing and a start takes no cores, so neither counts any. The count
is this node's alone, kept in memory: a run another node placed, or
one this node placed before it started again, counts only once its
room shows it. Such runs may still be sent to the same cores, whose
queue takes what fits and turns the rest away, and one turned away
and asked again at once may be sent there again unless it asks for
another machine, as `mycelium run` does (`"Run"`, below).

A machine carries the taints its configuration
declares, and while they last, `on-battery`, `memory-pressure` (past
its queue's memory limit), `cpu-pressure` (past its queue's processor
limit), `cpu-saturated` (its `room` `saturated`, or at processor
pressure 80 or more where its room doesn't say)
and `disk-filling` (its `disk_band` past `healthy`; work tolerating
`disk-pressure`, its key before, tolerates it too, and a node older
than the new key knows only the old one), each
`prefer_not`, and `low-battery` (on its battery below 20%, when it is
let sleep) and `disk-full` (its `disk_band`
`critically_full`, where what it starts would fail to write), each
`never`. Work may tolerate `disk-full` by its key, as a cleanup run on
a full machine would; tolerating `disk-filling` doesn't lift it. The
person's work is held to it as an agent's is, so where every machine's
disk is critically full a start goes to a machine made for it, or is
refused with each disk named, rather than starting where it couldn't
write. A machine qualifies when
it is in reach, leaves after the work ends (now, for work that doesn't
say how long it lasts), is what each need asks (a fact it never said
meets none), and carries no `never` taint the work doesn't tolerate.
Those rank in four tiers, each after the one before: heard and neither
over nor saturated; heard and over; heard and saturated; then unheard.
Heard, its `room` was said within three minutes either way (three of
the minutes a link carries it in); an unheard room earns no processor
or memory headroom. Over, it carries a `memory-pressure` or
`cpu-pressure` the work doesn't tolerate. Saturated, it carries a
`cpu-saturated` the work doesn't tolerate, so work starts where it runs
at once, and still goes to the roomiest where every machine is
saturated, never refused; an unheard room is never saturated, nor
passed for it. A machine whose `declared` says `kept_lively`, as
`{"cpu": 28, "memory_available": bytes, "memory_full": 3,
"io_full": 1, "io_full_from": ["agents.slice"]}` (all but `cpu` may
be left out), is one the person
works at that the others take
new work from first: within its ceiling (processor pressure
machine-wide at or under `cpu`, as its `cpu_minute` says it, or over
ten seconds where its room says none; memory pressure at or under
`memory_full`, as its `memory_full_minute` says it, where it says one;
disk pressure at or under `io_full`, as its `io_full_minute` says it,
where it says one; and as much memory available as it keeps) and its
queue's
limits, it ranks after every other heard machine with room and before
those over a limit, since a machine over is swamped while one within
its ceiling is light by the ceiling's own measure; within its ceiling
but over a limit of its queue's, after those over too and before those
saturated; saturated, or past its ceiling, where it carries
`kept-lively`, `prefer_not`, and ranks over, it goes after every other
heard machine. Unheard, it ranks with the
unheard. It refuses no work, so where nothing else takes a start it
still does, and a start placed on it heard is past room, as the cloud's
paragraph below says, so the person's start goes to a cloud machine
with room before it. Work tolerating `kept-lively` ranks it as any
machine. Each part of a ceiling is read on its own, and one in
another shape is read as strictly as it can bear, said on the node's
log, never loosening the ceiling or spoiling another part: a number
not whole is rounded the strict way (a percent down, `memory_available`
up), and words or a number out of range, as a percent past 100, read as
the strictest (0
percent, or every byte); a missing `cpu` reads as 0, and a ceiling
that isn't an object of parts is held whole at the strictest, so
`kept_lively` is left out, or `null`, to keep none. A percent past
100, as 100.5, reads as 0 rather than 100, which would turn its part
off. A ceiling held whole is one its machine is always past, and a
part read strictly is past once its pressure is above it (above 0
percent, or for `memory_available` always), so where its node eases
it, it carries work off as from any ceiling it is past. A part name
this build doesn't read holds nothing and is said on the log. Each
line names the file that declared the ceiling; a ceiling heard from
another machine is read without a word, as its own node says it. The
log quotes at most 120 characters of what was declared, after
escaping. A node older than the field ranks it as any machine, and
one older than a part holds the machine to the rest of its ceiling,
so in a realm of mixed builds each part holds only for work begun on
a node that reads it. A part's shape widens only once every node
reads the wider one: a node of this build or later reading only the
narrower reads the wider part strictly, so the machine is past it as
above, while an older node reads it as its own build did. A machine
carrying the taint `cordoned`, `prefer_not`, is one being emptied.
Besides weighing as any such taint does, the key orders machines
ahead of headroom: of machines ranked alike by all above, meeting the
same preferences and with kits as new, one cordoned goes after every
one that isn't, however idle it is and however loaded they are within
their room. It yields to all that is ordered before headroom, so that
emptying a machine leaves no work worse placed by any of it: a
cordoned machine heard with room still takes work before one kept
lively, over a limit, saturated or unheard does, takes a run whose
cores are free only there, takes work preferring what only it has,
and takes cloud work where its kit is the newest. It yields to
nothing else: a machine heard with room that would rather not by
another key, as one on its battery, goes before it. It refuses no
work, so work only it fits goes to it, placed and not past room, and
no machine is made for the taint; said as `never`, the key refuses as
any taint does. Work tolerating `cordoned` ranks it as any machine.
The placement log's judgement of such a machine carries
`"cordoned": true`, left out otherwise, and hindsight counts work kept
from it for a machine that isn't cordoned as neither a herd nor a
regret. A node older than the key only weighs it, so it orders only
work placed by a node that reads it. Within a
tier, the most
preferences met goes first; then, for work needing `"cloud"`, the
machine whose kit path this node first heard latest, as the newest,
one naming no kit after every one that does and a refused kit last;
then one not `cordoned`; then the most headroom, then by name. So
cloud work goes to the
newest kit's machines alone, spreading only among them. The node keeps
when it first heard each kit in `kits.tsv` beside `runs.jsonl`, a line
of a time and a path each, up to 1024 kits, so a restart ties none it
had heard; removing the file hears each afresh. A replay weighs only
whether a kit is refused. Of
the first and each as good but
for headroom within 0.05 of it (`NEAR_BEST`), one is chosen at random,
so asks alike spread rather than herd. Where the first and each within
0.05 of it are rooms this node holds for agents (`agent-rooms`) that
declare `costs_money`, the choice is instead among such rooms as good
but for headroom that have room of every kind:
the one with the least headroom and each within 0.05 above it, so the
machine chosen may be the one with the least headroom of those and its
`chance` one in as many as that draw was among. A machine has room of
every kind while it is neither over nor saturated, no taint it carries
would rather not have the work, its headroom before this start is 1.0
or more (`KEEPS_WEIGHT`), a quarter or more of its memory is available
and of its processors idle (`KEEPS_PART`), and fewer than four starts
this node placed on it are ones its room doesn't yet show
(`PACKS_AT_ONCE`). Such a room is paid for by being up, so work fills
one and leaves another to empty and be let go. Where no room has such
room, or a machine that is no such room is within 0.05 of the first,
one is chosen as above, among those with the most, so a machine of the
person's own keeps the share of the draw it had: one of the person's
in the cloud costs money too and is never let go, so it is never
filled, and a node whose `agent-rooms` names none fills nothing. A run
(`"Run"`) fills nothing either and goes among those with the most: no
start is kept for a run, so nothing would move a burst of them on from
the tightest room, and its decision's weights say no `keeps`. A
`"Place"` is weighed as a start is, as it is refused a full machine as
one is, so among rooms being filled it may name a tighter room than the
run of that work goes to; but one whose work names `cores`, needed or
preferred, asks where a run would go, since a start is refused for
naming them, so it is weighed as that run is: it fills nothing, is
refused no machine for the sessions it holds, and is drawn among the
machines the run of that work would be. The run is weighed again as it
arrives, by a draw of its own, and nothing holds the cores between the
two, so the ask says where a run would go now and promises the run
nothing. A node older than this weighs such an ask as a start, which
shows as a `full` miss, one a run is never given. A `"PlaceToStart"`
answered with another
machine counts nothing until its `"Start"` arrives, so asks answered
before the first of their starts arrives are all told the same room,
past the four. A node
places by the weights it was built with; going back to the machine
with the most room is a change to them. Headroom is one sum, its weights
named in `src/placement.rs` to be tuned:

```text
headroom = 1.0 * (1 - processor)               CPU_WEIGHT
         + 1.0 * memory_available / memory     MEMORY_WEIGHT
         + 0.5 * disk_free / disk              DISK_WEIGHT
         - 0.5 * starts / cores                SESSION_WEIGHT
         - 0.1 * sessions / cores              RUNNING_WEIGHT
         - 0.25 * a disk filling               FILLING_WEIGHT
         - 1.0 * each other prefer_not taint   RATHER_NOT_WEIGHT
```

Its `processor` is the more of its `cpu`'s `busy` and its cpu pressure
over 100, or pressure alone where it says no `busy`: how busy its cores
are tells machines apart that wait on none, and pressure still counts
where cores are shared out short. Over still reads from pressure alone.
A share it never said counts as none, and `cores` is its declared
`cores`, else its `cpu`'s, else one. Its `sessions` are those busy
there, since an idle one's memory is already gone from
`memory_available`, and its `starts` those this node placed there by
`"Start"`, or by a `"PlaceToStart"` answered with this machine, that its
room doesn't yet show: each counts until the machine says its room
thirty seconds or more after it, since a room said sooner can't yet
show a session begun, and no sooner than thirty seconds on by this
node's clock, whatever time the room says it is, or for five minutes at
most, kept in memory only,
so a burst of starts spreads across machines alike rather than piling
on whichever led. A `prefer_not` taint such as `disk-filling` is only
a weight, so a machine idle beside one busy may take work despite it;
a disk `filling` costs a quarter of one `nearly-full` or
`critically-full`, its guard clearing what has waited a while. The
answer is `{"placed": {"machine", "passed"}}`, `{"pending": {"misses"}}` when
only a machine out of reach would do and the work may wait, or
`{"refused": {"misses"}}`; each miss names a `machine` and `because`:
`{"lacks": need}`, `{"unknown": need}`, `{"refuses": taint}`,
`{"rather_not": taint}`, `"ranked"`, `"unreachable"`,
`{"stopped": since}` (stopped on purpose, since a time or `null`,
which work that may wait never waits for, since no dial mends it),
`{"leaves_first": time}`, `"unheard"` (its room unknown or said too
long ago), `{"full": most}` (it holds the `sessions_at_most` its own
`declared` gives, or, where that gives none, the one the offer it was
made of promised, judged under the same lock as the starts it counts so
a burst can't overfill it; never a run's, since a run starts no session
and takes no worker home, so a full machine still takes one as its
load allows, though a `"Place"` is refused it as a start is, since a
spawn starts where `"Place"` tells it, unless its work names `cores`,
which only a run may; so a run naming none may go to a machine
`"Place"` said was full) or, for an offer, `{"lives_only": duration}`.
Placement only
chooses: a machine says whether work starts there when asked, by its
own queue and taints, so nothing fits work against its room, which only
ranks it.

`"PlaceToStart"` asks as `"Place"` does, for an asker that starts the
work itself when the answer is this machine, as a pi session's spawn
does, and through `"Start"` when it is another. An answer naming this
machine counts as a start placed here; one naming another counts
nothing, since the `"Start"` that follows counts it there. So a burst of
spawns spreads as a burst of starts does, rather than each being told
the machine the last was. A node older than this answers it as a
request it doesn't know, and an asker then asks `"Place"`.

A machine whose link dropped in the last two minutes may be linked
again within seconds, since a link redials two seconds after a drop.
So work that names such a machine, which misses it only for being out
of reach, is answered that machine by `"PlaceToStart"`, and a
`"Start"` naming it, placed first as an ask that starts nothing,
waits for its link where that is all it misses there, then is placed
as any start is. It waits up to 25 seconds from when it was asked, so
one that already waited for room under its limits waits that much
less, and none once it waited 25 seconds. A start placed on another
machine then waits on that machine's answer for what is left of 115
seconds from when it was asked, at most 90 and at least 30, so its
wait for room, for a link and for the answer together stay under the
two minutes the harness waits on a start, and the harness never asks
again while the first is still going. A link that keeps dropping
redials more slowly each time, so it may come back only after the
wait: its waits double from two seconds to a minute, and on to ten
minutes while its machine has never come up since the node started,
by closing or saying nothing before its hello, however long its dial
took to say so. One that came up once keeps to a minute, so a laptop
asleep or cut off links again within a minute of its waking, and one
that comes up and stands over a minute starts the waits over. The
node's error output says which program's start waited and whether the
link came back, and when `"PlaceToStart"` answered a machine its
placement kept as missed. A machine out of reach longer is judged at
once, as before, and `"Place"`, which starts nothing, never waits.

Each placement, by `"Place"`, `"PlaceToStart"` or `"Start"`, is kept
as a JSON line in `placements/<date>.jsonl` in mycelium's folder, a file
for each day of the machine's calendar, so a monitor can judge how well
work was placed and a replay can place it again under other weights:
`at`, `start` (whether it was a start, or an ask to start answered
here), the `work`, every machine's facts as placing read them
(`machines`), each machine's `loads` (`sessions`, `placed` starts
beyond what its room says and, where runs it placed there still count
any, their `cores`), and the `decision`: the `placement`
answered and, for each machine, how it was `judged` (`machine`,
`qualifies`, `over`, `unheard`, how many preferences it met as
`preferred`, each count of cores a run needs being one more, its
`headroom`, and its `chance` of being the one chosen,
one in as many as the draw was among and none for the rest), and the
`weights` that weighed them (`cpu`, `memory`, `disk`, `session`,
`running`, `rather_not`, `filling`, `near_best` and `keeps`; a record
without them was weighed by the starting ones of before `running` was
said, one without `running` weighed each session running as a start,
by `session`, and one without `keeps` chose among those with the most
headroom, whether or not they cost money). A placement
the node can't keep is said on its error output and answered all the
same. An ask of where work would go, a `"Place"` or a judgement of
`"Takes"`, is kept at most once a minute, by its `at`, since each
line holds every machine's facts and a busy node is asked thousands
of times an hour; work placed to start or to run is kept each time.
An ask to start or to run that is placed nowhere is kept at most
once a minute too, since one held for a machine that is gone is
asked again each minute; any ask placed nowhere is counted apart
from those placed, so it never takes the minute's line from one a
replay reads. A `"Start"` placed nowhere is still kept each time.
When a day's file is
first written, and as a node keeps its first line, the files of days
more than 3 before it are let go, so the log holds about three days;
`mycelium placements` asked for more hours than that judges what is
kept.
A processor reading that isn't a number counts as none, so every
`headroom` is a number.

`"Takes"` judges each of `starts`, one after another, as `"Start"`
would: by the asker as its own declared fence makes it, then the book
of starts, then placement. It answers the last one's placement, or the
refusal the first refused would answer. It starts, counts and books
nothing; its placements are logged as a `"Place"`'s are, at most one
a minute, as placements and not starts. The
book weighs the starts together: the person's stop on agents' starts, a
session coming back already, and the hour's limits, past which a start
would wait longer than a minute from when the one before it would have
gone. With `ordered`, an agent's start that is word for word a carry's
arrival is weighed uncounted, as the carry line its order keeps would
free it; that line is kept only after the ask, and the start itself is
still held to it. At most 128 starts are weighed in one ask. It weighs
the realm's machines alone, never a machine made from an offer. It
holds no room either: the carry's starts follow it by as long as its
sessions take to end, up to 15 minutes, and other starts in that time
may use the hour's room it found. It is this node's judgement alone,
too: a machine a start is relayed to judges it again, and may still
refuse it once the carry's sessions have ended. A carry asks it before
any session is told (Carrying a Quest). A node from before it refuses
it as a request it doesn't know, which refuses the carry too, saying
this machine's node is too old.

`"Start"` places `work` as `"PlaceToStart"` does (as `"Place"`,
an agent's start held to `runs` too, and one carrying a `zone` a cut may
be given, not preferring `"trees"` itself, would rather a machine cutting
its tree, below) and starts `command` held
there through the person's login shell (`$SHELL -lic`), so it has their
environment rather than the node's, and the realm's kit's tools first on
its path where its node is given a kit (`--kit`) and carries it, having
found no agent could change it, as a machine's `kit` says above: put
there after the profile runs, since a profile, or a Mac's `path_helper`,
sets the path
afresh, and a login shell that isn't interactive may never read the
file adding the person's own. It begins in `folder`: a full path
on that machine, or a path within its home, such as `src/core.nix`,
since each machine's home is its own; `mycelium start --folder` says a
folder under home that way. It begins in its home when `folder` is
none or names no folder there, unless `strict` is true: then a `folder`
that machine hasn't, or can't look at, is refused, as `tern has no
folder src/elsewhere, which the start names` (a path within tern's
home), since the work it's for is there and home won't do, unless
that machine cuts the start a tree for its `zone` (`trees`, above). A
sprout's start is strict; any asker may make one so. A strict start naming no
machine that the machine placement chose refuses so is placed again on
the asking node's machine alone, as a sprout's is (below). A start
that machine runs within its strict fence's launcher is refused so
too, strict or not, and whether or not its tree is cut, since that
fence won't let a command write home, and so is one there that names
no folder, or names home itself, as `tern would begin this
start at home, which its strict fence won't let it write, so the start
must name the folder of the work it's for`; one where pi fences itself
begins in its home as ever. `strict` is false where it
isn't said and isn't written when false, so a node, or a link's end,
from before it reads the start as ever, dropping `strict`, and it
begins in that machine's home; a sprout's command then ends itself
there ten seconds on, saying that machine has no such folder.
Where that machine's node is given a worker account other than its
own (`--worker-uid`, The Worker Socket), the launcher of a start's
fence runs it as that account. So a folder such a start names from
home, as `src/reef`, is found under that account's home as
`/etc/passwd` gives it, where the checkouts it works in are, not the
node's own, which is closed to it; with no home recorded, the node's
own is used. An agent's `"Run"` still finds its folder under the
node's home. A start within that launcher is refused
too, before anything starts, where that account can't enter its
folder: each folder from `/` down to it must let the account search
it, by its owner's bits where the account owns it, by its group's
where its group is the account's primary group or one naming it in
`/etc/group`, and else by everyone's. The refusal names the folder,
the account and the first folder that stops it, as `` tern can't begin
this in /home/kestrel/src, since its launcher runs it as account 1001
(worker), which can't enter /home/kestrel; ask for `--folder /` or a
folder that account owns ``. An account its machine's records don't
hold is never judged so, since its groups are unknown, and a node
given no worker account, or its own, judges no folder. An agent's
`"Run"` there is held to the same.
A start's holder runs as the node's own account and stands in the
start's folder before any launcher runs. So a start is refused the
same way, launcher or none, where the node's own account can't enter
its folder, as the kernel answers the node, a list of who may enter a
folder counted with its bits: `` tern can't begin this in
/home/worker, since its node holds it as account 1000 (mycelium),
which can't enter /home/worker; ask for `--folder /` or a folder that
account can enter too ``. A worker machine opens its worker's home to
the node's account, or a start naming no folder is refused so there.
The answer is the `machine`, the `held`
id, the `folder` it began in, and `attach`, the words that join it from
a terminal on the asking machine, to be run as given. It comes the
moment its holder holds, so it never says how the program fares. A
start a node made on its own machine whose hold fails within a
minute of that is said on that node's log, once: `hold <id> <how> at
once, as it was started` inside three seconds, and `hold <id> <how>,
<n>s after it was started` after them. `<how>` is how its program
ended, as its outcome keeps it (A Held Session); where its holder
kept none it is `kept no outcome, as its holder exited <code>`, or
`was killed by signal <n>`, or `ended, how it did unread` where the
node couldn't wait on it, which says nothing of whether its program
had begun; one kept that won't read is `kept an outcome that won't
read` before the same words. One ended as asked, or well, is not
said. A start another machine's node answered is looked for by the
node that asked it there, where it starts a session of the realm's
agent that no carry brings and that resumes none: where that node
sees no session of that hold on that machine, busy or idle, within
the 120 seconds a sprout waits, or 300 where the start carries a
zone, it says once on its own log `the start on <machine> held as
<id>, asked for <quest>, was answered as started and this node has
seen no session of it there <n>s on; it ended nothing of it`, the
quest left out where the start was no cell's or its quest reads as
no quest's id. It ends nothing: the hold is that machine's, whose
own log says how it ended, its session may be present there unseen
where the link fell meanwhile, and `mycelium attach <id> --on
<machine>` joins it or says the same. The arrival of a quest's own
trees and a program that is no agent's show no session, a carried
session is said by its carry, and one resumed waits its turn, so
none of those is looked for. Both lines are owed by a node that
stays up: one stopped meanwhile says neither of the starts it made
or asked before. The
node looks every three seconds, for a minute and a half, at a start
it made that resumes no session, and says `hold <id> parked within
<n>s of its start` on its log, once, where the hold's record says its
program is parked, or the program has said it quits to park
(`<id>.parked`, see A Held Session) with no `<id>.wake` beside that
word: its program quit to park, or quit unasked too often, which
takes up to a minute, and nothing runs in it until it is woken, or
its pi host is away, and it tries again by itself. One that quit to
start again by itself, a wake said beside its word, isn't parked. It
looks no more once the hold has ended, and a node stopped meanwhile
looks at none of the starts it made before. The starter is told
nothing, and one that parks after those looks is said nowhere: both
read it from `mycelium holds`. One resuming a session is never looked
at, since its record says parked while it waits for its turn, and it
starts by itself. A start that
isn't placed, or doesn't start, is an error saying why, such as
`nowhere: skiff isn't kestrel`. An agent's start is held to its own
ground as its run is (`"Run"`): every machine looser than this one,
beyond the doors this machine's fence `accepts` for it, is missed as
`looser-ground`, `never`, naming the machine and the fence it lacks,
and a start naming one is told only that, as `this asks as a
strictly fenced agent, so it starts nothing on looser ground: ...`. A
machine made for it is held to the same once it links, and let go
where it is looser. The person's starts aren't, nor is an agent's
reopening: the person's `pi` given `--session` and a bare id, with at
most `--model` and a model after them, and nothing more, in no folder
of the asker's, naming one machine alone. It begins where a start in
no folder begins, in the home folder. An agent may reopen so only a
session of its own quest, or one this node's book says it or its
orchestrator started, judged as the session its process owns alone,
as the kernel and pi's records prove it, as a run's work trees are,
never by the nearest claim, since a pi host's sessions share its
process. Any other is held to its ground, and a refusal for looser
ground then ends `; <id> is reopened from fenced ground only by an
agent of <quest>, one its orchestrator started, or the person`, with
`, and this asks as no session proved alone: <why>` after it where
none is proved. A session whose node said it `Ended` is judged as it
was last carried here, kept for a week once let go, in the node's own
state rather than the mesh's folders, so no session here sees it; one
this node keeps no record of from the last week is reopened from fenced
ground only by the person, and so is one going by its id alone, refused
as `<id> goes by no name of its own here, so it is reopened from fenced
ground only by the person`. A name a reopening asked of the session's
machine without its asker's fence and that went unanswered, which the
asking node keeps, is asked there again only by a reopening of a
session there, let through without its fence again.
A reopening let
through to a machine on looser ground goes there without its asker's
fence, and makes no machine, since it brings back a session where
and as it was rather than starting the asker's work there; one whose
machine is no looser keeps its fence and goes as any start, which a
node of any age takes. Only the session's own
node knows it ended, so a start relayed from another machine's node in
that shape, whether or not it says it carries, is taken only for a
session that ended on this machine, and otherwise refused as `no
session <id> ended on <machine>, so nothing is reopened here`, whoever
asked. Nor is one taken for a session that comes back by itself: one
still live (`<id> is still live on <machine>`), parked with a holder
there to wake it, as a running holder's park or a park marker of this
boot names one, the marker where the presence says parked or the
holder's own record says its program is (a park with none has nothing
to wake it, and a marker outlasting its park counts for nothing, so
either is reopened as any ended session), held by a holder there,
carried away or waiting for its turn, each refused with why. One that
never ended there is refused as held or coming back where a holder
resumes it, as it names it in the words and scripts read below (an
id or log path ending in `_` and then the id counts too), or it was
carried away from there or waits its turn there, and otherwise as
never ended there, whatever ids it begins; nor while the carries
can't be read. Once taken, the session is held as being reopened
while its start runs, and another reopening of
it meanwhile is refused as `<id> is being reopened on <machine>
already`. The hold ends when the start here answers, which it does
within seconds, since a holder silent for ten is killed, whether or
not its asker still waits; one stuck before it answers holds it at
most eleven minutes, a minute past the longest an asker waits on one.
A carry's arrival from the machine relaying it, word for word as a
carry writes it, which starts pi only once `pi-carry arrive` has taken
the carry, is judged by the carry, but its session is still held
while its start runs, and refused as being reopened where another
start holds it, or holds a word as written that begins it. Any other
start relayed here is held, in the same words, to each session it
names by `--session` or `--session-id`, alone or with `=`, under any
program or in the script given right after the `-c`, alone or among
other letters, of `sh`, `bash`, `zsh`, `dash`, `ksh` or `mksh`, where
every word between the shell and the `-c` is a flag, reading only
`$N` and `${N}` as its positional parameters, and to each id a log's
path may end in, what follows each `_` of its name.
Each word it names as written is held, too, to each session here that
word begins, and to each another start holds that it begins, since pi
opens one so; it is refused where another start holds, as written, a
shorter word that begins it. A holder whose command names a word
beginning a session, which no session there has as its id, holds
that session too. Each is refused where one comes back by itself or
is being reopened, or while the carries can't be read, as `no start
naming a session is taken on <machine>, as its carries can't be
read`, and held while its start runs, though it need not have ended
here, since its asker fenced it. A start only shaped as a
carry is held so too. A refusal of a session a word begins names the
word as asked, and a log path's tail begins nothing. An id a script
works out as it runs, a script in any other shape or shell, as after
`-o pipefail` or `--` or reading `$@`, or a resume naming none, as
`pi --continue`, is not judged. A start asked of the node itself and
placed on its own machine takes the same holds while it starts there,
never as it waits for room or a machine, and is not judged by them: it
is refused where another start, relayed or asked here, holds one of
them, as a relayed start is, and the two refuse each other only while
both start. A reopening let through without its asker's fence is
asked only of a node whose
link says `reopens`, since one older
would take it as any relayed start, so one asked of an older node is
refused as
`<machine>'s mycelium is too old to judge a reopening`, and one no
link reaches as `no link reaches <machine> now to judge a
reopening`. The person's, one held to its asker's ground, and one on
ground no looser go as any start. A start relayed from
another machine's node is pinned to this one, which is never looser
than itself. A node run as a systemd unit
starts each holder in a scope of its own, `mycelium-pi-<held>.scope` in
`agents.slice`, so the session outlives the node and is weighed as an
agent's, never on the floor kept for the person's own programs. The
scope is made with `OOMPolicy=continue`, as one a terminal's hold is
started in is: where the kernel kills a process in it for memory, as
a tool the session ran, that process ends by the signal and the
holder and its program go on, where a scope given no policy is
stopped whole. Nothing then stops the scope, whichever process was
killed: where it is the program, its run ends as a killed run does,
and where it is the holder the hold is lost, its program left with
no terminal, which ends pi but not every program. In both, what
the program started and that doesn't end with it runs on in the
scope, named in no list of holds, until it ends, the machine shuts
down or the scope is stopped by hand, as
`systemctl --user stop mycelium-pi-<held>.scope` does. A scope keeps
the policy it was made with through every park and wake, as
`systemctl --user show -p OOMPolicy mycelium-pi-<held>.scope` says
of it, so one made with none is stopped whole still until its hold
is ended and its session held anew.
The policy answers the kernel's kill alone: a service that kills a
whole group for memory, as `systemd-oomd` does one it is set over,
ends the session whole. A
start placed on
another machine is asked of it through the link this node keeps to it,
without the tools its work prefers, since a node too old to read one
may have been preferred and would end the link rather than answer, and
without any need or preference for `cloud`, which was met here and
which a made machine's older node can't read either, and
its `attach` comes back as the words that join it over the dial,
as a held session's `attach` says, such as `mycelium --realm work
attach --on kestrel <held> -- ssh -t -o ServerAliveInterval=5 -o
ServerAliveCountMax=3 -- kestrel mycelium --realm work attach
<held>`. It fails with a reason when no link reaches the machine, its
mycelium is too old to start sessions, or it doesn't answer within 30
seconds.

A start that no machine of the realm takes first has a machine the
node made and its provider stopped started again, where being stopped
is all that keeps the start from it and whoever asks may be placed
there once it links, as a booking below says: `PROGRAM start PLACE`,
told who asks in `MYCELIUM_ASKER` as a make is, given five minutes.
The program starts only a machine it stopped and still keeps, for
whom it serves, and ends with a failure otherwise, saying why on its
standard error. Once it ends well the node dials the machine again
and the start waits for its link as one waits for a machine just
made, so a room that kept its lanes is used before another is made
beside it. One that costs is started only for a start that says it
`may_cost`. Where none is started the start goes on to a make, and a
refusal then says too why the stopped machine wasn't started: what
it costs, that its provider is no longer asked, or its provider's
words. Starts the machine would take meanwhile share the one asking:
its provider is asked once, apart from the start that began it, so an
asker that gives up ends nothing, each start waits for the one answer
and then for the link, and none has it asked again until the time a
link is waited for has passed since it ended well. A machine started
so that a start then doesn't begin on is not let go for want of that
start: it stands as any machine the node keeps does, let go once it
stands empty or its time is up.

A start that no machine of the realm takes, nor one started again,
has a machine made for it.
The node asks its providers what they offer and judges each offer as
it would a machine, by the facts it promises, and for an agent's start
by the fence its `declared` says the machine would run, which must be
as firm as here and name its `runs`: a fact it doesn't promise
meets no need, and none is a machine already named. An offer whose
`hourly` is nothing, written with any number of zeros, may be made for
any start, so a provider lending machines that cost nothing is as easy
to start on as a machine of the realm. One that costs is made only for
a start that says it `may_cost` (`mycelium start --may-cost`), or for
the person's own start that names a machine or needs `"cloud"`, since
he pays for what he names; a start that doesn't is refused, saying
which offer would have done and what it
costs, and nothing is made. Of those that would take the work, it makes
one of the cheapest an hour within a currency, one costing nothing
before any that costs and a currency's code deciding between two that
cost in different ones, as no rate is known, after taints and
preferences, as
`PROGRAM make SHAPE --lasting SECONDS`: the work's
`lasts` and ten minutes to hand over, though no longer than the offer
lives, or as long as the offer lives where the work doesn't say. It
makes none where neither says, since no machine is made without an
end. The program is told who asked in `MYCELIUM_ASKER`: the address
of the session the kernel and pi's records prove asks, as a steer's
orchestrator is proved, as that session's own presence says it; else
`person` for the person's own login; else `unknown`, as for an agent
no session is proved for, a session whose presence says no address of
letters and digits (told in capitals), or any agent on a Mac, which
proves no session. A session the person granted is told `person`
instead, while its grant stands: `grants.json`, beside the node's book
of makes, is a JSON list of `{"address", "said", "at", "until"}`, the
session's address, the person's words granting it, when they said them
and when the grant ends. Its makes are booked for the person, so the
person's own starts may use them; its own fence still holds its work.
A file that can't be read, or a grant past `until`, grants nothing.
The node's journal, and a refused make's error, say
why for each `unknown`. A provider serving only some refuses the rest
by failing its `make`, and nothing is made; it should refuse a `make`
where the variable is missing too, as it is from a node older than it,
though `offers`, `link` and `release` never carry it. A machine made
is booked, before it is dialled, for the asker its make was told: once
it links, a start or run is placed there only when that asker asks, so
another agent's work goes elsewhere or waits. A machine whose book
line names no asker, as one written before makes told askers, is read
as an agent's whose asker is unknown, as its worker mark reads it, so
no asker's start or run goes there, nor is it named a room, below:
releasing it and making another is what serves. The person's own
starts go only to a machine booked for the person, never to one an
agent's make booked, whose worker home that agent wrote. A
preview is held to it as its run would be, and an ordered carry there
of another's session is refused but to a room, below; only a start
pinned to the machine
made for it is not held to it. The booking is the making node's, kept
while it runs and made again as it redials its book. Like the judging
of a run, this fences habit, not an agent set on passing as another,
which runs as the same account; an agent's process left with no agent
above it is judged the person's. A machine named in `agent-rooms`,
beside the node's book of makes, a name a line, past blank lines and
what follows a `#` on any line, is a room made for agents to share:
already up and paid for by being so. The node writes it as
`mycelium rooms add` and `rooms remove` ask, though placement
trusts every line, one written by hand included, holding
`agent-rooms.lock` beside it, giving up after 20 tries 50 ms apart,
and putting the new file in place whole: every other line kept as it
stood, its line endings too, synced before it is renamed in, mode
0644, and never written through a link. A name is letters, digits,
`.`, `-` and `_`, at most 253 of them. It names a machine a room only
where its own realm's lines in the book hold it made and standing
for an agent, refusing one made for the person, or before makes said
for whom, and one another node made or nobody did, since naming one
lets every agent's work go there. Only that make's own asker or the
person names it one, never another agent, whose work its booking
kept out; a session the person granted names one only as itself,
though it makes as the person. It is judged again once written, and
a machine released is taken out, so no name outlives what it was
judged on, and an add whose second judgement refuses takes out
only a name it wrote. Anyone may take one out, which only sends work
back to the machines it would go to anyway; whoever asks, the node
says on its log who. A file past the most read is never written again.
The node names a machine it made for a proven agent a room itself, as
that make's asker would, once the start it was made for lands there,
and again for each such make standing when it starts, so every agent's
work may take its free places rather than ask for another machine. One
made for the person or for `unknown` stays as booked, as does one whose
start failed, which is let go, and one whose name, its provider's word,
isn't a name as above.
Every agent's start or run may be placed there, a granted session's
and one from no one known included, whoever it is booked for, since
its booking says who pays for it and may let it go,
not who may use it; the person's own go there only where it is booked
for the person, never where its book line names no asker, nor into a
worker home an agent's make wrote. Any run the person asks naming one
machine alone, a room not booked here for the person (an agent's make
booked it, or its book line names no asker, read as an agent's as its
worker mark is, or this node never booked it but its link reached it
as a worker, since each node keeps its own bookings), runs there as an
agent's, in the agent fence. So the person's safe word reaches every
room though no session asks it, and the person's own login still
never runs in a worker home an agent wrote. Such a run is placed as
an agent's run is,
and a `"Place"` the person asks of it the same way, so where it is told
the run would go is where it runs: the asking machine must declare the
agent fence and the room must say it runs commands in it, or the run is
refused, its refusal saying the person asked it and it was sent as an
agent's, and, where no booking on this node names the room, that none
does, and why none will come: a node books its own makes again as it
starts, before it dials them, so the room was made by another node, or
by this one in a line of its book that can't be read, names no realm
or names a provider it no longer asks. A refusal the room itself sends
back reads as an agent's, and names the room, so it isn't taken as the
asking node's own: `osprey refused the run:` and its why. A room
whose hello doesn't say `plain_runs` would drop who asked and run the
person's command through its login shell, profile and all, so the run
is never sent there: it is refused before it goes, saying the room's
mycelium is too old to run the person's command without its home's
profile and tools. The
run says `"asked_by": "Person"`, which only a node says: one an asker
puts there without naming a machine it comes from is cleared. The room
runs it through `/bin/sh -c`, never the login
shell, so no profile of the home the agent wrote runs before it, and
takes every folder of that home off its path, by name or by where it
leads, before the kit's tools go first, so nothing the home holds
shadows its command: one found only there isn't found, and for a name
with no slash the run says so on its error output, naming the path it
had and the folders it took off the path it was given, and ends 127, as
the shell would. A program found that ends 127, as one does that runs a
program it doesn't find, may have looked for a tool only those folders
held, so where any were taken off, the run says the path and those
folders after it ends, and ends as the program did. The agent runs as
the run's own user, who can write folders outside the home too, so a
folder that user owns or can write goes as well, and so does one under
a folder it owns, or can write without the sticky bit, up to `/`, since
it could rename the folder away and put its own in its place: `/tmp`
goes, though a folder under it that another owns and the user can't
write stays. On a Mac, Homebrew's `/opt/homebrew/bin` belongs to the
user, so it goes too. Whether the user can write a folder is read from
the folder's owner, group and mode: it can where it owns the folder and
the owner may write, where the folder's group is one it is in and the
group may write, where any account may write, and where access(2) says
it can, as an access list may grant, and root can write every folder.
No answer of access(2) alone keeps a folder: a fence that binds a folder
read-only makes access(2) say no, though the same user writes it
outside the fence, so a fence can only ever take more folders off the
path, never fewer. The node's own mycelium, named by where it is so the
path it judges never finds it, judges the path before the command
runs, as the hidden `mycelium kept-path`; where it can't run or answers
nothing the shell can read, the run doesn't start, and ends 126 saying
its path went unjudged. Each folder kept is named by where it leads,
one that can't be entered, which may not be there yet, goes, and a path
left with nothing is `/usr/bin:/bin`, never empty. The node starts the run, and
any fence launcher before its shell, without the variables that load code as a
program starts, which the node's environment could name in the home:
`LD_PRELOAD`, `LD_AUDIT`, `LD_LIBRARY_PATH`, `GCONV_PATH`, the five `DYLD_`
ones, `BASH_ENV`, `ENV`, `NODE_OPTIONS`, `NODE_PATH`, `NODE_COMPILE_CACHE`,
`OPENSSL_CONF`, `OPENSSL_MODULES`, `PYTHONPATH`, `PYTHONHOME`, `PYTHONSTARTUP`,
`PERL5LIB`, `PERLLIB`, `PERL5OPT`, `RUBYLIB`, `RUBYOPT`, `GEM_PATH`,
`GEM_HOME`, `LUA_INIT`, `LUA_PATH` and `LUA_CPATH`, each of those three also as
Lua 5.2, 5.3 and 5.4 name it, as `LUA_INIT_5_4`, which Lua reads before the
plain one, and `JAVA_TOOL_OPTIONS`, `JDK_JAVA_OPTIONS` and `_JAVA_OPTIONS`.
Perl reads `PERLLIB` only where `PERL5LIB` is unset, so taking one away and not
the other would wake it. The list is what the node takes away, not every way a
program may come to load code. A program that needs one there sets it itself.
The home is the one the node runs it in, and the `HOME` its launcher gives
it too, so a launcher that takes `HOME` away or points it elsewhere
leaves neither on the path. `HOME` still names that home, so a
program the command runs that reads its own files from there reads
what the agent left. Each run's journal keeps `asked_by` beside its
`by`. One machine named twice is still one, and this node's own
machine stays the person's whatever the file names. Since any session
may write the file, naming a machine
there only ever fences the person's runs to it, never loosens them,
and never fences them to a machine that is no worker and no agent's
make booked, as the person's own machines aren't. Work that names
none of the workers may go to it though it costs
money, ranked by its room as any machine is, so before a machine kept
lively while it has room, and after one within its ceiling once it is
over a limit. The node marks each one `"held_for": "agents"` as it
places, from its own file, and every other as booked, never from what
the machine says, and a link keeps nothing a machine says of it. A
session the person granted is booked as the person but isn't one: its
starts go to a machine booked for the person, and not named in the
file, only where they name it, never to one an agent's
make booked, and even then that machine is full one session short of
the most it holds, kept for the person, where it says or was promised
a most. A start of its that no machine takes goes on to a make. A
carry asks as its session, which never says whether it is the
person's, so a room another's make booked takes any session carried
there in the agent fence at least, as it takes the person's run: one
that ran unfenced comes back fenced, and the person's own login still
never runs in that worker home. The file is written by whatever
keeps the rooms, and any session on the node can write it, so it
fences habit as the booking does; a writer puts a new file beside it
and renames it into place, so a placement never reads one half
written. A file that isn't there names none, and so does one that
can't be read or isn't a plain file, said in the node's journal once
each time that changes; only its first 64 KiB is read. A start relayed
from another machine's node makes nothing, since it is pinned to this
machine by name, which no offer meets. The program writes one JSON line,
`{"place", "machine", "until"}`:
where it is, as `--via` names it, the name its node will say for
itself, and when its provider ends it whatever else happens. The node
dials it as it would `--via PROGRAM:PLACE`, waits up to five minutes
for it to link, places the work again by the machine's own facts, and
starts it there. It lets the machine go, with `PROGRAM release PLACE`,
at `until`, at once when nothing started on it, and once its work has
handed over, but for a machine named in `agent-rooms`. A room is a
shared machine cells are packed onto up to the most it holds, so its
first work handing over before the last ten minutes of its time lets
nothing go: its link is dialled again, and the room is let go once it
has stood empty for 20 minutes, a while long enough that one cell's
work following another's finds it still there. It stands empty while
no session there runs a turn, no start the node placed there is on its
way, no run it handed on there still runs, and the room's own facts
say in `holds` that it holds no program, such as a build, but its idle
sessions. A room whose facts say nothing of what it holds never stands
empty; a session that ended, is parked, idles unheld or is out of
reach is no work. A start
whose needs a room with room meets goes to it before any make. Each
make and release is kept as a JSON line in `made.jsonl` in mycelium's
folder, `{"at", "made", "realm"}` with the machine, its place, shape,
provider, `until`, hourly cost, the `sessions_at_most` its offer's
`declared` promised, where it promised any, and its `marks`, the
`reach` and `taints` that `declared` named, and
`{"at", "released", "realm"}` with why, so what was made and for how
long can be summed. Every realm's node on the machine keeps the one
book, so each line names the realm whose node kept it. A node started
again links each machine its realm's lines say is made and not let go,
where it still asks the provider that made it, at its path or built
again into the Nix store (the same path past the store's hash), and
books as let go each whose `until` passed while it was down. A line
naming no realm, kept before lines named one, is never linked again.
A start whose providers make nothing says why: each machine's and each
offer's reasons, and each program that couldn't say what it offers.

A machine made reaches `world` and carries its taints as its make's
line marks it, from the node's own book, whatever the machine says
later, since a machine may say anything of itself and only its maker
knows it was made to reach world. No other machine reaches `world`,
whatever it says, so only work naming world lands where the maker's
world taint is, and world work lands only where the maker said world
is. A machine its maker marks as reaching `world` carries the world
taint too, whatever taints its marks name. A machine whose make's line
can't be read never reaches `world` and carries a world taint, so
nothing unmarked lands on it either: it fails closed, and one that ever
carried the world taint keeps it until it is let go. A machine given
by `--via` is marked from the node's own command line,
`--via-marks PLACE=MARKS`, MARKS in the shape of a make line's
`marks`, such as `sandbox-1={"reach":["world"]}`, as the person's
configuration wrote it; a `--via` with none is read as a machine not
made here, and a `--via-marks` naming a place no `--via` dials stops
the node starting. Beside its marks, MARKS may hold `costs` as an
offer says them, `"costs":{"hourly":"0.12","currency":"USD"}`, for
a machine made by hand, which no line of the book keeps; costs that
don't read as an offer's stop the node starting too. The marks are
kept by the name the machine says for itself, which its link holds it
to: a made machine's provider names it, and a `--via` machine's first
hello does. A node started again reads its marks again from its book
and its command line, and the world taint with them, but that a
machine once carried the world taint lasts only in the node's memory:
a taint a machine said of itself, or one a doubt since cleared gave
it, lasts only until a restart, which loses nothing, since such a
machine never reaches `world`.

A node started with `--vias-taints FILE` gives the machines it links
with taints beside their own, read again at each placement, so a
machine may be kept from work, or let back to it, without the node
starting again: a `MACHINE KEY WHY` line each, MACHINE the name the
machine says for itself, WHY optional, blank lines and those starting
`#` passed over. Each line's taint is `never`, so work that doesn't
tolerate KEY never goes to MACHINE, as `--tolerate KEY` on a start lets
it; a taint only narrows where work goes, so the file can't widen it,
and a line naming a machine alone gives nothing. It is given after the
maker's marks, which it never changes. A machine the file names that
said nothing of itself is held out of reach instead, taking no work
while the file names it, since a carry takes a room that says something
as the person's own. The file is refused as `--vias-file` is: where it
isn't a plain file, a user other than the node's or root owns it, or
its group or anyone may write it, judged on the file it opened. What a
read adds holds at once, but a taint lifts only once two reads running
don't give it, whatever else changed, as a links file's line goes.
Placements may read it moments apart, so that guards little against a
file written in place: write it whole, by renaming a new file into its
place, so no read finds it short. A file refused, or one that can't be
read, keeps the taints held, so a slip keeps work where it was kept;
before any read of it could be taken, as when the node starts on one
refused, no work goes to another machine, and none is made, until one
can. A file taken away gives none, which is how its taints are lifted,
so its folder is held to the same owners, and may be written by others
only where it is sticky; a file gone from any other folder is refused,
as is a link left pointing nowhere. Each change in that, and a file not
there, is said in the node's journal once. A node older than the flag
refuses to start with it.

A node started with `--cordon FILE` reads from that file the one
machine a packer would empty, again each time it weighs the other
machines, and gives that
machine the taint `cordoned` as `prefer_not` beside its own, so new
work goes there only where no other machine takes it. The file is the
packer's own and never the `--vias-taints` file, which the node
doesn't change for it, and what it gives is given after that file's
taints. It is one JSON object,
`{"v": 1, "at": "2026-12-06T09:30:00Z", "cordoned": ["MACHINE"]}`:
`at` the moment it was written, RFC 3339, MACHINE the name the machine
says for itself, what else it holds passed over. An empty list
cordons none, which is how a cordon is lifted. The node keeps the
bounds on it, whatever wrote it. A cordon never refuses work: work
that only the machine fits, or that names it, still goes there, and
none is made in its place. A file naming more than one machine
cordons none, as does one naming what could be no machine's name: a
name is 1 to 64 bytes of ASCII letters, digits, `-`, `_` and `.`. So
does one whose `at` is more than five minutes before
the read, or more than 30 seconds past it, so a packer that stopped
leaves no machine cordoned, and a packer writes it again, whole and
by renaming, well within that. So does one whose `v` isn't 1, one
that doesn't read as this, one of more than 4096 bytes, and one
refused as the taints file is: no plain file, owned by a user other
than the node's or root, or writable by its group or anyone, judged
on the file it opened. A machine it names that said nothing of itself
is passed over, never held out of reach. A machine that says
`cordoned` of itself keeps its own word. Nothing is held between
reads, so a file refused, gone or unread costs at most a start on a
machine that still takes work. Each change in why it cordons none,
and in the machine it names, is said in the node's journal once, in
the node's words and none of the file's but the machine's name. Why
is one of a closed few: the file isn't there, can't be read, doesn't
read as a cordon, is of a `v` this node doesn't read, says it was
written more than five minutes ago or more than 30 seconds past now,
names more than one machine, or names what is no machine's name. A
line naming a machine says only that the file names it. Where that
machine is given nothing, the journal says so once: it is the node's
own machine, no machine heard goes by the name, or it has said
nothing of itself; and once more, that it is cordoned now, when it is
after all. Only
the reading node's placements bend: it never gives the taint to its
own machine, so it cordons none where the file names that, and a
start asked of the cordoned machine's own node still lands there. A
carry easing sessions off a machine ranks where they go as placement
does, one `cordoned` after each standing as well that isn't, and
passes cordoned cloud ground over for one of the person's other
machines, as easing's own words have it. A
cordon is advice to placement and no guard: it holds nothing against
a machine that misreports its kit, reach or room, and whoever may
write the file as the node's user may turn new work from any one
machine while others fit, as a machine saying `cordoned` of itself
turns it from itself. Where the machine so cordoned is the best of
the person's ground in the cloud, either also turns a session eased
off a hot machine onto one of the person's other machines, one heard,
not saturated, within its limits, not kept lively and carrying no
taint it would rather not take work for. A node older than the flag
refuses to start
with it.

The node holds its own makes to a budget it reads from a plain JSON
file named by `--makes-within FILE`, read again at each make, so it may
change as the node runs,
`{"REALM": {"machines_at_most": N, "usd_an_hour_at_most": "D"}}`,
either limit left out for none. The machines counted are those the
realm's lines in this machine's book say are made and not let go, with
the node's makes under way, and their hourly costs summed in dollars.
A `--via` machine whose `--via-marks` give it costs counts too, once
its first hello names it, unless a make of that name stands, so a
machine both made and dialled counts once, and a refusal says how many
it counted so. A `--via` machine with no costs counts nothing.
So the budget bounds each node of the realm, not the realm as a whole:
a realm whose nodes on several machines each make may make up to it on
each. A make that would pass either limit is refused, saying which
and the counts, and waits for room as a start short of room does, up
to a minute, taking room a machine let go frees. A make whose line the
book can't keep counts against the budget until its `until`. A
`--makes-within` file that isn't there, can't be read, doesn't read as
a budget or names none for the realm, a book that may hide a make, or
a cost not in dollars against a limit in dollars refuses every make at
once, so a budget can't fail open. With no `--makes-within`, makes stay
unbounded, said once in the node's journal: no cap was asked for. The
journal says once each time why makes are refused or unbounded.

An agent starts sessions within limits the node keeps, so a cell gone
wrong can't start without end. Each start an agent asks counts toward
the nearest session claiming the asker's process, by its address, and
toward every agent's starts through the node. A pi host's sessions
all claim its one process, so there it counts toward the one the
asker names in `PI_SESSION_ID`, if it is among them, and otherwise
toward the agents of no known cell, who share one cell's number, as
on a Mac, whose `ps` won't say it. An agent sets its own environment,
so one on a host may name another of its sessions and charge that cell
instead. A claim on the node's own process counts for none of this,
and marks no asker as running below a session: a room's node writes
each seat's presence and names itself its owner, though no seat
started what the node starts, a link it dials among them.
In any hour a cell starts at most 32
and every agent together at most 128, and one past either is refused,
saying which. A claim proves nothing, so the 32 are a cell's fair
share, and the 128, with the ended sessions below, the bound no agent
gets round. A start counts whether it started or failed, since a failed one may
still have spent, and so does one still starting, so starts asked at
once can't pass the limit; a refused one doesn't, nor one relayed to
the node and refused there before anything began: placed elsewhere,
not taken now, or not to be begun for want of a launcher, a starter,
a home, its folder or leave to begin at home. The person's own
starts are never counted or refused. An agent's first start in the
hour that brings back a session the node knows has ended, on the
machine it ran on, counts toward neither, up to 256 through the node
in the hour, so every session a restarted machine held comes back at
once; past that, each counts as new work. A node knows only its own
machine's sessions as ended, since another's presence goes when it
ends, so a wave is asked of the restarted machine's own node. One
naming no machine stays on the session's, and one naming no folder
begins in the `cwd` its last presence said, where that folder is
still there, so pi opens it in its own project; one naming another
machine or another folder is new work there, and counts, since pi
takes its project from the folder. One naming no machine goes to the
session's whether it counts or not, since pi finds its log only
there. It is pi itself, named bare or under
`/run/current-system/sw/bin/` or `/etc/profiles/per-user/`, with no
word but `--session` and the session's id, so no prompt or flag gives
it new work, nor a file an agent wrote; never `--session-id`, with
which pi begins a new session under an id it finds none of. A bare
`pi` is the one the login finds, so it fences habit alone, and each
ended session once an hour through each node, and the 256, bound what
it hides. A second bringing back the same one within the hour counts
as new work, unless the first failed, which brought nothing back. An
agent's start bringing back a session on its own machine while
another start of it is going, or within two minutes of one that
didn't fail, counted or not, is refused, and kept as refused, as is
one parked with a holder a steer would wake, which wakes it instead,
and one whose holder already waits in the node's queue for its turn
to come back or runs it, since each would open the session's log
twice. A turn ends as the session is heard from or after a minute.
This guards only while the node holds the session as ended, not
against a holder asking its turn after the start or starting with
no node to ask, only for a start asked of the session's own node,
and only for a start in the form above
naming the session's whole id: one relayed from another node isn't
judged so, and one naming the session otherwise, with a prompt, a
flag or its file, counts as new work and isn't refused for this.
One whose id begins another session's known on its machine counts
too, since pi may open that one instead, and is still judged by the
one it names. Once its pi says it runs, nothing here refuses a
second. A
park is judged as a wake judges it: of this boot where both the
machine and the presence name it, or where either names none, and
with a holder here still running. One from an earlier boot, or whose
holder has gone, comes back by a start. An ask again under the same
name is answered the first start rather than refused for it, and the
person's own start is never refused. An id beginning
`-` is never one, and one running or on a machine out of reach is
never brought back. A
start past the limits with room again within a minute waits for it
and goes through; one further off is refused, saying in how many
minutes and at what time there is room, and that it goes to the
agent's orchestrator as a finding, since pacing is never the person's
to lift. The person stops the agents' starts asked of a node in one
act, `mycelium starts stop`, which holds through a restart till
`mycelium starts resume`, and while whether it stands can't be told;
an agent asking either, or the list, is refused. The stop is
`starts.stopped` in the node's state folder, so an agent able to
write there could lift it, as it could stop the node. Every start,
refused ones too, is kept in `starts.jsonl` beside `runs.jsonl` as a
JSON line, `{"at", "by", "started_by", "folder", "program",
"resumes", "reopens", "carried", "machine", "held",
"relayed_from", "failed", "refused", "title", "owner", "quest",
"sprouted_from", "made_by"}`: `at` in milliseconds, `sprouted_from` the hold
here whose session sprouted it through the worker socket (The Worker
Socket),
`started_by` null for the person's, `relayed_from` the machine whose
link relayed an agent's start counted here, which alone may end it
for its starter, `resumes` the id of the session it brings back
uncounted,
`reopens` the id of the session it brings back, counted or not,
`carried` the id of the session a carry takes uncounted, as below,
`program` the command's first word alone, so no argument is kept,
`failed` the node's reason alone, before the words naming the command,
and the rest only where they apply. The node reads it again as it
starts, passing over a line it can't read, and holds the newest 2,048,
never letting one go within the hour that counts or brings a session
back; once the file has
grown by 8 MiB and doubled since, it writes it again from those.
A start let go for room is held on beside those 2,048, and written again
with them, where it is the newest of its hold: it alone says who asked
for the session in that hold, what it is called, whose work it does and
who may end it, so a cell started in the morning keeps all of these
however many starts the node takes after. What the book counts, lists
and lets go for room is as it was. Such a line is kept while a session
the node holds names its hold, whatever its state, one out of reach or
ended too, or the hold is held on the node's own machine, which the node
tells the book each time it judges the sessions, and for a day after the
hold was last started or named: so a link that is down starts no day, a
hold nothing names keeps its line a day and no longer, and one judgement
that came up short loses no line. It goes at the first judgement past
that day; one dated over an hour ahead is taken as long ago, as the
hour's count takes it, so only a session naming its hold keeps it. It
stays past the day while an older start of its hold is within the 2,048,
or that one would be read as the newest of the hold again. Nothing held
so goes within an hour of the node's first judgement, since a node
started again knows of no naming before it and each link needs a while
to bring its machine's sessions; a hold nobody names by then gets no new
day. A node that judged nothing for a day or more, as a machine asleep
does, holds no naming fresh enough to keep a line by, so it lets nothing
go for an hour again. A shorter sleep is read as none, so an hour slept
through is spent: the first judgement after it lets go a start over a
day old whose hold no session has named to this node yet. Within such an
hour the book holds so what its
file held and what was started since, however many, so a node that is
never up an hour lets none go; past it at most 16,384, far past any
count of living holds a node has had: over that, those whose holds were
started or named longest ago go at the next judgement, a start dated
over an hour ahead taken as long ago here too, down to 14,336, and the
log says how many, opening `the book of starts held more starts past its
bound than it may`; the file is then written again at the next start
kept, whatever its size, so a node started again reads none of them back
to let go and say a second time. A writing that fails is tried again
only once the file has doubled, as any is, and a node started again
before then reads them back and says so again. Where the first judgement
past such an
hour lets any go, the file is written again at the next start kept if it
is over 8 MiB, and not only once it has doubled: it may have been
written within the hour, with every start read back. A naming is kept
only of a hold the book has a line of, so what sessions name grows
nothing. A start held so is the newest of its hold whatever older start
of the hold the book still holds within its 2,048, as an agent's that
counts within the hour outstays the person's after it: the person's is
the one read, and a book written again and read back reads it so too,
and holds within its 2,048 what it held, but for agents' starts that had
left their hour: a reading can let go one that still stood, or leave
within one that had gone, the oldest of the person's going past the
2,048 or coming within in its place, and no hold's newest start is lost.
Of two machines' holds under one held id, the later dated start is the
newest, and of two dated alike the one whose machine's name sorts last,
wherever each is held, so the machine an end goes to never moves as a
line goes for room. Which machine relayed a hold's start, and so may end
it from afar, is read of that machine's hold alone, whatever another
machine holds under the id. The day and the hour are read from the
node's clock,
as the hour's count is, so a clock set forward spends both at once, but
for one set a day or more ahead, which is read as a sleep and settles an
hour again. One set back over an hour leaves every naming dated far
ahead, and each goes as a start so dated is taken, so that too is read
as a sleep and settles an hour again, and a hold nobody names within it
gets no new day.
A start
dated up to an hour ahead of an ask counts, as a clock set back leaves
it; one further ahead doesn't. `mycelium starts` prints whether
starts are stopped and the newest 100. A start counts on the node an
agent asks, wherever it is placed, and only that node's book says who
started it, so each machine's node is stopped on its own. A start
relayed from another machine's node through the person's link is that
node's to count, book and stop, so the machine it runs on does none of
these again; one relayed by an agent is counted, booked and stopped
there as that agent's own start.

A session an orchestrator's carry takes to another machine begins no
new work there, so on the node that ordered the carry its start counts
toward neither limit, once an hour
for each session, sharing the 256 with the sessions brought back. The
node asked judges it so only for a start counted toward the very cell
that ordered the carry, word for word the start the carry gives its
session, and matching the newest carry of that session this node kept
in `carries.jsonl`, ordered from here within the hour, in that quest,
by that cell, to the one machine the start names, for the same reason.
The quest's own trees, which arrive as a session named for the quest,
match the newest such carry of any of its sessions. The carry was
proved as it was ordered, so only the sessions a cell was proved to
orchestrate start uncounted, as each carry arrives. The cell a start is
counted toward is still the asker's fair share, never proved, so an
agent naming the orchestrator's session could spend that session's free
start, though only on the very start the carry gives it. Its line in
`starts.jsonl` names the session, or the quest, as `carried`. A start
relayed from another node is judged as before, so a carry to a machine
where no person works counts each arrival on that machine's node. A
node older than this reads a `carried` line as a counted start, so one
rolled back counts those for the rest of their hour.

A start may carry `once`, the asker's own name for it, 1 to 64 bytes,
as `mycelium start --once NAME` gives it. An asker that heard no answer
can't tell a start that never came from one still landing, so it asks
again under the same name: the node answers that start, landing or
landed, rather than starting and counting another. The name is held
for who the node judged asked and the cell the start counts toward, so
another asker's same name starts its own; agents of no known cell
share one, so a name is best made unguessable, as the harness makes
it, since one that names another's start is answered it, attach words
and all. A start under it that
landed is answered for an hour, as long as it counts; one that failed
or was refused lets the name go, so asking again tries afresh, and
those who joined it hear how it failed. A joined ask is kept on the
start's own line, `"once"` and `"joined"`, the count of asks it
answered, and `mycelium starts` lists the starts still landing after
those that ended. Names are held in the node's memory, at most 4,096;
after a restart, one its book says landed within the hour is refused,
saying which machine holds what it started, since what joins it there
can't be made again. A start placed on another machine goes under a
name of this node's own, from its name and the asker's, so a far node
joins an ask again from here after the link stopped waiting, relayed
as it is: the far node answers a relay under a name it holds with
that start, landing or landed, and starts nothing more, though only
from memory: a relay isn't booked there, so a far node restarted
between a relay and its retry starts a second. One whose
far machine answered nothing after it was asked may still land there,
so for an hour an ask again under its name goes back to that machine,
not placed afresh; its line says `"again": true` and counts nothing,
the first having counted, though the person's stop still holds it. A
far machine that answers it didn't start lets the name go. A carry
names each session's start from the quest, the machine and the
session's last start from here, so one taken again after a start went
unanswered joins it, and one carried since starts it again. A node
older than `once` starts each ask; asked again where it went, one far
node that old starts it again, and that start counts nothing here,
as the first counted.

A start may carry `title`, what its cell is called on the map in place
of its window's name, as `mycelium start --title TEXT` gives it: one
line of at most 120 characters, with no control character. A node
refuses a start whose title is empty, longer or holds one, as the
command does before asking. Its line in `starts.jsonl` keeps it as
`"title"`, and a start relayed to another machine carries it whole, so
the node that relayed it and the node it started on each name the
session's `title` from their own book once it landed, as they name its
`started_by`; the newest line for a hold says, and one with no title
leaves the session its window's name. A third machine hears the
session's window's name, as the link carries no title. A node older
than `title` passes over it and starts the session as before, its
window's name its title.

A start may carry `owner`, the cell that owns the work, by its
address, as `mycelium start --owner ADDRESS` gives it; a node refuses
one that is no address, as the command does. It is the asker's word
alone, so it proves nothing, and its line keeps it as `"owner"`. The
line keeps `"quest"` too: the quest the session found asking worked
on, as that session's own presence says it, never as the asker does,
so a start no session is proven to have asked, or the person's, keeps
none, as it keeps no `started_by`. A start relayed carries `owner`
whole; the quest is not carried, since the node it lands on judges its
own asker the same way. Each node names a session's `owner` and
`starter_quest` from its own book as it names its `title`, and a third
machine names neither. A node older than `owner` passes over it.

A start may carry `made_by`, who asked for its cell: `{"cell": ADDRESS}`
or `"person"`, as `mycelium start --made-by ADDRESS` or `mycelium start
--made-by-person` gives it; the command refuses a cell that is no
address, and one start saying both, and `--made-by person` names a cell
of that name. `mycelium fork` gives a start none yet, and `mycelium
sprout` none but where a worker's session sprouts onto a sibling room
(`--on ROOM --in ZONE`): the node gives that start the asking session's
address itself, as it found it. A line does not say which of the two
gave its `made_by`, so a reader trusts neither further than a word. A
start joined to an earlier one of its name, as `--once` joins it, keeps
what that one said wherever the earlier one landed or is landing. Where
the earlier ask went to another machine that answered nothing, and the
name is asked again there, the node asked books the later ask's line
with the later ask's word, or none, while the machine it landed on keeps
the first's: the two may then name one session's maker differently, and
no answer says so. It is apart from `started_by`, the hand
the node found asking, since a cell that starts cells for others is the
hand of each and the maker of none. It is the asker's word alone, so it
proves nothing, and nothing weighs it: no start is taken, counted or
ended by it, and it is only drawn. A start that is relayed carries it as
said, and each node that books the start, the one asked and the one it
lands on, keeps it on its line as `"made_by"`, a refused start's too,
for as long as its book holds the line; a start the node makes itself,
as a carry's arrival, names none, and a sibling room's arrival that
names one says more than a carry does and is refused as such. A
`made_by` that isn't one of the two shapes as written here, one that
says `cell` twice among them, or whose cell could be no address, is read
as none, on a start and on a line alike, where an owner that could be no
address is refused: a start that didn't read would end the link it came
over, for a word nothing rests on. Only one a line's read holds as
nothing at all is a start that doesn't read: said twice, nested deeper
than a line is read to, a number past any kept, or a string that is no
text. One left out names none, and a node older than `made_by` passes
over it, and writes a book it keeps without it. Each node names a
session's `made_by` from its own book as it names its `owner`, in the
shape the start said it, and from nothing a presence says: the newest
line for a hold says, so a hold started again by a start naming none
names none, and a third machine names none, as the link carries none. So
does a session carried, whose arrival is a start naming none, and one
whose line the book has let go. A record naming none says only that this
node's book names none now, never that nobody asked. A record's
`made_by` that a reader can't read is read as none, as a line's is, and
only what a line's read holds as nothing at all is a record that doesn't
read, one said twice among them. `mycelium sessions` prints it with the
record, and the networks' `cell` record says it from its session's (The
Daemon Interface, below). It is no kin of `made-by`, the file in which a
machine keeps the machine that made it: that name is as good as the way
in that proved it, and `given`, the ways passed on, the `proven` a
link says of a carry and the `made` it says of a start or a run rest
on it, where `made_by` is an asker's word for
one cell and nothing rests on it.

A start may carry `zone`, where within the checkout it was asked in its
work lies, as `home/someone/dotfiles`: a sprout a `prefers_in` rule
moves out of a zone below its checkout's top carries it, beside the
words telling its session that zone. A start relayed carries it whole.
A machine declaring `trees` begins a start carrying one in a tree cut
for it, within the launcher that runs it, where the zone is a path of
plain parts, each of ASCII letters, digits, `-`, `_` and `.` and none
opening with `-`, spelled as its parts are: no `.` or `..` part, no
doubled `/` and none ending it; any other, or a start no launcher runs, starts as
before. The node placing a start carrying such a zone would rather a
machine declaring `trees`, after every preference the start names and
below its tier, so it still goes where none declares one; among offers
to make, only at no greater price, offers costing nothing being one
price whatever currency each names, below any that costs. Prices are
compared within one currency: between two offers that cost in different
currencies the currency's code decides, as no rate is known, so a
machine cutting trees may be made, or passed over, at either's price. A
start preferring `"trees"` itself has it weighed where it names it,
above the price, as any preference.
The node weighs what a machine declares,
so one running the start with no launcher still begins it where it
would have. The start asked of the machine chosen doesn't carry that
preference, and `"Place"` and `"PlaceToStart"`, which carry no zone,
never weigh it, so they may answer otherwise than the start goes. A sprout
carrying a zone waits three minutes longer for its session to be
present, since a cold cut takes that long. A node older than `zone`
passes over it, and begins the start where it would have.

Each minute a node tells the cells that started and own a lane that
sat idle. A session counts as such a lane where it is held, idle,
waiting on nothing its person must answer (no `wants`), and idle for
30 minutes or more since its last turn ended, by its presence's
`usage.turns.last.at`, else its `since`, else its `at`. A session
waiting on work of its own is no such lane: one holding a heavy lease
whose subject opens with the word `background` and whose `until`
hasn't passed,
one whose harness note in `job-workflow/running/<session>.json` lists
a job and names as `owner` a pi still running as `started`, or one
whose presence lists what it `waits` on. Leases and notes are read on
the node's own machine only. A note that can't be read counts its
session as waiting on a job, whatever pi wrote it and for as long as
it stays: one that can't be opened, isn't JSON, is a link or no plain
file, or holds over a mebibyte; and while the notes' folder is there
but can't be opened, no lane is told. The node's log names each such
note, and such a folder, as a read first finds it so and not again
while it stays so: eight notes a read, the rest counted and named at
the reads after; a note gone since the folder listed it is not named.
Where two reads overlap as a note changes, it may be named once more.
A lane's cells are
its `started_by` and its `owner`, each where it reads as an address.
The node tells only a cell running as a session on its own machine,
so a start relayed and booked on two machines is told once, and an
owner named on a third machine is not told. It tells each cell in one
finding from `mycelium@<machine>`, listing at most 20 lanes, each by
its address, machine, held id and idle minutes, and counting the
rest, with how to end one: `mycelium holds <held> end` for a lane on
the node's own machine or one its book started on the lane's machine,
which ends a start for its starter only where its own book took it as
relayed from there. Any other lane's line says it ends only itself, and
the cell is told to ask it to run `mycelium holds self end`. A lane is told
once per idle stretch, keyed by when its last turn ended: it is told
again only once it has run a turn and gone idle afresh, a day after
it was told while it stays idle, or once the node has started again.
A notice that can't be sent is tried again the next minute.

`"Sprout"` starts a session of new work, as `mycelium sprout` asks, held
in no window: the node makes the `"Start"` and starts it as above, under
the same limits. `words` is the work, a link alone or words, which
become the session's first words; `from` the address of the cell it
comes from; `on` the machine; `needs`, a list of needs as a `"Start"`'s
work says them, such as `"cloud"`, a machine that costs money
(`mycelium sprout --need cloud`), which it must meet; `model`, the
model its session runs on (`mycelium sprout --model`); and all but
`words` may be left out. A model is a provider's and its own name,
such as `"anthropic/claude-fable-5-2"`: letters, digits, `-`, `_`,
`.`, `/` and `:`, opening with none of `-`, `/` and `.` and holding
no `..`, so it is never a flag or a path, and any other word in its
place is an error saying it names no model. Pi is told it as the last
two words of the sprout's command, `--model` and the name, and that
command is a sprout's own still; where a sprout names none, the
machine it starts on chooses. A node from before `model` refuses a
sprout naming one, as any field it doesn't know, and a machine whose
node is from before reads the command as no sprout's own, so a room
there keeps no agent fence for it. A worker's sprout names none
([The Worker Socket](#the-worker-socket)). The person's sprout
needing `cloud`, which names no fence, declares the agent fence,
`{"kind": "fence", "from": "spawn"}`. A room takes the start
relayed to it as an agent's, and
keeps the agent fence it declares only where the room's rules for an
agent's relay hold (`"Relayed"`, [A Link](#a-link)): a proven link, sessions
running as an account of their own, an agent fence opening nothing of
the person's, and a told command, which a sprout's is. There the
person's session starts within the agent fence's launcher as the
room's own account, and can work in a repository as an agent's here
does; anywhere else it starts strict, as before. With no `on`, a
sprout with `needs` is placed
by them, wherever its folder is, and is never placed again here. With
no `on` or `needs`, a sprout whose folder is in a repository's own checkout
where the person keeps them, `~/src/<repo>` or
`~/src/<host>/<owner>/<repo>`, or in the trunk's tree of a bare
repository kept under home outside `~/src`, either fetching from its
origin, names no
machine, so placement chooses, as for any start, and new work goes
where there is room. Every other names this one, since no other machine has its
folder as it is here: one in another tree cut from a repository kept
elsewhere (its `.git` a file: a quest's tree, a zone's), a clone
kept anywhere else, as a
quest's scratch clone is, one with no remote, or in no checkout. What
a checkout holds uncommitted isn't looked at, so work on it names this
machine with `on`. Where the machine placement chose refuses the start
with `<machine> has no folder <folder>, which the start names`, alone
or wrapped after `: `, before anything starts there, a strict start
naming no need is placed again on this one alone, at once, held to
the ground it would be placed here on, since its folder was found
here. Any other naming no machine by a need is placed again with that
machine refused (`lacks-folder`) and asked of the machine chosen
then: of up to three more so, each after the one before refused it
the same way, while more than thirty seconds are left of its time to
answer. So a room that hasn't a folder doesn't fail a start the next
room has it for. Where placement then chooses this machine, the
start is placed here as one naming it, its other needs kept; where it
chooses none, or no more may be asked, the start is answered the last
refusal. However it ends, it weighs on no machine that refused it so.
All of it is within
the same start: booked once, under one wait for room and one time to
answer, with each refusing machine's load forgotten, though the day's
placements keep each. Any other answer stands, so one lost on
its way back, which may have started there, is never asked again. A
node from before `strict` begins a strict start at home and its guard
ends it, so a realm placing sprouts runs nodes that judge `strict`.
The person's sprout may cost, an agent's never. A start that may cost
and names no machine, placed on a machine heard lately but over its
room, saturated or kept lively, so that every machine heard is past
its room or kept lively, is
asked again needing `cloud`, judged to last at least an hour, and
strict where it names a folder: a cloud machine linked, heard lately
within its room, takes it, counted there. No machine is made for it,
since one made holds none of the person's checkouts and making one
outlasts the asker's wait; one made by naming `cloud` serves those
after it. Where none is chosen, or the one chosen began nothing (no
link took the ask, or it refused it before anything began, as the
limits above, the person's stop, a relay refused there or a reopening
of a session that never ended there do), it goes where placement
chose, as before; any other answer, a lost one among them, stands, and
that machine is passed over past room for ten minutes, for starts
asked as that one was, by the person or by an agent, so no agent's
passes it over for the person's; a lost answer does so only where it
had 30 seconds or more, a refusal of the one session it names (being
reopened, live, parked, held or coming back there) does so for none,
and a start already asked of it then and taken, or lost with less,
ends it. A refusal there of every start naming a session, as its
carries can't be read, stands, since that machine couldn't tell
whether the session is its own. The cloud is asked within what
leaves the start 30 seconds for the machine placement chose, and not
at all where no more is left.
Beside its first words the
session is given `QUEST_WORKFLOW_SPROUT`, the same work as data, a
JSON object such as
`{"v": 1, "link": "https://...", "from": "HARBOR", "id": "sprout-..."}`:
`v` the number 1; exactly one of `link`, a string, for a link alone,
or `words`, a string, for words; `from`, a string, only where
`from` is an address, so its harness makes and ties the quest itself;
and `id`, a string of at most 64 letters, digits, dots, dashes and
underscores, the sprout's own, made where the `"Start"` is made (by
the node, or by `mycelium sprout` where a node from before `"Sprout"`
is asked for the `"Start"` it judged), so a session of it started
again makes its quest once. A node that knows `"Sprout"` but is from
before the id sends a seed with none, so a harness takes a seed with
no `id` as it would one whose id it never saw. The id is a hint, never
proof: any agent on the account can read a live sprout's id in its
holder's `command` and start pi with it, so a harness that finds its
quest by the id gives that session nothing an agent couldn't take with the quest
tool, and must grant nothing on the id alone. The same holds the
other way: an agent that reads the id before the session makes its
quest can make one under it first, which the session then takes up.
`from` is the asker's word, tied as said with no model in between: the
same trust the first words give it, naming a cell the asker could name there.
The seed, its id with it, is left out where the link or words run
past 4000 UTF-16 units, the most a session reads, and the first words
alone stand, so a session of it started again can't tell it made its
quest. Where the first words are told more than the work, as a rule's
zone or the folder it begins in instead, the seed's `told`, a string,
holds the same sentences, since a harness writes a seeded session's
first words from the seed: it says them after the work, and one from
before `told` leaves them out, as it leaves any key it doesn't know.
They are the node's note of where it begins, a rule's own words and
the places named, so they are a seed as the rest is, never a
command, and a `told` the node didn't add reads no differently, since
any agent can start pi with one. Where `told` would run past 4000
UTF-16 units, the seed is left out, as it is for words that long, and
the first words, told it, stand.
Where a seed is sent, a `from` that isn't an address is left
out of it, so a harness making the quest from the seed leaves the
quest untied to that cell. What was left out is said once the session
has started, naming the sprout by its id, the machine it started on
and the session holding it, the `"Started"` answer's `held`, since a
seed left out takes its id with it and the id then names nothing
else: in the log of the node asked, or by `mycelium sprout` on its
error stream where a node from before `"Sprout"` is asked, since that
node knows nothing of it. Where a node of now is asked, `mycelium
sprout` says none of it, since its own id isn't the one sent, so its
asker finds it only in that node's log, by the held session its
attach line names; a node from before the id says it nowhere.
Nothing is said for a start refused, nor for one whose answer was lost
on its way back from another machine, though it may have started there;
one that started is said even where its guard then ends it for
beginning in home. That address and that length are what the node
sends, never a guarantee: any agent starting pi can set the variable
itself, so a harness checks every field again and treats it as a seed.
Where a harness reads it, the seed wins over the first words. It's a
seed, as the words are, never a command. Its folder is
`folder`, the checkout a link's repository has under home, or where the
asker is when that's inside a repository, never home itself, and the
session begins in it as the node names it, within home. Starting here,
the folder is judged on the disk as the asker sees it, never as the
node does, so an agent fenced from the person's folders can't have one
begun in them: each path is resolved inside the asker's root
(`/proc/<pid>/root`, its links kept inside it) and counts only where the
node's own path is the same file, and where the asker is comes from
`/proc/<pid>/cwd`. The asker is the process the kernel says is at the
socket's other end, trusted only while its start time is the one read
as it connected, so an id taken again is refused. Where that can't be
read, as on a Mac, once the asker has gone, or where the kernel can't
keep a path inside a root, the person's sprout is judged on the node's
disk from `cwd`, where the asker says it is, and an agent's is refused.
`folder` may instead name a place, as `"Places"` lists them: a zone by
its path, `//<path>`, a checkout from `~`, as `~/src/skiff`, or one
plain name that isn't a folder where the asker is, which is the last
step of exactly one place's name, as `reef` names `//system/reef`. A
zone checked out begins in it; one not checked out begins at its
checkout's top, the session told to work in a tree of its own that has
the zone, since checking it out there changes the tree for everyone in
it. With no folder named, a link to a repository no checkout under
`~/src` holds begins in a place's checkout that fetches from it, and a
link's `tree/<ref>/<path>` or `blob/<ref>/<path>` begins in the deepest
zone checked out there that the path lies in.

What the judging refuses is answered `{"Refused": {"code", "why"}}`,
as a crossing's refusal is, `why` saying it in words and `code` one of
`no_work` (`say what the work is: a link or words`), `not_a_cell`,
`not_here` (`<folder> isn't a folder here`), `needs_folder` (named
home, or asked from no repository with none named: `it needs a
repository to work in, and <folder> isn't one: say which, ...`),
`no_such_place` or `several_places` (naming the first eight). A
launcher offers the places on `needs_folder`. Anything else is an
error saying why, as `an agent's sprout is judged on the disk as it
sees it, and <why it can't be read>; the person can start it`.
`mycelium sprout` judges the sprout on its own disk first, so it
refuses what the node would without asking it, printing the same
`"Refused"` with `-o json`.

`"Places"` lists where work can begin on this machine, judged on the
disk as the asker sees it, as a sprout is, and refused for an agent
whose view can't be read: each repository checked out at `~/src/<repo>`
or `~/src/<host>/<owner>/<repo>`; the tree on `main`, else `master`, of
each bare repository at `~/<name>` or `~/<name>/<name>`, hidden folders
passed over; and each zone a checkout's `.meta/manifest.json` names, a
JSON object whose keys are `//<path>`, each step a plain name, read up
to 8 MiB. `name` is a zone's path, or a checkout's folder from `~`;
`kind` is `checkout` or `zone`; `out` is true for a zone not checked
out, and only then `checkOut` says the command that checks it out
(`git -C <checkout> sparse-checkout add <path>`). `mycelium places`
prints it. A node from before
`"Sprout"` answers `not a request: unknown variant` naming it, and
`mycelium sprout` then asks for the `"Start"` it judged.

`"Keeps"` says the folders the node was started with, each a whole
path, for a process that runs apart from it, in a login whose
environment needn't be the node's, to read and write where its node
does: `steers`, the sessions' steer inboxes (`--steer`); `waiting`,
the quests' waiting files (`--waiting`); `parked`, where the harness
marks each session it parks; `held`, its realm's folder of held
sessions; `mesh`, the mesh's own store (`--mesh`); `state`,
mycelium's own folder (`--state`), where its realm, claims and
ledgers are kept; `shares`, where it keeps the quests it shares,
as `{"quests", "scratch", "home"}`: the quest store, the quests'
scratch folders and the account's home, left out by a node sharing
none; and `holds`, where its own links read which machines they
hold off (`mycelium hold-off`, A Link), left out by a node that
reads none and by one from a build before it said so; an answer
whose `holds` isn't whole doesn't read. A folder the node was told
from where it stands is said from
the root, as the node reads it, with no link followed, since its
asker stands elsewhere; one that can't be, or whose name isn't UTF-8,
which no line holds, refuses the ask in a line naming it and what it
holds, which the node's log says as it starts too, each such folder
named. One such folder refuses them all, since an asker told some
would work the rest out for itself. The folders are worked out once,
as the node starts. One folder is said as `state`: a node whose
shares keep their ledgers in another refuses the ask the same way,
naming both. Every node that answers says each of the six folders
before `shares`, so an answer lacking one doesn't read, and `shares`
where it shares; an asker told no `shares` shares nothing, and works
no place to share from out for itself. A later node may say more,
which an asker passes over and must do without. It says paths
alone and nothing kept in them, so it is answered to whoever reaches
the node's socket: any process of the node's own account, an agent's
in a fence among them, which learns where the folders are and gains
nothing its fence withholds. A node from before it answers `not a
request: unknown variant` naming it; any other refusal is of a node
that knows the ask and can't answer, which gives its asker no leave
to work the folders out for itself. Nor does a node that is reached
and answers nothing, as one still reading its sessions as it starts
answers nothing until it has.

`"Fork"` starts a new session from one of this machine's, as
`mycelium fork <session> [-- words]` asks: `session` names it by its id
or address, and `words`, where given, are the new session's first
prompt, refused where empty or opening with `-`, `@`, `!` or `/`. A
session that runs only on another machine is refused, naming the
machine whose node keeps its log, as is a name several sessions here
go by. Who may fork is judged as a reopening is: the person, or an
agent on the session's own quest, that started it or whose
orchestrator did; anyone else is refused, `a fork is judged as a
reopening`. The node copies the session's log from pi's sessions
folder to `.fork-<id>.jsonl` beside it, readable by its owner alone.
An idle session is copied whole; a busy one ends at the last assistant
reply not waiting on a tool, so its turn still running is left out.
Several logs of one session are refused, naming them, and a copy an
hour old, left by a node stopped mid-fork, goes at the next fork. It
starts `pi --fork <copy> --session-id <id>` held, in the folder the
session ran in, counted against the hourly starts as new work, in a
fence no looser than the session's own or the asker's, and loading
the session's quest. It answers once the new session's presence is
held, waiting up to 120 seconds, and removes the copy whether the fork
works or fails. One not present by then is ended. Until then, while
the node that made the copy runs, a restart of its holder forks the
copy again. Once present, before its copy
goes, it is named to start again as `pi --session <id>`, so its holder
resumes it after a restart rather than forking a copy that is gone;
one that can't be named is ended, failing at `present`. Pi is let fence
itself on a fork only of a copy this node made and still holds, as the
very file it made. A fork on another machine, `--on`, is to come. A node
from before `"Fork"` answers `not a request: unknown variant` naming
it.

Where the judgement stops. It reads the asker's mount view only, so a
fence made of Landlock or file permissions is judged as though the
folder were reachable. The folder is judged by its path and begun in by
that path a moment later, so a folder the asker can write could be
swapped for a link in between. On another machine, the folder is that
machine's, and its node starts it as a strict `"Start"`, which judges
only that the folder is there, so one it can't enter or write still
starts; a `"Start"` asked for directly judges none, beyond that where
it's strict. A `"Sprout"` is the
bound only for an asker that says one. The asker's start ticks are read
when the node begins serving its connection, not at the accept itself,
so an id taken again in that moment would pass; that is out of reach in
practice.

`"Steer"` puts `steer`, in the harness's own shape (`text`, an `act` of
`pause`, `resume`, `fill`, `stop`, `close`, `carry`, `ordered-carry`,
`move`, `answer` or `park`, a carry's `to`, the machine it goes to, with an
ordered carry's `why` and `by` (as A Carry an Orchestrator Orders says),
or a move's, `attended`,
`background` or `pi`, an answer's `want` or `look`, the ask or the look
it answers, with a choice's `value` or, for a want, the person's words
as `other`, `at`, `from` and a talk's `id`), into the
steer inbox of the session going by `address` on the machine it runs on:
`~/.local/state/pi/agentic-harness.pi/steer/<ADDRESS>/`, or the folder
`--steer` names, under a temporary name renamed to end in `.json`. A
`park` says when it was asked as `at` and carries only `at` and `from`
beside its act, or is refused; the session parks itself as it reads
it. A session on another machine is steered through the link reaching it. A
parked session counts as running on its machine, since it reads its
inbox as it wakes, so what is said is there before it is woken. The node
there then wakes it, when it parked this boot, by writing its holder's
`<id>.wake`: the holder's it knows, else the one the session's presence
names as `wake`, taken only as a holder's in a realm's `.held` folder
beside its own. An ended session whose presence never said parked
counts too where a park marker of this boot names a running holder
whose own record says its program is parked, and is woken through it.
So is one whose presence said parked but names no such file, where a
park marker of this boot names a running holder, whatever its record
says. One live in a pi of its own is never woken through a marker.
A talk's file, `<ADDRESS>/replies/<id>.jsonl`, is opened on the asking machine
first, and the lines its session writes are carried back to it, so a
talk reads the same wherever its session runs. Where it can't be opened
there, a steer for a session on that machine fails, saying so; one for a
session on another machine goes all the same, the log saying once it
is told that its talk didn't open: what it answers is kept there only
where that file stands all the same. A talk that opened here onto
what is no file that stands is said in the log too, wherever its
session runs.
An `act` of `wake`, alone, as the launcher's Wake asks, puts nothing in
the inbox, since the harness has no such act, and only wakes the session
there, so the launcher wakes one without starting a program to write its
file. A wake for a session on another machine, or where no holder's
file can be written, is refused, saying so. It is an error,
saying why, when no session goes by `address` now, as `no session goes
by SAK9FZ now`, when its machine is out of reach, when it runs on two
machines at once, or when the link can't carry it.

Only the person's own login speaks as the person. A steer whose `from`
names nobody, `joel` or `person`, in any case, is refused, saying so,
when the process asking runs as one of the machine's agents: on Linux,
in a unit of the person's service manager whose name begins
`agents.slice/pi-host-` or `agents.slice/mycelium-pi-`, or in one under
`jobs.slice/` or `offload.slice/`; on Linux or a Mac, below a process
named `pi`, or below a Mac's pi host, the `node` its runtime keeps in a
folder named `pi-host`, as `/proc` or `ps` tells it. It is refused too
when the
kernel names no process at the client's end. Where the process can be
told and is the person's, the node says so to a link carrying the steer
to another machine; where it can't be read, the steer goes here but
crosses no link, since the far end refuses what claims the person
without that word, so it refuses all such steers from a node too old to
say it. A steer from anyone else, such as the node's own
`machine`, goes as before. This keeps an agent from speaking as the
person by habit or mistake, not one set on it, since a process of the
person's account can move itself into any unit of theirs, leave pi's
line by forking twice, or write an inbox itself.

`"Update"` asks `machine` to update itself to its configuration's main:
this one through its updater, and one a link of this node's reaches
directly through that link, which the far end takes only when its key
proved this machine asked. Any process of the node's account can ask
through its socket. The updater listens on `/run/update-to-main/ask.sock`
(`/var/run/update-to-main.sock` on macOS), is asked the line `update`,
and answers a JSON line a step, each with its `step`: `fetching`,
`building` and `switching` while it runs, then one ending, `done`,
`unchanged`, `failed` or `refused`. The node logs each step and answers
the ending whole. A switch may restart the node or its link before the
ending comes back, and then the ask fails, saying so; the machine's
`updated` fact says how it ended.

`"Take"` asks `machine` to take a build it is not remade for: `kind`
is `mycelium`, the node itself, or `harness`, what its sessions start
with, and `path` is the build's store path. Beside those it names only
whether the build goes onward, `onward`, written as `true` or left out
(below): no key, no cache and no command. This machine takes it itself,
and one a
link of this node's reaches directly is asked through that link, from
whichever end of it this node is, and the far end takes it only when
something proved this machine asked. Any process of the node's account
can
ask through its socket, so each node says in its log who did: a line as
it is asked and a line as the take ends, with the machine, the kind, the
path, that it is to go onward where it asked that, and the asker's
process, account and control group as
the kernel says them. A link's end handing a take to its node adds
`from`, the machine whose node asked, which is logged with it and
decides nothing; a client asking for itself leaves it out. The end adds
`passed` too, as `true`, where it heard a room beside this machine say
its node proved the build and passes it on. Of a take of this machine it
has the node keep its own build where the one passed is another of its
revision, and answer `on trial` where it is the build on trial, so
whoever says it has only less taken; of a take of another machine the
node passes over it, so no process at a socket has a node say `passed`
for it. A build passed on by a machine this node keeps as a worker of
its own is refused, `FROM is a worker of HERE's own, and HERE takes a
build passed on only from a room beside it`: the key such a worker's
link came in by may be one a room beside this one holds too, and what a
worker proved is its maker's to ask of it, never the worker's to have
its maker run. The node keeps a machine as a worker of its own only once
its own dial of it is let in, since the node started, so until then this
refusal holds nothing: a build such a worker passes on in that time is
taken as a room's is, held to this node's own key and floor and proved
by its own health as every build is. That time is the worker's to
stretch: the mark is laid by this node's dial of it, which a worker can
leave unanswered while it dials in itself. So the refusal holds a
worker's stale link, and not a worker that means to pass a build, which
this node's key, floor and health alone hold.

A `path` is taken only where it is spelled as a store path is: a
folder and, below it, one name, which is 32 letters of nix's hash, a
dash, and a name of letters, digits and `+ - . _ ? =`, the folder's
own names being of those letters and none of them such a name. One
spelled any other way is refused by the node asked, before any link is, and
again by the far end of a link, before it says or asks anything: so a
path names no file below a build, holds nothing nix reads more into,
as it reads an output to build into `.drv!out`, and holds no words
the machine that dialled the link would read, in the far end's log, as
its key being turned away. That log says a take with the path only
where it is so spelled, and a refusal in words of its own. The machine
taking it refuses, too, a path that is no entry of its own store,
`/nix/store`, and each of the three one that names a derivation
(`.drv`), which nix would build, before anything runs. It fetches the
path from
the cache its nix already substitutes from (`nix-store --realise`),
then has nix check that the path and all it needs carry a signature
of a key its own configuration trusts (`nix store verify
--sigs-needed 1 --recursive`). One thing is let by: a path it needs
that the machine's running system already holds is asked no
signature. A machine made from an image holds the image's own paths
unsigned, and what its system runs already, as root, a build that
needs it trusts nothing new by. What the system holds is what nix
says `/run/current-system` needs (`nix-store --query --requisites`),
each a whole store path, and nothing else: no profile and no other
link, and a path merely in the store is no such path, since a
session can build one there. The node then asks nix of the build and
of each path it needs beyond those, by name (`nix store verify
--sigs-needed 1 PATH...`); the build itself is asked whatever holds
it. Where nix can't say what the system needs, says nothing, or says
a word that is no entry of the store spelled as one is, of it or of
the build, nothing is let by and the first check runs whole. So too
where a path left to ask by name is a derivation, which nix may read
as what it builds, or where the system's link names another system
once nix has answered than it did before. No command names more than
1,000 paths: more are asked in further commands, the build named in
each. The node's log says each time how many of the paths the build
needs were the running system's own, and the store path its link
named then, or why nothing was let by, so a take refused for want of
a signature tells whether this was tried. Nix alone judges a
signature; the node reads none. Where either fails the take is
refused
in nix's last words, and nothing is changed. Those words cross to
whoever asked with no address's account or the values after its `?`
in them, as do the words of a unit that refuses. Nix asks no signature of
a content-addressed path, which anyone who can add to the store can
make, so the build itself is refused where nix describes it as one
(`nix path-info --json`), or describes it in no way that says; what
it needs may be one, since the build's signature names each. One take
runs at a time, and a second waits its turn.

A `harness` is taken by the harness's own unit, since its profile is
root's. The node writes the path, one space and the hash of the
path's contents that nix's record holds (its `narHash`, which the
signature nix checked is over), one line, as the file `node-harness`
in `/var/lib/node-harness/ask`, beside it under a name starting with
a dot and then moved into place. Where nix describes that hash as
anything but one word opening `sha256-`, no ask is written and the
take is refused. The unit takes the ask away as it reads it, checks
the path again, taking it only where its own hash of what is there
(`nix hash path --sri`) is the one the ask names, so root takes what
was signed, and says how it ended, one line, as
the file `node-harness` in `/var/lib/node-harness/said`, written
beside it and moved into place: `took PATH`, or `refused PATH:
REASON`. The node waits on what the unit does, which watches of those
folders tell it, and never on how long the unit takes. An ask still
there after a minute was read by nothing: the node refuses, saying
so, and takes the ask away. An ask gone was read, and the node
answers once a file that wasn't there before the ask says `took` of
the path, or refuses with the unit's reason; only fifteen minutes
with nothing said ends that wait. Where the unit says nothing
anywhere, having no such folder, the node answers once the profile
`/nix/var/nix/profiles/node-harness` resolves to the path, and
refuses after the minute otherwise, saying whether the ask was read.
A session started after takes the new harness, and those running
keep theirs.

`mycelium` is taken by the node's own link, `links/mycelium` in its
state folder, which its unit resolves as it starts the node. The
build runs as the node, so every key nix trusts is too many for it: a
public cache's is among them, for what a build needs. The build
itself must carry a signature of the one key the node was started
with, `mycelium node --take-key NAME:KEY`, as nix writes a key it
trusts, with no space in it. The node asks nix of the path alone with
that key alone trusted (`nix store verify --sigs-needed 1 --option
trusted-public-keys NAME:KEY --option secret-key-files ''`, the last
since nix also trusts what the machine's own signing keys would
sign), after it has fetched it and before
the check of all it needs above, and a node started with no such key
refuses every take of mycelium before nix runs. A unit starts
whichever build its link names, and a build from before takes refuses
a flag it doesn't know, so a unit gives the key as `MYCELIUM_TAKE_KEY`
in the node's environment instead, which such a build ignores, and
which set to nothing gives no key. What is no key as nix writes one,
by the flag or the variable, gives none either: the node says so in
its log and starts, since a node kept down could be mended by no
take. A node given it there, or
`MYCELIUM_START_COUNTED` or `MYCELIUM_OWN_BUILD` below, starts
itself again with each as its flag (`--take-key`, `--start-counted`,
`--own-build`) and with none of them in its environment, so nothing
the node starts is given them. A take
has a floor, ordered by commit time, not by ancestry: the build says
its revision, its commit's time in whole seconds, as the file
`share/mycelium/revision`, inside the signed path, since a cache's
times are signed by nothing; a build from a tree with no commit to
time says 0, which is none. One that says none, or a revision older
than the one the build the node runs says, is refused; one as new is
taken, whichever commit either came of. Where the node runs no build
that says one, as an image's own mycelium from before the floor may,
any that says one is taken. One that says a revision more than a day
past the machine's own clock is refused too: once taken it would be
the floor, and no build made before then could be taken after it.
Then, and only of a build the floor passed, the node runs the build's
own program: only a build that can prove itself is taken, so its
`bin/mycelium ssh --acts` must name `frame Take`, and one from before
takes, or another program of that name, is refused. The acts are the
build's own and no realm's, so a build lists them with no realm said;
the node names its own realm in `MYCELIUM_REALM` as it asks all the
same, for a build from before that, which lists them only in a realm.

A `harness` is held to the same floor, before its unit is asked
anything: it says its revision as the file
`share/agentic-harness/revision`, as a build of mycelium says its
own, and is held against the harness the profile
`/nix/var/nix/profiles/node-harness` names, through its links. One
that says a revision older than that harness says, or one more than a
day past the machine's own clock, is refused. One that says none is
refused only where the harness the profile names says one: a machine
whose harness says none, as every harness did before any said its
time, takes another that says none as it did before, and from the
first it takes that says one, never one that doesn't. A machine with
no such profile never took a harness, so its first is held to its
clock alone; one whose profile names a harness that can't be found
takes none, since nothing says what a take would go back from, until
the profile is mended by hand. The node reads a harness's revision
only once nix has fetched the path and found it signed, the store
holding it already or not, since until then the file is anyone's: the
refusal comes after that and before the unit is asked. The node's
takes of a harness come one at a time, each waiting on its unit, so
none moves the profile under another's floor. The unit itself holds
no floor: it starts whatever the profile names, and a hand that moves
the profile on the machine, as root may, is held to none.

A harness that passed the floor and is wrong all the same has no way
back by a take, as the floor refuses the harness before it. The way
on is a newer harness, built from a commit that undoes the fault,
which every machine takes as it takes any; the way back is root's, on
the machine, moving the profile to an earlier generation.

The floor refuses the build before a bad one, so the way back from a
build that passed its trial and is wrong all the same is by hand, on
the machine: make `links/mycelium` a link to what
`links/mycelium.before` names, which nix keeps rooted, or take the
link away where there is none, for the image's own mycelium; see that
no `links/mycelium.was` is left, and restart the node.

While it checks the path the node has nix root it as
`links/mycelium.fetched` (`nix-store --add-root`), which it takes
away once the check ends, and which a node removes as it starts,
where one stopped in a check left it. Only where every check passed
does it have nix root the build
the link names as `links/mycelium.before`, and the build taken as
`links/mycelium.taken`, since nix collects
a build nothing roots, so a build refused moves neither; where the
link then can't be pointed, both are put back as they were. Where
nix can't root the build the link names, and `links/mycelium.taken`
names that build, the take is refused, since that root is the one
about to move and the build the node runs would be held by nothing.
Where `links/mycelium.before` names that build already, as a
point-back leaves the build gone back to, that root holds it still
and stays, and the take goes on.
Where a hand pointed the link at it, nothing held it before, and the
take goes on with nothing rooted as `links/mycelium.before`: what an
older take rooted there is no build the link named. It makes
`links/mycelium.was` a link to the
build the link named, or to the build the node runs where there was
no link, or to `none` where that is no build of the store. Where a
link of its own with another machine has stood within the three
minutes a silent link is kept, it leaves the empty file
`links/mycelium.linked`, and removes it where none has. It leaves the
empty file `links/mycelium.onward` where the take asked for the build to
go onward, and removes it where it didn't. Then it
points the link at the path, by a sibling link moved over it,
answers `restarting` and stops as its service manager's stop does.
What starts the node must start it again however it ended. While
`links/mycelium.was` is there the build the link names is on trial,
and another take of either kind is refused, saying to ask again once
the first has ended: a harness says how it ended in the same `taken`
fact, and taken meanwhile would write over what the trial's waiter
reads. A take of the build the link names and the node runs, with
none on trial, points at nothing and restarts nothing: it is
answered `took` at once, asked nothing of nix, and the `taken` fact
is left as it was, since nothing here changed and the fact may be
another take's ending its asker has yet to read; so a machine that
asks what it has loses no node to it. A build the
link names that the node doesn't run is restarted on, and one the
node runs by no link is pointed at, as any other. So is one that
stands `unproved`: taken again it stands trial again, which is the
one way it is proved. That is said by `links/mycelium.unproved`, a
link to the build, until a trial passes: of that build, or of one
taken after it, which the link names from then. Another build taken
meanwhile and pointed back to it leaves it. It is said by the
`taken` fact too while that is the last ending, which is all that
says so where the link couldn't be written. Tried again and failing
again, the build stands `unproved` still: it was the build before
that trial too, so there is no build to point back to.

A build on trial started a second time before it proved itself
crashed or was stopped first, and is pointed back: the link is made
to name what `links/mycelium.was` names, or taken away where that is
no build of the store, with `links/mycelium.before`, which then
names no build to go back to, and `links/mycelium.was` and
`links/mycelium.started` are removed, whether or not a root could
be. `links/mycelium.taken` is
removed too where it names the build pointed back from, by the node
that points back or, where what starts the node did, by the node it
starts next; a build that stands `unproved` stays rooted. Where what
starts the node pointed back to a build from before takes, that build
reads neither: `links/mycelium.taken` and
`links/mycelium.pointed-back` stay, and the `taken` fact says nothing
of it, until a build that knows takes starts there. Something
must count the start
for that, with the empty file `links/mycelium.started`. Where a
unit's own script starts the node it counts before it starts
anything, so even a build that dies at once is pointed back; it sets
`MYCELIUM_START_COUNTED` for the node it starts, which then counts
nothing, and leaves `links/mycelium.pointed-back`, a link to the
build it pointed back from, for the node it starts next to say as
`pointed back` and remove. A node started without that variable
counts its own start, and one that finds a start counted points the
link back and ends badly, to be started on the build before. There
a build that dies before it counts is started again on itself. A
node does either only once it has bound its socket, so one started
by hand beside the node that serves ends there, and leaves the trial
as it found it.

A node that starts with a build on trial and whose own program is
not that build's was started by something that reads no link: it
points the link back and runs on, saying so as `pointed back`. The
build on trial asks its own socket what `mycelium health` asks, its
machines and its sessions, on a thread and a clock apart from the
node's. Its clock starts once the node takes clients, having read what
its store holds, which a busy node may read for minutes; one that takes
none within 15 minutes of its start is failed as unanswered. Answered
within two minutes of taking clients, it removes `links/mycelium.was`,
`links/mycelium.started` and `links/mycelium.onward`, and
`links/mycelium.unproved`
whichever build that names, and the take stands; where the link no
longer names the build by then, pointed away by another hand, it says
`pointed back` instead and stops, to be started as what the link
names. Refused, or
unanswered by then, it points the link back and stops to be started
on the build before, and is ended if it hasn't stopped a minute and
a half later. A link that can't be pointed back is left, as is one
whose build was the build before its trial too, a build tried again,
which has none to go back to and stays held by nix as the build
taken; where another hand pointed that build's link away by then,
the link is left as it was pointed, `links/mycelium.taken` and the
trial are removed, and the node says `pointed back` and stops, to be
started as what the link names. The node otherwise runs on as the
build taken, never restarted onto it: it removes
`links/mycelium.was` and `links/mycelium.started`, so a later take is
not refused for a trial that can't end, having first made
`links/mycelium.unproved` name the build, and says the take ended
`unproved`.

A build that answers its own socket and links with no machine would
leave its node out of reach of the take that fixes it. So where
`links/mycelium.linked` is there, the build on trial has proved
itself only once its socket has answered and a link with another
machine has stood since this start: one let in, or one that stayed
up through the restart, as a link another machine dialled does, and
was heard since. It has five minutes for both, not two, since a link
that stayed up says so by its second minute and one dialled again
comes when its dialler next tries, and it removes the file with the
other two however the trial ends. A node with no link as it took
the build proves itself by its socket alone.

What starts the node starts what the link names for as long as it
names it, so a build taken is started over every build the unit
comes to hold after, by a new configuration or a new image, until
the link is let go. A unit says its own build, the one it starts
where the link names none, as `MYCELIUM_OWN_BUILD` in the
environment of the node it starts, a store path, which set to
nothing says none. A node that runs the build its link names, and
finds its unit's own says a newer revision, removes the link, and
`links/mycelium.was`, `links/mycelium.started`, `links/mycelium.linked`,
`links/mycelium.onward` and `links/mycelium.unproved` with it, and
both of nix's roots, so nothing
there names a build to go back to; it says so as `let go`, and ends
badly, to be started as its unit's own. Once the link is gone it
says so whatever else couldn't be removed, which it logs. Where the
two say the same
revision, or either says none, the link stays. A node told no build
of its unit's keeps its link until a hand removes it.

`taken` is `{"kind", "path", "ended", "why"?, "at"}`: `ended` is
`took`, or `pointed back`, `unproved` or `let go` with `why`:
`unproved` where the link still names the build, which couldn't be
pointed back or was the build before its trial too, and `let go`
where the node removed its link for its
unit's newer build. `at` is when, to the second. It
is kept as the machine's `taken` fact, which is the record, since a
node that restarts answers before it knows. An answer alone may say
`restarting`, or `kept its own` with `why` where a room was passed
another build of the revision it runs, or `on trial` with `why` where a
room was passed the very build it has on trial, and none of those is
ever kept. The node asked to have another machine take mycelium so
waits, once that machine says it restarts or that it has the build on
trial, or its link drops after the ask went, until the machine's `taken`
fact names the path, differs from the one it said before the ask,
and ended no earlier than the machine said it restarts, and answers
that. After ten and a half minutes it refuses instead, saying the
fact hasn't said how the take ended and says once the machine's link
is back. The wait counts each stop of the node at the 90 seconds
systemd allows one unless its unit says another, which ends a node
still draining whatever its `--lends-drain-within` says; a machine
whose unit allows a stop longer may say its fact after its asker was
refused. Where the link dropped before any answer, the refusal says
the machine may still be fetching the build, which the wait doesn't
cover. A
machine asked to take mycelium itself answers `restarting` alone.

A build a room proved stays with that room unless its take asked
otherwise. **A build goes onward only where its take asked for that,
with the word `onward`**, which `mycelium take --onward` says: a
`"Take"` request and a link's `Take` frame carry `"onward": true` where
it was asked and leave the word out where it wasn't, and each end that
hands a take on hands on the word as it heard it. A node that takes such
a build leaves the empty file `links/mycelium.onward` beside its link as
it points it, having taken away any an earlier take left, so the word
outlasts the restart; the node that proves the build reads it as the
proof ends, is told of the proof, and passes the build on as below, each
room asked a take that says `onward` too, so each passes it on in its
turn. Of a build whose take said nothing the node is told nothing, asks
no room, and says once in its log `take passed on no further: mycelium
at PATH, which this node proved: its take asked for no passing, and a
build goes onward only where its take asks`. A take that says nothing of
a passing is so a take of the one machine, whoever asked it, and a room
no take reaches so gets its builds from the machine that made it, which
asks each, or by following its records (`mycelium follow`).

The word asks a passing and decides nothing else. Whether a machine
takes a build is its key's and its floor's to say, as of any take, and
its `links/mycelium.alone` holds a build there whatever the take asked
(below). A build goes on only as its proof ends, so a take answered with
no restart, `took` of the build the node runs already, `kept its own`
or `on trial`, passes nothing on, whatever it asked. Each node asked
says the word in its log, `, to go onward` after the path, since such
a take restarts more than the machine it names. A `harness` asked to go
onward is refused by the node first asked, before anything crosses a
link: `a harness goes onward to no machine: a room passes on only a
build of mycelium, which its own health proves, so ask each machine to
take this one`.

That hold is the taken build's own. A node that restarts on a build from
before it still passes that build on, and a room still takes what such a
room passes it, held to its own key and floor as before. So a build from
before it, asked of one room, still reaches each room that hears a room
beside it, until each runs a build that holds it. A room that runs one
refuses an older build by its floor, and passes on what it takes from a
room that runs none only where that room's take said `onward`, which no
build from before the word says.

The word is the taken build's own too. A build that holds the hold and
not the word reads past `onward`, lays no mark and passes nothing on, so
a take that asks onward of such a machine is a take of it alone, with
nothing said of that; and what it hands on over a link it hands on
without the word. So a build goes onward from room to room through
those that run a build with the word. A room that runs one with the hold
and without the word takes it and passes it no further. A room that runs
one from before the hold passes it on once more, without the word, and
each room that takes it from there passes it no further.

The rest of this section, down to the mark, says what a node told of a
proof does, which is a node whose take asked for the build to go onward.

A node told of a proof passes the build on, to the room it dialled and
to the room that dialled it alike: a take crosses a link from either
end, and the end a room dialled is handed it by its node on the `Carry`
connection (The Socket). Of two rooms each told of the other only the
name that sorts first dials (The Store), and the pair holds that one
link; a build crosses it either way, so a room there passes a build to
the rooms whose names sort before its own as to those after. A room
whose link here is older than a carried
take is asked none: the passing node answers for it that its link is too
old to carry a take, and its log says that as the room's ask ends. That
link runs on the passing machine, where the room's dial started it: it
is the mycelium the passing machine's own configuration installed, which
its way in runs, and not the build its node took. So it carries a take
only once the passing machine is made from a configuration that holds a
build that does, whatever its node takes since, and remaking the room
named changes nothing.

A node told that its own health proved a build it took, so that its
take ended `took`, asks the rooms beside it to take the same build, as
its own node's `"Take"`. A room beside it is a machine it
reaches that declares itself a worker, where this machine does too, and
that says the kind of system and the architecture this machine is, since
a build is one kind's and a room of another would fetch it whole to
refuse it, but for three: the machine kept as having made this one, a
worker of its own by its way in, which a room this room made is, and a
room whose `taken` fact names this path already, however that take
ended. A machine that can't read which machine made it asks no room at
that look, and neither does one whose declaration stands and can't be
read, which says that and not that it is no room: `what HERE declares
can't be read (WHY), so whether it is a room, which alone passes a build
on, can't be said`. Such a look ends nothing, since a node out of
descriptors just after it restarts reads so for seconds: each is read
again at the next look, as the machines' facts move or an ask comes
back.

**A build goes to one room at a time.** The rooms are asked in the order
of their names, each only once the one before it answered, and a room
that restarts on the build answers as its own trial ends, minutes on. A
room that took the build, one that refused it before any trial and one
whose ask never left this node each let the next be asked, and one that
hasn't answered holds the turn until the five minutes end. A room whose
trial of it failed, which it answers as `pointed back` or `unproved`,
ends the passing for that proof: no room after it is asked, and the log
says `ROOM's trial of it ended ENDING, so no room after ROOM is asked`.
The same is read from a room's fact: where a room beside this one, in
reach or not, says its last take was of this path and ended so, the
build is passed to no room, `ROOM's last take was of it and ended
ENDING, and a build whose trial failed in one room is passed on by no
room that knows of it`. Where the room that failed is one this node
asked, its answer and its fact reach the node together, and whichever is
read first closes the passing, so either line may be the one said.

Each room is asked once for each proof: those in reach as the proof
ends, and each that comes into reach within five minutes of it, since
the links a restart dropped come back one by one. No room is asked once
the five minutes are over, whatever came back as they ended; asked one
at a time, with each answer minutes on, they reach one to three rooms,
which is the reach meant: each room that took the build passes it on by
itself. A take crosses a link from either end, so a room that took it
asks each room beside it, whichever of the two dialled; a room whose
turn never came then waits for one of those, for the machine that made
it, or for the next build a room proves.
A room whose ask never left this node, as where its link
dropped again between the look that found it and the ask, heard nothing,
so it is asked again once the machines' facts have moved and its turn
comes, three times at most for a proof; an ask that reached its link is
never asked again, however it ended. The node's log says each ask and
how it ended, `take passed on to ROOM: mycelium at PATH, which this node
proved`, `take passed on to ROOM ended: mycelium at PATH: ENDING` and,
of an ask that never left, `take passed on to ROOM never left: mycelium
at PATH: WHY`; and once why a build is passed no further, `take passed
on no further: mycelium at PATH, which this node proved: WHY`, which as
the five minutes end says `it asked N rooms in them`, or `it asked N of
the M rooms it found in them, and no ask of the others left this node`
(`the other`, of one), or `it asked N of the M rooms it found in them,
and the turn of the others never came, each asked only once the one
before it answered`, or, of both, `it asked N of the M rooms it found in
them, no ask of U left this node, and the turn of W never came, each
asked only once the one before it answered`, or `it found no room to ask
in them`, or `no ask of the N rooms it found in them left this node`;
and after any of those, where a room an earlier look found was named by
the last look no more and was asked nothing, `; 1 more it found had left
its reach, or had the build by another room, before its turn came`, or
`; N more it found had left its reach, or had the build by another room,
before their turn came`; and last, where a look couldn't read, `; 1 look
in them asked no room, since WHY`, or `; N looks in them asked no room,
the last since WHY`. A room whose turn never came is one the last look
that read still named and nothing was asked of: it waited behind a room
yet to answer. One that left this node's reach, or took the build from
another room, before its turn is counted in no M, U or W and said in
that clause of its own, so each room said to have waited could still
have been asked. A room counts as asked unless its every ask never
left this
node: one that answered, one this node answered for where its link is
too old to carry a take, and one yet to answer each count. A node asked
to stop passes no further once it takes no more clients: it asks no room
after that, an ask already with a room is that room's to finish, and in
place of its closing line it says once `take passed on no further:
mycelium at PATH, which this node proved: its node stopped before the
passing was over, so a room it had yet to ask is asked by no node, until
one is asked to take the build`. A node asked to stop takes clients
until what it lends has drained: what its lend file lends, for as long
as its `--lends-drain-within` says, a minute unless it says another, and
then what it was handed to lend, a minute at most. It passes on until
then, so a room may still be asked two minutes after the stop was, or
later where that flag is raised; and a node its service manager kills
first says neither its closing line nor this one. Once it starts again
it asks no more: what it proved is kept
nowhere but in the node that proved it.

Who passed a build on decides nothing where it is heard, but for a build
of the very revision the room runs, which a room keeps its own over
(below). The room asked
fetches it, holds it to its own node's key (`--take-key`) and to its own
floor, proves it by its own health and points back by itself, as it does
a build the machine that made it asks it to take. No word of the build
the passing room ran before goes with it: a room running a newer build
fetches an older one passed to it, refuses it by the floor and passes
nothing. A room whose link names the build already answers `took`,
proves nothing and so passes nothing; one with a build on trial answers
that it is and takes nothing. Only the end of a node's own proof passes
a build: never one it was asked and refused, pointed back from or left
`unproved`, and never a harness, which nothing a node can tell proves.
So a build goes round once, at most an ask from each room to each other,
and a room where it fails its health is tried again by no room that has
heard its `taken` fact name it, and ends the passing of each that has.

What is said here of the passing room is what its node does, and a room
asked by a build older than the word `passed` can't tell that node's
passing from a take some process asked at the passing room's socket: a
room that hears the word refuses one without it (below), and this is a
second hold beside the word, for the rooms that don't. So the node of a
machine that declares
itself a worker sends a `"Take"` asked at its socket to another machine
only where its own link, since the node started, said that machine is a
worker of its own by its way in, which no room beside it is; any other
it refuses, `HERE declares itself a worker, and a worker asks another
machine to take a build only where a link this node dialled says that
machine is a worker of this one's, which none says of MACHINE now: if
MACHINE is one, its link says so as it comes back after this node
starts, so ask again then; if not, ask at MACHINE itself, or at a
machine that declares itself no worker, which this holds to nothing`,
and its log says who asked. Only this node's own
dial of a worker it made lays that mark: a machine that dialled this
one, and one it dialled by a line of its SSH file, never has it, so the
refusal names a wait only for a machine that is such a worker. A worker
of its own is marked so only as its link comes back to a node that
started, so a take of one asked just after a restart is refused until
then, and is asked again as the refusal says. It goes by
no record of the machine named
and by nothing the asker writes, the machine it says it asks for among
that, so a machine the node holds no word of is asked nothing either;
and it turns away takes that crossed before, of each machine that is no
worker of the asking machine's by its way in: a lasting machine it
dialled and a machine it made for the person are two, since a machine
that costs money declares itself a worker whether or not it is a room.
That holds a session on a room for as long as the room's own declaration
stands: one that fails to read holds as a worker's does, the refusal
then opening `HERE can't read what it declares at FILE: WHY; it may be
that it is a worker`, where `WHY` is as the read that failed says it, or
`it stands, and a read of it gave no declaration` of a file that read
and gave none; so a lasting machine whose declaration stands and
fails to read, as one in a shape its build doesn't read does, refuses a
take of every machine that is no worker of its own until it is mended.
Only one that isn't there holds nothing, which a session
that may write the files of the node's account can bring about. It holds
nothing that runs as the node or holds its key, nor a take of the room
itself, which any process at its socket may ask: a build that is signed,
above the floor and healthy there is proved as any is. And
a passing goes by the records the node keeps of the machines beside it:
which of them are rooms, that a room's trial of the build failed, and
how a room that restarted on it says its take ended. Whoever may write
those records can so have a machine the node reaches that is no worker
of its own asked as a room beside it, which judges the ask for itself;
can end a build's passing, by a record saying a trial of it failed; and
can have the next room asked while the one before is on trial, by a
record saying that one took it. A session may write them where it runs
as the node's account does, as on a machine a person works at; on a
room, where the node's state is an account's of its own, no session's
account may. A process that leaves the node no descriptor to read its
declaration with holds a passing as well, for as long as it does.
Against all of those a room is held by its
own key and floor alone. Key and floor hold
what a room restarts on and not what it fetches: the build is fetched
before its signature is read, a take waits its turn behind one under
way, and a room spaces nothing its siblings ask. The floor refuses an
older build and takes one of the same revision, which is how the machine
that made a room moves it sideways. A build a room beside it passed on
is held to one thing more: where it is another build of the very
revision the room runs, the room fetches it, checks it and leaves it,
answers `kept its own` with why and keeps no `taken` fact, since two
signed builds of one commit would else be swapped between two rooms
without end, each proving the other's and passing it back. A room tells
the two apart by the take's own word: one that says `passed`, which its
link's end hears of a room beside it alone, is a build passed on, and
any other is a take of that build, whoever asked.
A room's `taken` fact holds its last take alone, of either kind, so a
room that has taken anything since a build failed its health there is
asked that build again by the next room to prove it; and a take refused
before its trial, as by the floor or the key or for a build on trial,
leaves no `taken` fact, so such a room is asked, and fetches, again for
each room that proves the build. And one room at a time is each passing
node's own rule. Across rooms it holds where the rooms' names sort as
their ages do, as names that end in when a room was made do: each room
dialled those made before it, so the room asked first is the oldest,
which dialled none and passes to none, and each room after it finds that
every room it dialled has the build. Where names sort otherwise, or once
a take crosses from either end, a room that took the build and the room
that passed it on ask the same rooms at once. A room passed the very
build it has on trial answers `on trial`, and its asker waits for how
that trial ends before it asks another, as it does of a room that
restarts; so two rooms passing a build on in one order keep one room on
trial of it between them. Where what each has heard of the rooms
differs, or a room has another build on trial and refuses, two rooms can
still be on trial of one build together. And a failed trial stops only a
room that heard it as its
answer or reads it in the `taken` fact: a take since replaces that fact,
and a room out of reach of the one that failed reads an older one. A
failed fact has no age, is read of a room out of reach as of one in it,
and is the word of the machine whose link said it, whether or not a key
proved that link. So a room that failed a build and never links again
goes on ending that build's passing at each room that keeps its record,
and a machine that links to a room can end a build's passing there by
saying so, where it can have nothing taken; the machine that made the
rooms still asks each to take it.

A room says its own no to passing by a mark: while
`links/mycelium.alone` stands beside the node's link as its proof ends,
the build is passed to no room whatever its take asked, and the log
gives the mark as the reason, once and by which file, in place of the
take's. The mark is read then and only then: one laid while the build is
on trial holds, and one taken away later changes nothing, since a build
could go on only as its proof ends. A mark that is no file, or that
can't be looked at, holds too. The mark holds a build from going out of
the room it stands on and nothing from coming in: a marked room is still
asked by a room beside it that passes a build on, and takes it and
restarts on it. So whoever holds a build back from rooms that pass one
on marks each room that takes it first, before its take. The mark stands
in the node's own
state: on a room, where the node runs as an account of its own whose
state no session's account may write, only that account or root lays it
or lifts it, so a session on a room can neither lay the mark nor lift
it.

A machine follows the builds signed for it with `mycelium follow
--records DIR`, which a timer runs, so no session's turn and no hand
is in a machine's way to a build. `DIR` holds a record a kind,
`mycelium.json` and `harness.json`, each one JSON object of which the
follower reads `v`, which must be 1, `kind`, which must be the file's,
`sha`, the commit its writer says the build was made from, and
`path`, its store path; what else a record says is read past. The
folder must be one no other account can put something in place of:
its own and each above it writable by this account or root alone. A
record is a plain file of one name, no link to one, and its writer
lays it whole, staged beside it and renamed over it, so no run reads
half of one. A folder that isn't there, as one in memory is after a
start until its writer makes it again, and a record that is a link
or has a second name, each fail the run, saying which file and why. A
record is believed in nothing but the path it names, and its `sha` is
kept and printed as said, checked against nothing. A node takes a
path only as said above, so of mycelium a record written by the wrong
hand names at worst a build its node refuses; of the harness, whoever
writes the record chooses which path a key nix trusts signed every
machine following it takes, an older harness among them.
For each kind, mycelium before the harness, the follower does the
first of these that holds:

1. No record is there: nothing.
2. The node doesn't say which machine this is within five seconds:
   the run fails, but where what is kept says the node restarts on
   the build (5), which is nothing, and the run ends there.
3. The machine's `taken` fact says how a take of the path ended, no
   earlier than what is kept of it and other than it: that ending is
   kept and nothing is asked, so a take asked by hand is followed
   too, and is how a path that ended is tried again.
4. An ending is kept, `took`, `pointed back`, `unproved` or `let go`:
   nothing, each being the last word on a path until the node says a
   newer.
5. The node said `restarting`, or went before it answered a take of
   mycelium, less than thirty minutes ago: nothing, and the run ends
   there, the harness waiting for a later run.
6. The record names the build of mycelium this machine's node is
   started from, which is what the node's link names, or with no link
   the build the follower's own program runs from: nothing. A timer
   so starts the follower as the node is started.
7. The last ask was refused or not answered, or its restart was never
   settled, less than a gap ago: nothing. The gap is a minute after
   the first ask of a path and doubles with each, to a day, counted
   from when the ask began.
8. Otherwise it keeps the ask, asks its own node `"Take"`, with
   `machine` this machine's name, and keeps the answer, so nothing is
   asked that couldn't first be kept. A node that answers
   `restarting`, or doesn't answer within ninety minutes, ends the
   run; one that goes before it answers a take of mycelium is kept as
   `restarting`.

It keeps a file a kind, `KIND.json` in `--kept DIR`, or in `followed`
under mycelium's own folder: one JSON line `{"kind", "sha", "path",
"asks", "ended", "why"?, "at"}`, where `asks` counts the asks of this
path, `ended` is an ending above, `restarting`, `refused`,
`unanswered` or `asked`, the last an ask whose answer was never kept,
and `at` is when, to the second. What is kept is one path a kind: a
record naming another path is kept from nothing, in its place, and
so is one naming the first again after. A kept file that can't be
read is nothing, and is kept over. It prints a line a
kind, `{"kind", "did", "sha"?, "path"?, "asks"?, "ended"?, "why"?}`,
`did` being `nothing`, `unread`, `settled` or `asked`, and ends 1
where a record couldn't be read, or an ask was refused or not
answered: how this run went, not where the machine stands, which
what is kept says. A run that stops part-way, at a node that doesn't
say which machine this is (2) or at something it can't keep, prints
the line of each kind before, and of the kind it stopped on where
its node was asked a take, answered or not, then says why it stopped
and ends 1. A run that stopped or failed ends 1 whether or not
anything still reads its lines.

The records come to a machine by `mycelium records --from REMOTE
--branch NAME --into DIR`, which a timer runs beside the follower's,
so nothing stands between whoever builds and a machine but the remote
the builds are made from: no machine that must be awake to hand a
record on. The builder publishes a kind's record as a file at the tip
of a branch of its own on that remote, `mycelium.json` and
`harness.json`, once the build a record names is signed and where
machines fetch builds. A run fetches the branch's tip with git,
without its history, into a store made anew each run under mycelium's
own folder, refused where another account could have put a store
there, so what a branch any hand could push makes a machine keep
is one commit's files until the next run; and, given `--line NAME`,
that branch of the same remote into a store beside it, kept from run
to run and removed where a fetch into it fails, so the next run makes
it anew. Each fetch has two minutes and asks no password of a
terminal; git is asked to end, then killed two seconds on. A branch
that isn't fetched ends the run badly, saying what git called fatal
or an error, after the line before it where that is no warning or
hint, else its last words, and naming the remote without the name
and password a URL carries; nothing a run before fetched is read.
One run at a time holds the stores: a second waits two
seconds for them, then ends 1, saying so.

Given `--signers FILE`, a run lays nothing from a tip none of the
signers `FILE` names signed: it ends 1 before it reads a record or
fetches the line, printing no line, and what is laid stays. `FILE`
names a signer a line as ssh names those allowed, `PRINCIPAL KEYTYPE
KEY`, and the tip is held to it as `git verify-commit` holds a
commit, by the first `ssh-keygen` an account may run that a folder
the run's `PATH` names whole holds, whatever the account's own git
is told of a program or of trust: the commit itself is signed with
an ssh key the file names, fully trusted, and signed no other way
besides. A tip that carries a signature of
another kind, alone or beside ssh's, in the header git reads or the
one a store naming commits the other way would, is signed by no
signer, since git would hold it to keys the account's own keyrings
hold. The run says the tip is signed by no signer the file names
and what git said of it; where it couldn't tell, it says the tip
isn't held to the signers, which is no word on the tip, and ends 1
the same: with no such `ssh-keygen` on its `PATH`, which it says
before it fetches anything, or a git that didn't answer. An
`ssh-keygen` that runs and can't check, as one too old to, is still
said as a tip no signer signed.

The file is judged and read before anything is fetched, once, and
the tip is held to what it held then, kept as `signers` beside the
stores, whatever its name is by the time the tip is fetched. It is
one to go by only where it is a plain file of this account's or of
root's that this account reads and no group and no other may write,
in a folder of theirs this account may list that none may write in
either, or one that lets only a name's owner move it. The way to
that folder is held as the way to the mesh's own is: through folders
no group and no other writes in, whoever owns them. A link is
followed, eight at most, where the same holds of the folder it is
in, since a system lays its own files as links, and a file of
several names is read. Any other file is no file of signers, which
the run says with the name another account could move or write, of
the way to its folder the folder at fault, and ends 1 with nothing
fetched.

The check is as good as the key and what else it signs. It holds
the tip alone, to any commit a named key signed: so the builder
signs records with a key no other hand that pushes to the remote
holds, and signs nothing else with it, or a commit signed for
another end that holds a file of a record's name could be pushed as
the tip. A hand that pushes may still put back a tip its builder
signed before, which lays an older record: a node refuses a build
older than the one it runs, of either kind, so that takes no
machine back. And it says nothing of whether `path` is the build of
`sha`, which is the node's to judge by the build's own signature.

A machine given `--signers` lays nothing new from the first tip no
named key signed, and the only sign of it is its runs ending 1. So
the file names a builder's key on every machine before the builder
signs with it, a new key beside the old, which several lines allow,
and the old line goes once no tip signed by it is to be laid.

For each kind, mycelium before the harness, a run does the first of
these that holds:

1. The tip holds no file of the kind's name: nothing, and what is
   laid in `DIR` stays, so a branch that loses a record takes no
   machine off the build it follows.
2. The tip holds the name as other than a plain file, a link, a
   folder or a program, or as more than 64 KiB, or the follower
   wouldn't read it as the kind's record (its `v`, `kind`, `sha` and
   `path` as above): it is unread, and what is laid stays.
3. The record is mycelium's, the run is given `--line NAME`, and its
   `sha` isn't the whole name of a commit on the branch `NAME` of
   the same remote as this run fetched it: it is refused, and what
   is laid stays. The branch of records may be one any hand that
   pushes to the remote could move; this holds a record of mycelium
   to commits the line the builds are made from holds, and no more:
   it says nothing of who published it, which `--signers` does, nor
   that `path` is that commit's build, and a harness's record names
   a commit of another remote, so it is held to none.
4. What is laid in `DIR` is the same, byte for byte: nothing.
5. Otherwise it lays the record whole in `DIR` as the follower reads
   one, making `DIR` where it isn't there as its account's alone.

It prints a line a kind, `{"kind", "did", "sha"?, "path"?, "why"?}`,
`did` being `nothing`, `unread`, `refused`, `same` or `laid`, and
ends 1 where a record was unread or refused, whether or not anything
still reads its lines. Where the machine itself couldn't tell or lay
a kind's record, a store of its own that doesn't answer or a folder
it can't write, it prints no line of that kind, which is no word on
the record: it says why after the lines of the others, naming the
folder, and ends 1. What a node takes of a path laid is the node's
to judge, as said above.

`"Run"` runs `command` on the machine placement chooses for `work`,
never on one made for it, in `folder` as for `"Start"`, through the
person's login shell there without a terminal (the person's run sent
to a room as an agent's, through `/bin/sh -c`, reading no profile and
with no folder of that home, nor one its user could write, on its path,
though only folders are judged, never the entries in one or where an
entry's link leads), its kit's tools first on its path as for
`"Start"`, and with nothing on its input. This machine runs it as the
node's own; another, through the link reaching it, as A Link says.
The node judges who asks, as `by`, `"Person"` or `{"Agent": kind}`:
an agent, in the strictest fence the presences of its process and its
forebears say, and in a strict one where it can't tell; an agent too
where its process runs as one of the machine's agents, may gain no
privileges the node may, or sees other mounts; else the person. A node
started with `--unattended`, as one in a cell lent from a basin is,
where the person reaches it only over a link, takes no asker for the
person: one it would tell as the person is a strictly fenced agent
there, since its node runs as fenced as the agents beside it and
nothing else would tell them apart. That holds for every word the node
takes only from the person, a steer claiming the person and their own
login's acts too, and for a link's end run there, so a run another
machine asked is refused, saying so, and so is a carry the person asks
of it from another machine, since the link's end claims the person on
their behalf. A `Steer` and a carry's `Takes` each have a `proven`,
left out unless true, for the word that is to change that: what a
link's end says of the tell and the takes of a carry it runs for the
person, where its link's key proved the other end the machine that
made this one and that machine's node said it checked the person
asked. The end says it of no other carry: a room beside this one is
refused the carry whole unless its hello says `releases` and that
word stands, which it doesn't where the record names another machine
(A Shared Quest, above), as is the far end of a line this node
dialled, and any other machine a key proved carries with no such
word, as before, a room beside this one whose `releases` stands
among them. The machine that made this one is
the one its `made-by` record names (A Shared Quest, above), so a
record that can't be read, or that names none, lets the end say it
of no carry; and where this machine kept none as a room beside it
first said `releases` over its own key, that room is the one kept
and its carry the one said so, which writing the record as the
machine is made closes. The starts a carry asks after say nothing
of it.
A node where no person works takes a `Steer` so marked as the
person's only where it is a carry said to be the person's, holding
its `act`, `to` and `from` and no more, its asker is the end of a
link, as a sibling room's start is told one (above), and its own
sessions run as an account of their own, so none of them opens its
socket to say the mark. And only a carry home: one bound for the
machine its `made-by` record names, where that machine says a
person works there. A room reads a room beside it as a machine of
the person's own, and every node says what it will of who works at
it, so no other word tells a room which machine is home; a session
carried to a room isn't shown to start there, so a carry bound for
one is refused in the tell, where the look before it may have
passed. Such a carry is told only to a session on that machine, and
kept as the person's carry; the log says that it was told on a
link's word, or that it was taken so and not told. The mark is the
request's own, so one inside what is said is none, and an agent's
own process that says it is refused as one that doesn't; each such
refusal says whether the ask came marked, and which of these its
mark missed. Where a person works the mark changes nothing, a
link's end reading as the person's own login there. Such a node
takes the arrival of a carry home as the person's too, by the same
clauses: its asker the end of a link, its own sessions an account
of their own, and the arrival bound for the machine its `made-by`
record names, where that machine says a person works there. The
arrival is word for word the start a carry nobody ordered asks of
a session leaving this machine, or of its quest's own trees, apart
from the fence this node reads for it and the name it is asked
once under, so no other work rides on the word. A `Start` says no
mark, so it is taken only where the newest carry this node kept of
that session is the person's, told from here to that machine in
that quest within the hour, which such a node keeps only of a tell
it took on a link's word; a quest's own trees are held to the
newest such carry of any of its sessions. The log says each start
so taken. A `Takes` says the mark itself, one said `ordered`
reading as unmarked, and promises no more than the start after it
is given: it is taken only where such a line is kept already or
the tell between them would keep it. A carry tells each session
there whose presence names its quest, by its address, and a tell
keeps one line: of the first session by that address, running or
parked there, that one quest's record holds, in that record's
quest. So a session no quest's record holds, or held in another
quest's, or the second by one address, is looked at, told and
started as an agent's, and refused before any session is told
where home's strict fence holds none. Every other take and start
there is judged as its asker's, a strictly fenced agent's. So a
session carried home arrives in the fence it ran in, where home
keeps the fence an arrival declares, and no longer strictly
fenced, which it would have stayed wherever it ran after, since no
node lowers the fence it kept of a session. It declares the agent
fence at least, whatever its presence claims: no session ran
looser where no person works. The word is as good as the `made-by`
record, and one marked as kept on an end's first word
(`said-made-by`, A Shared Quest) names no home, so such a node is
run on a room only where the room's making wrote it. A request
written without it reads as before, by a node built before it too,
and such a node reads one that says it as one that doesn't.
That a node is unattended is a flag on its command line rather than
a word declared, since a file can fail to be read, and its node says
it to its realm as its machine's `attended`. A
`by` the request says only makes it stricter, and an agent runs
fenced at least. An agent's run goes only where an ordered carry could
land it (A Carry an Orchestrator Orders): placement is offered only
this machine and those, each other one missed as `looser-ground`,
`never`, saying why, which no `tolerates` lifts. Nor is it offered a
machine whose launcher for its fence would refuse it: this one where
its own launcher, as below, refuses it, and another where the fence it
last said names no `runs`, a `runs` saying `--shared-tree`, or one
not ending with `--`, each missed as `runs-nothing`, `never`, saying
why. That key so covers any reason a launcher refuses, a declaration
not sealed or a program missing or outside the store among them; this
machine logs each refusal of its own. A machine whose node is too old
to say its `runs` says none, so it is refused so until it is upgraded.
A `"Place"` an agent asks is judged the same way, as a run, so where
it is told the work would go is where the work may run. An agent's
start placed (`"PlaceToStart"`, `"Start"`) is held to `runs` too,
missed as `runs-nothing`, so it starts only where that fence runs a
command: on Linux its session runs in pi's own fence rather than that
launcher, but a machine declaring none would run it looser than its
asker. Since a Mac whose node doesn't say `fences_held` is refused
too, as below, an agent's session that ran on such a Mac isn't brought
back there after a restart, as its start is pinned to that machine,
and an agent's start on one that names no machine goes to one that
runs its fence. One that ran on a Mac whose node says `fences_held` is
brought back there within the launcher of the fence its start is
judged in. There it begins in its home where its
folder isn't, unless it asks `"strict"`, or it is told what a machine
made for it would cost. The node placing a start judges it, and sends
the fence it judged as the start's `fence`, so a machine stops taking
these starts only
once every node that may place on it judges so. Only placement is held
so: an agent's session already held on a Mac wakes there as before,
outside any fence, until it ends or the Mac boots again. A Mac's
holder starts a held session outside its fence even where the Mac
declares `runs`, unless its node says `fences_held`, so an agent's
start is refused every machine whose facts say `system` `macos` and
no `fences_held`, missed as `lifts-fence`, `never`, and its refusal
says so, nor is a Mac made of an offer for one; an agent's run there
still goes through its launcher. A Mac whose node says `fences_held`
is judged as any machine is, and starts an agent's held session, its
first start and each after a park, within the launcher of the fence it
was placed in, outside the login shell, so the profile runs fenced too,
as a run does; it refuses the start where that launcher is refused. A
node sending a start to another machine says that fence as the start's
`fence`, raised to it where looser. A node taking a start relayed from
an end it judges an agent's raises its judgement by that `fence`, as
any declaration only raises, and a Mac's node taking one relayed as the
person's starts it within that `fence`'s launcher. A start bringing a
session carried from this machine back declares at least the fence
that session ran in here: the fence its carry was judged by, kept with
the carry as `fence`, as an ordered carry's and the person's are, or
remembered by the node while it runs where the person's carry kept
no line, raised to what the session was seen in or claims since. It
is strict where no fence was kept or remembered and the session is
gone, as after a line that says none, so a carry run by an asker in
a looser fence never starts it looser. Its line in the book keeps
that raised `fence` as `declared`.
Only an
agent shown unfenced is let through to a Mac whose node doesn't say
`fences_held`, screened then as a run is: its start
declares nothing strict, every session claiming it says it runs
unfenced and was never seen stricter, and the kernel shows it so, from
the asker's own process (no `no_new_privs` the node lacks, and the
node's own mounts) and from each of those sessions, a hosted one's
record read only from the harness's own state. Anything that can't be
read refuses, as on a Mac itself, and each start let through is told
in the node's log with who asked, their quests, what it declared, its
folder and its program. A carry to a Mac whose node doesn't say
`fences_held`, ordered or made by a node easing itself, is refused
before any session ends unless the session claims and has shown no
fence and was never seen stricter, and the
Mac's `none` fence is still judged as firm as here. The person's start is
relayed as theirs, but a machine no person works at, or one where the
link's end can't be named, judges it an agent's, unless that machine is
a worker that keeps which one made it and its link's end says that one
relayed it ([A Link](#a-link), frame 8), so there it needs that
machine's launcher too, and a refusal of any start judged so says it
was, and why. A machine made from a basin is one no person works at,
and an offer is screened for `runs` only for an agent's start, so the
person's start may yet be refused on a machine made and paid for it.
An agent's run naming no machine that every machine refuses, this one for its
launcher, is told this one's reason and then every other's; one a
link carried here is told this machine by name, not as here. Each
machine so refused still counts for what the person's lasting machines
reach, and a placement's record keeps it as `refused`, so a replay
refuses it too. There it runs as its fence's declared `runs`, then the
login shell, then `command`; a machine declaring no `runs` for it
refuses it, as does one whose
`runs` doesn't end with `--`, so nothing `command` says is read as
`runs`' own options. `runs` saying `--shared-tree`, or a shortening
of it, as a word of its own refuses every run, so pi-fence refuses a
run started in a work tree its asker doesn't hold. Only the node says
it, before the `--`, and only for an agent's run another machine
asked, whose folder, opened and named as the kernel names the open
folder, lies in a work tree the work broker records sessions as
holding, wherever the broker cut it, where pi's own record of every
one of them here says it works a quest whose ledger names the asking
machine. A ledger names a machine once it has said what it holds of
the quest, and goes on naming it until this machine stops sharing
the quest. A worker is heard only of the quests it was given or
began, so it names itself in no other ledger, while any other
machine's word is taken as the person's. Nothing a share carries
in, a README's sessions or trees among it, binds a tree to a quest,
and a quest shared only as one above another spares none. The run
starts in the folder opened, not by its path again, so a link
swapped since leads it nowhere else, and the record of runs keeps
that folder as `entered` and the quests as a list, `spared`. Any
other agent's run from another machine starting in a work tree, or
in a folder the node can't open, is refused, saying why there and in
the node's log, and runs nothing. A run another machine says the
person asked goes as the person, in no fence, so no tree is judged
for it. A run a client here says another machine asked is refused,
and logged, where the client is an agent's, as for `by`, since only
the node's link to that machine says so. A run is told no
`PI_SESSION_ID` but the session that asks it, where its process owns
that session alone, as the kernel and pi's records prove it, since
pi-fence grants the work trees that session holds. Alone counts
every session claimed there, proved or not, and every one its host's
record lists. A pi host's sessions share its process, so one of them
is proved instead by the pi-spawner its command runs below, where
the host said that spawner serves it (A Hosted Session's Spawner).
Otherwise the sessions of a host holding more than one, the
person's, one on a Mac, where the node can't read when a process
started, and
one asked from another machine are told none. An agent's run is told
the `tmp` folder of its quest's scratch as its `TMPDIR`, made where
it isn't yet, since pi-fence grants the scratch of the one quest
that names, as it does a session's of that quest. A run naming no
`folder` begins in that folder rather than home, which a strict
fence refuses. Its quest is
that of the session proved to ask it, as pi's record of that
session says, never its presence, which the session's own process
writes. A run asked from another machine keeps the `"quest"` its
node said, taken only where that quest's ledger here names the
asking machine among those sharing it, neither aside nor only above
another, as for a shared quest's tree. That ledger names any
linked machine that has once asked for a file of the quest, so it
says which machines take part, not which are allowed. One a client
here says is cleared, since only a node says it. Each folder below
the scratch is made and opened without following a link, so the node
makes nothing through a link; the path is what the run is told, and
a session of that quest may still change it before the run reads
it. A proved session pi keeps no quest for, a quest no folder may be
named by or not shared so, a machine keeping no scratch, or a folder
that is a link leaves the run the node's own `TMPDIR`, as does the
person's run, and the node logs why once. The node takes `runs`
only from a declaration reached through folders and links root owns
and no one else may write, each followed as written, with any part
within the Nix store taken as the store's, and only where its first
word is in the Nix store; a link the account owns, even one into the
store, seals nothing. The person's run goes as the person. Once it
runs, the node answers `{"Running": {"machine"}}`, then a `Ran` a line:
`{"Out": base64}` and `{"Err": base64}` as it writes them, at most 64
KiB each, then `{"Exited": code}`, 128 and the signal where one ended
it, or `{"Failed": why}`. Each line is written before the next is
taken, so a client that reads slowly slows the run. A client that hangs
up stops it: its process group is sent the terminate signal, then the
kill signal if any of it still runs 10 seconds on. Each machine a run
crosses keeps it in `runs.jsonl` in mycelium's folder, and logs each
line: `{"run", "at", "by", "sessions", "from", "on", "folder",
"command", "spared", "untold", "asked_by", "quest", "temporary",
"untemporary"}` as it starts, `"spared"`
only where the node spared it a shared quest's tree, `"untold"`, why,
only where an agent's run asked here was proved no session,
`"quest"` only where it runs for one, `"temporary"` the folder it
was told as its `TMPDIR`, only on the machine running it, and
`"untemporary"`, why, where that folder was refused there or no
quest was proved for the session asking here, and `"asked_by"`
only where the person's run was sent to a room as an agent's, then
`{"run", "at", "ended"}`, the last `Ran`
or `{"Stopped": why}` where its asker let go. A word of `"command"`
past 512 bytes, such as a lent job's script, is kept as its first 512
or fewer, cut on a character's edge, then `... (N bytes, blake3
HASH)`, its whole length and hash, so the record stays small.
The command run is the whole one, never the kept one.
`mycelium run` prints what it writes as it comes and exits with its
code, or 255 when it couldn't run.

A run that exits with 75 (sysexits' `EX_TEMPFAIL`) is read by its
asker as turned away by the machine it was sent to, as a machine's
queue turns away a run past its cores. Where its work needs `cores`
and no machine by name, `mycelium run` asks the node again, the work
now needing `{"other": machine}` for each machine that turned it away
beside what its asker said, and says so on its standard error, a line
each; a run that needs no cores was sent nowhere for them, one that
only prefers them would go on to machines that never said them free,
and a machine the asker named has no second, so each ends 75 as it
ended. A program that itself exits 75 is asked again the same way, so
it starts once on each machine that says the cores free, and whatever
it wrote before then is already printed: a command run so must be safe
to start more than once, and its asker names a machine to have it
asked once. Nothing of the asker's is lost by asking again: a run
reads no input. Nothing waits between one asking and the next. It ends
as the first run that ends any other way ended, which is 255 where the
next machine couldn't run it. It ends 75, so its asker may ask again
later, once the node asked again answers anything but a machine that
hasn't turned it away, each said after the machines that turned it
away: a refusal, in the node's own words, whether or not it is of
placement, as a node too old to read `other` refuses the whole request
as none it knows; no node to ask at all, as while it restarts, with
why; or a machine that already did, should a node send it there, which
is then run there a second time and no third. An asking again that
fails once the node was asked fails as it would have the first time,
and never 75, since a machine may have the run by then: one whose
output nobody reads any more, as `| head` leaves it, ends as any such
command. A run asked on a worker that names no worker is held to that
worker, as any work asked there is, so its asking again is refused for
needing another machine than the one it is held to. Such a run goes to
another only where it needs another worker by name, a network no
machine of the person's own reaches, or `"cloud"`, which holds it to
the paid machines. A run the node never sent anywhere still ends 255,
but for one sent nowhere only for cores taken now: where some machine
in reach missed it for nothing but cores it has in all and hasn't
free, the node's refusal opens with
`the cores it needs are taken now, so ask again later;` and a space,
before its reasons, and `mycelium run` ends 75, whatever the run
needs and whether or not it may wait, since a later asking may find
them free. That 75 says no machine was sent the run, and promises
nothing: cores a machine's own standing work keeps busy never come
free, and nothing here waits or asks again, so an asker bounds its own
wait. Whatever started the command reads it as any other 75: a run
around it asks its own command again of the next machine, and a
holder parks it. A room heard lately that says its runs in hand but
can't count the cores they take, as while a run there said none,
counts as one that lacks them free: what takes its cores is runs that
end. A machine that misses for anything besides, one out of reach,
one whose room is unheard or says no runs in hand, and one that work
may use fewer cores of in all than asked make no such refusal,
however many there are. Only a refusal that opens with the
words is read by them: a node from before them never says them, and a
machine that refuses a run handed to it says so as that run's failure,
which ends 255 whatever its words. A run whose first asking no node
could be reached for fails as any command its node doesn't answer.

A watch sends the whole state first, `SessionsChanged` and
`MessagesChanged`, then each change: `SessionChanged`, `SessionForgotten`
and `Message`. A client that falls too far behind is let go, and connects
again for the whole state.

A group is named by dot-separated tokens: the mesh's `#quest/4uhc5q` is
`quest.4uhc5q`, and a peer's `@4UHC5Q` is `peer.4uhc5q`. A pattern takes
`*` for any one token and a final `>` for one or more.

### Borrowing a Lend

A machine borrowing model calls, as a worker does from its maker, has
its node started with `--lends-from MACHINE`. A `"Lend"` asked of it
goes over the link reaching that machine, which knows this one by the
link alone, and the node writes each `Lent` it answers as a line:
`{"Head": {"status", "headers"}}`, then `{"Body": base64}` as it comes,
then `"Done"`; or `{"Refused": {"status", "why"}}`, before the head or
after it, which ends it. A node named no lender refuses every lend 403,
so a lender's own node hands none on. One whose lender no link reaches
now asks each other machine a link here reaches for the lend at once,
in the order of their names and once a lend, and never while a link to
its lender stands, whatever that lender answers. Each machine asked
judges for itself: a room lends a room beside it of what it was handed,
as below, and any other refuses. One that refuses, says nothing
before its link ends, or can't be asked at all, as one too old to
lend, is passed over for the next. One that has said nothing of the
lend when a link reaches the lender again is let go there: no machine
after it is asked, and the lender is, as it is whenever a link to it
stands. The lender is looked for each quarter second from when the
machine was asked, never at once, since a link that has ended reads
as reaching it for a moment after. One let go so, or whose link
ended after it took the lend,
may have asked it upstream, so the next asked may ask it again, as
pi asking again would. A link's end asks a lend only of an end whose
name a pinned key or a dialled line proved, whatever that end says or
declares it is, and never of a worker of its own machine: it refuses
each 403 itself, naming the machine and the proof missing. That holds
for the lender too, so a borrower whose lender's link nothing proved
borrows nothing. So a lender's node restarting, which ends every link
to it for a few seconds, borrows beside it for that gap, bounded by
the part of its day a room lends the rooms beside it. Where none
lends, or its lender's link ends before the lender said anything of
it, the node asks its lender again every quarter second for up to two
minutes, not counting the time the machines beside it were asked; it
then refuses it 503, saying too what each machine asked beside it
said, or that no link reaches one. Its journal says once that lends go
to the rooms beside it, and once that they go to its lender again,
each time that changes. A node whose lender's last word refused it
whatever it asks, as cut off, as lent nothing, or as past its day's
cap, asks no machine beside it while no link reaches that lender: it
refuses the lend at once with that status and those words, until the
lender lends to it again, so no hand beside it lends past a cut or a
cap. A refusal of one request's shape, or a failure, keeps nothing
and lets nothing go. It keeps this in memory alone, so not through
its own start; and a capped room whose lender stays away past the
day's turn borrows nothing until that lender answers. One whose link
ends partway through its answer is refused 503 at once, since pi's
answer has begun, as is one the link took but the lender never
answered, which asking again might lend twice. A client that hangs
up lets the lend go, waiting or not.

A lender may hand a borrowing machine a budget of its own instead.
Its file's vm entry names one as `"hands": NAME`, a budget whose
`upstream` is a path on the borrowing machine, such as its own model
relay, and whose `key` command prints its key on the lender. Over
each link it lends by, to an end whose hello says `hands`, the
lender's end sends a `"Hands"` frame as the link comes up and every
ten minutes: `lend`, a lend file naming that machine alone, with the
vm entry's `requests_a_day` and `usd_a_day` and that budget less its
`key` and its `spend_watch`, since spend-watch is the lender's own,
and `key`, the key the command printed. The borrowing machine holds
a model's lend to `usd_a_day` and the day's count alone, asking no
spend-watch of its own. Each minute the lender's end reads its file
and its cuts again, without the key: where the file no longer hands
that machine a budget, `mycelium lend cut` cut it off there, or the
budget names a `spend_watch` that the lender's own spend-watch won't
let be spent, it sends a `"Hands"` whose `lend` names no vm and whose
`key` is empty, which takes back what was handed, and sends it again
every ten minutes while it hands nothing. A link that comes up with
nothing to hand sends one too. A cut is read before the file, so it
takes back what was handed whatever the file says. A file that can't
be read, or that names two lends for the machine, says nothing of
whether it is handed, so it leaves what was handed standing until it
lapses, and a bad edit on the lender never stops every borrower at
once; a key that can't be had does the same. Each says why in the
lender's log, once for each reason.

Spend-watch is weighed as for the lender's own lends (see What a
Model's Lend May Spend): one past an allowance takes the budget back,
and so does a silent one, since the lender lends nothing of that
budget itself while it can't tell what is spent, and `usd_a_day` was
set beside spend-watch's hold, never in its place. The first look
that finds it within again hands the budget again. A lend being
answered on the borrowing machine when what was handed is taken back,
or its time passes (below), ends within a second, refused 503, as a
cut ends one; one handed again meanwhile goes on.

No `"Hands"` is answered. A link's frames come in the order they were
sent, and each is said again: the borrowing end hands its node the
last again each time the link comes up, and the lender says the last
again every ten minutes, so one its node didn't take, or a take-back
lost as the link fell, reaches it within that. Whatever is lost while
a link stands, what was handed ends 25 minutes past the last it was
handed.
The borrowing node takes one only over a link whose far key proved
it, never one whose hello alone names the machine, and only from the
machine `--lends-from` names, refusing any other, and only where its
budgets name no `key` command. It takes one only from that link's
own end, by the path its asks come, and refuses a client of its
socket that names the machine, saying so in its log once, so no
process of the account can put its own budget and upstream in place.
It keeps it in memory, and in one file kept in memory as said below,
never on disk or in a log, for 25
minutes past the last it was handed while a link reaches the lender,
so a lender that stops handing can't leave one standing; each it
takes replaces the last whole, and
one it refuses leaves nothing handed, never the one before it, which
it says in its log once, so it borrows each lend until a lend it can
take is handed. Its counts and cuts are kept in `lend/handed/` under the
account's state folder, and the cuts in `lend/cuts.json`, which
`mycelium lend cut` writes, cut it off too. Once it holds one, each
lend is lent by it first, as a lender lends its own, and borrowed
from the lender as above only where that lend is refused 403 for a
budget asked that isn't the one handed, or 503 for an upstream that
can't be reached or counts that can't be kept, as where its state
folder faults, before anything is said. Every other refusal
stands, a cut's and a day's count's among them. The key goes to an
upstream under the borrowing login's own runtime folder, which an
agent a worker runs can't write. A hand is taken only where each
budget's `upstream` lies within that folder, named in it by plain names
or whole below it, never through `.` or `..`; another is refused, and
leaves nothing handed.

Those 25 minutes hold while a link reaches the lender, which hands
again well within them. What ends so has ended for good, though the
link then falls: only being handed again brings it back. Where no
link reaches it, the lender can neither hand again nor take back, so
what it handed stands on, and a borrowing machine goes on working
while its lender is out of reach: held by its own `usd_a_day` and
day's count, counted as before by the UTC day, until a day past the
last its node took it, when the log says it ended. That day spans two
UTC days, so a machine out of reach may make up to twice
`requests_a_day` and spend up to twice `usd_a_day` before it ends. It
is a day by the clock or of the machine's running, whichever says
longer, so a machine asleep still counts it and a clock set back
doesn't stretch it while its node runs. Across a node's start the
clock alone says how old it is, so one set back between a hand and
that start stretches the day by as much, and never by more than the
hand's age then. Where the lender dialled the link it runs from
when that link last gave the node what it held, as it does each time
the node starts again, which may be later than the lender said it.

The node's log says that it lends so at the first lend made past the
25 minutes, with how long ago it was handed and that no link reaches
the lender, and at most once a quarter hour after, with how many were
made since: a line for the machine, never one a lend, and none for a
lend given back unasked. Once a link reaches the lender again its
word rules: what it hands or takes back as the link comes up replaces
what stood, and the log says how many lends were made past the 25
minutes and what they were charged by then. Where it says nothing,
what was handed ends 25 minutes after no link was last seen to reach
it, so an answer under way as the link comes back isn't cut before
the lender's word arrives. One cost stands: a take-back can't reach a
machine no link reaches, and a lender whose node or machine is
stopped is one no link reaches. So stopping it is no cut, and a
budget cut on it bites there only once a link is back or the day
ends, though `mycelium lend cut` run on the borrowing machine still
cuts it at once.

A node that starts again holds what the node before it was handed,
as old as it was, so one started while no link reaches its lender
goes on lending: only on a machine no person works on
(`--unattended`) whose sessions run as another account than its
node's, as a room's do. Each hand such a node takes it writes whole to
`handed.json` in the `mycelium` folder of its login's runtime folder,
beside its sockets: a file of mode 600 in a folder of mode 700, its
account's alone, read once as a node starts. The file holds the key
and is held again unasked, and only there can nothing but the node
have written it or read it. Anywhere else a process of the node's own
account could put its own budget and upstream in place by writing
one, which a client of its socket is refused, so there nothing is
written, one found is removed unread, the log saying why, and a node
that starts again holds nothing until it is handed again.
It is written only where the system itself says that folder is kept
in memory, on a tmpfs or a ramfs, as a room's is, though a tmpfs's
pages may be written to swap where the machine has one; where the
system can't say, as off Linux, nothing
is written, the log says so once, and a node that starts again holds
nothing until it is handed again, which a link its lender dialled
does as the node takes its asks. The file is removed when what was
handed is taken back, is replaced by one the node refuses, or is
found ended as a lend is next asked. One whose node is asked no lend
after it ended stays until its machine restarts, or until a node
that starts finds it a day old and removes it. One that fails a check,
of its owner, its mode, its folder, its age, its shape or the lend it
names, or that is a link, is removed unread, and the log says which
check and never what the file held. The tokens fed with a hand are
never in it, and a machine that restarts keeps none of it.

A machine that falls back counts a lend on both machines, so in a day
it may make up to twice `requests_a_day` and spend up to twice
`usd_a_day`: its own count and cap hold what it lends itself, and the
lender's what it borrows. This is a known bound, not a fault.

Where the lender dialled this machine, as a maker dials its workers,
the link runs apart from the node, and the lend crosses the `"Carry"`
connection to it: the node hands it as `{"ask", "asked": {"Lend":
lend}}`, and the link answers `{"ask", "reply"}` once it is asked, then
`{"ask", "lent"}` a line a piece. The node never waits on a lend's
reader: it holds at most 1024 pieces, 16 MiB at most, for one that
has stopped taking them, and past that, or once the reader hangs up, it writes
`{"unlend": ask}`, the link lets the lend go, and what was handed on
ends short.

A `"Hands"` line on a `"Carry"` connection is taken only where the
node judges the client that opened it a link's end, as it judges a
relayed start's end: anywhere no person works, since only the node's
own account reaches its socket there, and where a person works only
from the node's own process or the person's login, never an agent's.
Any other is refused, said once in the node's log, so no process of
the account can carry in the lender's name and plant a budget.

`mycelium lend serve --listen PATH [--budget NAME]` serves pi's model
requests on `PATH` as a machine's model relay does, so a pi whose
`PI_PROXY_RELAY` names `PATH`'s folder sends there. It makes that
folder open to its account alone, refuses one open to others, and
binds the socket for its account alone. Each request, HTTP/1.1 with a
body of a length or in chunks, at most 64 KiB of head and 32 MiB of
body, goes to the node as a `"Lend"` with only its `content-type`,
`anthropic-version`, `anthropic-beta` and `accept` headers, so pi's
credentials never leave the machine, and the budget named. One whose
body is coded is answered 415 unasked, which pi's zstd coding takes as
leave to send it plain. The head is answered with the lender's headers
but those of one connection, and the body in chunks as each `Body`
comes. A refusal before the head, or a request that can't be read or
lent, is answered with its status and an error shaped as Anthropic's,
`{"type": "error", "error": {"type": "mycelium_lend", "message"}}`,
and the connection carries the next request. A refusal after it, or a
node that stops answering, ends the connection short of the last
chunk, so pi reads the answer as failed. A pi that hangs up hangs up on
the node. It holds no key and asks for none, and never answers 421,
which pi reads as a relay sending it straight to the proxy: an
upstream's 421 is answered 502.

The lending machine's node is started with `--lend FILE`, a file
sealed as `declared.json` is, read again at every lend:
`{"vms": [{"prefix", "budget", "requests_a_day", "usd_a_day"}],
"budgets": {NAME: {"upstream", "host", "paths", "auth_header", "key",
"prices", "spend_watch"}}}`. A link's end
answers each lend the other machine asks by it, and a node started
without one refuses every lend 403. A machine is known by its link's
name, which a worker reached by `--via` says itself in its first hello,
so a `prefix` trusts the machines its provider makes. A lend is
refused 403 for a
machine cut off, one no `prefix` starts or more than one does, a
budget asked that isn't the machine's, a method but `POST` or `GET`,
or a path not one of `paths`, nor below one of them ending `/*`
(a path names only itself, since below one a model serves can lie
another that spends far more, as a batch does), or holding a `.` or `..`
segment or anything but letters, digits, `/`, `_`, `-` and `.`, with
a query of those but `/`, and `=` and `&` besides; 400 for a header
or body that
can't be read, 413 for a body past 32 MiB, and 429 once the machine
has made its `requests_a_day` that day, by UTC. A budget bounds how
many requests and to which paths, and a model's what each costs, as
What a Model's Lend May Spend says. The count is
kept in `counts-DAY.json` in `lend/` under the account's state folder,
whatever the node's `--state`, since `mycelium lend cut` asks no node,
and changed under a lock on `lend/counts.lock`, so two nodes lending
from one account lose no count; a lend waiting more than a moment for
another node's hold on it is refused 503. A lend is counted before it
is carried and given back, to the day it was counted in, where its key
can't be had, its upstream can't be reached or asked, or the machine
is cut off or its borrower lets go before it is asked whole, so a
lender's outage spends no machine's day; never once it was asked
whole, since an answer that fails may still have been made. A cut or
a borrower letting go ends a lend while it is sent as well as while
it is answered. An upstream that hasn't taken the whole request
within two minutes, or begun its answer within ten, or that goes five
minutes without a byte once it has, is answered 504. One that passes
goes to
`upstream`, a
socket's path, or
where relative one in the account's runtime folder, for `host`, with
only the headers the shim hands on and `key`'s command's output in
`auth_header`, where a key is named: the borrower's own credentials
never leave it, and the key never crosses to it. A lend file that
can't be read, which says why only in the lender's log, and there
only what kind of fault and where, never the words found, or an
upstream not answering is 503. The node reads the file once as it
starts too, so a lend not taken is in the log before any lend is
asked, and its `health` names a source `lend`, read afresh at each
ask: `refused` with that why while the file isn't taken, isn't a
plain file, a machine it lends to names a budget it doesn't keep,
its cuts can't be read or every machine is cut off, and `answering`
otherwise. The lend file, its cuts, the day's tally and spend-watch's
word are each read only as a plain file, opened without waiting, so
a pipe or a device at one's name never holds the lender. A key that
can't be had is 502. An interim head the upstream sends, 1xx but 101,
is passed over for the one after it, and a 204 or 304 has no body.
An upstream that answers 421, its connection misdirected, is asked
once more on a fresh connection before anything of its answer goes to
the borrower, and the second answer is handed on, 421 or not; one
that can't be reached or asked again hands on the first. It is still
one lend, counted and charged once.
`mycelium lend cut MACHINE`, or `--all`, cuts a machine off at once,
kept in `lend/cuts.json`, changed under a lock on `lend/cuts.lock` so
cuts made at once all hold: each lend it asks is refused, and each being
answered ends short within a second, until `mycelium lend uncut` lets
it back. Each prints a line of JSON, `cuts`, the file it wrote, and
`cut`, the machines cut off now, and the node says in its log at start
which file it reads, so a cut made where the node doesn't look shows.
One machine isn't let back while every machine is cut off. Cuts that
can't be read cut every machine off, saying why in the lender's log,
until `--all` writes them anew. Each lend that reaches a lender,
refused or not, is written to the node's log as one line,
`mycelium-lend:`, a space and JSON of its `time`, `lender`, `vm`,
`hand_of`, `service`, `budget`, `model`, `upstream` host, `request_bytes`,
`response_bytes`, `status`, `asked`, the times it was asked whole of
its upstream, `duration_ms` and `outcome`, and never its
body, headers or key. `upstream` is null where the lend was refused
before it was sent there, so a line naming one is one that was. A
model's line says `charged_usd` and `spent_usd_today` besides, once
it is settled.

A lending node asked to stop, by its service manager's terminate or
Ctrl-C, lets the lends it is answering end first. From the stop it
takes no new lend: each is refused 503 at once, before anything of it
goes upstream, its `why` exactly
`this machine's node is stopping, so it takes no new lend; ask again soon`.
Every borrower compares those words exactly, so they never change: new
words would end an older borrower's wait at once.
A borrowing node that hears that as the first word of a lend asks it
again every 5 s, for as long as it waits on a lender no link reaches,
and then tells pi 503 in its own words, naming the lender as the
machine it borrows from and saying its own node runs on, since an agent
once read a lender's stop as its own machine going away; pi asks
again on the 503 itself where an older node hands it on. A stopping
lender's link goes with its node, well within that wait, so the last
ask most often finds no link. Where a lend's wait ends on such an ask,
the borrower that heard the stop at any ask of that lend says it all
the same: that the lender said its node was stopping and lent nothing
within the wait, then what the last ask found, then that its own node
runs on, rather than only that no link stood. A lend first asked once
the link has gone heard no stop and is told only that no link stood,
and one whose link goes with an ask unanswered is refused at once in
the link's words. Those in
flight run on, for at most `--lends-drain-within SECS`, 60 unless said,
which leaves the rest of the stop time within systemd's default stop
timeout of 90 s. A lend counts as in flight until its link has written
and flushed the last piece of its answer into its own connection, not
only until that piece is queued; that is not proof the other end read
it, which a connection ended at once after may still lose. A whole
answer still queued at the bound is cut as any other, its borrower
hearing its link end partway through. The
node runs on as ever meanwhile, and its links, holds and watches end
after, so its unit must send the terminate to the node alone, as
systemd's `KillMode=mixed` does: one sent to its links' own processes
too ends them at once. At the bound each lend still going is cut, its
borrower is told 503, `the lending machine's node stopped before the
lend ended`, where it still takes what it is sent, and its
line's `outcome` says `cut by the node's stop`, never
`let go: its borrower stopped reading`, its `response_bytes` what it
had sent; it is charged as any answer cut short is. A second stop
meanwhile cuts them at once. Either way the stop waits as long as 5 s
more for each cut lend to write its line. A node with no lend in
flight stops at once.

#### A Room Lends a Room Beside It

A machine handed its lend, as a room is, lends of that hand to a room
beside it too, so a room the machine that made them both never
reached, and so handed nothing, can still ask its models. It takes a
`"Lend"` frame (frame 19) from an end it hears as a machine beside
it, neither its worker by its way in nor a machine it made, whose
name something proved: its link came in by a key pinned to it, or
this machine dialled it by a line of its SSH file, as for a quest
read between two rooms. Any other such end is refused 403 as before.

It lends that room only what it was handed: no lend file's budget,
and nothing borrowed on from the machine it borrows from itself, so a
loan is never lent on. Every refusal its hand says stands, and the
room asks the next.

An end that holds the hand, as one this machine's node dialled does
where the node lends by no file, answers by it. Any other, as one
the other room dialled, which SSH runs apart from the node, asks its
node on the socket: `{"LendBeside": {"from", "lend"}}`, `from` the
room its link proved and `lend` as a `"Lend"` request says it,
answered a `Lent` a line with no reply first. The node takes it only
from a link's end: a process the kernel names, which no session
claims, with no mark of a fence or an agent's unit, not barred from
gaining privileges, not started by its account's service manager
outside the node's own unit, and whose id wasn't taken again since
it connected. Any other asker is refused 403, `MACHINE lends a room
beside it only what the end of that room's link asks, and this asker
isn't a link's end, since CAUSE`, and the node's log says the same
with the room it named. Where the node can't be asked, or answers
what is no lend's, as one built before this does, the end refuses
502, saying which.

Each such lend is counted in the lending machine's own day, against
the `requests_a_day` and `usd_a_day` it was handed, and again under
the borrowing room's name, which has no limits of its own, so the
day's counts say who used the hand. A room beside it is refused 429
where one more request, or what this one may cost at its most, would
take the lending machine's day, its own lends and every room's, past
one part in two of either, so the other part stays whole for its own
sessions: `MACHINE lends ROOM, a room beside it, no more for now: N
of its M requests a day are made, and one more would pass the one
part in 2 it lends the rooms beside it`, or the like of the dollars
spent or held. For now, since what a day holds falls as its lends
settle; the log says so the first time a day it refuses each room,
and no more that day. Only model calls are lent so: a forge's budget
is refused 403. A room holding nothing handed it now refuses 403 in
its own name. `mycelium lend cut ROOM` on the lending machine cuts a
room beside it off, refused 403 as any machine cut off is, and what
it is being answered ends short within a second, as any cut's. The
lend's
`mycelium-lend:` line names the borrowing room as its `vm` and the
lending machine as `hand_of`, which is null for every other lend.

#### Tokens Fed Beside a Lend

A lender may feed the workers it lends to tokens their own programs
read, such as a forge's for their git, minted where the lender holds
what mints them. Its node names them with `--feeds FILE`, sealed as
the lend file is, since it names commands the node runs, and read
afresh each time a token is asked for:
`{NAME: {"command": [PROGRAM, ARG...], "every_s"?}}`. A name is
lower-case letters, digits and hyphens, at most 32, starting with a
letter; a program is named whole, and prints the token alone on one
line within 30 s. A token that is a JSON web token whose claims say
`exp`, as whole seconds since the epoch, stands until then, whatever
`every_s` says; one whose `exp` isn't whole seconds is refused, as a
mint failed, so `every_s` never stands in for it. One that says none
stands for twice its feed's `every_s`, a whole number of seconds at
least 600, how often a hand carries it, and is minted again once the
`every_s` the file says now has passed since its mint; with no
`every_s` it is never fed, so no time is made up for it. One run out
is never fed. A file not taken, as one opened to others' writes a
while, mints nothing and feeds only the tokens held still standing,
so a worker keeps what it was fed till it runs out, and says why in
the log once a change. Feeds ride a lend, so
a node given `--feeds` and no `--lend` feeds nothing and says so as
it starts, and nothing is fed while the lend file can't be read.

Each `"Hands"` the lender says to a worker its lend file names and
that isn't cut off, a budget or a take-back alike, carries `"feeds":
[{"name", "token", "until"}]`, `until` when the token stands to,
as above. One to a
machine cut off, or one the lend file doesn't name, carries none, so
a cut stops its tokens as it stops its calls; so does one to an end
that isn't a worker, and an end of an older build reads none. Feeds
ride a hand said, so while none can be made, its key not had or its
lend file unread, none is fed. A token is minted as a hand is made,
when none is held or the one held runs out within two hours, or half
its life where that is less: with tokens that last a day each is
minted about once in 22 hours and reaches every worker within ten
minutes, and one lasting an hour is minted each half hour. A hand
waits for its mints, at most 30 s a feed. A mint that fails is tried
again no sooner than five minutes on, and leaves the token held fed
while it stands; its why says how it failed, never what it printed.
Tokens are held in memory alone and never logged, nor said in
`health`. The node's `health` names a source `feeds`, its file read
afresh, `{"name": "feeds", "file", "state", "why"?, "feeds": {NAME:
{"until", "left_s"}}}`, naming only the feeds the file names:
`refused` with why while the file isn't taken, a token held runs out
within the hour, or a quarter of its life where that is less, or a
mint failed with none standing, and `answering` otherwise.

A worker takes them only as it takes a hand, from the machine
`--lends-from` names and by the paths above, and writes each standing
one into its folder, as the file NAME holding the token alone:
`--feeds-dir NAME=DIR`, given once for each feed it names, gives the
feed NAME the folder DIR of its own, so a program let read one
feed's folder reads no other, and `--feeds-dir DIR` is the folder
for every feed not named so. A given holding `=` with no `/` before
it is `NAME=DIR`, refused where NAME isn't one a feed may take;
anything else is a DIR. One folder given twice, for two feeds or for
one and every other, is refused, since a program let read it would
read both. A feed no folder takes is said in the log as not
written. It writes `.NAME.new` beside it, made anew with mode
0640, and renames it into place, so a reader never meets half a
token, and leaves a file already holding the token in the folder's
group as it is. The node never makes the folder or changes a file's
group: the folder needs its set-group bit, as mode 2750 gives it, so
each file takes the folder's group, whose members alone read it. One
that would take another group is never put in place, and what was
beside it is removed, said in the log as not written. One feed not
written never stops the rest, and hands are written one at a time.
The log says each feed written anew, with its folder and when it
stands to, never its token. Each folder keeps a hidden record,
`.mycelium-feeds.json`, of each feed the node wrote there and when
it stands to, written with mode 0600 and renamed into place before
any token is, so a token is never put where it can't be recorded.
Only what a record names is ever taken away, with the `.NAME.new` a
write left beside it, so another's files in a folder, or one there
before the node, are left as they are; a folder or a link never is.
A feed recorded is taken away at once where a hand takes the lend
back, as one to a machine cut off does, or where it goes into
another folder now, and otherwise only once its token runs out: a
hand lacking it, as one from a lender whose file or mint failed,
leaves it standing. Each minute the node takes away what ran out,
so a worker its lender no longer reaches keeps no token past its
end. The log says each taken away, its folder and why. A folder no
longer given is out of the node's reach, so what it wrote there is
left to run out where it is. Without `--feeds-dir` nothing is
written, and the log says so once.

#### What a Model's Lend May Spend

A model's lend spends money, so the lender, which alone sees the
upstream's answer whole, caps it. A `vms` entry's `usd_a_day` is what
each of its machines may spend a day, by UTC; one naming none is
refused every model 403. A models budget's `prices` name each model
it may be asked, `{MODEL: {"input", "output", "cache_write",
"cache_read", "most_output"}}`, in dollars a million tokens, its
cache's written at a quarter more than `input` and read at `input`
where it names none; a model it doesn't name, or one priced below
nothing, is refused 403. Its `spend_watch` names the budget in
spend-watch whose money it spends; one naming none is refused 403.

A model's request must name its `model` and its `max_tokens`, at most
the model's `most_output`, or it is refused 400. Before it is sent,
under the lock its count is kept by, it reserves the most it can
cost, its body's every byte as a token asked at the dearest of the
three input prices and `max_tokens` answered, and is refused 429 where
that with the day's spend would pass `usd_a_day`. So requests asked
at once can't all pass a cap none alone would. The day's spend, kept
in millionths of a dollar in `spent-DAY.json` beside the counts, holds
every reservation until it settles. A lend given back gives back its
reservation. One asked whole is charged what its answer says it used,
read only from `usage` at the top of the upstream's JSON or of its
`message`, in the body whole or in a stream's `data:` lines, counting
the most each count said, once the answer said it was done; never
clamped to its reservation, so a cap is passed only by what was truly
spent. One whose upstream refused it, 400 or more with no usage, is
charged nothing. One not answered whole, as a stream cut partway, whose
upstream stated its tokens asked, as a stream's `message_start` does
before any text, is charged those at their own prices and `max_tokens`
answered, never under what it can have cost, since it may have been
made whole upstream but never answers past its most. One asking
`stream: true` whose upstream never answered, as one let go or cut
while the relay stalled, is charged its body's every byte as a token
read from the cache, and none answered: a stream heads its answer
before it makes any, and a session asks again mostly what its cache
holds. That is a fair charge, not a bound, so a cap isn't met by calls
none answered. Any other, cut before it stated them, whole but never
saying what it used, or not streamed and never answered, is charged
its reservation.

Before each, the lender reads spend-watch's word,
`spend-watch/budgets.json` in the account's runtime folder. Where it
is missing, unreadable, written more than 15 minutes ago or more than
a minute ahead, or says nothing of the budget, spend-watch is silent
and every model is refused 503. Where any entry of the budget's name
is marked `undeclared`, one it has seen spent but was never told of,
so with no allowance to keep it, every model is refused 503 too: a
marker of any value but `false` or `null` counts, so one that can't
be read refuses that budget alone. Where it says an allowance of any
entry of the budget's is refused, spent to its `allowance`, or as a
`share` used whole, the lend is refused 429.

### The Forge

A machine made by a lender signs its commits and pushes its branches
through the lender's forge, so no key or token of the lender's ever
crosses to it. A budget in the lend file may say `"kind": "forge"`
(else `"models"`), and a `vms` entry may name `also`, the budgets
beside its own `budget` its machines may ask by name, as a forge beside
its models; a lend naming any other is refused 403 as before, and one
naming none goes through `budget`. Every budget's requests count
against the one `requests_a_day`. A forge's lend is carried as a
model's is, with one header more, `mycelium-borrower`, naming the
machine by its link, never by what it said: a borrower hands on no
header of that name, since only `content-type`, `anthropic-version`,
`anthropic-beta` and `accept` are handed on. Its line in the log says
`"service": "forge"` and no model.

`mycelium forge serve --listen PATH --key PUB --agent SOCKET --repo
NAME=PATH... --branch PREFIX... --folder PATH` serves it, one request
a connection, each named by `mycelium-borrower` (letters, digits and
`-`, at most 64) once, or refused 400. A connection that fails as it
is taken is passed over, so one never ends the forge, though a minute
of failing with none taken ends it, for its service manager to start
afresh; a run of failures is said once as it begins. It won't start
unless each `PREFIX` ends in `/`, so `agents/` never allows
`agents-of-another`, and the folder and each repository, a clone the
forge keeps for itself, are named from the root. It answers only
`POST /push`, refusing anything else 404, a body sent in chunks 501
and a request that isn't HTTP 400. There is no way to have it sign
anything but the commits it pushes, so it is never a signer for hire.

`POST /push` takes `{"cell", "repo", "branch", "bundle"}`: a
repository by a `NAME` it was started with, else 404; a branch that
begins with a `PREFIX`, is longer than it, and is a plain name, else
403; and a git bundle whose refs name one commit, version 2 or 3 and
SHA-1, in base64, else 400, each refused before git is asked; a
commit named in capitals is taken as git names it. One push at a
time holds the forge's turn, from its fetch until it is tidied, so two
never share a clone's refs at once; one waiting says so each minute
as any does. The forge holds at most 8 pushes, the one pushing and
those waiting, refusing another 503, and tidying gives each ref it
lets go 30 seconds, so a git that hangs as it tidies ends there. It
fetches the repository's `origin`, then the bundle,
kept for its account alone in `--folder`, to a ref below
`refs/mycelium-forge/MACHINE/`, and signs each commit of it the origin
doesn't hold, oldest first, each pointing at its parents as signed: at
most 500, else it is refused, each at most 1 MiB, of SHA-1 ids and
saying who committed it, any signature it came with dropped. Each is
signed by `ssh-keygen -Y sign -n git` with the key at `PUB`, whose
private half only the agent at `SOCKET` holds, run with no environment
but that agent, within 30 seconds. It then pushes the signed head to
the branch on `origin`, never forced, with the repository's own hooks,
fetching within 10 minutes and pushing within 45; the bundle and its
refs are let go however it ends, and a borrower that stops reading
lets the push go. A bundle whose head isn't a commit, such as a tag's,
is refused before anything is signed. Commits signed for a push that
is then refused stay in the forge's clone, named by no ref, until git
prunes them; they never leave it, since a signed bundle goes back only
with a push that went.

It answers in chunks, a JSON line each: `{"waiting": {"seconds"}}`
each minute while it goes, then `{"pushed": {"head", "commits",
"signed", "bundle"}}`, the branch's head as signed, the commits it
signed newest first, a map of each commit as it came to it as signed,
and a bundle in base64 of the signed commits past the borrower's head,
none where nothing needed signing; or `{"refused": {"why"}}`. Each
push is a `mycelium-forge:` line on its error output, of its `time`,
`vm`, `cell`, `service` (`push`), `outcome`, `repo`, `branch` and
`head`, and, once pushed, the head `pushed`, its `commits` and what
was `signed`.

On the borrowing machine, `mycelium forge push --repo NAME --branch
BRANCH [--base REF] [--head REF]` bundles what `--head` holds past
`--base`, naming the commit `--head` names by a ref below
`refs/mycelium-bundled/` while it bundles, since git bundles only what
a ref names, and letting it go after. It prints each line the forge
answers, and ends 0 only once the branch was pushed. It then takes the
signed commits back and moves the local branch `--head` named to the
signed head, unless it moved since; the signed commits hold the same
trees, so nothing checked out changes. It asks this machine's node for
a lend of the `forge` budget, or the one `--budget` names.

### The Worker Socket

A worker machine's sessions run as an account of their own, which
may not write the mesh's folders, since a file there could say
anything as anyone. A node given `--worker-socket PATH` and
`--worker-uid UID` takes them on a socket of its own instead, in a
folder only the node's account or the system's may change, made 0755
if it isn't there. It answers only a process the kernel names as of
account UID, refusing any other with one `{"Err": ...}` line, and one
the kernel names no process for the same way: it says 0 of a client
the node's process namespace can't see, and every such client would
be one process to the node, which gives a watch to the process
holding its session and finds a hold by the process below it. The
main socket answers none of these asks. A worker socket that can't be
put in place, as where its folder can't be made, another account may
change it, or the socket can't be bound in it, is said on the node's
standard error with what to do, and the node binds nothing there and
runs on without it: its own sessions still reach it, and only the
workers' can't, until the node starts again with its folder in
place. The folder is the machine's to make before the node starts,
as a system's boot makes its runtime folders before any account's
services, so the node doesn't try again.

Where UID is the node's own account, every program it holds is told
the socket in `MYCELIUM_WORKER_SOCKET`, which the harness speaks
through. Where it is another, or the node serves no worker socket,
none is told, and any the node's own environment names is taken
away, since no socket there would answer them.

A connection opens with `{"Presence": {"presence": {...}}}`, the
presence as the harness writes its file, answered `{"Ok":
"Present"}`, or `{"Ok": {"Present": {"uncounted"}}}` where it
lists groups that don't count (see the watch below), or `{"Err":
"why"}`, which closes it. The node keeps the
presence as its own, owned by its own process, without `owner`,
`machine`, `unreachableSince`, `heldAs`, `startedByAs` or `wake`, and
with `wake` naming the wake file of the one hold the kernel shows the
connection's process below here, where it shows one, so the session
is listed as held there and a node that relayed its start finds its
starter. A presence's own `wake` is never taken, since the presence
proves nothing. It lets the presence go as the connection closes,
unless the connection's process ran below a hold the node still
keeps, as found when it last presented: a hold starts its program
again in place, as the same session on a new connection, so there the
presence stands, and the leases the node wrote for it (below), until
a process below that hold presents or the hold ends or parks, since a
parked hold runs no program to start again. The same session
presenting there takes both over as they stand, its leases reading as
they did until it says its own; another session presenting there ends
them, whether or not its own presence is then taken; and the hold's
end or its park, which the node looks for as what it holds changes
and each minute, lets them go, though a look that can't read what is
held ends nothing. No timer does. A park lets go only what says
nothing of it: where the session's last presence said `state:
"parked"` and no `ended`, the node keeps that presence while the hold
stays parked, so the session reads as parked here, there to be woken,
rather than as ended. Its leases go, since nothing of it runs. Where
the node's reading of the presences holds none of the session and
didn't read every file there was, it says nothing of the session's
last word: the presence stands as it is, its leases with it, for the
next look to judge. The
program the hold wakes, presenting that session, takes the presence
over as it stands; another session presenting there, the hold's end,
or an end asked of it, whose mark names no program while it is
parked, lets it go. The node writes which session it keeps so beside
the hold, as `<id>.kept` in its own folder of holds: a plain file of
its own account's alone, so written through no link and waited on in
no pipe's place. One that names the session already, read as a plain
file and through no link, is left; whatever else stood there is taken
away first, never written through, and the mark made anew. Where that
can't be taken away, as a folder that holds something, or the mark
can't be made after, the presence is not kept, going as its hold
parks, and the log says why. It
takes the mark away once the presence the woken program says is kept,
or that program's hold of the session ends, or the presence is let
go: a node started after it
says each presence so marked again as its own, where it still says
parked, names that hold's wake and was written in this boot, and
holds it the same way. It does
so by the mark alone: a park that names the hold's wake with no mark
beside the hold is none the node kept, and no node takes it up, as
one a node that ended before marking it left. The program its hold
wakes is that session still: a park of the very session it presents,
written in this boot, its writer ended, is judged by the store's
rule of when a park gives way to a presence said from below the hold
it names, below, and is refused in that rule's words otherwise,
where a park of another session or machine holds its names as
before. Nothing but that program's presence, or the machine starting
again, lets such a park go. A machine started again has lost its
holds and their marks with its runtime folder, and kept the
presences: a park written in an earlier boot has no hold left to
wake it, so it is no park. It holds no name against another session,
and whichever worker presents its session next, below any hold or
none, is that session, as with one that ended. Where a mark outlived
the machine's start, as where the folder of holds is no runtime
folder, the node takes that mark away and says no such park again.
A node of a build before this one refuses a park whose owner runs
no more while its file stands, to its own session and to every
session that lists its address, whatever boot wrote it and whether
a mark names it. So before a room is rolled back to one, its node
is stopped and each such park is removed by what its own file says,
not by the marks, which a restart loses and a held program of the
node's account could have laid: each plain file of the presence
folder, through no link, that names no `machine`, says `state`
`parked` and a `wake` in the folder of holds, and names an `owner`
that is of another boot than this one, or whose process, by its
number and when it began, is the stopped node's or has ended, as
below. A file that names a `machine` is another machine's session
and one that names no `owner` is no node's park: both are left. The
step is a room's, where a fence passes a session no wake to name, so
every park that names one there is a node's. On a machine that also
holds a program that writes its own presence, that program's park
reads the same and an older build wakes it as it always did, so
there only the parks the `.kept` files name are removed so, before
the marks are. The `.kept` files are removed after, since an
older build leaves them for the next that reads them.
While the node that kept one is still ending, the mark waits for the
next look or presence, as does one whose presence a reading may have
left unread; where the store refuses the presence for good as
another's, or it says no park for that hold, or a reading of every
presence file there was holds none of it, the mark is taken away. A
process below
another hold, or below none, neither ends what stands nor may be that
session while its park is this boot's, and a watch of a session that
only stands is refused. One
that closes while another connection from its hold still holds a
session is let go, since a program a session starts by hand is none
its hold starts again; the node can't tell which of the two is the
hold's own, so where both close it is the last that stands. One below
no hold is let go too, and so is one whose hold was asked to end:
whoever ends a hold marks the program it runs before that program is
told to go, the holder leaves that mark until its record has gone,
and a hold so marked starts nothing again, so what stands for one is
let go as the node next looks at its holds. A holder ended by a
signal of its own is marked by nobody, and what stands for it goes
with its record. A presence is below a hold only while its
connection's process is the one that connected: the node reads when
that process began as it connects, and where it read nothing then,
or the number is another process's since, the presence is below
none, so it names no hold, neither is that session again nor ends
what stands, and stands for none as it closes. Where the machine
doesn't tell when a process began, as on a Mac, the number is taken
at its word. The node's log says that a presence stands, and that
one which stood is let go as another session presents, each once a
minute at most, whatever the sessions, and counts the rest; one let
go as its hold ends or parks is said each time, as is one kept for a
parked hold, once as it is kept and once as a node takes it up. One a
node can't take up yet is said once a minute at most, with the clause
it was refused by; one whose mark is taken away is said once, and so
is what stood in a mark's place as it is taken away for the mark.
Until the node lets it go the session is read as it wrote it, whatever file
stands over the presence, and is no other machine's to take, whether
a file of it reads or not. Only the node's own process knows what it
holds, so a link that runs apart from the node, as one another
machine dialled does, sees no hold and may still write that
machine's presence over it. A file whose owner runs here, a parked
one, one a pi host here woke and another machine's are each read as
they stand. A parked one of this machine's gives way all the same,
where the node holds no presence of the session and the process
that wrote the park has ended, to a presence said from below the
hold it names as its `wake`, and the node's log says so. That is
the rule its store keeps, and a worker's first presence of that very
session reaches it: the park of the session it presents, written
here by a process that lives no more, is no bar to it before the
store is asked (below), so this rule alone says whether one of this
boot gives way; one of an earlier boot stands as no park, and gives
way to any. An empty `wake` is none, and wakes are compared
as written. The writer
has ended once the machine says no process has its number, or that
the one that has it began at another time; one that has exited and
isn't reaped yet is still ending, one the node's account may
not signal may run still, and a park that names no process has no
writer to ask of. Where the machine doesn't tell when a
process began, a process that took the writer's number keeps the
park standing until it ends. A park laid over a presence the node
holds is refused like any other: the presence said then may be its
own writer's last. A presence refused under a file that stands
ends the connection's hold
of the session, as its close would, and the node says so: the file
says the session is another's, so nothing is kept of it, and the
connection's next presence is judged as a first one. The hold is
judged only as a presence comes, so it lasts until the connection's
next one; a client refused so says its presence again later, and
opens its watch again once it is taken. A presence refused for any
other reason, as one whose facts don't read or one the node couldn't
write is, leaves what the connection held, and what is read of it,
as it was.
With no file that reads the session is read as none.
This is for a session that runs fenced, whose harness
keeps its mesh folder in the node's. The harness writes the same file
a moment before the node does, naming its own process as its fence
numbers it, which is none the node sees. Read in between, the session
was ended, and told so to the realm. It
refuses a session, or any address,
that a session living or parked here or elsewhere answers to, and a
session another connection holds; the park of the very session it
presents, of this machine's and of no living process, is the store's
to judge, as above. Later lines on it are another
`Presence`, when it changes, or `{"Send": {"message": {...}}}`, the
message as the harness writes its file, each answered in turn, or
`{"End": {"held"}}`, an end of the hold the session runs in. The
node ends it only where the kernel shows the connection's process
below that hold's program here, refusing any other with `{"Err":
"why"}`, since the presence proves nothing, and answers `{"Ok":
"Ending"}` before it begins, as the person's own end does, its
ending said on the node's log. An end opening a connection is refused.
That process is judged only while it is the one that connected: the
node reads when it started as it takes the connection up and again
once its hold is found, and refuses one whose start differs or
wasn't read, since a process's number is taken again once it ends
and the one that took it may run in another hold. A number taken
again before the node took the connection up is read as the
asker's. Where the node reads no start of a process, as on a Mac,
the number is taken at its word.
`{"EndOwn": {}}` ends whichever hold the kernel shows the connection's
process below here, naming none, since a fenced session isn't told
its hold's id and nothing it said would prove one: answered `{"Ok":
"Ending"}` as `End` is, or `{"Err": "why"}` where the process runs in
no hold here or in more than one, or can't be told from one that took
its number, as `End` judges it, its ending said on the node's log as
by the session in that hold. It may open a connection, as
`mycelium holds self end` asks, so a command the session runs ends the
hold it runs in though it holds no presence, and it ends that
connection either way. A session can't end another's hold by it.
`{"Leases": {"leases": [...]}}` says the leases the session holds,
the whole of them, each as the mesh writes one, on the connection
that holds its presence: after the presence that opens it, an empty
list where it holds none, and again whenever they change. It is
answered `{"Ok": "Leased"}`. The node writes them as the session's
holding, `leases/<session>.json`, which the session's account may
not, as a session of this machine writes its own: `{"session",
"leases"}`, naming no machine, so every link carries them as this
machine's. The session is the one the connection holds, whatever the
leases say, and the node keeps each lease as said, of whatever kind,
vouching for nothing in it. An empty list takes away a holding that
reads as the session's own, so one a node kept before it started
again goes as the session's harness opens its next connection. The
node takes away what it last kept as it lets the session's presence
go, where that still stands as it wrote it: as the connection closes
or what stood past its close ends,
as its hold of the session ends under another's file, and as it comes
to hold another session. One written since by another process is
left. A holding another machine carried here under the session's id
gives way to what the session says here, and is not taken away for
an empty list; a hand's holding, which names the session it is a hand
of, and one naming another session are neither written over nor taken
away, and a hand's is not said so yet. Where `leases/` is closed
([The Store](#the-store)), a file there that reads as no holding
stands for none of these: it is written over, and taken away for an
empty list. At most 256 leases are said,
each an object of at most 4096 bytes as the node writes it, with no
space between its parts, and 65536 bytes in all; a list past that is
refused whole with `{"Err": "why"}` and what was kept stands. So is
one said while the file over the session's presence stands for a
session that is not the node's, as when another process that lives
has taken it, another machine carries it, a holder parked it or a pi
host woke it. A file over it that stands for none, that holds no
presence or that is gone takes nothing from what the node holds of
the session, so its leases are kept: a fenced session's harness
writes that file a moment before the node does, naming its own
process as its fence numbers it. One the node can't open or read
says nothing of whose the session is, so a list said then is refused
too, with why. A list said again as it
was kept writes nothing. A connection's leases are kept anew at most
60 times a minute, and one past that is refused, saying in how many
seconds to say it again. Leases opening a connection, or said on one
whose hold has ended, are refused. They are never read from the
presence, whose own `leases` says something else. A connection that
says none leaves the holding as it stands, so a harness from before
this, which writes the file itself, keeps it. A node from before this
answers `{"Err": "not an ask of the worker socket: ..."}`, which this
one never answers to `{"Leases": {...}}`, whatever its `leases`
holds, so those words tell a harness to go on writing the file.
`{"Tidies": {}}` asks what of the mesh's folder this node tidies,
on the connection that holds its presence: answered `{"Ok":
{"Tidies": {"kinds": ["messages", "markers", "staged"]}}}`, each a
kind of file the node's hourly tidy clears as a harness's sweep
does: the messages, the read markers and the staged writes. The
kinds are those the node's store says its tidy clears, so a store
that tidies nothing answers `{"kinds": []}`. The answer names no
folder: it is of the mesh folder the node was started on, and says
nothing of any a harness writes itself, which that harness goes on
sweeping whatever is answered. The ask names nothing either, and
one that names anything is refused. The kinds say what the tidy
tries each hour, not that the last one went through.
A harness leaves a kind to the node only on an `Ok` that names it,
and sweeps every other itself; on any other answer, or on none, it
sweeps them all. The answer holds for that connection alone, so a
harness asks again on the next, where the node may be another. One
opening a connection is refused. A node from before this, which may
tidy none of them, answers `{"Err": "not an ask of the worker
socket: ..."}`, which this one never answers to `{"Tidies": {}}`,
so on those words a harness sweeps them all.
`{"AgainOwn": {"command": [<program>, <argument>...], "at_once"?:
<bool>}}` names the command the hold its asker runs in, found as
`EndOwn` finds it, starts with next, as its
program writes `<id>.again` where it may write in the held folder,
which a worker's session may not: answered `{"Ok": {"Named": {"held":
"<id>"}}}`, or `{"Err": "why"}` where the process runs in no hold
here or in more than one, the command names no program, is over 64
words or 8 KiB in all or holds a NUL, the ask holds a field it
doesn't know, or the file can't be written. Any process below the
hold's program may ask, as any may end it, and the one judged is the
one that connected: where the node can't read when it started, as on
a Mac, or reads another start once its hold is found, it names none.
It is written whole as the program's own word, so a command named in
`<id>.next` still wins, and it starts through the hold's launcher as
that hold's command does. It is refused where the node's sessions
run as its own account: a hold of pi there starts within no more
than the word that has pi fence itself, which fences no other
command, and its program may write `<id>.again` itself. And it is
refused of any hold but one this node said it started in the agent
fence, by its own word in `<id>.fenced`: a hold it said no fence of
may be one a terminal started with no launcher, and one it says is
strict may have been started looser, its session saying strict
since, so a command named for either could start within less than
the hold's session runs in. And it is refused unless the command is
pi reopening a session and nothing more: `pi`, named bare,
`--session` and the session's bare id, of letters, digits, `-` and
`_` and opening with no `-`, then any number of `--model`,
`--models`, `--provider` and `--thinking`, each with one word: a
name of letters, digits and `._-/:` that opens with none of `-`,
`/` and `.` and holds neither `..` nor `//`, or after `--models`
such names parted by `,`, each of which may hold `*`. What the
hold starts within was chosen for pi, and the node can't hold the
asker to the hold's own pi, so a named `sh -c`, an `env` before it,
pi by a path, a session by its log's path, a prompt, `-e` and `-a`
are each refused, whatever the hold's record says it runs: a
sprout's or a harness's spawn opens with `sh` or `env`. Which
session and which model it names are its asker's choice: the node
holds neither to the hold's own.
With `at_once`, the hold's wake is written too, so its program's
next exit as parked starts it again at once: whole, as
`{"named":"own"}`, which no other writer leaves, unless a wake
stands already, which is left as it is, another's. That wake stands
until then, whatever is named after, or until it is taken back. A
session that names itself so exits as parked. One that a terminate
signal ends first, or that exits with a code that neither parks nor
says it quit unasked, ends its hold with the command never started;
one its holder starts again by itself, having quit unasked or lost
its host (see A Held Session), starts as what it named. A naming
that fails leaves none half made: before its again file is in place
an earlier naming stands as it was answered, and after, where its
wake can't be written, the whole is taken back, the earlier one
being written over by then. It is a connection's first and only
ask, refused after a presence, its naming said on the node's log,
as one that failed is. `mycelium holds self again -- <program>
<argument>...` asks it of the worker socket its shell was
told, with `--at-once` for `at_once`, and prints the answer; told no
worker socket it names nothing and says to use `holds <id> again`.
`{"UnnameOwn": {}}` takes back what `AgainOwn` named for the hold
its asker runs in, found and judged as `AgainOwn` finds and judges
its asker: `<id>.again` is taken away, and with it `<id>.wake`
where it holds what an `AgainOwn` with `at_once` wrote,
`{"named":"own"}`, so the program's next exit ends or parks as it
would have had it named nothing. A seat whose quit failed
after it named itself asks it, since its run goes on, of the worker
socket itself: no command asks it yet. A wake another wrote, a
steer's or a naming's from outside, a program's own word that it
parks and a command named in `<id>.next` are left. It is answered
`{"Ok": {"Unnamed": {"held": "<id>"}}}` whether or not anything was
named, or `{"Err": "why"}` where the process runs in no hold here
or in more than one, can't be told from one that took its number,
or a file can't be taken away.
Taking back loosens nothing, so it is asked of a hold this node says
is strict too, which may have been named while it was looser. A hold
it said no fence of is named none this way, and its program may
write `<id>.again` itself, so none is taken back for it; nor where
the node's sessions run as its own account. It is a connection's
first and only ask, refused after a presence, and the node's log
says which of the two went. A node from before this answers it
`{"Err": "not an ask of the worker socket: ..."}`.
`{"ParkOwn": {}}` marks the hold its asker runs in as parked, found
as `EndOwn` finds it and naming none: the node writes `<id>.parked`
(see A Held Session), empty, as a program writes it just before it
quits to park, so the holder keeps that run parked however it ends.
A room's session asks it because it can't write the file: the folder
of holds is its node's alone, and one a session's account could
write would let any session of that account mark any hold. It is
answered `{"Ok": "Parked"}`, also where the mark stands already, or
`{"Err": "why"}` where the process runs in no hold here or in more
than one, can't be told from one that took its number, or the mark
can't be written: a link in its place isn't followed. It may open a
connection, which it then ends, or be asked on the one that holds a
presence, which goes on after, and the node's log says which hold
was marked. Nothing takes the mark back but the holder, once that
run has ended: a seat whose quit then fails stays marked until its
program next ends. `MYCELIUM_PARKED` is told as before, for a
program that may write there. A node from before this answers it
`{"Err": "not an ask of the worker socket: ..."}`.
`{"Cells": {}}`, a connection's first and only ask, reads this
machine's cells for a process the kernel shows below a hold here,
as `mycelium cells` reads them where the session has no node socket:
`{"Ok": {"Cells": {"realm", "sessions", "machines"}}}`, the node's
realm and its records of the sessions on this machine and of this
machine alone, as the daemon interface lists them, with no team, which
would name sessions elsewhere. It names nothing, and one naming
anything is refused, as is a process below no hold here. The node's log
says which hold read them, never what they held. Asked after a
presence, it is refused. `mycelium cells` refuses a read whose realm
isn't the one it asked of, and, where it reads no more than these, says
a machine named there as its cell, since no socket answers more.

`{"Hyphae": {}}`, a connection's first and only ask, reads the quests
this node's store holds ([Hyphae](#hyphae)) for a session that has no
node socket to ask them of. It is answered
`{"Ok": {"Hyphae": {"records", "more"}}}`, a page of the index: each
record as the daemon interface lists it, the first by id, and how
many more follow them. A page holds at most 1,024 records and 1 MiB
of them, whole records only, and the next is asked for from after the
last id it held, `{"Hyphae": {"after": "QEST-20261116-KESTRL"}}`.
`{"Hyphae": {"quest": id}}` is answered `{"Ok": {"Hypha": {"record"}}}`,
that quest's record alone, and
`{"Hyphae": {"quest": id, "document": name}}` with the document beside
it, `{"Ok": {"Hypha": {"record", "document"}}}`, on every term the node
sends one on ([One Document of a Quest](#one-document-of-a-quest)),
its log naming the asker as the worker's session in its hold. An ask
naming anything else, a document with no quest, or a quest beside
`after` is refused, as is one asked after a presence. Nothing asked
so starts, ends or steers anything.

Who asks is no word of the ask's. It is the process the kernel names
at the connection's other end, held to the hold this node started it
in and to the fence this node said it started that hold in, judged as
a read of the realm is, below, before the node looks at its store or
reads what was asked. That is all a room's session is proved to be,
and on it a session in a fenced hold reads every quest its node's
store holds, the one it works on or not, a document of each on the
terms above. A strict hold, which reads strangers' text, reads no
quest: what it reads a stranger may be told. A hold is judged as its
ask is taken and not again before the answer, since what it is
answered then it could have asked a moment sooner.

A record the index doesn't hold is refused as
`this node's index holds no such quest`, the index's word and not the
store's, which may hold one made since the last look or one the index
never holds; the ask for a document of it says which. While no look
at the store has ended, the index, a record and a document are
refused as
`this node hasn't read its quest store yet; ask again`, and where the
last look couldn't read it, as
`this node can't read its quest store now; ask again`, whatever an
earlier look found: never answered as a store that holds none, nor
with what it held before. Why it can't goes to the node's log alone.
A quest whose folder the last look left out for a fault of the disk
under it ([Hyphae](#hyphae)) is refused in those last words too, its
record and a document of it alike, since nothing then says whether
the store holds it.

A node that hangs from a machine (`--lends-from`), as a room's does,
holds the quests its room was given and no others. A quest its index
doesn't hold, or a document of one, it asks of that machine over the
link the machine dialled (the `Hypha` frame of [A Link](#a-link)), for
the worker's session in its hold, and answers as that machine answered:
which quests it answers this room for is that machine's to say, by its
own record of what it gave the room, and no word of the room's. Only a
record under the quest's own key is taken. A hold is judged first, as
above, so a strict hold asks no machine anything, and a node that can't
read its own store asks none either, nor does one for a quest whose
folder its last look left out. Only what that machine could answer is
asked for: a quest by an id shaped as one (`QEST-`, a date and six
letters or digits), and a document as `README.md`, `JOURNEY.md` or a
plainly named `.md` file in a folder of documents; any other name is
refused here. It is the index that is looked in, so a quest the store
holds and the index doesn't yet is asked of that machine too, and the
store's own answer for a document of one, above, is a room's only for a
folder named as no quest's id is. What that machine refuses, and what
this node or its link refuses for it, as where no link reaches it, it
doesn't answer in ninety seconds, or its link here is older than a
quest's ask, is said after `this node's index holds no <id>, so it asked
<machine>, the machine it hangs from:`. Two quests are asked of it at
once, as many as its link answers at once; an ask past them waits its
turn here for ten seconds, in the order it came, and is then refused as
one to `ask again`. The log says which hold read which quest of that
machine once it has answered, and of one it refused only that a quest
was asked for and refused, since its asker made the name. A reader waits
on such an ask longer than on one its own node answers: past the ten
seconds and the ninety the node waits. A node that hangs from no machine
refuses as before, unless it is a room that a link reaches, below.

Where that machine can't be asked, a room's node asks the machines
beside it too: those a link here reaches which its own record says
were given the quest (`siblings/<machine>/<quest>/given` of
[A Shared Quest](#a-shared-quest), the word of the machine that made
the room), eight at most, the first by name, and no other. Any machine
a room links could answer a record for a quest it was never given, so
while the maker's word can be had none is asked on its own, and a
record that can't be looked at names none, which the log says. They
are asked all at once, in the asking session's one turn: as soon as
the machine the node hangs from is known to say nothing of the quest,
and after ten seconds where it has said nothing at all. It says
nothing of the quest where no link reaches it, its link drops, it or
its link refuses as one that can't answer now and says to `ask again`,
its link here is too old to carry a quest's ask or asks it none since
nothing proves it, or it answers no quest at all: its own mycelium
is too old to answer one, or its end holds no node to answer by. A
node knows those two by the words their refusals end in,
`is too old to answer a quest asked of it` and
`answers no quest over this link`, the second written by the other
machine's build, so neither is reworded without the other end's read.
What that machine answers or refuses of the
quest is taken where it comes before theirs, or by when theirs is
looked at. Once they are asked, the first of them to answer the
quest's own record is taken, though that machine might yet have said
otherwise, and the log says whose record was read. What a machine
beside answers is its own copy of the quest, as that room holds it,
which may hold what that room wrote and the machine that made both
never took.
One that refuses ends nothing, and none is waited on past the ninety
seconds the ask began with. Where none answers, the refusal above
ends
`; and none of the machines beside it that its record says were given
the quest too answered for it:` and their names, each with why it
answered nothing, two hundred letters of it at most. A room is told
who else was given the quests it is served itself and, of those it
reaches and isn't served, the first 256 by id
([A Shared Quest](#a-shared-quest)). So this reads a quest the room
was given whose files haven't come or can't be read, and a quest
under one it was given, from the room that holds it. A machine that
only reaches a quest holds none of it and is never asked. A room
answers one beside it over a link that came in by that room's own
key, or one it dialled itself by a line of its SSH file
([A Link](#a-link), `Hypha`), so of two rooms each answers the other,
whichever of them dialled.

A room whose record names no machine for the quest that a link here
reaches asks the machines beside it all the same where the machine it
hangs from was asked nothing: no link reaches it, as while it sleeps,
is held off, was never heard or redials; this machine's own link
refused for it, since nothing proves that link is its, or the link or
that machine's mycelium is too old for a quest's ask; or the node
hangs from none. Only a machine that declares itself a worker does so,
and none while the record of what a machine it links was given can't
be looked at. Each machine a link here reaches but that one is tried
in the order of their names: eight are out at once, the next asked as
one of those answers or refuses, and thirty-two are asked at most, all
within the ninety seconds that began as the machine hung from was
asked. One that says nothing holds one of the eight until then, and
eight that say nothing hold the read; where none answers, the refusal
comes once each machine asked has answered or been waited on, so one
that says nothing holds it until the ninety seconds end. A room that
hangs from none whose record does name machines a link here reaches
for the quest asks those and no other, and it asks for as many quests
at once as any node asks, a read past them refused
`this node is asking the machines beside it for as many quests as it
asks at once; ask again`. Each answers by its own record of what the
machine that made it said this room was given or reaches,
as it answers any room beside it, so a room that never heard its
maker, which keeps no record, reads what the rooms beside it hold for
it. What is read so rests on the word of the room that answers, where
a record's naming it was their maker's: the first to answer the
quest's own record is taken and named as above, and a room a link
proves that answers a quest it was never given is read as any other.
The quest's id and the asking hold reach each machine asked so, and
its log, where a record would have named the few that hold it. This
machine's end of a link asks a quest only over a link a key or a line
of its SSH file proves ([A Link](#a-link), `Hypha`), so an end nothing
proves is asked nothing, and none answers under a name its link's key
or line doesn't hold it to. An end that takes the name of the machine
hung from by no key is asked nothing either, and while its link stands
that machine is one that can't be asked. A machine asked nothing isn't
counted: one this machine's own link refused for, or whose link
dropped before it took the ask; where none answers, the log says how
many. The node knows the first by the refusal's last words
(`so no quest is asked of it`,
`so no quest is asked of it yet; ask again`,
`is too old to carry a quest's ask` and
`is too old to answer a quest asked of it`), which a machine that was
asked could write too: one beside then goes uncounted, and the machine
hung from is read as asked nothing. Where none answers, the refusal
ends
`; nor did any machine beside it that a link here proves answer for
it: <n> asked`, naming none, and
`, <m> of which said to ask again; ask again` after it where any of
them can't answer now; where none was asked the refusal is as it was.
A room that hangs from no machine says
`this node's index holds no <id>, and it hangs from no machine` ahead
of those words, and where none was asked it answers as a node no link
reaches does. Where the machine a room hangs from answers, refuses,
or takes the ask and says nothing, that stands, and no machine beside
hears of the quest but one the record names.

A quest another machine answered says which:
`{"Ok": {"Hypha": {"record", "from"}}}`, `from` the machine's name as
the link that answered knows it, never a word the record carries, and
left out where this node's own index answered. The node remembers the
last 64 quests it read so, each with its record and that machine, and
the index's first page lists them beside what it holds:
`{"Ok": {"Hyphae": {"records", "more", "elsewhere"}}}`, `elsewhere`
each `{"from", "record"}` in the order of their ids, left out where
there is none and on a page asked from after an id. A room's node
knows a quest it doesn't hold only by having read it, so that is all
its list says of one, and it is kept in memory alone: gone as the
node stops. Each is listed as it was last read, from the machine that
answered then: a quest refused since is listed still, so the list
says where a quest was heard of and never that it is answered now.
Past 64 the one read longest ago goes. A record longer than 16 KiB as
written is read by its asker and not remembered, nor what was
remembered of its quest before, and the list says nothing of it. One
the node's own index comes to hold is listed as its own from then on.
These are beside the page's own most, so a first page is at most
about 2 MiB as written: 1 MiB of what the node holds and 64 records
of 16 KiB. `mycelium hyphae list` prints them under the quests the
node holds and the line that says how to ask on, a row each opening
with the machine it was last read from; `hyphae show ID` says
`read from` and that machine on its first line, before any word of
the record, which is that machine's; and `hyphae show ID DOCUMENT`,
which prints the document whole and nothing else, says it in a line
on stderr, and in the refusal where that machine kept the document.
Each name and word is printed escaped, as another machine's, and a
row's words past the machine's name are cut: an id at 64 characters
and a title at 120, which is what a node's own index holds each to,
and a status or priority at 32, the command's own and tighter than
the 64 an index says whole. These are
for a person; a program reads the machine from the JSON, where each
prints the answer as the node gave it and no line more.

What an asker costs the node is bounded as its answer is. The store
is looked at off the node's thread, and two of these asks at once
wait on a look, neither longer than five seconds; one that finds two
waiting is answered with what the look before found. The node's log
says which hold read the index, or which quest's record, never what
either held: a line once a minute, and of one hold at most sixty-four
lines a minute, the next saying only that it read more, since whoever
asks picks the quest a line names.

`{"Wanted": {}}`, a connection's first and only ask, reads what this
machine's cells want of outside sources, as a room's reader asks it
where it has no node socket: `{"Ok": {"Wanted": {"units": [...]}}}`,
each unit of the cover as it is written, and nothing of which cell
wants one, what it waits for, or anything else a presence holds. Only a
node started with `--worker-senses` answers it. That is the word
of whoever wrote the node's start line and of nothing said on the
socket: a node started without it refuses the ask whatever it names, so
a home node, whose worker socket an agent in a fence reaches, never
says what the person's cells want. Where it is answered, it is answered
to any process of the worker's account, in a hold or in none, since a
reader runs in none. So the flag is given only where every session of
that account may know what is read for the others, as on a room, whose
lanes are all the one account. It names nothing, and one naming
anything is refused, as is one asked after a presence. The node's log
says that the cover was read, at most once a minute, never what it
held.

A node started with `--worker-senses` also takes and says what its
cells sense on the worker socket, each ask answered as the node's own
socket answers it ([Receptors](#receptors)), since on a
room neither a reader nor a lane opens that one. A node started
without it refuses the three asks below before anything said is
weighed, as it refuses the cover.

`{"Found": {"source", "lines"}}`, a connection's first ask, says what
a reader found, answered `{"Ok": {"Found": {"moved", "same",
"unwanted", "refused", "why"}}}`. It is taken from any process of the
worker's account, in a hold or in none, by the bounds any saying has
and no others: of `changes` or a source the node's table of senses
says, 1,024 lines a saying, only of units the cover holds, each field
as its source says one. More sayings may
follow on the connection, eight in all, twice what a node holds; a
ninth, or any other ask after the first, is refused and closes it.
What is said this way is the word of the worker's account, which every
lane of a room runs as, and never the source's own. So before the
first such line is read the node marks its tray as one lanes say into,
and from then on every record read, and every unit it tells, carries
`"by": "worker"`, to every reader, whichever saying it holds: how a
record stands, ended or not, is that account's word as much as what a
unit holds, and a sense the node itself refused is marked with the
rest, the mark being the tray's. It rests in `sensed.json` as
`"lanes": true`, and nothing said to the node clears it, so a node
that starts again marks on. It goes only as that file does. Where a
person puts the file away while the node is down, or the node can't
take it up as it starts, what changes held goes with the mark. Where
a build from before the mark is started over the file, it writes the
file again without it, and a newer build then tells what that one
kept unmarked until the worker's account next says what it found:
no sooner than its next reading that holds a line, since a reading
that holds none is never said. A cell told so takes it as a pointer
to read the source by its own reach, never as proof of what the
source holds.

`{"Sensed": {"cell", "after"}}` and `{"SensedWithin": {"cell", "after",
"within"}}`, each a connection's first and only ask, read what the
cell at that address was told, at once or waiting: `{"Ok": {"Sensed":
[...]}}`. Who reads is told by the kernel's word and the node's own
records, never the ask's. The asking process must run in one hold kept
here, whatever fence that hold was started in, and be told from any
that took its number since it connected, so one whose start the node
couldn't read is refused; the session read is the one whose presence
the node stamped with that hold's wake and that goes by the address
asked. Which session a hold runs is that hold's own word, as is the
address its presence goes by, so it reads its own
records of units the table opens to every cell, and of senses refused,
and none of a unit open to some fences only. Any other asker, a reader
in no hold among them, is answered `{"Ok": {"Unheld": why}}` and
nothing of the cell. A wait is held as the node's own socket holds
one, four a session and an hour at most, and ends as its asker hangs
up; one that names no `within` is refused. The node's log says that
the worker's account said what was found, and which hold read, at
most once a minute each, never what either held. It says a read
refused as well, by the hold where the node names one, once a minute
for each of its reasons: that no cell here senses by the address
asked, that one does which the hold isn't known to run, or why no one
hold is named. A wait refused for one of those is said as a read is.
One refused as a wait is said so, by its hold or with why none is
named, and why: that it names no `within`, or that four of its
session's asks wait already. No such line holds a word of the ask.

A room's session reads the realm through the worker socket as well,
since it has no node socket to ask. A connection opening with
`"Sessions"`, `"Machines"`, `"Builders"` or `{"Place": {...}}`, each
the line the node's own socket takes, is answered as that socket
answers it, `{"Ok": {"Sessions": [...]}}` and so on, and takes those
four again until it hangs up. Any other line on it is answered
`{"Err": "not a read of the realm: ..."}`, which closes it. A placement
asked there counts nothing, is kept in no placements log, and is held
to the machines an agent in the hold's fence may run on. A connection
opening with the daemon interface's `hello` speaks that interface for
the kinds `mycelium cells` lists, `team`, `session`, `machine`,
`receptor`, `builder`, `formed` and `woven`, and for `health`, which
says that the node answers and nothing of its sources: any other kind
is refused as unknown, and `steer`, `update` and `carry` are refused.
Nothing asked so starts, ends or steers anything. Asked after a
presence, each is refused.

Who reads is judged as an end is, by the hold the kernel shows the
connection's process below here, never by what it says, and only while
that process is the one that connected: the node reads when it started
as the connection opens and again once all else is judged, and refuses
one whose start differs or can't be read, since a process's number is
taken again once it ends. As the node starts a hold it writes the fence
it started it in to `<id>.fenced` beside the hold's record, `"none"`,
`"fence"` or `"strict"`, and it reads that back only where it is the
node's word alone: where its sessions run as an account of their own,
UID being another than the node's, and the file, the folder of holds
and each folder and link on the way to it from the root belong to the
node's account or one trusted to declare the machine's fences and let
no other account write, but for a folder that keeps each account to
what it made, as `/tmp` does. There a hold started in no fence, or in
the agent fence, reads the realm. A presence sent from a hold that
says its session runs strict, or names a fence the node can't read,
has the node write `"strict"` there; one that says no fence claims
nothing. What the file says only ever tightens, so a hold reads no
looser from then on than any session in it has said, whether or not
that session is still present. As a connection is judged, its owner
and what may write it are read from the file as it is opened to be
read, never from its path before; and each one written first takes
away any other left beside no record, as one written while its hold's
holder went. A strict hold,
which reads strangers'
text; a hold whose fence the node never said, as one held
since before nodes said it; and every hold where sessions run as the
node's own account are refused in one line saying why, `{"Err": "why"}`
or the daemon interface's `refused`, which closes the connection, and
still read their own machine's cells with `Cells`, whose answer says
which it is: `"whole": true` beside the cells where the hold reads the
realm, and `"alone": "why"` where it doesn't; a node from before this
says neither. A hold is judged once, on its connection's first line,
and reads for as long as that connection stays and the file says what
it said then: once a session there has said strict, whether or not its
presence was taken, the connection's next read is refused, a kind it
lists is unknown to it, and a watch it holds is sent each record as
gone and no more. Every fence on a room runs as the one worker account,
so code a strict hold gets a fenced hold's program to run reads as the
fenced hold does. The node's log
says which hold read and what it first asked, why one was refused, and
that a session said strict, each at most once a minute, never what it
held; where the fence's file isn't the node's word alone the log says
which path and how, and the hold is told only that it isn't.

`mycelium sessions`, `machines`, `machines NAME`, `balance`, `place`,
`health` and `cells` ask the worker socket `MYCELIUM_WORKER_SOCKET`
names where
no socket is named with `--socket` and no node's socket is there.
`cells` reads this machine's first, which names the node's realm and
says how far the hold reads, then the realm's where it reads it whole,
failing where that read fails; where it doesn't, it draws this
machine's alone and says why on its standard error. A node that
hasn't answered this machine's whole within four seconds, however
often a little more of its answer came, or that says more than 16 MiB
in one line, or that hangs up before its answer or part way through
it, is told as that, naming the socket, and nothing is drawn; reaching
the socket is held to no time, and the realm's read after it waits
four seconds on each read of the socket, not on the whole. The others
name no realm in what they answer, so they are asked of it only where
`MYCELIUM_REALM`, which the node tells every program it holds, names
the realm asked. Where the node was started before it answered these,
`sessions`, `machines`, `balance`, `place` and `health` each fail
saying to restart it.

Asked there, `health` says only what the node answered. What a node
keeps of each link, how often it dropped in a day, until when it
last stood, why it was refused and what it sent, lies in the node's
own account, which a session on a room is not. So the line says
`"kept": false` and each link as `up`, as `stopped` with since when
and on whose word, or as `down`, one out of reach or one refused,
and says no `ended24h`, `downFor` or `sent`. The asker's own store
is neither read nor made, and this machine is the one `--machine`
names, else the one that account recorded, else the one its system
names. A worker socket named with `--socket` is asked as a node's
own is, with the asker's store read for what it keeps.

A socket standing where the node's own would is no node's where the
asker's own account owns it and the worker socket it is told is
another account's: on a room the node is an account of its own, and
the folder a node's socket is looked for in is one any lane writes
to. Asked of the realm it is held in, a command that asks the worker
socket passes such a socket over for it and says so; it is asked only
where `--socket` names it. What stands there is judged as itself, a
link as its placer's whatever it points at, and a worker socket that
isn't there, as while its node restarts, by its folder's account: so
the command then fails on no node answering, and asks no planted
socket. Where the node and its worker socket are the asker's own
account's, as at home, the node's socket is asked as before. A
command that asks no worker socket asks what stands there still.

`mycelium receptors wants`, `receptors found` and `sensed` ask the
worker socket by the same rule: no socket named, no node's socket
there, and `MYCELIUM_REALM` naming the realm asked. A room's reader
runs in no hold, so its node tells it neither variable and what starts
it names both; one told the socket and not the realm looks for a
node's socket, which a room's worker account has none of, and where
none answers is told that the worker socket wasn't asked and which
realm it was told before it fails. `mycelium hyphae list` and
`hyphae show` ask it by that rule too, a connection an ask, and each
fails saying to restart a node started before it answered them; on a
machine they list the node's `hypha` records, every one in one page
and picked from after an id by the command, and ask its own socket's
`Hypha`. `found` says
eight sayings a connection, the most the socket answers, and what is
left on a fresh one, and gives the node ten seconds to read each
saying whole and ten more to answer it whole, however little of
either moves at a time; an answer is read no further than 1 MiB. A
saying the node didn't read in time is told with how many lines
weren't taken, and no answer is waited for. A reading cut short after
the node
took some of it, or may have, ends 1 and prints no sum. It says how
many lines the node took and what became of them, its refusals with
their reasons; whether the last saying may be taken too; how many
more were not taken, refused whole or never said; and how many were
no JSON or nested too deep, which are never said. A saying may be
taken where it went whole and the node then went, said nothing in
time, said more than an answer runs to, answered with no count, or
said its taking failed part way,
which it says in words that open `what was found couldn't be taken`.
It isn't where the node refused it otherwise or never read it whole;
a refusal the node left behind a saying that broke off is read, and
is the one told. A line that nests its lists and objects deeper than
16 is refused by the command, as none of any source does and a node
reads a saying only so deep, and the rest still go.
Lines taken are told to cells already, and said again they are found
as they were. Where the node wasn't started with `--worker-senses`, or
is from before it took these there, `wants` ends 1, `found` with a
line to say ends 1 and `sensed` ends 69, each saying which; one from
before is told to be restarted, its own words after. A node that
hangs up on the cover, before its answer or part way through it, or
hasn't read the ask whole or answered it whole within four seconds
each, is told as that, and one that says more than 4 MiB in one line
is read no further and told as that; a refusal it left behind an ask
it hung up on is read, and is the one told. `sensed` ends 69 where
its node hangs up on the ask, or hasn't answered whole within four
seconds of when its answer was due, a wait's own seconds counted
first, and 1 where it says more than 16 MiB in one line.

The node writes a message again with only the fields the mesh reads,
keeping it only when its id is of the mesh's shape, names its sender
and was stamped within a minute of the node's clock, its `at` is its
id's time to the millisecond, its sender is one of the presence's
names, and each it goes to is a peer by address or a group of the
mesh's, written as the mesh writes one however the session spelled
it and at most 128 bytes long, a longer one refused naming that
bound, as a longer address is, and at most 64 of them, each once:
any but the machine's, a whole kind named alone (`#quest`, `#repo`,
`#orchestration`, `#peer`), which every group of its kind is within,
or the receptors' network (`#outside` and each source's under it),
where only a receptor speaks. A lane works with cells of other
quests, so it says to their groups as any session does: a root
quest's, which every quest under it hears, and a group of one part
such as `#harness` are reached on purpose. Its intent is none,
`fyi`, `question` or `finding`, so it holds and pivots none; it ends
no hold, invites only to its own quest, the group its `quest`
field's last part names, and withdraws (`supersedes`) only a message
whose id names its own sender, the name it is from. Beside the
fields the mesh reads it keeps one, `omni`, where that is an object
the node writes in 8 KiB or fewer that nests objects and lists no
more than eight deep, itself counted: its harness's own, as a
question to the person carries its record there, in which the node
reads nothing. A name in it that the mesh reads at a message's top,
as `intent`, `re` or `endsHold`, steers, answers and ends nothing,
and who said it is the message's `from`, whatever it names. It is
kept as JSON, its names in the order and its numbers as the node
writes them, and said by a watch as every other field a file adds;
as they do, it stays in its realm, since a flow carries a message's
text alone. An `omni` that is a list, words, a number or a flag, or
past either bound, refuses the message, saying the bound and nothing
it held, and one said as `null` is none, kept by neither its node nor
the home end of its link; a node built before it lets it go unsaid,
so the `Sent` message carries none. The home end of a worker's link
judges it, a whole kind, the receptors' network and what a message
withdraws the same way, and lets go one its node should have
refused, as it comes and before it could wait for its sender's
presence. Its log says why and nothing goes back over the link: a
worker's node built with the rule has refused it to its session
already, and of one that isn't, the session hears nothing of it. A
home end built before it judged `omni` keeps any it is sent, as it
keeps every field a file adds, and what it kept so stays kept and is
passed on as kept. So the bounds hold of every `omni` a home end took
since it was built to judge one, and of none it took before. Only
`omni` is held so: another name a worker's node adds at a message's
top is kept as sent, held to no length until a link's line is. What
the machine's group says it hears, and can answer only by a message of
its own, by address, naming none it answers: one naming what the
machine's group said is the machine's too, and refused. Its `pid` is
the connection's process as this machine's kernel names it, whatever
its id or its own `pid` says: a fenced session numbers its processes
in a namespace of its own, where every lane's harness has the same
number, and a harness takes a message carrying its own number as one
it wrote. A message whose id is said already is refused. So where a
session's harness keeps its mesh folder in the node's and writes its
message there before it sends it, that file stands as the session
wrote it, its `pid` the session's own number for itself, and the
node writes nothing again.
It answers `{"Ok": {"Sent": {...}}}` with the file it kept.

A second connection of the same process may ask `{"Watch":
{"session", "groups"?, "since"?, "recent"?}}` for a session it holds,
answered `{"Ok": "Watching"}`. The same process is one of that
number whose start the node read the same for each as it took its
connection up, so one that took the number since watches nothing;
where it read neither's start, the number alone is the same. It
hears `{"MessagesChanged":
{"messages"}}` then `{"Message": {"message"}}` for each new one, each
in its file's shape, and only those the session hears: what goes to
one of its addresses, to its own quest, to this machine's group, or
to a group its presence lists in `groups`, to one above such a group
or, for a quest, to one its chain names; and what ends a hold
(`endsHold`, answering by `re`) that went to this machine's group,
wherever that answer goes, so the end of a hold said there is heard
as the hold was. Any other answer to what the machine's group said
is heard only where it goes. The first
64 it lists of the mesh's shape count, each of at most 128 bytes and
none a peer's own group or one under it. The presence the node keeps
lists those, each as the mesh writes it, and no others, so a link
carries the session a group's words by the list its watch hears by.
The node's log says how many it lists that don't count, the
machine's own names apart, with the first three, each cut to 40
characters and with why, when that is more than it last said of the
session and it said nothing of it in the last minute. It remembers
the latest 64 sessions it said so of and says no more than 64 such
lines in a minute, so a session it never said so of may go unsaid
until the minute is over, and one past the 64 remembered is said
again when it next lists any. The session
is told at each presence that lists any: its answer is then `{"Ok":
{"Present": {"uncounted": [{"at"?, "group", "why"}], "more"?}}}`,
the first 64 that don't count, in the order listed, and how many
`more` there are where there are more. `at` is where the group
stands in `groups` as the presence said it, counted from nought,
and is what a client finds it by, since two it listed can be told
in the same letters. `group` is the session's own word, for a
person to read: its first 40 characters, or what was listed as
JSON writes it, cut likewise, where that was no word. Nothing has
judged it, so each control and format character in it comes
escaped, as a line of the node's log has them, and a client shows
it quoted, as it would any word of the session's. `why` is one of
`past the first 64`, `longer than 128 bytes`, `a peer's own, which
only its address reaches`, `of no shape the mesh reads` and `not a
word`, for a person to read too; a client matches none of it.
`groups` that are neither a list nor nothing are read as none
listed and told as one entry with no `at`, its `why` `not a list`.
A group told so isn't in the list the session hears by; what is
said to it is still heard where the session hears it another way,
as its own quest or a group above one that counts. The answer
says the whole of it at every presence, whatever was answered
before, so a client tells its session when what it is told
differs from what it last told. A presence whose groups all
count is answered `"Present"` alone, as
it always was, so a client reads `uncounted` as none where the
answer holds none. A node from before this answers `"Present"`
alone whatever is listed, so that word says every group counts
only from a node the client knows tells of those that don't. Each
message is judged by the presence as it stands when the watch
reads the message, so a pivot its orchestrator sends its
orchestration is heard, and a client that changes its groups asks
its watch again with `since` for what came meanwhile. A group
first listed brings what was sent to it within
the hour and held back from this machine, each as a `Message`, an
old hold or pivot among them, which a client judges by its time.
The ask's `groups` narrows them. `recent` counts the latest of
those the watch may hear, after `since` and `groups` have narrowed
them, a thousand when `since` is given and none otherwise, so a
word sent the session while it kept no watch is among them however
many went to others since. An end of a hold the session hears
only by the hold it ends, as one sent to another by address, is
sent beside them and not counted; one that reaches the session
itself counts as any word. `since` keeps those after it, by time
then id, so one the node doesn't hold starts from its time. A
marker newer than a word the session never heard still leaves that
word out, so a client keeps as its marker the newest it heard
itself, never the newest the machine holds. The watch ends at
its next event once the session's presence has, or when the client
says anything more.

A connection may open with
`{"Sprout": {"words", "folder"?, "on"?, "zone"?, "once"?}}`, a
lane sprouted below the hold the kernel shows the connection's
process below here, as `mycelium sprout` asks where no socket is
named with `--socket`, the node's own isn't there and
`MYCELIUM_WORKER_SOCKET` is told; a sprout that names a socket asks
that one alone. It carries
the words, joined by spaces and at most 8 KiB, and at most a folder,
or a room beside this one with a zone and at most a name for its
start, as below; any other field
refuses it, so it names no machine but such a room, and no fence,
model, variable or setting. It is refused where the process runs in no
hold here or in more than one or can't be told from one that took
its number, where the node lists no session or
more than one in that hold, or where the folder, named from the
hold's tree or whole and every link followed, isn't that tree or a
folder within it; none names the tree. Otherwise the node starts a
bare `pi` told those words as a peer's, on this machine, in the
strict fence or on a room its agent fence, as below, through its own
start as any agent's, counted toward the
session in that hold and its quest, waiting for no room, so the
person's stop, agents' limits and the machine's most sessions refuse
it at once. Its holder enters the folder as it was judged, whole and
with no link in it, and refuses one a link took the place of since,
so the asker can't lead it into a tree it doesn't write. It answers
`{"Ok": {"Sprouted": {"machine", "held"}}}`
or `{"Err": "why"}`, one line. Its line in `starts.jsonl` names the
hold it sprouted from as `sprouted_from`, and the node's log says
who asked, in which hold and folder, never the words. The node keeps
that hold's id for as long as the sprout is held too, on a line in a
file named by the sprout's id in `starts.sprouted`, a folder beside
that book: its own, as the book is, and nowhere a held program is
told to write. The file is written once the sprout is held, or at the
next sweep that finds the book naming a held sprout with none or with
another parent, and taken away once nothing of its hold is left. The
node keeps and believes files only in a folder its own account owns
and no other may write in, never through a link to one; where the
folder isn't that, or can't be read, or a sprout can't be kept, the
log says so once, with why, and the book alone names a sprout's
parent until it can. A sprout on a connection holding a presence is
refused.

A sprout begins strict wherever a person's things may be. A room's
image starts no session strict, a lane's level there being its
fence, so on a room a sprout begins in the agent fence instead: a
machine no person works on, whose sessions run as an account of
their own through a launcher it declares for that fence, and whose
agent fence opens no forge and no secret. On every other machine it
is strict, but for a lane begun beside on a machine its maker's
word names, as below. It is the agent fence only from a hold the
node itself
said it started looser than strict, taken as a read of the realm
takes a hold's fence: where sessions run as an account of their own,
from a file that is the node's word alone. A hold said strict, one
whose fence was never said or can't be read, and every hold where
sessions run as the node's own account sprout strict, so no lane is
looser than the one that asked for it.

Where it names `on`, the lane begins on a room beside this one
instead, as `mycelium sprout --on ROOM --in ZONE` asks there: a
machine a link here reaches now, whose record declares it a worker
and a way to cut a tree, and neither this machine nor the one kept
as having made it. One of two words must tell of it besides. Its own
node's, that no person works there. Or the word of the machine that
made this one: it is named among the machines that one said it gave
a quest or that reach one ([A Shared Quest](#a-shared-quest)), under
any quest this machine is served or reaches, and the record this
node keeps of it declares an agent fence with the words that launch
it, opening no forge and no secret, there or on a machine it accepts
more from. The maker's record names none while it was last kept with
a fault. A worker neither word tells of is named by no sprout. Any
other name is refused, saying the first thing the machine named
lacks and the names it could be. A fault reading the maker's record
is said in the node's log, and the asker is told only that it can't
be read now and that asking again reads it again. A hold whose lane
would be strict, as below, is told that alone before any name is
judged, so it learns nothing of the machines here. Every name is
refused
where the record of which machine made this one can't be read; a
machine keeping no such record, as the person's own keeps none, holds
no machine out as that one. Such a sprout names no `folder`, since
the asking hold's tree isn't on that room and a folder named there
could be another session's, and it names a `zone`, a path of plain
parts within the checkout, as a `"Start"` carries one; a `zone` with
no `on` is refused. It may name `once`, its asker's own name for
the start, as a `"Start"` carries one and for as long: asked again
under it by the same cell, the lane that began, landing or landed,
is answered and the room is asked no second; the same name from
another cell is another lane. An ask again is judged as any ask is
before its name is read, so one made while no link reaches the room
is refused as above and joins once a link reaches it again. A lane
that landed is answered under its name for an hour, whether or not
it still runs, so a seat whose lane fell silent learns nothing by
asking again under it: the lane's last words are on its room.
A name of no bytes or past 64, and a
`once` with no `on`, are refused here and no machine is asked.
`mycelium sprout --on` from a worker's session sends the name
`--once` gives it, or a fresh one each ask, which it says before it
asks, and says the name where the ask is refused or no answer
comes, so asking again under it begins nothing twice.
The node asks that room, through the link
reaching it, for the start it would make here: a new `pi` told the
words as a peer's, that may not cost and carries nothing, with the
`zone` and no folder, and `made_by` the asking session's address.
Its command is a sprout's own, word for word, behind the guard that
ends it where it would begin in home, since a room keeps a fence
looser than strict only for a session it can tell. It declares the
agent fence, as a sprout on a room does, and is asked only from a
hold the node itself says it started looser than strict, as above:
from any other its lane would be strict, which no room begins in a
tree it cuts, so it is refused here in a line and no machine is
asked. So this is the first session a
seat's words begin on another room, at that room's fence level. It
is counted and booked here toward that session as an agent's start
placed on another machine is, its line naming the hold it was asked
from as `sprouted_from`. The room asked is the judge, as of any
start a room beside it asks ([A Link](#a-link)): it keeps the agent
fence only over a link its key proved, where no person works on it
or it keeps which machine made it, and its agent fence opens no
forge and no secret, and begins the lane there behind the cut of a
tree of its own for the zone.
A room that misses one of these holds the start in its strict
fence, which begins nothing at home, so the lane, naming no folder,
is refused in a line. A machine named by its maker's word alone,
whose node says a person works there or says neither, judges
nothing of it while its build takes every relay of its link as the
person's, as one from before a worker read its maker's record does
(see The Socket): it begins the lane in the fence the start declares,
counts it toward no cell's starts and charges none there, and books
it as the person's, relayed from this machine where its link's key
proved it. So there every bound on the lane is the asking node's:
that it is strict, declares the agent fence from a hold no
stricter, and is counted here toward the session that asked. What
the lane may open is what that machine's agent fence opens, which
the record kept of it here said was no forge and no secret when it
was named; whether its launcher is sealed and its sessions run as an
account of their own only its node can tell, and this one doesn't
ask. Naming follows the quests the maker told this machine of: a
machine given only quests this one has no part in is not named, and
one lent where a person works that was given such a quest and
declares such a fence is. Where
that room's cut fails, the lane's
command isn't run and it ends with the cut's line its last words, as
any start whose `strict` is set does at home for want of a folder;
where it declares none after all, the lane
would begin in its sessions' home, and its guard ends it there
before `pi` starts, where that home is the `$HOME` its launcher
gives the session, its window saying why. The asker is answered
`Sprouted` once a session of the lane is present on that room, as
the presences its link tells say, busy or idle and in the hold the
room began: within two minutes of the room's answer and three more
for its cut, so in seconds where that room's tree is warm and in
minutes where it is cold. A lane no session of which is present by
then is ended by nothing here: this node sees that room's sessions
only as its link tells them, so one it can't see may live. The room
itself, as any machine a sprout is relayed to, watches each lane a
sprout's command began on it, whoever sprouted it, and ends one
where no session of its hold showed there,
in any state, within ten minutes of its start, its journal saying
once `the lane held as HOLD that MACHINE sprouted here showed no
session within 600s of its start, so` and what came of ending it. A
lane whose program ended by itself is its holder's to let go, and a
node started again watches none it began before. The asker is
refused in one line saying where it started and as which hold,
that no session of it was present within 300 seconds, that it may
yet be, that asking again under its name waits again, and that
`mycelium holds <id> end` ends it, as `EndStarted` below does.
Nothing of it is
kept in
`starts.sprouted` and no sweep here ends it: that room knows nothing
of this one's holds, so it ends by itself, by the person, by the
cell that sprouted it or by that room where no session of it ever
showed, never because the hold it was asked from is gone.

A connection may open with `{"EndStarted": {"held"}}`, the end of
a lane the asker's cell sprouted on a room beside this one, as
`mycelium holds <id> end` asks where no node's own socket is there
and `MYCELIUM_WORKER_SOCKET` is told; any other field refuses it,
and `--tree` is refused by the command, which then asks nothing.
The asker is the session the node lists in the hold the kernel
shows the connection's process below, judged as a sprout's is. The
node ends it only where its own book of starts says the newest
start held as `held` landed on another machine, names that
session's address its starter and names that hold the one it was
sprouted from, as it books a sprout beside: no hold on this
machine, none the person started, none another cell did and none
sprouted from another hold, since an address is what a session
says of itself and the hold is the kernel's word. A cell reopened
in a new hold ends its earlier lanes by its orchestrator's route
or the person. It asks that machine, through the link reaching it, to
end the hold for that cell as the start's starter (`End`, frame
18), and that machine's node ends it only where its own book let
the start go ahead as relayed from this one. It answers
`{"Ok": {"Ended": {"machine", "held", "ending"}}}` as that machine
answered, `ending` being `gently` or `killed`, or `{"Err": "why"}`,
one line. Every hold that is no such start is refused in the same
words, naming the hold as asked, the asker's address and its hold,
so an asker learns nothing of another cell's starts. Of an asker
whose hold and session it could tell, the node's log says who
asked, in which hold, and what came of it. An `EndStarted`
on a connection holding a presence is refused.

Once a hold a sprout came from is gone here, the node ends the hold
sprouted from it, and each sprouted from that in turn, as what is
held changes and each minute after, as the person's own end does.
Ending the session that asked, its quest or its orchestration ends
its hold, so this one rule ends their sprouts too. A sprout's parent
is the one its newest line in the book of starts names, and a hold
whose newest line there is no sprout's isn't one. Only for a hold the
book has no line of is it the one kept in `starts.sprouted`, so a
sprout whose line the book has no more, as where a build from before
let it go for room once 2,048 newer starts were held, or the book held
more past those than it may, still ends with its parent. Anything else in
that folder the node looked at, a name or a line that is no id, a
link, a folder or what isn't a plain file, says nothing and is taken
away, the log naming it. What it couldn't look at, as where it is out
of open files, is left as it is, the log saying why once. Nor is a
hold taken as gone whose record is a file that is there and can't be
read, or is longer than a record is read, or that reads and is held
when the node looks again, as one a fault that has passed kept it
from reading: a sprout of it stands until it is read as gone. A
pipe, a link, a socket or a folder where its record was is no record
of it, and keeps no sprout standing.

A connection may open with `{"Lend": {"quest", "id"}}`, a builder
borrowed of the machine that made this one ([A Worker's
Gate](#a-workers-gate)), as nix-offload asks where the node's own
socket isn't there and `MYCELIUM_WORKER_SOCKET` is told. Any other
field refuses it, so it names no machine, program or folder. It is
refused where the node names no machine it borrows from
(`--lends-from`), where the quest isn't a quest's id or the id isn't
forty lowercase hex digits, where the process runs in no hold here or
in more than one or can't be told from one that took its number,
where the node lists no session or more than one in
that hold, or where that session's presence names another quest.
Otherwise the node asks the machine `--lends-from` names, over the
link it dialled, to start exactly `nix-offload lend QUEST ID`, with
no folder and no carry, and answers as it does, one line:
`{"Ok": {"Started": {"machine", "held", "folder", "attach"}}}`, or
`{"Err": "why"}`, a refusal there in its own words. That machine
judges again whether it lends this worker a builder for that quest.
The node's log says who asked, in which hold, for which quest and
lend. A lend on a connection holding a presence is refused.

A connection may open with `{"Run": {"on", "command"}}`, a command run
on a room beside this one. `mycelium run` asks it where no socket is
named with `--socket`, the node's own isn't there,
`MYCELIUM_WORKER_SOCKET` is told for the realm asked, and the run
needs one machine by name and nothing else, would rather and
tolerates nothing, may not wait, says no time it lasts and names no
folder: `mycelium run --need machine=ROOM -- COMMAND`. Any other run
asks the node's own socket as ever. Any other
field refuses the ask, so it names no folder, quest, fence or need. It
is refused, in one line, with nothing placed or counted and no machine
asked, where the command is empty, or longer than 8 KiB with its words
joined by spaces; where the process runs in no hold here or in more
than one or can't be told from one that took its number; where the
hold is none this node itself says it started looser than strict, as a
sprout beside is judged, which no hold is on a node whose sessions run
as its own account, and such a hold is told nothing of the machines
beside this one; where this machine keeps none as having made it, so
is no room; where the node lists no session or more than one in that
hold; where that session's presence names no quest, or what is no
quest's id; where `on` names this machine, the machine kept as having
made it, or any other that is no room beside this one as a sprout may
name one, above; or where that hold has four runs going on rooms
beside this one, the most a hold has at once, which the refusal names.
A run counts toward the four until it ends or its asker lets go, and
nothing bounds how often a hold asks one. Otherwise the node asks
itself the run, as `"Run"` on its own socket asks one: needing that
machine and nothing else, in no folder, for the quest that session's
presence names, as an agent in the agent fence. So it is placed,
counted and kept in the record of runs as any run is, its `"sessions"`
that session alone, and handed to the link reaching that room, and
nothing runs on this machine or on the one that made it. The quest is
the session's own word, as a lend's is, never the ask's nor pi's
record of the session, and what binds is the room asked: its link's
end runs it, strictly fenced, only where the machine that made that
room said the asking room was given the quest, and refuses it
otherwise in its own words, as a `Failed` after this node said it
runs. So the bound is a room's: a seat on one room runs, strictly
fenced on a room beside it, under any quest its own room was given
that its presence names. It answers as the node's own socket answers a
run: `{"Ok": {"Running": {"machine"}}}`, then each `Ran` a line, the
last ending it, or `{"Err": "why"}`, one line. An asker that hangs up,
or says anything more, stops the run. The node's log says who asked,
in which hold, of which room and for which quest, in a line of its own
beside the line the record of runs keeps, which holds the command as
any run's does. A run on a connection holding a presence is refused.
`mycelium run` asked so prints what the run writes and ends with its
code, or 255, saying why, where the node answered that it took none,
the room ran none, or the node hung up once it said the run began; of
a node from before it took a run there, it says to restart it. Where
the worker socket can't be reached, or hangs up with no answer, it
fails as it does where no node's socket answers.

### A Worker's Gate

A worker may ask one start of the machine that made it: a merge
gate, which checks a commit the worker made against its forge's main
before it is pushed. A node given `--answers-with PROGRAM`, by an
absolute path, and `--answers-for FILE` answers one; with neither, a
worker's start is refused as every other is. `FILE` names a worker
on each line and is read again at each ask, so emptying it or taking
it away stops them all.

The start's command is exactly `nix-offload answer QUEST COMMIT`,
with a quest given to that worker and a commit of forty lowercase hex
digits, no folder and no carry. Two run at once at most, one for each
worker. The node runs `PROGRAM answer QUEST COMMIT` with its own
environment, reading nothing and saying nothing back, and answers
`Started` at once, held as `gate-` and the commit's first twelve
digits; how the run ended goes to the node's log alone. The run
leads a process group of its own, which is killed with it as it ends,
so nothing it started outlives it. It runs for 125 minutes at most,
the two hours the gate's asker waits and the result's crossing: past
that its group is sent `TERM`, and ten seconds on `KILL`, and its
place is free again. Anything else is refused, saying why and a word
for it, such as `unlisted`.

The gate's files are in the quest's scratch, in
`handover/gates/COMMIT/`. Of a worker the node answers, it asks for
`request.json`, at most 16 KiB, and `gate.bundle`, at most 64 MiB,
once the worker says it holds them and only where none is here. Each
is written as a new file, 0600, by a hidden name then a link to its
own, through no link on the way; one already there is never written
over. Nothing else a worker sends is taken but its outbox. The worker
is served `result.json`, and no other file under `gates/`, even asked
by name, so a run's log stays on the machine that ran it.

A worker may also borrow a builder of its own through the machine
that made it, which holds the cloud's keys the worker doesn't: a
lend. A node given `--answers-with` and `--answers-for` lends to the
workers `--lends-for FILE` names, a list of its own read again at
each ask, so a worker may gate without borrowing or borrow without
gating; with no `--lends-for`, a lend is refused as `unlisted`. The
start's command is exactly `nix-offload lend QUEST ID`, with a quest
given to that worker and an id of forty lowercase hex digits, no
folder and no carry; a session on the worker asks it through its
worker socket's `"Lend"`. The node runs `PROGRAM lend QUEST ID WORKER`,
`WORKER` being the name the worker's link is pinned to, never one the
worker gives, so the program knows who borrows. The rest is as a
gate's: two lends at once at most, one for each worker, counted apart
from the gates; `Started` at once, held as `lend-` and the id's first
twelve digits; its group killed as it ends, at 125 minutes at most.
A builder the program lends outlives the run only where the program
hands it to something of its own. The lend's files are in
`handover/lends/ID/`: the node takes `request.json`, at most 16 KiB,
as it takes a gate's request, and nothing else there, and serves the
worker `result.json` and no other file under `lends/`.

A worker's outbox is `handover/outbox/` in a quest's scratch: what a
session there leaves for the machine that gave it the quest, such as
a page or its findings. Of a worker named, one a line, in the node's
`outbox-from`, in its state folder and read again at every ask, the
node asks for each file in it, as it asks for a gate's, and needs no
gate to. A file's name is at most 100 letters, digits, dots, dashes
and underscores, beginning with a letter or a digit, so no folder
and no hidden name; it holds at most 4 MiB. Each lands in
`outbox.from-<worker>/` in the quest's scratch here, a folder never
shared on, whose worker's name is as plain as a file's. It is
written 0600 by a hidden name, then renamed over the copy the worker
sent before, or over a link there, never through it, and asked for
again only once the worker's copy changes. One that changes as it
crosses is asked for again from its start. What comes is held to the
hash the worker said it held as it was asked: one unlike it is
refused, as `hash`, and that copy isn't asked for again till the
worker says it holds another. A quest's outbox takes 64 files at most
here, counting those still crossing: past it no new file is asked
for, though a new copy of one held is, and a hidden name left over an
hour by a killed node is taken away. With no `outbox-from`, or one
naming nobody, a node takes no outbox and says nothing of each, even
pushed; one that won't read takes none and says so once. A worker it
doesn't name is refused, as `unnamed`, and a file past the count as
`many`, each said once a file; a file pushed unasked, as `unasked`,
or of a quest not given, as `not-given`, is said once a link, since
its name is the worker's to choose. A file passed over while its
worker isn't named is asked for at the node's next look once it is.

The outbox here mirrors the worker's copies, so a new copy replaces
the one taken before: a session copies a file out of it to change it.
What a file says is its worker's words, never this node's or a
person's here. A file taken stays beside the quest's record, never in
it, for a session here to read and pass on, and goes with the quest's
scratch when the quest ends.

### A Worker's Secret Ask

A session on a worker can't reach the person's login, which holds
the secrets, so it asks for one as a standing want of kind
`secret-ask` in its presence's `wanting` list, `{"id":
"secret-ask@SINCE", "kind", "since", "said", "asked"}`, its whole ask
as `asked`. A node given `--secret-asks-with JSON`, the words of a
command as a JSON list with the program first, sees such a want in a
presence a link carries from a session running on another machine in
reach, and runs the command once for it. A stub another node relayed,
`relayedFrom` set, is no session to an ask: a stub says no `at`, and a
node lists a presence saying none among no machine's sessions. So it
runs none for a stub, a stub lowers no ask and says nothing of where
its session is, and the node whose link carries the session's own
presence is the one to ask. A session of the node's own machine is
there to an ask, whatever its presence says of `relayedFrom`. Two
nodes whose
own links both carry a session each run their command once, the
person is asked twice, and the session takes the first answer, so the
command is given to one node of a realm, the one at the login that
holds the secrets. The ask goes on its input
byte for byte, and `--from MACHINE --session ADDRESS` follow its
words, then `--quest ID --quest-title TITLE` where the session's
presence says both. A room, address, quest or title opening with `-`
would read as a flag, so such an ask isn't run, and such a quest isn't
said. The command shows the person the ask and waits for their word,
so the node judges nothing of it.

The first line the command prints, 64 KiB at most, goes back to the
session as `{"act": "answer", "want": "secret-ask@SINCE", "other":
LINE, "from": "machine"}`. Where it can't start, ends having printed
no line, or prints none within an hour, the line is `{"state":
"unasked", "why": WHY}`. The person was shown the machine the ask
came from, so its answer goes only to that machine, into the inbox its
address has there, whoever else goes by the address elsewhere: once no
session goes by it there, carried off or ended, nothing is answered
and the log says where it runs now. The node judges that by the
presence it holds as it steers; the far end writes what it is sent.
An answer its machine can't be given just then, no link reaching it
or its inbox refusing the write, is kept by the node while it runs
and steered again each time the sessions are judged, for an hour at
most, while its session still stands there to take it: out of reach
or parked, or running and wanting it still. Four are kept for a
machine at once, as many as it may have asks before the person; one
more is steered once. One whose session left that machine on a carry
and is said to run nowhere since is held among them and not steered,
since a carry takes no inbox along: by the newest carry of it this
node or that machine's told of, left on from there, not refused, and
ordered no earlier than the want was raised. A carry only ordered
holds none, its session running there still and waiting. One held is
judged again as the sessions are next judged: once its session runs
it goes as any kept does, steered where it runs there again and wants
it still, let go where it landed elsewhere; and when the hour is up
it is steered once more where its session stands there to take it.
Another session come to go by its address there ends one held as it
ends one kept. Where what either told can't be read, one held stays
held and none is newly held by it, the log saying so once. That
machine's node tells that a carry it ordered was left on as its next
minute ends, so an answer given sooner goes as it did before. One
that went to a link and had no answer may
be in its inbox already, so it is not steered again. The log says
once that it can't be answered yet, and then how it ended: answered,
or let go because its session no longer stands there to take it,
another goes by its address there, the hour is up, or a later try
failed another way. What a want past its bound is told is steered
once and not kept. A want the session lowers before its
command has answered, by a presence that no longer holds it or by its
end, sends the command's process group `TERM`, which takes the ask
back, and nothing is answered. A link carries no session of another
machine once it has ended, so a session gone from a machine a link
reaches now has ended.
A machine this node made, has said left since the ask was put, and
shows in its book as let go is dialled by this node no more, so a
session there that is said no more is taken as ended with it: its ask
is taken back the same way, though no link reach the machine to say
so, and the log says its room was let go. The book is read as the
sessions are next judged, a minute at most after the release is
booked, and one that can't be read takes nothing back. A room whose
release failed lives on to its time and may link again: an ask put
after the machine left is such a room's and stands as any other, and
one taken back with its room is asked for again if its session is
heard wanting again.
A session out of reach or parked says nothing of its wants, so its
ask runs on, and a session is heard by its address on its machine, so
one going by that address elsewhere lowers nothing. Five seconds
after its answer or its stop, and
as the node drops it, what is left of the group is sent `KILL`. Each
want runs once for the node's life under each address and machine its
session asks from, however often its presence is said again, but for
one taken back with its room; a session asking again raises a new
want. A room names its own sessions and wants, so one ask a session,
by its address on its machine, and four a machine are before the
person at once, each until its command has gone: a want past either
isn't put, its session is answered `unasked` saying why, the log says
so once, and it is asked for no more, so its session asks with a new
want once it has room. Four such refusals are said for a machine in a
minute, counted from the first, in the log and to their sessions. The
log says once in that minute that the rest wait: they are not refused,
and each look after judges those still wanted again, four more
refused a minute and one put where it has room by then. Where no
session says a word, the judgement of the sessions each minute brings
that look, so the rest are judged within a minute of that minute's
end. One kept out
only by an ask told to stop, as
a want is that its session raises as it lowers its last, waits until
that has gone and is put then. A session is known by its id,
which it keeps where it is carried, whatever address it lands under,
and one saying no id is taken for no other. A node holds one presence
of a session, so it sees it on one machine at a time. Any machine can
say a session of some
id, so one said on another machine than it asked from, the node's own
among them, has moved there only where a carry took it: the newest
carry of it that this node told of, or the node of the machine it
asked from, within the day those are kept, read apart as the machines
are, where that carry took it from the machine it asked from to the
one it is said on, was ordered no earlier than the want was raised,
both by that machine's clock, and is told as left on and not refused.
A link tells no carries to or from a worker or a lent machine, so a
session carried off one is known to have moved only where this node
asked that machine's node to carry it, as the person's one-act carry
does, and kept its line, timed by this node's clock as the answer
came; a carry that machine's own node ordered is not. A run so left is
sent `TERM` as a lowered one is, though no link
reach the machine it asked from to say the session went, as when that
room was let go, since its answer goes only where it was asked from,
so the person is left with one ask for a want, not two. Said
elsewhere by no such carry, a session has not moved, and the ask it
made stands until the machine it asked from says it ended. While the
machine it left is
only out of reach the node still holds its presence there, and
nothing of this is seen until that goes. The node's log says once
which machine it left and which it is said to be on now. The want, if
it still stands, is asked for from where its session runs now, its
command told that machine as `--from`, where a link of this node's
carries it there. Carried behind another node, no link of this
node's carries its own presence, only a stub of it, so its ask is
taken back as one whose session ended is: the log says the ask was
lowered and names no machine, and it isn't asked for from here. An
answer on its way once its session is
seen on another machine is refused, as any for a session no longer
where it asked from, never sent to the address it landed under, and
so is one where another session, by its id, has come to go by the
address on that machine: an answer is for the session that asked. An
inbox is kept by address, though, so a session that takes the asker's
address on its machine reads what lies there unread, whatever a node
checked as it was written, and an answer sent in the 20 seconds a
worker's word of an end is held, its session living that long to
this node, is written there too. The asker's id isn't sent with an
answer for the far end to refuse by: a node older than that word
couldn't refuse by it, and it would keep no line already lying there
from the session that takes the address. What an answer says is thus
open to whichever session next goes by its asker's address on that
machine; keeping it to its asker takes an inbox kept by session, which
is the harness's to make. Its
error output goes
nowhere, and the node's log names who asked, escaped, and how it went,
never what was answered. A session on the node's own machine asks the
person itself, so its want is left alone.

### A Hosted Session's Spawner

A pi host runs many sessions in one process, so its process alone
can't say which of them asked for a run. It starts a pi-spawner for
the commands of each, and says so on a connection of its own:
`{"Spawned": {"pid", "started", "session"}}` names the spawner by
its process and its start, in clock ticks since boot as the kernel's
`stat` counts them, and the session it serves. The node takes it
only where the kernel names the connection's other end as a process
that proves `session` as its host, by its claim at its own start,
and only of that process's own child, named `pi-spawner` by the
kernel and started when it says. It answers `"Spawned"`, or refuses,
saying why there and, once for each reason, in its log. A session is
named in at most 256 bytes. A spawner serves one session, and a
session's spawners are one host's at a time, since a session proves
under one host at a time: once it proves under another, that host's
word is taken, though the first's spawners run on.
Of 4096 kept at most, those ended, or whose host has, are let go
first, and none more is taken until some end.

The node keeps what hosts said only while it runs. A host says each
of its live spawners again every 30 seconds, and saying one again is
answered as the first time was, so a node that restarts knows them
all again within 30 seconds; until then a command below one is told
no session.

The host says it before the spawner runs anything, waiting up to about
four seconds for the answer and then going ahead; a command run meanwhile
is told no session, as is one below a spawner said before its session
proved, until the host says it again. A command below that spawner,
each process between them started no earlier than the one above it,
and the host and the asker unchanged from when the node took their
connections, is then proved as that session. Nothing a command runs
can say it for another: it holds none of the host's connection, which
the host opens closed on exec, and the node knows the speaker from the
kernel, not from what it says. Where the node is older and refuses the
ask, a command is told what such a node tells: the host's session
where the host proves just one, and none where it holds more. A command below
a pi-spawner the host started but the node holds no word for is told
no session, even where the host holds only one, since that spawner
may serve a session gone since. So too is one whose forebears, read
again, no longer reach the host or name the child below it. So a
harness that says no spawners, as one older than this rule, keeps
none of its sessions' work trees where the node takes its host's
word: the node and the harness land together and roll back together.
A
command the host starts as its own
child, as it does once a spawner is lost, runs below no spawner: it
is told the host's session where the host proves just one, and none
where it holds more. A spawner a command starts below a said one
changes nothing: what runs below it is told the said one's session.
Where the node would take no host's word, as below, no spawner is
ever said, so what runs below one is told as the host's own child
is, as before spawners were said.

The node checks for itself that no other process can speak as the
host. It takes the
word only where the kernel lets a process trace no more than its own
descendants, Yama's `ptrace_scope` at 1 or more, since otherwise a
command could write the host's memory and speak as the host;
elsewhere, or where the kernel doesn't say, it refuses every
spawner. For the same reason it takes it only from a host whose
node can't be opened from outside: its command line must give
`--disable-sigusr1` as node's first option, since otherwise any
process of its user may send SIGUSR1 and open node's inspector, and
an option taking a value could take a later one as its own; that
line, read with its quotes and escapes dropped, which only refuses
more, may name neither
`--inspect` in any form nor `--no-disable-sigusr1`, which undoes the
first; and its environment may give no `NODE_OPTIONS` but a blank
one, since `--require` or `--import` there runs code as the host,
nor any `NODE_PATH`, where a require that finds nothing beside it
looks, nor any `NODE_COMPILE_CACHE`, whose compiled code node runs as
the host's modules, nor any `LD_PRELOAD`, `LD_AUDIT` or
`LD_LIBRARY_PATH`, which load a library's code into it as it starts,
or `OPENSSL_CONF` or `OPENSSL_MODULES`, whose configuration has
OpenSSL load a module. Blank or not, each of these is refused, since
node and the loader take a blank path as a folder of its own.
A host whose environment can't be read is refused. The kernel's
word is read again at each proof, so a spawner taken while tracing
was shut proves nothing once it opens, and its commands are told as
the host's own child is.

It rests too on four things the node doesn't prove. It can't tell
the host's own code from code an agent brought into
the host's process, an extension a project carries or a reload onto
another tree among it, which can say any spawner serves any session
the host proves. No fence closes this one today: pi loads a trusted
project's own `.pi/extensions`, and an agent's work tree is writable
to it by design, so an agent that writes an extension there has the
host run it at its next reload or restart. Until a host loads a
project's extensions only from a checkout its sessions can't write,
or loads none, an agent of a trusted project can say any spawner.
And a command that can write the harness's files, the folder node
caches the host's compiled code in, or the host's unit and
environment through the user's service manager, can change the code
a host loads, then end the host, which runs that code when it starts
again and may say any spawner. The host turns that cache on itself,
so it must sit in pi's own state, which the fence keeps read-only,
never in the temporary folder node picks when given none, which a
fenced command can write. So the word proves a session only where
the host's sessions run their commands fenced from the harness, and
the host loads no extension they can write; where either fails, it
tells a command apart from its host only by accident. So too a
command of the same user can open another session's spawner's pipe
again through `/proc/<pid>/fd`, which Yama's scope 1 doesn't stop,
and have it start a command for that session. And a command that
can reach the host's own socket, which joins a terminal to any
conversation the host holds, can type into another session, whose
commands are then that session's. On Linux the fence closes these
last two for a fenced session: it gives the command its own process
namespace, where no spawner's `/proc` shows, and lays an empty
folder over the one holding the host's socket, since a socket in a
read-only folder still connects. A Mac's fence must deny connecting
to that socket for the same.

### The Daemon Interface

A client that opens with `{"id": 1, "ask": "hello"}` speaks version 1
of the daemon interface instead, which every daemon on a machine speaks
alike; any other first line keeps the requests above. Each ask is a JSON
line with the client's `id`, and every answer to it carries that `id`, so
several asks share one connection. A direct answer also carries `took`,
in milliseconds.

| Ask | Answer |
| --- | --- |
| `hello` | `version`, `domain` (`node`), `state` and `kinds`, each with its `live` fields, and those it offers `deep` |
| `get` with `keys` | `records`, those held, in the order asked |
| `list` with `kind`, and `limit` and `fields` | `records`, every one of the kind |
| `watch` with `kind`, and `keys`, `when` and `deep` | `records` whole, then `changed` and `gone` |
| `unwatch` | nothing; the watch with that `id` ends |
| `health` | `state`, and each linked machine and served file, and the lend, as a source; a machine's state is `answering`, `refused` with `why`, or `stopped` with `why`, its provider's words, for one stopped on purpose, which is never read as broken |
| `steer` with `address` and `steer` | `steered` with the `machine` whose session's inbox has it |
| `update` with `machine` | `updated`, the ending its updater said, as `Updated` gives it |
| `carry` with `quest` and `to` | `carried`, where its sessions went, as `mycelium carry` says it |

A record carries `key` (`session:<id>`, `machine:<name>`,
`message:<id>`, `team:<address>`, `network:<name>`, `cell:<name>`,
`unanswered:<id>`, `said:<id>`, `event:<session>:<at>`,
`receptor:<source>`, `builder:<name>`, `forage:<address>`,
`murmur:<cell>:<at>`, `tie:<cell>~<cell>`, `tie:<cell>`,
`ended:<session>`, `hub:<subject>`, `woven:<name>`,
`wanted:<unit>` or `hypha:<id>`), `kind`,
`heard` (milliseconds since the epoch)
and the fields `Sessions`, `Machines` and `Messages` give it. A field
its source named `key`, `kind` or `heard`, such as a
job's own `kind`, is kept under `source` rather than lost beneath the
interface's, beside the record's own `source` where it has one. A
session also says
whether it runs `here`, and how it stands, as `standing`: `running` while
its process runs, here or on a machine heard of this boot; `parked` here,
ended for its holder to start again, its park marked this boot (where
the machine names its boot, a presence naming none counts as this
boot's; where it names none, as a Mac doesn't, its session changed
since the boot began, its record gives no time that can be read, or
the machine can't say when it began); `closed` here,
ended this boot unparked; and no `standing` for one passed over.
Its `told` is a digest of the record without what only an open launcher
shows (its step, usage and times), so a
change whose records carry no new `told` tells a shut one nothing it
reads. The `machine` kind holds every machine of the
realm, this one as its last minute's measure found it, each saying
whether it is `here`. The `message` kind holds each group's latest 100
messages, so a quiet group's last words stay beside a busy one's, and a
message is heard when it was sent and never changes. The node holds
each message's `at` in UTC to the millisecond, as
`2026-11-16T17:00:00.000Z`, whatever offset or precision it came with,
so the order of the words is the order sent; an `at` that is no time
is held as when the node heard it. The `team` kind
holds each orchestrator's team, keyed by its address in upper case,
as is `within`, so a client matches a session's `orchestrated_by`
without regard to case: the living sessions answering to it as
`members`, its `lead` working on its quest,
its `title` as a served `quest` names it (else its lead's), the name it
goes by in the swarm as `swarm` where that quest gives one, the team it
sits `within` by its lead's orchestrator, and `counts` of its members
as `needs-you` (wanting their person), `stuck` (paused or parked),
`moving` and `quiet`. Its `worst` is the worst of its own and of every
team within it. Its `bridges` are repositories another team's sessions
work in too, its `liaisons` its sessions hearing another team's
`orchestration.<address>` group, and `landed` its newest landing. A
session answering to nobody and leading nothing is in no team.

The `network` kind holds each network of the realm, keyed by its name
as the mesh names its group, such as `repo.skiff` or `machines`, made
by the very model `mycelium networks` draws, of the node's teams,
sessions, machines, receptors and builders, with its fields: its
`shape` (`ties`, `orchestration`, `project`, `repository`, `tree`,
`files`, `group`, `machines` or `outside`), the `short` name a person
types, its `title` and `glyph` where something says them, the network
it is `within`, its `cells` and the `machines` they run on, the
machines' own network's `builders` beside its machines, a network of
ties' `bridges`, and `counts` of its sessions as `needs-you`, `stuck`,
`moving`, `quiet` and `dormant`. A network of ties is each `woven`
record two sessions or more of the realm's, dormant ones among them,
are in, named
`ties.<name>` where no other network has that name, holding only
those sessions, each once, in the order woven, and its bridges among
them; a mesh group named `ties.<name>` is a group. A network of ties
is found by its name alone, which is its short name too, so every
place it is drawn gives what finds it; the name after `ties.` is its
strongest cell's, as an orchestration's is its orchestrator's, and
lasts only while that cell carries the most of its talk: what found a
network of ties a moment ago may find none, or another, once the talk
has moved. It is
never found by that alone, nor by its title, which is a project's or
a repository's; its title is the
project holding at least
half its cells, else the repository holding at least half, else the
project holding most where that is two cells or more. It is drawn
first, under `tied by work`, and a realm with no network of ties
draws no such heading. A tree is a
network once two cells or more hold it at once, as each session's
presence lists its `trees` (each `key`, `repo` and a worktree's
`branch` or a snapshot's `commit`), and stays one while any cell
holds it, though the node restarts. Its name is
`tree.<repo>:<branch>`, or `tree.<repo>:<commit>` for a snapshot, the
repository's whole key and the whole commit, read up to the last colon
since a branch holds none; its short name is the repository's last
part and the branch, `<name>@<branch>`, or the commit cut to seven,
saying the owner, `<owner>/<name>@<branch>`, or else the whole key,
where two trees' short names would be one. The machine is no part of
it: cells on two machines holding one branch share one tree. A tree one
cell holds alone, which no two have held at once, is no network, only
among that cell record's `trees`, and a group named as a tree joins
none. A folder is a `files` network the same way, once two cells or
more share it at once, as each session's presence lists its `shares`
(each `key`, what it is `for` and the `folder` its own copy is in), and
stays one while any cell shares it. Each machine keeps its own copy, so
one is known by its key alone, such as `quest:<id>` for a quest's
scratch folder: its name is `files.<key>`, its short name the key, and
its title what more of its cells say it is `for` than say anything
else, or none where two things are said as often or none says. A key
is 3 to 96 letters, digits, colons, dashes and underscores, beginning
with a letter or digit and saying its kind, a colon and what it is of,
as `quest:<id>`, so its short name is never a group's, as no group's
name holds a colon; it is read in lower case, so keys differing only
in case are one folder. `for` and `folder` are drawn on one line: each
control character and line or paragraph separator in them is read as
a space and each mark turning text's direction is dropped. From what
is left, `for` also drops each of Unicode's 66 noncharacters first,
then each character that draws nothing (U+00AD, U+034F, U+115F,
U+1160, U+17B4, U+17B5, U+180B to U+180F, U+200B to U+200D, U+2060
to U+2065, U+206A to U+206F, U+3164, U+FE00 to U+FE0F, U+FEFF,
U+FFA0, U+FFF0 to U+FFFB, U+1BCA0 to U+1BCA3, U+1D173 to U+1D17A and
U+E0000 to U+E0FFF), keeping one selector (U+FE00 to U+FE0F or
U+E0100 to U+E01EF, so no Mongolian one) only where the last
character kept is itself past ASCII and drawn as part of a word (none
a space, here any character Unicode gives White_Space, such as U+00A0
or U+3000, nor a braille blank), so what this pass drops between them
parts nothing, and a joiner (U+200C or U+200D) only between two such,
the first perhaps followed by its selector and the second the very
next character left, so one dropped in this pass after a joiner parts
it, though a direction mark or noncharacter, gone before, doesn't; and at most
three zero-width joiners (U+200D) from the start or from one
character, other than a skin tone or any regional indicator (U+1F1E6
to U+1F1FF, paired as a flag or not), given a cell by unicode-width 0.2.3's
per-character width (most spacing marks are, though none extending a
grapheme, such as U+09BE; no nonspacing mark, conjoining jamo vowel or
final, or selector is) and following no zero-width joiner kept, to the
next, the rest dropped, a non-joiner (U+200C) never counted, nor a
zero-width joiner before a letter (any character Unicode gives
Alphabetic, as in Devanagari's half forms, by the Unicode tables the
node's Rust toolchain carries for `char::is_alphabetic`, which a newer
toolchain may widen), each
judged against what is kept so far; and then is trimmed of such
spaces and braille blanks (U+2800), and cut to its first 120 characters,
then, cut or not, cleaned again, so it ends in no space, no joiner or
non-joiner left joining nothing and no Khmer coeng (U+17D2) with no
letter to subscript;
`folder` is 1 to 1024 bytes. A
`for` said as null or as anything but text is unsaid, and one unsaid,
empty or cleaned to nothing is left out of the cell record. A cell's
first 16 shares are read, those past these bounds are passed over,
and a key said twice is its first; each is among that cell record's
`shares`. A group a presence names
holding a colon joins none, as a folder's name does, so one called
`files`, or under it with no colon, is a group still. Its heading is
`folders`, as a session says it works in one, and nothing asks whether
`mycelium share` keeps the copies alike. The `formed` kind holds each
tree or files network formed, keyed by its name, as the node keeps
them in `formed-<realm>.json` beside `carries.jsonl`: its `name`,
`at`, when the node first saw two cells hold it, and `left`, when it
first saw the last cell gone, or null, each in milliseconds since the
epoch; it is heard at `left`, or else `at`. The node looks each
minute, and as `network`, `cell` or `formed` is asked, so a tree two
cells hold for less than a minute with nobody asking may form no
network. One no cell holds isn't drawn, and fades ten minutes after
`left`, so a cell back within them rejoins it; past
them none serves it, and a cell back alone forms it no more. A watch
of `formed` is told as the node sees one form, be left, be held again
or fade, so within the minute, or at once where a `network` or `cell`
ask saw it. Each node keeps its own, formed as its own
record of the realm holds them; a link doesn't carry them, though a
carried session's cell brings those its trees and shares make. A file
that can't be read forms none. One that doesn't parse is moved aside
as the node starts, as `formed-<realm>.json.bad.<millis>`, so none
is lost under another. One that can't be opened, or moved, is left
as it is and never written, so what forms is kept only while the
node runs. A tree
whose every cell is parked counts them `dormant`, so it draws after
the living ones. A network is heard when the latest of its cells was,
or its team where its cells say nothing. Its records change as the
sessions do, and as a weaving weaves other networks of ties than the one
before it, so a machine come or gone shows with the next of those. Ten
thousand cells, each holding two trees, three in ten of them saying from
1 to 24 subjects and every session woven in a network of ties of
sixteen, make their networks within 32 MB, in time that grows with them.
That took 31.6 MB, and 29.6 MB with none woven: a realm whose every cell
is woven is past the 30 MB the map and the launcher are held to.

The `cell` kind holds each cell of the realm, keyed by its name: a
session's address, a machine's name, or a receptor's source and machine,
such as `slack@kestrel`. Each is the very cell that
`mycelium networks -o json` prints, made by the same model from the
same records as the `network` kind, less its `kind`: its `type`
(`session`, `machine` or `receptor`), and where it says them its
`title`, a session's `id`, `window`, `standing` (`needs-you`, `stuck`,
`moving`, `quiet` or `dormant`), `doing`, `asks`, `asked` (the whole
text its want asks in, where the session says one: its lines and
paragraphs kept, nothing else that steers a terminal, cut past 4096
characters to end in a space and `[...]`), `repo`,
the `subjects` its presence declares (the first 24 strings of at most
120 characters a terminal draws as plain text, a repeat (one whose
lower case matches an earlier one's) passed over like any other entry,
and no accent composed first, so one written as its own mark is a
subject apart, as is one that only looks like another in a different
script; the rest are dropped without a word,
though the session's presence keeps them all), `usage`, the networks it
`leads`, `machine`, `since`, `quest`, `started_by` (the cell its
session's record says a book of starts names, else the orchestrator it
names, each only as an address other than its own) with
`started_by_from` (`book` or `presence`; only `book` is a node's word,
as `presence` is the session's own claim; for a session elsewhere,
`book` is its own machine's node's word as this machine's store keeps
it, which its link writes there, so whatever can write that store can
say it, as it can any presence; a hold two living sessions claim
takes no starter from this node's book, which can't say which of them
it started), `made_by` (who its session's record says asked for its
cell: `{"cell": ADDRESS}`, only as an address other than its own and
said uppercase, where a cell's name and `started_by` are said as
written, so a reader compares them without regard to case, or
`"person"`; the asker's own word as a start's `made_by` is, which
nothing proves and nothing on the record says whose it is, so it is
there to be drawn, apart from `started_by`, and never weighed: a
reader may meet one naming a cell no record is of, one naming a cell
by an address other than its name, which only that cell's session's
`addresses` say, or cells that name each other in a ring of any
length, and is to draw what it can, bound its walk and rest nothing
on it; it is the newest line's for the session's hold, as the book's
starter is, so a hold two living sessions claim names none, and a
session takes the word of whichever hold its presence says it runs
in or that joined it; only the node a start was asked of and the
node it landed on say it, each while its book holds the start's
line, so one left out says only that this node's record names none,
not that nobody asked; it comes to a living cell and leaves one as
`started_by` and `started_by_from` do, each on its own: a person's
start names a maker and no starter, and a starter another machine's
book told stays where this book's maker has gone; so the three are
among the fields that change while a cell lives),
`plan`, `cwd`, the
`trees` it holds, the folders it `shares`, a machine's or a
receptor's `state`, a machine's `busy` and the sessions it `runs`, a
receptor's `counts` and how many units are `wanted` of it, the
`networks` it joined, and a session's `woven`: the name of the network
of ties this node's weaving names it among, as that `woven` record is
keyed, said whether or not a `ties.<name>` network formed of it here,
and left out for a session tied closely to nobody. It moves as the
talk does, so `woven` is among the fields that change while a cell
lives, and a reader keys nothing lasting on it. A session's `quest` is the
quest it works on, a field like any other; a cell is known by its
name alone. A builder is no cell: the machines' network names it among
its `builders`, and it is a `builder` record. A cell is heard when its
session's, machine's or receptor's record was, and its records change
as any of those do, so a machine's measure or a receptor's reading is
sent at once. A watch is sent only the cells that changed, each with
only the fields that moved. A node holds each record of every kind as
the bytes it is sent as, and reads only the fields that moved, so ten
thousand cells make their records within 32 MB while each holds two
trees, three in ten say from 1 to 24 subjects of about 30 characters
each and every session is woven in a network of ties of sixteen, in
time that grows with them. That took 31.6 MB, and 29.6 MB with none
woven: a cell's `woven` and the network of ties it names cost about 200
bytes a cell, which takes a realm whose every cell is woven past the
30 MB the map and the launcher are held to. Each such subject a
cell says adds about 33 bytes to that peak, so 30 MB held about six
a cell on the whole with none woven, and every cell saying 24 took
about 36 MB. A
subject costs about a byte for each of its bytes, so one of 120
characters outside ASCII may cost up to about 480 bytes, and the
cap counts characters, not bytes: ten thousand cells each saying 24
such subjects would spend about 115 MB on them, some 107 MB more than
the same count of 30-character subjects. The `hub` kind holds each
different subject again in records of its own, which these figures
leave out.

The `tie` kind holds who talked with whom in the last day, made from the
messages the node holds: never what a message said, nor its id, only
who sent it, when, its `intent` and its groups. A message ties its
sender to each peer it names (`peer.<address>`) and to the sender of
the message it answers (`re`), where that is held, each once, and no
one to themself; one only to named groups, answering nothing, ties no
one. A cell is named by its session's own address wherever it goes by
another, and otherwise as said, uppercase. A tie is keyed by its two
ends sorted and joined, `tie:<A>~<B>`, which alone names them, so a
cell whose name holds a `~` is no cell: its messages are passed over
and no one is tied to it. A group's name never holds one. A tie
says each end's messages on it in the last hour as `hour` and in the
last day as `today`, in the order of its key, the `intents` and
`groups` its messages had, sorted, and its `strength`, and is heard at
its last message. Each message adds one to the strength, which halves every two
hours, said as it stood when the tie was heard rather than now, so a
tie changes only as its talk does; a reader fades it to now by
2^-((now - heard) / 2 h). A cell that talked or was talked to has a
record of its own, keyed by it, `tie:<A>`, saying every message it
sent in the last `hour` and `today`, to any group, and how many `ties`
it has, heard when it last sent or was talked to. A tie or a cell with
no message in a day is gone. The kind is told as each message comes
and each minute, as a message leaves an hour or a day. Ten thousand
cells with fifty thousand ties make their records within 30 MB, each
held as the bytes it is sent as, in time that grows with them. The
node folds the messages it holds once it lets them go, so a watch
holds it only to take them.

A find ties too. Where what a receptor found moves a record of a cell
([Sensing](#sensing)), the node ties that source's receptor to the
cell: `tie:<CELL>~receptor:<source>@<machine>`. The receptor's end is
its cell's name ([Receptors](#receptors)) under `receptor:`, in lower
case, which no session's address is. The cell's end is the cell as
its ties of talk name it, by its session's own address whichever it
senses by, in capitals, and comes first. A cell whose name isn't 1 to
32 capitals, digits, `-` and `_` is tied so to nothing, and a machine
whose name holds a `~` has no such end. So a reader tells a find's tie
from talk by the key alone. It is apart from [Feeding](#feeding),
where a receptor's node speaks to a cell: that is a message, which
ties the cell to the receptor as talk, named `<SOURCE>@<MACHINE>` as
any sender is, and is woven. So one receptor is `<source>@<machine>`
among the cells, that in capitals at an end of talk, and that under
`receptor:` at the end of a find's tie; a reader joins the three by
dropping `receptor:` and the case.

Such a tie says `hour` and `today` as `[0, fed]`, how often the
receptor's finds fed the cell, the cell's own count left at 0;
`intents` as `["sense"]`, which no message's intent is; `groups` as
none; and `strength`, one for each feeding counted, faded as talk's
is. It is heard at the last feeding and never after now: a feeding
counted by a clock since set back is taken as of now. It holds who,
when and how many, never a unit, a field or a word of what was found,
so a reader of ties learns which cells a source's finds reach, and
when, and nothing of which unit. Where the lanes of a room said what
was found ([The Worker Socket](#the-worker-socket)), every such record
says `"by": "worker"` from then on, as the tray's do: a lane's word,
never the source's own.

One find counts once for a cell however many of its records it moved,
and a cell is counted fed at most once a minute, so no source adds
more to a cell's tie than 1,440 a day. A receptor is tied to at most
128 cells, as many as a cell brings to another machine. Past them a
cell newly fed takes the place of the one fed longest ago, the first
by address of those, only where that one went an hour unfed, and is
otherwise tied to nothing: a cell held keeps its count and its minute
however many cells a find names. The receptor has a record of its
own, `tie:receptor:<source>@<machine>`, saying what it fed the cells
it is tied to in the last `hour` and `today` and how many `ties` it
has, heard at the last feeding of any. A cell's own `tie:<CELL>`
record counts none of it, and no hub is made by it. A tie fed by
nothing in a day is gone, and the receptor's own record with its
last. The kind is told as a feeding counts, too.

These ties are held only while the node runs, as the time of each
feeding counted: within 2.5 MB a source, so within 43 MB for the
seventeen a node takes finds of. A node that starts again says none
until a find next moves a record, and a find that moves nothing ties
nothing. So a receptor tied to no cell fed none since its node
started or in the last day, which is not to say it reads nothing: its
own record's `wanted` ([Receptors](#receptors)) says what cells want
of its source whether or not anything moved. These ties are woven
into no network, since a source that feeds two cells is no talk
between them, and a cell that moves to another machine brings none,
since what fed it was where it was.

The `hub` kind holds, for each subject the realm's cells declare, the
cells a need on it goes to first, keyed `hub:<subject>`, the subject in
lower case. A subject has a hub for every 10 cells declaring it, each
naming at most 5 of them as its `fits`, shared out among its hubs, the
cell heard least lately first: by its own `tie:<cell>` record, its
messages in the last hour and a 24th of the day's, so a cell talking
least has the most room. A cell hubs one subject, the rarest first,
except where too few cells declaring a subject are free: then those
hubbing fewest hub it too, so no subject has fewer hubs than its cells
make. A record says its `subject`, its `hubs`, each `{"hub", "fits"}`,
and the first of them again as `hub` and `fits`, for a reader of one
hub. A hub is made by the node's own count and grants nothing: it is
where a need is sent first, never a cell that may do more. A cell's
subjects are its own word, checked by nobody, so a cell heard least,
new or silent, is among the first made a hub or named a fit of each
subject it says: a router following hubs should trust a hub with no
more of a need than it would trust any cell. Each node names hubs from
the messages and sessions it holds, so two nodes may name different
hubs for a while, and nodes of two versions may keep different
subjects for one cell and name different hubs for one subject. The
kind is told as the sessions change, so a busy hour of talk moves the
hubs with the next change, not a message at a time. Ten thousand cells
as the networks are measured make their hub records within 18.56 MB,
each made as the bytes it is sent as, but ten thousand each saying 24
subjects of 120 characters outside ASCII, by addresses of 32
characters, spend about 556 MB, about 2.3 KB a subject, since a record
holds its subject in several copies. These figures are the making
alone, from the sessions the node holds and the clone of them it reads:
the fold of the ties that tells how much each cell was heard comes
before, outside them. A rebuild holds the previous build's records
while the next is made, beside these. The cost grows with the number
of sessions a node holds, which nothing caps.

The `woven` kind holds who works with whom now, as networks of ties: the
node's `tie` records between two cells, each weighed by its strength
faded to now and a 24th of each of the day's messages on it, so two
cells that talked all day stay woven through an hour's quiet, the day's
messages adding at most the tie's strength again and a tie heard later
than now fading none, and woven by weighted Louvain, each cell moved to
the network it adds most to and each network then parted into the pieces
its ties hold together, level on level until nothing moves. A record is
keyed `woven:<name>` and says its `name`, its `cells`, the most strongly
tied first, and its `bridges`, the cells with a third or more of their
weight tied outside it; it holds two cells or more, and a cell tied to
nobody is in none. A session that arrived from another machine is named
in `cells` and `bridges` by its own address, as its `session` record
says it, though its ties and its `cell` record name the cell it brought:
a reader joins the two by the session's id, which the `cell` record says
as its `id`. A network of ties is named for the cell that carries the
most weight within it, the first of its `cells`, level ones for the
address that comes first: in lower case and of its letters, digits and
dashes alone (`network` where none is left), with `-2`, `-3` and on
where another network of the same weaving took that. Of two that read
alike so, one whose cell's name was of those letters already takes the
name bare, whatever the other weighs, and then the heavier does. Its
record says as its `title` what that cell's own `cell` record does: its
quest's title, else its window's, else what it says it works on, else
the words a cell saying none of them is called by, read from the session
that stands as that cell, the one its `cell` record is of where two go
by one address. It says none where no session the node holds stands as
that cell, as one that has ended and whose day's talk ties it yet.

Every weaving starts from each cell alone and reads only the ties, taken
in their cells' names' order, so the same ties at the same weights weave
the same networks under the same names whatever was woven before, and a
node started anew weaves as one that ran all day does at that moment. So
a network's name says who carries most of its talk now and moves when
another cell comes to, by any margin: a reader keys nothing lasting on
it, nor on a cell's `woven`, and reads a network again by its cells.
Where two cells of a network carry about the same, as two that each talk
with the same others do, one message can change which is ahead, and the
network's name, its `woven:` key, its `ties.` network and each of its
cells' `woven` change with it at the next weaving. Nothing damps that:
it is open. That has a second cost. Where networks are tied to each
other about as closely as a weaving joins them, one cell coming or going
can group every cell otherwise and name every network anew: a ring of
625 level streams of work, sixteen cells each, wove every other cell
among other streams when its first stream ended, when its third did and
when one from within it did, and moved none when its second did. A tie's
weight is faded to the node's own now, so two nodes weave a realm alike
only where they hold the same ties and weave them at the same moment; a
cell level between two networks may fall either way a while apart.

A tie to a receptor weaves nothing. The node weaves of its cells' talk
and of the ties a carried cell brought, neither of which holds a
receptor's, and a weaving passes over any end named as a receptor's is,
so a cell whose own name opened with `receptor:` would be woven in none.
A record is heard when the latest of its cells' ties was. The kind is
made with the `network` and `cell` records, off the node's main thread,
and told as cells come, go, change or arrive from another machine, and
as a weaving weaves other networks than the one before it, not a message
at a time. One weaving serves the `network`, `cell` and `woven` records
made within five seconds of it while every cell goes by the names it
did, so a session's beat weaves nothing anew, and the next is woven when
one of those is asked for after that, never by the talk itself. A cell's
`woven`, its `networks` and the `woven` and `network` records they name
are read by three watches, so a weaving that moved tells those watching:
the networks and the networks of ties always, and the cells only where a
cell is woven in another network or in none, or its network goes by
another name. A cell's record says nothing of the order a network's
cells stand in or of its bridges, which move with every few messages, so
a weaving that moved only those leaves the watches of cells asleep. Each
watch told then reads the weaving that stands, and each such weaving
costs it one more making of its records: the watch whose own asking wove
it is told too, and makes again what it just made. It tells them once,
however many waited on it, and tells no watch of sessions, teams or
events, whose records say nothing of a weaving. A session carried here
and read with the cell it brought tells the watches of cells, of ties
and of networks, each of whose records names it as it goes by from then
on. Whoever asks for one of those kinds, a worker's hold among them, may
be the one a weaving is woven for, so a read can tell every watch of
them, at most once in five seconds. Two asks more than five seconds
apart may still read two weavings. Talk alone tells nobody, so a watch
of these kinds on a realm whose sessions' records are still learns of a
tie formed since only as the next of them changes or as something asks.

A weaving of ten thousand cells, each tied to about eight, took 335 ms
in a debug build and is held under 5 s by `tests/woven.rs`, and a
network's title reads the one session standing as its first cell: of
two going by one address, the one begun last, as its `cell` record is.
Its
time grows with the ties, which the sessions a node holds do not cap: a
message to `peer.<name>` makes a tie to that name whether or not any
session answers to it, so the ties are bounded by the 50,000 messages a
node holds and the peers each names. So a session can, by sending alone,
come to carry the most of a network, which then bears its name and its
title, and can add ties to names that are nobody's, which every weaving
then weighs. Both are open. The first is wider than it was: a weaving
that started from the last one's groups kept a network's name while
most of its cells stayed, and said no title. And it is cheap. A
message ties its sender to every peer it names whether or not any
answers, so a network of k cells whose first carries W within it is
headed by a sender after about W / k messages naming all k, and is
named for it and titled by its own presence's words at the next
weaving. Nor does a name or a title take sending:

- one message to a name that is nobody's weaves the sender and that
  name as a network, named for whichever of the two comes first, and
  two senders to one such name make it the first cell of a network
  of real sessions, which then says no title;
- a name that reads as a real cell's once made plain, as `kelp_01`
  reads as `kelp01`, takes that name bare for a network the cell is
  not in, whenever that cell is the first of no network itself;
- a session whose presence lists another's address among its own
  can take that cell's ties as its own, and with them its place at
  the head of a network, with no message sent: of the two the one
  read last has the name;
- of two sessions saying one address the one whose id reads as begun
  last titles the network, as it is that address's `cell` record, and
  an id is read for when it began by its first twelve hex digits
  alone, so one may read as begun any time;
- a mesh group a session joins called `ties.<name>` takes that name
  among the networks, so the weaving forms no network there and a
  reader looking a cell's `woven` up among them finds the group.

Each of these is open. The cures the review named are not taken here:
weigh a tie by the lesser of what its two ends sent on it; hold a
network's name until another cell leads by a margin, or key it by
something other than its first cell; read an id for when it began as
strictly as a carry does; let no alias stand over a live session's own
address. The `formed` records and the minute's making weave nothing,
since no tie forms a tree's or a folder's network. Each node weaves the
ties it holds.

The `ended` kind holds each session of this machine's whose work
stopped while its quest goes on, keyed `ended:<session>`, so whoever
orchestrates the quest can be told. A session counts once this node
has seen its process ended for ten minutes, unparked or parked with
nothing left to wake it (its node doesn't say it stands `parked`),
and not carried from here in the last hour (unless the carry was
refused or came back) nor waiting its turn to resume, while its
presence was written within a day either way and its quest, the one
quest whose record attaches it in the quests this node serves, is
`active`, names an `orchestrator` that reads as an address, and has
no session of the realm running on it, though other quests attach
that one too. A session running there restarts the ten minutes.
Where the carries or the park markers can't be read, none is told,
and the node's log says so, naming the file, once while it runs. A
record says the
`session`, its `address`, the `quest`, the quest's `orchestrator`,
uppercase, `at`, when the session last changed, and `why`: `ended`, or
`parked-unwakeable`; it is heard when the node first saw the end. It
grants nothing, a notice to an address and never an order. It is gone
while a session runs on the quest, and comes back ten minutes after
the work stops again with the same `session` and `at`, which a teller
tells once; gone too once the quest is no longer active, or a day
after the node first saw it. Its quest and orchestrator change
only as the quests' record does. A node serving no quests holds none.
It is told as the sessions or the quests change, and each minute.

The `unanswered` kind holds what waits on the mesh, keyed by the
message's id, as `mesh_read unanswered` and the hold leases judge it:
each question of the last two hours still waiting on a peer it was put
to, and each hold of the last two hours still standing. A record says
the message's `id`, `from`, `intent`, `groups`, `text`, `re` where it
has one and `since`, when it was sent. A question waits on each peer
it names by address, as `@SKIFF1`, other than its asker, and carries
them as `waiting_on`, its one live field; a peer has answered once a
message from it, under any address its session goes by, answers the
question or anything answering it, down to 20 deep, in whatever order
they come. A message carrying `"proposes": true` offers an answer for
the person behind the one asked to confirm, as a steward relaying its
person does, so it answers no question itself, though an answer to
it answers its thread; a hold takes it as any reply. A message written
as a file carries it, and so does a `Send` saying `"proposes": true`
beside its `re`, as `mycelium send --re ID --proposes` does. A crossing
strips it with every field the node doesn't read, so a `Send` proposing
for another realm is refused, kept in the crossings log, rather than
crossing as a plain answer: as `no_flow` where no flow reaches that
realm, and as `not_text` where one does. A node older than the field
reads such a `Send` without it and sends a plain answer, closing the
ask for its sender, so a client proposing reads `proposes` in the
`Sent` message it is answered: where it's missing, the message went as
a plain answer, which nothing reopens, so it isn't sent again and
whoever asked is told it was only proposed.
`mycelium send --proposes` does so, printing what the node sent and
then failing.
A question asked to a group alone waits on nobody named and
is left out, as is one withdrawn (`supersedes`) or asked again by its
asker in answer to it. A hold stands until its sender answers or
withdraws it, or a message answering it carries `endsHold`, and says
the `until` it lapses at, two hours after it was sent. The node keeps
this as each message comes, never reading its 50,000 messages again,
and changes it with the messages: a session taking another address,
or a question passing two hours, shows with the next message. Ten
thousand cells' two hours of messages are judged within 100 ms.

The `said` kind holds what the person said to sessions through this
machine's node, keyed by its talk's id: each `steer` claiming the
person that has words, its newest 200. It holds the `address` it went
to, the `machine` running that session, its `text`, `at`, its `act`
where it had one, and its `talk`, and from that talk's lines, when it
was `taken_up` (delivered into the session's turn), `answered`
(replied) or `failed` (`at` and `why`). Words or an act sent with no
talk of their own are given one, its id `said-<milliseconds>-<eight
hex>`, so their session says what became of them. Only a talk's
delivered line marks them taken up: a session's presence is written for
more than its turns, and a park, which carries only its act, `at` and
`from`, opens no talk, so it is never marked taken up. A word whose
talk didn't open here, or opened onto what is no file that stands,
as it was kept holds no `talk` under its id, so nothing marks it. It
changes with
the sessions, so a talk written while no session changes shows with
the next one that does; a talk is read again only once its file's
length or time written moves. The node keeps them in `said.jsonl` in
its own folder, readable by its account alone, and written again with
its newest 500 once it passes 1,000 lines. They are this machine's
own: no link carries them, and each machine serves only what was said
through it. The node hides none of their text, as it hides nothing
while a screen is shared; a reader showing them decides that.

The `event` kind holds each thing a session's `events` say it did, keyed
by its session's id and its `at`: the `cell` that did it by its address,
its `session` by id, `at`, `what` it did (`commit`, `push`, `pr`,
`merge` or `stage`), `where` and `title`. An event is heard at its `at`
and never changes, and comes with its session's next presence. A page
polling the realm reads the same events as lines of `mycelium networks
-o json`; a watch of this kind is for a reader that wants each as it
comes.

The `murmur` kind holds what this machine's cells murmured in the
quests' webs over the last day, keyed by the cell's address and its
`at` in seconds, a second murmur of that cell in that second keyed with
`.2` after it, the next `.3`, in the order said. Murmurs come from the
webs' event files today: each `<scratch>/<QUEST>/web/events/` file this
machine writes, read as `mycelium web fold` reads them, so the two
never disagree; a journey's or a landing's words are not murmurs yet.
A record says the `writer`, the cell that said it, the `machine`, `at`,
its `text`, what it is `tied_to` (each other end once, as said, from
any machine's ties), its `purpose`, what its cell's session says it
works on as the node holds it now, and how it was `settled`, in the
settling's words, those two null where it has none. A
murmur is heard at its `at`; its live fields are `text`, `tied_to`,
`purpose` and `settled`, and a purpose that moves shows with the next
murmur. A list, and a watch's first answer, give murmurs newest first.
A file is opened again only once its size or time written moves, and
read on from where it was, so ten thousand cells' murmurs are read
within 30 MB and one more is read in a small share of that time. The
node watches the nearest folder of each web there is, and reads them
again each minute for murmurs passing a day; `health` says a web it
can't read as the source `murmur`, `refused`.

The `receptor` kind holds each receptor of this machine, keyed by the
source it senses, as [Receptors](#receptors) says; its live fields are
`state`, `read_at`, `counts` and `wanted`.

The `forage` kind holds each forage of this machine's cells, keyed by
the cell's address, as [Forages](#forages) says; its live fields are
`purpose`, `status`, `documents`, `waits` and `lineage`.

The `hypha` kind holds each quest this machine's quest store holds,
keyed by the quest's id, as [Hyphae](#hyphae) says; its live fields
are `title`, `status`, `priority`, `parent`, `documents` and `more`.

A team's `glyph` is the shape every view draws it by: `square`,
`triangle`, `plus`, `hexagon`, `circle`, `down-triangle` or `star`.
Its first choice is its `orchestration.<address>` name hashed as the map
page hashes it, each UTF-16 unit added to 31 times the hash before,
wrapping at 32 bits, modulo seven in that order. The oldest team, by its
oldest session's id, chooses first, and one whose choice is taken steps
on to the next free shape. Past seven, a team takes the shape held by
the fewest teams it is drawn beside (within the same team, or within it
or holding it), then by the fewest at all.

A list naming `fields`, a list of paths of keys joined by dots such as
`presence.usage.context`, is sent only those fields of each record,
with its `key` and `kind` always; a path a record lacks is left out
rather than sent as null, and so is an object left empty. A reader of
thousands of sessions needs a few dozen of each one's hundreds of
fields: `mycelium networks` reads 41, about a quarter of a session's
bytes. Paths may not index lists, and more than 64 of them, or a path
that isn't one, is `not-an-ask`. A watch sends records whole, as
before.

A watch sends what
changed by key, with only the fields that differ, a dropped one as null; nothing
while nothing changes; and no sooner than a second after its last send,
so a reader too slow for it is sent the latest rather than a backlog.
Every watch of a kind shares one reading of its records each second,
so while they change steadily a change may reach a watch up to two
seconds after it was made; a lone change still goes within a second. A
watch asked `when` some fields move, as a shut launcher asks for a
session's `told`, sends only the records whose change moves one of
them, and those brought or taken, each with all that moved in it since
it was last sent; the rest wait for their own. Joel's 103 sessions
changed 56 times in a minute on 2026-11-11, and none of them moved a
`told`; once one did, every session's held step went with it, about
30 KB a line. Asked again under its `id` for the same kind and keys,
a watch keeps on, sending at once what it held back, and from then on
as `when` now says, rather than everything whole again.

A watch asked `deep` some fields, among those its kind's `hello` offers
`deep`, says a change to one, an object before and after, as only what
moved inside it, a dropped one as null, rather than all of it; the rest
of `deep` is taken for nothing, and what it held back comes the same
way. A session offers `presence`, most of its record, whose time moves
at every beat: of Joel's 80 sessions' changes held back over 90 s on
2026-11-15, 128 KB of 207 KB was presence that hadn't moved. A field
that becomes null and one dropped are both said as null, so a reader
takes null for either. Asked again with another `deep`, in whatever
order, a watch starts over, its records whole. A
node whose `hello` offers nothing `deep` says every change whole. An ask
it can't answer gets `{"id", "error": {"code", "message"}}`, the code
one of `unknown-ask`, `unknown-kind` or `not-an-ask`, or `refused` for an
ask understood that it couldn't do, its message saying why.

A `steer` puts what the person says, in the shape `Steer` takes, into
the inbox of the session going by `address`, on the one machine running
it, as `Steer` does: here, or over the link reaching that machine. It is
answered once that machine has it, and the connection's other asks are
answered meanwhile, so a steer to a far machine holds up no watch. A
session no machine runs, or one two do, is `refused`, saying which.
An `update` asks `machine` to update itself, as `"Update"` does, and
is answered once its updater says how it ended, the connection's other
asks answered meanwhile; one no updater or link answers is `refused`.
A `carry` is the person's one act to carry `quest` to machine `to`,
as a launcher asks it, and only the person's own login may ask it:
one an agent's process asks is `refused`, as a `"Free"` is. The node
finds the one machine `quest`'s sessions run or are parked on, then
runs the carry's steps itself against its own socket, or asks that
machine's node over its link with `checked` set. It is answered once
the carry has ended, the connection's other asks answered meanwhile.
A quest nothing runs, or one split across machines, is `refused`, as
is a carry whose step failed, saying which step and why.

The node also serves files another program keeps, each as a kind of its
own, so a reader asks the node and hears each change rather than reading
the files itself. `mycelium node --serves FILE` names them, in a JSON
object of sources by kind:

```json
{
  "quest": {"file": "/full/path/quests.json", "records": "quests", "key": "id"},
  "waiting": {"folder": "/full/path/waiting", "records": "items",
              "key": "id", "or": "title", "by": "quest"},
  "queue": {"file": "jobs/queue.json", "within": "runtime", "whole": true},
  "talk": {"talks": "/full/path/steer"}
}
```

A source is a `file`, or a `folder` whose `.json` files each hold some,
by its full path, or for one kept where it differs from one machine to
the next, by its path `within` the login's `runtime` folder, going down
from it. `records` names the field holding them: an array of
objects, each keyed by its `key` field, or an object of them, each keyed
by its own key. An array's source may name an `or` beside its `key`, the
field keying a record whose `key` is missing or empty. One whose `or` is
missing or empty too is keyed by its `key` even empty, so naming an `or`
refuses nothing that served without one; one with neither field refuses
its file, as one with no `key` does with no `or`. Of two records keyed
alike, the last is kept. A folder's file puts
its `by` field in front, so `waiting:QEST-A:login` is record `login` of
the file whose `quest` is `QEST-A`. A file that says how something
stands, rather than listing things, is held `whole` instead of naming
its `records`: one record, its id the machine's name, holding every
field of the file. One whose name ends `.jsonl` is of JSON lines, as a
program appending what happens keeps one: its record holds `lines`,
each whole line in the order written, as a talk's does. Each record's
fields pass as they are, beside the interface's
own, `heard` being when its file was last written, and none is marked
live. The node reads a source whole whenever a change reaches its
folder, as its program writes each file whole and renames it into
place; a file it removes takes its records with it, sent as `gone`. A
file or folder not there, not written yet or removed, holds nothing,
which is no trouble, and a folder not there is looked for again each
minute. A source it can't read, or one of a folder's files, is a source
`refused` in `health`, with why, while the records it could read are
still served. A kind the node holds itself, `session`, `machine`,
`message`, `team`, `network`, `formed`, `cell`, `unanswered`, `said`,
`event`, `receptor`, `builder`, `carry`, `forage`, `murmur`, `woven`,
`wanted` or `hypha`, can't be served, and a node told to serve one
doesn't start.

A served record that waits on an act says which in `doneWhen`, an
object naming its `probe`, and the node judges it each time the
record is shown. A probe read from this machine or the record itself
is judged then; one that asks a program is asked off the reader's
way, at most every 30 seconds, four at a time, each answer held to
five seconds, its last answer standing meanwhile, so a new record it
asks of is shown until its first answer comes. Once the act is done,
the record is shown no more, and its kind's watchers hear it `gone`,
so nobody is asked for what they already did. A probe that says not
done, can't tell, or isn't known keeps it. While any act shown may
yet change, the kind's watchers are told again every 30 seconds, so
one done since is seen gone with no change to its file. The node's
own judgements, such as who orchestrates a quest, read every record.
A program that can't run is said in the node's log once, and every
wait on it stays. The probes:

- `rebooted`, with the `boot_id` of the boot it waits past, its 32
  hex digits in any case, with or without dashes: done once this
  machine's boot is another. A Mac names no boot, so it can't tell.
- `switch-done`, with the system it `wanted`, a store path: done once
  `/run/current-system` is that path.
- `pr-merged`, with its `repo`, as `owner/name`, and `number`: done
  once `gh pr view` says it merged. Only `host` `github`, the default,
  is asked. Each ask is one of the person's GitHub requests.
- `signed-in`, with its `tool`, `gh` or `gcloud`: done once the tool
  says the person is signed in, and asked again while done, as a
  sign-in lapses. What the tool writes is never read.
- `message-posted`, whose `verdict`, `{"done", "at"}`, the program
  that can read the channel writes on the record, as the node holds no
  token for it: believed for fifteen minutes after its `at`.

The talks of the steer inboxes are the one shape the node knows, as it
carries them itself. A source naming `talks`, the inboxes' folder and
nothing else, serves each `<ADDRESS>/replies/<id>.jsonl` as one record,
its id `<ADDRESS>/<id>`, holding its `address`, its `id` and its
`lines`: each whole line of JSON in the order written, a line still
being written left for the next read. Only each inbox's newest 20 talks
are served, and beside them up to 20 more that are still open: no
stage has ended them and they were written within the day a link
follows one for, the newest first among the 100 written before those
20. So the person's acts, which open talks as their words do, push a
talk waiting on its answer out of what is served only past those
bounds, and one just answered, the newest written, is served still.
An open talk is not served once 120 or more are written after it in
its inbox, or once 20 newer than it, past the newest 20, are open
too. The inboxes are watched to any depth, so a talk is heard as
its session writes each line, in an inbox made since. No file changes
as a talk passes its day, so the talks are read again as the first of
those served only as still open does, and it is served no more: at
that moment, or within a minute of it where the machine slept or its
clock was set meanwhile.

### Receptors

A receptor senses one outside source for its person, such as Slack or
mail, intake only: nothing it runs sends, replies, reacts or marks
anything read. It says how it stands in a file of its own the node
serves as the `receptor` kind, and the networks draw it as a cell of
its source's `outside.<source>` network, beyond the machines.

The file is `receptors/<source>.json` in the realm's state folder,
written whole through a dot-file renamed into place, the folder `0700`
and the file `0600`. A name a write stopped part way left staged
(`.<source>.<pid>`, or `.<source>.items.json.<pid>` for its items, the
source lowercase letters and the rest a number, whether or not any
build still reads that source) goes the next time a receptor's record
or items are written there, once it was last written over ten minutes
ago by that writer's clock: a file or a link, never a folder nor what
a link names, and no other name. A writer still at work past ten
minutes loses its staged name so and fails at its rename, and what
stood before it stands. `mycelium
receptors say SOURCE --state STATE
--every SECS --pid PID` writes it, with `--hour`, `--today` and
`--addressed` for its counts, and takes nothing else but the changes
and events under Feeding. It holds counts and times alone, never what was read:

| Field | What it is |
| --- | --- |
| `source` | `slack`, `mail`, `calendar`, `calls`, `reviews`, `github` or `messages`; or `changes` or a source a table of senses says, as below |
| `realm` | the realm it senses for, which must be the node's |
| `state` | `reading`, `quiet`, `failing` or `off` |
| `since` | when the process keeping it began saying so |
| `read_at` | when it last read its source |
| `every` | how often it reads, from 1 second to a day |
| `pid`, `started` | the process keeping it, and that process's start, as below |
| `counts` | `hour`, `today`, and `addressed`, of today's those addressed to its person |

The record is an allow-list: a file holding any other field, a word
outside those listed, or a name that isn't its source's is malformed,
and the node leaves it out, as it does a file of another realm. So a
channel's name or a mail's subject can't reach the map by any field. No
count may pass `today`, and these bounds hold as a file is read as well
as written. A pid that isn't running is refused as it is written. A
process's start is kept as `started`, so a pid used again later can't
read as the receptor alive: on Linux in clock ticks since boot, as its
`stat` tells it, and on macOS in seconds since the epoch, as libproc
tells it. A record never leaves its machine, so the two never meet.
Elsewhere `started` is absent and the pid alone is judged.

The node reads only a regular file of at most 4 KiB, never following a
link and never waiting on a pipe, and reads each off its runtime, so
nothing planted in the folder can stall it. A receptors folder that is
a link is refused as it is written and left unread, and a dot-file
already standing where one is staged is removed rather than written
through.

The node judges each file rather than believing it, as it reads each
change to the folder and every 30 seconds besides: a receptor whose
process is gone, whose pid now names a process that started at another
time, or whose start was kept but can't be read now, as macOS keeps
some processes' starts from other accounts, is `off`, and one that read
nothing for three of its rounds is `failing`. Each record is heard at
its `read_at`, and says the `machine` it runs on.

A receptor may also be of `changes`, or of a source its node's table
of senses says (`sources`, under [Sensing](#sensing)): a name of 1 to
16 lowercase letters, read by the one rule a unit's source is. Three
names no source goes by, so no table says one and no receptor is of
one: `sensed`, the name the tray rests under in the same folder, whose
file a record of it would be written over, and `mycelium` and `node`,
which the node itself speaks as, so a receptor of either would be a
cell named as its node is.
`receptors say` writes a record of any other such name, since the
program that runs it reads no table. The node serves one only where it
is `changes` or the table it read as it started says it, and leaves
any other out, as it does every one until it has read its table. One
left out once the table is read is said in the node's log, a line a
source for as long as its record stays, since its reader would else
make its rounds unseen. Of these receptors the node holds at most 17,
the 16 sources a table may say and `changes`: those it serves first,
then the first of the rest by name. So files put in the folder under
other names hold it to no more, and never crowd out one it serves.
One it comes to serve as it reads its table is so held as it reads
it: the reading has its receptors judged again at once. One it
doesn't serve is held only in the room those it serves leave, and
said left out only while it is held, so one past the 17 is in no
record and, once so judged, no line of its own: one the judging the
table's reading asks for is about to drop may be said first. That
files are past the 17 is said in one line of the log once the node
has read its table, before which it may yet come to serve one it
would leave out: how many such receptors are written, how many of
them it leaves out, and three of those by name as it then judged
them. Those it serves are held first, so each one left out is of a
source its table doesn't say. The line is said again where it has
changed, or the node has left none out since, and never within an
hour of the last, so what writes files there lengthens the line not
at all and adds it to the log once an hour at most. What comes and
goes between two lines is said by neither, and the line a source
held and left out has is not paced so. A judging that couldn't open
the folder or list it whole says nothing of this and unsays nothing;
a file that can't be read is no receptor, whatever kept it from
being read. To have one that is left out read, its source is said in
the table, or files of sources the table doesn't say are taken away.
Such a receptor reads for what cells want and counts nothing for its person:
the table of which sources speak may name none of them, so it never
signals, and it feeds no cell an item.

A table may say a source one of the seven is named for, as `slack`.
Its receptor is then both: the one that counts for its person, speaks
and feeds, and the one cells' senses of the source are read by. One
program says it and reads for the cells, writing the one file.

A record the node serves says `wanted` where the node knows it: how
many units of the cover are of its source, counted by the node as it
serves the record. It is the node's word alone: `wanted` is no field
of a receptor's file, so a file that says one is malformed and left
out. A receptor whose `wanted` is 0 is one no cell of its machine
wants anything of, which `mycelium cells` says as `wanted by no cell`,
so a receptor that reads for nobody shows as that in its own record.
The count is of what cells want, whether or not anything reads that
cover, and says nothing of what the receptor feeds.

`wanted` is absent where the node knows no count, which isn't that no
cell wants the source: of a receptor whose source no sense is read
for, as each of the seven is unless the table says a source by its
name; until the node has gathered its cells' senses once; and once
its gatherings have stopped for a minute, when every sense is lowered,
until one is made again. `mycelium cells` then says nothing of what is
wanted. The records' watchers, and the cells', are told as the count
moves or comes to be known or unknown; what waits on the receptors'
files, the signals and the feeding, isn't.

#### Signals

When more is asked of its person, a receptor's node says so on the
receptor's network, as the receptor's own cell. The message is an `fyi`
from `<source>@<machine>`, the cell's name as the cells kind lists it, to
`#outside/<source>`, and its text is the source's name and its counts
alone: `github: 3 asked of you, up from 1; 5 today`. A climb in
`addressed` is said, a count that holds or falls isn't, a receptor first
seen says nothing, and a source says at most once in ten minutes, from
what it last said. A session that hears one weighs it as a fact: it
grants nothing, and it starts, moves or steers no cell.

Which sources may speak is the person's table, named by `mycelium node
--stimuli FILE` and shaped `{"say": ["github", "slack"]}`. The file is
taken only where no account but root could change it, walked link by
link as `--declared` is, or within the Nix store. A table unnamed,
refused or naming anything but those seven sources, `changes` and a
source a table of senses says among them, leaves every source
silent. The node reads it once, as it starts, so a changed table takes
its restart.

The table may also name the person's desks, `"desks": [{"quest": ID,
"reason": "review-asked", "by": [LOGIN, ...], "in": ["OWNER/NAME",
...]}]`: a desk is a quest to be fed what is asked of the person and no
cell claims, so which strangers' asks reach a cell that would act on
them is the person's word and no agent's. A desk is for `review-asked`
alone, the one reason a desk is fed for. It names at least one author
in `by`, each a login of the shape an item may keep, letters and
digits with single dashes between, which a bot's or a managed
account's isn't, so none takes every author's changes by leaving them
out; and it may keep to the repositories in `in`, each `owner/name`,
which it names at least one of where it says `in` at all, a null
included. Logins and repositories are held blind to ASCII case, as
GitHub holds them, and one quest may have several desks. A desk
that is no set of fields, or one naming its quest by what is no
quest's id, a reason said any way but as the word `review-asked`, no
author, what is no login or no repository, a `by` or an `in` that is
no list of names, a field no desk has, or any field twice, leaves
every source silent as any table refused does, and so does a `desks`
that is no list. The node's line is in its own words: it says which
desk by its place in the list, counted from one, and nothing else the
desk wrote but its quest, which it says of a desk refused for anything
but these three: being no set of fields, saying a field twice, or
naming its quest by what has no quest id's shape. So it never says a
login written as an author; one written where the quest goes is said,
since a login has a quest id's shape. A
node from before desks takes no table that names them, so it leaves
every source silent and says at its start that the table holds a
field it doesn't know: a machine's node takes this before its table
names a desk.
Nothing is fed to a desk yet.

Only the node speaks as a receptor, and a name reads as a receptor's
when the part before its `@` is a name a receptor may be of once case,
digits, punctuation and spaces are set aside: one of the seven
sources', `changes`, or any 1 to 16 letters a table of senses could
say, which leaves only `mycelium` and `node`, the names the node
itself speaks as. A name holding anything outside ASCII reads as one
too. A receptor of `changes` or of a source a table of senses says
never speaks, and its cell's name is read so all the same, so nobody
else speaks as it.
A client's message from any name with `@` in it is refused, and so is a
crossing from another realm's node that names a receptor. A link never
carries a receptor's message and refuses one it is handed. The node
serves a message from a receptor's name, on a watch or to a link, only
when it said it since it started, so after a restart its earlier
signals drop out of what it serves. What the node vouches for is what
it serves and carries: a reader of the messages folder itself, as a pi
session is, reads whatever the folder's account wrote there, under a
receptor's name or any other. A signal stays on its machine, as the
receptor's record does.

#### Feeding

A receptor may also keep the outside things that ask something of its
person, so the node can feed each to the cell whose quest owns it.
GitHub's keeps the changes whose review is asked of the person,
Slack's the changes a message waiting on the person links to, the
reviews receptor the changes whose review is asked of the person on a
host of changes GitHub's doesn't read, and calls' the calls a summary
is written of. Each keeps them in
`receptors/<source>.items.json`, beside its record and written the
same way, `0600`, which the node never serves and no link carries.
What a source may name is one rule, held as items are written and as
they are read: GitHub's, Slack's and reviews' a change, as
`review-asked`, and calls' a calendar event, as `summary-written`, and
no other source anything. A file holding an item of another source's
kind is unsound.
`mycelium receptors say github|slack|reviews ... --owner OWNER --item
OWNER/NAME#N` writes it whole, `--owner` and `--item` each repeated,
so naming the owners with no item clears it. An item whose owner isn't one named
exactly, whose name isn't letters, digits, `-`, `_` and `.`, or whose
number isn't a positive whole one is refused, and so is the whole
write, before the record is: one bad item costs the counts too, so the
receptor names each owner as its items spell it. A record refused
(another realm's, counts that can't be, or a process not running)
writes no items either; a write that fails on the disk after the items
were written leaves them for the next round to write whole again. Each
item is its change, `reason`
(`review-asked`) and `since`, when it was first kept and never later
than the writer's clock, never a title, body, branch or comment.

GitHub's receptor may say who wrote a change, as `--item
OWNER/NAME#N@LOGIN`: the login GitHub's own answer gave as the
change's author, 1 to 39 letters and digits with single dashes between
them, kept as the item's `by`. It is kept for the node alone, which
serves it to nobody and says it to no cell, and it proves nothing of
who wrote the change, since whoever writes the file writes it: a cell
that would act on a change by its author reads the author from GitHub
itself. The change is judged first, so what is wrong with one is said
of it whatever follows its number. What follows the `@` and is no such
login is refused, in words naming the change and how long it was and
never saying it back, and so is the whole say, its record too: a receptor
leaves a login of any other shape unsaid, as a bot's `name[bot]` or a
managed account's `name_org`, and names the change alone. So refused
is a login said by Slack's receptor, which reads no change's author,
or by the reviews receptor, whose hosts name an author in shapes of
their own, and one say naming a change twice and not by one author,
with a login and with none counted, whose refusal names the change and
no login. An item of Slack's or reviews' file holding `by`, or any
holding a `by` that is no login, `null` counted, is unsound. A change
said in a later say with no login keeps none.

A node from before `by` reads a file holding one as unsound, so its
feeding of GitHub's changes stands as it was until it is restarted as
one that reads it: a receptor says a login only to a node that does.
Nothing tells a receptor which node it speaks to, and the say ends 0
either way, so whoever lays both lays the node first. The other order
shows as a receptor that reads `reading` while GitHub's changes are
fed to nobody, the older node saying nothing of it, and restarting
the node as one that reads `by` loses nothing. The way back is
the other order, the receptor ceasing to say logins before the node
goes back: a `mycelium` from before `by` refuses a say holding a login
whole, its record too, and reads a file still holding one as unsound
until a say with none writes it again, each change then kept as new.

The reviews receptor names a change as GitHub's does and under the
same rule: an owner it names with `--owner`, a name and a positive
number, and nothing else. An item of its has no field for a host or
an address, and its owner and its name are letters, digits, `-`, `_`
and `.` alone, so neither holds a scheme, a `/`, a `:` or an `@`. An
owner may still be spelt as a host's name is, and it is an owner all
the same. Where such a change opens is never the item's to say: it is
for whoever reads the file to know of its own machine's settings,
which put the owner and the name after a place of their own. Since an
item says no host, the same owner, name and number in GitHub's file
and in this one are two changes, told apart by their source alone. A
host that names a change otherwise, as by a path of several parts, has
that change left unsaid by its receptor, as GitHub's leaves a login of
another shape, since one item out of shape refuses the whole say. So
is one whose owner or name is longer than 100 characters, which
GitHub gives none and another host may, or is dots alone; and a say
names at most 200 items, one more refusing it whole as well, so a
receptor that reads more says no more than 200 of them.

The node feeds nothing from the reviews receptor's file yet and keeps
nothing of it: judging the folder it opens the file as it opens every
`.json` file there, and lets it go as no receptor's record. The file
is kept for a reader on its own machine, as the person's own list of
what waits on them is, and that reader owes it what the node holds
GitHub's to: never read through a link, a plain file of at most 64 KiB
and 200 items, its source and its realm the ones asked for, each item
of the shape above, and none first said thirty days ago or more, or
after the reader's own clock. A receptor that stopped, as one killed
does, leaves its file as last written and its record still saying it
reads, so a reader that mustn't show what a stopped receptor last
named judges the record beside the file as the node judges it, by its
process and that process's start, and takes the items only where a
sound record of its realm stands there and, so judged, isn't `off`. A
review still asked thirty days on leaves the file for one say and is
kept as new by the next.

A `mycelium` from before this refuses a reviews say naming an owner,
its record too, and ends as asked wrongly, so a reviews receptor names
an owner only to a `mycelium` that takes one. Told to one that
doesn't, its record is never written again, though it reads well: the
record it last wrote reads `failing` once three rounds old while that
process lives and `off` once it doesn't, and a receptor that never
wrote one is held as none. Before `mycelium` goes back, the receptor
says once more with its owner and no item, which empties the file;
where it didn't, the file stands as last written, since nothing older
writes it, and is removed by hand.

`mycelium receptors say calls ... --event ID` writes calls' file
whole each time it says `reading` or `quiet`, `--event` repeated, so a
call not named again is gone; a say `failing` or `off` leaves the file
as it stood, since a receptor that couldn't read can't say which calls
stand, though its events are judged all the same. No other source may
name an event. An event's id is as Google's calendar gives one, at
most 1024 long: its own id of at least 5 lowercase `a` to `v` and
digits, after a `_` when an outside invitation made it, then any `_`
parts of digits and `R`, `T` or `Z` a recurring event's splits and
instances add, as `_20261118T150000Z`. Any other is refused, and so
is the whole say.
A write whose file would pass the 64 KiB the node reads is refused
too, leaving the file before it. Its item is `event`, `reason`
(`summary-written`) and `since`, never a title, a person, a quote or a
path. An item names a change or an event and never both: one naming
both, or neither, is unsound.

One gone from the file is gone, and none is kept past 30 days. One
still named at 30 days is let go for a round, then kept as new, so its
cell hears it once more each 30 days while it stands.

Which cell owns a change is its quest's word, never a session's: the
quest's README names the change as a `github-pr` alias, exactly
`owner/name#N` and never by prefix, and lists the session as `active`,
and the quest's `realm` is the node's. A call is owned the same way, by
a `calendar-event` alias naming its event's id exactly, and a claim of
one kind never draws an item of the other. A claim is a notice and
grants no read: the cell hears that a summary is written, and of which
event, and nothing of where it is or what it says. Exactly means in
the same case: GitHub's names are blind to case, but a receptor names
a change as GitHub's own link spells it, so an alias copied from GitHub
claims it, and one typed in another case claims nothing rather than too
much. Each such session of this machine, running and not ended or out of reach,
is fed, and two that claim one change are both fed. A change both
GitHub's and Slack's receptors name is fed to a cell by GitHub's, and
Slack's says it only where GitHub's hasn't. GitHub's never defers: a
review it asks again is fed again, whatever Slack still names, and a
change Slack named first is said once more when GitHub's names it,
since a Slack message can stay unread long after its review is done,
and deferring to it would leave a review asked again unsaid. Feeding
happens
only for a source the person's table names and whose receptor keeps a
record not reading `off`, as the node reads the folder's changes, a
quest's README, and every 30 seconds. An items file that is there but
can't be trusted (a link, too large, another realm's or source's, or
malformed) leaves that source's feeding as it stood, rather than
reading as no items.

A fed cell hears an `fyi` from `<source>@<machine>`, as a signal is
said, but to the cell alone (`@ADDRESS`, held as `peer.<address>`),
worded from the item's fields alone: `github: your person's review is
asked on owner/name#N` (or `slack:` the same), or `calls: a summary
is written of your person's call for calendar event ID`. Each cell
hears an item once while it stands, and again only once it went and
came back; a restarted node may say one again. A feeding counts only
once it was said, so one the node couldn't say is tried again on its
next look. The node serves what it fed for ten minutes as the `fed`
kind, keyed `fed:<receptor>~<cell>`, so the map can draw the line:

| Field | What it is |
| --- | --- |
| `receptor` | the receptor's cell, `<source>@<machine>` |
| `cell` | the fed cell's address |
| `at` | when it was fed |
| `kind` | what fed it, in a word: `review` or `summary` |

The `fed` record never names the change or the event, so the map shows who fed
whom. The fyi itself is stored and served as any message is, addressed
to the one cell it fed. Like a signal, it grants nothing: a fact for
the cell to weigh, never an order. A feeding fades at ten minutes even
when its receptor went off or its items can't be read.

#### Sensing

A cell says what it wants to be told of an outside source, so it need
not read that source again and again itself. What a source holds is a
tree of units, coarse to fine, each named by a path whose first word is
the source: an interface, never a product, with the host that keeps a
thing as a part after it. `changes/git.example/jsama/tern/12` is one
change and `changes/git.example/jsama/tern` every change of its
repository. A unit is itself and everything beneath it, by whole parts:
`.../tern/12` is beneath `.../tern` and never beneath `.../tern/1`.
Units are compared byte for byte, so a receptor says a unit as it was
asked. The source of a unit names what is told, a change or a ref,
whoever keeps it; the sources a receptor counts for its person, above,
name where a count was read.

A sense is one line of at most 256 bytes: a unit, then terms, a single
space between each.

| Part | What it may be |
| --- | --- |
| source | 1 to 16 lowercase letters |
| path | 1 to 8 parts after the source, a `/` before each |
| part | 1 to 100 letters, digits, `.`, `_`, `-`; not only dots, no `-` first |
| term | `key=value,value`, each key named once, at most 8 terms |
| key | 1 to 16 lowercase letters |
| value | 1 to 100 letters, digits, `._-:/()`; no `-` first; 1 to 8 a term |

A unit of more than 256 bytes is no unit. A part holds no `:`, so a
host kept at a port goes by a name its receptor's machine gives it.

The term `on` names the fields whose change is wanted, each written as
a key is, and a sense naming none wants any change. Every other term
names a field and the values it may hold now, a field that is a list
holding by any one of its values, and every term must hold. So
`changes/git.example/jsama/tern/12 on=checks checks=passing,failing`
wants word once that change's checks have settled. A sense is a subset
of a coarser unit, cut from what was read of that unit, so a finer one
asks no further reading of its source.

A cell says each sense as a standing want in its presence's `wanting`
list, beside any secret ask: `{"id": "sense@SINCE", "kind": "sense",
"since", "said"}`, the sense itself as `said`, and no `asked`. Its id
is `sense@` and then what its harness names it by, letters, digits and
`._:+-` as a time is written, the whole id at most 64 bytes; its
harness gives each sense of a presence an id of its own. It is lowered
by leaving it out of the presence and ends with its session. It is no
wait on the person, which a presence says as `wants`.

A presence is its session's own writing, so a reader holds it to
bounds: at most 16 senses a cell, in the order said, and only the
first 32 wants of the kind read at all, whatever becomes of each. One
of those that is malformed, or sound but past the 16, is refused by its
id with why, and never taken in part, so as many as 32 may be refused;
a second of one id, and one whose id isn't of the kind, is dropped,
having no id of its own to be refused by. A sense is taken by its shape
alone: whether its source has the fields it names is judged where
senses are answered.

A receptor is asked to read the cover of what its machine's cells want
of its source: each wanted unit, once. So a unit two cells want is
read once, and two changes are never widened to their repository. No
unit is left out for a wider one that holds it, since what a wider
unit's reading holds is its reader's to know and not the node's: a
repository is read as its open changes, or refused as holding too
many, and a unit wider still may be one no reader reads. So a change
wanted by its number is read by it though its repository is wanted
whole, and one cell's wide sense never costs another its narrow one. A
reader that knows one of its readings answers another unit may skip
that one itself. A receptor is told the cover alone, never which cell
wants what. The cover is taken only over senses already judged open to
their cells, as below: a sense of a shut unit is refused before it, so
it adds no unit to what is read.

A sense grants no reading: whether a cell may be told of a unit is its
person's word, never its own, kept as the stimuli table is in a file
only root or the Nix store holds, shaped
`{"open": ["changes/git.example/jsama"]}`. A unit it names is open,
with everything beneath it, to every cell of the machine alike, so it
names only what each of them could read for itself. Cells differ in
what they can read, so the table may open more to the less fenced: a
list `fenced` to a cell not strictly fenced, and a list `unfenced` to
a cell in no fence. A cell is judged by the strictest of the fence its
process shows and any it was seen in before, and as strictly fenced
where its process hasn't been looked at or can't be told: a cell never
seen fenced is not thereby one seen unfenced. Every other unit is
shut, a unit above an open one among them, and so is every unit where
the file isn't sealed so, can't be read, or is anything but one object
holding units under those three names, each once, and beside them at
most what it says of other sources under `sources`, below: the table
only opens, and has no way to say what is shut. It is read once, as the
node starts, so a change to it holds from the node's next start.

The node is named the table's file as `mycelium node --senses FILE`.
It gathers what the cells of its own machine sense, a cell being a
session there that is busy or idle: one elsewhere is its own node's to
gather, and one that ended or parked holds no sense. It gathers from
the presences its store read as this machine's own, so a presence that
says in its own words that it runs here, yet was read as another
machine's, is no cell here. It gathers as presences change and at most
once a second, and reads no source and holds no credential in doing
so. The node runs on one thread, which a gathering holds only to keep
what it gathered: the presences are read, their senses judged and
their processes looked at on a thread apart. A reading of the
presences that came up short says nothing of the cells it left out,
each of which may stand as it did: nothing is judged from it, and the
gathering stops. A reading is short where the presence folder, its
listing or the look at a file failed, or where a file still there
wasn't read for a cause that may pass with nothing about it changed,
such as a want of descriptors or of memory. Why it is short is said in
the node's log, at most once a minute. A file that stayed unread would
stop every gathering for as long as it did, so once it has gone unread
for half a minute, with no other unread beside it, it is read as no
presence, the reading whole, and its cell's senses are lowered as a
cell gone. Files unread together are not given up, since what fails
them is then no one file's fault, and a whole reading would tell every
cell that wrote meanwhile as gone: readings stay short for as long as
they are. A file the node's account may not open is read as none from
the first, whatever is unread beside it, since that fault is its own.
Either is named in the node's log, with why, twelve a minute at most,
one held back being named at a later try, and tried again as its file
changes or at the first reading made half a minute on, so a session
parked, which never writes its presence again, is read once its file
can be. A gathering that stops, so or by falling over
on that thread, changes nothing held and is made again a second on.
That is said at the first to stop, with why cut to 200 bytes, and not
again until a gathering is kept. Once they have stopped for a minute
every sense is lowered, which is said once, so a cell whose fence
rose meanwhile doesn't go on sensing what is shut to it.

Each sense it reads is taken where its unit is open to its cell's
fence and otherwise refused by its id. Where a row of the table opens
the unit to a looser cell, the fence is what refuses, and the refusal
says the unit isn't open to a cell so fenced. Where no row holds it,
it is shut to every cell, most often by how it is spelt, and the
refusal says so: it names the row nearest the unit among those of its
source open to a cell fenced as its own is judged, saying that fence,
or says that no unit of that source like it is open to such a cell.
The nearest is the row agreeing with the unit in the most places,
then the one whose first part to differ opens most as the unit's
does, whatever their case, then the first in the table's order; a row
that agrees in no place and opens unlike it is not named. A refusal
never names a row its cell's fence shuts.

So a cell learns two things of the table it didn't before, both of
units its own fence could sense or that it named itself: whether a
unit it names is open to a looser cell, since the two refusals read
apart; and, by saying units of its own choosing, the rows of a source
open to its fence, which it may sense. Thirty-two of a cell's wants
are read at a gathering at most.

For a cell's fence the node looks at its cells' processes
at every gathering, once for them all, and the senses it judges are
those of the very presences the look's claims were made from, so a
presence saying another's session is never judged by a look made of
that one. It is the look the node's record of fences seen is kept by:
what it shows is raised into that record, as the node's own look every
two seconds is, and the fence each process began in is remembered
between looks. So it weighs a bubblewrap below a pi host only where
the host's record names that session alone; a carry's own look weighs
it always. Either look reads what stands on and above a cell's
process too, as the judgement of an asker does, since a pi that is
itself fenced, as one a fenced session's command started or a room's
lane is, may name no fence in its environment. A bubblewrap among its
forebears, being barred from gaining privileges where the node isn't,
and seeing other mounts than the node each show a fence on it, and it
is held to the fence of the session proved on its forebear. A
bubblewrap below such a session is at least the agent fence; any
other mark, or a bubblewrap no session stands above, is the
strictest: so a room's lane is told as strictly fenced whatever level
the lane names. Below a pi host that holds several sessions, this
look holds a cell to the loosest that could have started it, since a
sibling must never raise what is kept for good, and a carry's to the
strictest (Carrying a Session). Where a forebear or a mark can't be
read, the fence can't be told, and nothing of it is kept. So it is on
a machine whose sessions run as another account than the node, as a
room's do: the kernel gives the node neither their environment nor
their mounts, by the one check, so the look tells nothing of them and
keeps nothing: what the node holds of their fence is what their
presence names. Where this
look or the node's own holds a cell above what its own process shows,
the log says so once for that cell between them, and again only where
it is held stricter than was said, with its process, both fences and
what raised it, since what is kept is never lowered and the processes
that raised it are soon gone. Sixteen such lines are said a minute at
most, and one held back is said at a later look. A cell is judged by
the strictest of what the look shows of it,
what the node kept of fences seen, and the fence its presence names,
which can so only raise it. Where one of the three can't be told, the
cell is judged as strictly fenced and a refusal says its
fence can't be told, and which of the three couldn't: so it is for a
cell the look leaves out, for every cell while two presences claim one
session, and for every cell of a machine that can't say when a process
started, as a Mac. Each of two presences that name one session is
still a cell of its own, so each senses what is open to every cell and
neither takes the other's place. No look is made where no cell says a
sense, nor where no unit is open, when every sense is refused saying
that and nothing of a fence.

The cover of what is taken is held under the kind `wanted`, a record a
unit, `{"key": "wanted:<unit>", "kind": "wanted", "heard", "unit"}`,
`heard` being when the unit first stood in the cover. A record names
no cell, and goes once no taken sense is of its unit. The kind is
the node's own socket's alone: the worker socket doesn't list it, so no
agent in a fence reads what the machine's cells want, and a room's lane
reads only the units, where its node was started to say them (The
Worker Socket).
Each sense taken, lowered or refused is said once in the node's log
with its cell's address and its id. The address is the cell's own
word, so it is said escaped and cut to 16 bytes.

What senses say is bounded. One cell's add at most 96 such lines to
the log in any minute, and all cells' together at most 960, however
many presences are laid. What a cell newly senses or is newly refused
is taken whole or not at all: where there is no room to say it, it
isn't taken until there is, so nothing is taken that isn't said, and
the node gathers again each second while any waits, though no presence
moves. That is said once a minute: of the cell where its own bound is
what lacks, and otherwise of the machine, naming no cell and saying how
many senses of how many cells wait. A lowering is never held, since it
may be the fence's doing and not the cell's: it is made at once, its
going among them, and where there is no room to say each sense lowered,
one line a gathering says how many went and of how many cells, so the
log then names neither the cell nor the sense. With those lines and the
ones saying what waits, senses add at most about 1,050 lines to the log
in any minute.

Room under the machine's bound goes to the cell that has waited
longest, whatever its session is named, and to none after it until it
is taken. So a cell waits for no more than a turn of each cell that
waited before it, and small changes never pass a large one. A cell
that changes the terms of a sense it holds lowers it at once and waits
for room as any other, its unit out of the cover meanwhile. A node
that starts takes what stands as new, by the same bounds: a machine
whose cells stand more than 960 senses and refusals takes the rest a
minute on.

A cell's bound is counted by the session its presence names, by the
first 128 bytes of a longer name, and that is the presence's own word.
So it holds between cells that each write their own presence and no
further. The bound across all cells is the one that holds whoever
writes: a writer that spends it makes other cells' new senses wait
their turn, and never their lowering. The minute is counted on the
machine's clock, and a line said after now, as one is once the clock is
set back, is counted as said now, so the bounds hold across the step
and nothing waits longer than a minute for it.

A receptor asks the cover of its source with `mycelium receptors wants
SOURCE`, which asks the node's own socket for the kind, or on a room
the worker socket it is told for the cover, and prints the cover of
that source's units, each on a line, and nothing of which cell wants
it. They come in the order units sort by, which is by their parts
and so not always the order their lines sort in as text.

A receptor takes the units only of a run that ended 0. One that ended
otherwise says nothing of what is wanted, whatever it printed, so an
ask that failed is never taken for nothing being wanted. A word that
can't be a source ends 64 before any node is asked. No node, a node
that doesn't answer within four seconds or hangs up unanswered, one
behind a worker socket that says more in a line than a cover runs to,
one too old to hold the kind, one not started to say the cover through its
worker socket, and an answer that holds no list of records or a unit
that is none each end 1, and print nothing. No line and an end of 0
mean no sense of that source is taken on this machine as the node last
gathered them: none said, none open, or a word no unit opens with,
since no list of sources is kept and a misspelt one reads as one
nothing is wanted of.

Each unit is read by the grammar again before any is printed, and what
is printed is the cover of what the node said, so what a receptor is
handed to read holds a unit's letters and no others, and no unit
twice. A node of a build that left out each unit a wider one holds
says fewer, which is printed as it was said; and a command of such a
build leaves them out of what a later node says.

A build before this one refuses `--senses` and holds no `wanted`, so
the flag is given only to a node of this build or a later one, and a
node put back to an earlier build is started without it.

What a cell can cost a gathering is bounded by its presence, a file
read to at most 8 MiB and parsed once each time it changes: its
`wanting` list is walked whole, and only the first 32 wants of the
kind are read.

A receptor says each field of its source by a name a term's key can
be, 1 to 16 lowercase letters, so a source whose own names hold a
digit or an underscore is given names of letters by its receptor.

The first source is `changes`, a change under review wherever it is
hosted. Its unit is `changes/HOST/OWNER/NAME/NUMBER`, the repository
the unit above it. A sense of anything beneath a change, of a change
by no number, naming a field the source has none of, or with a term
none of whose values its field could hold, is one it can't answer. Its
receptor says what a change holds now, a line each:

```json
{"unit": "changes/git.example/jsama/tern/12",
 "fields": {"checks": "failing", "failing": 2, "failed": ["lint"]},
 "ends": false}
```

| Field | What it may hold |
| --- | --- |
| `head` | the commit it stands at, 7 to 64 letters of lowercase hex |
| `state` | `open`, `merged` or `closed` |
| `draft` | `yes` or `no` |
| `checks` | `none`, `pending`, `passing` or `failing` |
| `passing`, `failing`, `pending` | how many checks stand so, a count |
| `failed` | the names of the failed checks, of which the first 20 as they sort are kept |
| `review` | `none`, `asked`, `approved` or `changes-asked` |
| `threads`, `comments` | how many stand unresolved, and how many were said, counts |
| `conflicts` | `yes`, `no` or `unknown` |
| `queue` | `none`, `queued`, `running` or `ejected` |
| `advice` | what an automated reviewer says: `none`, `pending`, `clean` or `findings` |
| `updated` | when it last changed, as `2026-12-04T19:00:00Z` |

That list is all a line may hold. A change's title, body, author,
branch, labels, comments and address are no fields, so a receptor has
no way to say them, and a line that holds any other field, or a value
its field may not hold, is refused whole: nothing of it is kept, and
the refusal names the field and never says a value back. A count is a
number or its digits, below a thousand million. A receptor that
couldn't read a unit may say so as `{"unit": UNIT, "refused": WHY}`,
which is no line: nothing is kept of it, and its why is never said on.

A field a receptor leaves out is one it doesn't say at this reading,
and stands as it was, but for the names: a line that says `checks` or
`failing` and leaves `failed` out says none failed, so a name never
outlives the failure it was of. `ends` is true once the change is
merged or closed. Left out, it is taken from `state` where the line
says one, and a line whose `ends` and `state` disagree is refused.

What is kept is kept one way, however its receptor wrote it, so the
same state said twice is never read as a change: a time to the second,
and the names once each in the order they sort.

Each value is kept as a term's value is written, so a sense's terms
compare with it letter for letter: a count as its digits, a list as
its values. A check's name is a stranger's words. It is cut to its
first 100 letters, and each letter outside a term's value, a space
among them, is kept as `_`, as is a `-` it would open with, so
`build (linux)` is kept as `build_(linux)`. The names are told only to
a sense that names `failed` in a term: all of them to one that asks
what changed of them, `on=failed`, and to one that names some,
`failed=lint`, only those it named. Every other sense is told the
count `failing` alone.

Any other source is said by the machine's table of senses, under
`sources`, so a new one needs no build of the node:

```json
{"fenced": ["threads/harbour"],
 "sources": {"threads": {
   "units": [[["harbour"], ["rooms"], "id"],
             [["harbour"], ["rooms"], "id", "stamp"]],
   "fields": {"latest": "stamp", "replies": "count"}}}}
```

`units` says each shape a unit of the source takes, a level for each
part after the source: a list of words the part is one of, or the kind
`id` or `stamp`, and no other. `fields` says each field and the kind
of what it holds:

| Kind | What it holds |
| --- | --- |
| `count` | a number or its digits, below a thousand million |
| `time` | a time as `2026-12-04T19:00:00Z`, of the years 0 to 9999, kept to the second |
| `stamp` | digits, a dot and digits, at most 30 bytes |
| `hex` | 7 to 64 letters of lowercase hex |
| `id` | one run of 1 to 32 capitals and digits |
| a list of words | one of the words listed |

The kinds are a closed set, built into the node. A table names a kind
and never gives a pattern, a length or a letter of its own, so what a
reader can say is bounded by the node's build whatever its table
holds. No kind carries a sentence: none holds a space, and the only
lowercase letters one holds are hex's or a word the table itself
listed. An `id` is one run of at most 32 capitals and digits, with
nothing in it that parts one word from the next, so the most of its
own a reader that lied could put in a field, or in a part of a unit,
is one short word spelt in capitals. So no title or text can be a
field of any source. Whatever its kind, what a field holds is one
value of a term, so a sense can name it and it rests as it was told.
A kind is added by a ruling on what a cell may be told, made in the
node and said here, and never by a table.

A source is named as a unit's source is and a field as a term's key
is, `on` apart, which is a sense's own term. A word is 1 to 32
lowercase letters, digits and `-`, a letter first, so it is a part of
a path and a term's value both. `changes` is the node's own, and no
table says it; nor does one say `sensed`, `mycelium` or `node`, which
no source goes by, since no receptor could be of one
([Receptors](#receptors)).

The table is the person's file and is still held to bounds, so of one
grown by a fault a node keeps no more than these: at most 16
sources; of each, 1 to 8 shapes of unit, each of 1 to 8 levels, and 1
to 16 fields; and 1 to 16 words a list, none twice. Sixteen sources
are twice the seven a receptor counts for and `changes` beside them;
eight shapes are twice what the widest source known takes;
sixteen fields are one more than `changes` holds; sixteen words are
four times its longest list; and eight levels are all a unit's path
holds. A table past any of them, naming a kind the node has none of,
saying a name twice or holding anything else of a source isn't taken,
and so shuts every unit, those of `changes` among them, as any other
fault of the table does; the node says why once, as it starts. The
table is read once and taken whole or not at all, so no earlier table
stands in its place. The bounds are on what is kept of it: the file is
read whole before it is judged, as it was before it said a source.

`sources` opens nothing: a unit of a said source is shut until `open`,
`fenced` or `unfenced` names it or one above it.

A line of a said source is `{"unit", "fields"}` and no more. Its unit
is one of the source's shapes, whole, each part held to its level; each
field is one the source has, holding what its kind may. A line with
one thing outside them is refused whole, nothing of it kept, and the
rest are still taken. The refusal names the source and the field and
never says a value back. A saying is answered how many of its lines
were refused and each reason once, the first eight of them, and the
node's log says nothing of a line: a reader that says a thousand lines
wrongly is told a count and a reason, never a line each. A field left
out stands as it was, a unit its reader couldn't read is said as
`refused`, as a change is, and a unit of a said source never ends.

The units kept of every source a table says are at most 2,048
together, counted apart from the 4,096 changes a node keeps, so a
reader that says much takes no room a change is kept in, nor a busy
day of changes a reader's. Past it a new unit is refused, saying which
is full, once those no sense is of any longer have gone.

What a cell is told of such a unit is every field its lines held, each
one value written as a term's is. A sense of a said source is refused
as it is gathered where the source can never answer it: a unit that is
neither one of its shapes nor above one, a field it has none of, or a
term none of whose values its field's kind could hold.

A source that is neither the node's own nor said by its table is one
the node knows nothing of. A sense of it is taken where its unit is
open and is never told anything, and a saying of what was found of it
is refused whole, by a node whose table says no source in the words a
node built before this one answers with, `this node keeps what a
receptor finds of changes alone`. A node that has yet to read its
table, as it starts, says that first and then those words, so a reader
told so says its lines again.

What is kept of a said source rests with what changes hold. A node
that starts holds it apart, telling no cell of it, until its table is
read, and then takes it up again only where its table still says that
source and would still take it, the unit one of its shapes and each
field held as its kind holds it; what rested under another table is
let go, and its next line is told as new.

A node of a build before this one reads no `sources`, so a table that
says them isn't taken there and every unit is shut, those of `changes`
too. So a table gains `sources` only once every node named it is of
this build or a later one, and a node put back to an earlier build is
named a table without them. A cell's senses cross a link only within
its presence, which no node but its own machine's gathers, and each
node answers its own machine's cells from its own tray. What a room
is told over its link (`Senses`, above) is the one word of a source
that crosses: lines of a source by its name, as the answering node's
table says them. The ask crosses the other way, with the units the
room's cells sense though none of their terms, and the answering
node keeps those units as said there, refusing a source its table
doesn't say. So a node that asks another of a source is to take
its lines only as its own table says that source, and the two tables
are to say it alike; of every other source two nodes of unlike
builds never have to agree.

A receptor hands what it read to the node with `mycelium receptors
found SOURCE`, a line a unit on its input, at most 1024 to an ask. The
node takes them only from the person's own login, as it tells any
process that asks: a service of the person's account that is no
agent's unit is one. A cell's word of what a change holds is never
taken, since it would be told to other cells as the source's; on a
machine no person works on every process is an agent's, so nothing is
taken there on the node's own socket. A room's node, started with
`--worker-senses`, takes them of its worker's account on the worker
socket in its place, each unit so told marked as that account's word
([The Worker Socket](#the-worker-socket)). `changes` and the sources
its table says are all a node keeps anything of.

A line of a unit no sense here is of is dropped. One that is none of
its source's is refused whole and the rest are still taken. The
command prints how many units moved, held what they held, weren't
wanted or were refused, and says each reason once. It ends 1 where any
line was refused or the node didn't answer, and 64 for a word that
can't be a source.

The node keeps what each wanted change holds. Where a line moves it,
each sense that takes what moved is told: one of that unit or above
it, whose `on` names a field that moved where it names any, and whose
other terms each name a value the change now holds. What a sense is
told changed is cut to the fields it is shown, so a change of names it
isn't shown is no word to it. A sense newly taken is told at once how
each change beneath it stands, where its terms take what the change
holds, with nothing marked as changed. A sense of one change is ended
once that change is; a sense above it goes on. A sense its source can
never answer is refused as it is gathered, saying why.

Each sense has a record of what it was told: the latest of each unit,
of at most 50 units, the one told longest ago going first. Records are
numbered by one count a node, each by the count it last moved at. A
record goes with its sense. A change that ended is kept as it ended,
so said again it is no change, and a line of it that says no state
opens nothing again: only a state that goes on does. What a change
holds outlasts its senses, which come and go with each gathering, so
one said again is told how the change stands and its receptor's next
line is no change. It goes once no receptor has said it for a day, as
where its receptor stopped reading it without saying it ended, judged
at each gathering and each saying; and a node that holds as many
changes as it may lets go those no sense is of before it refuses one.

A cell reads its records with `mycelium sensed --cell ADDRESS`, a
JSON line a sense:

```json
{"cell": "5GV2AH", "want": "sense@1",
 "said": "changes/git.example/jsama/tern on=checks",
 "state": "taken", "why": null, "seq": 14,
 "told": [{"unit": "changes/git.example/jsama/tern/12", "seq": 14,
           "at": "2026-12-04T19:00:00Z", "changed": ["checks"],
           "fields": {"checks": "failing", "failing": "2"}}]}
```

`state` is `taken`, `refused`, with `why`, or `ended`. Each unit told
carries the count it was told at, and `fields` what the sense is shown
of what the unit holds now, a count as its digits and the names as a
list. `--after N` leaves out the records that haven't moved since the
count N, a `seq` read before. A count past the node's own is one read
before its node began the count again, so the cell is then answered
every record, and one that reads a `seq` below the one it holds reads
on from that.
What a record holds of a unit is its source's words, and in the names
a stranger's, never the node's own: a cell takes it as outside data.
On a node whose worker socket was ever said what a reader found, each
record, and each unit it tells, also carries `"by": "worker"`: how it
stands and what it holds are then the word of the worker's account,
any lane's, and a pointer to read the source by, never proof of what
the source holds.

`--wait SECONDS` waits for a record of the cell's own to move after
that count, an hour at most, and prints nothing where none did, so a
cell that wants to know as something moves asks once in place of again
and again. The node keeps the wait: it proves who asks once, as the
wait begins, and from then on reads by that session's own records, so
a cell that takes the address later is told nothing through it; the
person's wait follows the address, whichever session keeps it.
Another cell's record moving tells it nothing. One session waits by
four asks at once and a fifth is refused, as the person's own login
does on each cell it looks at, counted apart from the cell's own and
only for a cell that senses here, so no more than four a cell; an
asker that hangs up leaves its wait. A wait is an ask of its own to
the node, so one of a build that can't wait refuses it and the command
ends 69: were it a word more on a plain read, such a node would answer
at once, which reads as nothing having moved, and a caller that waits
again would ask on and on.

The node answers the session that is that cell: the one proved to
ask, as the session a run's work trees stand in is proved, whose
presence here goes by that address. An address is no secret, so naming
one proves nothing, and any other session, and any agent's process
that is none, is told why it holds none and nothing of the cell; the
command then ends 77. It ends 69 where no node answers, or one hangs
up on the ask or says nothing to it in time, or one of a build before
this does, or on a room one not started with `--worker-senses`.

The person's own login reads any cell's tray on its machine, as it
alone says what a receptor found: run from a terminal, `mycelium
sensed --cell ADDRESS` prints every record cut for that address,
of a unit open to some fences only too. Where no cell here senses by
that address it is told so and ends 77, waiting or not, so a mistyped
address never reads as a quiet cell. The person is told as the asker
of a run is: the process that asks is in no agent's unit and below no
pi, no session claims it or a forebear, and it bears no fence's marks,
which a fenced command keeps though it leaves its pi's line. So on a
machine no person works on, where every asker is an agent's, only the
cell reads its tray.

A harness's own tool asks as its host's own child, below no
pi-spawner, and names its session in `PI_SESSION_ID`. Where this node
takes that host's word, the session so named among those the host
proves is answered. A host may start a command its agent chose the
same way, so a session told only by that name reads the records of
units the table opens to every cell, which any session it might name
could sense itself, and of senses refused; and none of a unit open to
some fences only. A refusal it reads as any cell may: where the
refusal names the row nearest its unit, the session so named is told
the nearest among the rows open to every cell, and never one chosen
among those of a looser fence. A command below a pi-spawner is told
its spawner's session, whatever it names.

What changes hold, and the count, rest in `sensed.json` in the
receptors' folder, written whole beside it and moved over it, for the
node's account alone, one rest at a time. It is written and read as a
receptor's own record is: through the folder opened as itself, made
new under the name it is written by, and read only where it is a file
of its own, so a link or a pipe planted at either name is neither
written through nor followed nor waited on. No cell, sense or record
rests there. Whether the worker's account ever said into the tray
rests beside them, as `"lanes": true`, which nothing said to the node
clears and which goes only as the file does
([The Worker Socket](#the-worker-socket)). A node
that starts again counts on from it, takes what it holds as known, and
tells each sense afresh how things stand. It reads what rests as a
receptor's lines, so nothing else is taken from that file. Each unit
held takes the count as it moves: the count its last record moved at,
or the next where no record took the move, so no two units moved at
one count and which of the units still held moved after a count is
known whether or not a cell was told; a unit let go takes its count
with it. A count lasts only as the rest that wrote it does: a node
stopped before it rests counts on from the count that last rested, so
it may count other moves by counts it gave before, and one that reads
by count past a node's own run reads from nought once that node began
again. A wait is woken only by a record that moved. Those
counts rest in the same file under `moved`, by unit and apart from the
units' lines, which a node built before them reads as a receptor's
and would refuse with another word in them. A unit that rests with no
count of its own, none said, none the node has reached or one a unit
before it took, takes the node's next as the file is read, as every
unit of a file from before them does. A count
past 2^52 is no node's, so nothing of a file holding one is taken, the
node says so and counts from none, as with a file that is no tray's;
one counted on from 2^52 is still a count a number holds whole. A
change held as said after now, as a planted file or a clock since set
back has it, is held as said now, so it stands a day from then and no
longer. A node started before its clock is set so holds all that
rested to that early time, and lets it go once the clock is set over a
day ahead, each change then told as new when its receptor next says
it. Nothing of the tray is served by the daemon interface or crosses a
link.

### Forages

A forage is a cell's own purpose, with the research, plans and reports
it keeps for it. The node serves one for each cell of this machine that
works on a quest, keyed by the cell's address and gone with the cell,
read from the machine's quest store. A quest's own record is its hypha
([Hyphae](#hyphae)), and nothing of a forage crosses a link: each node
serves its own cells', and a reader gathers them as `mycelium forage`
does.

| Field | What it is |
| --- | --- |
| `cell`, `session`, `machine` | the cell, by its address, its session's id, and the machine it runs on |
| `quest` | the quest its purpose is written in, by id |
| `purpose` | the first sentence of the quest's Summary in its own words, at most 280 characters, or null |
| `status` | the quest's status, such as `active` |
| `documents` | each of its documents: `id`, `kind`, `title`, `stage`, and how many steps are `ticked` and `open` |
| `waits` | only when there are any, what the quest waits on its person for: `id`, `title`, `why`, `minutes`, `when`, whether it's `ready`, and when it was `raised` |
| `lineage` | `started_by`, the cell that asked this node to start it, else the orchestrator its presence names; beside one, `started_by_from`, `book` when this node's book of starts holds that start, else `presence`; `split_from`, the cell its presence says it split from, kept only as an address; only when there are any, `split_into`, the cells its presence says it split into; and `parent`, the quest its own sits under |
| `serves`, `relies` | only when there are any, the needs its presence says it took from other cells, and handed them: each `cell`, by address, `need`, what it was about, and `since`, an ISO time. A `need` is drawn on one line and cleaned as `for` is, its joiners capped at three in a run alike, though it keeps any noncharacter and is trimmed only of whitespace, then cut to its first 280 characters and cleaned and trimmed again, so it ends in no space, no joiner or non-joiner left joining nothing and no Khmer coeng with no letter to subscript, cut or not; a need left with nothing then passes its join over |

The node works out `started_by` and `started_by_from` itself and never
takes either from a presence's `lineage`. It finds a session's start in
its book by the holder the session is held by, which it matches by the
pid or wake file the session's own presence names, or, for a hosted
session, by a holder whose command names its session or conversation
after `--session`, so `book` says the node started a session holding
that holder, not that the session is the one it started. `book` is
only the book of the node serving the forage: a start relayed from
another machine is kept in the asking node's book alone, so here it
reads `presence` or has no starter. Of `split_into`, `serves` and
`relies`, an entry that names no cell by address, says no need or
dates it at no ISO time is passed over alone, and at most 64 of each
are kept.

A quest's id names a folder in the store, so one that isn't a plain
name of letters, digits, `-` and `_` is read as nothing, and a file is
read only when it's a regular file, never through a link. A quest the
store holds no record of gives its cells no forage.

The purpose is the quest's own words, so the node passes over what
isn't. Template guidance, a paragraph or a line that is one span in
`_` or `*` italics, is no purpose, and the words after it are. A
sentence ends at `.`, `!` or `?` before a space, but not inside paired
double quotes, where it ends at the closing quote when anything but a
lower-case letter follows. The first sentence is the purpose, a quote
in it kept whole, since a quest often opens with its person's own ask.
A Summary of nothing but guidance gives a `purpose` of null, which
`mycelium forage` says as "Its quest says no purpose yet." In the
front matter, a value left as YAML's null (`null`, `Null`, `NULL` or
`~`) says nothing, as an empty one does, while a quoted `"null"` is the
word. A `#` after a space or tab starts a comment, outside quotes.

Waits come from the launcher's waiting folder, `mission/waiting` under
the state home unless the node's `--waiting` names another: a file a
quest, named by the last part of its id, such as `KESTRL.json`,
holding `quest` and its `items`. The node reads it with the quest,
and again whenever a watch on the folder hears it change, or hears
the folder made anew. While it can watch at all, it also looks at the
folder every five seconds, since a watch can miss it made or removed,
as a Mac's was seen to, and reads it again then while no watch takes
it; every five minutes it reads each quest's waits again in any case.
A quest whose file is gone since the folder was last read, alone or
with the folder, reads its waits again. A file that is a link, longer
than 256 KB, not JSON, or naming no `quest` or another gives no
waits. An item without a `title` is left out, keeping the rest; one
without an `id`, or with an empty one, is known by its title, as the
launcher knows it, so two such items with one title share an id and
count as one wait, as the launcher counts them; and any other field
null or written wrong says nothing. Cleared waits aren't read, and a
forage whose quest waits on nothing has no `waits`. Beside the folder,
as the launcher keeps them, `settled.json` holds the waits its person
said are `done`, and `verdicts.json` the `items` the to do daemon
found `done` or `ready`, each by `<quest>:<id>`. A wait done either
way is left out, as the launcher leaves it out, and one found ready is
ready; one put off stays. Both are read again once changed, when the
folder is next looked at, and every quest held is read again with
them, since reading one reads them for all. One gone, a link, longer
than 8 MB, one that won't open, or saying it another way settles
nothing. One read whole but not JSON, as one caught halfway through
being written is, keeps what it last said whole until it changes
again, and on the node's first look has nothing to keep. The mesh's
own waits, the questions and holds still unanswered, are
`mycelium unanswered`'s.

A plan grows past 400 KB, so the node reads a quest off its runtime,
once a cell asks for it, and then only as it changes: a watch on the
quest's folder and its documents' folders hears each write, and a
document whose length and time are unchanged isn't read again unless a
watch heard it written. Every five minutes each quest held is looked at
again, for a change a watch missed, and those no cell works on any more
are let go. A quest is read on a shelf of its own, lent what the node
holds of it and taken back once read, so a forage asked for meanwhile
never waits on the disk. A presence beats every few seconds while its
cells seldom move, so forage watchers are told only when this
machine's cells came, went or moved quest, the beats within 250 ms
heard as one.

Ten thousand cells make their forages in time that grows with them,
within 64 MB. The target is 30 MB, the map's and the launcher's bound;
the gap is known, since each record carries its quest's documents,
about 5 KB a cell, made for each ask and never held. It closes by noon
on 18 November 2026, once the records are written as raw bytes, as the
cells' are.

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

A quest is a folder of the store whose name is a plain one, of at
most 64 letters, digits, `-` and `_`, and whose `README.md` is a
regular file. Its documents are that `README.md`, its `JOURNEY.md`,
and each regular file in `plans/`, `research/`, `briefs/` and
`reports/` named as plainly and ending `.md`, such as
`plans/PLAN-20261116-KESTRL.md`. Nothing else is a document:
attachments, scratch, sessions and memory are never named. Nothing is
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
node nobody asks reads no quest. Each look measures every quest's README and
documents and reads only the READMEs that changed, on a thread of its
own, so nothing that asks is held to how long the store takes. One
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
ask of its own, `Hyphae` ([The Worker Socket](#the-worker-socket)).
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
before 5 December 2026 refuses an ask that names none, as one it
can't read. A room's session asks for a document
of the worker socket, as `Hyphae` with a quest and a document, and
is answered the same.

| `document` | What it says |
| --- | --- |
| `{"Said": text}` | the document whole |
| `{"Kept": "Home"}` | its quest keeps its documents home |
| `{"Kept": "Token"}` | it holds something shaped like a token |
| `{"Kept": "Long"}` | it is longer than an answer may be |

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
document is sent on (ISXEG8, 1 December), which hold for every way
one is asked for:

- Only a document the quest's hypha names is ever opened, so nothing
  else is sent: no attachment, no scratch, no session and no memory.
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
  Link](#a-link)). The
  front matter is found where the index finds it, and the mark is
  looked for in each of its lines as written, through no reader of
  YAML, which would pass over a key written another way than it
  expects. A mark misspelt, quoted, set in, in any case or said on
  the line below its key is a mark still, so any word said for
  `documents` keeps them; only a quest that says none, or null, sends
  them. So does a README whose front matter doesn't close in its
  first 1 MiB, one that holds nothing, as one caught being written
  does, and one written two bytes a letter, since what each would
  have said can't be known.
- A document that holds anything shaped like a token isn't sent: one
  whose file's name says it holds a secret, as a carry judges a
  handover's files ([Carrying a Quest](#carrying-a-quest)), such as
  `research/the-tokens.md`; or whose text holds one of the shapes
  below.
- An answer is capped. A document past 256 KiB isn't sent, and none
  is ever cut short, since half a plan reads as a whole one.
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
  as a relayed start's asker does ([A Link](#a-link), `Relayed`), as
  the end SSH started is on a room. A session is neither. Said by any
  other asker they are dropped, the line reads as it would without
  them, and a line of its own says why:
  `names who asked, which this log leaves out: <why>`. It errs
  towards dropping them: where a person works a session runs as the
  node's account and can shed every mark of what it is, so the end
  SSH started there is believed no more than it, nor is any asker but
  the node's own process on a machine whose kernel proves no link's
  end, as a Mac. They decide nothing: who is answered, and what, is
  the same with them and without, and said once, as JSON of a shape
  a node doesn't read, they are taken as absent, never as an ask it
  can't read. A node older than the field ignores it, and an end older than
  it says none.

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

## A Held Session

`mycelium holds add -- <program>` starts a program on a terminal that
a holder of its own keeps, so the window it started in can close and
`mycelium holds <id> attach` take it up again from any terminal on the
machine. `hold` is the same as `holds`, and the older spellings,
`hold -- <program>`, `held`, `attach <id>` and `again <id>`, still
work. The holder is its own process, in a session of its own, rather
than the node's: restarting the node's service stops everything the node
started, and a closing window hangs up on its own session only.

`mycelium attach <name>`, where no hold of this login's has or had
`<name>` as its id, joins a session by its cell's name. It reads the
node's cells, finds the one `<name>` names as `mycelium cells <name>`
does, by its address in either case or by words of its title, and
reads that session in the node's `Sessions` and the node's own
machine in its `Machine` (The Socket). Each of those two answers is
waited for whole for four seconds, and one that doesn't come is said
as `it didn't answer within 4s`; the cells are read as `mycelium
cells` reads them. The words after `attach` are one name, joined by
a space, so a title needs no quotes. A session on another machine is
joined by becoming its `attach` words, which its node builds, so it
is joined on whichever machine holds it. One on the node's own
machine is joined by this command itself and its `attach` is never
read: a session in a pi host there is given the words its presence
says view it, which are that session's own text. So one held there
is joined as `attach <id>` joins its hold, and one in a pi host
there as `mycelium attach --host <key> --session <conversation>`
does, ending as that does, 3 once its host releases the
conversation and 69 where no host answers. Where a session runs is
what its node says of it, never what its cell's line does. On the
node's own machine the node reads that from the session's presence,
which names the process or the wake of the hold that keeps it and
the pi host and conversation it runs in, so there the hold or host
joined is one the session chose among those that stand. A hold said
for a session here is joined only where it is shaped as a hold's id,
and refused otherwise as `NAME says it is held as "ID", which is no
hold's id`. It first says which session
the name picked and what of it is joined, as `mycelium: joining
FAR001 (Far Harbour) on tern, held as 5e55aaaa` or `..., in its pi
host work-attended as c0ffee`, since a title, a hold and a
conversation are a peer's text. A hold's
id comes first: one held here is joined as before, and one that
ended here says how, whatever cell goes by the same name. A word
shaped as a hold's id, eight digits of lower-case hex, names a hold
alone and is looked for in no cell: the words a node says join a
hold here are this command with that id, which a window keeps past
its hold, and a cell's address is said in capitals; where nothing
is held as such a word, what is said ends `a word shaped as a
hold's id names a hold alone, so no cell was looked for`. An
address that is another cell's but for its case joins neither,
whichever was typed: `<name> could be A or B`. A name
that picks no session to join runs nothing and exits 1, saying why: that
nothing is held as it and no cell is named it, or why no cell could
be read; `<name> could be A or B` where several go by it, as every
session of one quest does by its title; that the cell is a machine,
a receptor or a builder, and only a session is joined; that the
session isn't held, so only its own window joins it; that it is
held, or in a pi host, on a machine no link of this node's reaches
now; that its host says no conversation to join it by, or is no
host of this realm; that its node didn't say its sessions or its
machine; that it went as it was read; or that the words that join
it didn't run, naming them. One picked whose hold has gone says, as
`attach <id>` does, that nothing is held as it. `holds <name>
attach` reads the same. An attach asked through a machine's link
key takes a hold's id alone, and `attach --on` that names neither a
hold's id nor a host and its conversation is a usage error, 64.

`mycelium attach`, with no name, joins the cell that has needed its
person longest. Of the cells standing `needs-you` (`mycelium cells
--standing needs-you`), it takes the one whose session's want began
first, as `wants.since` in the node's `Sessions` says, one that says
no time after those that do, and of two that began together the one
whose name sorts first. It joins that session as a name joins it.
One that can't be joined from here, as a session in a window of its
own can't, is said, `mycelium: NAME needs you and isn't joined from
here: WHY`, and passed over for the next, so what is joined is said
after what was not. It keeps nothing: a cell joined and left
unanswered is the one joined again. Where no cell needs the person
it says `nothing needs you`; where none that does is joined from
here, `no cell that needs you is joined from here`; where the cells
can't be read, `no cell that needs you is read:` and why; and it
exits 1 at each, having run nothing.

A holder whose program has ended for good keeps how, beside where its
record was, as `<id>.ended` (mode 0600): `{"id", "command", "since",
"at", "code"?, "signal"?, "tail"?, "asked"?, "typed"?}`, `code` its
exit code, `signal` what killed it, neither for one that never started,
`asked` true where it was ended as asked, `command` at most its first
32 words, each cut to 200 characters, and `tail` at most the last 12
lines of the last 8 KiB its program showed, never the holder's own
lines, stripped of escapes and of marks that reorder a line, each cut
to 200 characters. Once a key is typed in it nothing is kept, not even
what came before, and `typed` is true, so its tail isn't read as the
program's last. An escape left open ends at its line's end. A program
that can't be started again keeps why as its tail. `holds <id> end`
marks `<id>.ending` with the pid it tells, or nothing for a hold whose
program isn't running, before it tells the program, never waiting on a
pipe there, so a program that ends on being told is kept as asked, as
is a hold ended before its program started. A mark naming another run
counts for nothing and is taken away as it is read; one naming this
run stays until the holder's files go, after its record, so a node
that reads it as the program hangs up finds the mark or no record. A
terminate signal or hang-up with no mark, as a machine shutting down
sends, isn't asked. It is written
before the record goes and again, only over what was written first,
once the last output is read. `mycelium holds <id>` and its `attach`,
asked after it, fail saying how it ended, when, and those lines, or
that they aren't kept as a key was typed, so a
hold that died as it started says why; one that won't read, or that
isn't a plain file, is said to have ended. A hold taken again as that id
forgets it, and one past a week goes, with any left part written, as
the next hold starts or ends. It lives in the login's runtime folder,
which a login that lingers keeps until a reboot, or else the temporary
folder where there is none, or a Mac's cache folder, on disk all week.
The node sends none of it over a link; only what runs as this login
reads it. An attach asked through a machine's link key is told only that
nothing is held, and that the session ended, never how.

`mycelium holds <id> end` asks the node `{"End": {"held"}}` to end a
held session for good, on whichever machine holds it: here, or over the
link reaching that machine (`End` above), never by SSH. The person's
own login ends any. A session ends one only on the machine where both
run, once that node's record of orchestrations proves it orchestrates
the held session's quest, as an ordered carry is proved; a presence
naming its orchestrator proves nothing. A session no open quest's
record holds is judged by the record of quests that ended, served as
`ended-quest` (`records` `quests`, `key` `id`), whose one quest
holding it in `sessions` names its `orchestrator` by address: the asker
must head that orchestrator's open quest by this node's record and by
that quest's record, and the mesh must put the ended quest's sessions
and the asker in that orchestrator's group. Only that orchestrator
ends them so, never one above it. A session also ends the hold it
runs in, here, once the kernel shows its process below that hold's
program; a parked hold runs none. A fenced session, told no hold's id,
asks `mycelium holds self end`, which asks the worker socket
`{"EndOwn": {}}` (The Worker Socket) and ends only the hold the kernel
shows it below. The cell this node's book of starts names as having
asked a start held here ends it as its starter, orchestrating
nothing, and the log says whose start it was: a hold whose program
parked before any session ran has no session and no quest, so no
orchestrator could be proved of it. The book names no starter of the
person's start, and none is taken of a hold two sessions claim, so no
cell ends those so. The cell the book
names as having asked a start that landed on another machine,
proved to be that cell, ends it there as its starter: the link sends
it as such, and that machine's node ends it only where its own book
took that start as relayed from this machine, logging the hold, the
cell and the machine, the log stamping when: an agent's, or the
person's where a link its key proved relayed it, since where the
person works a link's end relays as the person, so an agent's start
sent from afar lands there as theirs. The asking node sends the end
only for a start its own book says that cell started as an agent, so
no cell ends one its node booked as the person's. A machine where the
person works takes such an end only from its node's own process or an
asker it judges the person's, so it refuses those an agent asks there.
The end goes only over a link whose far key proved it, as one this
machine dials to that machine by ssh is, never over one that machine
dialled; but between two rooms it goes over the link either dialled,
where something proved the sibling (see what a worker is asked,
above). A room's session reaches no node's own socket, so there
`mycelium holds <id> end` asks the worker socket
`{"EndStarted": {"held"}}` (The Worker Socket), which ends only the
lane that session's cell sprouted on a room beside its own, from
the hold it sprouted it from.

Once the cell the book names as a hold's starter has ended, no
session on any machine standing at any address it goes by, nor as a
session its open quest's record attaches, since a carried session
runs under a new address, that
hold's end passes to the starter's own orchestrator, and past it
only to the person, who ends any already. A starter last seen on a
machine out of reach isn't taken as ended. The orchestrator is the
one this node's record of orchestrations names first above the one
open quest whose id ends in the starter's address, never one higher,
which the quests' record must name too; or, where no open quest goes
by it, the one the record of ended quests names. Where more than one
open quest goes by it, or none does and more than one ended quest
does, nobody but the person ends it. A hold two living sessions
claim has no one starter, as every reader of the book holds it. Either way the
asker must be that orchestrator by every record, as an ordered carry's
is proved: this node's record says its session goes by that address
and heads that orchestrator's open quest, whose record holds the
session, and the mesh puts it in that orchestrator's group. The
asker's word is never taken for who it orchestrates. It must say how
the hold's tree stands,
`mycelium holds <id> end --tree handed-back`, `pushed`, `clean` or
`drop`, and its word is kept only in the end's log line, beside the
quest the work returns to: the end takes away neither the tree nor
the session's log. The machine holding it refuses while the starter
stands there, while no presence there shows the hold, as what it
does can't then be told, while any session in the hold is at work,
waiting on a job of its own (as its presence's `waits` says, or a
background lease or the harness's jobs note there, which the idle
notice reads too, or while those can't be read), or waiting on the
person, or steers wait unread in the inbox of any
address it goes by, or that inbox can't be read, since only there are
its presences and inboxes at hand. A parked session still bars it by
its unread steers and its question to the person, since its holder
starts it again on either; one whose pi quit bars it by its steers.
The jobs are read between two looks at the sessions: the earlier as
the node last judged them before the read, the later of a judgement
begun once the jobs were read. A session in the hold that came
between the two, or whose state, since when it stands so, or last
turn's end changed between them, bars the end, since the jobs' read
may have missed what it took up meanwhile. A presence may say
`changed`: an ISO time, a string written as `at` is, which a harness
that says it writes as it first writes the presence and again each
time its session goes from idle to a run or from a run to idle, and at
no beat. The node reads it where it reads as a time no later than the
node's own clock as the later look is made, and a change in it then
bars the end too. A `changed` that is absent, no such string, or ahead
of that clock says nothing, and its presence is read as if it said
none. A session whose presence says none of the three as a time, read
so, bars the end where that presence was written again, so a beat of
it between the looks does: a harness may say since when only while a
run is under way and a turn's end only once a model call has ended, as
pi's does by its owner's reading, so a lane idle since it started may
say neither, and is told by `changed` once its harness writes it. Each
mark is compared as it is written. A change the store's watch hasn't
told it of by the later look may still be missed. Where the sessions
aren't judged again within ten seconds of the jobs' read the end is
refused too, sooner than a node relaying the end stops waiting for its
answer where the jobs' read itself was short. Either is to be asked
again.
Each refusal opens with its word, as a link's answer is
plain text: `no_word:` where the tree's standing goes unsaid, `busy:`
(for one at work or waiting on its job, or one that came or changed
since the node judged its sessions before reading its jobs),
`unreachable:` (for a starter out of reach, a hold no presence
shows, or sessions not judged again past the jobs' read),
`waits_on_person:` and `unread_steers:`. Over a link, the end crosses
as `{"Orphaned": ...}` (`End` above), and the link hands it to its
node as `EndOrphan`.
Anyone else is refused, saying why. An id held here is ended here;
one held on more than one other machine is refused. Another
machine's hold is known by the presence of the session running in
it, or, where none does, by the node's
book of starts, which keeps the machine each start it holds landed
on, up to 2048 of them and the newest of each hold that lives, on
disk, so a node started again knows. The
book forgets nothing a hold ending does, so an end it routes says so,
and what that machine answers may be that it holds the id no longer.
A machine sent an end is waited on for the hold's ten seconds and
the thirty a steer is answered in; one silent past that may still
end it. A holder that no longer answers on its socket has
its stale record taken away, and nothing it names is signalled. One
whose record is longer than is read (below), so that what it names
can't be told, stands in no list. An end asked of its own machine's
node is answered as one of an id held nowhere, since that node
looks in the list first. An end that reaches the hold without the
list, a person's over a link, a starter's of a start it relayed or
that of a sprout never present, is refused while anything answers
at its socket, nothing signalled and nothing of it taken away;
once nothing answers, such an end takes what it left as a stale
record goes. The
program's process group is told to end (`TERM`) and has ten seconds,
then its holder is told; what still runs is killed, and the answer's
`ending` says which, `gently` or `killed`. Its record and socket go,
and its presence leaves the sessions as its program's ends.

Each holder serves `<id>.sock` in `<runtime>/mycelium/<realm>.held`,
on macOS for now in the temporary folder (The Socket),
reachable only by its account, beside
`<id>.json`, which says what it holds: `id`, `command`, `folder`, the
`holder`'s and the program's `pid`, `since`, `parked` while it is, and
the `windows` joined to it that said which they are, the latest last. A
window leaves the record the moment its terminal leaves, and both go
when the program ends. `mycelium holds` lists every record whose
holder still runs, and `mycelium holds <id>` prints one. A record is
read only as a plain file of at most 8 MiB, opened without waiting
and through no link: a pipe, a link or a file that goes on, left
among the records, is passed over as one that doesn't parse is,
wherever what is held is listed. A record passed over for its
length is named in the log of whatever read it, once for each
record's path while that process runs, and not again where it
comes back within the bound and passes it once more, since its
holder may well run and stands in no list meanwhile. Each start of
the program, the first and every one after a park, has the person's
environment as their service manager has it then (systemd's user
manager's `Environment`, read with `busctl`), over the one its holder
was started with, keeping only the holder's `PWD`,
`OLDPWD`, `SHLVL`, `_` and `TERM`, and its own `PATH` first, with only
the manager's folders it lacks after it, since the shell it was started
from puts there what the manager never hears of, such as a developer's
own tools a program runs as it starts. A holder can be started hours before
its program, by a node at login or by a hold from a window whose opener
began long ago, and a variable the person's configuration gained since
would otherwise never reach it. A manager that doesn't answer within two
seconds, or a Mac, which has none that lists it, leaves the holder's
own. The program is told its id in `MYCELIUM_HELD`, and loses
the variables naming the window it started in. It is in the realm it
is held in, told in `MYCELIUM_REALM` after the login shell's profile
runs, since a profile says the machine's own realm: a session started
in another realm of a machine in two would otherwise join the wrong
mesh.

A program whose words resume a session, after `--session` or
`--session-id`, whole or within a shell's words, waits for its turn
before its first start, so a restart's sessions come back a few at a
time. Its holder says `held` at once, records it `parked` with a
`pid` of 0, and asks its realm's node for its turn, as
`{"Turn": {"session"}}` or told while it waits (below),
holding the connection open. The node answers `"Turn"` at once for a
session no record names, which has nothing to resume, and otherwise
once fewer than 4 resumed sessions are on their first turn. A turn
ends when its session is heard idle or ended by its new process, one
that was working only once heard working again or idle for 10
seconds, or after 60 seconds.
Those waiting go in order: sessions whose record wants their person
for a `question` or an `approval`, then those that were busy, then the
rest, each in the order it asked. Every joined window says it is
waiting, and a key typed in one starts it at once, leaving the queue.
Only a key does: `<id>.wake` written beside its record as it waits
starts nothing, and is taken away once it starts.
The queue is the node's memory only: a node that restarts, isn't
there, or doesn't know turns answers or hangs up, and the program
starts at once, as before.

A holder may ask `{"TurnTold": {"session"}}` instead, and is given
its turn the same way, told while it waits: where its turn isn't
given at once the node answers `"Waits"` as the wait begins and again
each second, and then `"Turn"`. A turn given as it is asked is
answered `"Turn"` with no `"Waits"` before it, and a second of the
holder's own that finds its turn given says `"Turn"` in place of
that second's `"Waits"`. A turn given between its seconds, as by
another holder's look, an ask or a start weighed, which is most
turns where more than one holder waits, follows the `"Waits"` its
last second said, by anything up to a second. A node that took the
ask and says nothing for many of those seconds won't answer, which a
holder asking `"Turn"` can't tell from its place in the queue. A
holder the node can't tell has gone, and leaves the queue as one
that hangs up does.

A holder asks so first. Once it has heard `"Waits"`, one that then
hears nothing for 10 seconds starts its program, as it does where
its node isn't there, and says so on its own log, which is the
node's where the node started it and nowhere where a terminal did:
ten of the node's seconds, since a node busy with a hundred holders
may be late with some, and starting them all then is what turns are
for stopping. One that has heard nothing at all waits 15 minutes before
it does, as long as a node started on a build it took has to take
clients: a node that has just started takes none until it has read
the messages its store held, which takes minutes on a busy machine,
and its holders ask meanwhile. A node that refuses the ask as no
request it knows, as one older than it does, answering
`not a request: unknown variant` naming `TurnTold`, is asked
`"Turn"` and waited on however long, as before; refused that too,
or refused for any other reason, the program starts at once. A
holder that was running before it could ask so asks `"Turn"` until
its hold is started anew, and one running keeps the bounds of the
build it started on.

A parked program (below) that `<id>.wake` or a steer wakes asks for
its turn the same way before it starts, where the command it starts
with resumes a session, and stays `parked` in its record until then:
a word sent to every session wakes every parked one, and they would
otherwise all start at once. A key or a focus in a joined window
starts it at once, with no turn, as does a program that restarts by
its own word, which never stopped, or tries its pi host again by
itself. A command named in `<id>.next` as it waits its turn is left
for its next start.

A program that exits with 75 (sysexits' `EX_TEMPFAIL`) is parked, not
ended, so a session waiting idle can give its memory back. Its holder
keeps its socket, its terminal and every window joined, says `parked`
with a `pid` of 0, and starts it again on the same terminal when a key
is typed in a joined window, the key itself going nowhere, or when
`<id>.wake` appears beside its record. The program is told that file's
path in `MYCELIUM_WAKE`, and the holder takes it away once it has woken
the program. It starts the same command again, unless the program wrote
`<id>.again` as it parked, a JSON list of a program and its arguments,
which it is told the path of in `MYCELIUM_AGAIN`: so a session started
as a bare `pi` comes back to its own conversation. That command is the
one started, and the one the record says, from then on, and the file is
taken away once read. A command named from outside, in `<id>.next`,
wins over it, since a program names itself: a pi held on an old
conversation would otherwise write that one over a newer one named for
it while it ran. `mycelium holds <id> again -- <command>` writes that file
whole and wakes the program if it is parked. A program may also write
`<id>.steers` as it parks, whole, told its path in `MYCELIUM_STEERS`:
`{"inboxes": [<folder>, ...], "wakes": {"acts": [<act>, ...], "talk":
<bool>, "resumeWithWords": <bool>}}`, the steer inboxes it reads and
which steers wake it. While it is parked its holder watches each of those
folders, not recursively, and wakes it as a steer lands there whose `act`
is one of `acts`, a `resume` with `text` when `resumeWithWords`, or `text`
with no `act` when `talk`; it looks once as the watch begins, and the
look a second watches for an inbox made later. The steer stays for the
program to take, and the file is taken away once it has woken the
program; a holder that finds none, or can't read it, wakes it as before.
A program a node started
runs through the login shell at every start, not only its first, since
its holder has only the node's environment, where a bare `pi` isn't
found; the record says the program, not the shell. One that can't
start again stays parked and says why on its terminal, and the next
wake tries again, with any command named since. A parked program is no
work: it keeps no machine awake and holds up no handover.

A program that exits with 79 quit though nobody asked it to, as a pi
whose own code gave up does, and is started again at once on the same
terminal, as one that restarts is, never shown as parked: its window
stays rather than closing on the person. Its run's end warns in the
journal, as `quit unasked (exit 79)`. One killed by `SIGUSR2` quit
unasked too, as a pi does when a name lookup it can't cut short holds
its exit, and is started again the same way; it warns too, its
journal line naming the signal. So does one that exits with 128 and
that signal's number, 140 on Linux and 159 on a Mac: a session a
room runs is the child of a first process of its own, which ends so
where the signal ended its pi, and its holder sees no signal. It is
started again the same way, its journal line naming the code and
the signal a first process says by it; a program exiting so of its
own accord is too. One such quit with three others in
the minute before it is parked instead, so a program that quits as it
starts can't start forever: every window, and each joining while it
is parked, is told why, and the journal warns that it was parked,
with `MYCELIUM_PARKED=too-often`. A key in its window starts it
again, with as many quits as at first, and a wake file left beside
the quit doesn't. A message doesn't wake it, since nothing marks it
parked for one to find.

A program that exits with 69 (sysexits' `EX_UNAVAILABLE`) having
written `<id>.gone`, told its path in `MYCELIUM_GONE`, is kept as a
parked one is, with its windows, and each window joining meanwhile,
told the pi host is away; the line is drawn again over anything the
ended run shows after it. `attach --host` writes it and exits so once
its pi host stays gone past its patience for a restart, never answers
its first join, or isn't there to join at all. The file holds the
writer's pid and `away` or `unseen`, and the holder heeds it only from
the process it started, so a process under it saying so for its own
reasons ends the window as any exit does, said on the node's log; one
holding nothing, as an `attach --host` from before wrote, says `away`.
It reads at most a few bytes of it, from a plain file only.
`attach --host` writes `<id>.reached`, told its path in
`MYCELIUM_REACHED`, naming its pi host, whenever that host answers
it, and the holder keeps that file until it ends: a socket missing,
or one nobody listens on, with none written for that host says
`unseen`, and the window says no
pi host by that name has run here since it opened, as for a mistyped
realm or a host taken away, rather than that its host is away; it
waits and tries again all the same, as one not yet started may come.
A program exiting 69 with no such file written, as a tool that is
unavailable may, ends as any other. The program starts again as a
parked one does, at a key, a focus or `<id>.wake`, with any command
named since in `<id>.next` or `<id>.again`, and also by itself: 15
seconds on, doubling after each try that finds the host still away, to
at most two minutes. So a window held on the machine of the pi host
it attaches to joins that host again once it is back rather than
closing. A window on another machine's session, through SSH or
`attach --on`, carries no `MYCELIUM_GONE` there, so it still closes.
Before 19 November 2026 a holder ended on 69. It still ends on any
code but 75 and such a 69, such as 3, an attach whose host let the
conversation go back to plain pi, even with `<id>.gone` written.

A program may also write `<id>.parked`, empty, just before it quits to
park, told its path in `MYCELIUM_PARKED`. Its run is then kept parked
however it ends, a signal's end included, as though it exited 75: a pi
whose quit hangs, as one on a Mac did on a name lookup, is ended by a
signal, which says no code, and its holder would otherwise end its
window. The file is taken away after each run, so a later run's end is
judged on its own word. A run ended by a signal with no such file
written ends its holder, as before 21 November 2026. A room's session
may not write in the folder of holds, so it runs
`mycelium holds self park`, which asks its node to write the file,
`{"ParkOwn": {}}` of the worker socket (The Worker Socket), prints
its answer and fails where it is refused or answered neither; told
no worker socket it marks nothing and says so.

A joined terminal sends frames of a tag byte, a two-byte big-endian
length and what it carries: tag 0 is bytes typed, and tag 1 is its size,
rows then columns, two bytes each, sent on joining and on each change.
Tag 2 is the window the terminal is, as JSON in a session's `window`
shape, once on joining when it can say: `mycelium holds <id> attach` in a kitty
window says its id and kitty's socket.
The holder sends back the program's output as it comes. Any number may
join at once; the program takes the latest size it was told. One joining
at the size the program already has makes it one column narrower first,
so the program draws itself again. One that falls so far behind that it
misses output is caught up the same way, given the modes again and the
program nudged to draw itself whole, and the holder says so on its log,
so a window never shows a gap. Leaving is closing the connection;
the holder closes it once the program has ended.

## Coming Next

Each lands behind a seam above, or as a seam of its own:

- **The node's own log:** messages and presence numbered per machine, so
  catching up is one question, "what do you have from machine X after
  number N?", in place of the mesh's folders.
- **Places and what they can do:** a machine says what it is, and the
  node places work and starts it held on whichever machine it chose,
  which admits or refuses it on its own facts. The launcher and pi
  already start sessions through it, and work needing a tool goes where
  the realm's kit holds it; next, a place says what it offers, such as
  evaluating and building for a system, so work that needs it is placed
  there, and a provider's offer promises the kit its machine would carry.
- **Providers:** programs beside a node that offer shapes of machine
  and make one for a start that may cost (`"Offers"` and `"Start"`,
  above), reach it and let it go, such as Aquifer's, which lives
  outside this repository; next, each says when one is lost and what it
  cost. A machine a provider made shows as a place like any other. A
  machine that can't dial out is dialled in, through its provider's
  program (`--via`, above), reaching a node that answers links on a port
  only its own machine can reach, which is next.
- **Connections of the node's own:** machines dialled by key, found on the
  network without a cloud, and encrypted always, behind `Dial` and
  `Discovery`; membership then checks the realm's enrolled keys. SSH
  and providers' programs stay the only dials until per-pair keys become
  the burden, or SSH itself makes a link miss 5 ms.
