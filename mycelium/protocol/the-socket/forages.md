### Forages

A forage is a cell's own purpose, with the research, plans and reports
it keeps for it. The node serves one for each cell of this machine that
works on a quest, keyed by the cell's address and gone with the cell,
read from the machine's quest store. A quest's own record is its hypha
([Hyphae](hyphae.md#hyphae)), and nothing of a forage crosses a link: each node
serves its own cells', and a reader gathers them as `mycelium forage`
does.

| Field | What it is |
| --- | --- |
| `cell`, `session`, `machine` | the cell, by its address, its session's id, and the machine it runs on |
| `quest` | the quest its purpose is written in, by id |
| `purpose` | the first sentence of the quest's Summary in its own words, at most 280 characters, or null; left out where `borrows` is said |
| `status` | the quest's status, such as `active` |
| `documents` | each of its documents: `id`, `kind`, `title`, `stage`, and how many steps are `ticked` and `open` |
| `waits` | only when there are any, what the quest waits on its person for: `id`, `title`, `why`, `minutes`, `when`, whether it's `ready`, and when it was `raised` |
| `lineage` | `started_by`, the cell this node's book of starts names as its hold's starter or keeps as asking a start relayed here that began it, else the orchestrator its presence names; beside one, `started_by_from`, `book` when this node's book of starts holds that start, else `presence`; `split_from`, the cell its presence says it split from, kept only as an address; only when there are any, `split_into`, the cells its presence says it split into; and `parent`, the quest its own sits under |
| `doubles` | only when there are any, the other living sessions working on its quest now, of any machine, by id, the least first, as [Doubles](#doubles) says |
| `borrows` | only where another of its quest's living sessions holds it, that one's cell, by address, whose forage says the quest's `purpose` in its place |
| `serves`, `relies` | only when there are any, the needs its presence says it took from other cells, and handed them: each `cell`, by address, `need`, what it was about, and `since`, an ISO time. A `need` is drawn on one line and cleaned as `for` is, its joiners capped at three in a run alike, though it keeps any noncharacter and is trimmed only of whitespace, then cut to its first 280 characters and cleaned and trimmed again, so it ends in no space, no joiner or non-joiner left joining nothing and no Khmer coeng with no letter to subscript, cut or not; a need left with nothing then passes its join over |

The node works out `started_by` and `started_by_from` itself and never
takes either from a presence's `lineage`. It finds a session's start in
its book by the holder the session is held by, which it matches by the
pid or wake file the session's own presence names, or, for a hosted
session, by a holder whose command names its session or conversation
after `--session`, so `book` says the node started a session holding
that holder, not that the session is the one it started. `book` is
only the book of the node serving the forage. A start relayed from
another machine is counted toward its starter in the asking node's
book alone, and here `book` names the cell this node's book's line
keeps as asking it, as a held session's `started_by` does (The
Socket); of a relayed start whose line keeps none, it reads
`presence` or has no starter. Which of a quest's sessions holds its
purpose is judged by the starter the book counted a start toward,
never by a cell a line only keeps as asking. Of `split_into`,
`serves` and `relies`, an entry that names no cell by address, says
no need or dates it at no ISO time is passed over alone, and at most
64 of each are kept.

#### Doubles

Every cell is meant to have a purpose of its own. A second session
asked onto a quest a session extends is refused where it is asked
for (The Worker Socket, a sprout's `quest`), and where more than
one living session works on one quest all the same the node flags
it and ends none. A session lives while it runs, busy or idle, and
its presence
doesn't say it parked; one ended or parked is no double. Identity is
the session's id, so one id on two machines, as a carry's two places
are, is one cell moving and never a double. Each of the living cells
says the others' ids as `doubles`, on its forage and on its `cell`
record. A forage is served by its cell's own node alone, but the
`cell` record is made of every session a node holds, whatever machine
runs it, so home's node, which holds every session of the realm, says
every double in it. A line that draws a doubled session, as
`mycelium cells` and `mycelium networks` draw one, says in its
title's place what the session says it works on, where that is
neither its title nor what a double of its says; else its title
and, where its machine's node's book says a cell started it,
`TITLE · started by ADDRESS`, so the one the others were started
by reads bare. Only the line is drawn so: the record's `title` is
the session's own. The quest's `purpose` is said on one forage alone,
its holder's: of the living sessions, one that declares a subject,
else any, and of several the least by its machine and then its id.
Each other forage says the holder's cell as `borrows` in its place.
Each node judges by the sessions it holds, so a worker machine that
hears no worker machine beside it says fewer doubles than home, and two
nodes may name different holders: home's reading is the whole one. Both
fields move as presences do, with nothing asked of anyone. A reader from
before them passes them over, as it does any field it doesn't know, and
draws a forage that borrows as one whose quest says no purpose yet.

A quest's id names a folder in the store, so one that isn't a plain
name of letters, digits, `-` and `_` is read as nothing, and a file is
read only when it's a regular file, never through a link. A quest the
store holds no record of gives its cells no forage.

From the same record the node reads, for its feeding alone and served
on no forage, which outside changes a quest claims and which sessions
it lists as its own ([Feeding](receptors.md#feeding)): the sessions by
the README's `sessions` and by each machine's own file beside it,
`attachments/sessions-from-<machine>.json`, which a worker machine
writes in the README's place and which speaks only for a session on
that machine. A node from before this reads the README alone.

The purpose is the quest's own words, so the node passes over what
isn't. Template guidance, a paragraph or a line that is one span in
`_` or `*` italics, is no purpose, and the words after it are. A
sentence ends at `.`, `!` or `?` before a space, but not inside paired
double quotes, where it ends at the closing quote when anything but a
lower-case letter follows. The first sentence is the purpose, a quote
in it kept whole, since a quest often opens with its person's own ask.
A Summary of nothing but guidance gives a `purpose` of null, which
`mycelium forage` says as "Its hypha says no purpose yet." In the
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
about 5 KB a cell, made for each ask and never held.
