## The Store

`store::Store` is where a node keeps messages and presence on its
machine. Today that is the harness mesh's own folders
(`store::folders`), so pi sessions go on reading and writing them
unchanged while the node carries them between machines:

- `messages/<id>.json`, one per message, the mesh's own shape.
- `presence/<session>.json`, one per session.

Every file is written whole, through a dot-file renamed into place, as
the mesh writes its own.

A presence file that says a machine carries a session stands for
that session only under the session's own name: that name letter
for letter, or a name under which the folder gives the very file
it gives for the session's, as a volume that folds letters' case
does. Under any other name, or saying a session of no name the
mesh gives, it stands for no session and holds no place, since
no end of a link writes one so: a presence put for the session
its name is of is written over it, and each store that reads the
folder says so once in its log, of the first such file it meets.
A file that says no machine is not asked this.

A presence names its session in its own words, so two files may claim
one id, as where one is laid under another session's name. The node
holds one session of each id, by rule and never by the order the files
are read: a living one (busy or idle, its presence not saying it
parked) over one that isn't; of two living, this machine's own; else
the least by machine; else the one whose presence says the later `at`;
and of two alike in all of that, the later as the store lists them.
A judgement of the same claimants so tells a watch nothing, where each
was once written over the other at every judgement, and a parked
leaving record never stands over the living one. A far machine's word
of an id held here is refused as it comes and held by its link, so it
never stands beside the one held.

That holds of two files judged here alone: a session parked here this
boot stands over a far machine's living word of it too, and the word
is only refused. Where a link has held such a word 106 seconds, and it
says the session lives there (neither parked nor ended), the session
is held twice, unless every word of it that is this machine's own
says it ended, which holds its id here and no session. A link reads
that from
the presences once for each time they move, and takes an id as ended
only from a reading that was whole and left no file out: until it has
one, such an id is said held twice still, and one that stands here
again is left out until a reading holds its word. 106 seconds is
as long as a link waits for a session carried from one worker
machine to another to end at the first, sized to that end said
late, held, and held once more where the first one's link is made
anew (A Link, below), and
no bound on a carry: a large tree's carry may take longer, so
nothing that
acts on `twice` may lean on it as one. Each link says those it holds
so to this machine's node, the 64 least and a count of the rest; one
another machine dialled says them on the line that carries its node's
asks, and a node that refuses that line hears none.
A machine's links are read as one, and what a link said goes with it.
The node's record of the session names those machines, least first,
as `twice`, only where the session is held here, and nothing acts on
it. A stub a home node passes on is counted as that node's own word,
so a machine named may be one that only passed a stub on, where the
stub says the session lives on the machine it names. Where two worker
machines that link only their home both hold a session, home keeps the
word of the first to say it and may pass the second a stub of it: only
where it does, and the first's word says the session lives there, does
the second worker machine's record name home, and neither the first
worker machine's record nor home's names any machine. A stub that waits
behind its machine's own word, of a session not held here, is counted
among a link's 64 too where it says the session lives, though no record
says it.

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
for want of space in either folder replaces nothing. The copy is put in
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
log says each time it is newly found otherwise. Found the account's
alone again, it is read as it stands, a file another account left there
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
idle by no node and no easing carries it,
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
must have space for a week of messages; each listing reads the names in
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
or a holding's, is opened for its account alone to write in place and
for any to read: no mask the node runs under gives another account leave
to write it, and a mask may take the others' leave to read it, as it may
of any file the node writes. An end from before wrote each for its group
to write. A file of the account's own that its group or any other
account may write in place says nothing of who wrote its words, since an
account that may write in the folder could have given it any, and a name
to go with them by a rename. So such a file with no copy is none of the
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
account's. Nothing a worker machine held then goes unread. The log says
how many it took and how many it couldn't, which are judged as any file
laid is. `presence.first-closed`, `leases.first-closed` and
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
closes with the opening. So for their week the messages a worker machine
held then are on disk twice, as those the account puts are.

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
- it says no more than the home end of a link lets a worker's session
  say, nor than a worker's socket takes: nothing of a shape the mesh
  does not know, as an `intent` that is none of its words or a `to` that
  is no list of words; no `from` that reads as a receptor's name; no
  hold, pivot or end of a hold; nothing to the whole machine or
  answering what was; no group beyond a worker; no more than 64 targets,
  nor one longer than 128 bytes; no `supersedes` of another sender's
  message; an `omni` only within a worker's bounds; and none of
  `worker`, `heardFrom`, `fromRealm`, `forRealm` and `filed`, which only
  a node writes. A message it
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
- it says an `invite` only to a group a worker's session may say to, as
  a worker's socket lets a session invite.

So a harness's line for its own session is read, and it speaks as no
session held elsewhere and as nobody. It can speak as any session held
on its own machine, since every session of a worker machine is one
account: that is open, and closes when no harness lays a message of its
own. Its `pid`, `at`, `hosted` and `proposes`, and any field the mesh
does not name, are read as the file says them, where a worker's socket
writes a message again with its own: that is open the same way.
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
with none: a read of a file with no copy needs space to write one. The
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
what a worker machine held before its folder was closed, sent again
after, wakes no session. Such a file under the mark is written over
besides, so the node is told of a file it reads, and still wakes none:
the end from before that wrote it woke its sessions then. A `session` at
the top of the file is none of its words there, since no put says one:
an end from before wrote a far end's as it came, and such a file, passed
over at the first opening and refused after, is kept so when its message
is sent again. Put in any other words it is new, and written over the
file. So an account that may write there and knows a message's id and
words before it comes can lay it first, and have it come as not new:
that is open, and does no more than taking the file away after would.
Nothing else standing in `messages/` decides a put. A day's folder that
can't be opened, a file or a link under a day's name, a link under the
message's own, or a file there that can't be read for what it is, each
reads as nothing there, since any account that may write in the folder
can lay one and a put that failed for it would keep no message of that
day. So a message an end from before wrote into a day's folder that
can't be opened now is put again, and wakes its session twice. A folder
laid under a message's own name still fails that message's put, by an
account that knew its id first. The tidy still moves and lets go of the
files in `messages/` by name and age, whoever wrote them, and reads one
there only to know a hold that stands.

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
named group it is in, an answer to a question it asked, whatever the
answer is sent as, or a question answering any message it sent, never
one it sent itself. Any other answer to a message it sent waits for
its next start, as on its sender's machine. News or a finding wakes
none but as such an answer: a link reads no presence's word of who
leads its session. The parked sessions are
those whose markers in
`~/.local/state/pi/agentic-harness.pi/park-workflow/parked/` were
made this boot, beside the steer inboxes. A marker that names its
boot, as `boot`, was made this boot where that is this boot's id,
whatever its file's time, so a clock that steps ends no park. Such a
marker is held as made this boot too while this boot's id can't be
read, since nothing judges it then; one that names none, where its
file was written since the machine started. Where a fault of the
moment keeps the node from reading a marker, as when the node is out
of open files, its session isn't woken for that message: the node's
journal says how many were left unread and by what fault, and each
such session reads the message at its next start. Each is woken by
writing
`{"session", "messageId", "at"}` whole as the file its marker names as
`wake`, as the harness does. Only a marker this account wrote, in a
folder no other account may write, is read, and a wake is written only
in such a folder, so a marker another account wrote can't name a file
of this one's to be written over.

A worker machine's sessions run as an account of their own, so a
message a worker's link carries in wakes less: only a question or hold
to a session's own address or such an answer to a message it sent,
never a question to a group nor a
pivot but as such an answer, so one session there can't start a
turn in every session of a group here. A worker's link
wakes at most 6
sessions a minute; the rest read theirs at their next start, and the
node's journal says how many were left and from which machine.
Only the launcher such a machine declares for a fence drops a start to
that account, so a fenced start it declares no launcher for is refused
in one line before anything begins, never started as the node's own
account under pi's fence alone.

A worker machine's parked session is woken by its own node. Its park
marker is its own account's and names no wake, the folder of its holds
is the node's alone, and a line a session sends on its own worker
machine passes no link, so neither a sender nor a link can wake it.
Where a node's sessions run as an account of their own, and nowhere
else, it judges each line that lands in its store, by a link or by its
own worker socket, against the sessions of its machine as a session's
sender judges one at home: a pivot reaching it, a question or hold to
its own address, such an answer to a line it sent, on this worker
machine or another. A question to a named group wakes a parked session
on a worker machine only as such an answer or where it names the
session's own address beside the group, and news or a finding wakes none
but as such an answer: a node reads no presence's word of who leads its
session. A session's `at` is its
harness's word, written anew at each start of its process and each
change of what it says, which one at work makes about each half
minute and one that waits only where another's act changes what it
says. A far one reaches a worker up to about ten minutes late (see
`Presence`, below). A node's own store
may keep a far session's file five minutes behind what its machine
last said of it, and until its link's next keep past that, which
comes each minute: behind in its `at`, and in what it says of the
run it is in and of the work it shows, which are `began`, `busy`,
`carryLeaves`, `changed`, `code`, `doing`, `events`, `footer`,
`landings`, `load`, `mission`, `questInfo`, `shares`, `since`,
`state`, `step`, `stepDetail`, `strip`, `title`, `trees`, `usage`,
`waits` and `worksOn`. Any other word that moves is written at
once, one no list names among them, with all the file was behind
in, and so is a `state` that moves to `parked` or from it, a word
whose `at` is five minutes on from the file's, and one that moves
more than its `at` under one no later than the file's. What reads
through the node reads each word as it was said meanwhile. A node
that
ended holding one so starts again reading that much further behind;
a mark of out of reach made while it ran wrote it. That is so only
where the mesh's root and its folder of presences are that node's
account's alone to write in: where another account may write in
either, each far word is written whole and none is behind its file.
A session held
only as the stub a home node relays of another machine's session,
which says `relayedFrom`, says no `at` as a link keeps it, and
with none it is read as no session at all. Where such a stub says
`wants` or `looks` the node lists a row of it for its readers all
the same, and lists it still once it says neither, while it is
told and lives (see The Daemon Interface), and it is a session to
nothing else. One kept with an `at` that
is a string, as a store from before links took it away may hold,
is read, where the rest of its body reads, as a session of the
machine that relayed it, under the first name it lists that is
an address or, where none is, its id, and as none where that id
reads as a source's name, whether or not the `at` reads as a
time; one kept with an `at` that is no string, or with another
word of a kind its reader takes none of, as a title that is a
number, is no session either. A session a
machine tells of itself cut to a stub's fields, to those and what
more a worker machine beside is told, or to fewer (`Presence`,
below), is no relayed stub: the cut leaves out any `relayedFrom`
it says, so it keeps its `at`, and it carries no `ended` field.
One told whole that says `relayedFrom` is kept as a stub is, with
no `at`, by a node that hears its machine as no worker (The
Socket, below). A session whose own word says an `ended` that
isn't null is read by a link as standing no longer in this much,
though the process that wrote the word runs on, as a pi that goes
on to another session does, and though the word is another
machine's, kept as it was said: it is said to no end as living,
no stub is told of it, it holds no address against a worker's
word, no file of its quest goes at its machine's word on its
account, and on its own machine a line for an address it alone
answers to is found to have reached nobody (A Link, below). On each
node whose store keeps the word standing, its own machine's or
another's, its own id it holds against a worker's word for as long
as that store does.
The end of a session is told by an
`Ended` frame of its own, whole or stub, at the pass that finds it
no longer living; where the link drops before that pass, the
hearer reads a session whose body says no `ended`, or says it
null, as out of reach, not ended, until a link with that machine
says otherwise or the node lets it go. One way it does is by the
day (below): once the session has been out of reach over a day,
where the node reads no record of its machine and no link claims
that machine. The day is counted from when it went out of reach,
and the record's going starts no count. That is not the one way,
and these words list not every one: a machine that is said
stopped or whose line goes may take its sessions with it, as is
said where that machine's own leaving is (A Link, below), and so
may one the node made and lets go. One told whole
whose body says any other `ended` keeps the state `unreachable`
all the same, as a node's list reads it, and is ended to the
rank above, which lends none
of its names and, where its `at` reads as a time, counts it
among the ends. At
home a question to a named group wakes each member.
That home and worker machines differ here is a known
difference, kept until a link marks a
worker's line: a session on a worker machine may ask a named group, a
node can't say which line is such a session's, and the count below paces
a node's wakes and denies no sender. Nor is the narrowing surer than a
line's sender is: a session of a worker machine may send as an address
no session living or parked holds here, an ended leader's among them,
and a file laid on a worker machine speaks as any session held on it, so
a session may ask as a leader so named or so held, and wake that
leader's parked sessions by one question to their group, which buys what
a question to each one's own address does. A node from before this
judges as a worker's link does, and a session parked on a worker machine
sleeps on its leader's pivot and on its leader's question to its group.
A session is woken where the node keeps its presence for a
parked hold: the node writes `{"session", "messageId", "at"}` whole
as that hold's wake file, the one its own mark beside the hold names
for the session, in its own folder of holds. Nothing a line or a
presence says chooses the file, and one that stands already is left
for the holder that takes it.

A session may park before it took a line that landed a moment earlier:
its harness weighs a line it heard for some seconds before it holds
it as handed over, past which no park passes it. So such a line is
owed to the session from when it landed here, by the node's own clock
and never the stamp its sender gave it, until a judgement of the
sessions begun 30 seconds after that still reads the session running. A
session the node comes to keep parked with a line owed is woken at once,
as the node marks its park, at the cost of one start for nothing
where it had taken the line and parked sooner. A session read as
ended is owed nothing; one a reading of the presences left out keeps
what it is owed until a reading holds every presence, and of the
lines that land while readings come up short the newest 256 are
kept and judged again once one holds them all. A session is owed
its newest 64 lines, an older one being kept as settled as it is
let go. A node wakes at most 6 sessions a minute this way,
the session owed longest first, one count whoever sent the lines, since
it can't say which link a line came by as it lands, where a link
counts for each far machine. A wake past the count is owed, not
dropped: the journal says once how many wait, and each is woken as
the count allows, with no new line. The count bounds how fast
parked sessions are started on a worker machine, so a start of its node
begins no new one: when each session of the last minute was woken is
kept in `woken` beside the holds, one line of times in milliseconds, and
a node started within a minute of a wake counts it as its own. A session
woken reads as parked
until its holder starts it, so for 5 minutes, or until its hold's
record says it started or the node keeps a new park of it, a further
line for it is settled with no second wake. A look that can't list
the folder of holds wakes none and forgets no session being started,
since a folder that can't be read says nothing of its holds.

What a node settled, each session's line that woke it or that it was
read running long enough after, is kept in `roused` beside its
holds, the newest 1024 of them, under a first line `until` and the
node's clock at its last look, in milliseconds, held back to the
oldest line still owed and by no more than an hour, or further in
a node's first minutes, as below. A node that
starts judges, of the lines its store holds, only those whose ids
say they were sent no more than 10 minutes before that floor and
no more than a minute after its own clock, and those against what
was settled: so it wakes a session for a line that landed while none
ran and for none settled before, and reads no older line however
many its store holds. A session that ran across the start reads as
ended until it presents to the node started after, since its
presence was the node before's. So until 5 minutes after a node
has read the lines its store held as it started, while which it
takes a session's presence and no word that reads those lines
(below), each line it holds, one read then or one
that landed since, stays to be judged, among the 256 kept, and is
owed a session from when the session is first read, not from when the
line landed. Where more than 256 wait so, the first to reach this
worker machine are let go, and the journal says so once, with how many
went then. A line that landed while the node ran reached it when it
landed, by the node's own clock. One its store held as the node
started reached it when its id says it was sent, and before both
the node's listing of that store and every line the node saw
land, however long the read took and whatever the id says. One
its watch lost, found when it next reads its store whole, reached
it as that read listed the store. So no stamp a sender chose holds
a line here past one that landed after it, and one long on its way
is as new as any that lands beside it.
Past those 5 minutes each is a line as any other, owed from when
it landed, so a session that presents later is read as having run on
it. In those 5 minutes a line yet to be judged holds the floor
back no further than where the node before left it, and as far as
that however long ago it was: a node started within them so reads
as far back as this one did and judges that line again, where a
floor held back to the line would have each such start read 10
minutes further back than the last. A line owed a session holds the
floor so too in those 5 minutes, and by the hour where that is
further back, since what a session is owed is kept in the node's
memory alone: sessions owed lines from a long stop that the minute's
count left unwoken are owed them again by a node started then. A
line sent more than 10 minutes before that floor which this node
took all the same, long on its way, is passed over by such a
start.
A line stamped further ahead would be sent
after every floor to come, so it is passed over, and the journal
says how many were. A line the node's watch lost while it ran,
found when it next reads its store whole, is judged whenever it
was sent, since no node judged it. The file says which sessions the
node after wakes, so it is read and written only where the folder
of holds is the node's account's alone: in any other, or where the
file doesn't open with its floor, the node says so and starts as
one with none. A node with no such file
starts its floor at its own clock, and wakes nobody for what its
store held, which its journal says once; the node started after it
judges by that floor as any does, so a line sent in the 10 minutes
before a first start may wake its session at the next. A line sent
more than 10 minutes before it landed, landing while no node ran,
wakes nobody; past 1024 settled lines a session may be started once
for nothing; and a node that can't read the file starts as one with
none.

A session's own machine judges whether it lives, from its process, and
is told the moment it ends: on Linux the node holds each session's
process by a pidfd, which wakes it as the process exits, so nothing is
judged on a timer; a Mac judges every session again each few seconds
until it has a way of its own. A process that has exited but not been
reaped has ended. Should a Linux node become unable to wait on those
processes, its log says so, as a session's end may then go untold until
the node starts again.
A process that holds a `Present` connection to its node (see The Socket)
is told ended the moment that connection closes, on either system, since
the kernel closes it however the process ends; without one, or between
one closing and the next, it is judged by its process as before.
The node reads presence once for each change handed to it, and every
link shares that one reading rather than reading the folder again for
itself. A change of presence is handed to the node, and to each link, at
once only where none was handed to it in the half second before: one
told within that is held and handed on once as that half second ends,
however many came, so presence alone wakes each no oftener than twice a
second whatever the sessions write. That holds for all that is told as a
change of presence alike, a session's end, a lease taken or let go and a
fence narrowed among them, and on any machine whose sessions are
writing, not only a busy one: whoever reads the store reads each the
moment it happens, but the node's judgement of it and a link's word of
it, where this document says the moment or at once, may follow by up to
half a second. A message waits on no such beat and takes a change of
presence held ahead of it, so no session's word is handed on before its
presence; the half second runs again from there, so where messages come
between the writes, presence is handed on once with each as well. What a
machine says and carries wait on nothing either, and take nothing held
with them. A watch that may have missed something has presence read
whole, so it stands for a change of presence held or told right behind
it, and one told in the half second after it is held as after any other.
The presence of a session elsewhere is kept with its process taken out,
which the mesh takes as there, and with `machine` naming where it runs.
It never goes over a session of this machine's or of a third machine's.

The node judges its sessions apart from what asks of it, one judgement
at a time, so it answers while a contended disk holds a judgement back.
An ask can be answered from the judgement before one still in flight: a
client that writes a presence and asks at once may not see it yet, and
one that must waits until a watch sends it.

A node reads the newest of the messages its store holds as it starts,
apart from what asks of it, and takes its clients while it does, once
its sessions are judged. Where it lacks 512 of them or more it reads
them by 16 readers at once, each taking the next that none has taken,
and what they read is taken in the order of the ids, whichever reader
answered first; fewer are read one after another.
Until that read is over it answers six words
and no other. On its own socket: `Present`, which counts the asking
process present, and a link end's four: `Keeps` and `Guarded`, the
folders the node keeps and the networks it guards, each as the node
was started with them and asked before the end says its hello, and
`StartedBy` and `Returns`, who started the sessions it says and how
their returns stand. On a worker's socket: `Presence`, a session's
own presence, the first on a connection and each after it. No word
of the six writes a kept message or anything a reader of messages
reads: a presence is its session's own row, written whole by its own
word, and no reader of messages reads it. Every other word waits for
the read's end and is
answered then, once, in its turn on its connection, so none lists a
part of the node's messages; a word the node doesn't know waits as
well, so a new one waits until it is named among the six. A line
is one of the six only where it is that word alone, or an object
whose one key it is: a line of more keys waits whatever its first
is. The node sets no clock on that wait and asks nothing again, so
each asker's own bound stands. An asker that hangs up while its word
waits is let go at once, its ask not done and not answered, and a
worker's session with it as at any end of its connection: the node
is told by the socket that the other end is closed whole, and by no
clock, so asks given up through a long read hold nothing until it
ends. One that only ended its own saying still reads its answer and
waits, as does one that sent more behind its word; and off Linux no
hang-up is told, so there each waits until the read ends. A read
that ends badly frees what waited for
it: each then reads the part the node held, as every client did that
was taken after such a read, and the log says the read fell short
and that what asks from then on reads a part. The log says the first
word that waits, by its name alone where that is letters and digits
and no more than 64 of them, and as «a line that names no word»
else, since the name is the asker's own writing; the first ask let
go; and, as the read ends, how many waited and were answered and
how many were let go. What a presence taken so starts is a judgement of
the sessions and a look at what the worker machine's parked sessions are
owed, which judges the lines that landed since the node watched and, of
those its store held, none before the read hands them over. A node from
before this takes no client before that read ends. A worker machine's
sessions try its socket again 1, 3, 7, 15 and 31 seconds after its
node went, and every 30 seconds from then, each to say its presence,
and the machine that made the worker machine holds a session that
node's first `Have` left out for 60 seconds, two turns of those 30,
before it carries its end out. A node from before this holds one 20
seconds. How long a session whose end
its node said before it went is held is said in A Link, below.

What a link keeps of its machine each minute in the claims folder is
five records: its mark, `MACHINE.linked`; its tally, `MACHINE.sent`;
the machine's record, `MACHINE.machine`; and what it holds back,
`MACHINE.held` with `MACHINE.heldlong` beside it. Every store but a
node's own writes each whole at each keep. A node's own store holds
what each now says in memory and writes all that moved out together,
in one file of the claims folder, `moved.since`: at its next call
once the oldest word it holds unwritten is 60 seconds old. Where
nothing moved it writes nothing,
and where no record has moved since its whole the file is not there.
The file names each record by its file's name and says the record it
follows, by the hash of that record's bytes, how many of those bytes
stand, and the text read after them; of what is held back it says
which messages came to be named and which are named no more. The node
reads its own memory and is never behind. Any other process reads
each record with what the file says of it laid over, where the file
follows that record, and so reads these five late by up to 60 seconds
and the wait for the node's next call of its store.

The file is one object, and a write lays its entries at the file's
end, in one write over the closing brace, on a line of their own.
An entry is a record's name and one of three: all that is said of
the record, as above; `{"moved": …}`, each key of that which says
otherwise than the entries before made it, with what it says, a key
said by none of it given as `null`; or `null`, where nothing is said
of the record. What is said of a record reads so key by key: the
record it follows, how many of its bytes stand, and its text, as an
object where it is one, under `is`, as an object where it is the
text that closes a machine's record, under `closes`, and else whole,
under `text`. A record named more than once says what its entries
make in the order they lie, and an entry of what moved with none
before it says nothing of its record. The node lays what moved only
where reading it back makes the very text it holds, and all that is
said where it doesn't. So a write costs what moved since the write
before it.

The node makes the file anew, staged and renamed into place with
each record named once, at its first write, where a write would end
the file past twice what it held when it was last made so, and
where the file at that name is not the one it left. The file is
thus never longer than twice what it says. A process that read the
file to its close reads on from there where the same file stands,
longer: it knows the file by its device and inode, by when it was
made where the system says that, and by the 32 bytes before its
closing brace. It reads the file whole where any of those differ. A
write in place is no rename, so the file may be found torn, cut
short or ending in bytes that are no words, in the instant of a
write and after a node that died in one. A reader takes each entry
whole before the first fault, and reads the file whole when it next
moves; a node that starts over it makes it anew at its first write.

A build before this one writes the file whole at each write, as
`moved.together`, and reads that name alone. This build reads
`moved.together` where it lies and `moved.since` doesn't, or was
written earlier, and takes it away each time it makes `moved.since`
anew. Beside a node of this build, a build that reads
`moved.together` alone reads each record as it was last written
whole: a mark as old as its link's claim, where the time a link was
let in, `MACHINE.admitted`, is written whole at once and is read
beside it.

What is said of a machine's records is said only while the node holds
that machine's claim: of any other machine it writes each record
whole at each keep, as every other store does. As the claim is taken
and as it is let go the node writes each of the machine's five
records whole as it now says, what is older than a record's hour
first, and says nothing of them after; a claim let go that nothing
was said under writes nothing. So a link in a process apart that
claims the machine next
reads records that say everything, and so does a build that knows no
such file, started after a node that stopped in order, since a node
that stops ends every link. A node killed leaves the five as the file
last said them: a message let go in the time lost is held back again
and judged again by its link, one that came to be held back in that
time reads as not held where the record spoke of it before, and a
machine is measured again at its link's next minute. A build that
knows no such file, started after a node that was killed, reads the
records alone, each as old as its last whole, which may be as old as
its link. A node that starts holds what the file says as its own word
and writes nothing until a machine's claim is taken, so one started
beside a node that stands, and refused, leaves that node's records
and file as they lie. It holds the file to naming the five records of
machines alone, and reads a file that can't be read, or is longer
than 64 MiB, as saying nothing, which it says in its log.

A claim let go leaves the file to its turn. What the file holds of a
record written whole since follows the record that lay there before,
by its hash, and every reader passes such a word over, so the file
as it lies says nothing of that machine that is read. The node
writes the file as the claim is let go in three cases: a word the
file holds follows the very record that lies there, as of one that
came back to what it said whole; a record could not be written
whole; or nothing is said of any machine, where the file is taken
away, so a node that stops in order leaves none. Known wrong: until
the file's turn, a record that another store writes whole in the
very bytes a word of the file follows is read by a process apart
with that word laid over it. What is older than the hour can come
back to such bytes; the other four records say a time and don't.

The node's own store writes a machine's record whole where something
moved in it that hadn't when it was last written whole, with the keys
that moved written last, and a mark or a tally whole only where none
stands that it can read. It writes what is held back whole where it
wrote no whole of it, where the record changes between naming what is
held and what isn't, and where what moved since passes 16 KiB and,
of the hour's record, four times the record as it would be written:
what is older first, and with the hour's record whenever that is written
whole and it moved, so a node killed between the two leaves a message
named in both and never one named in neither. A record that lies as
it would be written is left as it lies, there and as a claim is
taken or let go: what is older than the hour stands through most
links' ends as it was.

The node holds what the file says to no length of its own: each
record is held to what
may be said of it. A mark and a tally are said whole, of a machine's
record the keys that moved, of what is held back in the hour 16 KiB
or four times the record as it would be written, whichever is more,
and of what is older beside it 16 KiB, which the file holds, the
quotes in it marked, in a sixteenth more. An id that moved is said in
some 36 bytes and written in some 30, and the hour's record names the
fewer of the messages held and not held: so what is said of one whose
messages all came and went runs to some two and a half times the
record, which lies as it was, and a record that shrank to a quarter
of what is said of it is written whole. A record said in less lies as
it was however long the file is. A claim let go
takes its machine's records out of the file. Known wrong: what a
killed node left said of a machine stays in the file, in no more
than it was, until that machine's claim is taken.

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
ends a link no newer one asked for. An ask in `.newer` is one by a
link that a key a hand pinned to its far end's name let in, which
alone proves that name for a takeover. Any other link asks in the
machine's
`.unproved` file instead, by the same rule: one no key let in, one
whose key was pinned from a way passed on, and each this node itself
dialled, a line of its SSH file among them, whose far end is first to
say the name. Only a link no hand's pin let in looks there, and which
of the two a link is stands as it began. So a link a hand's pin let
in ends for a newer one so let in and for no other: an end that says
its name by no such key is refused once the ten seconds pass, in the
words any link is that isn't let go in time, which tells it that
such a link stands here and no more. That holds where the hand's pin
let the link in and not at its other end: that end is a dial, whose
far end's name nothing proves for a takeover, so it ends for any
newer link there that says this machine's name, which ends the link
at both. While a link a hand's pin let in asks for a claim, it keeps
a shared lock on the machine's `.asking` file there, from before it
asks until it has the claim or is refused, and a link no such pin let
in takes no claim it finds kept so, looking after it read the asks:
as one link a hand's pin let in hands over to a newer, the claim goes
to the newer, and an end no such pin let in that waited for it, or
dialled just then, is refused as above. Where that lock can't be
taken, or looked for, the link asks or takes as if none kept it. A
link a hand's pin let in that asks having taken no such lock says so
once, its ask written, a line the machine that dialled it says on in
its own log where the way in carries the link's lines back. A link
heeds an ask from before it
writes what opens it, so one whose far end reads that slowly lets
its claim go as one that carries does; a link the other machine
dialled waits first for this machine's node, no longer than five
seconds of the ten a newer link asks for. One thing stays as it was:
a link that couldn't read the
asks as it took the claim takes the first ask it reads after for the
one that stood, which costs the link that asked one refusal. A
claim that no such link asks for is free to whichever link looks
first: as a link a hand's pin let in ends, one no such pin let in may
carry the name until one so let in asks after that. A newer link from
a machine means
the older one's other end is gone, though it may not have heard so, as
when that machine's node restarted while its end of the link waited on
a write. The far end of a link taken over is taken over too, at its
own machine, and closes, and each end looks for its ask on a beat of
its own, so a link may hear its far end leave before its own look. A
link that ends as its far end left, or that this end ends to begin
again, looks once more as it ends, and ends as one a newer link took
over where one asks for its claim then. An ask it can't read then it
misses, and ends as it would have.
A link that ends as one a newer link took over lays no mark of a drop,
where the newest ask for its claim that it heeds is no more than five
seconds old as it ends and a link holds the machine's claim one second
after it let the claim go: the sessions it carried keep no
`unreachableSince`, its machine's record stays ready, and no ending of
its link is counted, since the newer link carries the machine within
the second. What the machine's node alone said is dropped from its
record as the newer link is let in, as it is after a drop, since the
newer link may be another run of that node: who works there, whether
it keeps the fence an arrival declares, what it ran for the worker
machines beside it, which machine made it and the machines its own links
stand with, each until that node says its machine again. The newer link
owes the marks of a drop from before it asks until it carries. One that
ends before then lays them as it goes, as a link that drops does,
where no link holds the machine's claim, a link was let in with the
machine and none has marked its drop since, and the machine's record,
where one is kept, reads ready; so does a link that fails once let in
and before it carries, which is no takeover. An ask older than five
seconds, half of what a newer link waits, may be one whose link was
refused and is gone, so the older link marks its drop as any does. So
does one whose claim no link holds a second after it let the claim go,
with no drop marked meanwhile: the link that asked is gone, and the
drop is marked that second late, as of when the older link left. One
end lays none and leaves the machine read as linked until the next
link is let in or the node next starts: a newer link killed outright
once it holds the claim, as any link killed outright marks nothing.
Nor is a mark laid where the store can't say whether the claim is
held, since it may be.
A node hands a link it dialled on to a newer one before the way under
it grows old, where the way is one that something ends by age: a way
through a provider's program is, since a tunnel into the machine it
reaches may end at an hour its provider sets, as one does at its
twelfth, and the link with it, and a way over SSH alone is not, so its
link is never handed on and nothing that crosses it is dropped to move
it. Once the link of a way that ends is five and a half hours old, and
up to forty minutes more that the way's name alone gives, so that
links begun together move apart, the node dials the way a second time,
in its turn
of the node's dials, and runs the link that comes of it beside the
first. The newer asks for the machine's claim as any newer link does,
the older lets it go and lays no mark, as above, and the node goes on
with the newer as the way's link. The newer owes the marks of a drop
from before it begins, and the older lays none once one is being made
for it, where a link takes its claim up. While an ask of the older
link's end is unanswered, or a run, a lend or a session's entries cross
it, the node waits, twenty minutes at most from when the link fell due,
and hands it on then all the same, saying so in its log: what still
crosses it is dropped as at any takeover. An older link that ends of
itself while the newer is being made leaves the newer as the way's link,
the log saying how it ended; one that ends as its machine handed over is
the node's to hear as ever, and the newer is let go owing no mark. The
older lets go at an ask it heeds, the newer's or another link's, and
before the asker holds the claim, so the node says the hand-on in its
log, and counts the newer's dial as one whose link stood, only once
the newer stands. A newer link that ends before it stands is the
way's link no longer. Where none
came up for it, or it was turned away as it began, the node hears the
older's takeover, as it would with no newer link, and its log says why
the newer never stood. Where it had begun, and ended once the older
was over, the node hears how the newer ended, and its log says that in
a line of its own; one that ended in the second before, which the
older takes to end once it lets go, is a newer link that failed while
the older stood, as below. Once the older is over, nothing but a
link's own bounds ends a
newer link that never stands. While the older stands, a newer
link that can't be dialled, that fails, or that hasn't taken the older
over within six minutes of its dial's answer is let go, and so is the
dial's turn where something began to cross the older link while the
turn was waited for. The older then stands as it did, with no mark
laid, unless the newer had asked for the machine's claim before it
failed: the older has let go for it by then, marks its own drop a
second later, as any link whose taker is gone does, and its way is
dialled again as after any drop. Where the older stands, the next is
dialled a minute later, each wait twice the last and none past ten
minutes, and the log says why each time; the wait after a turn let
go is cut short where the twenty minutes end sooner, the one after
it as long as if it had not been. The far end does nothing new
for this: it sees a newer link from the node and takes the older over.
A link the far machine dialled is not handed on by this machine, and a
link that ends any other way is dialled again as it always was.
Two of one node's own ways in to
one machine, as its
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
never keeps its machine's name, as the node's own `--ssh`, gives way
to no other way of its node's, so such a way and any other to one
machine still take each other's link over, but where that machine is
a worker machine beside this one whose name sorts first: there, once a
newer link has taken its own over, it rests as a worker machine's dial
to one beside it does, below, on whichever link holds that machine's
claim here, another way's of its own node's among them. A link the
machine itself dialled in by
a key a hand pinned reads no ask such a way's dial writes here. Where
the way reaches that machine, though, the machine's own end of that
link lets go for the way's as it arrives there, which frees the claim
here to the way's dial where that comes within its ten seconds; the
machine's next dial then takes the way's link over here, as a newer
link a hand's pin let in. So the two still take each other's link
over. Two worker machines beside
each other, each told
of the other, are a third case: each dials the other, and each dial
would take the other's link over, about once a minute for as long as
both stood. So of two such machines the one whose name sorts first
dials, and the other, before each dial, looks whether that machine's
claim here is held: by that machine's own dial, served here, by a way
of this node's that never keeps its machine's name or, where the way
that looks is such a way itself, by any other way of this node's to
that machine. While it is held
it doesn't dial; it looks again each second and dials once the claim
is free, said in its log as it starts to rest and as it dials again.
Such a pair holds one link, dialled by its lesser name. What a worker
machine asks of the other is let by what proves the other's name at the
end that hears it: the key the link came in by, at the end serving it,
and the dial of a line of its SSH file, at the end that dialled. One
line's place proves nothing alone: a line of the file written from the
ways this node holds, which it takes to be a file of SSH links lying
in the folder of the file `--ways` names, whose place is the word of
whichever machine said that way. Its far end, where no pinned key
proves it, is proved only once that file names it as it says itself
and a way this node keeps bears that name out, and wherever this
page says the dial of a line of the SSH file proves a far end, such a
line is read so. Until then the link stands as one nothing proved:
what its far end asks as a worker machine beside this one is refused,
and a start or a quest refused for want of that proof alone says what
would prove it, `HERE dialled ROOM by a line of the file written from
the ways it holds, whose place alone proves nothing: over this link
nothing proves it until that file names it ROOM and a way HERE keeps
bears that name out`, or, of a link that opened with no such name to
weigh, the same ending `while it stands, since it opened with no name
for that line that a way HERE keeps could bear out`, as what else its
far end is so refused may say. A quest refused in the first of the
two ends `; ask again` after those words, since a way kept may yet
bear the name out, though none need while the link stands: where
an asking worker machine's node counts the machines beside it that said
to ask again, it counts this one among them (The Worker Socket,
below). One refused in the second ends as said, since no ask
again changes it. What this node would ask of
it, a build
passed on, a lend, a quest or a take by name, its own node is refused
in the words this page gives, unchanged. The log says as the link
opens, or once no way kept speaks against its name, `ROOM, which a
line of the file written from the ways this node holds reached at
ADDRESS, is proved by no pinned key: that line's place alone proves
nothing, so what ROOM asks as a room beside this one is refused until
a way kept bears its name out`, or, of a link that opened with no such
name to weigh, `...: that line's place alone proves nothing, and over
this link no way kept can bear a name out for it, so what ROOM asks
as a room beside this one is refused while it stands`; and once a way
kept bears the name out, the same with `what proves it is that line's
place, its name borne out by a way kept` after the colon. What is
not asked as a worker machine beside, the ways each end says among it,
crosses such a link by its own rules, as before. The link asks nothing
again because a name was
borne out: what was refused waits on whoever asks it next, and two
asks may never come again, a build passed on, since a refusal ends
that machine's turn for that proof, and a lane the look for lost lanes
asked that machine of, which may not be asked of again while the asking
node runs and the lane's presence stands. None of it outlasts the
link: one dialled again, as after its node starts again, is weighed
anew as it opens. A take
goes by neither end alone: it crosses the pair's one link from either
end, the dialled end handed it by its node on the `Carry` connection, so
between such a pair each machine asks the other; a worker machine takes
a sibling's build only where the take says the sibling's node proved it
and passes it on (The Socket). A worker machine beside is a machine this
node was given and didn't make,
no worker of it by its way in, that said it declares itself a worker
as this machine does, and that the record of which machine made this
one (`made-by`, A Shared Quest) doesn't name, where that record can
be read: a maker always dials the machine it made, and nothing rests a
made machine's dial of the maker it keeps. The record needn't be one
laid as the machine was made, nor name any machine: a pool of worker
machines whose making lays none each keep it on their maker's first word
or keep none, and such machines rest on each other all the same. So
where a worker machine beside said that word before the maker did, or no
word was kept, a maker that declares itself a worker and whose name
sorts first is rested on as a worker machine beside is, for as long as
its own dial stands here. The rest asks nothing of what proved the end
whose link it rests on: one no pinned key proved is rested on as one a
key proved is. That is read once before
each dial, not at each look. A way whose machine no link has yet said
rests on nothing, as none has when its node starts, so its first
dial after each start may take the other machine's link over once, as
that machine's takes this one's when it comes again after a drop: the
machine that rested dials within a second of the claim going free, and
the other dials again two seconds after its drop or later, so a drop
of a pair's link may cost one more link made and taken over. A way
that never keeps the name of the machine it reaches, as the node's
own `--ssh`, is taken to reach the machine whose newer link took over
the last link it made, and rests on that machine so; a dial of its own
that made no link, or a link of its own that ended any other way,
says nothing of what it reaches, so its dial after either may take
the other machine's link over once
more. A claim
that can't be looked at rests nothing. The
link
lets go of what it carried when the session ends. When the link drops,
it keeps what it carried but marks each `unreachableSince` the drop, in
milliseconds since the epoch, since a dropped link says nothing of
whether those sessions still run; what a link killed outright left is
marked by the node as it starts and stops, since that machine was last
linked, or since the sweep's own clock where that link reads from the
clock to under a minute ahead of it, as one let in just past a drop
marked ahead of the clock does: a mark dated more than a look ahead of
the clock holds no stub of that machine's sessions. Each mark also
says, as `unreachableSeen`, when this run of the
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
count again from the next start for what is left of the hour.
Whoever marks reads what stands against its own clock. An
`unreachableSeen` with no `unreachableSince`, which no node
writes, is no mark: one is made anew, and its
`unreachableSeenFor` is taken away. An `unreachableSince` no
more than a day ahead of that clock stands, as a true mark does
under a clock set back by up to a day, and an `unreachableSeen`
beside it is held to a day ahead by a marker that says when it
saw the machine gone, and left as it is by one that says none.
An `unreachableSince` further
ahead is dated anew, from when the marker would mark from or
from a day ahead of its clock, whichever is later, and an
`unreachableSeen` beside it with it. So a mark laid by hand far
ahead comes to be a day old within two days of the marking that
meets it, where the marker would mark from no later. Under a
clock more than a day back, a true mark that reads over a day
ahead is dated a day ahead of that clock, and let go early once
the clock is put right, unless the marker marks from later, as
a start's sweep does where the node still keeps the machine's
last link and that link reads over a day ahead: then the mark
is dated from that link, and its `unreachableSeen` with it. An
`unreachableSince` or `unreachableSeen` up to a day ahead
stands whether a clock set back left it so, or one that ran
ahead and was put right, or a hand: until the clock reaches
it, the session is counted where it was, and its lane and
names are held, for that much longer than their own bounds.
A start
that can't claim a machine says so and runs on. The next link to that
machine settles
them: the far end's `Have`
names its living sessions, those are carried again and unmarked, and the
rest are let go. While a link stands it touches each file it carried
once a minute, writing in the touch's place one that has been five
minutes behind its machine's word, and a mark keeps the file's time,
so a copy whose time
has stopped moving is one no link still vouches for. A machine whose
record is gone, taken away by something other than the node as for a
worker machine long deleted, may never link again to settle them, so
each minute the node lets go, under its claim, each of its sessions out
of reach over a day, kept among those gone; a machine a link claims is
left, and any link puts its record back as it comes up.

A link a node dialled ends, to that node, as the far end's words
stopping, and its log says of that only that the link ended. So the
process that carried the link, SSH or a provider's program, says how it
ended once its output has closed, in the dialling node's log, as `the
process carrying the link to PLACE closed its output and ended with
status N`, or `and was ended by signal N`; over SSH the link is named
by its destination. The process is waited on a second for that and
stopped then, said as `and still ran 1 s later, so it is stopped`; one
that can't be asked is said as `and can't be asked how it ended:` with
the error, and one with neither a status nor a signal as `and ended,
with no status to read`. One whose output no read had found
closed as its link ended, a link the dialling end ended or one that
learned its way in died by a write that failed, is stopped at once,
with nothing waited on. It says nothing where it still ran or was still
ending, since the node's own line says why that link ended, and where
it had ended by then says `the process carrying the link to PLACE, its
output not read to its end, ended with status N`, or the signal, or
that it can't be asked, so. It is looked at before the dialling end
closes its input, so one that ends as its input closes says nothing.
A dial that never linked says its process's end as a link's is said.
The line is the node's own word and never starts with the link's name,
which what the process itself says on its error output is relayed
behind, the far machine's words among it. A line that starts
`link to PLACE:` so holds the process's words, as far as it was
kept; where the node acts on one, it quotes it in brackets within
a line of its own. What
the node says of that reading is its own word too, a line of its own
that names the link within it: `the line before this from the link
to PLACE is cut short: it ran past 4096 bytes`, behind a line of
which only the start was kept, and `no more of what the link to PLACE
says could be read:` with the error. A provider's program run to
release a machine is read the same way, as `release of PLACE`. Over
SSH the status is that
of the command run there, passed on, and 255 is also what SSH ends with
for a failure of its own, so 255 alone doesn't say which of them failed.
What is relayed as `link to DESTINATION:` may hint at it and proves
nothing, the far machine's words being among it.

A presence is carried only between the two machines it links, so every
pair of machines that should see each other's sessions links directly;
messages, being a union, reach every machine linked by any path, but a
link holds back one whose every peer is known to live elsewhere, as A
Link says, so such a message crosses only the links to where they live.
