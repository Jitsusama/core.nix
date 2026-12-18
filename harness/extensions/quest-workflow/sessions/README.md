# Sessions

The hypha workflow's live wiring for sessions, over the pure store in
`lib/internal/quest/sessions/session-registry.ts`. A running session's own
record over its life (opened, re-dated, handed over, ended) is
`../session-registry.ts`; what reads, repairs and reopens the records
of every session is here.

- `records.ts`: the records on disk, read, written, pruned, seeded
  for tabs open before the registry, and repaired when a probe finds
  a process gone.
- `signal-stamp.ts`: how a record learns that a terminal, the machine
  or a host took its session away rather than a quit.
- `restore.ts`: the sessions lost and worth offering back, and the
  launcher's restore file, carried and released sessions included.
- `reopen.ts`: reopening lost sessions and waiting for each to check
  in.
- `views.ts`: the sessions the hypha tool lists: at work, recent, the
  start hint and those `show` lists.
- `membership.ts`: which hyphae a session belongs to, checked: the
  audit, the dead sessions and the repair plan.
- `sprout-start.ts`: a sprout's start, which makes its hypha from the
  seed the node handed it, waiting on its link's page.
- `seeded-hypha-end.ts`: the hypha a sprout's start made goes as
  abandoned when its session quits, where a cell asked the start,
  nobody is behind it and nothing was written under it.
- `lane-ends.ts`: the folder a spawn made for a session on a cloud
  room goes at that session's end for good and at the settle of its
  carry, as this machine reads itself for either
  (`lib/internal/room/lane-goes.ts` has the rule).
- `lanes-swept.ts`: the machine's sweep over those folders, as this
  machine reads itself for it: which sessions its records name for
  each, how the node says each stands, who stands in one, and the
  take of an ended session's (`lib/internal/room/lanes-pass.ts` has
  the rule). A pass that takes holds a lock, so two never run at
  once; a folder a mount lies in stays. One that holds more than a
  capture keeps is set aside whole with a note and goes after seven
  quiet days its machine's passes counted, once the work its
  repositories hold that no remote has is kept whole beside it and
  read back, on the same disk and only while that disk would be
  under nine tenths full with it, and never at the pass that first
  asked for that work (`lib/internal/room/lane-aside.ts`); a
  living session
  gets it back, under the same lock, by the sweeper's
  `--session-folders-back=NAME`, and is read from then on as a
  session of that folder. `scripts/pi-sweep.ts` runs it.
- `lanes-kept-go.ts`: what outlasts such a folder, at the same
  pass and under its lock: a keep of git work past its thirty days
  is named in the pass's line and its hypha's Journey, and taken
  by a pass a day or more of this machine's running later, never
  while a folder of its name lies aside
  (`lib/internal/room/lane-aside-keep-goes.ts`); and a row of who
  asked a folder back is dropped once that folder lies nowhere
  (`lib/internal/room/lane-asked-back.ts`). A keep whose notes
  name no hypha this machine keeps is said in the Journey of the
  one its folder was named for, and stays where the machine's
  records of hyphae can't be read. Neither by a pass that only
  lists or stands down.
- `lanes-node.ts`: how the nodes are asked for that sweep, and the
  bar their word is held to before it lets a folder go: the system's
  own reader, sockets the tree sweep's check passes, and an end
  counted only by the rules its node noted it by. It asks every
  worker socket the machine laid and tells the reader each one's
  realm where the environment names none, as a timer's run does
  (`lib/mesh/nodes-asked.ts`).
- `asker-at-birth.ts`: who a hypha says asked for it as it is made:
  the person where the run that makes it is on a line of theirs,
  else the hypha its session is on, whose work it then is and whose
  session closes it on its own word; in a session on no hypha, the
  person where a line of theirs stands in its log, else the cell
  below.
- `cell-asked-at-birth.ts`: the cell the first hypha a started
  session makes names as its asker, on its node's word, where a
  cell asked the start and the node may not say the person did;
  and, on a machine with no node to ask, on its sprout's seed.
  Also whether the node may say the person asked the start, read
  as a hypha that names nobody closes.
- `wrote-on-hypha.ts`: whether the person wrote in a session on a
  hypha, read as it closes: the closing session's own log, then
  the logs of the sessions its record lists, without the lines
  that only answered what a session asked them, which its Journey
  names as it closes.
- `says-at-close.ts`: what a hypha's record says of whose it is as
  it closes: one that names the person is read again by the log of
  the session that made it, and closes as the work of the hypha
  that session was on where it was made in a run no line of theirs
  began, which its Journey then says.
- `own-line-word.ts`: a session says its own word of the lines the
  person typed in it (never, answered, unanswered) beside the README
  of each hypha that lists it, as the word changes: what a close on
  a machine that lacks its log reads in the log's place.
- `held-as-theirs.ts`: the words a held close says of why the hypha
  is read as the person's, and what a hypha that stays open with
  no row is told: one nobody is named for, and one they may have
  written in a session of whose log this machine can't read, with
  the machines that list that session, to ask the close on.
- `held-by-id.ts`: a hypha closed by id, from a session that doesn't
  have it loaded, is held for their word as a close by its own
  session is, and not closed where another session holds its row.
- `one-ring.ts`: the rows one close by id raises ring the person
  once between them, each after the first said as that ask said
  again.
- `answered-in-log.ts`: on a session with no window, a plain yes or
  no of theirs in its log answers the row that holds a close, where
  the session says they answered with `answered`.
- `put-down.ts`: a session that puts a hypha down is recorded on
  none, lowers the row it raised for its close, and keeps their
  answer where they left it open.
- `split-at-birth.ts`: the cell the first hypha a started session
  makes says it split from and when its start was counted, on its
  node's word, where a lane was handed no seed; and, where nobody's
  word but that cell's is behind the start, when that cell was last
  told its work had outgrown it, as its presence says here.
- `realm-at-birth.ts`: the realm a hypha made now is stamped with,
  its parent's or its session's, and the starter's word that chose
  it, from the parent's own line or the session's presence on disk;
  no word where the realm was only taken.
- `shared-at-start.ts`: a session that starts on a hypha on a cloud
  room asks the room's node to share it, until it has heard it shared.
- `started-on.ts`: the hypha a session's start named, kept once for
  the life of its pi, which a spawn from inside a sandbox is held to.
  As the start is read it moves how that start was begun, fenced by
  default or with none, from the hypha's listing to the session's
  own (`lib/internal/fence/fence-begun.ts`).
- `living-hyphae.ts`: when each live hypha last had a living session
  on this machine, by every realm's records, and so which of them
  somebody still works on: the one reading the two rules below and
  the taking of kept work go by, whole or saying why it isn't.
- `trees-at-end.ts`: the one release both askers of a hypha's end
  make: for each tree the hypha scaffolded on this machine it asks
  the provider its record names, telling it the tree's work has
  ended only where `../verbs/tree-ended.ts` says the hypha may speak
  for the whole tree, never with force, and drops the hypha's record
  of a tree once its provider has answered. A sealing asks it from a
  session (`../verbs/seal.ts`). Here, and not among the acts, since
  that folder is full.
- `carried-hyphae.ts`: what this machine's hyphae say of the trees a
  carry brought, for the sweeper's pass over them
  (`lib/core/work/carried-swept.ts`): which hyphae name a tree's
  sessions or list its folder, which of those nobody will come back
  to, by `ended-trees-swept.ts`'s one judgement (though a hypha only
  quiet here for seven days isn't ended for a session another
  machine's file keeps attached), and the sessions the cells present
  run as.
- `ended-trees-swept.ts`: the same release asked from the machine's
  sweeper, outside every session, for a tree no session will ever
  ask for: one whose hypha is sealed, or is live and has had no live
  cell on any machine for seven days (`living-hyphae.ts`). A session
  moved to another machine leaves its tree behind, and a sealing
  there releases only that machine's trees, so without this pass
  such a tree stood for good. The pass lists each tree before it
  takes any: asked only to list, it changes nothing, and otherwise
  it writes down each tree it would release and releases it only at
  a pass a day or more after the one that first listed it. A file in
  the work state folder holds a machine's passes to listing while it
  stands. It takes nothing where this machine's node gives no word
  of how sessions stand, asked by the system's own reader as a
  process in no hold is answered (`lanes-node.ts`), or a hypha's
  record or the cells present go unread, or a presence file reads as
  none while no node says its session ended. A cell present that
  says it extends the hypha, or stands at its address, keeps its
  trees. The Journey's line of a take carries what the tree's
  provider said it kept and where. A
  tree whose provider refuses it, couldn't be told its work has
  ended, or is one the sweeper loads no module for, stays and is
  said with why; where the word is withheld a sealing asks a plain
  release, and this pass, which nobody watches, asks none.
- `sessionless-claims.ts`: the trees of the hyphae that have had no
  living session for a week, by every realm's records, named for the
  work sweep, whose idle rules a claim then keeps no clean snapshot
  from; none where a hypha or a record went unread.
- `hypha-state.ts`: what the tool sees wrong with the hyphae as it
  lists or loads them, said into the machine's own count of pains: a
  hypha open with nobody alive, looked for an hour apart at the least,
  and one with a second live session; each once a day, and which were
  said kept in a small file of the realm's.
- `home-seal.ts`: this machine's copy of a hypha sealed as home
  sealed it, for that look where a node says home ended one a worker
  machine still holds open: its status, and its Journey naming the
  scratch and trees that still stand here. It removes nothing.
- `one-at-the-tip.ts`: `extend` and `inoculate` refuse to put a
  second live session at a hypha's tip, read from its records and
  from the cells present on the mesh, and say how a piece of its
  work is started: a ramus, which from a room `mesh_sprout`
  germinates by the piece's title. Where the session at the tip is
  on another machine, the refusal names that machine and says to
  ask again.
- `ramus-asked.ts`: the ramus `mesh_sprout` asks for over the bus
  for a piece it is given a title for: a live one of that title
  under the session's hypha, else one germinated as the tool's own
  `germinate` makes it; and a ramus it germinated so regressed
  where no lane began for it and no session was recorded on it,
  with no row raised for the person's word.
- `at-the-tip.ts`: who is live at a hypha's tip, the one judge of
  it: a record that reads live here, or a cell whose presence says
  the hypha and whose machine or node says it is there. It loads no
  pi and no verb, so the launcher's start reads a tip as a session
  does (`../starts/hypha-holder.ts`).
- How a retract frees a tip: `hypha retract` says the session left
  in three records, each read by something. The hypha's own list
  says the session detached (`../verbs/lifecycle.ts`), so its entry
  there reads live no longer though its process runs. The session's
  own record is moved off the hypha (`put-down.ts`), and the mesh
  says a presence's hypha from that record, so its presence says
  none: on its own machine at once, on another once that machine's
  node has brought the presence, and a refusal read before then
  names that machine and says to ask again. The session's log says
  the hypha it left, so its later starts leave it down, though it
  stands in the hypha's folder, until it extends the hypha again or
  is inoculated for it. `at-the-tip.ts` then counts the session for
  nothing. A session that detaches itself is recorded so too; one
  whose hypha is sealed keeps its own record.
- `presences-here.ts`: every presence this machine holds, listed
  with no pi loaded, for that judge and for `../window-place.ts`.
- `first-read.ts`: the necromass a session with no turns yet is told
  first, the newest a cell on its hypha left as it ended.
- `left-close.ts`: what a close the person left is told, and the
  two roads their word in the session still has to it: a yes as
  their next line, and a press of the row put back for a call
  inside a run a line of theirs began; and that a yes closes only
  what they were shown or told.
- `far-parks-asked.ts`: what a call that seals a hypha says to the
  sessions parked on it that no wake file here reaches, and which
  hyphae a call sealed.
