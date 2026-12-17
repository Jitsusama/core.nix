### A Realm's Bearing

A realm's bearing is the person's standing words to every session of
the realm, whatever hypha a session extends or none: one text, kept
by the realm's nodes and belonging to no hypha. A node keeps one for
its realm and shows it in a file its sessions read, so a session
holds the same words at its first turn on whichever machine of the
realm it runs. A realm no bearing was laid in keeps none, and its
sessions read none.

Known wrong, said first. At the person's own machine the node and
each session begun outside every fence run as one account, so any
such session there lays a bearing, and the node can't tell the one
the person meant from another. A second machine of the person's that
no machine made is told none by any link: it reads one only once one
is laid at it, and nothing holds the two to the same words. A
machine made before its maker's node kept a bearing reads none until
both nodes keep one. A machine whose record of its maker was kept on
an end's own first word takes none until a hand that knows its maker
checks the name in `made-by` and takes the mark `said-made-by` beside
it away, with the node stopped; the maker's link tells the bearing
again as it next opens.

It is laid whole with `{"LayBearing": {"text"}}`: `text` takes the
place of the bearing kept, and nothing is added to it. The ask names
no sum and no instant. The node sums the text itself and stamps its
own clock, or the millisecond past the bearing it holds where that
one says it was laid later, and answers `{"Bearing": {"text",
"sha256", "at"}}`, the bearing as kept: `sha256` is the SHA-256 of
the text's bytes in 64 lowercase hex letters, as `sha256sum` says it
of a file that holds the text alone, and `at` an RFC 3339 instant.
The text the node holds, laid again, is answered as it is kept, by
the instant it was first laid, and tells no machine anything.

A bearing is in every session's prompt, so the node holds who lays
one to who may say the person's standing words, and refuses every
other ask, the bearing it kept standing. Each refusal opens with the
machine's name and `lays no bearing`, and ends on a way that works:

- at a machine another made, whoever asks, so a realm has one place
  its bearing is laid: `skiff lays no bearing: osprey made this
  machine, and a realm's bearing is laid where no machine made the
  node; lay it at the person's own machine, whose link brings it
  here`;
- of a strictly fenced asker: `skiff lays no bearing: a strictly
  fenced agent asks it, and only the person's own login or an
  unfenced agent lays one; lay it from a session begun outside every
  fence, or at the person's own login`;
- of any other agent that isn't shown unfenced: `skiff lays no
  bearing: an agent asks it that isn't shown unfenced, by each
  session claiming it and by the kernel; lay it from a session begun
  outside every fence, or at the person's own login`. The node's
  judge names every agent as in the agent's fence at the least, one
  begun outside every fence too, so the fence it names decides
  nothing here short of the strict one: an agent is shown unfenced
  where every session claiming it says it runs unfenced and was
  never seen stricter, and the kernel shows the asker's process and
  each of those sessions' so;
- `skiff lays no bearing: who asks it can't be told (WHY); lay it
  from a session begun outside every fence, or at the person's own
  login`;
- `skiff lays no bearing: its record of which machine made it can't
  be read (WHY); put the record right, then lay it again`, WHY
  being `it names no machine` of a record the node never wrote;
- `skiff lays no bearing: its text says nothing; lay a file that
  holds the words`, of a text that is empty or all blanks;
- `skiff lays no bearing: its text is 16385 bytes and one holds
  16384 at the most, since every session's prompt holds it; lay a
  shorter one`;
- `skiff lays no bearing: its text holds U+001B, a letter that
  doesn't show; lay one of letters, line ends and tabs alone`, so
  what a session holds is what the person reads of the file at a
  terminal;
- `skiff lays no bearing: this node's file of the bearing couldn't
  be written (WHY), so what it held stands; lay it again once it can
  be`;
- `skiff lays no bearing: this node couldn't read its file of the
  bearing when it started and has left it as it is; its log says
  why, and it keeps one once the file is put right and it starts
  again`.

WHY is the system's own word, 80 letters of it at the most. The
answer says nothing of who laid a bearing, and no node tells another:
the node that took the ask says in its log who laid it, the person's
own login or an unfenced agent with the sessions that claim it, three
named at the most, beside the sum and the length.

The node keeps its bearing in `bearing-<realm>.json` beside
`carries.jsonl`, a list of the one bearing, written whole and flushed
to the disk before the ask is answered, so what it answers as kept
is what its next start reads. A file that doesn't parse is moved
aside as the node starts, as an arrangements file is
([Arrangements](arrangements.md#arrangements)); one that can't be
opened, or moved, is left as it is and never written, and every
laying is refused until it is put right and the node starts again.
A file that lists more than one bearing, or one whose sum is not its
text's own, is read as none, and the next one laid takes its place.

The node shows the text alone, with nothing before or after it, as
`<realm>.bearing` in the folder of each socket it serves: beside its
own socket, and beside the worker socket where it serves one
([The Worker Socket](the-worker-socket.md#the-worker-socket)). The
file is read by any account and written by none, whatever mask the
node runs under. It is written beside itself and renamed into place
as the node starts and at each change, so a reader never finds half
of one, and a node that keeps none leaves no such file there and
takes away one left by a node that did. A folder that can't take it
is said in the node's log and refuses nothing: the bearing is kept,
and the next start writes it again.

A session reads that file and asks the node nothing: the one beside
the worker socket it was told, and else the one beside its node's
socket. It holds the text in its prompt from its first turn, by the
first 12 letters of its sum, and reads the file again at each turn:
a text whose sum is another is said to it once, as a change. A file
that isn't there beside a socket that is reads as no bearing; a
session that finds neither knows nothing of it and holds what it was
last told. A session's command fenced apart from its session may
find the socket's folder empty and read none; the session itself
reads it.

`mycelium bearing lay FILE` lays the text of a file at this
machine's node and prints `laid: sha256 SUM, N bytes, at INSTANT`,
the bearing as kept; a file past 16384 bytes, one that is no UTF-8
text and one that can't be read are refused before the node is
asked, and a session on a machine whose node is another account's is
refused as any act a node alone does. `mycelium bearing show` prints
the file this machine's node shows, whole and as it is, and asks the
node nothing; where none is shown it prints nothing, says so on its
error output and ends well. `mycelium bearing` alone prints what the
command takes.

A link tells a bearing as it tells an arrangement
([A Link](../a-link.md#a-link), frame 38): the node hands its links
the bearing it keeps, whoever laid it, as
`{"bearing": {"text", "sha256", "at"}}`, the machine a link brought
it from left out, as the link opens and each time another is kept.
The end that hears it hands it to its own node as
`{"Arranged": {"from", "arrangement"}}`, `arrangement` being that
value: one whose one key is `bearing` is a bearing and no
arrangement. It is answered `{"Bearing": {"text", "sha256", "at",
"from"}}`, the bearing the node then holds: the one handed, with the
machine that told it as `from`, where it says it was laid later than
the one held, written to the file first, shown, and handed on to
this node's own links; and else the one held, which stays. So a
bearing goes down every link from the machine it was laid at, a
machine to each machine it made, and never up one.

The node takes a bearing only from the end of its link with the
machine its own record says made it, in the node's own process, so a
node no machine made takes none and a machine beside tells none.
That record counts only where it was laid as the machine was made:
one kept on the first word of an end that said it made the machine
names whoever said it first, a machine beside as easily as the maker.
Every other is refused and nothing is kept, each refusal opening
`skiff keeps no bearing "osprey" told`:

- `: one is taken from the machine that made this one alone; lay it
  here where no machine made this one, or at the machine that did`;
- ``: its record of its maker was kept on an end's own first word,
  which a machine beside may have said; it is kept once the mark
  `said-made-by` is taken from its state, the node stopped``;
- `: it reads as no bearing (WHY); it is kept when a node tells one
  whole`, of one with a field left out or a field this node doesn't
  know;
- `: its sum is not its text's own, so its words changed on the way;
  it is kept when told again whole`;
- `: it says it was laid more than 300 seconds past this node's
  clock; set the clock of the machine it was laid at, or this one's,
  and it is kept when told again`;
- and by a laying's own words where its text is empty, past 16384
  bytes or holds a letter that doesn't show, or the node's file
  can't take it.

An end handing one in a name that is no machine's, or from a machine
it gives no arrangement from, is refused as an arrangement so handed
is. A node built before it kept a bearing refuses one handed it as
what reads as no arrangement, keeps none and shows none, and its
link counts the refusal as an arrangement's; it is told again as the
link next opens.
