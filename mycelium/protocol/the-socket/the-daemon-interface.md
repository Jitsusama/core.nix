### The Daemon Interface

A client that opens with `{"id": 1, "ask": "hello"}` speaks version 1
of the daemon interface instead, which every daemon on a machine speaks
alike; any other first line keeps the requests above. Each ask is a JSON
line with the client's `id`, and every answer to it carries that `id`,
so several asks share one connection. A direct answer also carries
`took`, in milliseconds.

| Ask | Answer |
| --- | --- |
| `hello` | `version`, `domain` (`node`), `state` and `kinds`, each with its `live` fields, and those it offers `deep` |
| `get` with `keys` | `records`, those held, in the order asked |
| `list` with `kind`, and `limit` and `fields` | `records`, every one of the kind |
| `watch` with `kind`, and `keys`, `when`, `deep`, `limit` and `fields` | `records` whole, then `changed` and `gone` |
| `unwatch` | nothing; the watch with that `id` ends |
| `shows` with `keys` | `shows`, how many sessions it took of them |
| `health` | `state`, and each linked machine and served file, and the lend, as a source; a machine's state is `answering`, `refused` with `why`, or `stopped` with `why`, its provider's words, for one stopped on purpose, which is never read as broken |
| `steer` with `address` and `steer`, and `surface` where its asker says one | `steered` with the `machine` whose session's inbox has it, or that judged it where a wake or a park written nowhere leaves no line there, and the `surface` the node laid where it laid one |
| `update` with `machine` | `updated`, the ending its updater said, as `Updated` gives it; at a worker socket, what was asked of its machine's follower |
| `carry` with `quest` and `to`, and `why` where a program asks, and `stands` where its order stands | `carried`, where its sessions went, as `mycelium carry` says it; said with `why`, what the worker machine's node answered once its seat was told, with `standsUntil` where the order stands |
| `carry-withdrawn` with `quest` and `to` | `carried`, with `step` `withdrawn` and `sessions`, each session told that the order a program's carry left is taken back |
| `recall` with `sessions`, and `most` and `within` | `recalled`, what a machine's reader found in each session read, `unread`, each session not read, and `unread_why`, why each wasn't |

A record carries `key` (`session:<id>`, `machine:<name>`,
`message:<id>`, `team:<address>`, `network:<name>`, `cell:<name>`,
`unanswered:<id>`, `said:<id>`, `event:<session>:<at>`,
`receptor:<source>`, `builder:<name>`, `forage:<address>`,
`murmur:<cell>:<at>`, `tie:<cell>~<cell>`, `tie:<cell>`,
`ended:<session>`, `hub:<subject>`, `woven:<name>`,
`wanted:<unit>`, `leaves:<id>`, `talked:<start>` or
`hypha:<id>`), `kind`,
`heard` (milliseconds since the epoch)
and the fields `Sessions`, `Machines` and `Messages` give it. A field
its source named `key`, `kind` or `heard`, such as a
job's own `kind`, is kept under `source` rather than lost beneath the
interface's, beside the record's own `source` where it has one. A
session also says
whether it runs `here`, and how it stands, as `standing`: `running`
while its process runs, here or on a machine heard of this boot;
`parked` here, ended for its holder to start again, its park marked this
boot (where the machine names its boot, a presence naming none counts as
this boot's; where it names none, as a Mac doesn't, its session changed
since the boot began, its record gives no time that can be read, or
the machine can't say when it began) and still its holder's to wake
(a marker naming the wake file of a hold, kept in the node's own
folder of holds or one beside it, that no holder found running reads,
as once its holder was killed, marks no park, so its session stands
as one that ended here, and the node's log names the hold once; a
machine beside goes on reading that session `parked`, by its
presence's word, while this boot lasts), or its presence kept by this
node for a hold of its own that is parked now, whatever is marked: a
session that runs as an account of its own marks its park where the
node's account doesn't read, and what the node kept is its own word
of the same park; `parked` on another machine too, where its presence,
heard since this boot began, says it parked: a link tells a park only
while its machine's boot holds it and takes the presence back once it
doesn't, so no marker of it is asked for here, and whether its holder
is still there to wake it only that machine says, as a wake is asked
of it, and one whose machine has gone out of reach is `parked` by the
last it said, though a link tells a park naming no `wake` as ended
once the hold it parked in has ended and its session has written
nothing since, so a link that stands tells such a park as `parked`
to no end; `closed` here, ended this boot unparked; and no
`standing` for one passed over.
A session this node holds only as a relayed stub (`Presence`, see
The Store) is listed too once its stub says `wants` or `looks`,
and never before. It is listed as a session of the machine its
`relayedFrom` names, never `here`, under the first name it lists
that is an address or, where none is, its id. Its row says its
`title`; its `state`, which is `unreachable` once the stub is
marked out of reach, `ended` where it lives no more or says it
parked, `busy` where it says so and `idle` otherwise; its
`standing`, as a session heard of this boot says it, whenever that
time was; its `wants`, read as any presence's are, where its
`ask` offers a choice to pick, and unsaid where it offers none,
since no answer in the person's own words is passed on from
here; the stub
whole as its `presence`, where its `looks` are read; and
`picks_cross`, which no other session's record says: `true` where
a pick made on this machine can cross to the row's session, and
`false` where it can't. The node that passes a pick on takes it
only by a surface this node proved made it (The Person's Marks,
`SteerPassed`), so the word is `true` only where this node can
prove a surface at all: the machine declares a program as proving
its surfaces (`proves_surfaces`) and its kernel tells what a
surface is proved by: the unit a process runs in on Linux, and on
a Mac that launchd itself started it. A reader offers a row's
choices only where the word is `true`, and where it is `false`
shows the row with the words that open its session. Where the
stub says `joins`, an object that says `held`, an id a holder
gives, and no other word, the row says that id as its `held`, and
as its `attach` the words that open the session from a terminal
here: `mycelium --realm REALM attach --on MACHINE ID --`, then the
words this node's link says run a command on the machine whose
node told the stub, asking it `mycelium --realm REALM attach --on
MACHINE ID`, as a link key pinned there reads it, where those
words run SSH, and with `--through-here` after it where they run a
provider's program ([A Held
Session](../a-held-session.md#a-held-session)). It says no `attach`
while no link of this node's reaches that machine, or where
MACHINE is shaped as no machine's name, and neither where `joins`
is anything else. It says no
other field a session says. Its `at` is its want's own `since`,
when the session began to ask, or, where its row says no want, the
newest `at` a look of it says, and never when the stub came, so an
ask keeps its time however often its stub is told again; one that
says neither as an instant is not listed. Nor is one that names
this machine, or one that lists no address under an id that reads
as a source's name. A row that was listed stays listed for as
long as its stub is told and lives, though the stub says no want
and no look any more: it says no `wants`, and its `at` is the one
its row last said. So a reader that keeps an ask it read of a row
tells two apart: a session that asks no more, whose row is listed
without the ask, and one its machine tells of no more, whose row
is listed nowhere. The node keeps which rows it listed in its
memory alone: one that restarts lists a stub again once it says a
want or a look. Only the `session` kind,
and the `cell` and `network` kinds made of what it lists, hold such
a row, and nothing that judges, holds, joins, carries or ends a
session reads one: a steer to its address is refused as one to no
session. A node from before this lists none.
A session's record says `stuck` where the node's look each minute
found it so, or where the session says so of itself, and no such
key where neither does: `why`, a word a reader draws by name;
`since`, in milliseconds since the epoch; `by`, whose word it is,
`node` or `session`; and `of`, what it is stuck on, in one line of
120 characters at most, where whoever says it knows more than the
word.
A node says three words. `gone` is a session of its own machine whose
process went while its presence said neither that it ended nor that
it parked, once the record of every end tells it as ended
(`ended:<session>`), which is ten minutes after: `since` is when
that record first saw it so, and `of` is `killed by signal N` or
`exited with code N` where the end says how its hold ended. None is
said of one whose hold was ended as asked, and none once it runs
again. `carry-stuck` is a session whose carry this node ordered and
judges stuck: `since` is the moment the carry counted so, `of` is
how it stands, as the carry's own record says it, and it stands
over `gone`. `not-presenting` waits on no minute's look: it is a
session of the node's own machine whose connection to the node
closed while the hold it ran in runs a program in which no session
presents, or one the node before this one left in such a hold that
has not come back to this one, said 45 seconds after the node that
says it first saw that program running so, where the program and
what it started have used no processor for the 30 seconds before;
one that works is said the first time it is read to have stood
still for 30 seconds, and at three minutes whatever it uses, as
still working. It is said
by a look the node times for that judgement, and taken back the
moment a process in that hold presents or the hold parks or ends. A
parked hold counts nothing, nor does one whose holder waits for its
turn. `since` is when the count began, `of` names the hold, how
long it had run so and, where the kernel says, that its program
had used no processor or was working still, and this word alone
says `weight`, what hangs
on the session as the node read it then, so a reader weighs it and
guesses nothing: `started`, how many sessions the node's book of
starts says it started; `orchestrates`, how many sessions name it
as their orchestrator; `quest`, its quest's priority, such
as `driving`, where the node's index of quests holds that quest;
and `first`, two addresses at the most, of the sessions
`orchestrates` counts and then of those `started` counts.
A session is counted where it lives, and where it is parked, as
its node says how it stands, with its hypha standing open: the
hypha it names has a status that is neither `concluded` nor
`retired`, by the node's index of hyphae where that holds the
hypha and says one, else by the `questInfo` its own presence last
said of that hypha. A parked session that names no hypha, or of
whose hypha neither says a status, is not counted, and none parked
is told of the judgement, which would wake it. Nothing says
whether an open hypha has anything undelivered, so one that rests
unsealed is counted too. A word that only parked sessions gave a
count is weighed again at each look the node makes: once no
session hangs on its session any more, living or parked, it is
said again with both counts 0 and no `first`, and stays so until
the session is judged anew. Any other word keeps the weight it
was said with.
The judgement says and ends nothing: the session's presence stands
as it did. Apart from it, the node asks the regrow of a session it
judged so (`"Regrow"`, in The Socket) of itself, once a judgement:
where the hold's program and every process below it used no more
than 5 clock ticks of processor over 30 seconds counted from the
judgement, by each `stat` the kernel keeps, so the program is
starting nothing. One that keeps using the processor is regrown by
no node, however long it runs and whichever bound judged it, nor
is one on a machine whose kernel says no such time. It names the
hold it judged, so one that holds the session no longer is ended
for nothing, and it is refused as any asker is: a session that
ended itself is begun again by no node. One refused is said in the
node's log and asked no more. What a look finds of the session
stands over it.
A session says six words of itself, in the `stuck` of its own
presence, in the same four keys with `by` as `session`:
`turn-failed`, a run of its ended on a model call that failed;
`calls-refused`, a guard refused its calls in a row; `call-held`, a
call of its is held for the person while they are away, and it
rests; `peer-silent`, a question it put to peers by name went
unanswered, and it rests; `job-late`, a job of its own is past the
limit it was given; and `step-silent`, a run of its is under way
with no sign of it. Its own machine's node reads that key at each
judgement of the sessions, on no minute's look, of a session of its
machine that lives, and says the word in the session's record, with
`by` as `session`, where it finds nothing of the session itself:
any of the node's three stands over it. The key is read in that
shape alone: `by` is `session`, `why` is one of the six, and
`since` is a whole number of milliseconds from the epoch to the
last instant a date holds. Of its `of`, where that is a string, the
first line that says anything is said, cut to 120 characters, and
no other key of it is said, `weight` among them. A presence that
says no such key, or one in any other shape, says nothing, as does
the last presence of a session that lives no more. A word said
again for the same `why` on the same `of` stands as the node held
it, `since` and all, until either moves or a presence the node
judges says none: a session at rest says its word again after each
run with a later `since`, and a record that moved for that alone
would be read again by every watcher for nothing. A node reads the
key of no session another machine runs: that machine's node does,
and its word is said here as any of its words is.
The key is in `told`, and `hello` names it among a
session's `live` fields. A record of a session another machine runs
says `stuck` as that machine's node said it, whole, words this node
doesn't know among them, where the store keeps that word beside the
session's presence; what this node itself finds of the session
stands over it. A link's `Presence` carries the key beside the
session it is of (A Link), so another machine's record of the
session says it once a link to that machine, or to a home node that
relays the session, has said that presence, and says none once one
says the presence without. No field of `Sessions`'s answer carries
it, and a node from before this word says none of any, as a link
says none where the end that would say it is from before it. A
word of more than 1024 bytes from another machine is not kept: the
session's presence stands without it, and the log says so once while
it stays so.
Its `told` is a digest of what a shut launcher reads of the record, so
a change whose records carry no new `told` tells a shut one nothing it
reads. Of its `presence` the digest holds these fields and no other:
`addresses`, `busy`, `cwd`, `fence`, `groups`, `hosted`,
`orchestratedBy`, `orchestrates`, `owner`, `owns`, `parked`, `quest`,
`questInfo`, `repo`, `session`, `standsAtTop`, `terminal`, `title`,
`wants` and `worksOn`, and `state` where it says `parked`; so a field
a harness comes to say in its presence moves no `told` until it is
named here, and a reader that comes to act on one shut asks for it to
be. Of the record's own fields it holds all but `at`, `step`, `since`,
`events`, `doing`, `landings` and `mission`, with a `state` of `busy`
or `idle`
read as one; its `key`, `kind`, `heard` and `told` are laid on it after
and lie outside it. The `machine` kind holds every machine of the
realm, this one as its last minute's measure found it, each saying
whether it is `here`. This one says `first_look_over` too: `false`
until its node's first look of this boot at the sessions the boot
before it ended is over, however it ends, and the sessions were
judged again after it, so each session a line is kept of says its
`returning` (The Socket); then `true` for as long as the boot
lasts. A node started to begin none looks at nothing, and says
`true` once its rows say each return. A node started again in the
same boot says `true` once its own rows do, without waiting its own
first look out: the first to say it keeps the boot's id in a file
beside the lines of its holds, `first-look`, a name no hold's line,
tree or mark has, so every reader of that folder passes it over, as
each build before the word does; where that file can't be kept the
log says so, and a node started again says `true` after its own
first look. A reader that brings sessions back on this machine, as
a shell does, takes a session that says no `returning` for one its
node begins nowhere only once this is `true`: until then the node
may not have read its lines. A FIRST LOOK MAY LAST MINUTES: it
begins the sessions one after another, each waiting up to 8 seconds
for the one before to say it is here, so 28 sessions may take near
four minutes, and a session that says no `returning` waits that
out; one that says `returning` is acted on by what it says, at
once. A node from before the word says neither `true` nor `false`,
and a reader that finds none is on such a node: it does as it did
before the word, and waits on nothing for it. A watch of the
machines is told the change at once. It is this machine's word on
this record alone: no link carries it, and no other machine's
record says it. Every other machine's record, as this kind is served,
says `link`, this node's own word of its link with that machine:
`dropped_last_day`, how many links with it dropped in the last day, and
`refused`, where this node keeps a refusal under that machine's name and
has admitted no link under it since, holding `at`, when the last such
refusal was kept, an instant in UTC to the second by this machine's
clock, as `2026-12-15T14:38:08Z`. A refusal is kept under a machine's
name where this node weighed a hello that said the name and would not
admit it, and under the name it held the way to where the end it reached
there said another name or none: the record tells the two apart by
nothing. Not every hello turned away is kept: one that says a machine's
name over a way new to that name, while another way keeps it, is refused
with nothing kept under the name, and the node's log alone says it. So a
record with no `refused` does not say that no hello under its name was
turned away. As a rule a link a newer one took the place of is no drop,
nor is one that ended with its machine handed over, nor one this node
let rest: a machine whose links ended so may say `dropped_last_day` 0.
So does a machine this node keeps no drop of, and one it keeps no
refusal of says no `refused`; a file this node can't read as it serves
the kind says what none kept says. Why a link was refused is not on the
record: those words are in part the refused end's own, and
`mycelium health` says them of a machine out of reach. Any end can say a
name, so a `refused` may stand on the record of a machine whose own link
stands: a reader weighs it beside the record's `state`. A link let in on
its hello's word alone goes by the name it said, so under a machine's
name it ends a `refused` there, and each of its drops is counted there:
neither is proof of that machine's own link. Each refusal kept is kept
over the last, so `at` says how lately one was kept and not since when.
A `refused` with no `at` is one whose time no instant says. It is said
on a record, and a hello refused makes none: a machine whose every hello
was refused is on a record only where something else made one. A refusal
a build from before the word kept is dated too, by the writing of the
file that keeps it, and a state folder copied without its files' times
dates each by the copy. Only a file a refusal is read from is dated, so
the record says `refused` only of a machine `mycelium health` has a why
to say of. It is each node's own count: two nodes may say different
numbers of one machine, each right of what it keeps; no link carries it,
and this machine's own record says none. A node from before the word
says none either, and a reader that finds no `link` on another machine's
record is on such a node: it knows nothing of that link by this record.
No change of `link` tells a watch by itself, not a refusal kept, a link
admitted, a drop marked, nor the count falling by the clock as a drop
passes a day old: a watch of the machines is sent it at their next
telling, which this node's own measure makes each minute where nothing
else does sooner. What serving it costs a node is a row of RETRIES.md.
The `message` kind holds each group's latest 100
messages, so a quiet group's last words stay beside a busy one's, and a
message is heard when it was sent and never changes. The record of
one past the newest 4,096 the node holds says what the node holds of
it and no `text`, so a list or a watch of the kind reads no file of
the mesh's folder (The Socket). The node holds
each message's `at` in UTC to the millisecond, as
`2026-11-16T17:00:00.000Z`, whatever offset or precision it came with,
so the order of the words is the order sent; an `at` that is no time
is held as when the node heard it. A `get` of `message:<id>` keys is
answered of the messages it names alone, each whole, whether or not
it is among its group's latest 100: one past the newest 4,096 is read
of its file in the mesh's folder, one file a message named, and is
left out once that folder has let its file go. The node makes no
record of any other message for a `get` and keeps none once it has
answered, and a message it holds nothing of is left out. The `team` kind
holds each orchestrator's team, keyed by its address in upper case,
as is `within`, so a client matches a session's `orchestrated_by`
without regard to case: the living sessions answering to it as
`members`, its `lead` working on its quest,
its `title` as a served `quest` names it (else its lead's), the name it
goes by in the swarm as `swarm` where that quest gives one, the team it
sits `within` by its lead's orchestrator, and `counts` of its members
as `needs-you` (wanting the person), `stuck` (parked by a hold
while its record says it runs), `paused` (the person, or a cell for
them, paused it, as its presence says by a `state` of `paused`, or by
`paused` true, which one that parked since says beside its `state` of
`parked`), `moving` and `quiet`, one that runs and wants the person
counted `needs-you` though it is paused. A session that parked while
paused stays a member, counted `paused`: on the node's own machine
while a hold is left to wake it, on any other by its presence's word.
Its `worst` is the worst of its own and of every team within it,
`paused` after `stuck` and before `moving`. Its `bridges` are
repositories another team's sessions work in too, its `liaisons` its
sessions hearing another team's `orchestration.<address>` group, and
`landed` the newest landing of its sessions that bears neither an
`approval` nor a `posted`, so a review one approved or a post one made
is never what its team landed, and null where no other stands. A
session answering to nobody and leading nothing is in no team.

The `network` kind holds each network of the realm, keyed by its name
as the mesh names its group, such as `repo.skiff` or `machines`, made
by the very model `mycelium networks` draws, of the node's teams,
sessions, machines, receptors and builders, with its fields: its
`shape` (`ties`, `orchestration`, `project`, `repository`, `tree`,
`files`, `group`, `machines` or `outside`), the `short` name a person
types, its `title`, which every network says, on one line of at most
120 characters, and `title_by`, which gave it: `given` (what says what
it is about), else `quests` (the title most of its cells' quests
bear), else `repository` (the plain name of the one most of its cells
work in), else `name` (its short name, a network of ties' without
`ties.`), only a `given` one finding it or drawn in a terminal;
its `lead`, the name of the one of its cells that stands for it, and
`lead_by`, which gave it: `named` (its team names that cell's session)
or `standing` (its session that has stood longest), both left out
where it holds no session, as the machines' and a source's hold none,
and each of the four among the fields that change while a network
lives; its `glyph` where its team says one, the network
it is `within`, its `cells` and the `machines` they run on, the
machines' own network's `builders` beside its machines, a network of
ties' `bridges`, and `counts` of its sessions as `needs-you`, `stuck`,
`paused`, `moving`, `quiet`, `dormant` and `unreachable`, each as its
cell stands, so `stuck` counts none. A network of ties is
each `woven` record two sessions or more of the realm's, dormant ones
among them, are in, named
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
else, or none given where two things are said as often or none
says. A key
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
it, though a direction mark or noncharacter, gone before, doesn't; and
at most three zero-width joiners (U+200D) from the start or from one
character, other than a skin tone or any regional indicator (U+1F1E6
to U+1F1FF, paired as a flag or not), given a cell by unicode-width
0.2.3's per-character width (most spacing marks are, though none
extending a grapheme, such as U+09BE; no nonspacing mark, conjoining
jamo vowel or final, or selector is) and following no zero-width joiner
kept, to the next, the rest dropped, a non-joiner (U+200C) never
counted, nor a zero-width joiner before a letter (any character Unicode
gives Alphabetic, as in Devanagari's half forms, by the Unicode tables
the node's Rust toolchain carries for `char::is_alphabetic`, which a
newer toolchain may widen), each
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
node runs. The `bidding` kind holds each bidding standing
([Biddings](biddings.md#biddings)), keyed by its change and its
person as one JSON list's text: the bidding's six fields and its
`showing` where it names one, heard at its `at`. A reader finds a
change's by its `change` and `person` fields and parses no key. The
`arrangement` kind holds each
arrangement kept, ended ones among them
([Arrangements](arrangements.md#arrangements)), keyed by its person
and its host, author and repository in small ASCII letters as one
JSON list's text: the arrangement's ten fields, and `from` where a
link brought it, heard at its `at`. A
reader finds an author's by its `host`, `author` and `person` fields
and parses no key. A tree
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
`title`, a session's `id`, `window`, `footer` (the status line its
presence says in parts for a viewer to draw, said whole and only
where it holds its shape: `drawn`, a boolean, whether the session
still draws the line itself, and `left` and `right`, each a list of
at most 12 parts of `text`, at most 80 characters a terminal draws as
plain text, `rank`, a whole number from 0 to 255, the greatest
giving way first where the line is too narrow, and, only where the
part wants the person, `tone`, how much it does: `warning`, a look
when the person can, or `alert`, a look now; it names no ink, which
is the viewer's to choose, and buys no place, a part giving way by
its rank alone; one with any other key or any other tone, or past a
bound, is not said at all, and its cell says the rest
as it would), `standing` (`needs-you`, `paused`, `moving`, `quiet`,
`dormant` or `unreachable`, and never `stuck`, which a team's
`counts` alone say: a session whose record's `state` is
`unreachable`, and whose presence says no `ended`, stands
`unreachable` whether it ran or had parked, since no wake reaches it
and nothing says how it stands there; beside it the cell says
`unreachable_since`, the mark its presence bears as RFC 3339, left
out where it bears none, or one that is no whole number or no time,
and `parked`, true and said only of such a session that had parked;
a list of cells drawn says `out of reach` on such a cell's line,
while the tables head no column for it and `--standing` names no
`unreachable`; a session in reach whose presence says it is paused,
by either word a team reads, stands `paused`, one that runs and
wants the person `needs-you` first, and one that parked while paused
`paused` and not `dormant`; one standing `paused` says as its `doing`
what it was at, where it says; however such a cell stands it says
`paused`, true and said of no other cell, so a reader offers a
resume by that key and not by `standing`; beside it the cell says
`paused_by`, the address in upper case of the cell that paused it,
left out where the person did and where its presence's `pausedBy` is
no address or the node was told none, as of a session a link told it
as a stub, and `parked`, true and said only of one that parked
since; a list of cells drawn says `paused` on the line of a cell
standing so, while the tables head no column for it, and
`--standing` takes `paused`; `unreachable_since`, `paused`,
`paused_by` and `parked` change while a cell lives, as `standing`
does), `doing`, `asks`, `asked` (the whole
text its want asks in, where the session says one: its lines and
paragraphs kept, nothing else that steers a terminal, cut past 4096
characters to end in a space and `[...]`), `asks_since` (when what
it asks began, the instant as its want says it: its `firstSince`,
when its ask first stood, where that is an instant and its `since`
is none or a later one, else its `since`; said of every want,
whatever its kind and wherever its session stands, one out of reach
too, and left out where neither is an instant; a cell's `since` is
its session's start whatever it asks, so a reader that says how long
a person has been asked reads this key, and of a node from before
this, which says no such key, falls back as it did), and what a steer
that answers what it asks names and gives, four keys said only of a
session in reach whose want is a question or an approval that says
when it began and offers a choice that says a value, but for an
approval whose one choice is `seen` and that takes no words, which
only shows something (each a want the launcher offers an answer to,
so no reader of a cell offers one it would not; a want's `held` and
`answer` marks are not read, the harness saying no choice beside
either): `want` (the want's id as its session knows it, its kind and
when it began in UTC to the millisecond, `<kind>@<since>`), `raised`
(the count of the want's raising, left out where its session names
none), `choices` (each `{"value", "label"}`, the one its ask
recommends first and the rest in its order, a choice that says no
value left out and a value standing for a label that is not said)
and `other` (`true` where an answer in the person's own words is
taken, else left out; the four come as its session asks and go as it
is answered, so they too change while a cell lives), `repo`,
the `subjects` its presence declares (the first 24 strings of at most
120 characters a terminal draws as plain text, a repeat (one whose
lower case matches an earlier one's) passed over like any other entry,
and no accent composed first, so one written as its own mark is a
subject apart, as is one that only looks like another in a different
script; the rest are dropped without a word,
though the session's presence keeps them all), `usage`, the networks it
`leads` (those its team names it to lead only, never one it leads by
`standing`), `machine`, `since`, `quest`, `started_by` (the cell its
session's record says a book of starts names, else the orchestrator it
names, each only as an address other than its own) with
`started_by_from` (`book` or `presence`; only `book` is a node's word,
as `presence` is the session's own claim; of a start relayed to this
machine, `book` names the cell the book's line keeps as asking it,
which is the word of the node that relayed it and which nothing
weighs (The Socket); for a session elsewhere, `book` is its own
machine's node's word as this machine's store keeps it, which its
link writes there, so whatever can write that store can say it, as
it can any presence, and of a worker's session it is the word of
whoever runs on that worker, kept only of an address no other
machine's rows show (The Link); a hold two living sessions claim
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
start names a maker and no starter, but for one that brings a
carried session in or back, which names the one that session left
with, and a starter another machine's
book told stays where this book's maker has gone; so the three are
among the fields that change while a cell lives), `asked_by` (who its
session's record says the node that counted its start found asking
it, in `made_by`'s shape and held to an address other than its own and
said uppercase as that is; a node's reading where `made_by` is the
asker's word, said beside it and never in its place, to be drawn and
never weighed; it comes and goes with its book's line as `made_by`
does, so it too changes while a cell lives), `joined` and
`unjoined_since` (what its session's record says its holder counts of
the terminals joined to it, and since when none is: a `joined` of 0
is a session whose holder counts no terminal joined to it, and one
left out is not known; both move as windows join and leave, so they
too change while a cell lives),
`plan`, `mission` (why its session exists and what ends it, as its
session's record says it, whole and in the one shape a node keeps
(The Socket): `purpose`, `end`, `by`, `at` and `changes`; left out
where the record says none or says one in any other shape; it is
passed for a reader to draw, and no table of `mycelium networks`
shows it; a session may say another, so it too changes while a cell
lives), `cwd`, the
`trees` it holds, the folders it `shares`, a machine's or a
receptor's `state`, a machine's `busy`, the sessions it `runs`, which
leave out those out of reach, and how many of its sessions are
`unreachable`, a key left out of a machine with none out of reach, a
receptor's `counts` and how many units are `wanted` of it, the
`networks` it joined, a session's `doubles` (only where there are
any, the other living sessions working on its quest, by id, the least
first, as [Doubles](forages.md#doubles) says; they move as presences do, so
they too change while a cell lives), and a session's `woven`: the
name of the network
of ties this node's weaving names it among, as that `woven` record is
keyed, said whether or not a `ties.<name>` network formed of it here,
and left out for a session tied closely to nobody. It moves as the
talk does, so `woven` is among the fields that change while a cell
lives, and a reader keys nothing lasting on it. A session's `quest` is
the quest it works on, a field like any other; a cell is known by its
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

A list read on a machine linked as a worker is thinner than the one
its maker reads, and nothing on it says so. Such a machine is told
most sessions of another machine as a stub (A Link), which holds no
`mission` where a node from before this cut it, where its quest is
kept home or where it was passed on of a third machine's session; it
is told no `usage` of a session of the machine that
made it, stub or whole; and no link carries `made_by` or `asked_by`,
which each node says of its own book of starts alone. So there a cell
that says none of the four may have one all the same, and a reader
rests nothing on its being left out.

The `tie` kind holds who talked with whom in the last day, made from the
messages the node holds: never what a message said, nor its id, only
who sent it, when, its `intent` and its groups. A message ties its
sender to each peer it names (`peer.<address>`) and to the sender of
the message it answers (`re`), where that is held, each once, and no
one to themself; one only to named groups, answering nothing, ties no
one. A cell is named by its session's own address wherever it goes by
another, and otherwise as said, uppercase. A name a presence lists
that is no address, letters and digits alone, names no cell, so no
session's talk is told as a receptor's or a receptor's as its own.
Among this machine's sessions an own address names itself whatever
another lists, and a name several list is a holder's before any other
session's, and otherwise the first's to list it as they are read, as
it is among another machine's whoever holds: a presence lists what it
likes, so one that lists a cell's name is not told that cell's talk.
Between machines the fold follows the hubs: this machine's own
addresses come first, then the names its holders list, then the own
addresses of holders elsewhere, then the names this machine's other
sessions list, whatever their state, then the own addresses of the
other sessions elsewhere, then the names sessions elsewhere list. So a
session elsewhere takes no name a holder here goes by or lists: one
whose own address is a name a holder here lists names no cell, and no
name it lists is folded to it, while one at a holder's own address is
one cell with that holder, as any two that share an address are. A
session here that holds no subject takes no own address of a holder
elsewhere, which would stand among a subject's fits and read as never
heard; one elsewhere that holds none takes no name a session here
lists, since the hubs seat neither. What the fold trusts of another
machine is that it says a subject, and any machine can say one: a
session elsewhere that says a subject keeps its own address from a
session here that lists it and holds none. Between two other machines
a name is the first's as they are read. The cell a session arrived
with names that session on the machine it arrived at, and no session
another machine says under its id. Where another holder here goes by
the address that session runs under, whatever the session holds, or,
where it holds no subject, a holder elsewhere does, the address stays
the holder's, the fit it is counted by, and what the session says from
then is told under the address: a subject is free to say. The cell
names itself all the same, so none that lists its name takes it, it
keeps the ties it brought, and its record names the session still.
A cell whose name is no address is never kept: its session
runs as no cell. A cell is stood down by any name a live session
here goes by, and by the own address alone of one elsewhere. An own
address is as freely said as a listed one, so a machine that says a
live session at a brought cell's name stands that cell down, a
holder's here too, and its session goes by the name meanwhile: the
node takes that over telling one cell's talk as another's, until a
session's address is the node's to give. Sessions that share an address
are one cell to the tie kind all the same, so what any of them says is
that cell's talk.
A session's own address is the first name its presence lists that
is an address: a name that is none is passed over where the node
reads the presence, so a session goes by none in a tie, in a cell's
record or in a network, on its own machine or carried to another. A
session that lists names and none an address goes by its id, as
another machine's that lists no name does, and is a session still:
it is listed and reached by its id, and where that id is no
address, as none the mesh writes is, no name is folded to it and it
holds no subject's hub. An id is the presence's own word as well,
which a worker's socket and the store hold to a file's name, an `@`
among its letters: one that reads as a source's name, by opening
`receptor:`, by holding an `@` or by a letter outside ASCII, is no
name to go by, and a session left with that alone is none. A
worker's socket refuses a presence whose session reads so, in words
that say it reads as a source's name, as it refuses one whose session
is no file's name; one the store kept from an older build, or another
machine says, is still read as none. A make's
asker and the orderer of a
carry are still told by the first name a presence lists, and only
where that is an address: a session that lists another first is told
to a provider as unknown, holds no grant by a later name, and is
told how its carry ended at the address it claimed by alone.
A tie is keyed by its two
ends sorted and joined, `tie:<A>~<B>`, which alone names them, so a
cell whose name holds a `~` is no cell: its messages are passed over
and no one is tied to it. A group's name never holds one. A tie
says each end's messages on it in the last hour as `hour` and in the
last day as `today`, in the order of its key, the `intents` and
`groups` its messages had, sorted, and its `strength`, and is heard at
its last message. Each message adds one to the strength, which halves
every two hours, said as it stood when the tie was heard rather than
now, so a tie changes only as its talk does; a reader fades it to now by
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
([Sensing](receptors.md#sensing)), the node ties that source's receptor to the
cell: `tie:<CELL>~receptor:<source>@<machine>`. The receptor's end is
its cell's name ([Receptors](receptors.md#receptors)) under `receptor:`, in lower
case, which no session's address is. The cell's end is the cell as
its ties of talk name it, by its session's own address whichever it
senses by, in capitals, and comes first. A cell whose name isn't 1 to
32 capitals, digits, `-` and `_` is tied so to nothing, and a machine
whose name holds a `~` has no such end. So a reader tells a find's tie
from talk by the key alone. It is apart from [Feeding](receptors.md#feeding),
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
when, and nothing of which unit. Where the lanes of a worker machine
said what was found ([The Worker
Socket](the-worker-socket.md#the-worker-socket)), every such record says
`"by": "worker"` from then on, as the tray's do: a lane's word, never
the source's own.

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
own record's `wanted` ([Receptors](receptors.md#receptors)) says what cells want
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
the messages and sessions it holds, and a node that is another's
worker from what each other machine says its own cells talked
(`talked`, see `"Machine"`) where it says, so two nodes may name
different hubs for a while, and nodes of two versions may keep different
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

A tie to a receptor weaves nothing, and neither does one to a name
only a node speaks as, `NAME@MACHINE`, or to one outside ASCII: a
feeding is talk its receptor's cell, or the node itself, sends the
cell fed, and a source that feeds two cells is no talk between them.
A weaving passes over any end named as a receptor's is,
so a cell whose own name opened with `receptor:` would be woven in none.
A record is heard when the latest of its cells' ties was, a tie the
weaving passes over left out. The kind is
made with the `network` and `cell` records, off the node's main thread,
and told as cells come, go, change or arrive from another machine, and
as a weaving weaves other networks than the one before it, not a message
at a time. One weaving serves the `network`, `cell` and `woven` records
made within five seconds of it while every cell goes by the names it
did, so a session's beat weaves nothing anew. Past five seconds it
serves them while the ties it was woven of are the very ties the node
holds, which a message heard, a carry noted, an arrival read or a minute
gone makes others of. The next is woven when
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
session answers to it, so the ties are bounded by the messages of a
day, a quarter of a million at most, and the peers each names. So a
session can, by sending alone, come to carry the most of a network,
which then bears its name and its title, and can add ties to names that
are nobody's, which every weaving then weighs. Both are open. The first
is wider than it was: a weaving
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

The `end` kind holds every session of this machine's the node has seen
end for good, whatever its quest, keyed `end:<session>`, so whoever
holds something in a session's name, as a tree cut for it, can be told
the session is over. A session counts once the node has seen it ended
for ten minutes, unparked or parked with nothing left to wake it; on a
machine whose node lets a session's presence go as its hold ends, by
what the holder kept of the hold's end and the session the node last saw
run in it. Where a machine's sessions run as another account than its
node, each presence there is said on the worker socket by some program
of that account, of any id it likes, so only a session in its own seat
counts for any of this. Its seat is the hold the node first saw it in
within a quarter of an hour of when its id, a UUID version 7, says it
began, or the hold whose command, as its holder kept it, names it:
after `--session` or `--session-id`, or as the session a carry's
arrival brings. A command a hold's own program named for it seats
none: the node marks a hold as its program asks to name one, and
where the seats it kept can't be read it takes no hold's command so.
A naming of the hold's own session again, and nothing more, as a
seat does to be started again in place, marks none and moves no
seat: the session its command names, or where that names none the
seat taken first there (`StartedOwn`, The Worker Socket). A session
a living hold's command
names, whose seat is another hold, is not ended by its seat's end
while that hold lives, unless it is kept as having left, something
says it went on, or another machine says anything of it. A turn asked
for a session lets it stand there only where its seat is a hold that
lives and nothing is kept of its having left, and the first look of a
node that kept no seats takes none kept as having left. A session has
one seat, the latest, and only a start that names it moves it. A
hold's end is then the end of each session whose seat it was, unless
the node itself sees that session in a hold that lives here or running
here in no hold, as one started again by a command that doesn't name
it is, or it is a conversation a host ran there; and what a presence
says of a session out of its seat ends nothing, and forgets only that
a session ended, where the node sees it so, never that it left. One
the node sees so whose seat's hold is over is still asked of its
leaving, and kept as having left where anything says it went on as
that hold ended. A hold may outlive the session it was for, the node
keeping that session's presence standing after its program went, so a
hold's end is no word of its seat later than the session itself last
said anything there: one that said nothing since it left is kept as
having left though its hold ends hours after. What says a
seat left is found, where no carry of it was kept here, only through
the quest its presence names, and may be cleared away while the seat
stands; so what a look sees say so of a session standing in its seat,
other than a carry's order, is kept with the seat, once, as no later
than a quarter of an hour past that look, and let go as that session
speaks on past it. A carry's order is never kept so: the carries the
node keeps give it back, and a carry the session refuses says no
leaving, so a refusal takes back nothing kept. What is kept is as
strong as what said it: a done file and the mark of a start are files
any program of the seat's account writes, as they are where a carry
was kept, and of a mark's machine only a machine's name is kept. Where
the seats can't be written the log says so once, and a seat that left
may then be noted ended once what said so is cleared away. The seats
are kept beside the ends (`seats-<realm>.jsonl`), each for thirty days
past its hold. That file is to be `hold-sessions-<realm>.jsonl`, and
the name moves readers first: a node reads the file by both names
wherever both stand, taking a mark in either and a session both keep
as where it was taken later, and writes the first until no build runs
that reads it alone. Either unreadable is as the seats unread, above;
a node never writes the one of the two it doesn't keep, nor takes it
away. One that stands here again, running, parked to be woken
or waiting its turn, is forgotten, and ends afresh should it end
again. A park the node marked beside its hold stands whatever reads of
the hold. One that left for another machine is never one: a carry kept
for it that it didn't refuse, the done file it wrote in its quest's
handover as it left, the mark there that the other machine started it,
or that machine's own word of it standing there, each unless the
session said something here later than one leaving by it could, an
hour after the carry was ordered or a quarter of an hour after any of
the others, as only one that came back does. Where sessions run as
another account than the node's, a carry's order, a done file and the
mark of a start each count only where written no earlier than the
hold kept as the session's began. An older one is of a leaving the
session came back from, into that hold, so the session's end there is
an end. Where sessions run as the node's own account no hold is kept
as a session's. There, where a look finds standing here a session the
node kept as having left, those three count only where written no
earlier than the look before it that read who stands here: an older
one is of the leaving the session came back from. Known wrong: the
node keeps the time of that look in memory alone, so for a node
started again since each of the three counts as it is. What the node
saw of a
leaving is kept with the ends, so a handover cleared away later makes
no end of it. A node holds one presence a session, so one kept as
ended that another machine then says anything of, by its own word or
one relayed, is kept as having left too: how it stands is that
machine's to say, though it forgets it later.

What the node can't know is no end. The ends are kept in a file of
the realm's own in the node's state, beside its runs
(`ends-<realm>.jsonl`), which opens with when the record began; a
session that last said anything before that is never noted, since
who left before then was kept nowhere, and a line of the file that
says one such ended is not kept. A file new, lost or unreadable
begins again, so a node started over one says ended of no session
from before it; one that says it began later than the node's clock
reads began then all the same. None is told until the node has
looked for itself, nor after a look that couldn't read the carries,
the park markers or the holds, or a reading of the presences that
came up short or left a presence file out, which the node's log
says once, until one reads again. And one kept is told only while,
as it is asked, its session doesn't wait its turn, its presence
here says neither that it runs nor anything since the look, and no
other machine says anything of it. The file is the node's own, so
what it says is the word of the account the node runs as and of no
session.

A record says the `session`, `since`, when the node first saw it
ended, `at`, when the session last said anything here or its hold
ended, and `why`: `ended` or `parked-unwakeable`; it names no
address, title or quest, and is heard at `since`. An end is kept
thirty days from `since`, and for as long after as its session is
still seen ended here, so a node started again keeps each as it was
first seen. A session a person brings back on its own conversation
later was ended in between, so whatever acts on an end gives it a
grace of its own. The kind is told as `ended` is.

A record may say besides how the hold its session ended in ended,
`how`, in one word: `asked`, where that hold was ended as asked;
`exited`, with `code`, the code its program left; `killed`, with
`signal`, the signal that ended it; or `unstarted`, where it ended
before its program started. It is what the holder kept of that hold's
end, which it keeps a week, and `how_from` says the way the node knew
the hold. `seat`: it is the session's seat, on a machine whose
sessions run as another account than its node. `seen`: on any other
machine, it is the hold the node last saw the session running in as
its own, the one that ended last where it saw more than one; a node
started since knows none. `command`: the node knew neither, and it
is, of the holds begun no later than `since` whose command takes the
session up, as a turn reads one, the one that ended last; the weakest
of the three, since a command is what its starter typed and may name
a session that never ran in it. Where the node knows the hold, no
other hold's outcome is taken. A record says none of the four where
no outcome the node keeps is that hold's: the hold lives yet, it
ended more than a week ago, the node last saw the session only joined
in a hold not its own, or the session's presence here, or its seat,
says it is a conversation a host runs, which ends in no hold of its
own. `how` may arrive once after the end was first told: an end noted
with none, as by a node from before the word or one that knew no hold
of its session then, is given it at a later look, within a week of
`since`, and the kind is told then; what an end once says of how is
never changed after, and its `since` and `at` stand as they were. A
session seen ended anew, with a new `since`, is another end, asked of
anew. A reader that knows none of the four reads the record as before
them. A node taken back to a build from before them keeps each end
and writes its line without them, and one taken forward again gives
them anew to each end noted within the week. An end kept as having
left says none.

A record whose `how` is `asked` may say besides who asked that end,
`asked_by`, in one word: the address of the cell that asked, in
capitals, as the node the end was first asked of proved it; `person`,
the person's own login; or `itself`, where the ask came from inside
the hold, which the kernel proves and no address does. It is what the
node that passed the end on kept beside the hold before it told the
hold anything (A Held Session), read with the outcome `how` is read
from, so it is said when `how` is and never changed after. A record
says none where its `how` is another word or none; where the node
asked the end of itself, as of a parked hold nothing wakes and of
what a hold sprouted once that hold's end was asked; of a hold held
by a record longer than is read; where what is kept is of a hold
begun at another time than the one that ended; and as a node from
before the word noted it. It
says who asked and no more: the node judged the asker as it took the
end, and judges nothing by this word after. A reader that doesn't
know it reads the record as before it.

The `gone` kind holds each session another machine ran whose
presence a link let go here, keyed `gone:<session>`. A record says
a link let the session's presence go here; it does not say the
session ended. A link lets a presence go as the machine it is with
says the session ended, and as that machine names it no more when
a link with it begins again, and the record judges nothing of
which: what ended is the `end` kind's to say, on the machine that
ran the session, and nothing that purges, claims or tells reads
this kind. Nor is it the word `gone` a session's `stuck` says,
which is of a session this machine ran. A record says the
`session`; the `machine` whose link let it go; `presence`, what
that machine last said of the session, whole; and `since`, when
the store let it go, in milliseconds since the epoch, at which it
is heard. A session is listed once, by the later word where the
links of two machines let it go, and only while no presence of it
stands in the node's reading: one a link carries again, from
whichever machine, is listed no more as it is asked. The store
keeps a session let go a week, and the record goes with it. The
node takes in what the store let go at its look each minute, so a
record comes up to a minute after its `since`, and the kind is
told where a look lists other than the look before.

The `start` kind holds each start this node's book of starts keeps
that began a hold, keyed `start:<machine>/<held>`, the machine it
landed on and the hold's id: the newest start of each hold, so a
hold begun again is one record, and a start that failed or was
refused is none. A hold's id is unlike only the others of its own
machine, so the key names the machine too, and two machines' holds
of one id are two records; a machine's name holds no `/`, so the
key splits at its first. A program that began a hold hears here
what became of it, where it could only ask again of every hold. A
record says `held`, the hold's id; `machine`, the machine it
landed on; `at`, when the start was asked, in milliseconds since
the epoch, which the record's `heard` says too; `reopens`, the
session it reopens, where the start said one; `first_session`, the
first session the book kept as naming the hold, once it keeps one:
`session`, its id, `address`, the address its presence goes by, and
`at`, when the book was told of the naming, in milliseconds since
the epoch, which is not when the session began; and `ended`, how
the hold ended, once the book keeps that: `after_ms` and `exit` or
`signal`, as the start's `ended` says them
([The Socket](../the-socket.md#the-socket)). The address is the
presence's own word and proves nothing. It says no folder,
program or title a start names, nor the name it was asked under,
which is its asker's own word. Its live fields are `ended` and
`first_session`, each of which a record gains once and never
loses. A record with no `first_session` says only that the book
kept none: a session may have named the hold all the same, as one
does that names a hold whose start kept a session before, or one
the node holds no address of. A record with no `ended` says
only that the book keeps none: the hold may stand, a session may
have named it, whose own end then tells of it, or its end may be
one the book is told nothing of, as that paragraph says of a start
relayed to another machine's node. The kind is told as the book
keeps a start that began a hold, as it keeps the first session
that named a hold, as it keeps how a hold ended, and as it lets the
newest start of a hold go. It lists what the book
holds: the newest 2,048 starts and, beside them, the newest start
of each hold that lives, 40,960 at the most. A reader that began a
hold watches its key, `when` its `first_session` or its `ended`
moves, and is sent nothing of the rest.

How one session stands is asked by its id: `{"Stands": [session]}`,
256 ids at most, answered `{"Stands": {session: stands}}`, each id
once, where `stands` says how it `is`, exactly one of five. `{"is":
"runs"}`: its process runs here. `{"is": "parked"}`: it is parked here
where its holder can wake it, or is coming back through a turn.
`{"is": "carried", "to": machine}`: it left for `machine`, named only
where the mark of its start there stands in what the node kept, which
this node lays once that machine answered the start, never from a
presence heard. `{"is": "ended", "since": time}`: it ended here for
good, only where the `end` kind tells it as this is asked, `since` as
its record says, and with `by`, the rules the node that noted that end
judged it by, each by its word, kept with the end from when it was
noted: `seat` and `spoke` where sessions run as another account than
the node, that a hold's end is the end only of the session that hold
is for, and no word of that session later than it last said anything
there; `own` and `seen` where they run as the node's own, that a
hold's end is the end of the session last seen running in it, and no
word of that session later than the node last saw it running on
that machine at all: a hold may outlive the session it ran, as one a
hosted session stays joined to does, so a session carried away that
the node last saw running before what says it left ran out is kept
as having left though its hold ends hours on; one seen running after
that is noted ended with its hold, as before. The time is the node's
own clock at the latest look that saw it so, kept in memory alone and
taken in at every look, one that notes no end or can't read the
carries among them. Such an end says `leaving` after those two only of
a session the node watched: it saw the session running, and every look
that could have seen it leave read all the `end` kind needs. What says
a session left counts from a quarter of an hour before the node last
saw it running, since a session writes its done file while it still
runs; so the node's first look, its latest look that couldn't read,
that came more than five minutes after the one before it, that its
clock timed before the one before it or that couldn't open the folder
its quests' scratch folders lie in, and the latest that found a done
file or a start's mark of that session it couldn't read, must each be
earlier than that, and a clock set back moves none of those times
earlier. Each look that reads all of that takes what it sees of the
leaving of every session it keeps that time of, a done file, the mark
of a start elsewhere or another machine's word of it, and keeps it in
memory with the time, for as long as the session runs there, has a
presence there or is the last a hold there ran, and looks for a done
file under the quest the session's presence last named, whatever that
presence says since; so one that left after its carry's hour is kept
as having left though what said so is cleared away before its hold
ends. An end of any other session, one the node never saw running
among them, says `own` and `seen` alone, judged by what the look that
noted it could still read, as does every end a node that shares no
quests notes, which reads no handover. An end that says `own` alone
was noted by a node older than `seen`, which took the hold's end as
the session's last word, and is kept and told as it was noted: whoever
purges by `own` asks for `seen` and `leaving` after it. An end a node
older than these noted says no `by`. An `ended` says besides `how`,
`asked_by` and, of one that `exited`, `code`, each as the `end`
kind's record of that end says it and left out where that says none,
so one may be said at a later ask that an earlier left out; whoever
purges judges by none of them.
`{"is": "unknown"}` is everything
else: an id of no session here, another machine's session, one that
left with no start marked, one that ended before the record began or
less than ten minutes ago, and any session ended here where the node's
last look couldn't read all the `end` kind needs, or while it can't
read which sessions are parked as this is asked.

Beside `runs`, `parked` and `unknown`, and beside no other, a node
says `carry` where the newest carry of that session from its machine
is one it kept as failed: `{"to", "failed", "at"}`, the machine the
session was going to, the step the carry failed at and when it was
ordered, each as the node's record of carries says it and each text
of 1 to 128 bytes. It is said for as far back as the node reads
that record, seven days, and no longer once it keeps a newer carry
of the session from that machine, and is left out where the record
can't be read. Whoever asked the carry reads there, by the
session's id, that it failed and at which step, where the word
alone says of a session that carry closed only `unknown`. It
changes no word: whoever purges reads `is` alone and purges on no
`carry`.
A `carry` that is no object of those three, or holds a word past
its bound, reads as none said and fails no answer, and a node from
before this reads the word alone.

What stands here is answered before what the record keeps, so a
session that came back runs or is parked. Whoever purges what was held
in a session's name reads this and keeps the claim on `unknown` and on
`carried` alike: a wrong `ended` is the one answer it must never give,
so it takes an `ended` that lacks a word of `by` it needs as
`unknown`, and purges on no end read from the `end` kind, which says
none, and `carried` says only that another machine started the
session, whose own node says how it stands from then on; one the
record keeps so may be answered so while the node can't read all the
`end` kind needs. The answer names no address, title or quest, and an
ask of more ids is refused in words.

How sessions stand on another machine is asked of a node at its own
socket by `{"StandsOn": {"machine", "sessions"}}`, 256 ids at most
and each within 128 bytes, and answered `{"Stands": {session:
stands}}` as the ask above is, each id asked once. Named its own
machine, the node answers as above. Of another it asks that machine
once over the link that reaches it now, waiting thirty seconds, and
passes on what came back of the ids asked alone, an id left out as
`{"is": "unknown"}`. That is the word of the machine a link here
reaches under that name, which chose each word of it: whoever purges
purges on none of it, and a node goes by it in one thing alone, a
turn it lets go on a `carry` said there (a `carry` said with `why`,
below), taking that word unproved. It is passed
on whole or not at all, so a word longer than 128 bytes or one a log
line would escape, an `ended` judged by more than eight rules and an
answer to anything else each pass on nothing. A `carry` that holds
such a word is left out alone, the word it was said beside passed
on, and a node or an end of a link from before this leaves every
`carry` out as it passes the answer on. The node dials nothing
for it, a machine whose link it let rest no more than one no link
reaches, and keeps one such ask out to a machine at a time, a second
refused while it is. Every refusal is in words that open with the
machine's name and end on what to do: no link reaches it now, one is
out to it, it or its link here is from before the ask, or it answered
nothing that can be passed on, in time or at all, its own words
following where it said any. A worker socket takes no such line.
`mycelium stands --on MACHINE SESSION...` asks it, and prints each
line opening with the machine, or with `-o json` the answer in one
line.

What sessions use on another machine is asked the same way, by
`{"UsesOn": {"machine", "sessions"}}`, 256 ids at most and each
within 128 bytes, and answered `{"Uses": {session: uses}}`, each
`uses` the object a list of the sessions says of a session of the
node's own machine (`uses`, The Socket): `at` is by the clock of the
machine that read it, and a rate is made of two answers with
different `at` and the same `since`. An id the machine says no
`uses` of is left out, which is not nought: one of no session
there, of another machine's, of a session no hold of its own keeps
or one a pi host runs, and every session of a Mac's. Named its own
machine, the node answers from its own holds. Of another it asks
that machine once over the link that reaches it now (`Uses`, A
Link), waiting thirty seconds, and passes on what came back of the
ids asked alone, whole or not at all: a time longer than 128 bytes
or one a log line would escape, and an answer to anything else, each
pass on nothing. Those figures are the word of the machine a link
here reaches under that name, and nothing a node does goes by them.
The node dials nothing for it, a machine whose link it let rest no
more than one no link reaches, and keeps one such ask out to a
machine at a time, apart from the asks how sessions stand, a second
refused while it is. Nothing is asked of a machine but when an asker
here asks, so a reader that draws these figures asks only while
something shows them; and the machine asked keeps a reading five
seconds, so asking oftener brings the same reading again. Every
refusal is
in words that open with the machine's name and end on what to do,
and a reader tells them apart by how they go on after the name,
words that stay as they are. After the name and a space:
`is reached by no link here now`;
`is being asked what sessions use there for another ask`;
`is asked what` of more ids than an ask carries; and `answered`
where it answered nothing that can be passed on, in time or at
all, its own words following where it said any. Straight after
the name: `'s link here is too old to carry an ask what sessions
use` and `'s mycelium is too old to say what a session uses
there` of a build from before this. The
crate keeps them in `src/wire/uses.rs` alone, and a reader that
matches them keeps a check that holds its copy to that file. A
worker socket takes no such line, and no command asks it.

A window is joined back by `{"JoinBack": {"machine", "held",
"token"}}`, asked of a node at its own socket by a window on its
machine that waits by `token` (`<token>.back`, A Held Session), for the
session held as `held` on `machine`. A machine whose link another
machine dialled dials nothing itself, so its node asks `machine`
once over the link that reaches it (`JoinBack`, A Link), waiting
thirty seconds, and answers `{"JoiningBack": {"from"}}`, `from` the
machine it asked and never a word that machine said: the window
takes the stream of that machine alone. The stream types into a
session on another machine, so the node asks only for the person or
an agent shown unfenced. It refuses, each in words that end on a way
that works: words shaped as none of a machine's name, a hold's id
and a token; its own machine, `<machine> is this machine, which joins
what it holds itself`; a machine this node dials itself, `<machine>
is dialled by this machine's own node`, which the window joins by the
words `mycelium sessions` gives and is told nothing of; and one no
link reaches. What the machine asked refuses is passed on as it
said it, and `<machine>'s link here is too old to carry an ask to
join a window back` and `<machine>'s mycelium is too old to join a
window back` are this node's own word of a build from before this.
A window joined so asks again when its stream ends, waiting between
two asks as a join does between two tries: a second, twice as long
after that each time up to thirty, each wait drawn from its half up,
and a second again after a stream that held. It closes once the answer
says
`reads no session held as`, straight after the answering machine's
name, after five streams in a row that ended as they began, or after
ten minutes with nothing joined. The crate keeps these words in
`src/wire/join_back.rs` alone. `mycelium attach --on MACHINE ID
--joined-back` asks it first and joins as it does without that
word where the node has it joined back by none; no other join
asks it. The word is a row's, for a session on a machine that
dialled this one's link: a node says it in the `attach` of a
session held on a machine it keeps no link to in its own process
(`attach`, The Socket).

The same line with `from` said, the name of the machine the window
waits on, is what the end of a link this node dialled hands it for a
window at the link's far end (`JoinBack`, A Link). That end runs in
the node's own process, so the node takes `from` of no other
process: `<here> joins a window back only at the ask of a link it
dialled, and a process at its socket asked`. It
starts a stream only of a session it reads as held as `held` on
`machine`, else `<here> reads no session held as <held> on <machine>
now`, and only over a way it keeps whose far end a key proved under
the window's machine's name, over SSH: a provider's program
proves no name, so it carries no window's end. The stream is two
commands the node starts with the output of each the other's input,
through pipes it reads nothing of: on the window's machine, by this
machine's link key, `mycelium attach --back <token>`; and beside the
holder `mycelium attach --piped <held>`, here or on a machine this
node dials. Its dial of the window's machine waits its turn among
the node's dials, as a link's does (Retries). It answers
`{"JoiningBack": {"from"}}` with its own name
once both have started, carries thirty-two such streams at once and
refuses one more, waits a minute for one command to go after the
other has and stops it, and says in its log how long each
lasted and what the window's way said as it ended.

A machine's own sessions are asked of a node at its own socket by
`{"SessionsOn": {"machine"}}` and answered `{"SessionsOn":
[session]}`, 512 at most, or `{"SessionsOn": "older"}` where a
build on the way to that machine is from before this ask. A node is
told another machine's sessions cut to what routing reads, so what
says whether one may be moved off its machine is whole on that
machine alone, and whatever would move one asks that machine's node.
Each session is said in the names the list of sessions says it by,
and by none of its words: `id`, `address`, `machine`,
`quest` where it has one, `state`, `window` as `true` where the node
lists a window a terminal joined it in and left out where it lists
none, `wants` as `{"kind"?, "since"?}` where its record says it
waits on the person, and `presence` where the node holds one that
reads: `addresses`, 16 at most, `state`, `busy`, `driven`, `ended`,
`spoken_at`, `wanting` as a list of `{"kind"?, "forPerson"?}`, 64 at
most, `wants` as `{"kind"?, "since"?}`, `toDos` as a list of
`{"quest"?, "id"?, "done"?}`, 64 at most, and `carry` as `{"to", "at",
"state", "since"}`, its `state` one of `waiting`, `carrying` and
`refused` and never why it refused, which stays in the session's own
record on its machine. Every value is a word within 128 bytes that
no log line would escape, a boolean or an instant the node spells
itself; a kind that is no such word is left out of its entry, and a
carry not whole in that shape is left out whole. Where a presence
says a `spoken_at` that names no instant, a `wanting` that is no
list of objects or is longer than 64, a `wants` that is neither an
object nor `false`, or `toDos` that are no list of objects, are
longer than 64 or name a quest, an id or how one is done in what is
no such word, the key says `"unread"` in its place: a key
left out says the presence says nothing there, and `"unread"` that
it says something no reader takes, so whoever judges by it leaves
the session where it is.

Named its own machine, the node answers of its own sessions, or
refuses where it holds more than 512 or one whose id, address or
quest is no such word, since an answer that left one out would read
as a machine with one session fewer. Of another it asks that
machine once over the link that reaches it now (`Sessions`, A Link),
waiting thirty seconds, and passes on what came back under the name
it asked by, whole or not at all: a word out of shape, more than 512
sessions and an answer to anything else each pass on nothing. The
node dials nothing for it, neither for a machine whose link it let
rest nor for one no link reaches, and keeps one ask out to a machine
at a time, this ask and an ask how sessions stand there counted
together, and a second is refused while one is out. Every refusal is
in words that open with the machine's name and stay under 240
characters where the name is within 34: no link reaches it now, one
is out to it, it answered nothing that can be passed on, in time or
at all, its own words following where it said any, cut where they
don't fit. Sessions that can't be read stay where they are.

A machine asked nothing has refused nothing: where that
machine's end of the link says no `sessions` as it opens, where
that end's node doesn't know the ask, or where this machine's own
link with it is from before it carries one, the node answers
`"older"` in the list's place, and says nothing of a session.
Whoever asked tells a node from before this ask from a machine
that refused by that shape, never by a refusal's words: what
empties a machine judges the first by the list of the node it runs
on, where that list is told whole, and judges nothing of the
second.

A worker socket takes no such line. `mycelium sessions --on
MACHINE` asks it, and prints the node's answer in one line of JSON,
`{"Ok": {"SessionsOn": [session]}}`, whoever reads it, ending 0.
Answered `"older"`, or asked of a node at its own socket that is
from before this ask, it prints nothing, says so on stderr and ends
69; every refusal ends 1. A caller tells the two by the end code
alone.

`mycelium claims FOLDER --socket SOCKET` is such a reader, and removes
nothing: it says which trees may go, and what removes one is the harness
that cut it. A claim is a file of JSON in FOLDER whose name ends
`.json`, saying the tree's `path` and `sessions`, the ids it was cut
for; it asks the node at SOCKET how each stands, 256 an ask and each ask
on a connection of its own, its sending and its answer each given up on
after thirty seconds once the node is connected to, and prints of each
claim, in the order of their names, that its tree is kept, may go or is
neither, and why, then the count of each. `-o json` prints `{"claim",
"tree", "is", "why", "sessions"}` a line, `is` being `kept`, `free` or
`lesser` and `sessions` each id the claim names as the node said it
stands, `unknown` where its answer left the id out and none where the
claim is `unread`, with `from` on a `lesser` line, the names of the
claims it is so by, sixteen at most, and `more`, true, where there are
more, and last `{"claims", "free", "lesser", "kept",
"runs", "parked", "carried", "unknown", "grace", "unjudged", "seat",
"rules", "shared", "unnamed", "unread"}`, each a count of claims. Each
session a claim names keeps its tree in one
way or is an end taken: one `ended` with a `by` of exactly `own`,
`seen` then `leaving`, those three in that order and no other, and a
`since` longer ago
than `--grace HOURS`, a day unasked and never less than an hour. A tree
is `free`, its `why` `ended`, only where every session its claim names
is such an end, no other claim kept in its own
right names that tree, one it is within or one within it, as their paths
are written, and every claim in FOLDER reads far enough to name its
tree. It is `lesser`, its `why` `lesser` too, neither kept nor free,
where all of that holds but that one of those ends, of its own claim or
of another claim of that tree, of one it is within or of one within it,
has a `by` of fewer of those rules in their order, `own` alone or `own`
then `seen`, and a `since` as long ago. Whenever a rule is added to
those taken, each end by the rules taken until then reads so from that
build on, and that is meant: an end noted before a rule stood can't
vouch for what the rule mends. `from` names the claims that are lesser
in their own right: of its tree first, then of each tree around it from
the nearest out, then of each within it in the order of their paths, a
tree's in the order of their names. One that a kept claim beside it
keeps is named still, and a tree lesser only by another's claim makes no
third so. The node tells an end only while no other machine
says anything of its session, so what such an end may still hide is a
session a carry started elsewhere of which this node has heard nothing
since. What removes a `lesser` tree first finds no done file and no
start mark of that session in its quest's handover on this machine,
keeps the tree where that handover is gone or can't be read, and keeps
one where git shows work that clone alone holds; this says `lesser` and
reads none of it. That reading is needed and is no proof: a handover
cleared away and made again before the end was noted shows no carry of
a session that left alive, so what a remover may take by it is for the
one that answers for this machine's safety to say of that remover.
Else it is `kept` by the first of these that holds of its claim or
of a session it names: `unread`, a claim that isn't a file of JSON of a
megabyte at most, or names no tree by a path below the root with no `..`
in it, or a session that is no id of 128 bytes at most; `unnamed`, one
naming no session; `runs`; `parked`; `carried`; `unknown`, an id the
answer leaves out among them; `grace`, an end by those three, or by
fewer of them in their order, younger than that; `unjudged`, an end with
no `by`, or one by those three or by fewer of them in their order with
no `since` that reads; `seat`, an end
whose `by` says
`seat`, as a worker machine's does, which frees no tree until a word
says the node watched that seat's leaving through its whole hold;
`rules`, an end by any other `by`, as a later node may say one; and
`shared`, where only another claim
keeps it: one of that tree, of one around it or of one within it,
an `unread` one whose `path` reads among them, or one that names no tree
that reads, which may claim any and so keeps every tree; a `shared`
claim keeps no other's tree in its turn. Paths are compared by their
names as written, with a slash at the end or doubled and a `.` part
aside: no link is followed and no case folded. It asks no socket it
isn't named: a process can be told any worker socket by whatever started
it, and on a worker machine the place a realm's socket goes may be its
own account's to write, so a socket only told could say every session
ended. The socket named is its caller's word all the same, as a claim's
`path` is its writer's: what removes a tree names the node's own socket
itself, holds the tree's path from the harness that cut it, follows that
path's links before it compares it, and reads its claim again as it
does. Of a tree said `free` it holds each session's `by` in this answer
to exactly those three itself and never rests on `is` alone, since a
`mycelium` older than this rule takes `own` alone, or `own` then
`seen`, and says `free` of it.
Of one said `lesser` no `by` vouches, and a claim may be so by
another claim's end alone: what removes it weighs the sessions of each
claim its line names in `from`, whatever this says of that claim, and
where `more` is true finds the rest itself, every claim of that tree, of
one it is within and of one within it, or keeps the tree. It does the
same where a `lesser` line carries no `from`: this names one claim at
least on each, so a line with none is an older `mycelium`'s, which said
`lesser` and named nothing. A name is its file's as text, and its
writer's word: where it isn't the `claim` of exactly one line of the
answer, the tree is kept. In words the names stand quoted after `see`,
with `and more` where `more` is true. A
folder it can't list and one holding more than 65,536 claims fail and
print nothing, and so, where any claim that reads whole names a session,
do a node that isn't there, one that refuses and one that takes any ask
or answers it late; the connecting itself is bounded by nothing here.
Where none does, no node is asked and every tree is kept. A session that
ended before its node's record of ends began is `unknown` for good, so
its tree is never said free here and is the harness's to judge by what
else it knows. An end by `own` alone frees no tree for the one end its
node couldn't tell from a true one: where sessions ran as that node's
own account, a session carried away whose hold there ended more than an
hour after its carry was ordered, once no other machine said anything of
it, was noted ended by `own`, and is told as it was noted for as long as
it is kept. So such an end frees no tree here, whichever session it is
of, as the command's help says. Every end a node noted before it said
`seen` reads so for as long as the node keeps it, and as no end taken
once it doesn't, those that flaw never touched among them, so their
trees are never said free here: each is said `lesser` once nothing else
keeps it, for what removes trees to weigh as above. So is an end by
`own` then `seen` and no more, which a node noted before it said
`leaving`, or notes of a session it didn't watch: one it never saw
running, as after the node started, or couldn't read at a look since.
Such an end may be wrong of a session that left more than an hour after
its carry was ordered, whose hold outlived it. An end by all three is
still wrong of a session whose leaving its node read nothing of, where
sessions run as the node's own account: one whose leaving came and went
between two looks of its node, what said it left cleared away before the
second, its quest's handover folder whole among that; one that took up
another quest and left under it inside one look, with no carry kept
there, so the node read under the quest it named before; one the node
let go, as its presence went, and saw running again, of which nothing
from before is kept; and any on a node whose scratch folder is one it
can open and not the one its sessions write under. Each is noted ended,
and is told so while no machine's word of it has reached this node
since. Only the grace stands between such an end and a tree said free.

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
this as each message comes, never reading the messages it holds again,
and changes it with the messages: a session taking another address,
or a question passing two hours, shows with the next message. Ten
thousand cells' two hours of messages are judged within 100 ms.

The `talked` kind is the day's talk by ten-minute spans, which the
node answers when asked and holds nothing of: a `list` or a `get` of
it folds the messages the node holds at that ask, and a `watch` of it
is `refused`, its message naming those two asks. A span begins on one
of UTC's ten minutes and is keyed by its start, `talked:<START>`, an
RFC 3339 time in UTC to the second, which ends `0:00Z`. A `list`
answers each span of the last day that has a record, the earliest
first, the day being the 24 hours before the ask, as long as a tie
lives; a span in which no pair talked and no question waited at its
end has none. A record says `at`, its start again, `pairs` and
`waits`. `pairs` holds each two cells that talked in the span as
`[A, B, a, b, strength]`: the cells named and ordered as their tie's
key names them, how many messages each sent the other in the span,
counted as the tie counts them, and their tie's `strength` as it
stands at the record's `heard`, to three places. `waits` holds each
peer a question still waited on at the span's end as
`[from, waiting_on, since]`, judged as the `unanswered` kind judges
one at that moment and named as its record names them, the oldest
question first, and never a hold. A span's `heard` is its end, and
the open span's is the ask, so a reader fades a strength from `heard`
as it does a tie's. A strength counts the messages of the 24 hours
before the ask alone, in the order they were sent: the open span's is
its tie's own, and a span early in those hours says less than the tie
stood at then, by what was said before them. What waits is judged of
the two hours before each span's end, those before the day among
them. A span says who, when and how many, never a word said, a
message's id, a group or an intent. Each cell is named, and each
peer's addresses are folded, as the sessions the node holds at the
ask say, whatever they said when a message was sent. The node takes
the messages under its lock and folds them once the lock is let go,
and keeps nothing of the fold once it has answered: two asks fold
twice, a `get` folds the day whole for the spans it names, and a node
started again answers the same of the same messages. A day of twenty
thousand messages is folded in about 130 ms on one core, and the
answer to a `list` of it is a little over 1 MB.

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
source it senses, as [Receptors](receptors.md#receptors) says; its live fields are
`state`, `read_at`, `counts` and `wanted`.

The `forage` kind holds each forage of this machine's cells, keyed by
the cell's address, as [Forages](forages.md#forages) says; its live fields are
`purpose`, `status`, `documents`, `waits`, `lineage`, `serves`,
`relies`, `doubles` and `borrows`.

The `hypha` kind holds each quest this machine's quest store holds,
keyed by the quest's id, as [Hyphae](hyphae.md#hyphae) says; its live fields
are `title`, `status`, `priority`, `parent`, `documents`, `more` and
`shared`.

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
that isn't one, is `not-an-ask`.

A watch naming `fields` reads them as a list does: its first answer
holds only those fields of each record, with its `key` and `kind`, and
each change after it only those of them that moved, a path gone from
the record as null. A change that moves none of them is not sent.
What `when` holds back and what `deep` says are judged of the records
whole, so a field held back comes once it is let through. A watch
naming a `limit` holds what a list of that limit would answer now: its
first answer is the first so many records in the order its kind is
listed, a record that comes among them is sent as a first answer
sends it, cut to any fields asked, one pushed out of them is `gone`,
and a change to a record outside them is not sent.

A watch sends what
changed by key, with only the fields that differ, a dropped one as null;
nothing while nothing changes; and no sooner than a second after its
last send, so a reader too slow for it is sent the latest rather than a
backlog. Every watch of a kind shares one reading of its records, made
no sooner after the reading before it than a second or 1,500 times the
processor time the middle one of the kind's last three readings took,
whichever is longer, and four seconds at the most; a kind a watcher
waits on before it acts, as an end of a link waits on `leaves` before
it sends a line, rests a second and no longer, whatever its readings
take. Once its kind's rest is over, a watch asks at the moment the
daemon's watches next ask, a second later at the most. So while a kind
changes steadily a change may reach a watch up to two seconds after it
was made, or up to a second longer than its kind rests where that is
longer, five seconds at the most; a lone change goes within a second
once the kind's rest is over. A watch's first answer is its kind's
newest reading, which may be as old as the kind rests.
A watch asked `when` some fields move, as a shut launcher asks for a
session's `told`, sends only the records whose change moves one of
them, and those brought or taken, each with all that moved in it since
it was last sent; the rest wait for their own. Asked again under its
`id` for the same kind and keys,
a watch keeps on, sending at once what it held back, and from then on
as `when` now says, rather than everything whole again.

A watch asked `deep` some fields, among those its kind's `hello` offers
`deep`, says a change to one, an object before and after, as only what
moved inside it, a dropped one as null, rather than all of it; the rest
of `deep` is taken for nothing, and what it held back comes the same
way. A session offers `presence`, most of its record, whose time moves
at every beat. A field
that becomes null and one dropped are both said as null, so a reader
takes null for either. Asked again with another `deep`, in whatever
order, a watch starts over, its records whole. A
node whose `hello` offers nothing `deep` says every change whole. An ask
it can't answer gets `{"id", "error": {"code", "message"}}`, the code
one of `unknown-ask`, `unknown-kind`, `not-an-ask`, `not-a-steer` for a
steer that is none by what it says, `unreached` for a steer handed
nowhere because its session's machine is out of reach, or `refused`
for an ask understood that it couldn't do, its message saying why.

A `shows` says which sessions the client's viewers show now, each as
its key, `session:<id>`: whole each time, in place of all this
connection said before, an empty `keys` saying its viewers show none.
A client says it once on each new connection and again only as its
set moves; nothing asks it again, and an `unwatch` ends none of it.
The node names each session so shown to the machine that runs it,
over the link there (`Watched`, A Link), so that machine's node
tells it what a viewer draws and paces the rest. It names what all
its connections show together, takes a connection's set back as the
connection ends, and writes nothing: a node no client said `shows`
to names nothing, and each machine tells it as it did. The answer's
`shows` counts the sessions taken, each once, one the node holds
nothing of too; a key of another kind is dropped uncounted. An ask
of more than 256 keys is `refused`, none of it taken and what the
connection said before standing, in one line naming the machine,
the 256 and how many it named; one with no `keys` list is
`not-an-ask`; and a node from before the word, or one that keeps
its links in another process, answers `unknown-ask`, which a client
reads as not taken and says no more to that node.

A `steer` puts what the person says, in the shape `Steer` takes, into
the inbox of the session going by `address`, on the one machine running
it, as `Steer` does: here, or over the link reaching that machine. It is
answered once that machine has it, and the connection's other asks are
answered meanwhile, so a steer to a far machine holds up no watch. A
session no machine runs, or one two do, is `refused`, saying which, as
is a carry told by an address its session is not listed by.
A steer this node reads as none by what it says alone is
`not-a-steer`, its message the words `Steer` refuses it in: an act
it doesn't know, a field out of shape, a field its act may not name,
an address that is none, or `typed` said of anything but the person's
bare words or other than as `true`. The node reads that before who
asks and before it looks for the session, so it is answered at once
and the same of a session here, of one on another machine and of
nobody, and nothing is handed on. The code is this node's reading
alone: a steer it takes that the far machine's node refuses for what
it says is `refused`, that node's words crossing the link as words,
and a node from before this code answers `refused` for all of them.
A steer this node reads as one and hands nowhere, because the
machine its session runs on is out of reach, is `unreached`, its
words saying which: its session is listed only as out of reach, no
link reaches its machine now, or the link dropped as the steer was
put to it. Nothing of it was written anywhere, so a caller keeps the
steer and sends it again as it stands. One put to a link that went
unanswered stays `refused`, since it may lie in its session's inbox
already, and a node from before this code answers `refused` for all
of them.
So a caller takes `not-a-steer` as final, `unreached` as nothing
written and to be sent again, and `refused` as not known to be
either.
A `steer` may say `surface`, which of the person's surfaces asks
it, as `"Steer"` may: one word, which the node keeps only where it
proves it of the client at this connection, as it proves a
`"Sprout"`'s, its log saying the one line of it. Then the steer's
line bears who asked, and `steered` names the `surface` beside the
`machine`, as `Steered` does. A word the node can't prove is
dropped and the steer told as one that named none, `steered`
naming the `machine` alone. A `surface` left out or `null` names
none; one that is anything but a word of 1 to 32 lowercase
letters is `not-an-ask`, and nothing of its steer is told. The
node's own socket answers each refusal of a steer in words alone,
so a client that says its surface and must tell `not-a-steer`,
`unreached` and `refused` apart asks here. A node from before
this reads no `surface` here and names none.
A steer for a session this node lists only by a stub's row, which
lives on a machine no link of this node's reaches, goes to no inbox
here. Only a pick goes on, and a clearing, below: a pick is an
answer that gives a choice an ask or
a look showed, as the person's, which this node saw the person's
own login make. The node hands it to the node that told the stub,
to pass on to the machine the stub names (The Person's Marks,
`SteerPassed`), bearing the `surface` this node proved asked
where it proved one, and answers as that node does, the answer's
`machine` the one the session lives on. That node passes on only
a pick that bears a surface, and turns any other back in its own
words, which cross the link as they came and are `refused` here,
to the client that asked: `HERE's node didn't say which surface
of the person's made this pick, so T passes it on to nobody: pick
it on the desk's row, or answer on M`, T the machine whose node
told the stub. Anything else said to such a row is `refused` and
goes nowhere: `A lives on M, which this
machine reaches through another's node alone, and only the shown
choices can be picked from here: say this on M`. So is a pick the
node didn't see the person's own login make, its log saying which
process asked and never what it picked: `this machine's node didn't
see the person's own login make this pick for A, so it is passed on
to nobody: make it again here, or on M`, or the words any steer an
agent says as the person's is refused in. And so is every pick
made where this node can prove no surface at all, where a row
says `picks_cross` is `false`: `HERE's node can prove no surface
of the person's, so it passes no pick on to A on M: open that
session's window and answer in it`. A clearing of the row's ask,
an answer that says `"cleared": true` in place of a choice, goes
on as a pick does and on the same terms, and the node that told
the stub passes it on only for an ask that says its open panel
takes one (The Person's Marks, `SteerPassed`). Each of these
refusals says `clearing` of one where it says `pick`, and that
node's own say what a clearing is turned back for. A pick or a
clearing that can go
nowhere now is `unreached`, as nothing of it was written anywhere:
where the stub says its session's machine is out of reach, where no
link reaches the node that told it, where that node is from before
`steers_on`, where the end of that node's link
didn't reach its own node, and where that node says the machine is
out of its own reach. Whatever else that node refuses is `refused`
in its own words, which say where the person answers instead.
An `update` asks `machine` to update itself, as `"Update"` does, and
is answered once its updater says how it ended, the connection's other
asks answered meanwhile; one no updater or link answers is `refused`.
Asked through a worker socket it is an ask of that machine's own
follower and of nothing else, answered at once with what was asked
and before anything is taken
([The Worker Socket](the-worker-socket.md#the-worker-socket)).
A `carry` is the person's one act to carry `quest` to machine `to`,
as a launcher asks it, and only the person's own login may ask it:
one an agent's process asks is `refused`, as a `"Starts"` is. The node
finds the one machine `quest`'s sessions run or are parked on, then
runs the carry's steps itself against its own socket, or asks that
machine's node over its link with `checked` set. It is answered once
the carry has ended, the connection's other asks answered meanwhile.
A quest nothing runs, or one split across machines, is `refused`, as
is a carry whose step failed, saying which step and why.

Said with `why`, a string, a `carry` is a program's ask that the
machine `quest`'s sessions run on carry its one seat of it to the
machine `to`. An asker whose control group names no agents' unit is
answered as if `why` were unsaid: the person's own login is carried for,
and every other is `refused` as it was. One in an agents' unit is asked
for only where the machine the quest's sessions run on and `to` are
both named in `agent-rooms` and neither is this machine, or where
the machine the quest's sessions run on names this node under
`emptied_by` in its own record, measured inside 90 s (The Socket),
and `to` is another machine than it and than this one; anything
else is `refused` in the words an agent's carry always was, and the
log says which of those failed. Asked of a machine that names this
node, nothing is read here of what `to` was given: that machine
carries only where its maker said `to` was given the quest. One
thing else is carried: where the
asker's unit is the one this machine declares as `leaves_by` (The
Socket), the quest's sessions run on this machine and `to` is named
in `agent-rooms`, this node tells the quest's one session and
carries it on itself (Carrying a Quest), asking no other machine's
node, and answers `carried` as a worker machine's node answers it,
the quest holding its turn of the pair this machine and `to` are.
The reason is held as a worker machine
holds it (The Socket, `"CarryAsked"`), with the unit's name and this
machine's, before anything is asked. A quest is carried between a pair
of worker machines one session at a time, and the pair carries sixteen
quests' at once, whichever way round. A second ask of a quest whose
carry is out is `refused`, saying that the quest holds the turn, since
when, that it is held an hour at most and when to ask again; a
seventeenth quest's is `refused`, saying which quest holds the oldest
turn, since when, that sixteen are a pair's most and when to ask again.
Both open with the hypha that holds the turn, and the log says that
ask: at most one line for each ask
refused, fewer where the words repeat inside the 256 lines the node
keeps. A pair's most is said before anything is waited for. Before
a hypha's own turn refuses its second ask, where the machine asked
the turn's carry answered that its node carries it on, the node
asks that machine once how the sessions it carried on stand
(`StandsOn`, above), over the link that reaches it now and waiting
thirty seconds at the most. A `carry` that machine says of one of
them, to the machine the turn's carry goes to, lets the turn go:
the log says whose word did, and the ask is made as any is. The
word is taken unproved, and gains its sayer only that it is asked
the carry again, which it judges by its own rules. Its node kept
the order
before it answered, so the `carry` it says after is of that order
or a later one. Where that machine can't be asked, answers nothing
in time or says no such `carry`, the refusal stands, said once that
ask has ended; a turn whose carry that machine never answered, and
one this node carries on itself, is let go by no such word, and
its second ask is refused at once.
It gives no machine the quest. Where it shares quests, a
`to` given the quest here neither to write nor as a seat, as its
gifts read then, is `refused` before any worker machine is asked, since
what a session wrote of the quest there wouldn't come here; the refusal
names the `mycelium share` that gives a seat, as a person's to give,
where the quest asked is a quest's id and `to` a name a machine may be
given a quest by, and otherwise says who is told. `to` is dialled again
where its link was let rest, as by any carry that names it. The node
then asks the machine the seat runs on once, over its link, a `Carry`
said with `asked` and `checked` false (A Link), and answers
`carried` with what the machine's node answered once its seat was told,
or `refused` with why it wasn't. A worker machine carries only to one
beside it that its maker said was given the quest, and its refusal
says the quest was never given there. This node runs no step, keeps
no line of the carry, the machine's own being the record, and asks
nothing again by itself (RETRIES.md). The turn goes at once where
the machine refuses, answers anything else or was never asked, and
otherwise once this node sees a session of the quest living on `to`,
or living on the machine it left after seeing none of the quest there
but ended ones, or living on the machine it would leave and saying in
its presence (`carry`) that it refused a carry to `to` since another
time than it said as the turn was taken, which the log says; an hour
at most. A session whose machine is out of reach is none of these, and
one whose `carry` says no `since` lets no turn go by what it says.
The turn is held in memory, so a node started again holds none.
Where a window here is joined to the session nothing is
refused: the answer holds `"window": "a window is joined to it"`,
and the log says the same. The log says each ask made of a worker
machine for a program and how it ended, naming the unit: a carry and an
ask unanswered each time, every other ending once for the same words, of
which the node holds 256 before it forgets them all.
Said with `stands` too, a whole number of seconds from 1 to 3600,
the order the machine's node tells its sessions stands that long
through a refusal: each is told until when, a session that refuses
keeps the order and goes once nothing holds it, and the node that
carries it on waits the refusal out (The Socket, `"CarryAsked"`).
The count goes in the frame as said, and the answer holds
`standsUntil`, the time the machine's node told. A count of 0 or
past 3600 is `refused` before any machine is asked, naming this
machine and the count that works; a `stands` that is no whole
number is read as unsaid, and so is one said with no `why`. A
machine's node from before this drops the count: its answer holds
no `standsUntil`, and a refusal spends the order. The quest's turn
goes as any carry's does, so it goes as the session says in its
presence that it refused, and a pair may then carry the sessions of
more quests at once than it holds turns for, as orders that stand
are taken up.
A `carry-withdrawn` with `quest` and `to` takes back the order a
program's `carry` of `quest` to `to` left standing, where the
machine is to keep its sessions after all. Who asks and between which
machines is judged as of a `carry` said with `why`, but it says no
reason, holds no turn and waits for none: the node asks the
machine the quest's sessions run on once, a `Carry` whose `asked`
says an empty `why` and `withdrawn` true (A Link), and answers
`carried` with what that machine's node answered: `step`
`withdrawn` and, as `sessions`, the address of each session told,
none where none of the quest runs there. An asker whose control
group names no agents' unit is `refused`, and nothing is carried
for it: `MACHINE takes back only a carry that a program in an
agents' unit asked, and this asker runs in none: nothing was
carried and nothing taken back`. Where the machine asked runs a
node from before this, that node refuses the frame as a carry that
says no reason, with no session told, and this node answers
`refused`: `MACHINE's node is from before a carry's taking back, so
nothing was taken back there: an order it took is spent as its
session answers it`. A node from before this answers
`carry-withdrawn` as an ask it doesn't answer, and carries nothing.
A `recall` searches what sessions wrote, and only the person's own
login may ask it: one an agent's process asks is `refused`, as a
`carry` is, and so is one from a process a session claims or a
fence marks, as of a cell's tray, since such a process may stand
in the person's own unit. The asking process must be told from any
that took its number since the node took its connection up; a
number taken again before then is read as the asker's. A connection
whose asker's start the node didn't read then is `refused` each
recall once it is judged the person's own, an agent's process there
being refused as an agent's. The refusal says so and to connect
again: the process had gone, or the node's own read failed, which
its log says with the error as the connection is taken up, once an
hour for each socket and error with how many more went unsaid; a
node still short of files reads the next no better. A process's
name fails no such read, whatever bytes it holds. A Mac's kernel
tells no start of a process. There the node reads the number the
kernel gave that process alone, as it takes the connection up and
again once the asker is judged, and holds the asker to it as to a
start. The process keeps that number through each program it takes
up, and no other bears it while the machine runs. Where a kernel
tells neither, the process's number is taken at its word. Where
a listing tells a machine's processes, as on a Mac, no fence's mark
is read, so a process an agent left behind, below no pi and claimed
by no session, is told from the person's only by the job it runs
in (The Socket), and is answered as the person is where the kernel
tells no job of the node's own process, as its `carry` is; and a
listing that told nothing refuses the person's own login
too, as of a `carry`, the refusal saying so and that asking again
mends it where the listing that failed is the one read for a
session's claim. `sessions` names 1 to 64 of them, each once, as
`{"id", "all", "any"}`: an `id` of letters, digits, `-` and `_`,
96 at most, and the words a line found holds
every one of (`all`) or one of (`any`), 1 to 8 a session together,
each a printable line of 1 to 64 characters. `most` is how
many lines it asks of each session, 1 to 20, and 20 unsaid;
`within` is how long it waits for one machine's reader, 1 to 30000
milliseconds, and 10000 unsaid. An ask past one of these is
`refused`, saying which, before anything is run. The node reads no
log itself. It hands the ask, as it read it, on the input of the
reader a node given `--recalls-with JSON` runs, the words of a
command, and takes the first line that reader prints, where it
then ends well, what it prints past that line
dropped unread, as `{"recalled": [{"id", "lines",
"older"}]}`: `lines` at most `most`, each `{"entry", "nth", "who",
"text"}` with `entry` an id as a session's is, `nth` a count, `who`
`person` or `model`, and `text` one printable line of 400
characters at most; `older` how many older lines hold the words,
or `more`. A printable line holds no control character, a tab
among them, and no separator of lines or paragraphs; a session
with a line that is none is out of that shape whole. Of a line
those four fields are kept. The answer
carries `recalled`, those sessions in the order asked, and `unread`,
the id of each other session asked: one the record shows on
another machine, which no link carries a recall to yet; one its
reader left out or answered out of that shape; and each session
where the node was given no reader, or its reader can't be
started, ends badly, prints no answer, or has not both printed one
and ended within `within`, when it is ended. A machine's answer holds a
mebibyte of text at most: the session whose lines would pass it
keeps those that fit and says `more`, and each session after it is
`unread`. Beside `unread` the answer carries `unread_why`, an object,
empty where none is unread, from the id of each session unread to
why it is: one of these lines, the first of them that holds.
`not on this machine`; `no reader here`; `not in time`, of a reader
ended as `within` ran out; `its reader answered nothing`, of one
that failed any other way; `left out by its reader`;
`its answer was out of shape`; `past a mebibyte of text`. Each is a
line of the node's own, 96 characters at most, and never a word a
reader or an asker wrote. A node from before the field says no
`unread_why`, so its caller tells it from one that says why. The
node keeps nothing of a recall or of its answer, and
its log says that a reader answered nothing and how it failed,
with no word asked for, session named or line found. A daemon that
is no machine's node refuses a `recall` as `refused`, and a node
from before the word answers `unknown-ask`, so a caller tells
either from a search that found nothing.

The end of a link asks its machine's node a recall for the machine
at the link's other end as `{"Recall": {"from", "asked", "proven",
"made"}}` on the node's own socket. `asked` is a `recall`'s
`sessions`, `most` and `within`, held to the same bounds by the node
that answers it; `proven` and `made` are that end's words of `from`,
as of a start it relays, each left out where it does not hold. The
request proves nothing of who asks, so a node answers it only where
it keeps which machine made it and would take a start the same
asker relayed in those words as that maker's, and where it reads
for itself, whether a person works there or none, that `from` made
it: its record of its maker names `from`, that record was laid as
the machine was made and not kept on the first word of an end that
said so, and what the machine declares was read as a worker's.
Every other is refused in one line,
`only the machine that made this one is answered what its sessions wrote`,
before any reader is run: a worker machine beside it, a link no key
proved, a session's process that says a link's words, a machine the node
doesn't read so as its maker whatever its link's end says of it, and
each asker on a machine that keeps no maker, as one that declares
itself no worker keeps none whatever its record names. The person's
own machine is such a one, so no worker machine is answered what the
sessions of the machine that made it wrote. Where the node reads when a
process began, the asker of a recall answered so must also be told
from any process that took its number since the node took its
connection up, as the person's own `recall`'s must, and one that
can't be is refused before any reader is run: in that recall's words
for it, or, where no person works and it couldn't be as the asker
was judged, in the one line above, since such a one speaks for no
link there. On a Mac the kernel's own number for the process stands
in a start's place, as for that recall; where the node reads
neither and a person works, the process's number is taken at its
word.
It is answered
`{"Recalled": {"recalled", "unread", "unread_why"}}` by this machine's
reader alone, in the shape and
within the mebibyte of a `recall`'s answer: a session the record
shows on another machine is `unread` there, and the node asks no
machine on. A node reads four such recalls at once and refuses a
fifth at once, as
`four recalls asked over links are being read here already`,
holding none to wait. Its log says once while it runs that the
machine named was answered and once that an asker was refused, with
no word asked for, session named or line found; and of a machine it
doesn't read as its maker it says once what it read, the name its
record holds among it. No frame of a link
bears a recall yet, so no end asks this of its node: a session on
another machine is `unread` still.

A session's entries are said as data. They are the lines of the log
it writes, and the person's own login asks them of this machine's
node as `{"Entries": {"session", "after"}}` on its socket: `session`
the session's id and `after`, where it is said, the id of an entry
to read on from, each an `id` as a recall's is; an ask may say
`follow` besides, as written below. The asker is judged
as a recall's is, and the person's own login is answered any
session's. Any other asker is answered only where the node proves
it a session, as it proves which session reads a cell's tray
(Receptors): by its own process, by the spawner its host said for
it, or, as its host's own child where the node takes the host's
word, by the session it names among those the host proves. A host
may start a command its agent chose the same way, so a session a
host runs may be read what another session of that host started.
An asker the node proves no session for is refused as
`this asker, judged a strictly fenced agent, can't read a session's
entries: the person's own login reads any session's, a session reads
any this node keeps, or only those it started where it is strictly
fenced, and no session is proved to ask here: WHY`, the fence as the
node judged it, and WHY what kept a session from being proved. What
a session is answered goes by the fence the node judges it to run in,
as it judges who asks a run. A session judged unfenced or in the
agent fence is answered the entries of any session this node keeps:
one its record lists, running or ended, or one its record of holds
saw begin here, whoever started it, the person among them, and its
own. The person's sessions of a realm are one network's, and a cell
that reads no other's talk can judge none of its work. Nothing is
read of the book of starts or of which hold a session began in, so
it is so too where sessions run as the node's own account, and of a
session not a minute old. A reader reads a log by its id alone,
whatever realm wrote it, so an id this node keeps no session of is
refused as `session ASKER reads none of session SESSION's entries:
MACHINE's node keeps no session of that id; ask its hypha for them`.
A session judged strictly fenced, as one whose fence the node can't
tell is, is answered the entries of a session it started, and of no
other. One the record shows on no other machine
is judged as an `EntriesAs` is judged, written below, with this
node's own sockets for the machine that asks: the book must say
that session asked the start here, and it is refused in the same
lines. One the record shows on another machine is asked of that
machine saying which session asks, and that it runs looser than
strictly fenced where this node judged it so (A Link). That
machine's node judges it: said looser over a link that proved
its machine, by a key or by that node's own dial (A Link, frame
33), it is read a session that node keeps on a quest of its realm
whose documents it sends, and else what the book there says it
started (`EntriesAs`, below). What that node
refuses with is said after
`that session runs on MACHINE: `. A session's asks take none of
the person's turns. Each session has two reads answered at once
and four follows, whichever machine's reader answers them, and
its next is refused at once as
`session ASKER has 2 asks for a session's entries being answered
here already, the most one session has at once: ask again once one
has ended`, or as
`session ASKER has 4 asks to follow a session's entries being
answered here already, the most one session has at once: ask
without following, and follow again once one has ended`. Those
this machine's reader answers take a turn of four reads and eight
follows that all sessions here share besides, and the next is
refused at once as
`4 asks by sessions for a session's entries are being answered
here already, the most at once: ask again once one has ended`, or
as `8 asks by sessions to follow a session's entries are being
answered here already, the most at once: ask without following,
and follow again once one has ended`. A session here is judged
before it takes a turn, so an ask the judge refuses is never told
to ask again, and a follow a session asks never stands. An ask that
names what is no such `id` is refused before any reader is run. A
session the record shows on no other machine is read by this
machine's reader, and a node started with no reader refuses an ask
for such a session, where it refused it for neither of those, as
`this machine's node was given no reader of entries (--entries-with)`.
A session the record shows on another machine is asked of that
machine, as written below.
The node reads no log. It runs the machine's reader, the words its
start names as `--entries-with JSON`, hands it `{"session", "after"}`,
and `"follow": true` beside them where the ask follows,
as one line on its input, which it holds open, and sends on each
line the reader prints as it comes. It answers
`{"Entering": {"machine"}}`, this machine's name, and then a line
each of `{"Out": BYTES}`, the base64 of 65536 bytes at most of what
the reader printed, each written before the next is taken and four
waiting at most, so an asker that reads slowly slows the reader.
One line ends the answer: `"Ended"`, the reader ended well;
`{"Cut": {"after", "why"}}`, the node ended it at a bound of its
own; or `{"Failed": WHY}`: the reader didn't start or was started
unheard, what it said or how it ended couldn't be read, it ended
badly, it printed a line past 68157440 bytes, it reached a bound
before the node had sent an entry whole, where the ask follows
nothing (one that follows is cut there, as written below), or its
end went unsaid.
The node holds one line of the
reader's at a time and reads of it only `entry.id`, where that is
such an `id`, to know the last entry it sent whole. It ends the
reader at the first entry it has sent whole by which the reader's
lines, those that are no entry among them, come to 33554432 bytes
or more, or once it has answered for 300 seconds,
but for a follow that stands, as written below,
and its `Cut` says as `after` the id of the last entry it sent
whole and a `why` that ends `ask again after this entry`, but of a
page before an entry, whose `why` ends as written below. Before a
`Cut` or a `Failed`, and where the node hangs up with no last
line, what was sent after the last line break is no line and is
dropped by its asker. A node answers 4 such asks at once
and refuses the next at once, as
`4 asks for a session's entries are being answered here already, the
most at once: ask again once one has ended`,
holding none to wait: the node paces no asker, so one that asks
again paces itself. An asker that hangs up, or says anything more,
ends the reader, which is killed with all it started in its process
group however the answer ends. An asker that has not taken its
answer's end 30 seconds past those 300 is hung up on, within a
line where one was being written, so the turn it held is
another's: it asks again after the last entry it read whole.
The node asks no reader again and
keeps nothing of an ask or of what was said; its log says
`a reader of entries failed: WHY` where one did, with no session
named, no line said and no word of the reader's: of a reader that
ended badly the log's WHY says how it ended, by its status or the
signal that ended it, and the `Failed` says the same and then,
after `: `, the last line that holds anything of what the reader
wrote on its error stream, where it wrote any: that line's last
256 bytes, after `...` where the line was longer. So a reader's
own words, which may name a session or quote an entry, reach its
asker and no log. What the reader started may hold
that stream open, or write on it without end, so the node waits
for its end no longer than 1
second past the reader's own, and says the `Failed` then with what
the stream held.
A node that stops as it answers closes the
connection with no last line, and its asker asks again after the
last entry it read whole. A node from before this word reads no
such request and answers the error it has for a line it can't
read. `mycelium entries SESSION` asks it, with `--after ID` for
what follows an entry, and prints what the reader said as it is,
a whole line at a time; what follows the last line break it
prints where the node says the answer ended, and not where the
answer ends short. It ends 0 where the node says the answer
ended; 75 where the node cut it after an entry, saying that entry
and why on its error stream; and 1, saying why there, where the
node refuses, says the answer failed, hung up before its answer
ended, or is from before this word, which it says to restart. A
link's end answers the frame that asks its machine's entries (frame
33).

A session the record shows on another machine is read by that
machine's reader. The node asks it over the link that reaches that
machine, whichever of the two dialled it (frame 33; of a link that
machine dialled, The Socket's `Carry`), and that machine's node
judges the ask as one made for this machine (`EntriesFor`, below).
The answer opens
`{"Entering": {"machine"}}` naming that machine, written once its
end of the link has taken the ask to send, and then what that
machine says is written on as it comes, to the same last line. A
refusal by that machine's end or its node is so a `Failed` naming
it, after `Entering`; a link that drops before the last line ends
the answer as
`{"Failed": "the link to MACHINE dropped before the entries ended"}`,
or, of a link that machine dialled whose process here went with
it, as the `Failed` that says the entries were let go (The Socket's
`Carry`).
Where the ask can't be sent the node refuses it, with no
`Entering`, as `that session runs on MACHINE: WHY`, WHY what any
ask of that link is told. It is `no link reaches MACHINE now`
where none does;
`MACHINE's mycelium is too old to say a session's entries` of an
end whose hello lacks the word;
`MACHINE's link here is too old to carry a session's entries` of a
link that machine dialled whose process here doesn't say `entries`
as it connects; and `MACHINE didn't answer within 30s` or
`the link to MACHINE dropped before it answered` where the link's
end took no ask in that time or went first. Such an ask holds one
of the node's 4 turns from before it is sent until its answer is
let go, and is refused in the same words while none is free. That
machine's end of the link answers 2 that don't follow over one
link at once, and a third is refused there, which its asker hears
as a `Failed` after `Entering`. That
machine's node ends its reader at its own bounds, as above; this
node hangs up on its asker 330 seconds after the ask was taken to
send where the answer hasn't ended by then; and an asker that
hangs up, or says anything more, has the ask let go over the link,
which ends that machine's reader. The node asks no machine again.

An ask for entries may follow. It says `"follow": true`, left out
where it follows nothing, as
`{"Entries": {"session", "after", "follow"}}`, and is judged,
refused and answered as any ask for entries is. The node hands the
reader the word as the ask said it, and the reader is what stays:
one that knows the word says what the log holds and then each entry
as it is written, and doesn't end of itself. While the node that
runs the reader
has sent nothing for 15 seconds under a follow it says `"Quiet"`,
a line that ends nothing, and says it again each 15 seconds in
which it sends nothing; an ask that follows nothing is never said
it. A follow is answered under the bounds any ask has, the bytes
and, but where it stands, the seconds above, so it is one answer
among many: its `Cut`
says as `after` the last entry sent whole, or, where none was, the
entry the ask named; and where the ask named none either, its
`Cut` has no `after` and a `why` that ends `ask again`, which asks
the whole again. A follow so never ends as a `Failed` for having
been sent no entry, and the node's log says nothing of it. Its
asker asks again as the `Cut` says, following still; no node asks
again for it.
A follow stands where it is asked as `Entries` of the node whose
own machine's reader reads the session: no clock ends it, and its
reader, the one it began with, is ended only at the bytes above,
as its asker goes, or once its session is carried to another
machine. Such an asker takes each line the node
writes it within 30 seconds: one that has not is hung up on,
within that line and with no last line, so the turn it held is
another's, and asks again after the last entry it read whole. The
node's log says so once, naming that asker by what it asked
alone, as
`a follow of session SESSION, asked after entry AFTER, was hung up
on: its asker took no line within 30 seconds`,
with `no entry` for `entry AFTER` where the ask named none.
A node knows a line untaken only as its own write of it waits, so
it asks its end of a connection a follow stands on to hold 256
bytes unsent at the most: Linux gives it 4608, which takes 6
lines of `"Quiet"`, so an asker that reads nothing of a session
at rest is hung up on 135 seconds after it read last.
Each time the node has said `"Quiet"` to a follow that stands it
asks its record where the session runs, and where that is another
machine now it ends the reader and the
follow with a `Cut`, its `after` as written above, whose `why` is
`that session runs on MACHINE now: ask again after this entry`,
or `that session runs on MACHINE now: ask again` where it has no
`after`. That `Cut` so comes only after a `"Quiet"` in the same
answer. The asker that asks again as that `Cut` says is asked of
MACHINE, as any ask for a session the record shows on another
machine is. A
follow made over a link never stands, whichever node asks it.
Follows take turns of their own: a node answers 8 at once
beside those 4, and refuses the next at once, as
`8 asks to follow a session's entries are being answered here
already, the most at once: ask without following, and follow again
once one has ended`,
holding none to wait. An asker so refused asks without the word,
which is answered as any ask is, and doesn't ask to follow again at
once. A follow of a session the record shows on another machine
takes one of these 8 from before it is sent until its answer is
let go, and is one of the 8 follows that machine's end answers
over one link, apart from the 2 it answers of the rest; an end
from before that count answers it as one of its 2, follows and
the rest together. A node or a reader from
before the word reads none of it and answers as it answers any
ask, so under a follow `"Ended"` says the entries were NOT
followed: it is the only sign such a node gives, and its asker
reads on by asking again after the last entry it read whole, at a
pace of its own and never at once: asked again as each answer
ends, such a node would run a reader for each ask, one after
another.

`mycelium entries SESSION --follow` asks to follow, and where the
node cut its answer it asks again itself, on a connection of its
own, following still, by what the node said: after the entry the
`Cut` names, where that isn't the one it
asked after and that answer held a whole line, which it printed;
and the same again where the node said `"Quiet"` in that answer,
no line was cut short, and the answer ended no sooner than 15
seconds after its ask, the time a node sends a follow nothing
before it says so. A `Cut` that is neither
ends it 75, saying on its error stream the entry named, or that
none was, and why. It ends 0 where the node says the answer
ended, saying there that the entries were not followed, and 0,
saying nothing, once what it prints to has closed, which it
learns as it prints and, by a look, as the node says `"Quiet"`;
where the node
refuses, says the answer failed or hangs up it ends 1, as without
the word. It asks again nowhere else (RETRIES.md §15).

An ask for entries may be for a page: a long log read from its end
back, so its asker shows the newest before it holds the rest. It
says `"last": N`, a count from 1 to 2000, for only that many of the
last entries the ask would be said, and may say `"before": ID`
beside it, an `id` as `after` is, for only what was written before
that entry: the page before one that began with it. Any ask may say
`"lean": true`, for each entry in the reader's lighter form. Each
is left out where it isn't said, as
`{"Entries": {"session", "after", "follow", "last", "before",
"lean"}}`.
The node answers none of the three itself. It hands the reader each as
the ask said it, on the one line, beside `session`, `after` and
`follow`, and the reader is what counts, bounds and lightens: the
entries it prints of a page, and what it says of the entries
earlier than a page, are its own lines, sent on as any are. The
node says nothing of whether a page was read as one: a reader that
pages may say so in a line of its own that names no entry, before
every other, and the node sends that line on first and as it is,
as it does any line. What such a line holds, and what an asker
reads of a page where none is said, are the reader's to say. The
node holds a page to its shape before any reader is run, and each
refusal ends with the command that asks for the page the ask could
have meant, as it is typed, every word of it mended at once: a
count out of range, or none beside a `before`, made the most; no
`follow` and no `after` beside a `before`; and `ID` where a name
was no `id`, or opens with `-` and so would be read as a flag. It
names the realm it is said in after `--realm`: a node says its own,
and the command the one it was asked in. The command's `--after`,
`--last`, `--before`, `--follow` and `--lean` are the ask's words
of those names. Of a realm `REALM`, a session `SESSION` and an
entry `ID`, it
refuses a `last` out of that range as
``an ask for the last of a session's entries says how many, from 1
to 2000: the most is `mycelium --realm REALM entries SESSION
--last 2000` ``;
a `before` that is no such `id` as
``the entry to read before is named by its id, of letters,
digits, - and _, 96 at most: where ID stands, say the id a reader
said of an entry, in `mycelium --realm REALM entries SESSION
--last 50 --before ID` ``;
a `before` with no `last`, which would ask for all a log held
before it, as
``an ask for the entries before one says how many of the last it
wants, from 1 to 2000: the most is `mycelium --realm REALM entries
SESSION --last 2000 --before ID` ``;
a `before` in an ask that follows, as
``an ask for the entries before one follows nothing: what is
written next comes after it; that page, unfollowed, is `mycelium
--realm REALM entries SESSION --last 50 --before ID` ``;
and a `before` beside an `after`, as
``an ask for the entries before one reads on after none: its page
is counted back from that one; that page, read on after none, is
`mycelium --realm REALM entries SESSION --last 50 --before ID` ``.
An `after` that is no such `id`, in an ask that names no `before`,
is refused as a `before` is, by its own name, the command keeping
the ask's `follow` and `lean`, and its `last` or, where that is out
of range, the most: of an `after` alone, `mycelium --realm REALM
entries SESSION --after ID`; beside a `before` it is held to no
`id`, since such an ask is refused whatever its `after` names.
A `last` that is a number below 0 or past 4294967295,
however it is written, is refused in the range's words, as any
count out of it is; one that is no number, one past what a 64-bit
floating number holds, or one from 0 to 4294967295 written as
anything but that whole number's digits, with a fraction, an
exponent or a sign, makes the line one the node can't read,
answered as any such line is and not in those words. A page is
answered under
the bounds any ask has, takes the turn its ask would take without
the three, and its `Cut` names the last entry sent whole, as any
does. A page before an entry that is cut can't be asked on as it
was, since `after` beside `before` is refused, so its `why` ends
with the command that reads on after that entry, with no `before`
and no `last`, and `--lean` where the ask said `lean`, as
``a page before an entry is asked on after none, so read on past
this entry, and past where the page was to end, with `mycelium
--realm REALM entries SESSION --after ID` ``;
its asker stops at the entry it named. A node, a link's end or
a reader from before the three reads none of them and answers the
ask without them, the whole log or all that follows `after`, from
its start and under the bounds any ask has. So its asker is said
what it didn't ask for, reaches the page it asked for only by
asking on at each `Cut`, is told by nothing that its page went
unread, and bounds what it keeps itself.
`mycelium entries SESSION --last N` asks for a page, with
`--before ID` and `--lean` for those words. It holds what it was
typed to an ask's shape itself, before it asks a node: it refuses
as a node would, in a node's words, and ends 64. A count it reads
as no whole number from 0 to 4294967295 it refuses before that, in
its own words, ending 64 too. With `--follow` it asks
again at a `Cut` as written above, and after an entry the `Cut`
names it asks without `last`, so all that follows that entry is
said. After an answer said quiet that named no entry past the one
asked after it asks the same again, its `last` with it, whether
that answer held a whole line or none: a reader only slower than
the node's quiet is asked for its page again and never for the
whole log, and what the count then leaves out is only what the log
gained past it while no answer read it.

The end of a link asks its machine's node a session's entries for
the machine at the link's other end as `{"EntriesFor": {"from",
"asked", "proven", "made"}}` on the node's own socket. `asked` is an
`Entries`' `session`, `after` and `follow`, and a page's `last`,
`before` and `lean`, each held to an ask's shape by the node that
answers it, whatever the node that asked read of it; `proven` and
`made` are that end's words of `from`, as
of a recall it asks for that machine. The asker is judged as that
recall's is, held to the process that connected as that recall's
is, and refused in that recall's lines before any reader is run:
the node answers only the machine it reads for itself as its maker,
whether a person works there or none, so no worker machine is said what
the sessions of the machine that made it wrote, nor a worker machine
beside it's. It is answered as `Entries` is, by this machine's reader
alone, in the same lines, within the same bounds and hung up on at the
same time, and a follow asked so never stands.
A session the record shows on another machine is refused as
`that session runs on MACHINE: a node asked over a link says the
entries of its own machine's sessions alone`,
and the node asks no machine on. Of such asks made over links a node
answers 4 at once, turns of their own that take none from its own
machine's askers, and refuses the next at once, as
`4 asks for a session's entries made over links are being answered
here already, the most at once: ask again once one has ended`,
holding none to wait. Of those that follow it answers 8 at once,
turns apart again, and refuses the next at once, as
`8 asks to follow a session's entries made over links are being
answered here already, the most at once: ask without following, and
follow again once one has ended`.
Its log says once while it runs that the
machine named was answered and once that an asker was refused, each
line opening `entries:`. What it read where a machine named wasn't
read as its maker it says once for each thing read: in a line
opening `entries:` where a person works, and where none does in the
line a recall asked over a link has there too, said once between
them. None names a session. A
node from before this word answers the error it has for a line it
can't read. The end of a link asks it of its node for each `Entries`
frame it hands on that names no asker (frame 33).

The end of a link asks its machine's node a session's entries for a
session on the machine at the link's other end as `{"EntriesAs":
{"from", "asker", "asked", "proven", "made", "looser"}}`:
`EntriesFor`'s words, `asker`, the id of the session that asks, 1
to 64 lowercase letters, digits and `-`, and `looser`, said `true`
or left out, the word of `from`'s node that it judged that session
to run looser than strictly fenced. It is an ask of its own and
no key of
`EntriesFor`, which a node answers as the person's: left out, said
twice or in any other shape, `asker` makes the line no request, and
a node from before the ask answers the error it has for a line it
can't read, so where the word is lost nothing is answered as the
person. The request proves nothing of who asks: a node judges
`asker` only with the machine the link proved, `from` and `proven`,
and never by itself. The node holds `asked` to an ask's shape,
refused in that shape's words. An ask said `looser` is then
judged as a session of this machine that runs looser than
strictly fenced is (`Entries`, above): the person's sessions of a
realm are one network's on whichever of his machines they run, so
it is read the entries of a session this node keeps, whoever
started it and whichever machine made which, by this machine's
reader, and an id the node keeps no session of is refused as
`session ASKER reads none of session SESSION's entries: MACHINE's
node keeps no session of that id; ask its hypha for them`. The
realm is the bound of such a read: a session a node keeps is of
that node's realm, on a quest or on none, and is read by any
session of that realm on any machine. Only a session whose quest
says it is none of this realm's stays: the quest's README says a
realm that is not this node's, or the quest is one whose
documents this node keeps home (`documents: home`, One Document
of a Quest). The realm is read to the letter: what follows
`realm:` on any line that begins so, in a front matter that
opens on the README's first line, closed or not, and a line that
says this node's realm quoted, with a note after it or with
nothing after the key is read as another's. A README that says
the key on no such line, one that can't be read, a quest the
store holds none of, a session on no quest, one the record
doesn't list and a node that keeps no store of quests each say
nothing against, and the session is read. So a session begun
with no realm named, which presents to its machine's first
realm, is read across that realm though it be a person's own,
until it is on a quest that names another realm or keeps its
documents home. One that stays is refused as `MACHINE's node
gives ASKER none of SESSION's entries: its quest names another
realm or keeps its documents home; ask a session of that quest`,
one line for both so that an asker learns nothing of which, 227
characters where both ids are the 36 a harness makes and the
machine's name is 34, and such a session is read on its own
machine alone. A node from before this refuses it so still,
and with it every session its quest doesn't show to be its
realm's work, in that node's own words. Which it was is kept
on this machine and never sent: each answer of that judge is one
JSON line of its day's file, `<date>.jsonl` by the day at UTC, in
the folder `leaves` beside `carries.jsonl`, saying `at`, the
`road` (`entries` for this one, `carry` for a session carried off
the machine: Carrying a Quest; `typed-line` for a message that
bears a line the person typed, and `run` for a run sent on to
another machine, which names an empty `session` where no session
is proved to ask it: The Socket), the `session` by its id and the
`answer`, `may-leave` or why its words stayed:
`no-quest`, `no-store`, `not-shown` or `kept-home`, and of the
road `entries` `another-realm` or `kept-home` alone. A line of the
road `typed-line` says the `message` too, by its id, is kept for
every message and not once a day, and names an empty `session`
where no session of the machine holds the message's sender's
name. What the judge answered of each such message this run of
the node is a record of the kind `leaves` too, keyed by the
message's id, saying `message`, that id, and `leaves`, true where
it may leave and false where it stays, and no word of the
message: the end of a link that runs apart from its node watches
the kind to keep those answers (The Socket). The node keeps 4,096
at most, the oldest let go first, and a record let go is one no
longer answered. A day's file is made its account's alone to
read. A line is kept, and said
in the node's log, once a day for each road, session and answer
by what this run of the node has said, so the sessions kept back
are counted by their ids, not by the lines; a day's file takes no
more past 1 MiB, which the log says once, and a day's is let go
after fourteen. One more `answer` is kept, `persons-word`: a
session the judge refused that was carried all the same because
the person's own login asked its carry with the key
`"though_unshown": true` (Carrying a Quest), a line for every
such carry and not once a day. The
word is another node's, so it is weighed only where the ask says
`proven` and the process that says so is a link's end, judged as
the process that says `made` of an `EntriesFor` is and held to the
one that connected: any other, a session that opens this socket
and writes a link's words among them, is refused `a session of
another machine is read what this machine's sessions wrote only
as a link whose key proved that machine says it asks: ask through
your own machine's node`, before
anything the node keeps is read, the log saying once `entries:
refused an asker that said a session of "FROM" runs looser than
strictly fenced:` and that line. `made` is not asked of it, and
the judge proves a process may speak as a link's end, not which
machine its link reaches: on a machine no person works on, any
process that may speak so is read this, whatever machine it
names as `from`. The
log says once `entries: a session of "FROM" that its node says
runs looser than strictly fenced is answered what this machine's
sessions wrote`. A node from before the word passes over the key
and judges the ask as one not said so. An ask not said `looser`,
as a strictly fenced session's is, the node judges by two things
of its own, neither of them a presence's word of which hold a session
names, since the session that asks is on another machine and this
judging is all that stands between it and the entries. The first is
the hold the session asked for began in, by the node's record of
which session each hold is for: it saw the session there within
fifteen minutes of when its id says it began, or the hold's command
names it, and a presence written under an older id moves nothing.
That record is kept only where sessions run as another account than
the node. The second is its book of starts, read for each start of
new work that landed on this machine as that hold; a start that
brought a session back into the hold says nothing of who began it.
A start relayed to this node over its maker's proven link keeps the
machine that relayed it and, where that machine's node said it, the
session that node proved asked it. Where the book holds such a
start, the pair of each one it holds is `from` and `asker`, and the
ask is its maker's as an `EntriesFor` must be, `proven` and `made`
and from the link's own end, this machine's reader reads the entries
as it does for `EntriesFor`, and the log says once that the machine
was answered. Such an ask takes a turn of four reads and eight
follows that asks by sessions have of their own, apart from those
of `EntriesFor`, so an agent's asks and the person's take none of
each other's; the next past them is refused at once as
`4 asks by sessions over links for a session's entries are being
answered here already, the most at once: ask again once one has
ended`, or as `8 asks by sessions over links to follow a session's
entries are being answered here already, the most at once: ask
without following, and follow again once one has ended`.
Every other ask is refused and runs no reader:
`session ASKER reads none of session SESSION's entries: MACHINE's
node saw it begin in no hold; ask its hypha for them` where that
record gives the session no hold, as on a machine that keeps none;
the same line with `node reads it as a host's conversation, which
no start began` where the session said last that a host runs it;
with `node keeps more than one session in its hold, begun by one
start` where that record gives the hold another session too, since
the book says who started a hold and never which session in it
that start began;
the same line with `book of starts says another asked its start`
where a start of that hold names another session, another machine,
or no machine, as one asked at this node does; with `book of starts
keeps no word of who started it` where the book holds no such start,
or one that says no session asked it and none that names another,
which is so of a start the person asked, of one relayed by a node
from before the word, and of one an agent's own relay brought, since
a node keeps who asked only of its maker's relay; and `EntriesFor`'s
one fixed line of an ask that names a pair the book keeps and isn't
its maker's. A session this node carried to the machine that asks
is read as the one that asked at this node: where the book says
another asked its start, the node reads its own record of carries
once, and where the newest carry it keeps of ASKER went from this
machine to `from`, named in any case, is kept as failed at no step,
and no session of that id runs here, the book is read again for
ASKER as one that asked at this node. So a cell carried to the
machine that made this one reads there what it started here, and
no more: a start another session asked stays another's, and the
ask must be its maker's still. Nothing the asker says is read for
it. A word left out is never a yes. MACHINE is its own
machine's name and SESSION the session asked for. The book answers
of a start for as long as it holds that start's line: within its
bound, and past it while the hold the start landed as lives. Which
session asks is as strong as the node that relayed the start: within
one account there a session's id is its presence's word. What this
leaves open here: a session not fifteen minutes old that runs in no
hold is given the one a presence under its id first names. A
session carried between two machines neither of which made the
other is refused as another's still, as is one that asked a start
from afar and was carried to the machine the start ran on. A
carry's line is kept as the carry is ordered, so a session that
refused its carry and ended here since reads as carried still, to
an ask made under its id from the machine the order named. A link
says `entries_as` as it connects where it carries such an ask, since
one older would hand it on as the person's; a link that doesn't say
is handed none.

Before the node asks another machine to carry the quest to its own,
it marks the quest's handover as taken from that machine, and names
`handover` among what the quest shares of its scratch where it
wasn't, making the folder where there is none. A handover named is
served to each end the quest's scratch is, to a worker but what A
Shared Quest keeps home of it, so before it names
one the node looks through it, and refuses the carry, asking
nothing, on a file whose name says it holds a secret or where that
can't be told (the look a carry's `share` step makes). The mark is
the ask's own: the end of a worker beside a machine takes nothing
by it. The end that made a
worker asks it for nothing of a quest's scratch but the gates',
lends' and outbox's files; while the mark stands and the quest is
that worker's to write, it also asks for and takes
the files under the worker's own folder of the quest's handover,
`handover/<machine>/`, as the worker says it holds them: never a
deletion, none of more than 512 MiB, none at a path longer than a
worker may write, and none that would leave the handover here past
what a scratch folder named for sharing may hold (A Shared Quest),
each refusal said in the node's log. So the done file an arrival
waits on reaches the machine the arrival starts on. What the
worker hands over so is taken wherever it differs from the copy
here, whatever version the worker says and whatever this machine
held of the file before, so one removed here that the worker still
holds is taken again while the mark stands. The mark is taken away
once the machine asked answers that it carried, whichever ask made
the mark. Where it answers otherwise, or never, the mark stands,
since its sessions may have been told and an arrival may wait on
those files yet, until a later carry back from that machine is
answered as carried or the quest is taken back from it, and opens
nothing once six hours have passed since it was last made, which
is longer than a carry runs. A mark that can't
be made refuses the carry before anything is asked where the
node's record holds that machine as a worker, and is only said in
the node's log for any other, whose handover crosses as the rest
of its quest does.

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
live. A served `landing` is listed, and a watch's first answer sent,
newest first by the time its own `at` says, since every record of a
file is heard as it is written; one whose `at` says no time is listed
by when it was heard. The node reads a source whole whenever a change
reaches its folder, as its program writes each file whole and renames
it into place; a file it removes takes its records with it, sent as
`gone`. A file or folder not there, not written yet or removed, holds
nothing, which is no trouble, and a folder not there is looked for
again each minute. A source it can't read, or one of a folder's files,
is a source `refused` in `health`, with why, while the records it could
read are still served. A kind the node holds itself, `session`,
`machine`, `message`, `team`, `network`, `formed`, `bidding`,
`arrangement`, `cell`,
`unanswered`, `said`,
`event`, `receptor`, `builder`, `carry`, `forage`, `murmur`, `woven`,
`wanted`, `hypha`, `leaves`, `gone`, `start` or `talked`, can't be
served, and a node told to serve one doesn't start.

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
own judgements, such as which quest holds a session, read every record.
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
