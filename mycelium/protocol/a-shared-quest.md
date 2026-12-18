## A Shared Quest

`mycelium share QEST-...` shares a quest from this machine, and each
link carries it from its next look. The line it prints says so, and
where it lists a folder of the quest's scratch, that a worker given the
quest only to read is sent none of its scratch unasked. A quest is
shared while its ledger,
`~/.local/state/mycelium/shared/<QUEST>.json`, says so; the ledger keeps
each file's version, counted per machine, and its content's hash.
Two of its parts, the journey a merge is taken against and each
deletion forgotten, may stand in a file beside it. A ledger so
written names that file by its key `apart`, `1` or `2`, for
`<QUEST>.apart1` or `<QUEST>.apart2`, and its two parts are wholly
what the file holds; a ledger with no such key is whole, and no file
beside it is opened. This build writes none: it reads a ledger so
written, writes the ledger whole with no such key, taking no file
away, and takes both files away once the ledger is gone at a stop or
an end. Its read of a ledger fails, saying which, where the ledger
names a file that is gone, can't be read, is no object of those two
parts or holds any other key, or names any but 1 or 2: read without
them it would take a deleted file's stale copy as new. A read of a
ledger that names a file, finding the
ledger written again once that file is read, is made again, four
times at most; written under each, it fails that read alone, saying
so, and the next is made as any is. A stop's mark holds the ledger
whole and names no file.
A keep of the ledger writes what moved in it, as one line added to
the node's journal, `ledgers.since` in the folder of its ledgers,
under the quest's lock: for each map of the ledger, each key that
moved with what it now holds, or `null` where it went. A line
leaves out each value it would say under a file's key of `read`,
`theirs`, `held_by` or `sent` where that value is the file's own
as `files` holds it once the line is laid: its hash and version,
its hash, or its hash as the one copy sent. It names each in
`as_files` instead, by machine and then by the file's key, with a
letter for the map it is of: `r`, `t`, `h` or `s`. A read lays the
line's other parts and makes each such value again from `files`;
a line whose `as_files` names a file the ledger then holds none
of, a letter that is none of the four or none at all, or an `h`
or `s` of a file that holds no hash, is one whose `moved`
doesn't read. Known wrong: a node from before `as_files` reads
past it. So a node stepped back to such a build holds nothing of
what a line named so, until a worker says again what it holds or
until the ledger's next whole: the worker's writes are kept beside
and not taken, files go to that worker a second time, and a file
deleted here meanwhile comes back from it. One journal
holds the lines of every ledger, so the keeps of many quests add to
one file. The ledger's own file, the whole, is one line that opens
with its number, `"whole"`, made anew each time it is written. A
line of the journal stands alone, written in one write with a
newline before it and after, so what a machine's stop cut short
joins no line added later:
`{"quest":"QEST-…","follows":N,"line":K,"moved":{…}}` names its
quest, the number of the whole it follows, its count among the
lines that follow that whole, from 1, and what moved. A keep adds
its line holding the journal's lock, `ledgers.lock`, with every
other keep that adds one. A read takes the whole and then the
journal's lines that name its quest and its whole's number, each
one past the count laid before it, a line whose count was laid
already being no line; a process reads the journal once for every
ledger and then only what was added to it, and reads a journal put
in the place of the one it read from its start. The ledger is
written whole, under a new number its lines follow no longer: where
it has no whole that names a number, or
one that names a file beside it for two of its parts; where the
shared folders of its scratch moved, which the disk guard
reads from the whole alone, or its journey, the machines carrying
its README alone, or what it waits on or was ended by, or whether
it is shared only as a quest above another or its own record still
waits to move aside, or a
machine is first named as holding some of the quest or as having
changed a file of its record or of its scratch; where its lines
would pass the larger of the whole's own bytes and 65,536 bytes;
where a line that follows it was passed over; where a file of
lines stands beside it; and where the disk holds anything but what
the writing process last found there. A line whose count is more
than one past the last laid, or whose `moved` doesn't read, is
passed over with every line after it, since each line is what
moved from the ledger the lines before it made: the ledger is read
as the keep before that line left it, the next keep writes the
whole, and the lines passed over are kept beside it as
`<QUEST>.passed`, one a quest, a later one taking its place, until
the ledger ends; the log says so once, and where that file is.
What a write cut short left names no quest and is no ledger's
line: its keep failed, so nothing counted on it. A journal that
can't be read fails the read of each ledger, naming itself. Past
1,048,576 bytes, and past twice the bytes its last turn carried
over, the keep that finds the journal so turns it: holding its
lock alone, it writes anew each line whose ledger's whole still
names the number the line follows, after a first line that says
how many bytes of them it carried, `{"carried":N}`, and puts that
in the journal's place. A node from before the journal kept a
ledger's lines in a file beside it, `<QUEST>.since`, which opens
with the number of the whole it follows, `{"follows":N}`. Such a
file is read as that node read it, and the next keep writes the
whole and takes it away: its lines that follow another whole are
passed over, and of those the log says nothing; a last line with
no end is passed over; and a whole line that doesn't read as what
moved is passed over with every line after it, the file kept as
`<QUEST>.passed` and the log told how many. No node keeps lines of
one whole in both, so beside such a file the journal's lines that
follow the whole are passed over. Such a node reads no journal:
it would take a ledger from its whole alone, and tell every
machine what it then found, a file that a line had moved away as
deleted. So before a ledger's first line after a whole, a keep
lays a link at `<QUEST>.since` to `ledgers.since/lines-stand-here`,
where nothing can stand, and the whole written next takes the link
away. A node from before the journal fails its read of that ledger
at the link, its log reading
`sharing quests with <machine>: Not a directory (os error 20)`,
so it reads no ledger the journal's lines are missing from; the
node before this, which reads a journal and writes none, reads the
link as no lines, and its keep writes the whole. And a mycelium
older than lines
reads none: a whole it writes is made from the whole before
without them and names no number, so every line kept since that
whole is lost, up to its size, or 65,536 bytes where that is
more; of a file's lines the next read passes them over, and the
log says so once a whole, with the quest and how many, and of the
journal's it says nothing. A program outside mycelium
that reads `<QUEST>.json` alone finds as they are the shared
folders of the scratch and each other part named above, and finds
named every machine that holds some of the quest or changed a file
of its record or of its scratch; each map of the ledger (`files`,
`clones`, `theirs`, `forgotten`, `away`, `read`, `held_by`,
`cut_by`, `sent`, `written`, `landed` and `weighed`) it finds as
the last whole write left it.
Two changes are written later than they are made, which come once
a file
for each worker a quest is given to: which copy a worker was sent,
and what a worker says it holds. Those the node keeps in its own
memory, reads from there, and writes at whichever look comes first
once a quarter of a second has passed: one the link that made the
change takes then, or one of any of its links, which each look a
second after their last look ended; sooner with any other change, as a
link ends, and as it
stops. One word of a worker's is written as it is heard, with
what was held back of that ledger before it: the word that leaves
the worker holding, as the copy said, every file a look said to it
of a hypha that look said to it anew, as a hypha just given it is
and the README of each hypha above that one, and never a hypha
said before a whole look of its link stood. A link keeps no more
than 1,024 files to be held so, of a hypha of more than that
none, and lets go every hypha kept where one newly said doesn't
fit beside them; a hypha let go, and one whose worker never
says it holds every copy said, is written as any other word is.
A look waits for no ledger another holds, and leaves that
one to the next look. A node that
dies between loses what a worker says again only once its link is
made again, and the record of a copy sent it. A worker's late word
of such a copy, where this machine's file changed since, is then
read as the worker's own writing and kept beside this machine's
copy, which stands. Another process
reads them once written. Where one wrote the ledger meanwhile they
are entered again in the ledger as it left it, and written at
once; where one took the ledger away they are let go, which the
log says. A ledger holding 1,024 of them back is written with the
next. A write that fails is tried again two seconds on, whoever
wrote the ledger last, and fails no reader. Where it fails with
that many held back, those after are kept in memory alone until a
write lands, so one another process writes first loses them, which
the log says.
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
quest's record isn't on that machine and it shares nothing; the
carry a node makes to ease itself, which nobody asked, is refused
before it is kept while the mark stands, and lifts none. A carry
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
scratch file over 16 MiB but one a carry it needs names: a file
in `handover/<machine>/` that a done file beside it,
`<session>.done.json`, says is its session's file, the log that file
was rolled from, the bundle or patch of one of its trees, or the
archive of its quest's scratch, where a mark beside that done file
names the worker. The archive is what the done file's `scratch` says
as `file`, and the log is what its `sessionParent` says as `file`,
each read only where that is text; each file a done file names is a
name alone, so one said as a path names no file. There are two:
`<session>.going`, which a carry writes
before it shares the quest for the machine it goes to, and
`<session>.started`, written once its session has started there.
Either is of at most 1,024 bytes and no older than the done file,
and names in its second line a machine, by the name it goes by in
the realm, and in its third the hash of that done file as this end
holds it. A handover keeps every carry made through it; a session
carried again writes its done file afresh, which each mark before
is older than and names no longer; and a mark that names no
machine, or another done file, says nothing, as does one this
end's ledger doesn't hold or one that isn't a plain
file of that length as it is read, which is without waiting or
following a link, so a pipe under a mark's name holds nothing. Nor
is a worker sent, whatever its size, a file straight under a
folder of the handover, `handover/<name>/<file>`, that done files
beside it name only of carries not so marked for it, nor such a
carry's done file, its `<session>.started` or its
`<session>.cell.json`, nor any carry's `<session>.going`, which is
this machine's own word. So no file of these reaches it: a carry
going to another machine or started on one; and a carry no mark
places, as one never taken anywhere, or made by a build from
before `<session>.going` and never started. A file there that no
done file names, and that is no carry's done file, cell or mark,
goes as any where it holds at most 256 KiB (262,144 bytes, the
bound on an attachment sent a worker given a quest only to read),
and stays home where it holds more: sessions pass notes to the
workers of their quest
so, and a large file meant for one goes a folder deeper, as
`handover/<name>/out/<file>`, where each goes as any scratch file
does. A folder there is judged so whatever it is named, a
machine's or one a session made beside those, since the name
doesn't tell them apart.
Nothing is taken away by this. What stays is kept where it is; a
carry made to the worker marks its done file and so brings its
files; a file the worker says it holds as this end does is said to
it; one it asks for by name is sent, though no build sends that
ask yet (`Name`, below); and one deleted is said so. The node's
log says once a quest a link that carries' files stay home so, and
names each file that stays for its size, with the size it is past.
A wait for the quest to reach the worker counts none of either it
lacks, and of those that stay for their size names up to twenty
in `withheld`, the largest first, with how many there are in
`withheld_in_all` and the least size that kept one in
`larger_than`. A folder is judged again as a done file or a mark
there is written, so a carry made again brings its files. A
folder is left unjudged, and held to the 16 MiB alone, where its
carries name more than 65,536 files, or where it is past the first
64 folders of one quest's handover a link has judged. A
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
`Want`, and is said to it once a carry going to it names it, which
is judged as a done file or a carry's mark beside it is written or
the link starts
again, or once the worker asks for it by name. One said to a worker
before its carry was marked as going to, or started on, another
machine is judged again as a look finds the mark's words changed, and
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
`Want` of it while they change. One longer than 10,000,000 bytes is
named in the log, with its quest, its length and the machine it
goes to, as it begins to cross: at its first piece where the node
keeps no crossing of it at that length, and where it begins again
from its start, which it does twice at most at one length until it
has crossed whole. A worker older than `at`, if one is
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
either end shares it on its own. Nothing above is carried to a worker
as a quest above, one given a quest to write or as a seat being
served the READMEs above it as the paragraph after this says,
and an end is taken for one until its `Machine` frame declares it is
not, so an end that takes no facts, saying no `Machine` frame, is sent
none, and the node withholding logs so unless it links that end as a
worker. A hold lifted takes up what the other end said of its scratch
while withheld. One shared only so stops being shared, at both ends,
once no quest either end shares names it above, no gift that stands
keeps it above the quest given (the paragraph after this), and the
other end doesn't share it on its own; one shared on its own as well
stays. Only
a quest shared in its own right keeps a quest above it, so parents
naming each other can't keep each other. A parent shared before ends
said `above` carries no mark, so it never stops.

A worker given a quest to write or as a seat is served, with it, the
README alone of each quest above it, so a session there reads what
orchestrates its quest as this machine holds it. Which quests those
are is kept in `siblings/<worker>/<QUEST>/above` of this machine's
state, one id a line, the nearest first, 16 at most: the READMEs here
are walked up their `parent`, whoever wrote each, as the gift is made,
and again each time the worker sends its README of the quest, by the
README this machine then holds, so a quest a worker began, which has
no README here as it is first taken up, is served what it names above
once that README has come. The walk ends before the first quest that
doesn't say it is this machine's realm's: one whose README doesn't
name the realm this machine's state records, and that one alone, or
marks the quest to keep its documents home, or can't be read to the
end of its front matter; where the state records no realm, every
README ends it. A quest whose README names no realm says it of none,
and ends the walk: it may be the person's own, and a worker names
what stands above. What a quest says is asked again at each look, so
one that says it no longer while its line stands is served no
longer from the next look, nor is any above it, and again as the
worker asks for its README, which is sent to no ask heard once the
quest says it no longer; a look that can't list what is kept for a
worker serves it none above, and nor does an ask heard then. One
that comes to
say it is served from the next look where its line names it still
and this machine shares it still; a line kept while it didn't ends
before it until the line is next kept. The walk
ends too before a quest a person stopped sharing here that nothing
shares since, so a worker's word shares none again. A quest kept so
that isn't shared here yet is shared for its README alone, with
every machine a quest above is shared with, as a share of a quest
shares those above it. The sessions of a realm read what each other
reads, so the walk goes through a README a worker wrote as through
any other. A worker therefore names what is above a quest it writes,
and is served the README of any quest this machine holds that the
walk doesn't end before, by naming it there, and never the rest of
that quest's record: that is more than a link answers a worker that
asks for a quest, which is nothing above one, and no more than it
reads a session this machine's node started there whose fence lets
it read that quest here. Each quest
kept so is said to the worker in `Shares` among `quests`, never among
`above`, which a worker takes up nothing of, and is served as a quest
given it only to read is, its README alone, whoever else shares that
quest by name: no other file of it is said or sent, nothing the worker
says of it is asked for or taken, its own journal there not either,
nor a gate's file or an outbox file, and the worker is named no
machine given that quest or reaching it. What it says it changed of
that quest, a journal of its own among it, is said once a link to the
log and told to that quest's sessions as a reader's change is, in
words of its own that name no gift. One given to the worker itself is
served as that gift says. A wait counts those of them the line kept
for the worker serves as it begins, by that line alone, that this
machine shares still, where its node holds the worker as one by its
way in: begun while a look can't list what is kept, it counts them
where the line itself reads still, though that look serves none. One
served no longer since is lacked by that wait until its bound.
They are found again at each look, so a gift is served them within a
look of being made, and one taken back, by `--read` or by `unshare`
with `--from`, is served them no longer, nor is one of a quest this
machine shares no longer, whatever mark stands, the copy on the worker
staying as old as that. A quest given a new parent by a session of
this machine while the gift stands, and one above which a README
names another parent or a parent's record first comes here, is
served the line it had until the worker next sends the quest's
README: `mycelium share QEST-...
--to MACHINE --read`, or `mycelium unshare QEST-... --from MACHINE`,
and then the gift again, with `--seat` or `--write`, walk the READMEs
anew at once. A mark made by a build from before this rule kept
nothing, and is served what stands above its quest once the worker
next sends that quest's README, which nothing asks of it as this
build starts. A line that can't be kept anew is said to the log and
tried again only then too. A worker given a quest only to read is
served nothing above it.

A worker is served only the quests given to it, with the READMEs
kept above one as said just above, and nothing it writes of a quest
given it is taken but its own journal of a day (below), unless it was
given to write: `mycelium share QEST-...
--to MACHINE --wait --write` marks it so in `given`, and sharing it
again to that machine without `--write` leaves it marked so, since a
share that says nothing of writing takes none back: `--read` in
`--write`'s place takes the writing back and leaves the quest to
read, and `mycelium unshare QEST-... --from MACHINE` takes the quest
back, writing and all. `--read` takes the writing back before it
shares the quest, so one refused or held up after has taken it back
all the same, and what the worker wrote that this machine hadn't
taken by then comes no longer, but its own journal of a day (below).
The share's answer says which stands,
as `writing`, and a share with neither flag that finds a machine
writing says on stderr that it leaves it so. A worker given a quest
to write so is given it whole, its scratch and each attachment with
its record, as a carried session starts from its handover. `--seat`
in `--write`'s place gives it a seat: its mark in `given` holds the
one line `seat`, ended as a line is, what it writes of the quest's
record is taken as a writer's is, and it is sent what a worker left
to read is, as the rest of this paragraph says of one, with each
attachment whatever its size, as a reader given them whole is, so
a session seated there to work the quest writes its record home
and is sent no handover, and one moved there lands with every
attachment of its quest. `--seat` is taken with none of `--write`,
`--read` and `--attachments`, and its mark is written over one
that gave the machine the attachments whole, which it is sent all
the same. A share that says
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
in place of that it only reads, and that its attachments are given
it whole. Given the quest to write, as a carry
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
quest's attachments whole, and so is a worker given a seat: each
past the bound that stayed home is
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
taken from that worker, whatever the bound leaves free, nor asked of it
in its turn, until the link is made again. The file refused as the quest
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
ever turned away: 8 files of each quest given it to write, 8 of its
own journals of each given it only to read, each gate's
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
differ and neither copy is past 256 KiB. A README of the worker's that
would take off the mark that keeps a quest's documents home
([One Document of a Quest](the-socket/hyphae.md#one-document-of-a-quest)), taken whole or
merged, isn't taken: it is put beside this machine's, which stands
with its mark and is said again, newer than the worker's, so the
worker takes it and both hold the mark. The mark is read where an
answer reads it and by its reading: in this machine's README as it
stands on the disk, and in the worker's or the merge as it would land
there, the home folder it crosses marked with written back, since a
line may read as the mark while it crosses and as none once it
lands. What would land is read as written, and never with what
can't be seen taken off it or with a line ended as only some readers
end one, as this machine's is ([One Document of a
Quest](the-socket/hyphae.md#one-document-of-a-quest)): it crosses on to machines that
may read no such mark. One said another way is a mark kept. Only a
mark said counts, on either side, and the two are read apart where a
README is cut short. This machine's says the mark wherever a whole
line read after its front matter opens says it, as one cut short
after its mark does; and where it
runs past what an answer reads with nothing certain in that, since
what lies past can't be known to hold no mark. One that holds a byte
of nothing is no text, and no line of it is trusted to open or close
a front matter: it is read with each such byte taken out, and says
the mark wherever a whole line of it does, so neither a byte on or
above the opening line, nor a line that reads as closing the front
matter above the mark, nor a README written two bytes a letter
hides one. One that isn't there
says none. One that holds nothing, is cut short before any mark, or
is no text with no line that says one
says nothing certain and holds none to take off, so a worker's whole
one mends it as ever, though an answer keeps such a quest home, and
the node's log says each such mend, with whether the
README taken says the mark. What would land
keeps the mark only in a front matter that closes with the mark
inside it: one cut short would take the mark off in two steps, and
one left open would lose it to whoever closes it. While this
machine's store can't be read the README isn't taken, until the
worker next says it holds it. The quest's other files cross as ever,
the node's log says it once a link a quest, and the quest's sessions
are told why the copy is beside, one written apart from this
machine's too, and to leave the mark to the person. A worker may lay
the mark, and a worker beside this one is held to nothing here: the
mark that counts is a lasting machine's.
Where a file isn't merged and
one copy only begins the other, both holding something, the longer
stands, which reads a copy cut short as one not yet appended to. A
merge that would make a file larger than 16 MiB isn't made. Where the
worker's copy adds nothing, this machine's stands, said in the node's
log, and is said again, newer than the worker's.
A worker's copy of a record's file that holds nothing is never taken
over one here that holds something, whatever it was built on: a file
cut to nothing loses what a deleted one does, and a worker's deletion
is taken only as said below. It is let be: nothing is written here,
no copy is laid beside,
this machine's version doesn't move and its copy is not said newer,
so nothing is laid over the worker's file either, and the node's log
says so once a link a file. A command whose output goes into a file
empties it as it begins and holds it open until it ends; a copy laid
over that name meanwhile would be renamed into its place, and what
the command then wrote would go into a file no name reaches. So the
worker's file stays as its own writer left it, empty for as long as
nothing there writes it, and what is written into it next crosses as
any write does: taken where it was built on this machine's copy, put
beside where this machine's changed meanwhile.
Which file a worker holds cut so is kept in the quest's ledger as
`cut_by`, by worker and file, with the hash of this machine's copy it
was cut from: entered as the worker says it holds the file empty where
it last held that very copy, gone as it says the file under any other
hash, and dropped with the worker once it is let go. What the worker
writes into such a file is taken as built on that copy, which is what
a command's output is; but what a session wrote into a file a fault
left empty may lack all the copy held. So this machine's copy is kept
first: copied to
`~/.local/state/mycelium/before-share/deleted/<QUEST>/<when>/record/`
at its path, as a file cut to nothing at another machine's word is,
held to the same size, in no quest's record and crossing to no
machine. Where it can't be kept nothing is written, and the copy is
taken away again where the write fails. The node's log says where the
copy lies at each such taking, and the quest's sessions are told once
a link a file, in words that say a session on this machine can read
it. A write into a file the worker never held cut keeps nothing, as
any change does.
What a worker hands over for a carry is taken as it differs, as
before, and an empty file where this machine holds none or an empty
one settles as it did.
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
hasn't sent is said over. One it says again as a copy this machine
sent it before, under no change of its own past the version it last
said, is said so on all the same: the copy is this machine's own, and
the worker's word of it came as this machine wrote the file again.
A version naming more than 16 machines, or
one by a name past 255 bytes, is said over no further. A file of a
quest the worker is given only to read, its own journal of a day
apart (below), or one it may not write of a
quest it may, as its harness log and a scratch folder's are, held
other than as this machine holds it, is not said over yet, and stays
as it is on the worker. One file of a quest given only to read is
said over all the same: one the worker holds as an earlier copy of
this machine's own, the copy it last said it held or one this machine
sent it since, by this machine's ledger alone, under a version
written apart from this machine's. Those bytes are this machine's
whatever the worker wrote between, so its version is said over and
this machine's copy is said to it again at once, and a worker whose
link began again while this machine wrote takes what this machine
holds now; bytes this machine never sent it stay, and so does an
earlier copy it wrote over this machine's newer one, under a version
that holds this machine's, which is its own change. What a reader
wrote itself gives way in one case alone, said next, and only once
its copy is kept on this machine. One more file
of a quest given only to read is said over: one of the record, the
worker's own journal of a day apart, that the worker holds under
another hash than this machine's and names at a count of this
machine's own above the one this machine holds. Only this machine
counts its own changes and such a worker writes none of that file,
so the count is one this machine gave an earlier copy and lost, as
a ledger written whole from an older state leaves it; left so, the
worker's copy reads as the newer for good and this machine's never
crosses. Only the count went back, never the file, so this
machine's text is taken as the newer. A worker that names a count
of a third machine above the one this machine holds is left out:
its copy carries a change this machine lacks, more than a count it
lost. This machine counts its copy one past the count the worker
named, enters the worker's copy as the one of this machine's that
the worker holds, so a link that ends before the worker takes this
machine's is settled as the next begins, and says its copy to the
worker again over the worker's version. The worker's copy gives way.
Where its version names no change of the worker's own it is a copy
this machine sent, and is kept nowhere. Where it names one, the copy
may hold what the worker wrote on a copy this machine sent it, which
nothing tells from one it only took, so nothing that stands there is
laid over with no way back: this machine asks the worker for the
copy, as it asks for the worker's own journal of a day, and writes
it through to the disk under
`~/.local/state/mycelium/before-share/deleted/<QUEST>/<when>/`, in
`counted-past/<WORKER>/record/` at its path, before anything is
counted or said. The copy is written as it would land in the record
on this machine, each place under a home folder under this
machine's, so it reads against this machine's own, and is synced
through what wrote it and no folder with it. It is in no quest's
record and crosses to no machine. What is kept so is held to the
size a quest's files that went at another machine's word are, and
with them: the oldest lots go first, never the one just
kept, so a copy kept there goes once later lots fill the size. A
copy that never comes, or can't be kept,
has nothing counted and nothing said over it on that link, and is
asked for as the next link begins; of one that can't be kept the log
says `FILE of QUEST, which WORKER, a worker given it only to read,
holds under a count of this machine's own above the one held here
and a change of its own, couldn't be kept here before this machine's
copy is said over it, so nothing is counted and nothing said of it
on this link, and it is asked for again as the next begins: WHY`. A
file a worker may send none of, as its harness log, is left as it is
under a change of the worker's own. The node's log says once a file
counted so: `FILE of QUEST is held by WORKER, a worker given it only
to read, under another hash at N changes of this machine's own,
where this machine counts M: this machine lost count of it, so its
copy is counted past what the worker said and is said to the worker
again, and the copy the worker holds gives way to it there, kept
here first at PATH`, or for one kept nowhere `kept nowhere: it names
no change of the worker's own`. A count past half the counts
there are is counted past by nothing, so a worker that names what it
likes leaves this machine as many changes to count as it takes; nor
is the file of a worker given the quest to write, whose version is
read as any it says. A copy this
machine's stands over, said again by the worker as it is, is answered
with this machine's said newer once more, and isn't asked for again on
that link until the worker has held this machine's copy or this
machine's has changed: the same bytes said after that are a change like
any other. Its harness log is never taken, nor a deletion but as said
below, nor anything of its scratch or clones, and the worker is kept
apart from the machines sharing the quest, so none of its runs reaches
this machine's trees. Each file taken, written over this machine's or
merged into it, is said in the node's log, with the worker that wrote
it: `took FILE of QUEST from WORKER, a worker given it to write`. One
put beside is said as that, with where it is, and never as taken: `put
FILE of QUEST from WORKER, a worker given it to write, beside this
machine's copy of it, as PATH`.

A file of the record that a worker given the quest to write removes
is taken away here only where all of this holds. A session of the
quest lives on that worker's machine, as this node knows it by that
machine alone, one parked there apart: the removal is then the
session's, and a sweep of a machine the session left takes nothing.
Only workers given the quest ever changed the file. The copy this
machine holds is the one that worker last said it held. And the file
is not the README, nor the harness log. Which files only workers
changed is told by file and by no machine, so a session carried from
one worker to another removes there what it wrote on the first: the
file's version names, beside this machine, only workers whose writing
of it was taken here, and this machine's own count of it is one, the
taking of a file made on a worker, or the count the quest's ledger
keeps as `by_workers`, which is entered at each later taking of a
worker's copy over a file that was only workers' before it, or over
none. A file this machine made or changed, and one another machine
sharing the quest changed, is never taken away so, whichever session
wrote it there. The file is kept first: moved to
`~/.local/state/mycelium/before-share/deleted/<QUEST>/<when>/record/`
at its path, as a file that goes at another machine's word is, held to
the same size, in no quest's record and crossing to no machine. One
that can't be kept stays, and the log says `left FILE of QUEST here
though WORKER, a worker given it to write, removed it there, as it
couldn't be kept first: WHY`. This machine then holds the file deleted
at a version newer than the worker's and than every other machine's,
so each machine sharing the quest takes the deletion as any, a
machine the quest is given to after is laid no copy, and what the
worker writes at that name next is taken as a file written anew. The
log says, once for all a `Holds` named, `removed N files of QUEST
here, under FOLDERS, as WORKER, a worker given it to write, removed
them where a session of the quest lives and only workers given the
quest ever changed them; each is kept under PATH`, the folders quoted,
eight at most and the rest counted. A removal that is not taken leaves
the file here, deleted on the worker, and it is laid on a machine the
quest is given to after; the log says so once a link a quest, naming
the first such file: `left FILE of QUEST here though WORKER, a worker
given it to write, removed it there: a worker's removal is taken only
of a file of the record, its README apart, that only workers given
the quest ever changed, removed as this machine holds it, where a
session of the quest lives; said once on this link of this quest`.

A worker given a quest only to read has one file of the quest's record
taken: the journal a session on it keeps of a day,
`record/attachments/journey/YYYY-MM-DD-from-WORKER.md`, the date as
four digits, a dash, two digits, a dash and two digits, and WORKER the
worker's name whole, as this machine names its link to it. A day's
journal is kept in parts, so that an entry writes one part and not the
whole day. The harness begins a part where the one before it would
pass a size, and names it with a dot and its number after the date,
`YYYY-MM-DD.N-from-WORKER.md`, N counting from 2, in digits alone with
no zero first. The day's first file says no number. Each part is the
worker's journal of that day as the first file is, by the one reading
of the name, so it is taken of a worker given the hypha only to read
and joined by entry as a day's journal is (below). A name that says
`.1`, a zero first as `.02`, no digit after the dot or anything beside
digits there names no part and no journal, and is read as any other
file of the record. The parts of one day and machine read in the order
of their numbers, as numbers, the first file before part 2. The node
orders nothing by them and joins two copies of one part as it joins
two of a day: that a part once closed is never written again is the
harness's to keep, and no rule of the node's. No name
that only begins or ends so is that file, none in a folder under the
journey's, and no other file of the record, whatever the worker writes
there. That widens who writes this machine's record: every worker
given a quest only to read gains the files of its own journal in that
quest's Journey, under its own name, whether or not a session lives
there. Any eight digits so shaped are a date here and any number so
shaped a part, so a worker may name more files than there are days,
within the bounds that follow. The file is
asked for and taken as a file of a worker given the quest to write is,
in the same turns and within the same bounds: whole, nothing unasked
or past 16 MiB, inside the 1 GiB a worker and a quest, never its
deletion, and put beside this machine's copy where that was changed
apart. The log says `took FILE of QUEST from WORKER, a worker given it
only to read, its own journal`, and says whose it is so of one put
beside or stood over. Of the files an end takes from one worker,
a writer's as a reader's, it says that line once in 60 s at the
most: the first as it is taken, and those taken before the 60 s
have passed as one line once they have, at the next file taken or
the next look, `took N files from WORKER since this end last said
what it took, 60s ago or more, the first FILE of QUEST, WORKER being
a worker given it to write`; one alone is said as the first is.
One asked for is waited on at the worker's
leaving as a writer's is; one refused at a bound is not, where a
writer's is, and the finding of it says the worker is given the quest
only to read. One the worker sends unasked is said once a link, as any
file a reader sends is. Of its scratch, only the gates' and the
outbox's files this machine asks for are taken. None of this holds of
an end served as a worker that never said it is one, of which nothing
is taken or told.

Where such a worker says it holds another file of the record that a
worker given the quest to write may write, other than as this machine
holds it and under a change of its own that this machine's version of
the file hasn't seen and this machine said no copy of its own over
(above), the node's log says `WORKER, a worker given
QUEST only to read, says it changed at least N of the files of its
record there beside its own journal, which stay there; said once on
this link while it stays given so`, and the node tells the quest's
sessions so, as a finding. A file this machine asks for to keep
before its own is said over it (above) is none of these. Where the
sessions' group can't be read, or
a worker began the quest, the log says the finding's words too and
nobody is told. Both say how many files that one `Holds` named so,
with those the worker named while this machine shared the quest and
hadn't given it, kept to be heard at the gift; that is the least the
worker changed. Neither says a file's name, each name being the
worker's word. The finding says that all of it is the worker's own
word, which nothing proves, that telling it changes nothing, and that
whether the worker should write the quest is the person's or the
quest's owner's to say. The log's line is said once on a link while
the worker stays given the quest only to read: no later `Holds` on
that link says it again, and one on a link begun anew says it once
more. So does one heard after the link found the worker given the
quest to write, by a `Holds` of the quest heard then or at one of its
looks, each a second after the last ended at the most, or found it
given the quest
no longer, at a look, and the worker was then given it only to read
again; a gift changed and changed back between two looks, with no
`Holds` heard between, is not found. The sessions are told with the
log's line, but once for a worker and a quest, and a node started
again tells them nothing it told them before: again, with a link's
first such line, only where the line's count is at least twice what
they were last told, or the mark in `given` of a quest given to the
worker itself shows another time than it did as they were told, or
after the worker was found given the quest to write or given it no
longer. What they were told is kept in this machine's state, under
`told-changed`, a file for a worker and a quest that holds the count
told and the time the mark showed, for 16,384 workers and quests, and
one more lets all go, so each is told of once more; a file outlasts
its gift and its worker, and is taken away only by a link that heard
the worker say such a change and finds it given the quest to write or
given it no longer, or that hears it as the quest's writer, or by the
link that kept it, at once, where its telling went to the log alone.
Where that
file can't be read or kept the log says so, with where it is, at each
link's first such line, and nobody is told, for as long as that lasts;
one that reads and holds no count is read as never told. A gift said
again as it stands leaves its mark as it was written, so nobody is
told again for it; a mark's time moved any other way, as by a state
folder put back without its times or a command of an older build
saying the gift again, tells each once more. The count kept only rises
while the gift stands as it is, so a worker that once said many files
is told of again only at twice as many. The first start of a node that
keeps the files finds none and tells each once more; and the file is
kept before the finding is kept as a message, so a node stopped
between the two has told nobody and holds them as told.
Nothing more is taken or asked for by the telling, and nothing is
given: the mark in `given` is this machine's to change, and is read
once more, holding this machine's gifts, before anything is told, so a
mark a hand is still writing tells nothing; where the gifts can't be
held, as where another holds them still after five seconds, the log
says so once a link, nobody is told at that `Holds`, and no quest's
are tried again on that link before its next look begins. The finding
says in words the share that gives the worker a seat. What the worker
said it
changed is kept on the link, up to 10,000 files a quest, and heard as
a `Holds` is once a look of the link, or a `Holds` heard on it, finds
the worker given the quest to write, so those files are asked for then
with no word more from the worker; a link begun since hears all the
worker holds anew. A copy the worker only took from here carries no
change of its own, so a worker machine that reads a quest and writes
nothing has nothing told of it; nor has the copy of this machine's that
the worker last said it held, whatever count of its own it comes under,
unless its version follows this machine's, when it was written on this
machine's copy; nor has a quest this machine shares no longer.

A quest a worker began is taken up, so what a lane on a worker machine
makes reaches the machines this one shares with. One a worker names in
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
1,024 quests one worker began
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

A worker machine's node shares of itself each live quest kept there
that was never shared, so none stays there for want of a session's
ask. On each link to the machine kept as having made it, it walks its
quests' folder once what that maker shares was heard on the link, or
ten minutes after the link's first look where the maker says nothing
of it, and again each ten minutes while that link stands. It waits for
that word so a record kept there with no ledger, of a quest the maker
shares with it, is taken up as the maker's and moves aside for the
maker's copy before a walk could share it as the worker's own. A walk
takes each name in the folder shaped as a quest's id whose record is a
folder, never a link to one, of which the node keeps no ledger, no
mark of a person's stop and no line of a share once stopped. It walks
only where its record of that maker was laid as the machine was made:
one kept on the maker's own first word, or whose mark can't be looked
for, is read as none, as a start and a run read it, and the walk
shares nothing. It comes to the quests the newest id first, an id
opening with the day its quest was made, and shares each as a
session's ask through the worker socket shares one, a quest above it
there that was never shared either going first. A walk shares eight at
most and judges sixteen, those refused among them. One that stops for
having shared eight begins the next at the newest again, those it
shared having left the list; one that stops for having judged sixteen
has the next begin past the last quest it came to, so on a link that
stands those refused keep no other from its turn. One refused keeps no
ledger and is judged again when a walk comes to it. Where the folder
can't be listed, or what is kept of one quest can't be looked for, the
walk shares nothing: not knowing is not never shared. What a walk says
goes to the log of the process that carries the worker's end of the
link; where the maker dialled, that is the maker's log, behind `link
to WORKER:`. It says each quest shared; each refused, or failed by a
file of the machine's own, eight by name and then once that there are
more; a walk that shared nothing, and why; and the quests left for
having ended, eight by name and the rest counted. All but the first
are said once in six walks of one link while they hold, an hour apart
at the least, and a link made anew says them again.

A walk judges by the worker's own folders, so a quests' folder that
outlived its machine's state reads as holding only quests never
shared, each of which the machine that made the worker may hold as its
own. That machine takes up none it knows, and only it can say so. So a
machine names to a worker, with what it shares, in `known` of its
`Shares`, each quest the worker named as shared on the link that it
knows and never gave that worker, judged as the worker first names it,
up to the 1,024 names a link takes. A worker that hears a quest so
named by the machine kept as having made it stops its own share of
it, as a share it decides to stop itself stops: nothing of the record
is written or moved, and the line of a share once stopped is kept, so
no walk comes to it again. Its log says once a link `ID is kept here
and MAKER holds it as its own, so it is not shared from here`. A
quest the same `Shares` names as shared with the worker is left, as
one its maker gave it since, and so is one carried on a machine's
own word within six hours (below), and one the worker holds on the
own word of a worker beside it that hasn't ended there, for as long
as it holds it so (A Link); no other end's `known` is
heeded, and an
end older than `known` reads a `Shares` that carries it as it reads
any. The walk that first comes to such a quest still shares it once,
and says so, until the maker's word is heard.

Known wrongs of that walk. Its turn, what it has said and its first
walk are a standing link's alone: a link made anew walks once it heard
what its maker shares, begins at the newest and says again what holds,
so a link remade each minute walks and says each minute, and where
sixteen of the newest are refused a link remade before its second walk
comes to no other; a link whose maker says nothing of what it shares,
and that stands under ten minutes, never walks. After eight shared the
next walk begins at the newest, so quests refused that are newer than
a backlog are judged again between each eight shared, sixteen a walk.
The maker takes up 1,024 quests a worker began that stand there at
once,
and a place frees only as such a quest ends: a worker keeping more
live quests than that has the newest at its first walks taken up, and
each quest made after waits, one a session asks for among them. A
quest whose README says it concluded or was retired there, never
shared, is left on the worker unshared, and each quest under it with
it, as is each under a quest that ended there and whose share stopped
since: a look stops the share of a quest ended here that the other end
doesn't name, and the maker names none it never heard of. Where a
maker's word of what it shares first comes more than ten minutes into
a link, a record kept with no ledger, of a quest that word names, was
shared as the worker's own by then: the maker takes nothing of a quest
it gave to read, and the worker keeps its own copy. A quest under a
live one whose share a person stopped is refused at each walk that
comes to it, in the words a session's ask is refused in. A walk and a
session's ask carried by two processes judge one quest in no turn, so
it may be said shared twice, and a person's stop of a quest laid while
a walk judges it is lifted by that share, as one laid while a
session's ask judges it is. The walk runs wherever a machine keeps
another as having made it by a record laid as it was made, whatever
that machine declares itself.

A machine that declares itself a worker, as one whose sessions reach
their node through a worker socket does, shares quests
only over a link whose other end has declared itself none, as the
machine it works for does, whichever end dialled, or whose other end
made it: the end that dialled it and said in its hello that it
`releases` the machine, with which a worker shares whatever that end
declares, be it
nothing, as a home with no declaration written does, or that it is a
worker, as a worker machine that makes a worker machine does. Worker
machines link with one another, and a quest given to one worker machine
is given to no other by that link: two worker machines carry between
them only a carry's handover, as below. Until the other end's `Machine`
comes saying what it declares, a worker's end says nothing of a quest
and takes nothing said of one, and an end that takes no facts is never
taken to have declared anything, so a worker shares nothing with it; not
so the end that made the worker, with which it shares from the link's
opening. Every dial through a provider's program says `releases`,
whichever node made the machine, so that word says no more than that the
way in can: a node given such a way in to a machine another node made is
taken for its maker at both ends, and lets the machine go on that
machine's word that it has handed over, whatever its maker has yet to
take of it; but only at its own end where the machine's record of which
machine made it names another (A Shared Quest), or where no key pinned
to that node's name let its link in, since the machine then takes the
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
made the other or reached it as its maker does, as two worker machines
of one home are, carry between them only a carry's handover. An end
says, of each quest given to the other end as a quest is given to any
worker, that it shares it, with `handover` its one scratch folder where
that folder is shared, no clone, and neither as ended nor as shared for
the quests under it; and it says and sends of that quest only the
files under its own folder of the handover, `handover/<machine>/`,
named by its machine's name up to the first dot as a leaving machine
names it, each held to the sizes a worker is sent, and a carry's
files there to the carry going to the other end or having started
on it, as a worker's are. The other end
takes that only of a quest marked as taken from this end for a carry:
an empty file `siblings/<machine>/<quest>/carry` in the shares'
state, made on the word of the end that made the taking machine, or,
of a quest the taking machine holds nothing of, on the sending
machine's own word for a session it carries there, kept as
`siblings/<machine>/<quest>/on-its-word` beside it (A Link). It
stands until the quest is taken
back from that machine (`mycelium unshare --from`), or, made on that
machine's own word, until that word is left behind (A Link). Of a
marked quest
it takes the files under the sending end's folder of the handover and
nothing else, whatever that end says: no file of the record but of a
quest it holds on that end's own word (below), no other scratch, no
clone, no word that the quest ended, and no deletion, so a handover
swept away where it was left stays where it was taken. It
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
folder named for sharing may hold, so no worker machine fills another's
disk and what was taken can be shared on. It takes only a file it asked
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
again hears it afresh. The pieces staged of a worker machine's files are
held to sixteen files, or as many as are asked at once, as a worker's
are. A file sent unasked is said once a link for its quest. So is
a piece that ends past the length it says its file is to hold, or
that says another length than the file's first piece on the link
did: it is dropped, the length the first said being the one the
file was weighed by, and nothing else of the quest is refused for
it, since an end whose file is written as it crosses sends such a
piece, then says the file anew and is asked for it from its start.

A worker machine's file is taken as a worker's is in three more ways. It
lands as a file nobody may run, whatever mode that end says. A file
named at a path longer than a worker may write is not asked for, said
once a link for its quest. And a file that twice doesn't hold what its
hash says is only logged, so no name that end chose reaches a
session as mycelium's word. Unlike a worker's, a file that end
wrote again apart from the copy here is taken over that copy on
either end, never merged with it or put beside it: the folder is
that end's alone to write, a copy beside is counted by no bound
here, and its name would be told to sessions. Taking a quest's
handover up from a worker machine
moves nothing aside: what this machine and its home left in that
handover stays where a carry reads it.

An end on a
build before this one shares nothing with another worker and lets go
what one says of a quest. Two things this leaves as they are: a
machine whose name in the realm holds `_` or `@` hands nothing over
so, since its sessions' harness takes no such name and writes the
folder under the system's hostname instead; and a taking end that
held no
ledger of the quest shares it from then, so says it to its home,
which takes nothing of a quest it never gave that worker. A home
that asked the carry itself gave that worker a seat first, as A
Node Tells a Session to Carry Itself says of a carry the person's
own login
asks; a carry ordered on the worker machine itself leaves its home
giving none.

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
worker, as a maker reaches a worker machine through a provider's
program: it is served what it was given from the link's opening, as that
way in served it before this rule, whatever either end declares or comes
to, the maker itself a worker or its node yet to answer: a new worker
machine's node is often slow to answer as its first link opens, and a
machine that makes worker machines may itself declare a cost. A machine
the node made for the person is reached as no worker, so its maker goes
by what the two declare; where such a machine declares itself a worker
and its maker a cost, the made end shares, and says it has handed over,
to a maker that takes none of it. A made machine takes what such a
maker serves it only as a worker: one that declares itself none, or
nothing, serves that maker as any machine serves a worker, and takes
up a quest that maker names which it has no record of as one a
worker began, the quest given to it among them, which it so holds
with its maker given it to write. Where the maker declares a cost,
or has yet
to say what it declares, both ends must run a build with this rule:
against an end on an older one, the newer end shares and the older
takes none of it, and a leaving made machine stands until its make runs
out. Elsewhere an end
that declares itself a worker, or speaks of a quest
having never said what it declares, is served as a worker is, though
its way in makes it none: only the quests given to it, and of what it
says of one
only what it was given to write is taken, and of one that declares
itself a worker its own journal of a day (below); one that declares
itself a worker is served too the README of each quest kept above
one it writes (above). So a worker machine that
dials the
machine it works for takes no more through that link than it was
given. Only what is shared is narrowed so: what a worker may not ask
of this machine goes by the way in, and between two workers by what
both declare, and the gates a worker is given go by the way in alone.
An end that declares itself no worker, or declares nothing, or
takes no facts, is shared with as any machine of the person's is. A
machine on a build older than this rule serves a worker machine that
dials it as it serves those; a worker machine's links go only to worker
machines today.

The end that made a worker, the one whose hello says its way in
`releases` it while the other's says no such thing, names with each
`Shares` the other machines it gave each of those quests, in `given`,
by the quest's id: at most 32 a quest, since a quest's lanes sit on a
few worker machines and each name is a folder the hearer keeps. Where
more were given it, the machines a link of its node reaches now or did
lately are named first, and then the first by name. A mark stands for
every machine
ever given a quest and a worker machine made later is named later, so
the first by name alone were the oldest, stopped or gone as they may be,
and the worker machines that answer today went unnamed. Only an end its
node keeps in its own process knows which machines are linked, and
counts those its node keeps a link to in that process, none whose link
another process carries to it; any other end names the first by name. A
machine it made for the person is served every quest and is named
none. It looks at who was given what as the link opens, when it first
says a quest, on the first look after a quest is given or taken back
on this machine, a gift said again among them, and every tenth look
after, so a give or a taking back is said, whole, within a look, and a
set that changed any other way within ten looks. Which machines are
linked it
reads on every look, and a set cut by others than are linked now it
cuts anew at once, as it last found it and with no mark read: a worker
machine that links later is named on the next look to the worker
machines that had their names, not ten on, since the links of a node
that starts again come up one after another and it may go before the
first of them is told the rest. A machine whose link went counts as
linked for two minutes and a half more: past two of the waits a node
leaves between its dials of a machine, with 28 seconds over for the
dials between them. A worker machine's node that starts again, or a link
dialled anew within them, so moves nothing, and a node that stops tells
no worker machine the fewer links it had left; after them the machine
gives its place back. The node counts the time from when the last link
it kept to the machine went, so a link made or dialled anew meanwhile
counts the machine as linked for as long as any other does; a node that
starts again knows of none that went before. A set that names the same
machines is not said again, so where 32 or fewer were given a quest
a link that comes or goes says nothing. What a worker machine is told so
says which of the machines beside it its maker's node keeps a link to or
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

One mark more is written between two such words: where a program on
the maker asks the machine made to carry its session to a machine the
record doesn't keep as given the session's quest, the machine made
keeps that machine as given it (The Socket, `CarryAsked`), since its
maker asks so only once it gave the quest and may ask before it next
says which machines it gave. The mark is held to what a `Shares` is:
a machine's mesh name, never the hearer's own nor its maker's, a
quest's id, 32 machines a quest, in a record last kept with no fault.
The maker's next `Shares` is kept whole over it, so a machine it
leaves out then is taken out. A quest that ended on the machine
made is given to no machine by its maker, so its asking keeps no
mark: that session is carried on the machine's own word (The
Socket, `CarryAsked`).

A mark that is no word of the maker's stands in the same folder:
`siblings/<machine>/<quest>/on-its-word`, this machine's own record
that it took the quest's handover on that machine's word, or let a
lane that machine sprouted here of a quest it gave, its maker
having said nothing of the two (A Link). No `Shares` writes it, and
nothing reads it as `given`: a machine beside is answered of no quest
by it and no run is let by it. It goes as a person takes the quest
back from that machine here, as the maker's `Shares` names that
machine as given the quest, and as a word left behind (A Link).

That end also says what a worker can't judge while its maker is away:
which machines reach a quest. It judges as it answers a quest asked
of it ([A Link](a-link.md#a-link), `Hypha`): a quest given, or one under such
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
quests three deep, and the looks between judge none. What one
judging reads of this machine's quests and marks, every other link
of its node whose judging begins within two seconds after judges
by too, and so does one that was waiting its turn since before
that judging began; so a node with many links reads each about
once in two seconds, and again as a look first says a quest, and
not once a link. The marks of the quests workers began it lists
once for all that judge so, every worker's, as the first quest
asked of wants them, and it asks the disk again only of a mark that
listing names and of a worker's marks it couldn't list. One written
after is read by the round that follows, and sooner where the round
has yet to list the gifts of the machine whose mark it is: that
machine's marks are listed again as its gifts are, so a gift so
listed is weighed with the mark written before it. What a worker
is told can so rest on a mark read
up to two seconds before its own judging began: at its oldest it
is two seconds older than it was, twelve seconds and that
judging's length where it was ten and that. A look that first
says a quest judges by nothing read before it was asked. The
links of one node judge one at a time. An end holds at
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

With `given` that end names, in `writes`, those of the machines
given each quest that write it: each given it to write or given a
seat. The machine made keeps it as an empty file
`siblings/<machine>/<quest>/writes`, only of a machine it keeps as
given that quest, and on every other term as `given` is kept. An
end older than `writes` names none, and none is then kept as
writing.

By those two words two worker machines the same machine made share
a quest's record over their own link, with nothing asked of that
machine, and so while it can't be reached. A worker says the record
of a quest to a worker beside it that its maker said was given the
quest: as much of it as a worker given a quest only to read is
sent, and never the README, a deletion, a file whose name says it
holds a secret or anything of the quest's scratch. It takes what a
worker beside it changed only where its maker said that worker
writes the quest: a plain file of the record that a worker may
write, held to a worker's sizes. A change
from a worker its maker never said writes the quest is turned
away, and the log says so once a link for the quest, naming the
worker first and ending on what gives it. A file both wrote apart
is settled by neither: each keeps its own until the machine that
made them settles the two, as it does today. What a worker took
from a worker beside it it doesn't say on to its maker until the
maker says the same text, so the maker never takes it for that
worker's own writing and lays it beside its own copy. Known wrong:
two workers that different machines made hear no `writes` of each
other and share by their makers still; a README, past the first
copy below, and a file whose name says it holds a secret, cross by
the maker alone; and a file one worker wrote and the worker beside
it then changed, with their maker silent, comes home as written
apart.

A session a worker carries to a worker beside it on its own word
(A Link) brings the quest's record with it by neither of those
words, while the machine that made the two has said nothing of
them. The worker left says the record to a worker it gave the quest
to write, as the share step of a carry there does, where its maker
said nothing of that worker and the quest. The worker landed on
takes it from the worker whose own word it holds the quest on
(`siblings/<machine>/<quest>/on-its-word`, above) and from no
other, so a third worker's say of that quest is taken by nobody.
What crosses is what crosses by the maker's words, held back from
the maker the same way, and the quest's README besides, as a first
copy and no more: asked for only while the worker landed on holds
no README of the quest, taken only where it is text that says what
a look reads of one, and never written over one that stands. One
not taken is said in the log each time it is sent: `MACHINE, a
worker beside this one, sent a README of QUEST that is no text or
says nothing a look reads, so it isn't taken: this machine holds
none, and that hypha's other files cross as ever`. A worker says
what it holds once. So what a worker said of a quest's record to a
worker beside it that takes no record from it yet is kept on their
link, as what it said of a handover is (above): only of a quest it
names as shared, 10,000 files in all at most, and none of them
asked for or written. None is kept where the worker beside it says
that quest's record to the first worker itself. It is heard at the
first look after the worker beside it comes to take the record from
it, by the maker's word or by its `on-its-word` mark, or at the
first worker's next word of the record, whichever comes first.
Taking the quest
back on either worker (`mycelium unshare --from`) ends it there,
and once the maker says the worker landed on was given the quest
the worker left says the record by that word, as above. What the
worker landed on writes of the quest reaches the machine that made
the two once that machine hears of the carry, from the worker left
or by the line it swore to the worker landed on, and gives that
worker the quest (Carrying a Quest). Known wrong: what either
worker writes in the README after that first copy reaches the other
by no road; what the worker landed on writes reaches the machine
that made the two by none where that machine hears of the carry
neither way; an attachment past a worker's sizes stays where it was
written.

A lane a worker's session sprouts into a ramus of its quest on a
worker beside it, asking that the worker be given the ramus (The
Worker Socket, a sprout's `give`), is brought the record the same
way and on the same two words: the worker that sprouts it gives
the ramus to write for the lane, and the worker it begins on holds
the ramus on that worker's word before the lane starts (A Link).
No handover crosses for it. What the lane writes of the ramus
reaches the machine that made the two once that machine gives the
worker it runs on the ramus, which it does on hearing of the gift
from the worker that sprouted it, told as a carry that left that
worker (Carrying a Quest). Known wrong: it reaches the worker that
sprouted it by no road but that machine.

A session's ahead file crosses between two such workers on a mark
of its own, with no gift made and no carry ordered. A session's
scratch is sent to the machine it will land on before its carry
(The Bulk Road), and that machine takes a part only where it holds
the file that names it: `<session>.ahead.json`, in the own folder,
of the quest's handover, of the worker the session leaves. That
worker's node binds the file to one worker by writing
`<session>.ahead.bound` beside it, a line each: the session, the
worker it is bound to, and the hash of the ahead file as it
stands. Once the mark is laid, its link to that worker looks
whole, says the file, and sends it when asked, only under the hash
the mark holds when the link reads it, and only while the mark
names that worker: a file written again is said again once it is
bound again. Nothing else of the handover and nothing of the
record leaves by it, the mark included. A mark the node didn't
write itself since it began binds nothing: the handover is a
session's to write. The node keeps what it bound in memory alone,
1,024 sessions a worker at most, and binds no session past that.
The mark leaves with what it binds: it is taken away, and the node
lets it go, at the whole look of that link that finds the ahead
file gone, the quest given to that worker, as a carry's share
gives it, which says the whole folder after that, or the quest not
shared there; and a mark whose ahead file is gone is taken away as
its folder is next bound in. The worker it is bound to never reads
the mark. It takes the file only from the link whose other end is
the worker that folder names, only where it takes that worker's
own writing of the quest, by its maker's word that the worker
writes it or by its `on-its-word` mark, and only one under 256 KiB
that it asked for under the hash it was said with; any other is
let be, as a file it never asked for is. Where the handover is
marked as taken from that worker for a carry, the file crosses
with the rest of it. What a worker said of an ahead file before
such a word stood is kept on their link, in memory, the newest of
each session and 1,024 sessions at most, and heard at a whole look
after it stands. A worker that holds the quest on the other's own
word for a pass alone lets the quest go once its node has dropped
the pass's parts: where its `on-its-word` file stands alone
between the two, it keeps no word of the quest and another
machine, no gift of it and no record, its ledger names no file
outside that worker's own folder of the handover, and its scratch
holds only ahead files and their marks there, a `tmp` that holds
nothing and a `bulk` of machines' folders that hold nothing, it
ends its share of the quest, takes those files, the folders left
empty and the `on-its-word` file away, and writes no taking back,
so the quest comes on that worker's word again. With anything more
of the quest there, a part of another session's pass among it, it
takes nothing away, and its log says what it holds. Known wrong:
an ahead file of another session of that worker's, no part of
whose pass lies there, goes with the quest, and is sent again at
that session's next binding; a node begun again binds nothing
until a pass is bound
anew; an ahead file asked for under a mark that is laid again
before it is sent is sent only once the new mark is found; and a
worker that has stopped naming the quest on the link is asked for
no ahead file of it.

Any end that dials in can say `releases` in its hello, so a machine
keeps as the one that made it the first that does over a link a
pinned key proved, one let in by a key pinned to that end's name as
`ssh --from NAME` pins it ([A Link](a-link.md#a-link)): by name, in `made-by`
under the same state. It takes `given` by that machine's word alone
after: an end that says it later is one that made no machine, and the
log says as its link opens that another machine's word is kept, and
never whose. An end that says it
over a link no such key let in made no machine, whatever the record
holds, the name it says among it: the name is its hello's word,
which any end so let in can say, so its `releases` is taken as
unsaid from the link's opening. It is not kept, it is weighed by
what it declares and shared with as that earns, it is told of no
handover, its word of `given` isn't kept, what it tells of its
carries is kept or refused as any machine's that made nobody here
is, and ways cross with it only as with such a machine. The log says
so as its link opens, in one line that is the same whatever the
record holds, so an end that tries names reads nothing of the record
by it: ``NAME says its way in releases this machine, over a link no
key pinned to its name let in, so the name is its own word alone:
that word is taken as unsaid, so it made nobody here, is weighed by
what it declares and is told of no handover, so a machine it did
make stands past its work's handing over; a key is pinned to a name
where this end is started as `mycelium ssh --from` that name, as a
line of this machine's key file does and a program that carries the
link itself may``.
So a provider's way in must let the maker in by a key pinned to its
name for its word to be heard at all. A program that carries the
link itself, with no SSH between, starts the far end as
`mycelium --realm REALM ssh --from NAME`, with the link it asks,
`mycelium link --realm REALM`, in `SSH_ORIGINAL_COMMAND`, as SSH
sets it for a key's line; one that starts plain `mycelium link`
there is told of no handover, so the machine it made stands past
its work's handing over, and where that machine and its maker each
declare a worker, the maker's starts, steers, updates, carries and
ends there are refused.
The name
after `--from` is that program's word: it is as strong as whatever
let the program's caller reach the far account and no stronger, so
`--from` proves nothing in itself. It is the name the node that
dials says in its hello, and an end that says another is refused,
as one that came in by that name's key and so can't be another;
the node runs its program with no word of that name, so the
program holds it by its own means. And the program takes
`MYCELIUM_FROM_A_WAY` out of what it starts the far end with, as
the node runs it with the node's own environment whole: set, it
marks the key that let the link in there as pinned from a way
passed on, whose word that it made a machine is unsaid too.
And a record, an older
build's or one a machine's making wrote, makes an end the maker
only over a link a key pinned to the name it holds let in. The name
is written through to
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
the maker's name in its place and then removing the mark beside it
(`said-made-by`, below), with the node stopped, as a machine's
making does, below. So this stays open: a
machine beside this one, let in by its own pinned key, that says
`releases` before the maker has dialled a machine whose record names
none is kept as the maker; and where the maker's way in is let in by
no such key its word is never heard, whatever the record names, until
a key is pinned to its name. The first is closed by writing the record
as the machine is made, before its node first starts: a plain file
`made-by` in the node's state folder (`--state`) that the node's account
reads, holding the maker's machine name alone, as its hello says it:
ASCII letters, digits and `-`, a letter or digit first, so no dot, a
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
nothing a maker tells, and where a person works nothing but how a
take is weighed: an end whose record bears it has each take judged
as where it never said the word (A Link, frame 21). Where no
person works, a record so marked grants its maker's starts and runs
nothing (A Link, frame 8) and names no home a carry is told to or
arrives at as the person's (The Socket, below), since a machine
beside this one may have said the word first: a hand that knows
the maker checks the record's name, writes the maker's there
where it names another, and then removes the mark, with the node
stopped. A record a build older than the mark kept on a first
word bears none and reads as written at the making, as does one
kept while the node ran such a build again, or copied without its
mark, so a worker machine's record is checked against its maker's own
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
and then removing the mark beside it (`said-made-by`, above), with
the node stopped, which that link is weighed by when it next opens,
and it ends for that at its next keep after the record reads as that
end's, a minute at most where no act of its share runs longer;
until then each take that end asks is weighed as an unsaid end's, and
one refused is answered with the same after why (A Link, frame 21).
Over a link the other end dialled that
line is the answering
end's, so it is the dialling machine's log that says it, behind the
link's name, and it names the machine whose record it is. The
record speaks for an end only over a key a hand pinned: an end let
in by a key pinned from a way passed on to this machine (A Link)
is the word of whichever machine passed the way on, so its
`releases` is taken as unsaid from the link's opening whatever the
record names, and it is kept as no maker where none is kept. A line
says so where that one is said: `NAME says its way in releases this
machine, over a link let in by a key pinned to that name from a way
passed on to HERE, which is the word of whichever machine passed it
on: that word is taken as unsaid, so it made nobody here, is
weighed by what it declares and is told of no handover`. A record
that names a machine names another than any end whose own name no
machine is kept by, so it speaks against that end too; where it
names none, such an end's word stands as where the record can't be
read. It is weighed by what
it declares: a worker as any worker machine beside this one, asked
nothing by it, told no more of this machine's sessions than a worker
machine beside it is and carried no quest as the maker is; a lasting
machine as any that didn't make it; and neither is told that this
machine has handed over. Where the record names none or can't be read,
and on a node that shares no quests and so keeps none, the hello's word
of an end let in by a key pinned to its name
stands as it did for all but a take, which is weighed by the record
as read at each (A Link, frame 21): what a worker shares from a
link's opening goes by
the hello of the end that dialled, as above. An end let in by no
pinned key is not among them: its `releases` is unsaid from the
opening whatever the record holds, as above, so it is shared with
only as what it declares earns. A link whose `releases` stood reads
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
link. By that record alone a worker machine answers a worker machine
beside it for a quest both were given, or one it was given that the
other reaches ([A Link](a-link.md#a-link), `Hypha`), so it is as fresh as the maker's last
word: a machine taken out of a quest's set while no link to the maker
stands is answered until the maker says the set again, and so is one
that reached a quest moved under another, marked to keep its
documents home or written by a worker since.
By that record too a worker machine's node takes a worker beside it for
one a lane of its sessions may be sprouted on
([The Worker Socket](the-socket/the-worker-socket.md#the-worker-socket)): any mark `given` or
`reaches` under a machine's name, whichever quest it is of, names
it. The record keeps the quests this worker machine is served or reaches
and no other, and keeps any machine such a quest was given, one lent
where a person works among them, so it tells no worker machine from such
a machine by itself: the sprout asks more of the machine it names.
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
unless the machine's record names another as the one that made it
or no key pinned to that node's name let its link in,
and releases the machine on that word, having been handed whatever
it gave that machine to write, and having taken up each quest that
machine named which it had no record of as one begun there, as a
maker must of a worker machine it lets go, the quests another node gave
that machine among them. An end that shares no
quest with a machine doesn't let it go on its `HandedOver`, since it
heard nothing of what that machine holds.

Here alone an end takes the other end's word for what it is, where
everywhere else a machine is a worker by its way in. That is bounded
by the link's key, which lets the end in, and by nothing more. An end
saying falsely to a worker that it is no worker, or, over a link a
key a hand pinned to the name it says let in, that it made the
worker where that worker's record names no other, is heard as the
worker's home is: it reads the quests that
worker shares and writes into them, as the home does, and the worker
says what was written on to its home as its own, where a worker's
files are taken only of a quest given to it to write, its own
journal of a day apart, as a quest that
end plants on the worker is once the worker names it to its home, as
one the worker began. An end saying
falsely to a machine that is no worker that it is none either, or
that it declares nothing, as a worker machine on a link it dialled
could, is shared with as the person's own: it is sent every quest that
machine shares, and what it writes of them is taken, which is what any
end let in by that way got before this rule.

A git clone, named or within a named folder, crosses as its `origin`
and branch, never file by file, since two machines writing one `.git`
break it. The other end clones any it lacks with `git clone`, beside
its link rather than in it, and never into a folder already there; one
that fails is told in the node's log and tried again at the next link.
Only a remote over the network crosses (`https://`, `ssh://` or
`user@machine:path`): a local path names a disk the other end lacks, and
a transport such as `ext::` runs a command. A clone with no such
`origin` is refused when named and stays home within a named folder,
as is one whose `.git` is a link to anything this machine can look
at, whose `config` or `HEAD` is a link or anything else that is no
plain file, or whose `config` holds more than 1,048,576 bytes or
`HEAD` more than 4,096: each is opened once, following no link and
waiting on no pipe, and read no further than that. A `.git` that is
a link to nothing this machine can look at marks no clone: its
folder is named and walked as any other.

Each end looks at its shared quests as its link opens, and again a
second after each look ended, and says what changed, as `Share` frames.
The second counts from a look's end so that a look which runs long
still leaves the link that second to hear and to send in. It is a
second of
time and no measure of work: hearing one share that takes as long
spends it. A look that finds nothing stirred rests: it asks nothing
of the disk and says nothing. Each machine keeps, for its state
folder, what moved of the quests it shares, in order: each ledger
and each mark of who was given what as any program writes it,
heard by one watch of the folders that hold them. Where that
watch can't hear them all, no look rests and the log says so
once. A look that is not whole looks only at the hyphae
something named since its link's last look. Those are the hypha
a word heard on the link names, the hypha of an ask out or
waiting its turn and of what is unsaid, the hypha whose ledger is
held back unwritten or moved since, where the link minds it, and
the hypha whose record or named folder the watch of the hyphae's
files heard change. A link with a worker minds the ledgers of
the hyphae it said to that worker or passed over, those given to
it and those it began; a link with another machine minds every
ledger. What the link says of every other hypha stands as its
last look said it, and who was given each is told as it last
was. Where nothing was named, the look rests. A look is whole
where it can't tell which hyphae those are: until its link has
taken a whole look, where a word heard names no hypha or comes
after 64 were named since its last look, and where a hypha named
is one the link didn't say at its last look or serves no longer. It
is whole too where something waits that is no one hypha's, where
a mark moves, where the machines the node's links reach change,
and where that watch or the watch of the hyphae's files can't
say what moved. A whole look comes a minute after the last whole
one all the same, and where it finds something to say that the
looks before it kept back, the log says so once a link, since
something moved that told nothing. KNOWN WRONG: a whole look
walks every hypha its link serves and reads each gift's mark and
the README of each hypha kept above one, and one comes each
minute and at each mark that moves on the machine. A link does not
wait out its second where what moved
is a gift to the machine at its other end: its end looks at its
shared quests at once, and at the quest of a ledger that a word it
heard left held back unwritten once that ledger comes due. Where a
folder of ledgers or of
marks is made, one of the node's links looks at once and the rest
at their pace. Two such looks come no closer than a quarter of a
second, and anything else that moved, a ledger too, is found at
the look a second on. A worker's link to a worker beside it is
woken for none of these and looks at its pace alone. A look
that does not rest walks a quest's
record, or a named scratch folder, only when a watch heard it change,
when it is first looked at or newly named, or when it can't be watched;
a watch that fails or overflows has every record and folder walked.
A named folder that can't be watched because it is not on the disk is
walked once as a look finds it gone, which forgets a clone kept under
it, and is then left out of what a look walks until a look finds it
there; a walk of everything still takes it in. A folder that can't be
told to be there or not is walked at every look.
A named folder that is a git clone as a look comes to watch it is
left unwatched, and holds no file that crosses: each look of a link
that carries the quest's scratch reads the clone's remote and branch,
and looks at no file and holds no ledger for it unless they are other
than the ledger keeps, or the ledger still holds a file under the
folder from before it was a clone, which the look then finds gone. A
clone the ledger keeps under a named folder that is not on the disk
has that folder walked, whichever link or look entered it, so it is
forgotten.

A watcher whose stream doesn't start hears nothing of anything it
holds, what it watched before among it: macOS's starts only while it
holds no more paths than a twelfth of the process's limit on open
files. An end takes nothing as watched from then, its log saying so
and why once. Each quest is walked whole, its record and every named
folder, at its next look and then once in fifteen looks of it, and at
once when it names other folders than at its last walk. One quest, the
first walked that has something there to watch, asks the watcher
again each time it is walked, and no other does. Once the stream
starts the log says so, each quest is walked once more as it is
watched again, and looks go on as before. So that it seldom comes to
this, a link's end raises its own limit on open files to all its hard
limit and the system allow as it starts, as a node does, its log
saying from what to what and how many it holds open as it says so.

macOS's stream holds open, for each path it is given, that path and
every folder above it, and macOS starts no program by a pipe whose
descriptor is numbered 10,240 or higher. So on a Mac an end
gives its watcher the folder that holds every quest's record once,
whole, and no path a record. What that one path hears of a record the
end doesn't watch is let go as it is heard, before a look or a link is
told of it. A record that is a link leading out of that folder is
watched by its own path, the log saying so once, and a named scratch
folder is watched by its own path on every system. Where the folder
itself is heard removed or renamed, each record under it is walked
and the folder is put to the watcher again at the look after. On
Linux, whose watch holds no descriptor a path, each record is watched
by its own.

Whether a quest has ended here is its README's word, read by one
open that waits on no pipe, judged by what was opened and read no
further than 1,048,576 bytes. A README that holds more says what
those first bytes say, cut back to the last whole line among them,
which is all a look asks of one whose front matter closes within
them. A README that is no plain file as it is opened, is no text
as far as it is read, can't be read, or holds more than was read
with no whole line or its front matter left open in what was read
says nothing: its quest reads neither as ended nor as live again
by it, and the walk of the quests above it ends there. A link at
its name is followed. While a shared quest's README says nothing,
a quest shared only as one above others is kept, as it is while a
README hasn't come. No quest reads as ended by the README of a
record that waits to move aside for the sharing end's copy, nor by
one beside a ledger of the quest that is there and can't be read,
of which whether its record waits so isn't known; to a quest shared
only as one above it, either counts as a README that hasn't come.
Each look asks whether a quest has ended of
each quest it serves, and for that ask reads the README only
where something was heard of the quest's record since a look of
that link last read it. The README is read at every look where
its word can't be kept so: where the record isn't watched, as
before a look first names the quest, once its record is heard gone
or made anew, and while the watcher's stream isn't running; where
the README couldn't be read; and where it is a link, or a file of
more names than one, written where no watch of the record hears.
A file of the record that the other end sends, and the link may
write, lets the kept word go before it is written, so the link's
next look reads the README, which it may just have written or
moved aside, whatever its watch has told of that by then.
What a look then does by the answer, stopping a quest that ended
at both ends or walking its files, reads the README afresh. A
kept word answers sixty looks in a row at most, and then the
README is read whatever was heard; one kept for any other reason
than that the last ran out answers a count of its quest's own,
one to sixty, so the words of many quests don't run out at one
look. So a README written with nothing heard of it has the quest
said as it was until something is heard of its record, or for
sixty looks, a minute where looks are a second apart.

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

A look says no change of a file of the record that another machine's
sessions write, where it finds the file other than the ledger holds
it. Such a file is an attachment whose name ends, before its type, in
`-from-` and a machine's name, as a day of a journey,
`attachments/journey/<DAY>-from-<MACHINE>.md`, does, and whose version
counts a change of that machine's, which is not this one. The sessions
of no other machine write it, so what stands there under another hash
than the one held was written by no change made here: a machine that
stops dead as it lays a copy it took comes back holding the name with
none of the copy's bytes, some of them, or all of them under the entry
of the copy before. The entry stands as it was held and nothing is
said, where the file said as this machine's change would be newer than
its writer's own on every machine. This machine lacks the bytes it
holds the file under, and they come as any file's do: a copy another
end says it holds under that very hash takes its turn to be asked,
though the ledger holds the file under the hash named, and is laid
over what stands, a newer one is taken as ever, and an ask for the
file is answered under the state held with no body. An end says each
file it holds as a link begins, so the file is whole again once a node
that stopped links to an end that holds it; where no linked end holds
it, what stands on the disk is left as it is. A file named for a machine
that the ledger counts no change of is said as any file is, since a
machine's sessions may name their files otherwise than its node is
named; so is one the ledger holds nothing of, one found gone, and one
whose size and time stand as the ledger holds them, which no look
reads. What a hand writes here into another machine's file is said to
no machine, and leaves the record as that machine's copy is laid over
it or its deletion is taken.

What stands so is kept first, unless it is empty or only begins the
copy laid, which holds all of it. It is copied to
`~/.local/state/mycelium/before-share/deleted/<QUEST>/<when>/record/`
at its path, as a file cut to nothing at another machine's word is, in
no quest's record and crossing to no machine, and the node's log says
`kept what stood here as FILE of QUEST under PATH before MACHINE's copy
was laid over it: the file is another machine's to write, and what
stood was not what this machine's ledger holds of it`, or, of a
deletion taken, `before it was taken away at MACHINE's word`. So is a
file standing where the ledger holds that machine's file deleted. The
quest's sessions are told nothing. Where it can't be kept nothing is
laid over it and nothing of it is taken away, and the copy is taken
away again where the write fails. A deleted file that is moved aside
as any is, the other end holding no living session of the quest, is
kept so alone.
A copy that a stop left under the entry of the one before is kept the
same way where it doesn't begin the copy laid, as a file written whole
each time doesn't, so a stop may leave many to keep at once. What is
kept of a quest is held to its size as each is kept, 8,192 files and
one gibibyte: the oldest `<when>` goes, whole, and never the one just
made, so what is dropped for them is what was kept longest before.

Only a look and what it hears pass over. Naming a scratch folder for
sharing, counting what a handover folder holds, and telling what of a
quest reached a machine each fail at a folder that may not be listed,
naming it, and the last at a file that may not be read too: each must
have looked at all of it. A look that fails for another cause, as one
that can't list its ledgers or walk a folder, still fails whole for
that link, at each look, and says so. What it found changed before it
failed is said by the next look that stands, and the quest it failed
at is walked whole by each look until one looks at it to the end.

A ledger that is there and can't be read fails no look of a link
whose looks have said its quest, or passed it over as withheld: the
look passes the quest by, walking nothing of it, and the node's log
says so once for as long as that link's looks pass it by. The quest
is said to the other end as the last look that stood said it, but
for the machines given it and those that reach it, which a lent
worker is told: those are named as of any other quest. One that
look passed over stays unnamed.
A quest no look of the link has said is named by its id alone, as
a quest above others, and said as it is once its ledger reads.
Where the other end is sent no quest above others, as a worker is,
or comes to be sent none, nothing may be said of such a quest, and
the look fails whole as any other fault of a ledger fails it. A
quest is passed by until a look finds its ledger read or gone, or
the quest served on that link no longer; that look walks it whole,
or says the quests shared without it, and the log says once which
of the three it found. Meanwhile no look stops a quest shared only as
one above others as spent, as none does while a README hasn't come,
though what the other end says of a quest above others may be
refused while a ledger here can't be read, and is tried again; and
a machine about to leave doesn't say it has handed over (A Link,
`HandedOver`).

A change found while hearing the other end is said at the next look:

- `{"Shares": {"quests", "scratch", "clones", "ended", "above",
  "given", "reaches", "known", "writes"}}`: every quest it shares,
  the other machines given each, those that reach each and those
  that write each where the end made the other's machine (`given`,
  `reaches` and `writes`, above), the quests that
  machine named which this end knows and never gave it (`known`,
  above), the scratch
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
  there, and the node's log says once, as the record is set to wait,
  whose copy it waits for. A quest that ended here, where its
  sharing stopped, and whose README here says it is live again waits
  for no copy: taken up, it is shared from here again, its README
  from the version kept as its sharing stopped, and each file is
  then judged by its version as any shared file is, which the log
  says once. One found waiting all the same, as an older build set
  it, is shared again so at a link's next look, and that link walks
  it and says it whole. A record moves for no worker's copy, this
  machine's or one beside it. No worker's word takes a quest up
  here. Of a record that waits
  for a lasting machine's copy no file of a worker's is asked, and one
  that comes unasked is let be: what a worker given the quest to
  write says it holds is kept, said in the node's log once a wait,
  counted as waited on so a worker leaving isn't let go with it, and
  heard again at the first look that finds the record moved and that
  copy's README here. So is what it says it holds of a quest whose
  ledger on this machine is there and can't be read, of which whether
  its record waits so isn't known: kept, said in the node's log once a
  wait, and heard again at the first look that finds the ledger read
  and its record not waiting so, one found waiting so kept on as
  above; let go unheard at the look that finds the ledger gone, the
  quest shared here no longer; and where the worker was given the
  quest to write, counted as waited on meanwhile, so it isn't let go
  holding the only copy while the ledger is there. The record moves
  at the copy's first file, a
  journey before a README, so the wait runs on until the README has
  come. What a worker writes is weighed against this machine's, file
  by file, and a record moved aside first, or one moved whose README
  is yet to come, would leave it nothing to be weighed against.
  A scratch folder named moves aside as it is named. It is said
  before the files, so a folder's files are carried once heard of.
  An ended quest's record still crosses, so the README saying it ended
  reaches the other end, but its scratch is let be. Once a quest has
  ended at an end and the other says it ended there too, or no longer
  names it, that end takes its own scratch away, as concluding did
  where the quest ended, then stops sharing it and isn't taken up
  again, its record left as it is, but for a quest shared again for
  a machine that missed its end, below. On a machine whose sessions
  run as another account than its node, a folder a session made for
  itself alone is one the node can neither enter nor make writable,
  and a temporary folder kept apart from the scratches is one it
  can't see. So once its own taking of the scratch has ended,
  whatever came of it, the node asks that account to take what is
  left, with `pi-carry shed`, by the quest's id and never a path.
  The node's own taking closes nothing to that account. A folder it
  makes writable so as to empty it gains its owner's bits and loses
  none, so a scratch whose own folder is the node's, as one where a
  link laid the first file is, stays open to the group by which that
  account works in it.
  Whether its machine is such a one, the process that sweeps
  judges for itself, by whether another account than its own
  keeps the machine's folder of scratches: the end of a link
  another machine dials is a process of its own, and asks as its
  node's process does, each finding `pi-carry` by name on its own
  PATH.
  Each asks of one quest at a time, and no link waits on the ask,
  and believes an answer only of its own scratch of the quest. A
  scratch only
  listed is asked of again at once; one that stays, or whose
  removal is unfinished, a minute on; and after five asks the log
  says that it stays and why, and it is asked of no more. One that
  stays while the machine holds a session of the quest, under
  which that account lets nothing go, is asked of afresh, five
  asks more at the most, once the link reads that session gone.
  The asks
  are kept in memory alone, that of the process that swept, so a
  node started afresh, or a link that ended, asks of no quest it
  stopped sharing before.
  A session that rests on a machine as its quest ends there is
  still carried off it, to a worker beside it on that machine's own
  word (A Link), and writes its handover after the end. So an ended
  quest's `handover`, and nothing else of its scratch, crosses on
  the link between the two machines of such a carry and on no
  other: from the end that gave the other the quest to write, as a
  carry's share step does, to the end that marked the handover as
  taken from it for a carry. And for six hours from that carry's
  mark neither machine of it stops the quest as ended, so its
  scratch there stays and its share stands, nor ends its share of
  the quest on the word of the machine that made it that it knows
  the quest (`known`, above), a live quest's among them. The worker
  landed on reads the time its mark of the other's own word says
  (`siblings/<machine>/<quest>/on-its-word`), and the worker left
  when its gift of the quest to write was written, where the
  machine that made it said nothing of the machine given. Six hours
  are past the longest a carry runs; from then the first look stops
  an ended quest as above, and that machine's next `known` ends the
  share, except of a quest that hasn't ended on the worker landed on:
  its share there stands through `known` for as long as that worker
  holds the quest on the other's own word, since the session carried
  there writes on.
  A mark that stood already as a later carry came is as old
  as it was, so that carry is held for what is left of the six
  hours and no longer.
  Where the README that ended
  it is
  one a worker given the quest to write wrote, taken as its writing
  is or merged with the one here, over a README here that didn't say
  the quest ended, the end stops
  sharing it the same but takes none of its scratch away, and the log
  says whose writing ended it and, where there is scratch, where it
  is kept: a worker may end a quest it was given to write, never have
  that machine's files of it swept at its word. Whose writing ended
  it is kept in the quest's ledger before that README is written, so
  an end started again between the two keeps the scratch still. A
  README that is no text as far as a look reads it says nothing of
  the quest's end, and a worker's that is no text isn't taken,
  which the log says. Nor is a worker's README of more than
  262,144 bytes as it would land, each home mark written back,
  written here where those first bytes leave its front matter
  open: a quarter of what a look reads, so that what this
  machine's sessions add to it after has a place. Nor is one whose
  first line, as it would land, runs past the 1,048,576 bytes a
  look reads, of which a look would read nothing. Either is put
  beside this machine's, the quest's sessions told why, and of an
  open front matter to leave it out, beside what they are told of
  a mark it takes off; a merge of the two that would land so isn't
  made,
  and they settle as two that can't be merged do, the worker's
  beside this machine's. Where this machine holds no README of
  the quest it isn't taken, the quest's other files crossing as
  ever, and the worker, which holds the only copy, is waited on
  for it as for a file at a path too long to write, its handover
  saying why, until the quest is no longer its to write or
  shared here, or it says its README again and that is not
  passed over as the one refused. The README refused, said
  again while this machine holds no README of the quest and
  its ledger of the quest keeps no state of one, as it would
  of one held here since or one another machine said it holds
  deleted, is passed over: it is not asked for, on that link
  or one made again, and the worker is waited on still. This
  machine keeps
  the README it last refused of each worker's quest while its
  node runs, 1,024 in all at most and the oldest let go first,
  and a link says in its log that it passed one over, once for
  a quest and each reason; a node started again keeps none and
  asks once. A README it says that is not passed over is
  judged again.
  So a seat can hold its own worker machine from being let go by one
  such README, as by a file at such a path, and the seat that wrote
  it ends that by closing its front matter within its first
  262,144 bytes as it lands here, or by ending its first line
  sooner. The log says a refusal once a link a quest for each
  reason, and once more for the other of put beside and not
  taken. Whose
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
  looks before another's stops the share; that
  machine, hearing the quest ended from a machine of the person's,
  still takes its own scratch away.
  A link to a worker keeps none of the quests the worker names, so
  of a quest given to the worker it judges by the worker's own last
  `Shares`: while that names the quest and doesn't say it ended
  there, the look walks the quest and says the README that ended it;
  once it says the quest ended there too or names it no more, and no
  file of the quest asked of the worker waits for its answer, the
  link stops the share and takes the quest back from that worker.
  Before a worker has said what it shares on a link, no quest given
  to it has ended there. A stop takes back the gift of the worker
  whose link made it, and any gift that is no person's, as a carry's
  own session's is. Each other worker a person gave the quest keeps
  it for its end alone: its mark in `given` holds the one line
  `end`, or `end write` where it was given the quest to write, or a
  session on it was, ended as a line is, and gives no writing back,
  so a quest ended, opened and shared again is no worker's to write
  unasked. The log says which workers keep it so. Each such worker's
  own link frees the mark at a whole look, and nothing a person
  types is needed: where the quest is live here again, it takes the
  quest back before the look serves it; where the worker names the
  quest live no more, the end having reached it, it takes the quest
  back;
  where the worker is one beside this machine, for which no quest
  is shared again, it takes the quest back; and where the worker
  names it live, it shares the quest again, as ended, for that
  worker, as for a machine that missed its end, below, among the
  same eight a link shares so at once, and what a worker marked
  `end write` writes of the quest meanwhile is taken as a writer's
  is. The log says each: `QUEST is taken back from WORKER, a worker
  that kept it for its end alone: WHY`, and `QUEST has ended here,
  and WORKER, a worker that keeps it for its end alone, names it
  live, so it is shared again from here, as ended, until WORKER says
  it ended there too or names it no more: no other machine's word
  stops the share meanwhile, and N of the 8 this link shares so at
  once are shared so now`. A mark that can't be taken back is tried
  again at each whole look of the link, and the log says why once a
  link. An
  `unshare` that names the worker takes the mark as it takes any
  gift. Nothing is shared for a worker that isn't linked: its mark
  stands until it links, the quest is live here again or a person
  takes it back. Known wrongs: a quest that ends before its worker
  first names it on a link stops at once, the README unsent, so one
  given within the moment before stays live on the worker; what a
  worker has written of a quest and not yet said as it takes the
  end stays on that worker alone; a worker that names the quest
  live and never takes the README holds one of the eight for as
  long as its link stands; and the mark of a worker that never
  links again stands for good, read as a gift by whatever lists
  gifts.
  An end that names it live after
  that brings it back, as reopening it there does, unless its README's
  changes are this machine's alone: one only this machine wrote, as a
  laptop away while the quest ended holds, is no newer than the one
  that ended here, so the ended record stays. So it does for a README
  another machine once changed that holds no change this machine's
  lacked as it stopped sharing the quest: the version its README stood
  at then is kept in `<quest>.stopped` beside where its ledger was, and
  only a copy holding a change that version lacks, as one written since
  does, brings the quest back. An end that names the quest live with
  a README that lacks a change the version kept holds has missed the
  end, as a machine away while the quest ended has, since the share
  stopped at the first machine's word. This machine then shares the
  quest again, as ended, at its link's next look, its files started
  from what was kept as a quest reopened here starts them, so the
  README that ended it, the newer of the two, is taken there and
  never sent back. The quest's ledger names the machine it is shared
  for, as `ends_for`, and until that machine says the quest ended
  there too or names it no more, no other link's look stops the
  share: each passes the quest over and says nothing of it, so the
  word of a machine that ended it long since stops no share before
  the README has crossed. That machine, holding the README, takes
  its own scratch away and stops as above, and so then does this
  one. Where more than one machine missed the end, the ledger names
  the first to name the quest live. Another that names it live while
  that share stands is said the quest as any machine sharing it is,
  takes the README over it, and stops; one that names it live still
  once that share has stopped is owed the end in its turn, the quest
  shared again for it as it next says it holds the quest. The log
  says each quest as it is shared so: `QUEST has ended
  here, and MACHINE names it live with a README that lacks a change
  the one that ended it holds, so it is shared again from here, as
  ended, until MACHINE has taken that README: no other machine's
  word stops the share meanwhile`. A link shares eight quests so at
  once and the next as one of those is shared no longer, so a
  machine back after weeks that names hundreds has each record read
  and said in its turn; one that can't be shared is said, and tried
  again as that end next says it holds the quest. No quest a person
  stopped sharing here is shared again so, nor one of which no
  version was kept, nor any at a worker's word, and a machine let go
  for good is owed no end. Kept with that version are the machines
  that had
  said they held the README as it ended: a README of another hash from
  one of them, every change it counts that machine's own, is one it
  changed since, as a machine that stopped sharing the quest begins
  its ledger anew, while one counting another machine's changes is a
  copy it took, held to the version kept; and a quest shared again
  from a machine that kept its version, on its own or for a quest
  under it, starts its README from it, so a change made since is
  newer than the end wherever that was kept. Kept beside it, under
  `files` in `<quest>.stopped`, is the state of every other file of
  the record the ledger named, a deletion among them, each by the
  name and in the shape the ledger kept it, and left out where there
  is none; a file the ledger named none of keeps what an earlier stop
  kept. A quest shared whole again from that machine, by name or as
  it is taken up where it was reopened, starts each such file that
  is there still from that state, so one changed there since is
  newer than what any machine held of it: begun at nothing it stood
  no newer than another machine's copy of what it was, which was
  then written over it. A quest whose sharing stopped on a build
  that kept the README's version alone starts every other file at
  nothing, as before. A machine that kept
  nothing, and that this one never heard hold the end, brings a quest
  it reopens back only with a change this machine's version lacks,
  and a quest brought back from one that kept nothing starts from
  that machine's version, not the one kept here. What is kept
  outlasts a second stop of a quest shared no longer, and a stop or
  an end of a ledger that names no README, as one whose record waits
  names none. What can't be
  kept or read is said, and counts as nothing kept, an earlier stop's
  with it. A scratch where a
  process has its working folder or an open file is let be, with the
  quest still shared, and tried again a minute on; one that can't be
  removed, or read through to find its copies aside, is left and said,
  and one that is a link is only unlinked. Linux's `/proc` says what
  works where, and `lsof` does on a Mac; where neither answers, the
  scratch counts as in use.
  A scratch that holds the done file of a session carried from this
  machine, in the quest's handover folder for it, is let be the same
  way, with the quest shared meanwhile, and tried again a minute on,
  while that carry's settling has no answer kept for good: the trees
  the session left here are let go by that file alone. It is held no
  longer than a week from the carry's order, and also where the
  node's lines of carries or of settlings can't be read, until they
  read (Carrying a Quest, a carry whose quest has ended).
  An end from before this word takes such a scratch away as it did.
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
  a `Run` or a `Lend`, the `Unrun` or `Unlend` that stops one and the
  `Feed` of a run's input, a
  `Steer`, an `Update`, a `Take`, an `End`, a `Hypha` or a `Hands`,
  needs no file to be there: it goes ahead of the shares not yet gone
  and sends none with it, behind only an ask kept before it, and but
  for a `Run` the end that hears it takes it ahead of the shares it has
  still to take (see `Machine`). An `Update` and a `Take` are among
  these because the other end serves each from what its own store
  fetches, so nothing said before one on this link is needed for it. A
  `Run` naming a quest needs that quest's `Holds` heard, since the other
  end takes the quest only for a machine it has heard holds it. While
  this end's `Holds` of the quest, the first of them still to go where a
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
  none. One not yet answered at all gives its turn up sooner, as the
  first answer comes to a file of the same quest whose ask left after
  its own: an end answers a quest's asks in the order it hears them,
  and answers one it refuses with nothing, so that ask was passed
  over. The log says so of a quest once in fifteen minutes on a link,
  with how many were since. Not judged so are another quest's asks,
  which may be answered out of that order; a file a worker said again
  since it was asked; and a file asked again while an earlier ask of
  it may still be answered, as one passed over once is from then.
  A link on which 65,536 files were asked more often than they were
  answered judges none so from then, and says so once.
  One given up is still waited on, taken if it comes late, and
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
  pieces in flight rather than one. A later piece that finds turns
  free asks that many more, so a file begun behind others crosses
  faster once they land. A file of the quest's handover takes what
  other files' pieces leave of the seven a quest may ask ahead,
  whatever files hold its turns,
  and the README and then the handover's files are asked before the
  rest of the quest's, since a session carried there waits on them.
  The handover's files and the rest each go in an order of the
  link's own: by a hash of the other end's name, the quest's id and
  the file's key, least first, each file taking its place as the
  other end names it. One that waits again unnamed, as an ask
  that lapsed does, is asked behind those, by name. Several ends
  that name one quest to a machine that lacks it are so each asked
  for other files, and a body crosses about once: twice only where
  one link's turn comes to a file while another's ask for it is on
  its way. A file
  another link brought by its turn, held under the hash this link's
  other end named, takes no turn and is asked of no end; it is said
  held, in place of the ask, to the machine that made this one
  alone. The asks made together are said by name, the handover's
  and the rest each in the turns their kind took, so a quest with
  as many files waiting as are asked at once, or fewer, is asked
  for them by name. With four of its handover's files asked, a
  quest's turn goes to a file that is none of the handover's while
  one waits, so the files of its record wait on a turn and never
  on a handover's backlog, which keeps every carry made through
  it. Asking ahead takes a file's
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
  secret at 0600 lands at 0600. Its hash is checked before it is
  written, and it is made at its mode before anything is written to it.
  One asked for and not holding what its hash says isn't taken, and is
  asked once again from its start. A second off the same hash isn't
  taken nor asked again on this link, even from a `Holds` naming that
  hash, until the other end says another hash of it, and its quest's
  sessions are told, once a link until one is taken; of a worker's copy
  they are never told, since the worker picks its name, and it is only
  logged. It is still waited on, so a machine handing over isn't let
  go without it. One asked for and sent with no body under a hash, as
  an end sends of a file its ledger holds or last held and its disk
  doesn't, which a file of a scratch folder taken away whole stays,
  isn't taken, nor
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
  A file with no mode, as from an end older than `mode` or a merged
  journey, keeps its own. A change of mode alone waits for the file's
  next write. Laid in a folder that gives its group write and passes its
  group on to what is made in it, a file gives that group what its mode
  gives its owner: on a worker machine the node lays a file, and the
  sessions that write it are another account, of the folder's group. So
  a file home keeps to its owner alone is read and written by the
  sessions of a worker given the quest. A file an older build laid is
  given the same where it stands, as a link first says its quest: its
  mode alone changes, so no byte is written, the time of its last write
  stands and nothing crosses for it, and the log says on how many, and
  how many that lack it were left as they were and why: a file with a
  second name, or one this account could not open or change. A walk
  that ends before its last file says so, with what it gave. A folder
  that is a link, or lies under one, gives nothing, as nothing
  crosses through one; of a named folder of the scratch that is a
  link the log is told once while the program that walks it runs,
  by the folder's name and with the way to mend it. The walk lists
  the files the look lists straight after it, so it adds one listing
  and its stats to the look that first says a quest and nothing to
  any other; where two machines first say one quest at once, each
  one's link walks it, and the second finds none to give.
  Each file is written under a hidden name beside it, flushed to its
  disk and then renamed into place. Where its mode can't be set, or
  its write, flush or rename fails, the hidden file is removed, tried
  once; a node killed between leaves it. The folder is not flushed, so
  after a reset a name may read as it stood before. For a record's
  file the flush is made under the node's own lock on the quest, the
  file `.quest.lock` in the quest's folder, which says the node's
  process, the pid namespace it runs in where the system names one,
  and when it was taken. The node waits five seconds for one held
  there and then gives up. It takes one as left where what stands is
  no plain file, where its record's date is thirty seconds old or more
  than a second ahead, or where its record names this node's own
  namespace and its process is gone; one with no record that reads is
  judged by its file's date alone. It takes it by moving it aside, and
  frees only the file it made, so a lock taken over as left is its
  taker's to free. A lock that names the node's own process counts as
  held, so only its date frees it. A holder that is done frees the
  name by moving what stands there aside and looking at it before it
  goes, and puts back one that is not its own; one that finds its file
  gone from the name, or can't move it, empties it and dates it as
  left, so that put back it holds nobody. Before it settles what to
  write of a record's file another machine sent, the node takes this
  lock and looks at the file under it; one it would take away at
  another machine's word it looks at again under the lock, and leaves
  where it changed since. What a session wrote while it held the lock
  is so seen first and settled as any copy written apart is: merged
  where the file merges, else kept beside the other machine's copy,
  and never taken away at that machine's word. A record with no folder
  yet is looked at under no lock. KNOWN WRONG: the node and a session
  are held apart only where the session takes this lock. From the
  harness's commit f682842d on, a session takes it where another
  account can write the quest's folder, as on a worker machine, whose
  node runs under another account than its sessions. Elsewhere, as
  where the node and the sessions are one account, a session locks a
  quest by a file of its own, which this node does not take, and only
  waits for this one to be let go, so there the node waits on no
  session and its write can land between a session's read and its
  write. A session waits on the node's lock for five seconds and then
  gives up, so on a worker machine, whose sessions run among processes
  of their own, a lock a node left by dying holds a session's writes
  of that quest off for up to thirty seconds. A node from before this
  names no namespace, and a session on a worker machine, which can't
  see its process, moves its lock aside at once; and it flushes no
  file, so a machine reset seconds after files were laid there holds
  them under their names with no bytes, which its node, started again,
  says as the worker machine's own change.
- `{"Renamed": {"quest", "was"}}`: a hypha this end shares went by
  the id `was` and goes by `quest`. It is said once a link,
  ahead of the first `Shares` that names `quest`, only to an end
  whose hello says `renames` (A Link), and only by an end the other
  takes at its word: the end that made the other's machine, or
  either of two machines no machine made, neither a worker. An end
  that hears one holds the two ids to their shapes before either
  names a path: `was` an id under `QEST`, and `quest` that id with
  `HYPH` where `QEST` stood, its day and tag kept. One shaped
  otherwise, and one from an end not taken at its word, as a
  worker's or one from a worker beside this one, renames nothing
  and is logged once a link.

A shared hypha is renamed by `mycelium rename QEST-…`, asked on a
machine no machine made. A folder a hand renames on one machine
reads at the other end of a link as every file of the record
deleted, so the share makes the moves itself. The command refuses,
moving nothing, in one line that opens on the machine's name: a word
that is no id under `QEST`; a machine another machine made; a hypha
of which this machine keeps no record, scratch or ledger; one of
which it keeps something under the id it would be given, since two
hyphae are never merged; one that has ended here, which the harness
renames on each machine apart; one whose record here waits for
another machine's copy; a node that doesn't answer which machines
and sessions there are; a machine that shares the hypha, by its
ledger here or by a gift, and that a link reaches, whose node says
no `takes_hyph`; such a machine no hello of which, read on a link
here, says `renames`, since its end would be said neither id; a
session that lives on the hypha on any machine, busy or idle, whose
folders the rename would take from under it; and a hypha this
account's configuration names by the older id and not the newer.
The configuration says which it names in
`mycelium/hyphae-named-<realm>` under the account's configuration
folder, a line an id: the id whole, a tab, and where it is named.
A machine with no such file names none.

What a hello says of `renames` is kept for the command, which is a
process of its own: `renames-read/<machine>` in mycelium's own
folder, an empty file. Each hello read on a link that shares lays it
where the hello says `renames` and takes it away where it doesn't,
at either end; one that says what the mark does writes nothing. A
node takes the mark away too as it lets go of a machine it made that
is released for good. So the refusal judges the link a rename would
be said on, whose build may be older than its node's. A sharer no
link reaches is not judged by it, nor one reached only through
another machine that made it.

The moves are made holding the ledgers of both ids and this
machine's gifts. A mark is laid first, `renamed/<quest>.moving` in
mycelium's own folder, and while it stands no link looks at either
id or says it. Where the rename was asked, each file of the record
that the share carries is read for `was`, whole, with no letter or
digit hard against it, and written with `quest` in its place, under
the hypha's lock. A file past 4 MiB, one that is no UTF-8 text and
one reached through a link are left. After that the ledger is set
by as `shared/<quest>.moving`, which no look reads, and taken away
from under `was` with what this process held back of it. The record's
folder and the scratch's are each renamed, by one rename, with
nothing inside opened. The marks `given`, `begun`, `siblings`,
`asking` and `told-changed` hold for each machine under `was` are
renamed, and the marks of a person's stop beside the ledger. The
ledger is laid under `quest`, and the mark becomes `renamed/<quest>`,
which stands for good. Nothing that stands under `quest` is ever
written over: the move that would fails, and the mark of the moves
under way stands. The lock file of the older id's ledger and what
`before-share/` keeps under the older id stay as they are.

The command prints a JSON line, `{"quest", "was", "mentions",
"files", "said"}`: how many times the record's files said the older
id, in how many files, and a sentence for whoever asked. Asked again
of a hypha so renamed it answers so, with no mentions; asked
again of one whose moves were cut short it finishes them, judged by
nothing more.

Each link reads the marks once a whole look, and a mark's move makes
every link's next look whole. A link whose other end says `renames`
and takes this end at its word says `Renamed` ahead of the hypha
under `quest`; the files rewritten cross as any change this machine
made. An end that hears it and keeps nothing under `was` does
nothing. One that keeps something under both ids moves neither, and
shares neither on that link until one is gone, which the log says.
Otherwise it marks the moves as under way and makes them as above,
rewriting no file, so no two machines write one file apart; where a
process works inside the record or the scratch there, as a session
does, it shares the hypha on no link and makes the moves at the
first whole look that finds none. Moves cut short are finished by
the next whole look of any link, but for those of a rename asked
there that owes its files' rewriting, which asking again
finishes.

The older id finds the hypha too. A README that names it as
`parent` names the record kept under the newer id, where none is
kept under the older; a node asked for a hypha by the older id
answers with the one it holds by the newer; and nothing is taken up
under the older id beside the newer, by a worker's naming it or by
another end's sharing it.

An end whose hello says no `renames` can't read the word, so it is
said neither id of a hypha renamed here: its copy stays under the
older id and takes no change until its node is updated, which the
log says once a link. An end that reads the word and is
said none, as a machine served as a worker that this end didn't
make is, the machine that keeps copies among them, is said the
hypha under `quest` alone: it keeps its copy under the older id,
which takes no change, and takes up nothing under the newer beside
it. Two workers beside each other say none: each takes it from the
machine that made it.

A node started with `--pace-shares FILE` sends the bytes of the files
it shares, a `Piece` or a `File` with a body, only as one allowance
over all the links it keeps earns them. A link another machine
dialled in is served by a process of its own, which is given no pace
and sends unpaced. On a paced link a file asked for with no `at`
still goes whole, and the bytes said before a `Start` or a `Carry`
still go with it at once (see `Want`). The bytes of a file of a
hypha's handover that go to a worker take the allowance first: a
worker is sent a carry's files only where the carry goes to it,
and a session started there waits on them. A file's bytes on any
other link the node keeps wait while such bytes are due to go or
went within the last two seconds. One byte of theirs goes for
every fifteen of the handover's, so none waits for good. FILE is
JSON,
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
then goes at. A link whose next share was already told how long to
wait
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
node refuses, or finds gone, stops that node's next start.

A file changed on one end is taken by the other. One changed on both is
settled by the machine whose name sorts first, so the two never chase
each other: the journey and the log keep both ends' entries, and any
other file keeps the far end's beside it as `<file>.from-<machine>`,
written and told once for each copy that comes. Two copies written
apart that hold the same bytes are one file: between two nodes
each holds it from then at the version that has seen both, said
back, so what either changes next is a change to it. Where one
copy only
begins the other, both holding something, the shorter is behind the
longer and not apart from it, as a worker machine's copy of a day's
journal is that home has added to since: the longer stands on both ends,
nothing is put beside and no session is told, and where it is the
settling node's own that stands, its log says so once. Where it is the
other end's, that end holds it from then at the version the settling
node took it at, said back, so a wait for the quest to reach it reads
the file held, and what it changes next is a change to that one copy. A
copy cut short on one end reads as one not yet added to, so it comes
back whole.

A machine alone counts its own changes of a file. So a node that hears
another node, neither having made the other, name its own count of a
file above the one it holds has lost count of it: its ledger went back,
or began anew over files its disk holds. The other's copy reads as
the newer and is taken whole, over whatever this machine wrote since.
But the journey, the log and a day's journal, each part of it alike,
whose entries are only
ever added, are joined instead, by the node that lost count, whichever
settles files written apart: each entry of either copy is kept once,
newest first, a log's lines by their times and as many as the harness
keeps. The joined file is held at a version newer than both, so the
other node takes it, and the node's log says so each time. Where the
two can't be joined with nothing lost (text above the first entry that
only one holds, a copy that ends short of a line's end, or one that is
no text), and where the other's holds every entry of this machine's,
the other's is taken whole as any other file is. A README is
not joined so, since a join could bring back a status or an item the
later text took out: the other's is taken whole, which is known wrong
where this machine's is the later.

A copy beside from an
earlier clash may be the only one of what it holds, so a later copy is
written over it only where it begins with it, and so holds all it held;
any other goes beside under a name of its own,
`<file>.from-<machine>.2`, then `.3`, up to 16 names, none of which
crosses back, and one past those is written over the last of them, said
in the node's log. A copy that one already beside holds, being the same
or beginning with it, is neither written nor told. The
settling node tells the quest's sessions of a copy put beside: a
`finding` from `mycelium@<machine>` to the quest's whole group, such as
`#quest/wcjqsg/4uhc5q`, named from the README's parents outermost first.
A deletion gives way to a write. A scratch file is taken as deleted only
while its named folder is there: a folder gone whole, as concluding a
quest takes a machine's whole scratch, is no word on another machine's
copy. The machine it went from holds its files no longer once it
finds the folder not on its disk, at a look or as a file of it is
asked for, said or sent: it says none of them, held or deleted, so
the folder there again finds none of them gone. It keeps the state
each was last held at. An ask for one is answered under that hash
with no body, as before. One there again is taken up from that
state, so the same file is no change and one written anew is newer
than the copies other machines kept. Each comes back from a machine
that may write it here and that holds it as it was held here, or
newer, as that machine next says so, as it does when a link to it
is next made. A worker this machine gave the quest never may, of a
scratch file; a worker beside this one may, of its own folder of a
handover. A copy of
the very content last held here is taken whatever its version, and
whatever is entered of the file has seen what was last held. A
copy older than that, or a deletion made apart from it, is not
taken, and the log says so once a quest a link. A copy written
apart from it is asked for and put beside where the file would be,
by the end that holds the file no longer, whichever end settles
copies written apart: no entry is made of the file, and the copy
isn't asked again while one beside holds it. The quest's sessions
are told where it is, that this machine holds no copy of its own,
and that if it is copied into place as the other machine holds
it, it becomes the file on both, over what this machine last held
wherever another still keeps that, where one written otherwise
settles with the other machine's as any two written apart do. The
two don't settle
while the file is held here no longer: each later write of that
copy is asked for and put beside in its turn, as copies beside
are, and the quest's sessions are told of each. Once this machine
holds the file again, written here or taken from another machine,
what the other end, a node, last said it holds of it is heard
again as if said then, so the two are settled on that link
whichever end settles copies written apart. A worker beside
this one's copy written apart is taken as the file. A file
deleted while the folder was there stays deleted,
and a folder that can't be told to be there or not keeps its files
as held. Record text crosses with the home folder
marked, so a path under `/home/jitsusama` reads `/Users/jsama` on a
Mac. A text that names a place under its taker's own home folder as
another machine wrote it lands there beside the places that crossed
marked, and the two read alike. Where no more than 256 places of such
a file landed by name, and marking its bytes again save at those
places gives back what crossed, the taker keeps in the quest's ledger
which places they are, with the hash of the file's bytes as they
landed, and for as long as those bytes stand it reads the file as it
crossed, to hash it, to send it on and to merge it, saying so in its
log once while the file stays such. A text of more such places, one
that would not read back so, and one whose ledger was not kept after
it landed are marked again whole: each reads as a change made there
with nothing written, and crosses on as a text nobody wrote. Once such
a file's bytes are changed there, every place under that home folder
crosses marked, those written by name among them, and is written under
the home folder of whichever machine takes it. A copy that landed
before its taker kept any of this is held there as changed, under the
hash of its bytes marked whole, at a version one change of its own
past the text it took. Such copies only grow fewer, so an end weighs a
file of the record once for as long as its ledger holds the file, and
never one the ledger keeps what it landed as: as it hears, in a
`Holds` from an end that is neither a worker nor a worker beside it,
the file held under another hash than its own, while it holds the file
at exactly one change of its own past what the other end says of it; a
file further ahead holds a change truly made there and is left as it
is. A journey is held against the journey its end last took whole or
joined, which its ledger keeps: where the hash held is not that text's
and the bytes are that text as it landed, they are that text, unless
the other end holds another text at the very version it would be held
at. Any other file, and a journey that is not that text, is weighed
against the hash heard, though not at the word of an end behind what
landed here, which leaves it to be weighed at another's: each way of
reading some of the places in its bytes under the home folder as
written by name is hashed, for a file of 8 such places at most and 64
MiB hashed over all the ways of one file at most, and where one way
hashes to what the other end holds and would land as the bytes that
stand, they are that end's text. A file proved a text so is held as
its landing would have left it, with no byte of it written: under that
text's hash, with which places landed by name kept, at its end's
version with that end's own count as the other end says it, joined
with the other end's where the text is its own; a newer text is then
taken as any is. The count the end said before is kept, and its next
change of the file counts from above it, so it says no version of two
texts. A file that proved none, and one past either bound, is left
held as it is, which the log says once of a file that names such a
place or is longer than 64 MiB. An old copy whose one weighing meets a
text written again since, a journey apart, is so left for good. The
weighing runs as the `Holds` is taken in, under the quest's ledger
hold, which is not let go between files: over the ways of all its
files 64 MiB is hashed at most for one `Holds`, and a file past what
is left of that, like one that can't be read, is weighed as it is next
heard of; holding a journey against the kept one reads a file of 64
MiB at most once, outside that count. A worker's word heals nothing,
since which text an end's bytes are read as is how they cross to every
other machine. Each write takes the quest's lock as the harness does
and lands by rename, so a session never reads half a file.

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
no entry of it stop. Until then the deletion is kept: a machine that
held the file and was away is still told of it when it links again. A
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
said below, and the README of each quest above it that the machine
is served, which for a worker are those last kept for its gift of
the quest to write or as a seat, as far as the first that doesn't
say now that it is this machine's realm's, and no other, named by
its quest as `QEST-.../record/README.md`, at the version its link's next
look will say, from a copy of the ledger it never keeps, and holds once
the machine holds each at that version or newer. A worker given a
session on the quest is held to a README above only for a copy of
it: one that the ledger of the quest above names the worker as
holding, by the copy of this machine's that the worker last said
it held, kept once it names another, is neither waited for nor
counted where the worker's copy is not this machine's, and is
named in `above_behind`. A quest above is written by its own session and
crosses by its own share, and a session reads whichever copy its
machine holds. A README above that the worker never said it held
is lacked as any file, and so is each README above for a worker
given the quest to write. KNOWN WRONG: a copy the worker removed
after saying it held one is counted as held, and a session that
arrives there reads the copy its carry brought. A git clone and a
deletion aren't waited on. It looks as a ledger it reads moves on
this machine, the quest's own or that of a quest above it, and a
quarter of a second after its last look where none does or its
watch of them can't be made, as long as `--within` says, and prints
one JSON line, as the harness's spawn reads it. Told no
`--within`, it is given 120 seconds, and 120 more
past each look that finds fewer files lacked than any look before
it: it goes on while files land, and ends `behind` 120 seconds
after the last look that found fewer. It is judged by the fewest
lacked of the files it counted as it began, so a file written here
meanwhile, held there or not, buys it nothing. One told a time
keeps it whole whatever lands, 120 typed as any other. The seconds
count from before the quest is
offered, since offering waits for whoever on this machine holds the
quest's ledger, as the node's link does while it reads a handover's
bundles. The wait is given what the offer left of them, and is judged by
that, so one told past 120 seconds and left 120 or fewer is waited as
one told so; where the offer left none it looks once and says what
stands then. A share still held
up 10 seconds past its bound, which for one told no time is where
the files that landed moved it, says `refused`, and whether it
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
  and names up to 20 of those it doesn't hold as `withheld`, the
  largest first, with how many there are as `withheld_in_all` and
  the least size that kept one, in bytes, as `larger_than`: 16 MiB
  for a file no carry going to it names, 262144 for one straight
  under a folder of the handover that no done file names. A wait for
  a worker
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
  still nothing of its scratch, and so is a worker given a seat. A
  wait that counts an attachment larger than 256 KiB says how many
  it counts as `large_attachments` and their bytes together as
  `large_attachment_bytes`, whoever the machine is, so a wait they
  hold long shows by itself. KNOWN WRONG: the start of a session
  waits on every attachment of its quest, whatever they weigh.
  A file of the quest that a
  worker cut to nothing from the very copy this machine holds is
  counted as held and named in `cut_there`, up to 20 of them with
  how many there are as `cut_there_in_all`: the worker's own writer
  emptied it, and what it writes there next is taken. One it cut
  from a copy this machine has changed since is lacked as any file
  behind is. A README above that a worker given a session holds
  another copy of is left out of `files` and named in
  `above_behind`, by its key, and a share held so says on stderr
  which, for the log of whatever asked it;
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
  it shares the quest but still lacks a file at the bound, which for
  a wait told no time is 120 seconds after the last look that found
  fewer files lacked than any before it. Three are
  said of this machine rather than the other: `no-node` when this
  machine's own node hasn't answered a look for 30 seconds, or is
  silent at a shorter bound with no link ever shown, so whether a
  link reaches the machine isn't known; `ended` when the quest ended
  and this machine shares it no longer; and `stopped` when its
  sharing was stopped without the quest ending. The last two are said
  at the look that finds it shared no longer, since nothing more of
  it crosses. Under a
  `--within` longer than 120 seconds, `not-shared` is said only at the
  bound, with no 30 seconds: a busy node, as a worker machine's beside
  many others, may take minutes to say, and whoever told the wait said
  how long one may take. One of 120 seconds or less, told or not, keeps
  the 30, and `no-link` is said as ever under any. An end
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
before it, a carry asked of another machine, or one a machine this
node made told it of (Carrying a Quest); and `taken-back`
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

Either line says as `lifted_taking_back` when the quest was last
taken back from the machine, as that taking back kept it, where this
share is the gift by hand that lifts it for the machine's own seats
(A Link, above), and says no `lifted_taking_back` otherwise:
of a machine the quest was never taken back from, of a share after
the one that lifted it, and where the time can't be read, which
lifts nothing. It is said of a share refused or held up after its
gift as of one that went through. Whoever runs a share for another,
as a harness's spawn does for a cell, reads the answer where it may
drop stderr, so the person can be shown that a taking back of theirs
was lifted, from which machine, of which quest, and when it was made.
