### A Fence Lowered

A node keeps the strictest fence it saw each session of its machine
in, and by itself only raises it: a fence that doesn't show proves
nothing (Carrying a Quest). So a session seen in the agent fence by
mistake, as one listed for the fence by hand and taken off again, is
judged fenced after that by everything that reads what was seen,
and is begun again fenced. One ask returns it to none. It is never
the session's own act: whoever asks vouches for what that session
read and wrote while fenced, and the node keeps who.

Known wrong, said first. At the person's own machine the node and
each session begun outside every fence run as one account, so any
such session there lowers a fence, and could as well write the
node's files by hand; the ask gives it no reach it lacks, and what
it adds is the record. The node's book of starts keeps the fence
each start of the session was asked in, and the ask leaves the book
as it is: an agent's reopening relayed from another machine, and a
carry's arrival, declare the fence the book says. A lowering
is read back only by asking again, by an asker that could lower:
no ask lists them, and the node's log says each.

It is asked with `{"LowerFence": {"session", "why"}}` at the node's
own socket, and of no other machine: no link carries it and the
worker socket doesn't take it. `session` is the session's id, 1 to
128 bytes of letters, digits, `-` and `_`. `why` is one line, 1 to
200 bytes, none a control character. A key beside the two is no ask
at all. One past a bound is refused whole, nothing looked at, `skiff
lowers no fence: the ask names a session by its id, 1 to 128 bytes,
and says why in one line of 1 to 200 bytes; say both so and ask
again`.

The node answers `{"FenceLowered": {"session", "lowered"?}}`: the
session says no fence there, by what the node saw and by the
lines it keeps of its holds. `lowered` is the lowering as kept,
`{"was", "at", "by", "asker"?, "asker_session"?, "why"}`: `was` the
fence it was lowered from, `fence`; `at` an RFC 3339 instant by the
node's clock; `by` who asked as the node judged them, `person` or
`agent`; of an agent, `asker_session` the id of the session that
claims the asker's process and `asker` its address where the node
knows one; and `why` as it was said. It is left out
of a session the node never saw in a fence and never lowered, of
which nothing is kept. Asked again of a session it lowered that
says no fence, the node answers the newest lowering it kept
and writes nothing.

What says a session's fence is what was seen, kept as `fences.json`,
and the line kept of each of its holds, which a boot's return and a
regrow begin it by (What Is Kept). The node judges what is left to
lower from those two each time it is asked, and does three things in
order: it keeps the lowering, added to `fences-lowered.json` beside
`fences.json`, a list of `{"session", "lowered"}` with the oldest
first and the newest 1024 kept; it keeps the session's id in
`fences.json` as seen in `none`, which tells a session lowered from
one never seen; and it writes `none` for `fence` in each line of the
session, one that stands and one laid aside, that its own account
alone could have written. Its log says after that `mycelium: the
fence of the session ID is lowered from the agent fence to none,
asked by WHO: WHY`, WHO `the person's own login` or `the session` and
its address, or its id where no address is known. A node stopped
between two of the three says a fence, and finishes when asked again,
keeping a second lowering.

A lowering forgives what was seen and grants nothing after it. A
look that sees a fence about the session's process again raises it
as it raises any, and a start that declares a fence begins it in
one. Each lowering after that is kept beside the ones before.

Every other ask is refused and nothing changes. Each refusal opens
with the machine's name and `lowers no fence`, and ends on a way
that works. As skiff says them:

- `skiff lowers no fence: a strictly fenced session asks it, and
  only the person's own login or a session that runs in no fence
  lowers one; ask from a session begun outside every fence`;
- `skiff lowers no fence: its asker isn't proved to run in no fence,
  by the sessions that claim its process and by the kernel; ask from
  a session begun outside every fence, or at the person's own
  login`, of an agent the node's second reading doesn't show
  unfenced (Carrying a Quest), whatever fence its judge named;
- `skiff lowers no fence: its asker is no session's process, so
  nobody would vouch for the lowering; ask from a session begun
  outside every fence`, of an agent shown unfenced whose process no
  session claims, since a lowering names who vouched;
- `skiff lowers no fence: who asks it couldn't be told (WHY); ask
  from a session begun outside every fence`;
- `skiff lowers no fence: ID is still live on skiff; end it, then
  lower its fence, then start it again`, and
  so of one that `is parked on skiff, and its holder wakes it`, `is
  held on skiff already` or `is coming back on skiff, carried or
  waiting for its turn`, as a start of that session there would be
  refused: a process that runs was begun in its fence and stays in
  it, so the session ends first;
- `skiff lowers no fence of ID: it ran strictly fenced, and only the
  agent fence is lowered; begin a new session for its work`, where
  what was seen or a line says `strict`: a strictly fenced session
  read what strangers wrote by design;
- `skiff lowers no fence of ID: its hypha's needs ask for that
  fence; take it off the hypha's needs, then begin a new session`,
  where the book keeps a start that began a hold of the session here
  and declared its fence from `quest`: that fence is a need somebody
  wrote down, never a default's mistake. A fence declared from
  `spawn` or from `default` is lowered, since a harness says `spawn`
  of the fence it lays with nobody asking too, and so no book tells
  the two apart;
- `skiff lowers no fence of ID: a start declared its fence from a
  source this node doesn't know; begin a new session for its work`,
  where such a start named a source later than this node, which may
  be a written one;
- `skiff lowers no fence, since what it saw of its sessions' fences
  couldn't be read: WHY; ask again`;
- `skiff lowers no fence of ID, since the lines kept of its holds
  couldn't be read: WHY; ask again`, and so `since the lowering
  couldn't be kept: WHY; ask again` and `since a line kept of its
  holds couldn't be lowered: WHY; ask again`, the last once what was
  seen says none and a line says a fence;
- `skiff lowers no fence of ID, since which sessions it carried away
  couldn't be read; ask again`.

ID is the session's id as asked, its two ends about `..` where it
is longer than 40 letters, and WHY at most 60 letters of an error's
own words. A node from before the ask reads no request in the line
and answers `not a request: unknown variant` naming it, changing
nothing.
