# Mesh Workflow

The pi sessions on one machine as peers on a mesh, coordinating
in shared groups without typing into each other's terminals.
Typing into a terminal lands in whatever the person is typing,
and can answer a question or a gate left open on screen.

This note is the map: the language, the tools, the intents and
where the mesh lives. Each longer piece has a note of its own
under `notes/`, linked from its entry here or listed under The
Pieces, so a change to one piece touches that piece's note.

## The Language

- **Peer:** a session, addressed by the last six letters of
  the hypha it has loaded (`P9R1KI`), so its address survives
  reloads. It also answers to older hyphae that list it and to
  the last eight characters of its session id.
- **Yield:** a peer leaving its hypha's address to another live
  peer that already signs with it, and signing with its session
  id's eight characters until that peer ends (see Who Is Still
  There).
- **Message:** what a peer sends, signed with its address and
  stamped by the mesh with an id and a time. Its short id is
  the id's last eight characters, shown in brackets
  (`[2f95756a]`). Before them the id's last part may name the
  peers the message concerns (see Where the Mesh Lives).
- **Reply:** a message that answers another (`re`). An answer
  to a peer's own message is taken as sent to it, wherever it
  went, and its depth is how many answers down the thread it
  is.
- **Supersede:** a message that replaces one its sender sent
  earlier, to withdraw or correct it. It goes wherever that
  one went, so everyone who heard it hears this.
- **Intent:** what a message asks of whoever it reaches: hold,
  question, finding or fyi.
- **Group:** where every message goes. There are no direct
  messages: a peer is reached through its home group, written
  as its address (`P9R1KI`, or `@P9R1KI`), which anyone may
  join to follow it. `#machine` (which `#all` still names) is
  the machine's group, and takes only holds and the answers
  that end them: a question, finding or fyi sent there is
  refused with where to send it, and one the mesh routes there
  goes to the sender's own work's groups. On 2026-10-25 the
  Karst and walgit sessions heard the mission's progress and
  questions in `#all`, none of it their work. Named
  groups (`#harness`, `#harness/gate`) nest: a member of
  `#harness/gate` also hears `#harness`.
- **Realm:** a session's mesh is its realm's (see
  `lib/internal/machine/realm.ts`), and a machine in two realms keeps
  two meshes that share nothing, with one exception. A hold
  sent to `#machine` also reaches each other realm's
  `#machine`, from `MACHINE`, in one fixed sentence holding
  none of the sender's words. It ends there in fixed words
  too, when its holder answers or replaces it, or the person
  ends it, since a switch or a reboot takes every realm's
  sessions alike (`lib/mesh/crossing.ts`).
- **Flow:** a one-way road the node is told of, in Nix, from
  its realm into another (`lib/mesh/flow.ts`). The session
  asks its node for its flows as it starts and again each
  time the node counts it present anew, as after a restart; a
  node too old to know them has none. A message sent along
  one goes only through the node, text only, to peers there
  by address, and leaves no copy here. One that crossed in
  carries `fromRealm`, is shown with it, and can't be
  answered on the mesh, since nothing reaches back; one
  waiting to cross elsewhere (`forRealm`) is shown to nobody.
- **Scope:** a group a peer is in because of its work rather
  than because it joined: its hypha's, named down the parent
  chain from the root (`#quest/5gv2ah/luq49e`), and each
  repository's its work is in (`#repo/agentic-harness-pi`).
  A message to `#quest/5gv2ah`
  reaches every peer on that hypha or under it. Scopes follow
  the work and are not left while it is there.
- **Orchestration:** none. No session answers to one above it,
  and a mark a hypha's README still carries is read by nothing
  ([Orchestration](notes/orchestration.md)).
- **Steward:** a hypha marked `steward: true` carries what needs
  the person from every hypha below it, up to the next steward
  ([Steward](notes/steward.md)).
- **Ask:** what needs the person, written once as an `omni.ask/1`
  record ([Ask](notes/ask.md)).
- **Joined:** the groups a peer chose, kept across a reload.
- **Presence:** what a peer publishes about itself: its
  addresses, its groups, what it works on and what it owns,
  whether it is mid-run, what it waits on its person for, and
  the process holding it ([Presence](notes/presence.md)).
- **Want:** what a peer waits on its person for: a question
  it asked, an approval it is held at, an unattended run
  that ended blocked, or something only they can do, said
  with `mesh_wait`.
- **Liveness:** whether a peer is still there, asked of the
  machine through the process its presence names.
- **Present:** a session's one connection to its machine's
  mycelium node, held open while its process runs, so the
  node hears it end the moment it does, a crash included. A
  reload keeps it; `--no-session` runs make none.
- **Attention:** what a message gets from the peer it reaches,
  decided by that peer and never none: a glance, a note, an
  act or a turn.
- **Damping:** the peer's limits on that attention, enforced by
  the mesh rather than asked of senders.
- **Stop:** a peer telling another to stop reaching it, which
  only it can lift and which is absolute while it stands.
- **Lease:** an expiring claim a peer holds on what it is in
  the middle of: a file it is changing, a question it is
  answering, a hold it sent, a hold it waits on, or heavy work
  it runs. Presence first, never a lock.
- **Board:** where every peer's leases are kept, for every
  peer to read.
- **Hand:** a fleet's subagent, on the mesh only as the hands
  of the peer that started it: what it claims is that peer's,
  and it hears only the holds that reach that peer.
- **Retention:** how long the mesh keeps what it holds before
  it lets go.
- **Routing:** the groups the mesh picks for a message whose
  sender named none.
- **Transport:** where messages travel and rest.

## Tools

- `mesh_send`: send a message with an intent to the groups
  named in `to`, or, with `to` left out, to those routing
  picks ([`mesh_send`](notes/mesh-send.md)).
- `mesh_read`: the latest messages this peer hears, and what
  it sent, for catching up after a reload or a compaction, or
  for reading a glance in full. Under each message it sent, it
  says which peers have it and which not yet, and under each
  one withdrawn, what replaced it. Under each question it
  asked, it says who answered and in which message, who is
  answering, or for how long it has gone unanswered. It keeps
  the newest that fit in 12 KB, at most 50, and names the
  oldest shown, so `before` with that id reads on.
- `mesh_join`, `mesh_leave` and `mesh_groups`: the groups this
  peer is in, and who is in each. `mesh_groups` also lists
  each other peer still there, one line each, saying its own
  hypha (apart from the groups it joined, which any peer may),
  whether it is busy or idle and what it works on, and the leases of
  the peers still there. Last, it lists the peers this one is
  tied to, as the machine's mycelium node keeps ties from who
  talked with whom in the last day (its `tie` kind): at most
  twelve, strongest first, each faded to now (one a message,
  halving every two hours) with what each end said on it this
  hour and today. A message ties its sender to each peer its
  `to` names and to the one it answers; one only to groups ties
  no one. With no node, or one before ties, it says nothing of
  them. It ends on whether a person is behind this session, as
  the harness reads it, and what says so: a line of theirs in
  its log, its node's word that they asked its start, or the
  word of the cell that asked it, which goes one start and no
  further (`tools/behind.ts`), on a line of its own that opens
  `Person behind:`. It is one thing an act in their name is
  judged by, and no proof of who asked or word of what they
  asked for. It asks the node once a call at the most, bounded
  at three seconds, and not at all where the log holds a line
  of theirs, the node has said yes before, or a pi host runs
  the session.
  A bare name joins a peer's
  home group when some peer goes by it, and a named group
  otherwise; joining a group nobody is in makes it. A join
  answers with the group's last ten messages, a line each, so
  a peer starts from where its talk stands.
  `mesh_join` with `invite` brings other peers in without
  asking: each is sent a message to its home group carrying
  the group, joins on receipt, and may leave.
- `mesh_bearing`: read the one bearing a named group keeps, or
  lay the next (`lib/mesh/bearing.ts`). A bearing is the group's
  direction and the rules its members hold to: a version, its
  keeper, when it was laid and its words whole, at most 12,000
  characters. Laying one replaces it whole, never adds to it,
  and says it whole in the group, so every member hears it again
  each time its version moves; each machine a member is on keeps
  what it heard, and a join there answers with it whole, once,
  before the group's last ten messages: said to be its keeper's
  words and not the harness's, with what a terminal would hide
  left out, and whether its keeper is still on the mesh. A peer
  already in the group, and one brought into it, is told its
  version and keeper and reads it with the tool. The first to
  lay one keeps it. Only its keeper, under any of its addresses,
  replaces it while that keeper is on the mesh, so it stays one
  text rather than the group's talk again; the answer names the
  keeper to send a change to. Once the keeper's session has
  ended, the next peer to lay one keeps it, and each machine
  takes that laying where it was laid later than the one it
  keeps, whatever its version. Two peers that laid the same
  version end as one everywhere: the keeper whose address sorts
  first. It is said before it is kept, so a saying that fails
  keeps nothing. A bearing is kept only for a group the hearer
  is in that keeps one, and never from a peer it stopped.
  Loaded on demand.
- `mesh_recall`: find which cell holds context this one lacks,
  live or ended, and read it in that cell's own words
  (`lib/mesh/recall.ts`). Given what the context is about, it
  reads the hyphae's records this machine holds (each hypha's
  summary, the entries of its journey, its plans, research,
  briefs and reports) for a passage of at most 360 characters
  saying the words together, and names up to five records that
  hold it, best first: the hypha, the passages it was found by,
  the cells on the hypha now to ask by address, and where none
  is, what its last cell left in the humus. The asker's own
  hypha is never one of them: where its record holds the words,
  one sentence after the records says so, with the other cells
  on that hypha, and the line kept names it nowhere. A need is
  counted in things, an id such as `merge-gate` being one thing however
  many words it joins, and a need of several things is held
  only by a passage saying two or more, never by one shared
  word; a thing counts for more the fewer records say it, and a
  record holds the need only where one passage carries half its
  weight, or two fifths where it says four or more of its things,
  so a need said in many words is still held. It sends nothing
  and costs no cell a turn. A need said with an `about` that
  finds no live cell is answered the same
  way at the end of its refusal, shorter: two records, read for
  at most three seconds; so is one that went to a cell found by
  one word alone while other words of it found nobody, after
  the word of where it went. A pass reads within bounds (twenty
  seconds, each file's first 4 MB, a hypha's newest sixty
  journey days and forty documents) and opens only plain files,
  never a link; its answer says how many hyphae were read, read
  in part, left unread or could not be read. Each recall is kept
  as a line of the day's count: of its words only those some
  record says, and the records named, never a passage. Only
  hyphae kept on this machine are read: on a room, those shared
  with it.

- `mesh_settle`: say what this session holds of work it shares
  with another cell, or read how that stands
  (`lib/mesh/overlap.ts`). A session is told by its own harness
  of the other live sessions on its quest, with a rule the cells
  apply themselves, and each one's saying is a line in the
  quest's record and an entry in its Journey. Loaded on demand.
  [Overlaps](notes/overlaps.md) has the rule, the record and
  what a session is told.
- `mesh_stop`: stop a peer reaching this one, or with `lift`,
  lift that stop. The stopped peer is told, with why.
- `mesh_end`: a session ends itself, by its own address
  (`lib/mesh/end.ts`), as Joel asked on 4 November: "make sure we
  are closing any pi processes and/or kitty windows that are no
  longer needed". On any other address it ends nothing and says
  so: until 16 December a session marked an orchestrator ended
  those under its mark on its machine, each sent a pivot first
  asking for its necromass line, and no session orders another's
  end now. One that should end is asked, by its address, to end
  itself. Loaded on demand.
  - On its own address any session ends itself
    with its work unfinished (`selfEndTarget`,
    `tools/end-self.ts`): the cell that read from its own flow
    that nothing comes to it (`lib/mesh/own-flow.ts`) is the one
    that ends it, and no other session may. A conversation a pi
    host holds is closed by its host once the turn that asked
    ends; a pi of its own quits then as it does once its hypha has
    ended, and is never signalled. Words that reach it before that
    turn is over, or a close that fails, leave it running, and a
    `carried-on` line and its hypha's Journey say so.
  - It first owes the work it leaves (`lib/mesh/remains.ts`), and
    a call that can't do a step ends nothing. Where its hypha's
    record names the person as asker and nothing it holds is known
    to have reached them, or names nobody and no cell is live on
    its mission, one row is laid for their say and the session
    waits on it. The row is the cell's own
    (`ends-unfinished-<address>`, a name mesh_wait refuses), and
    their say is their own answer to it, kept as it is taken
    (`wait.ts`): a row gone by any other hand is no say and is
    laid anew, and one say stands for one end. A plain yes they
    type in the session's window is that answer too
    (`tools/end-typed.ts`, `lib/mesh/typed-say.ts`), since on 17
    December one typed there was met by a second «Nothing ended».
    The harness's own judge reads it (`saysPlainYes`), never the
    session, and none is guessed: only their first line after the
    reply of a run in which the session was told its hold stands,
    or after a reply that ends on the ask to end word for word,
    whichever run wrote it, so the ask does what it says; never a
    line typed into a run under way, and none after a run they
    stopped or that failed. It is written where their press
    writes it, so the row leaves their list at once; they are
    told what their yes takes, and the session to call mesh_end
    again. Any other line takes nothing and changes nothing: the
    row stands as it was, and the session takes the line as work
    and tells them to type yes after it next says it means to end.
    On a row not confirmed at their side the ask is one question,
    whether the session may end, and only words of assent are read
    as their yes: «go ahead» and its like may mean carry on. A
    word of assent is read through one slip of the fingers there
    too, so «yees» is a yes.
    The session's log keeps each with their line whole, as
    `mesh-end-hold-typed-yes` and `mesh-end-hold-typed-unread`,
    the second with why it was not read as a yes, so the judge is
    widened on a count. A row they did not
    settle, laid while the record named nobody, is the session's
    own to take back once the record names a cell's address as who
    asked for the work, by an `asker` line written since or the
    cell its work split from, and nothing says the work may be
    theirs: the call says so, the hypha's Journey keeps a line of
    it where it can be written, and the end goes on as a cell's
    ask does. What says it may be theirs is read as a hypha's seal
    reads it: a line of their own in the session's log, a log
    that can't be read, and on a machine with a node, a node that
    names no cell as who asked the session's start. Such a session
    holds on its row whatever its record has come to say, as does
    one whose row was laid while the record named the person.
    Nothing tells a held session its record changed, so whoever
    writes the line asks it to call mesh_end again. No other row
    is in its reach, a row it can't take back still holds it, and
    word of the taking back goes to a steward as any settled row's
    does, unawaited.
    On a worker machine the row is written and said in the
    session's presence, and the steward is told as a courtesy:
    nothing confirms it is at the person's side, so the call says
    so, says neither kept nor that it holds the session, and ends
    nothing. Their machine's to-do daemon confirms it, by the
    word `laid` in the session's steer inbox
    (`lib/mesh/steer-laid.ts`): the machine's word
    alone, from its to-do program, naming the row's key and the
    saying it was laid for. It starts no turn and tells the
    session nothing; it marks the row for that saying
    (`lib/mesh/waiting-laid.ts`). A later call reads the mark: a
    row marked for the saying it was last written under holds the
    session as a row at home does; unmarked, it is not confirmed
    yet and the session rests. The first answer names no
    `Needs you:` line, which would be a second row for one hold
    once theirs is laid. So that no hold rests seen by nobody,
    the session is told once, in a line that starts its turn, of
    a row unmarked two minutes after it was written, on any
    worker machine, and puts the ask to them on its own
    `Needs you:` line, once; a later call then says that ask
    stands, word for word. The ask offers no yes typed there,
    which is awaited once and no longer after a later reply: the
    session says that apart, in one plain line, where it is told
    to. The two minutes bound a wait on the
    word (`UNLAID_AFTER_MS` there); a word that comes after them
    tells the session nothing and takes no ask back, so the ask
    may stand beside the row once their machine lays it. Such a row is
    not taken back where no steward was told, so their own answer
    by the presence still finds it. A record that names nobody
    has no row written on a worker machine where nothing shows
    they asked for the work: no line of theirs in the session and
    no word of its node that they asked its start. The session is
    told to write who asked, or to say what is open to the cell
    that started it or to need. Then its
    remains (what its hypha holds open by
    kind, its own words of what it learnt and leaves undone, and
    what it asks the person, which leaves their list as it ends)
    go as one question to the cells live on its mission, three at
    most: those on its hypha, above it, under it, and the cell
    its record or its node names as having started it
    (`lib/mesh/started-by.ts`). A cell is live there by the
    census a send reads, and on its mission by the hypha group
    its work puts it in, never one it only joined. It ends at a
    later call, once a cell they were put to answered; with
    `carryOn` it forgets them instead. As it ends so, it keeps in
    its own hypha's record who carries them, as `hypha tie` would:
    it `draws` from the hypha the answering cell extends, read
    from that cell's presence (`lib/mesh/remains-carried.ts`). The
    record of open work reads who carries a hypha from a tie and
    never from a Journey's prose, so until 18 December 2026 each
    such end read there as work nobody holds. A cell that extends
    no hypha, one no presence here speaks of and one on the same
    hypha get no tie, a tie that can't be written stops no end,
    and the Journey line says which of these it was. Any answer
    that is no proposal, from a cell they were put to, reads as
    holding them: an answer can't yet say they are not its own.
    Remains put stand for an
    end for a day, and only while the call brings no words they
    don't hold: otherwise they are put anew.
  - With no cell live on its mission, or none answering in two
    hours, the remains as they were put go to the network as a
    need, as a finding about the hypha's title, and it ends in
    the same call, the hypha left open with a Journey line that
    says who holds them. No tie is written then, since the cell
    is gone before any answer: a cell that takes such remains up
    ties `nourishes` to the ended hypha on its own, by hand. Its
    own process tells it once the two
    hours have passed (standing-widget's `flow.ts`). A need the
    network took and found no other cell for is put all the same
    (`lost` in the send's details says which); one that could not
    be asked ends nothing, and neither does an end whose line, or
    whose Journey line where no cell took the remains, can't be
    written.
  - Each end is one line of the machine's fallow record (`kind:
    "end"`, by itself, the question its remains went as, who they
    were put to and who took them, whether the person had their
    say), a file a UTC day under the state folder's `fallow/`,
    beside the readings that told it. A session on no hypha holds
    nothing a record names and closes at once, but for one told
    the person has their say first that then put its hypha down:
    the telling is the session's, so its next call is answered
    that the say still holds it, naming the hypha, and that it
    extends the hypha again and calls with `undelivered`, or once
    a row is laid, calls to read it (`lib/mesh/told-put-down.ts`).
    On 18 December two sessions so told each put their hypha down
    seconds on, and the one that called again was closed with no
    row laid. Putting a hypha down is never refused. The hold is
    over for good once another session extends the hypha, and
    holds nothing where the hypha is concluded or retired or the
    machine holds no record of it.
  - A session that ends for good by a choice, by this, by a
    Close, by its hypha's end or by a quit asked at its window,
    takes back the acts it holds for its person's word
    (`peer/asks-end.ts`, `lib/mesh/asks-ended.ts`): each is
    settled while its peer still stands, so the presence before
    its end and the one that says it ended both say no such want,
    and its hypha's Journey keeps one line of what was held. From
    that presence on it says `endChosen`, at every such end and at
    no other, since every end that is no reload says `ended`. A
    question, an answer left to read and a blocked line stand as
    they did, for the next session of its hypha. A park, a restart
    in place, a reload and a rollover keep every ask, and so does
    a quit a signal made, a host's stop, a quit nobody asked, a
    carry's close and one whose record can't be read: that session
    may be started again and take the answer. A reader lets an ask
    go once it hears the session without it; one that only sees
    the session vanish, as when its process is killed, still keeps
    the ask.
- `mesh_sprout`: start new work as a cell of its own, in one
  step, from words or a link (`lib/mesh/sprout.ts`). Its words,
  and its rule in the index of tools every session reads, tell a
  session to start a cell by its own judgement for a piece of
  work with an outcome of its own, asking nobody, unless a live
  hypha already holds it; a strict session is told no such rule.
  Every call says the `kind` of work it hands over, one of eight
  worded in the parameter itself (`lib/roles/kinds.ts`), and the
  kind chooses what the new session runs on: it goes to mycelium
  as a word of its own (`--kind=find`) and never as a model, the
  node lays it in the seed it hands the session, and the machine
  the session lands on turns it into a model by its own table
  (`lib/mesh/sprout-kind.ts`, `lib/roles/handed.ts`). So the call
  needs to know nothing of where the start lands. A mycelium or a
  node from before a sprout said a kind refuses the word and
  begins nothing, and the start is asked again without it, as
  before a kind was said. The answer to a start that began says
  whether its kind went with it. A call that reached the tool
  with no kind starts nothing and is told the kinds.
  It runs
  `mycelium sprout` from the session's folder, as the launcher's
  Start New Work and a terminal do, rather than asking the node's
  socket itself: the program judges the folder on this disk first,
  refuses home, and falls back to a plain start on an older node.
  A sprout naming no machine says it needs a cloud machine
  (`--need=cloud`), since a node weighs how new a machine's kit is
  only for work that needs one. Where the node refuses that, it is
  asked again as plain work and the answer says the node's line and
  the machine it fell to; a mycelium that takes no need on a sprout
  is asked again likewise. An ask that failed any other way is not
  asked twice.
  The new session makes its own hypha, which records that it
  split from this cell (`--from`), and runs in no window; the
  answer says how to join it. It asks the map for no tie.
  A session whose node is reached through the worker socket
  (`MYCELIUM_WORKER_SOCKET`), as a cloud room's is, asks less:
  mycelium refuses its whole ask where it names `--from`, since
  its node ties the lane to the session's own cell itself. On a
  machine beside its own it asks under a name (`--once`), the
  call's `name` or a fresh one, and waits five minutes, not two,
  for that machine to cut a tree. The answer is the lane's hold
  and machine, each taken only in a name's shape, and wherever
  mycelium ran under a name, that name: asked again under it, a
  lane that did begin is joined and none begun twice. A start
  below its own hold is answered before the lane's program
  stands, so it is said to be asked, not begun, and the node's
  finding says if it ends at once. Such a start names no folder:
  its node takes one only within the folder the asking hold began
  in, where a room cuts its trees, and only one its own account
  can read, so a zone's path, the session's own tree and the
  room's checkout are each refused. The answer to that refusal
  says the node's words of the folder and then what to ask, the
  folder left out or a room beside named with the zone, in place
  of mycelium's own command and of the same ask again. A start on
  a cloud machine beside its own always names a folder, since
  nothing of the asking session's is there: a zone, a repository by its
  host, or `none` for work with no repository. The folder's words
  say so, and the answer to a node's refusal of one that named a
  machine and no folder says the node's words and then those
  three, in place of the same ask again, and keeps a name the
  call brought. A call that
  brings a name where none is taken starts nothing, since
  mycelium would drop it without a word and the start would read
  as safe to ask again. A call may ask for the strict fence
  (`fence: "strict"`), for a session that will read, build or run
  what a stranger wrote: it goes to mycelium as `--fence=strict`,
  first of its flags, and where this machine's mycelium takes no
  such word nothing starts, since a start asked strict is never
  begun looser. The answer says the fence the node declared for
  the lane, its `fence` key, and says of a lane asked strict and
  declared anything else, or nothing, that no stranger's text
  goes to it.
  A call may say the keys of the taints its work tolerates
  (`tolerates`, `tools/sprout-tolerates.ts`). A machine declares
  a taint to keep work off it, and its node refuses a start that
  names the machine in words ending `ask again with --tolerate
  KEY`: one machine counted five such refusals in four sessions
  in a day, while the tool took no such word. Each key goes to mycelium as said and in order
  (`--tolerate=KEY`, `lib/mesh/sprout-tolerates.ts`), and a call
  that says none runs the command as before. The node judges a
  key: the tool holds no list of them and refuses only one that
  is not one plain word, of letters, digits and hyphens, so no
  word of a model's reads as a second flag; nothing is asked
  for such a call and no ramus germinated. A start that says a
  key is never asked without it. Where this machine's mycelium
  is from before the flag nothing begins, and where its node is
  from before the word the command's own sentence, `the node
  here is older than a sprout's --tolerate, so nothing was
  started`, is passed on whole: the start is asked neither as
  plain work nor as a cell of its own in its place, and a ramus
  named for it stands. A refusal that ends on the keys to ask
  again with is answered the node's words and then the call
  that says them, the keys the call said already first, with no
  name, since it is another ask, and, where the call named a
  machine, the call that names none; a name the call brought is
  kept. The parameter and that answer both say what tolerating
  costs: the work may be stopped or moved while its machine is
  stepped, so a key is for work that can be begun again. An ask
  again under a name says the same keys, as it says the same
  words, folder and machine.
  A refused `mycelium sprout -o json` ends 1, or 64 where its
  words asked wrongly, and prints the refusal last on stdout:
  the node's `{"Err"}`, or `{"Refused": {"code", "why"}}` for
  what the judging or a flow refused. Either is read as the
  refusal, the second by its `why`, and as nothing begun; a
  `Refused` that says no `why` in words is read by what stderr
  says, as any failed run is.
  A call from a session on a cloud machine may give the piece's
  `title`, for a piece of the hypha that session extends
  (`tools/sprout-ramus.ts`). The tool then asks the hypha
  workflow, over the bus, for a ramus of that title under the
  hypha, the words as its note: a live one that stands there is
  named, else one is germinated, and the session stays where it
  is. The sprout names the ramus and asks that the machine its
  lane lands on be given it to write before anything starts
  there (`--quest=ID --give`, `lib/mesh/sprout-ramus.ts`), and
  names no id for a hypha to be made under, since the lane makes
  none: its first words, the node's own, tell it to extend the
  ramus. No road fails for it. A machine whose mycelium prints
  no word for giving a hypha germinates none, and the piece
  starts as a cell of its own. Where its parser refuses either
  word all the same, or its node refuses in the clause `so
  nothing was started`, as one from before `give`, one that
  can't give the ramus and a node's own socket each do, the
  ramus germinated for it is regressed and the piece is asked
  again naming no hypha, under a name of its own, as a cell that
  makes a hypha of its own; the answer says what the piece
  became, what became of the ramus and, last and in marks, the
  node's words. An ask again under that name names no ramus,
  whatever title it brings. That clause is read only where it
  closes the refusal's opening, the asked node's own words, and
  is the only tell until a node's answer carries a key that says
  nothing began. One such refusal starts the piece no other way:
  a session extends the ramus already, and the answer says
  which. Any other refusal, and an ask that may have started,
  leaves the ramus standing and asks nothing more, since a lane
  may have begun for it, and the answer says how to regress it.
  With no ramus to name, since the session extends no hypha or
  none was germinated, the piece starts as a cell of its own and
  the answer says why. From a session that asks its
  node's own socket a title starts nothing, since that node
  gives no hypha on a sprout: the answer says to germinate the
  ramus and `hypha inoculate` it. Loaded on demand.
- `mesh_sense`: ask for word of something outside the machine
  rather than polling it ([`mesh_sense`](notes/mesh-sense.md)).
  Loaded on demand.
- `mesh_wait`: say that this session's hypha has something
  waiting on the person that only they can do, or with `done`
  that it no longer waits ([`mesh_wait`](notes/mesh-wait.md)).
- `show_person`: point the person at something to look at (a
  pull request, a page, a file, a diff) rather than open it, or
  ask them something with choices at the session's own window;
  a look that asks nothing back and would open only a session's
  window is refused ([`show_person`](notes/show-person.md)). It
  loads on demand.
- `person_needs`: read what waits on the person across the
  machine ([`person_needs`](notes/person-needs.md)).

## Intents

- **hold:** do not start what it names until its sender says
  the hold is over. If it holds up work of this peer's, or this
  peer cannot hold, answer it, saying what; otherwise no reply.
- **question:** answer its sender, briefly.
- **finding:** for whoever owns what it is about, saying what
  the sender checked it against; the owner checks it against
  the source, then notes it in their plan or journal. No reply.
  It wakes nobody: the owner reads it with its next turn. The
  one finding that starts a turn is a line the person typed,
  carried as a need by the harness to one cell's address: idle,
  that cell acts on it once the mesh settles, and parked it is
  woken for it (`lib/mesh/attention.ts`).
- **fyi:** context only, read with the next turn and waking
  nobody. No reply and no action.

A message with no intent, or one this version does not know,
is an fyi. Only what changes what another peer should do, or
concerns something it owns, is worth sending; progress,
acknowledgements and thanks are not.

What an intent asks is said by the harness under the peer's
words, in plain text, so a peer's line could read as the
harness's own. Where a line of a message, or of a hold as a
peer or a hand is told of it, opens as a sentence a delivery
says itself, it is delivered with «(in its words) » before it
(`delivery.ts`): a heading, a hold's end and how it closes, the
standing advisory, what an intent asks, the crossed realm's
sentence, a receptor's frame, and the glances' headings and
lines. What an intent asks is marked after a sentence's end
too, where the harness sets a second one. An opening is read
whatever its case, whatever blanks part its words, behind any
blank or unseen mark the mesh folds out of a line, and after
any way a line's end is written. No message is refused for it,
and no other byte changes. Any other of them further into a
line, or one behind a sign of quoting, is left as sent.

Known wrong: a peer can type the mark itself, which lessens
only its own words; another extension's standing sentences are
not among the openings; a heading's own fields (who from, who
to, the realm) are set down as the node gave them; and the hold
the person is shown before ending it carries its words bare.

## The Pieces

- `notes/`: a note for each longer piece of the mesh. The
  Language, Tools and Where the Mesh Lives link the notes of
  their own entries, and every other note is listed after this
  line.

- [Context, Not a Prompt](notes/context.md): a message never
  keeps a finished run going, and starts a turn only for what an
  idle peer has to do something about.
- [Attention, Never None](notes/attention.md): each message to a
  group is judged against what the receiving peer works on, and
  gets a glance, a note, an act or a turn.
- [Unanswered Questions](notes/unanswered.md): a question a peer
  hasn't answered is asked again, and `mesh_read` with
  `unanswered` lists those still waiting.
- [Subjects](notes/subjects.md): the subjects a session says it
  works on, which a need is routed by.
- [A Need Nobody Holds](notes/need-starts.md): a need no live
  cell works on starts a cell of its own, and what holds that
  start.
- [A Need Sent On](notes/need-sent-on.md): the cell a need
  reached says it is not its work with one word, and the need goes
  on by itself to the cell that holds it or a cell of its own.
- [A Need Passes By a Cell at Rest](notes/need-passes-by.md): a
  parked cell that sent nothing in the last day, or one on a sealed
  hypha, takes no need and is not woken for one.
- [A Need Takes No Cell by One Common Word](notes/need-one-word.md):
  a need wakes no cell that works on one word of it alone where six
  cells or more work on that word, and walks at most one cell by one
  word alone: turned away by it, the need goes on only to a cell that
  works on two words of it.
- [A Cell's Own Overload](notes/strain-need.md): a session put
  more by address in an hour than a cell can take puts one need
  about its own work, past itself, with no turn of its model.
- [Quiet](notes/quiet.md): attention decides what the model
  reads; quiet decides only what the person sees.
- [Damping](notes/damping.md): what a message is worth is held
  to what the receiving peer can afford.
- [Stop](notes/stop.md): a peer telling another to stop reaching
  it.
- [Leases](notes/leases.md): an expiring claim a peer holds on
  what it is in the middle of, and the folder its leases are
  kept in.
- [A Session's Hands](notes/hands.md): a fleet's subagent, on
  the mesh only as the hands of the peer that started it.
- [Routing](notes/routing.md): the groups the mesh picks for a
  message whose sender named none.
- [Steer](notes/steer.md): the person speaking to a session from
  outside its window.
- [A Steer's Acts](notes/steer-acts.md): stop, pause, resume,
  park, close, carry, fill, move and answer.
- [Pause](notes/pause.md): what a pause holds, one left for a
  session that isn't running, and a cell's hold.
- [The Person's Own Window](notes/own-window.md): where an
  agent's question, hold or pivot starts no turn, and what its
  sender is told.
- [An Ordered Carry](notes/ordered-carry.md): the one act that
  comes from elsewhere than the person: a carry its steer says
  the session asked of itself, or this machine's node chose.
- [A Hypha's Shared Folder](notes/shared-folder.md): the folder
  a hypha's sessions share, and how presence says it.
- [Retention](notes/retention.md): how long the mesh keeps what
  it holds before it lets go.
- [Who Is Still There](notes/who-is-still-there.md): whether a
  peer is still there, asked of the machine through the process
  its presence names.
- [The Node's Own Word](notes/node-word.md): what a session does
  for its machine's node alone, and how it knows a line is the
  node's rather than one signed with its name.
- [What a Peer Waits On](notes/what-a-peer-waits-on.md): what a
  peer waits on its person for, said in its presence as `wants`;
  with what wakes a resting session, the address a spawn signs
  with, the `landings` presence carries and the landing note
  the mesh sends to its repository's network.
- [Shared Hosts](notes/shared-hosts.md): each conversation in a
  shared host publishes its own presence; with how `mesh_end`
  closes its own, the move between plain pi and a host, and the
  `/host` command.

## The Realm's Bearing

What every session of a realm is to hold, the person's standing
words among it, is no hypha's: the realm's node keeps it as one
text, the realm's bearing, laid whole by `mycelium bearing lay
FILE` at the machine no machine made, by the person or an
unfenced session of theirs there, told to each machine that one
makes, and written read-only beside the node's socket as
`<realm>.bearing`. A session is told it as the realm's bearing and
never as the person's own words, since a session may lay it: a
line is theirs where it carries their words and their date.
Every session on the mesh reads that file as a
standing context (`lib/mesh/realm-bearing.ts`): its words are
frozen into the system prompt at the session's first turn, with
the opening of their sha256, and after a laying the session is
told once which lines no longer stand and which are new, against
the words in its prompt, or the words whole where that is
shorter. That is about 9 KB in each session's prompt. A session
reads the file beside the worker socket where its machine names
one, else beside its realm's own socket, so a session of another
realm reads another file, and none where that realm's node keeps
none. A subagent reads none: it is its parent's hands. No file
and no socket reads as not known, and what the session was told
stands. A group's bearing (`mesh_bearing`) is another thing: a
group's note, kept by a peer.

## Where the Mesh Lives

Under `$XDG_STATE_HOME/pi/agentic-harness.pi/mesh-workflow/`:

- `messages/`: one JSON file per message, written to a
  dot-file and renamed into place. A peer of the home realm
  hears them through the machine's node, hosted or in a
  terminal of its own, and watches the folder with `fs.watch`
  only while no node answers (`lib/mesh/node-transport.ts`).
  `PI_MESH_NODE=off` makes a pi hear by the folder alone,
  leaving the node running. The envelope is
  `{ v, id, at, from, to, intent, text, pid }`, with `re`,
  `supersedes` and `invite` when they apply; a reader ignores
  fields it does not know. Every session hears every file
  land, so a message's id says who it concerns where its
  sender can tell (`lib/mesh/hearers.ts`): the addresses it
  is to, and for an answer the peers its question reached and
  the one that asked, each followed by a `t`, before the
  id's eight hex digits
  (`<stamp>-<from>-<pid>-<address>t<address>t<8 hex>`). A
  session none of them is, with none of them parked beside
  it, passes the file by on its name, as it lands and at
  each look after: nothing of it is read or parsed. An id
  names nobody where the message is a hold or ends one,
  replaces another, goes to a named group or to everyone
  here, answers a question that can't be read or was put to
  a group, or concerns more than six; such a file, and every
  file of a session on a harness from before this, is read
  by every session as before. The peers parked here are
  kept between landings and read again when the markers'
  folder changes and at each minute's look
  (`lib/mesh/parked-here.ts`), so a message carried in for
  one still wakes it. While a parked session's presence can't
  be read nothing is kept and every file is read; one still
  unread after a look ended parked, and is heard from then by
  the addresses its marker names. A `.read-<address>` marker
  per peer records the last message it was handed, so a reload
  catches up on what arrived while it was away; a peer that
  has never read catches up on the last hour. A catch-up lists
  the day folders only from the day of where it starts, since
  a message settles into the day it was stamped on and the
  days before hold nothing newer. It lists and reads them off
  the thread, a few files at a time, since a host's every
  conversation waits on it. Each message it lists is taken on
  the read front before it is read, so what the watcher takes
  meanwhile is routed at once and the read marker still never
  passes a message being read; the minute's look waits until
  the catch-up is done. A peer watches
  before it catches up, so what lands between the two is not
  missed, and looks in the folder again once a minute and as
  each run ends for anything its watcher never reported, since
  the kernel drops watch events when its queue fills. A file
  that look reads as no message, one torn or waiting to cross
  into another realm, it reads again only once the file's
  inode, ctime or size has changed, so one caught half written
  is still taken once it is whole, one refused is read once
  its mode lets it be, and one it couldn't read for a passing
  reason is read again at the next. One the catch-up
  held as couldn't be read now is let go once a look reads it
  as no message, its file gone since. The minute's tick is
  passed over when a look ended within half a minute before
  it, so a look that holds the thread past its minute is never
  followed at once by another. On a
  machine whose node names a worker socket, as a cloud room's
  does, a session writes no file of a message it sends: it
  stamps the message, holds it in memory for its own reads and
  hands it to the node, whose write is the only one
  (`lib/mesh/worker-sends.ts`). There the folder is the node's
  own store, and a file the session wrote first lay in it for
  every session on the room whatever the node then said of the
  send. A send the node refuses, or that never reaches it, is
  held no longer and told to the session, naming it and saying
  that nobody has it; one still unanswered when the session
  reloads or ends is in no folder.
- `recalls/`: one file a UTC day, a line for each recall: who
  asked, the need's words that a record says, each record named
  with the cells on its hypha then, how many records were read,
  and whether the tool or a need asked (a lost one, or one a
  single word found a cell for)
  (`lib/mesh/recall-kept.ts`). No passage is kept. It goes with
  the day's needs, a week on.
- `bearings/`: one file per named group that keeps a bearing,
  `{ group, version, keeper, when, text }`, named for the group
  with a dot for each `/`, written whole and renamed into place
  by the session that laid it or first heard it laid here
  (`lib/mesh/bearing.ts`). No node keeps a record of it.
- `presence/`: one file per peer, by session id, so its groups
  survive a reload and a restore
  ([Presence](notes/presence.md)).
- `leases/`: one file per peer, by session id, holding its
  current leases, so each peer writes only its own
  ([Leases](notes/leases.md)).
- `runs/`: one file per fleet or review round, written by the
  session that started it (through subagent-workflow and
  review-integration, not this extension), so the launcher
  reads a session's runs through the node as `run:<id>`. Each
  holds `{ v: 1, runs: [run] }`, the list being what the
  node's folder source reads. A run has its `id`, unique on
  the machine (`fleet.` or `review.` and its run id), its
  `kind` (`fleet`, `council`, `judge`, `critique`, `audit` or
  `stack`), said again as `run.kind` since the node serves
  every record with `kind` set to its own kind, `run`, its
  `parent` session id, what it is `about` (the
  change's label, or the fleet's run id), its `state`
  (`running`, `done`, `failed` or `stopped`), `since`, `ended`
  once it has, `at`, `pi.cost.usd`, and its `members`. Each
  member has its `id`, its supervisor's `state` (`queued`,
  `running`, or the state it ended in), `model`, `persona`,
  `usage` in the four `gen_ai.usage` token names and
  `pi.cost.usd` once it has ended, `answer` (its result's
  path), `since` and `ended`. A file is rewritten when what it
  says changes, looked at every 5 seconds while the run goes
  on, and goes a day after its run ends, or a day after it was
  last written for a run whose session ended under it.
- `told/`: one file per overlap a peer told another of, by
  teller, holder, kind and subject, so every process of the
  teller, its hands among them, sends that fyi once an hour.
  Files past their hour are removed as another is written.

A session with `PI_MESH=off` stays off the mesh altogether, as
one kept nowhere does: it joins no group, hears nothing and
claims nothing. A session on a small personal plan runs so, since
the machine's holds and questions could otherwise start turns on
its allowance.

## Not Yet

- A pi begun whole inside a fence that empties the runtime
  folder sees no `<realm>.bearing` there and reads no standing
  words. A session under way when its harness first reads the
  bearing has no words in its prompt, so it is told them whole
  once and whole again at each laying. On the machine no machine
  made, the node and an unfenced session are one account, so any
  unfenced session there can lay a bearing: the node's log and
  the sum each session is told say that one was laid, not whose
  hand laid it.
- An overlap is sensed between sessions on one quest, and
  between cells whose pushed heads git can't join; a new hypha
  is told once of the cells whose titles read nearest, a guess
  right about half the time. Two hyphae after one outcome under
  unlike titles, and work not yet pushed, are still found by the
  cells in talk or at a merge; `mesh_settle` records what they
  then settle. A
  session at rest that holds a quest is not named to a newcomer,
  nor is one past a link that is down. A session hears of a
  joiner at its next prompt, never mid-run, and a saying reaches
  another machine only as fast as the node shares the quest's
  folder. The quest workflow still says, at a load, that another
  session on the same machine has the quest
  (`extensions/quest-workflow/peers.ts`), beside this.
- A group's bearing is kept only on machines where a peer laid
  it or heard it laid: a peer joining on a machine where nobody
  was in the group is handed none, and nothing asks the keeper
  for it. A peer its work puts in a group, which never joins,
  is handed none either, though a join names it. Two machines
  that each missed the other's laying can keep different
  versions, and a keeper laying from a machine that is behind
  lays a version the others drop: nothing heals that but its
  next laying from a machine that heard the last. Two sessions
  laying at once on one machine take no lock, so the later
  write stands there. A peer that writes a bearing's opening by
  hand, in its own name, at the kept version, replaces it where
  its address sorts first: the tool lays no such thing, and
  nothing stops a message that does.
- On a cloud room a session still writes the node's store beside
  its messages: its read markers, its leases, the runs, landings
  and led areas it keeps, each group's bearing, and its presence
  before the node writes that again. A subagent's hand and the
  pineapple's holds send through the folder too, with no word to
  the node, and a machine hold is mirrored into each other
  realm's folder the same way.
  Each wants a place of the session's own, or a word on the worker
  socket, before the store can be closed to a worker's writes.
- A node that holds a worker's connection and never answers a
  send leaves it undelivered and untold for as long as it does:
  the link has no clock on a reply.
- A change lease covers files, not a pull request in progress.
- A stop is set with `mesh_stop`, not yet read from plain
  words such as "please stop".
- Damping has no floor: nothing gives a turn to a peer that rests too
  early.
