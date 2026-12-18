# The Bulk Road

A byte stream of its own between two machines, beside the link and
the share, by which the parts of a carried session's scratch cross at
any size. `../../protocol/the-bulk-road.md` says what crosses and why;
`mod.rs` holds its bounds.

- `lines.rs`: the lines of a stream, a part and its chunks from the
  end that sends, each answer of the end that lands and the fetch
  that has the end reached send, and how one is read and written.
- `landing.rs`: the landing end, the process a pinned key's `bulk`
  ask starts: what it takes, where it lays it, and what it refuses;
  and the same landing for the end that dialled, where it fetched.
- `serving.rs`: the end a fetch reached: what it sends the machine
  its key proved, only where a carry of its own is marked as going
  there.
- `fetching.rs`: the end that dialled, fetching over one stream: it
  asks for a session's parts, lands them, and keeps how each fared
  as a send does.
- `ground.rs`: what the landing end stands on: its machine's name,
  its scratch, how full its disk is, and folders opened through no
  link.
- `refusals.rs`: the words a stream is refused in, each under 240
  characters whatever names fill it.
- `done.rs`: the parts a done file names, read alike by both ends:
  the landing end from the machine a key proved, the sending end its
  own; and the machine a carry's mark says its done file goes to.
- `sending.rs`: the sending end over one stream: each part its own
  done file names, a chunk at a time from where the landing end says
  the part is staged, and how each fared as that end answered.
- `resumed.rs`: a send or a fetch carried on over one stream after
  another: when an ended stream is dialled again, how long it waits,
  and what ends it in words.
- `dialled.rs`: a stream dialled, SSH or a provider's program run
  with the words a way gives for the ask: what its error output says
  of a node from before the ask, and a program that ended with a
  code of its own and none of a stream said, read as that alone.
- `unsent.rs`: the words the end that dialled gives a part up in,
  sending or fetching, and those a node takes no send in, each under
  the same bound.
- `going.rs`: whether a carry is marked as going to a machine for
  its done file as it stands, the one word a session's parts are
  sent on, or served to a fetch, and what that mark bound, which
  tells one carry of a session from the next.
- `ahead.rs`: a pass ahead, a session's parts sent before any carry
  of it is ordered: the ahead file that names a pass's parts where a
  done file names a carry's, and the mark that binds it to a
  machine, each read as those are.
- `sends.rs`: the sends a node has in hand, each taken at its
  socket and carried on apart from its asker: one stream a machine
  at a time, counted among what the machine holds, and how each
  fared kept for who asks after, until the session's next carry to
  that machine takes its place.
- `awaited.rs`: what a session wrote that it awaits from a machine,
  the word the landing end takes the one file an act handed on,
  where a done file stands for a session's parts.
- `whole.rs`: whether every part a session's done file names lies
  whole where it landed, as the landing end reads it at each part
  and its machine's node reads it again for itself.
- `told.rs`: a landing end's ground whose machine's node is told as
  a session's last part lands, so the node asks that session's lay.
- `unlaid.rs`: the words a node asks no lay in, the lines its log
  says of a lay it asked, to its end, and the line a landing end
  says of a word its node didn't take.
- `tests/`: its cases.
