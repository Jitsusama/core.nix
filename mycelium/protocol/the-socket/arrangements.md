### Arrangements

An arrangement is what the person arranges with one author for one
repository of a host: that author's requests for their review there
are answered in their name, `post`, each goes, or `show`, each review
is done whole and held for one press of theirs. The node keeps one
for each author and repository, and posts nothing itself: an
arrangement is the person's say, kept for whatever answers a request
to read. No arrangement covers every repository but one root's list
declared ([What Root's List Declares](#what-roots-list-declares)).

A surface of theirs asks the node to keep one with
`{"Arrange": {"host", "author", "repository", "paths", "mode",
"state", "by", "surface"}}`, each field required and no other read:

| Field | What it is |
| --- | --- |
| `host` | the host the author asks on, by its name, such as `harbour.example`: 1 to 100 letters, each an ASCII letter that shows, the first no `-`, the last no dot |
| `author` | the author's login there: 1 to 100 such letters |
| `repository` | the one repository, as its host names it, such as `wren/oars`: 1 to 200 such letters |
| `paths` | the paths it is narrowed to, a list of 32 at the most, empty for the whole repository |
| `mode` | `post` or `show` |
| `state` | `stands`, or `ended` to end the one kept |
| `by` | what made it, in the surface's own word, such as `press`: 1 to 64 letters that show, the first no `-`, with no blank at either end |
| `surface` | which of the person's surfaces asks, as `"Sprout"`'s `surface` says one: a word of 1 to 32 lowercase letters |

A path is said from its repository's top, as `charts/tide`: 1 to 300
letters, in steps a slash parts, none of them empty, `.` or `..`,
none begun by `-` or `:`, and no letter that draws nothing. It
covers itself and what lies under it by whole steps, so `charts`
covers `charts/tide` and never `charts-old`; no letter in it stands for
any other. Whether a request falls under an arrangement's paths is
for whatever reads it to judge.

The ask names no person and no instant. The node writes `person` as
the word `person`, its realm having the one person, and `at` by its
own clock, or the
millisecond past the arrangement it holds for that author and
repository where that one says it was made later. It answers
`{"Arrangement": {"person", "host", "author", "repository", "paths",
"mode", "state", "by", "surface", "at"}}`, the arrangement as kept,
`at` as an RFC 3339 instant.

The node keeps one arrangement of the person with an author for a
repository of a host, and holds those three names blind to ASCII
case: `Wren/Oars` and `wren/oars` are one, kept as the newest write
said it. It is held to those names and never to the account behind
them: where a login is renamed the arrangement stays with the old
name, and covers whoever takes that name next until the person ends
it; and two logins a host tells apart by case alone are one here. An
arrangement is ended by an ask that says
`ended` of the same three; what else that ask says is kept with it
and covers nothing.

An arrangement is the person's proved say, so the node keeps one only
of an ask whose `surface` it proves, as it proves a sprout's
(`"Sprout"`'s `surface`, [The Socket](../the-socket.md#the-socket)).
Every other ask is refused, each refusal opening `no arrangement is
kept` where the ask was read, and nothing is kept:

- of an asker that isn't the person's own login, as any ask of theirs
  alone is refused, ending `so it can't arrange a post in their name:
  only the person's own login does`;
- `no arrangement is kept: the surface launcher isn't proved: WHY; an
  arrangement is kept only of a press at a surface this node proves`,
  WHY being why a sprout's word would be dropped;
- `no arrangement is kept: an arrangement names the surface that asks
  it in one word of lowercase letters, 32 at most`;
- ``no arrangement is kept: `host` is 1 to 100 letters``, and so for
  `author` and its 100, `repository` and its 200 and `by` and its 64;
- ``no arrangement is kept: `host` holds a letter no name on a host
  does; a name is ASCII letters that show``, and so for `author` and
  `repository`;
- ``no arrangement is kept: `host` begins with `-`, which a tool
  handed it reads as other than a name``, and so for `author`,
  `repository` and `by`;
- ``no arrangement is kept: `by` holds a letter that doesn't show``,
  or ``… `by` begins or ends with a blank``;
- ``no arrangement is kept: `host` ends with a dot``;
- ``no arrangement is kept: `paths` are 32 at the most``;
- ``no arrangement is kept: path 3 of `paths` is 1 to 300 letters``,
  the 3 being its place in the list, counted from 1;
- ``no arrangement is kept: path 3 of `paths` isn't said from its
  repository's top: a path is steps a slash parts, none of them
  empty, `.` or `..` and none begun by `-` or `:` ``;
- ``no arrangement is kept: path 3 of `paths` holds a letter that
  draws nothing``;
- `no arrangement is kept: 1024 are kept and none of them is ended;
  end one this node keeps, then ask again`;
- `no arrangement is kept: this node's file of arrangements couldn't
  be written (WHY), so what it held stands; ask again once it can
  be`, WHY being the system's own word for what failed;
- `no arrangement is kept: this node's file of arrangements couldn't
  be copied aside first (WHY), so what it held stands; ask again once
  it can be`, where the node's start left entries of the file out
  and the copy kept of them before the first write can't be made;
- `no arrangement is kept: this node couldn't read its file of
  arrangements when it started and has left it as it is; its log
  says why, and it keeps an arrangement once the file is put right
  and it starts again`.

A `mode` or a `state` that is no word of theirs is refused as any
ask that doesn't read is, by the socket's own words.

The node keeps its arrangements in `arrangements-<realm>.json` beside
`carries.jsonl`, written whole, flushed to the disk, renamed into
place and flushed once more under its name before the ask is
answered. Its folder is never flushed: that would empty each file
another writer renamed into it unflushed. An ask the file can't take is
refused and what the node held stands, in memory as in the file, so
what it answers as kept is what its next start reads. Where the file
can't be flushed under its name the arrangement is kept all the same
and the node's log says so; a power loss before the disk settles may
then bring back what stood there. An arrangement that stands never
lapses: it stands until the person ends it. At most 1024 are kept,
standing and ended together; a new one past that takes the place of
the one ended longest ago, and where none is ended it is refused. A
node whose file lists more as it starts keeps them and says so in
its log, and each one made then lets ended ones go until 1024 are
kept or none is ended. A
file that doesn't parse is moved aside as the node starts, as
`arrangements-<realm>.json.bad.<millis>`; one that can't be opened,
or moved, is left as it is and never written, and every ask is
refused until it is put right and the node starts again. An entry
that reads as no arrangement is left out by itself, and the log says
how many were and which, by their places in the list counted from 1:
an arrangement that can't be read whole covers nothing. So is one
that shares its three names with another the file lists that stands
in its place. The first write after a start that left any out drops
them, so the file as it stood is copied beside it first, as
`arrangements-<realm>.json.left-out.<millis>`. As it starts the node
also says in its log how many arrangements stand to post and for
which authors, the first 16 named, so one laid in the file by no
press shows there.

Of two arrangements for one author and repository the later `at`
stands. Of two made at the same instant the ended one stands, then
the one that holds more back, a `show` over a `post`, then the
narrowed one over the whole repository's, then the greater `by`,
`surface`, `paths` and names as said, by their bytes: whatever order
they reach a node in, it ends holding the same one. An ended one
stands as a record, which is how it holds off an earlier arrangement
that reaches the node after it; it does so only while it is kept,
and one let go at 1024 holds off nothing more.

A reader lists or watches the kind `arrangement`
([The Daemon Interface](the-daemon-interface.md#the-daemon-interface)):
one record for each arrangement kept, ended ones among them, the
arrangement's ten fields beside the interface's own, heard at `at`.
A record of one a link brought says `from` too, the machine that
told it, as the file does below; one made at this node says none.
`from` moves while a record stands, and `hello` names it so. A
reader built before it that refuses a field it doesn't know reads
such a record as no arrangement, the request held for the person.
A reader finds an author's by the `host`, `author` and `person`
fields, folding ASCII case, and parses no key; it posts under one
only where `state` is `stands` and `mode` is `post`. No record for an
author's repository, one that is ended, and a node that knows no
such kind, all read as no arrangement: the request is held for the
person. A session that has the worker socket alone lists and watches
the kind there, as here
([The Worker Socket](the-worker-socket.md#the-worker-socket)); a
strict one reads none.

A link's end hands its node an arrangement the machine at its other
end told it with `{"Arranged": {"from", "arrangement"}}`: `from` is
that machine, and `arrangement` the arrangement's ten fields as it
told them. It is answered `{"Arrangement": {…}}`, the arrangement the
node then holds for that author and repository: the one handed, with
`from`, where it stands over the one held by the order above,
written to the file first, and else the one held, which stays. The
node keeps the person and the `at` it was told with, and the machine
that told it, whatever `from` the arrangement told says itself: its
file lays that one out with `from` beside the arrangement's ten
fields, and one with no `from` was made at this node. A node built
before `from` reads such an entry as no arrangement and leaves it
out; it is told again as the link next opens.

The node takes it from whom it takes a bidding a link heard
([Biddings](biddings.md#biddings)): its own process, where it keeps
its links, and the end of its link with the machine its record says
made it. It refuses any other asker `no arrangement is kept: an
arrangement a link heard is handed this node only by a link's end in
its own process or the end of its link with the machine that made it,
never by another client of its socket`, its log saying so once a run.
It refuses, each opening `no arrangement is kept: `:

- one handed in a name that is no machine's, before it asks who hands
  it, the name never said back: `` `from` names no machine: a machine's
  name is 1 to 255 letters, digits, `-`, `_` and `@` ``;
- one that reads as no arrangement:
  `what "<from>" told reads as no arrangement (<why>)`, `<why>` shown
  by its first 140 letters, each that ends a line or draws nothing a
  blank, so the refusal whole is under 240 letters where the
  machine's name is 34 or fewer;
- one of another person: `what "<from>" told is "<person>"'s, and this
  node keeps its one person's alone`;
- one that says it was made more than 300 seconds past the node's
  clock, which kept would stand over every ending made after it where
  the clock is right, since none lapses: `it says it was made more
  than 300 seconds past this node's clock; set the clock of the
  machine it was made at, or this one's, and it is kept when told
  again`;
- one past the most with none ended: `1024 are kept and none of them
  is ended; end one this node keeps, and it is kept when told again`;
- one the file can't take, as an ask at the socket is refused.

A link's end asks it, of each arrangement the other end told that it
takes: an end the node keeps, and an end the other machine dialled
where that machine made this one. An end the node keeps tells the
other end each arrangement made at the node, an ended one as any (A
Link, frame 38): one a link brought is told to no machine, so an
arrangement goes one link from the node it was made at and no
further, and nothing a machine tells wakes a link. So what the person
arranges at the machine their worker machines are made from reaches
each one it dials and is kept there as that machine's, where each
session but a strict one reads it, and an ending made there reaches
them the same way. One made at a machine that dialled none of its
links reaches no other: an end the other machine dialled tells none
yet, and takes none from a machine beside its own. A worker machine's
node keeps none of its own asking: nothing an agent runs is a surface
the node proves.

#### What Root's List Declares

A node keeps one more kind of arrangement, made by no ask: what
root's list for its realm declares. The list is the file
`/etc/mycelium/arranged-<realm>.json`, which the machine's own
configuration lays and no session writes: a list of
`{"host", "author", "repository", "paths", "mode"}`, each field
required, read as an ask to arrange reads it, and no other read, as
`[{"host": "harbour.example", "author": "wren", "repository":
"wren/oars", "paths": [], "mode": "post"}]`. It holds 65536 bytes
and 256 entries at the most.

An entry's `repository` may be `*`, with `paths` empty: every
repository of its `host` for its `author`. The person's word may
name an author for any repository, and no list can name each one
there is, so the list alone says it. Such an arrangement is kept by
the key any is, its repository the one letter. The arrangement for
the one repository stands over it, standing or ended: a reader
takes that one where the node keeps one and the `*` one only where
it keeps none, so a press of theirs still ends one repository. An
entry that says `*` and names paths is no arrangement. A node or a
reader from before this reads `*` as one repository of that name,
which covers nothing.

The node reads it once, as it starts, unless another machine made
this one: a made machine reads no list of its own, since every
session there may be root, and its log says so where one lies
there. It is taken only where no
account but root can change what its way names, each folder on the
way and each link passed through root's and written by no other;
within the Nix store nothing is asked. No file declares nothing. One
that isn't root's so, one past its bounds and one that is no list
declare nothing too, and the log says why. An entry that reads as no
arrangement, or shares the key of one before it, is left out by
itself, and the log names it by its place in the list.

Each entry is kept as an arrangement of the person that stands, made
at this node: `by` is `declared`, `surface` is `root`, whose file it
is, since no surface was proved for it, and `at` is the start that
first read it.
A press and a declared one for the same author and repository are
one arrangement, and the press's stands: the list writes over nothing
a press made, standing or ended, here or at another machine, so the
person ends one author's by a press whatever the list says. One the
list still declares as it is held is left as it is, its `at` with
it; one it declares otherwise takes the place of the one held, later
than it. One a list declared here that a later list no longer names
is ended, at the start that read the later list, and no arrangement
made any other way is ended by a list.

It is told as any made here is: to each machine an end the node
keeps reaches, an ending as any. So a name added to the list on the
machine the person's worker machines are made from reaches each of
them when that node next starts, and a name taken out leaves each of
them the same way, with nothing restarted there.

Nothing else makes one, and the two refusals that hold that open
with the node's own machine. An ask to arrange whose `by` is
`declared` is refused, before its surface is proved, ``<machine>
keeps no arrangement: `by` says `declared`, which only root's list on
a machine makes; say what the person did, as `press` ``. One a link
brought that says `declared` is kept only from the machine this
node's record says made it, where that record was laid as the
machine was made and not kept on an end's first word, and refused
from any other, a node no machine made keeping none: `<machine>
keeps no arrangement: <from> says root's list declared it, and one
so declared is kept only from the machine that made <machine>;
declare it in root's list there`. A node from before this keeps one
a link brought that says `declared` from whom it keeps any, reads no
list, and refuses no ask for its `by`.

Only the list arranges every repository. An ask to arrange whose
`repository` is `*` is refused ``<machine> keeps no arrangement:
`repository` says `*`, every repository, which only root's list on a
machine arranges; name the one repository``, and one a link brought
for `*` that doesn't say `declared` is refused `<machine> keeps no
arrangement: <from> tells one for every repository that no list of
root's declared; arrange it there for one repository`.
