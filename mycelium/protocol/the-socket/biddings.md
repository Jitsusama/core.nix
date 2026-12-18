### Biddings

A bidding is what the person bids of a post in their name on a change:
`post`, it goes; `show`, the review is done whole and held for one
press of theirs; `decline`, not this one, which is how an earlier
bidding is taken back too. The node keeps one for each change, and
posts nothing itself: a bidding is the person's say, kept for whatever
writes a review to read.

A surface of theirs asks the node to keep one with
`{"Bid": {"change", "mode", "by", "surface", "showing"}}`, each field
but `showing` required and no other read:

| Field | What it is |
| --- | --- |
| `change` | the change bid on, by its page's address, or its label where its host gives none: 1 to 300 letters, none of them one that draws nothing, and no blank at either end |
| `mode` | `post`, `show` or `decline` |
| `by` | what made it, in the surface's own word, such as `press`: 1 to 64 letters, none of them one that draws nothing, and no blank at either end |
| `surface` | which of the person's surfaces asks, as `"Sprout"`'s `surface` says one: a word of 1 to 32 lowercase letters |
| `showing` | left out, or the showing the press was made on: the sum the surface's harness made of what its row showed, exactly 64 lowercase hex letters |

A surface bids on the address as the row it was pressed on gave it,
never one it composed: a bidding is kept by its `change` whole, with
nothing folded or cut, so two spellings of one page are two changes.

The ask names no person and no instant. The node writes `person` as
`person`, its realm having the one, and `at` by its own clock, or the
millisecond past the bidding it holds for that change where that one
says it was bid later: the person bid here after this node held it,
so theirs is the later. It answers
`{"Bidding": {"change", "person", "mode", "by", "surface", "at"}}`,
the bidding as kept, `at` as an RFC 3339 instant, and `showing` after
it where the bid named one.

A press is made on what a row showed, and whatever writes a review
posts by a `post` bidding only the draft that row showed: so a bid
may name its `showing`, and the node keeps the word whole wherever it
keeps the bidding, reading its shape alone and nothing in it. A bid
that names none is kept as one always was, its bidding saying none,
and takes the place of one that named one. A node from before
`showing` refuses a bid that names it, as any ask it can't read.

A bidding is the person's proved say, so the node keeps one only of
an ask whose `surface` it proves, as it proves a sprout's
(`"Sprout"`'s `surface`, [The Socket](../the-socket.md#the-socket)).
Every other ask is refused, each refusal opening `no bidding is kept`
where the ask was read, and nothing is kept:

- of an asker that isn't the person's own login, as any ask of theirs
  alone is refused, ending `so it can't bid on a change: only the
  person's own login does`;
- `no bidding is kept: the surface launcher isn't proved: WHY; a
  bidding is kept only of a press at a surface this node proves`, WHY
  being why a sprout's word would be dropped;
- `no bidding is kept: a bid names the surface that asks it in one
  word of lowercase letters, 32 at most`;
- ``no bidding is kept: `change` is 1 to 300 letters``, and so for
  `by` and its 64;
- ``no bidding is kept: `change` holds a letter that doesn't show``,
  or ``… `change` begins or ends with a blank``, and so for `by`;
- ``no bidding is kept: `showing` is 64 lowercase hex letters``, of
  one that is any other text; one said as no text is no ask the
  socket reads;
- `no bidding is kept: 4096 stand, each bid later than this one`;
- `no bidding is kept: this node's file of biddings couldn't be
  written (WHY), so what it held stands; ask again once it can be`,
  WHY being the system's own word for what failed;
- `no bidding is kept: this node couldn't read its file of biddings
  when it started and has left it as it is; its log says why, and it
  keeps a bid once the file is put right and it starts again`.

The record reads a `surface` of up to 64 letters where the ask takes
32 lowercase: the ask's bound is the surface word's own, and the
record's is wider, so one written where that word is longer still
reads here.

The node keeps its biddings in `biddings-<realm>.json` beside
`carries.jsonl`, written whole, flushed to the disk, renamed into
place and flushed once more under its name before the ask is
answered. Its folder is never flushed: that would empty each file
another writer renamed into it unflushed. A bid the file can't take is
refused and what the node held stands, in memory as in the file, so
what it answers as kept is what its next start reads. Where the file
can't be flushed under its name the bid is kept all the same and the
node's log says so; a power loss before the disk settles may then
bring back what stood there. Each stands 30 days from its `at`, and
at most 4096 stand, the one bid longest ago going first; a bidding
gone is a review held for the person, never one posted. A file that
doesn't parse is moved aside as the node starts, as
`biddings-<realm>.json.bad.<millis>`; one that can't be opened, or
moved, is left as it is and never written, and every bid is refused
until it is put right and the node starts again. An entry that reads
as no bidding is left out by itself, and the log says how many were.

Of two biddings for one change the later `at` stands. Of two bid at
the same instant the one that holds more back stands, a `decline`
over a `show` over a `post`, and of two with one mode the greater
`by`, then the greater `surface`, by their bytes, then the one that
names a `showing` over the one that names none, then the greater
`showing`: whatever order they reach a node in, it ends holding the
same one. A decline stands as a
record, which is how it holds off an earlier bidding that reaches the
node after it.

A reader lists or watches the kind `bidding`
([The Daemon Interface](the-daemon-interface.md#the-daemon-interface)):
one record for each bidding standing, the bidding's six fields beside
the interface's own, heard at `at`, and its `showing` where it names
one, which moves while a record stands as `hello` says. A reader built
before `showing` that refuses a field it doesn't know reads such a
record as no bidding, the review held for the person. A record of
one a link brought says `from` too, the machine that told it, as the
file does below; one bid at this node says none. `from` moves while a
record stands, and `hello` names it so. A reader that takes a record's
fields as a bidding takes `from` off first, and one built before it
that refuses a field it doesn't know reads such a record as no
bidding, the review held for the person. A reader finds a change's by
the `change` and `person` fields and parses no key. No record for a
change, and a node that knows no such kind, both read as no bidding:
the review is held for the person. A session that has the worker
socket alone lists and watches the kind there, as here
([The Worker Socket](the-worker-socket.md#the-worker-socket)); a
strict one reads none.

A link's end hands its node a bidding the machine at its other end
told it with `{"Bidden": {"from", "bidding"}}`:
`from` is that machine, and `bidding` the bidding's six fields as it
told them, its `showing` with them where it names one. It is answered
`{"Bidding": {…}}`, the bidding the node then holds for that change
and person: the one handed where it stands over the one held by the
order above, written to the file first, and else the one held, which
stays. The node keeps the person and the `at`
it was told with, and the machine that told it: its file lays that one
out with `from` beside the bidding's six fields, and one with no `from`
was bid at this node. A node built before `from` reads such an entry as
no bidding and leaves it out, the review held for the person; and so
does one built before `showing` an entry, or a bidding a link tells
it, that names one.

The node takes it from its own process, where it keeps its links, and
from the end of its link with the machine its record says made it,
which that machine dialled and so runs in a process of its own: an
asker proved that end as the one that hands it a secret's value is
(`Secret`), and that names that machine as `from`. It refuses any
other asker `no bidding is kept: a bidding a link heard is handed this
node only by a link's end in its own process or the end of its link
with the machine that made it, never by another client of its socket`,
its log saying so once a run. It refuses, each opening
`no bidding is kept: `:

- one handed in a name that is no machine's, before it asks who hands
  it, the name never said back: `` `from` names no machine: a machine's
  name is 1 to 255 letters, digits, `-`, `_` and `@` ``;
- one that reads as no bidding:
  `what "<from>" told reads as no bidding (<why>)`, `<why>` shown by
  its first 200 letters, each that ends a line or draws nothing a
  blank. A `change`, `person`, `by` or `surface` that holds a letter
  that doesn't show, or a blank at either end, reads as none, as a
  bid's does, and so does a `showing` that isn't 64 lowercase hex
  letters;
- one of another person: `what "<from>" told is "<person>"'s, and this
  node keeps its one person's alone`;
- one bid 30 days ago or longer:
  `it was bid 30 days ago or longer, so it is none by now`;
- one that says it was bid more than 300 seconds past the node's
  clock, which kept would stand over every bid made after it where the
  clock is right: `it says it was bid more than 300 seconds past this
  node's clock; set the clock of the machine it was bid at, or this
  one's, and it is kept when told again`;
- one that 4096 stand ahead of, and one the file can't take, each as a
  bid at the socket is refused.

A link's end asks it, of each bidding the other end told that it
takes: an end the node keeps, and an end the other machine dialled
where that machine made this one. An end the node keeps tells the
other end each bidding bid at the node (A Link, frame 37): one a link
brought is told to no machine, so a bidding goes one link from the
node it was bid at and no further, and nothing a machine tells wakes a
link. So what the person bids at the machine their worker machines are
made from reaches each one it dials and is kept there as that
machine's. One bid at a machine that dialled none of its links reaches
no other: an end the other machine dialled tells none yet, and takes
none from a machine beside its own. A worker machine's node keeps
none of its own asking: nothing an agent runs is a surface the node
proves.
