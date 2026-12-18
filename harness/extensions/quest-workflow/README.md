# quest-workflow

The hypha extension: one hierarchy of hyphae. Replaces the
old asks/sidequests/issues/PR-notes substrate with a single
hypha model: campaigns (hyphae), rami under them and
free-standing anastomoses, with plan, research, brief and
report documents living underneath.

## Tool

One tool, `hypha`, with action verbs. Every verb below is
shipped and tested.

- **Lifecycle**: `germinate`, `extend`, `retract`, `show`, `list`,
  `tree`, `expand`, `regrow`, `reclassify`. `regrow` returns a
  concluded or retired hypha to active: the loaded one, or with an
  `id` another where it lies, the session staying on its own.
  A reopen by id is one `undo` takes back, and its answer names
  the priority the seal left, which it doesn't restore.
  A `germinate` on a cloud room asks the room's node to share the
  new hypha, the hyphae above it first and the top one first
  (`mycelium share` with the id alone), so the machine that made
  the room takes it up and a file of the hypha opens there. It
  asks once the create's turn has ended, so a slow node holds no
  other conversation's hypha calls, and its answer is said after
  the create's own: shared, with the node's sentence; shared
  only as a hypha above another, its README alone, where a node
  new enough says so in its word for how the share stands, with
  who to tell; not yet,
  where the room's mycelium is from before a session could ask;
  not known, where the node gave no answer in ten seconds or the
  call was stopped; or what came back, quoted last and in marks,
  beside the command that asks again. The hypha is made whatever
  the node says, off a room nothing is asked, and
  `PI_QUEST_SHARE=off` asks nothing anywhere
  (`verbs/shared-where-made.ts`). A hypha a sprout's start makes
  is asked for the same way, once its marks are written,
  and its first words say what came of it, naming what stands in
  marks a report. Its own hypha replayed is asked for again, since
  the start that made it may have ended first; a live hypha it
  joined is not asked for by that start, being its maker's. A
  hypha made on a room before either asked is asked for by the
  first start of a session on it, on screen or hosted, a sprout's
  later starts among them: off the start's own path, with nothing
  said in the conversation, and kept in the session's log, with
  the room, once it and every hypha above it are heard shared, so
  no later start of that session on that room asks again
  (`sessions/shared-at-start.ts`). A room from before a session
  could ask is asked again at the next start; a refusal is one
  line, in a host's log or as a notice on a screen; the session's
  end stops an ask under way.
- **Document stage**: `forage`, `colonise`, `fruit`,
  `sporulate`, `abort`, `focus`, `unfocus`. `colonise` accepts a
  `kind` override to correct a document kind before its id is
  minted.
- **Priority and rank**: `feed`, `starve`, `drive`,
  `park`, `defer`, `top`, `bottom`, `bump`, `sink`,
  `before`, `after`, `renumber`. The hypha tool offers none
  of the seven that rank one hypha above another, since a
  hypha keeps a growth and no place in a queue; the name the
  tool had still takes them.
- **Ties**: `tie` keeps on a hypha's front matter the hyphae
  it is tied to, each by its cause (`fuses`, `nourishes` or
  `draws`), `untie` takes one off, and `tie` with no `ref`
  reads the web around a hypha from both ends
  (`ties/tie.ts`). A hypha this machine holds no record of
  is tied to by its whole long id, written as given, since
  a tie is its keeper's claim alone; a bare tag needs a
  record here. `show` and `tie` say such a tie as kept and
  unread here, and `untie` takes it off by the same id.
- **The machine's queue**: `queue-first` marks the hypha `id`
  names with `queue: first`, so its sessions' builds and checks go
  ahead of other agents' bulk work; `queue-normal` takes it off.
  Either works on any hypha, loaded or not, and journals it.
  Priority could not say this: 14 hyphae sat at driving on 25
  October when one lab's builds were to go ahead.
- **Structural edits**: `rebranch` (single or comma-
  separated batch), the `autolyse` / `regress` sweep (an
  `id` naming hyphae not loaded here), and `undo`. All
  structural edits are atomic and journalled so `undo` can
  reverse them, but for the sweep's removal of each hypha's
  scratch folder: its `undo` restores status and priority
  only, and both its answer and its dry run name each
  folder that goes. `rebranch` and the sweep take a `dryRun`
  preview; `undo` has none, and given one it refuses and
  says what it would reverse. Every session shares the one
  journal, and each entry says whose it is, so `undo`
  reverses only the calling session's own newest change.
  It refuses when the session has none, or when another
  session has changed one of its hyphae since; an `id`, if
  given, must be one that change touched.
- **Dry runs**: an action that can't preview refuses
  `dryRun: true` and does nothing, rather than dropping it
  and acting for real. That includes `sporulate` and `abort`
  of a document. The list of actions that preview is
  in `dry-run.ts`. `autolyse` and `regress` of the loaded
  hypha, named alone by its id, read its close and change
  nothing (`verbs/conclude.ts`): what would refuse it, in the
  words the close itself is given, judged as a call that
  gives no reason and raising no row; its scratch folder and
  its temporary folder by path, how many entries each holds
  and whether the close removes them or leaves them, with
  why; each tree on this machine with the work git reads in
  it, uncommitted or on no remote, and whether its provider
  would be asked to release it or it would be left; each
  document and the stage it would be left at; and it ends by
  saying it was a dry run. Each is read by the function the
  seal judges with, asked to list only. It asks the changes'
  hosts and the node as a close does, and says what it does
  not read: what waits on the person, parked sessions and
  sprouted lanes. A list that names the loaded hypha among
  others is the sweep's preview, as it was.
- **Aliases**: `alias-add`, `alias-remove`.
- **Orchestration**: nothing writes the `orchestrator` mark and
  no session answers to one: `orchestrate` refuses and names `works-to`
  (Works to, below), and `unorchestrate` clears a mark the
  hypha `id` names, else the loaded one, still carries from
  before 16 December. A marked hypha's session leads nobody:
  presence names no session above another, and a session
  reads a Context as its standing rules only from the hypha
  its own README names (Works to, below), with its own after
  it where its README says `context-stands: true`. A mark
  hands none down. No
  marked hypha is listed for the desktop: an
  `orchestrators.json` an earlier install left in
  quest-workflow's state folder is emptied at the next hypha
  action or session start, kept in its place for whoever
  watches it, and written never after.
- **Mission**: `mission` states what the cell of the hypha `id`
  names, else the loaded one, is for and what ends it, in the
  hypha's README: `note` is the purpose in one sentence, `until`
  what ends it, or `role` keeper, owner or lead for a cell that
  stands with no end. The session with the hypha loaded states
  it as its cell, any other as its starter; the newest statement
  is the one read, each one stated anew is counted, and a half
  not said again is kept. Each text is one line of at most 240
  bytes, a credential said as its kind; one past the bound, both
  ends at once or a fourth standing is refused with why, since a
  node says a mission whole or not at all. A text past the bound
  is told how many bytes past, and one past it by its closing
  full stop alone is kept without that stop. With none of the three
  it reads what is stated and says how to state one. It asks
  nothing of a hypha that states none, and takes parameters the
  tool already declared, which every session sends each turn.
  A cell's own mission resists change: the cell that stated one
  changes it only with `reason` the new word that changes it, as
  it was said. With none, nothing is written and the cell is
  told to put work beyond its mission to the network as a need.
  The word is looked for in what came in to its session since
  (a line the person wrote, a peer's message;
  `lib/internal/session/word-came-in.ts`), and the change is
  written either way: the Journey keeps the word beside it,
  with who said it, or as one this session's log does not
  hold. Nothing is refused on a word not found, since one
  really said can lie where the look doesn't reach. A session
  the hypha's record doesn't name states it freely, and a cell
  takes one so stated as its own once. A statement that holds
  a name its cell coined (an id, an address, a path, code) is
  refused, the first included, with each name it holds, and told
  to say what each thing is; `reason` alone keeps a name, since
  it is the word as it was said, which a cell is told beside how
  to state one anew and in a refusal beside a word; one a hand or an older harness left so is said
  again in words that read cold on no word, once, since what
  it is said into reads cold. A `germinate` that
  puts its session on the new hypha answers with how to state
  its mission before other work, and a peer's works-on line
  says the stated purpose in the summary's place.
- **Lines**: `lines` reads the lines the person typed that the
  hypha `id` names, else the loaded one, holds whole
  (`lib/internal/quest/documents/person-lines-said.ts`): how many, how
  many have nothing live against them, and each as he typed it,
  those with nothing live first (`limit`, default 10). The
  harness keeps them as each is read
  (`extensions/line-needs-workflow`); the hypha's cell sets only
  what stands against one, named by `query`, the start of its
  sha256, with `status`: live, which is refused unless it names
  the `machine` a behaviour was read on, when (`since`) and the
  check that read it (`note`), or dropped, with why (`reason`)
  and whose word (`name`). Merged is no state. A state is
  journaled by the line's sum, never its words, and `show` says
  the count under the hypha's page. It takes parameters the tool
  already declared.
- **Told its mission**: a session with a hypha loaded is told
  what the hypha's cell is for and what ends it, or that the
  hypha states neither and how to state it, as a standing
  context (`wiring/mission-told.ts`): in its prompt where it has not
  yet talked, once as a message at its next turn where it has,
  and once more when the mission is stated or stated anew. It
  refuses nothing, and says so. A cell's own is told as what it
  weighs everything that comes in against: what a peer's message
  or a need asks beyond it goes to the network as a need, a line
  of the person's beyond it too, done here where no cell takes
  it. Only the session whose own work
  the hypha is is asked to state one; one stated from outside
  the hypha is said as that session's ask. Each text is quoted,
  and a character nobody sees is said by its number. A session
  on no hypha, on one that is concluded or retired, or whose
  README can't be read hears nothing; one already told keeps
  what it was told while the README can't be read, and hears
  that there is none to work to once its hypha is put down or
  over.
- **Said only where the tool wrote it**: the records lie where
  every session's shell writes attachments, so a fenced command
  can write any hypha's README, and a Context it wrote was said
  to every session working to that hypha as rules. No fence row
  closes that, since a command that can write a hypha's folder
  can move it aside and lay another of its name. So the parts of
  a README said as instruction (its Context, its title, its
  mission and who asked, the hypha it works to) are said only
  where this machine's hypha tool wrote them
  (`lib/internal/quest/documents/vouched.ts`). As the tool
  writes a README it keeps a sum of each part its own change
  moved, a file a hypha, in quest-workflow's state folder, which
  the agent fence holds read-only inside; a part whose kept sum
  no longer matches is held. A held Context is not said as
  rules, a held `works-to` is not followed, a held mission or
  title is not said, and each time the session is told the
  cause and the way on: the hypha's own cell says the part anew
  with `section`, `mission`, `config` or `retitle`, from what it
  knows and never by copying what stands there, and a session
  that only works to the hypha tells that cell once. The person's
  edit by hand is held the same way. Each hold is one
  `hypha-part-held` entry in the session's log, the hypha and
  which part and never its text, once a session. Left unjudged,
  and said as before: a README another account owns, as the
  node's own account lays on a machine where it has one, since
  no session's command makes a file of that account's; a part no
  sum is kept of, which this machine's tool never wrote, as a
  README the share laid is; and a carried copy of a README
  above, whose folder the fence holds read-only. Those wait on
  the node's word of what it laid. A README standing when a
  machine first runs this is taken as it stands, once, by a
  pass over the records whose mark lies with the sums: it
  trusts what stands that day. The sums hold against a command
  run through the fence. A seat's own shell on a machine that
  is itself the fence writes them as pi does, so there they
  tell only a plain write from the tool's. pi's own `write` and
  `edit` tools vouch for nothing.
- **Steward**: `config` with `ref` `steward=true` makes the
  hypha `id` names the person's steward, and `steward=false`
  clears it. Its session carries what needs the person from
  every hypha below it, up to the next steward, apart from who
  orders their work; while a live session signs with its
  address, each of those sessions names it in presence as
  `stewardedBy`, and the mesh's `person` reaches it.
- **Works to**: `config` with `ref` `works-to=QEST-…` names,
  in the README of the hypha `id` names, the hypha whose
  Context section its sessions read in their prompt as
  standing rules (`orchestration/standing-rules.ts`), and
  `works-to=` clears it. Any hypha may be named, marked or
  not, above it or not: it is the hypha's own pull, the
  hypha it names is told nothing and orders nothing by it,
  and it stands whatever mark is set or cleared. One this
  machine holds no README of is refused, and a carry takes
  that README with the hypha's own.

- **The node is told of no orchestration**: until 16 December a
  session with a marked hypha loaded told the mycelium node which
  hyphae it headed (`mycelium orchestrates`), every five minutes.
  Nothing asks it now, and a claim a node still holds lapses there.
- **What a session is doing**: after each hypha action, each
  write to the focused plan and each start, it says (through
  `lib/internal/quest/sessions/doing.ts`)
  the focused plan's next item and the hypha's newest Journey
  line in `doing/<session>.json` under the state folder,
  rewritten only when either changes, removed with no focused
  plan or at the session's end. The mesh puts it on the
  session's presence as `doing`, for the map.
- **Hypha index**: every open hypha is listed the same way in
  `quests.json` beside it, for the launcher's Agents place:
  its id, address, short name, title, Summary, kind, status,
  priority, rank, parent, its
  documents with their stages, its attached sessions, `resume`
  (the session a closed hypha reopens in, its folder, and `at`,
  when it was last live by its log or its presence), `start`
  (the folder `inoculate` would open it in) and `updated`. A hypha
  a worker machine left behind also says `leftBehind`: the machine it
  was found `on`, when it was last `written` where the node
  still says, and when home's node had it `takenUp`. It is one
  that began on a worker machine, that no living session names
  and that went a day with no write, by the node's one read of
  the hyphae it took up (`lib/internal/quest/discovery/left-behind.ts`),
  asked once a pass; its priority stands, no file of it changes,
  and a pass the node gives no answer to keeps the `leftBehind` the
  list holds, except on a hypha a session runs on here. What a
  session is doing stays in presence. A session started with
  `QUEST_WORKFLOW_AUTOLOAD_ID` loads its hypha and marks
  nothing: no start asks for a session above others.
- **Sessions**: `session-attach`, `session-detach`,
  `session-rename`, `session-audit` (report any session active on
  more than one hypha). Loading a hypha, and each start on one,
  detaches the session from every other hypha it still reads active
  on, as a straggler of an earlier run. A `session-attach` marks its
  record `deliberate`, so that one stays active beside the loaded
  hypha through a reload or resume, and the audit doesn't count it;
  any detach clears the mark. A session that detaches itself from
  the hypha it has loaded, or still waits to load, puts that hypha
  down too, since each start attaches a session to the hypha it has
  loaded. Its log then says which hypha it left, as the log of a
  session that retracts does, so a later start standing in that
  hypha's folder or tree leaves it down; loading any hypha, or a
  spawn for that one, takes the word back.
- **Working trees**: `tree-add`, `tree-adopt`, `tree-list`,
  `tree-release`, `tree-expand`. `tree-add` scaffolds a fresh
  worktree the hypha owns and auto-prunes on conclude; `tree-adopt`
  registers an existing tree the hypha only references and never
  auto-prunes. `tree-add` names its tree by `name`, else for the
  hypha; where the hypha's own-named tree stands here and another
  session added it, a call naming none is cut a tree beside it,
  named for the hypha and the asking session, and one that can't
  be is told to pass `name`.
  A session's record that is detached blocks neither
  a prune nor a `tree-release`, unless a pi on this machine still
  runs that session or may, as one does whose session loaded
  another hypha, was swapped for another or is held parked (asked
  by the process its record names and by the session's id, as a
  carry's arrival asks; what can't be told keeps the tree); one
  still attached within the tree blocks both, the sealing
  session's own included. The refusal says why each stands and the
  road that takes the tree: once each such session has ended,
  `tree-release` from a session outside it, and `session-detach`
  for an attached record whose session is already gone. A
  `tree-release` reads every hypha afresh, so on a host whose disk
  is slow it is refused until the read answers. A `tree-release`
  of a tree whose folder is already gone also clears the entry its
  repository still keeps for it, that one alone, where the tree's
  repository, the one the session stands in or that of another
  tree of the hypha lists it; its branch stays, and the hypha need
  hold no record of the tree (`verbs/tree-ended.ts`). An entry
  locked by hand, or by a cut within the hour, stays. Short of
  cutting a tree at the same path again, nothing else a session
  may run clears one: a prune takes every gone tree's entry in the
  repository and is refused. Gone is the folder not standing at
  that path, as git judges it, so a tree moved by hand and never
  repaired, or one on a disk not mounted, loses its entry and the
  staged work that entry holds, as a prune would take it; an entry
  at a commit on no branch has that commit said whole in the
  answer, since the entry was its only name. A `tree-release` that names a
  `machine` acts on nothing here: it asks this machine's node to
  ask that machine, which the session was carried from, to let go
  the trees its carry left there, or the one `cwd` names by its
  whole path there, and says what that machine answered of each
  (`lib/internal/quest/workspace/tree-there.ts`). That machine
  judges by its own records alone, the hypha's records of trees
  there stay, and an answer that never comes is said as a settling
  that may run there yet. It waits on a node outside the tool's
  shared turn, so it holds no other call. A conclude or a retire of the
  loaded hypha tells the provider of each tree it prunes that the
  tree's work has `ended`, and so does a `tree-release` with no
  force of a tree whose hypha reads sealed (`verbs/tree-ended.ts`):
  a provider that would refuse a tree holding uncommitted work may
  then keep that work whole somewhere of its own and remove the
  tree. Every `tree-release` hands its provider a way to say what it
  did beyond removing the tree (`say`), forced or of a live hypha
  too. What it says is written to the Journey as it
  is said, at most eight lines a tree, and repeated in the answer;
  `say` throws where the Journey can't take a line, on a ninth,
  and on one that says nothing. That its work has `ended` is said
  only to the provider the tree's record names, of a tree no other
  live hypha tracks, with the hypha's sessions read whole, and only
  once the machine says nothing else stands within the tree,
  whoever's hypha it is (`verbs/tree-stood-in.ts`). A live session
  there keeps the tree, as one of the hypha's own does: one, of any
  realm, whose record names a folder in it and that a pi here runs,
  a holder keeps parked or a host keeps on its roster, or one of
  this machine on the mesh with its folder there. So a cell
  sprouted into a tree another hypha cut keeps its folder and the
  work it holds there, and the answer names it. The word alone is
  withheld, and the tree goes as it always did where it holds no
  work, for a session of another hypha that has ended and that a
  restore or a wake brings back (nobody closed it, or it was lost
  or parked within a day of the later of that and the boot; the
  answer says until when); for a process of this account that works
  in the tree, runs a program kept in it or holds a file of it
  open, read as the sweep reads them before it takes a tree
  (`lib/core/work/busy-among.ts`); and for a read that failed, a
  session nothing can be told of, or processes that can't be read
  at all, as from a room's pi or a fenced command, which count
  theirs in a namespace of their own. A release that then fails
  says which, and what frees the tree. One session record this
  harness doesn't read withholds the word only for a tree it names
  a folder in, or for every tree where it doesn't say its folder,
  until the file is mended or removed. The asking walks every
  process, so the hypha's own record and the stop are read again
  once it has answered. A live hypha's `tree-release`, and a
  forced one, hand over `say` alone, and the built-in provider
  reads neither. Once its provider has answered, a `tree-release`
  looks at the tree's folder before the hypha's record goes
  (`verbs/tree-ended.ts`): where it still stands the tree is
  refused as not released, its record kept for a second release to
  name it by and the release noted as blocked, and the answer says
  what the folder holds at its top and which provider to tell. A
  hypha's pruning at its end still takes the provider's answer as
  the tree gone. That pruning (`sessions/trees/trees-at-end.ts`) releases
  only the trees on the machine it runs on, so it is asked a
  second way, by no session: the machine's sweeper lists each tree
  of a hypha that is sealed, or is live and has had no live cell
  on any machine for seven days, and asks the same release, with
  no force, of those it listed a day or more before
  (`sessions/trees/ended-trees-swept.ts`). It takes nothing where this
  machine's node gives no word of how sessions stand, or a
  presence file reads as none while no node says its session
  ended; a cell present that says it extends the hypha keeps its
  trees, and a tree its provider refuses, or couldn't be told its
  work has ended, stays, said with why. The Journey's line of a
  take carries what the provider said it kept and where. `tree-adopt`'s
  answer says that adopting wrote no tree record,
  so unless a tree record names this session on the tree, a carry
  of the session to another machine is to be counted on leaving
  it behind; that its branch is pushed first; and that what stays
  goes only with a carry of the whole hypha, where it is on a
  branch and has an origin. Both accept a `cwd` parameter, so you
  scaffold or adopt from any session without changing its
  directory: point
  `cwd` at the repo to scaffold from, or at a path inside the tree
  to adopt. `tree-release` and `tree-expand` take `cwd` the same way,
  as a path inside the tree to act on; with several trees on the
  hypha they refuse rather than pick one, and a path that names
  none of them is refused with the list. A tree whose record names
  another machine is that machine's to release or expand, with one
  exception: a tree the hypha cut whose folder stands on this
  machine, with no record of this machine's at its path, is
  released here. A tree moved between machines stands so wherever
  its path is the same on both, since only cutting or adopting one
  writes a record. It gets a plain release and no more
  (`verbs/tree-ended.ts`), since only its path says the folder
  here is the tree the hypha cut: force isn't taken for it, its
  provider is never told its work has ended, and one its provider
  refuses is answered with what to do that needs nobody's word.
  No record is dropped, and the answer names the machines whose
  records stay and says the folder each names may no longer stand
  there. `tree-expand` pointed at
  a git tree the hypha has no record of adopts it first, as
  `tree-adopt` would, refusing one another hypha holds or a
  repository's main checkout, since adding a zone changes nothing
  already checked out. Neither verb asks force for a main checkout
  the session asked the work tool for, which is what that tool's
  tree is wherever it is a clone of its own, as on a cloud machine:
  nobody shares it, and the guard cost such sessions 5 refusals in
  2 of them in a day, to 17 December. The working layer says whose
  a tree is, over the bus (`own-tree.ts`), by the reading a
  `work` call that names no tree chooses among; a snapshot, a
  carried tree, another session's tree and any other main checkout
  are refused unforced as before, and so is one another hypha
  holds. The write gate's own adoption does not ask, so a write
  into such a tree the hypha has not adopted goes ahead untracked.
- **One live session at a tip**: `extend` and `inoculate` refuse to
  put a second live session on a hypha, and say to germinate a ramus
  for a piece of its work, or on a room to start it with
  `mesh_sprout` and the piece's title (`sessions/one-at-the-tip.ts`,
  judged by `sessions/at-the-tip.ts`). That call asks here, over the
  bus, for the ramus: a live one of that title under the session's
  hypha, else one germinated as the tool's own `germinate` makes it,
  and for it to be regressed where no lane began for it
  (`sessions/ramus-asked.ts`). A session
  counts where its record reads live here or a cell present on the
  mesh, on any machine, says it extends the hypha; a handover, a
  record nothing can probe and an `inoculate` that only reaches the
  live session go on. Sessions already sharing a tip are left. A
  session that retracts holds the tip no longer: the hypha's list
  says it detached, its own record is moved off the hypha, so its
  presence says none (`sessions/put-down.ts`; `sessions/README.md`
  says how), and its later starts leave the hypha down. A refusal
  over a cell on another machine names that machine and says to
  ask again.
- **Terminal spawn**: `inoculate`, `spawn-tab`, `spawn-pane`,
  `spawn-window`, and `reopen-sessions` with `force`. Each takes
  `terminal`, `layout` and `nesting` for the call and
  `dryRun` to see the decision without opening anything;
  otherwise the person's `terminal` settings decide, by
  hypha, by project or by default, and the answer names the
  layer that chose. The command is typed into a login shell
  so the person's startup files put the right pi on PATH.
  A spawn that reopens a session (`pi --session`, given or
  picked) opens where that session ran, even over a `cwd`
  the call names, since pi finds a session by id only among
  the logs of the folder it starts in. Any other opens in the hypha's newest tree, else its latest
  live session's folder, else a tree's repo, else the
  checkout a leading hypha's newest tree was cut from, else
  the spawning session's folder when it is in a repo (its
  checkout, when that is a linked worktree), and only then
  home. It never opens in the hypha store or inside a parent
  hypha's tree, which is that hypha's alone, and says which
  chose: pi loads a repo's
  AGENTS.md only when it starts inside it, and a new builder
  ramus has nothing of its own yet.
  `reopen-sessions` gathers tabs with no window to hold them into one
  new window, and counts a session reopened only once its pi
  has started. A lost session pi never saved, since it was
  lost before its first message, has nothing to resume:
  it starts a fresh pi on its hypha in its folder
  instead, says so, and stops offering it once a session is
  running in its place. See the terminal library's README for
  the settings.
- **Sixteen at a call**: `reopen-sessions` with `force` opens
  the first sixteen lost sessions and names any left by id,
  with their lines; a call given those ids opens them, and
  retakes none of the first sixteen still on their way back.
  Until 8 December it opened none past sixteen and handed
  every line back.
- **Replaces a window, never adds one**: before `reopen-sessions`
  with `force`, or a `inoculate` that resumes a session, opens anything,
  it asks the machine's node what it holds (`mycelium held`). A
  session a holder still runs is left alone; one held parked is
  woken in its own window, and one a running pi host holds parked,
  for an idle park or because its process ended, is woken through
  its park's wake file and answered as one the host holds open,
  never refused (#2483); and for the rest, every window still
  showing it with no pi left under it is closed: the holder's, and
  any kitty window marked `pi_session=<id>`. A window it opens
  itself ends with its pi (`exec`), carries that mark, and sits
  on the workspace of the window the session last had, else its
  asker's, by title among the windows there, none kept first
  (`window-place.ts`). Off
  Linux, and with `PI_SETTLE=off`, as the tests set, it settles
  nothing.
- **Reopen through the launcher**: `reopen-sessions` with `force`
  first hands the sessions pi saved to the desktop's launcher
  (`qs ipc call sessions reopen`), which opens them one at a
  time, each back on its workspace in its place, so one placer
  orders the screen. It doesn't when the call names a terminal,
  layout or nesting, in a realm other than the machine's home
  one, or with `PI_LAUNCHER=off`, as the tests set. What the
  launcher doesn't take, every one when it doesn't answer, and
  a session pi never saved open as above, two seconds apart.
- **Spawn through the launcher**: a `inoculate` the settings would
  open as a kitty window of plain pi, on this machine, goes to
  the launcher the same way, so it places that window too: a
  resumed session by its id, a new one marked fresh with an id
  minted for it and its hypha, which the launcher starts with
  `pi --session-id`. A restart's `command`, `pi --session <id>`
  alone or with `--model <model>`, goes too, with that model, and
  so does a new `pi --model <model>`.
- **On the spawner's model**: a spawn that starts pi by itself,
  new or resumed, starts it with `--model` set to the asking
  session's model and thinking level, so it never falls to
  whatever pi's default says. A `command` the call gives, or an
  agent a realm starts in pi's place, keeps its own.
- **On its kind's model**: an `inoculate` that says the `kind` of
  work it hands over, one of `mesh_sprout`'s eight, and names no
  model starts a fresh pi on the kind's role (`--model role/find`),
  at its table's effort unless the call names `thinking`
  (`verbs/spawn-model.ts`). It does so only where the pi starts on
  this machine, this session's own pi holds the role as a model and
  can ask a model this machine's table names for it;
  on another machine, where the session is one taken up again, or
  where a realm starts another agent in pi's place, it runs as the
  line above says, and the answer says why the kind chose nothing.
  A word that is no kind, or a kind beside `command`, opens nothing.
- **Handed its kind**: a session a node sprouted reads the kind of
  work its seed hands over as its start takes the seed, says it on
  the session's bus and waits for whoever moves the session onto
  the kind's model, before the sprout's words go
  (`lib/roles/handed.ts`, `wiring/session.ts`).
  The same cases as reopen-sessions' leave it out, and so do
  another terminal or layout, any other command and another
  machine; a launcher that doesn't take it leaves the window to
  open as above. A dry run asks it nothing.
- **Without taking focus**: every session reopen-sessions and
  spawn hand the launcher goes with `focus: false`, its hypha and
  the session that asked, so its window opens unfocused where its
  hypha's sessions are. A session reopened or resumed also says
  `replaces`, its own id, so it opens where its window was; one
  they open themselves leaves focus where it is (lib/terminal). Only the person's own press focuses a window.
- **Sets to work by itself**: a session a spawn starts running
  pi, fresh, resumed or with flags the call's `command` gives it
  (`pi --model ...`), or behind a holder's `--`
  (`mycelium --realm work hold -- pi ...`), is told first to carry on with its hypha
  from its README and focused plan, and, when the spawn gives
  `note`, what it was started for. The spawn leaves the words in
  the hypha workflow's state folder, named by the session's id for
  the launcher and by a token in the new pi's environment
  otherwise; the session takes them as it starts and sends them
  as an automated turn, unless its command line already gave pi a
  first prompt. Words wait 15 minutes at most. A session held on
  another machine can't reach them and starts without.
- **Or its spawner hears**: a minute after a spawn that left
  words, the spawning session looks for the new session's first
  turn: the record it left of taking its words, and a user
  message in its log. While the words still wait and a process
  names the session, its pi is taken to be starting, and it looks
  again each minute for up to 5 minutes. When there is none it
  starts its own turn,
  naming the session, the hypha and what the records show; when
  the session ran, it says nothing.
- **Says when trust waits**: a pi started in a folder pi will ask
  to trust (resources its trust gates, no saved decision, the
  default `ask`, and no `--approve` or `--no-approve`) stops at
  that prompt before it reads its words. The spawn's answer says
  so, and the look a minute on tells at once, naming the folder,
  rather than waiting 5 minutes for a slow start. A tree the
  work tool cut is trusted by the harness itself
  (work-integration), so a spawn there never waits on it.
- **Behind a lock**: a session handed to the launcher while the
  screen is locked starts behind the lock and goes to its place
  once the lock is gone.
- **Spawn on a machine**: `inoculate` with `machine` asks this
  machine's mycelium node to start the session held on that
  machine, through that machine's own node when it is another,
  then opens the usual terminal here on the words the node
  answers that join it. Closing that window leaves the session
  running, and the words join it again from any terminal; the
  answer names the machine and the held id. On another machine
  it begins in the same folder under that machine's home, or in
  its home when there is none there or the folder is outside
  home, and it starts fresh, since a session's history is saved
  on its own machine. A dry run asks the node nothing. A held
  session runs under its holder, not kitty, so a session it
  spawns in turn opens beside the window the node says it is
  shown in (see the terminal library's README). `reopen-sessions`
  refuses `machine` and `needs`: it reopens this machine's saved
  sessions.
- **Who is behind a spawn**: a start the node is asked for says
  the person is behind the session that spawns, where that
  session holds a line of theirs or they asked its start
  themselves (`verbs/spawn-behind.ts`), as a sprout's start does.
  The session it starts may then act in their name as its
  starter may. One started on that word says nothing with a
  spawn of its own, so it goes one start and no further. A start
  for a strict session says nothing, whether it was asked strict
  or a strict session asked it, since that is the kind that reads
  a stranger's text. Nor does a spawn that asks no
  node: one that opens a window, and one a pi host takes, as
  asked or where the node was not reached.
- **Held by default**: a plain `inoculate` naming no machine or needs
  asks the node where work needing nothing goes, and starts held
  there, this machine included, so a session runs as a cell of the
  node rather than in a bare window or a pi host (Joel, 1 December:
  agents "need to be running in mycelium, not stranded pi hosts on
  this local machine"). A spawn that resumes a live session, or names
  a `host` or a `command`, goes as it says. An idle session it
  reopens, or any command that resumes a log, landing here, reopens as
  before, its holder settled first, since a second pi on one log would
  split it. A fresh pi it starts held runs under an id minted for it
  (`pi --session-id`), named in the answer, so a later restart finds
  that holder. A start that names or resumes a session and gave no
  answer may still land, so for ten minutes from that answer the
  same start from the same session is refused rather than asked
  again, even when the node hung up before reading it: a second start
  could put two pis on its log. Past them, a fresh pi starts under a
  new name, and a resume is asked again on the same log. Only this
  session's memory keeps the refusal, so another session, a reload,
  or a start that differs from it, as by machine, folder or command,
  is asked as usual. A start placed here opens in a window in its place only
  when no node was reached to ask and no earlier start under its name
  may still land; a start the node refuses in its own words, such as
  no seat being free, is refused, naming `host` and `command` as the
  spawns that go as they say.
- **Spawn into a host**: `inoculate` with `host` set to `attended` or
  `background` asks this realm's shared pi host, over its control
  socket, to hold the session rather than opening a terminal. The
  realm and socket come from the asking conversation's environment,
  never the host process's. A fresh session is opened with its hypha,
  the spawner's model and its first words in the one request; a
  resumable one is adopted from its log and told nothing, so a note
  beside it is refused, as is adopting a session still live. It goes
  alone: `terminal`, `layout`, a `spawn-*` verb, `nesting`, `needs`
  and `command` are refused beside it. A host runs sessions on its own
  machine alone, so a `machine` beside it that names this machine is
  taken as `host` alone, which the answer says, and stands where the
  hypha's needs would, as a machine named with no host does. One
  naming another machine is refused, as is a hypha whose needs place
  it on another where the call names none: each refusal ends on
  leaving `host` out to start there. A host that
  refuses names its code; one that never answers, or answers
  something unreadable, leaves the outcome unknown, and nothing is
  retried or opened in its place. A dry run calls nothing.
  `reopen-sessions` refuses `host`. An attended host's answer gives
  the words that view the session: `mycelium --realm <realm> attach
  --host <key> --session <id>`.
- **Spawn into a host by default**: `spawnHost` in the config's
  `quest-workflow` section (`off`, the default, `attended` or
  `background`) sends a plain `inoculate` to that host as if it named
  `host`, read at each spawn, so it takes with no reload. A spawn
  naming a host, `terminal`, `layout`, `nesting`, `machine`, `needs`
  or `command`, or a `spawn-*` verb, goes as it says. A spawn the
  node placed here starts held instead, and says why. It opens in a
  terminal, and says why, when the hypha's needs place it on another
  machine, the realm starts an agent other than pi (a personal realm's
  pi-claude), or no host of the kind is there: no realm, no socket, or
  nothing listening, which a `list` asks, in a dry run too. A host
  that is there and refuses opens nothing else, as with `host`. A
  setting it can't read is said and left off. The pi the desktop's
  launcher starts for a spawn reads the setting again before it draws
  (`starts/launched-spawn.ts`), so a spawner that hasn't reloaded since the
  setting came still lands in the host: the pi opens the conversation
  there with the spawn's first words and ends, and its window closes
  with no frame drawn, after a blink while the window's shell starts.
  The host names that session itself, so the spawn's own id is
  recorded as taken by it, which is how the spawner's look for its
  first turn finds it started. When the host isn't there or turns it
  away, the pi stays in its window, says why, and starts as usual;
  each one leaves a line in `launched-spawns.log` in the extension's
  state folder.
- **Start with no screen of pi's**: a pi its node starts in a hold
  with `PI_SCREEN=none`, for a person whose window isn't pi's, hands
  its session to the realm's background host before it draws
  (`starts/no-screen-start.ts`): the host opens it in the same folder, on the
  same model and hypha, told the same first words and sprout seed, and
  binds it with no screen. A pi started again on a log (`--session
  FILE`) has the host tend the conversation it holds on that log, or
  adopt the log. The pi then becomes the session's tender
  (`host/tender/`), the same process, so its hold lasts as long as the
  session and stopping the hold closes it. Only a pi with a terminal
  of its own that isn't told to print is taken, since a run inside a
  session inherits the variable. A pi that can't be handed over (no
  host listening, a host that refuses, a start given a flag past
  `--model`, `--thinking` and `--session` or words to say first, a
  node that can't replace its process) keeps pi's screen, drops the
  variable so nothing it starts or carries asks again, and says why
  once it is up. The tender is handed the pi to become should the
  session leave its host for plain pi: this pi's own program and its
  `--model` and `--thinking`, and the variables that pi starts
  without, `PI_SCREEN` and what the first start alone was given
  (`host/tender/` has the way back).
- **Decide before any window opens**: to take out that blink, the
  launcher first runs `scripts/spawn-decide.ts --session-id ID
  [--model M]` headless, in the spawn's folder and environment. It
  loads no pi, and prints only on stdout. It prints `opening <host>`
  once the open is sent, from when the launcher waits for its answer
  rather than open a window that would start a second session. It
  exits 0 with `hosted <host> <session>`, and nothing opens; or 3 with
  why it stays, empty when `spawnHost` is off or it isn't a spawn, and
  the launcher opens the window with `QUEST_WORKFLOW_SPAWN_STAYED` set
  to that, which its pi says once up rather than decide again. Any
  other exit opens the window as before, whose pi decides itself, and
  so does no `opening` within 3 s, once the launcher has ended the
  decider. After `opening` the answer can take up to 120 s, since the
  host loads pi and the harness for the conversation before it answers;
  a spawn's open waits that long anywhere, rather than leave its
  outcome unknown. Its log lines end `(headless, N ms)`.
- **Start into a host**: `startHost` in the same section (`off`, the
  default, or `attended`) sends the launcher's own Start a Session
  to the attended host, apart from `spawnHost`, since a
  person's own sessions move only by their choice. The launcher asks
  `scripts/spawn-decide.ts --start [--model M]` in the
  hypha's folder with the hypha to load, with the same lines and exits
  as a spawn's. A start goes to the host only with the setting on and
  the host listening; the conversation opens idle on its hypha,
  marked as nothing whichever started it, told nothing, since the
  person types first. On `hosted <host> <session>` the launcher opens its viewer at
  once (`mycelium --realm <realm> attach --host <host> --session
  <session>`). Otherwise it opens the window as ever.
- **A start on a hypha a session holds**: a hypha has one live
  session, so a second start on it would be refused where that
  session stands. The same `--start` therefore says first who holds
  the hypha, whatever `startHost` is: its only line is `held
  <address> <machine> <session> <live|parked>` and it exits 0, with
  nothing opened and no host asked, for the launcher to go to that
  session, waking it where it is parked. The fields are split by
  single spaces; the address and the machine are `-` where unknown,
  and the machine is another's where the session's presence says
  so. `scripts/spawn-decide.ts --holder` asks only that, before a
  start this machine decides nothing of, as one on another machine:
  the same line and exit 0, or nothing and exit 3 where no session
  holds it or no hypha is named. Who holds it is the judge's of one
  live session at a tip (`sessions/at-the-tip.ts`), so an ended
  session, a presence that can't be told and a session asking of
  itself hold nothing, and a presence that lags misses its session
  until it is written. The judge is loaded only where the hypha's
  record names a session still attached or a presence file says
  the hypha and no end (`starts/held-start.ts`); any other start
  goes on at once, as it did.
- **Resume in a host**: `/quest-resume <id>` switches pi to a
  session attached to the loaded hypha. A hosted conversation can't
  switch its log, which its host owns, so there it asks the realm's
  attended host what it holds: a session already held is only
  pointed at, and any other is adopted from its log with spawn's
  refusals. The answer is a notice and a `quest-resume` message in
  the conversation, whose details say `sessionId`, `host`, `adopted`
  and the `attach` words, since a host with no viewer keeps no
  notice. A session a host ran comes back through that host,
  so `reopen-sessions`, the start-up count of lost sessions and the
  restore at boot all leave it out, and its `restore.json` entry is
  marked `hosted` for the launcher to skip: a terminal over its log
  as well would be two pi on one log.
- **Windows on another machine's sessions**: a session another
  machine holds keeps running through this machine's power-off, so
  what the boot takes away is only the window joined to it.
  `scripts/windows-elsewhere.ts`, run each minute by a user timer,
  notes each window here whose foreground command is such a
  session's attach words, as the mycelium node gives them, in
  `windows-elsewhere.json` beside the session records. The next
  boot's `restore.json` offers each as an entry with `machine` and
  `attach`, for the launcher to rejoin, and `reopen-sessions` lists the
  words. A session joined again in a window now drops out.
  A session pi never saved is offered too, marked `fresh`, which
  the launcher starts afresh under its id with `pi --session-id`,
  its hypha autoloaded, since there is no file to resume.
- **Spawn where it fits**: `inoculate` with `needs`, each in
  mycelium's own words (`reach=home`, `system=macos`,
  `tool=gcloud`, or `cloud` alone for any machine a provider
  made), asks the node where such work goes before
  anything else, since resuming holds only on this machine. The
  node chooses among the machines its realm links, ranking down
  one on battery or short of memory or disk, and the session
  starts held there as above, the chosen machine named in the
  start so a machine that changed in between refuses rather than
  taking it. `machine` beside `needs` is one more need. A
  refusal gives the node's reasons for each machine; a dry run
  asks only where it would go.
- **What a hypha needs of a machine**: `need-add` and
  `need-remove` keep a hypha's `needs` in its front matter, in
  the same words (`kind=value`, or `cloud`), each checked as
  the node reads it, on the hypha `id` names or the loaded one. `inoculate` given
  neither `machine` nor `needs` places by the spawned hypha's
  own needs; either one named replaces them. A hypha with none
  asks the node for a `cloud` machine, since a node weighs how
  new a machine's kit is only for work that needs one; where
  none takes it, it goes wherever the node places work needing
  nothing, this machine included, and the answer says the
  node's reasons whole and the machine it fell to. An idle
  session it would reopen is placed as work needing nothing. A
  ramus takes no needs from its parent.
- **The fence a spawn declares**: every spawn tells the node
  the fence it runs in, which the node judges where it may go
  by: `fence` on the spawn, else the hypha's own, else what
  it truly runs, which the node never trusts to lower
  anything. `need-add` and `need-remove` given `fence` (never
  with `ref`) keep the hypha's as `fence` beside its `needs`.
  A fresh session starts with `PI_SANDBOX` set to a declared
  fence, here or on a host, and an undeclared spawn made from
  inside a sandbox, fence or strict, is handed its spawner's,
  or the stricter of that and what was declared for it;
  a reopened one gets only that, and any other is left to the
  fence's stage. From inside a sandbox a spawn that lands on
  another machine is refused unless it is for the hypha the session
  was started on (`sessions/started-on.ts`; never the one it has
  loaded, which is its own to move), since landing there gives that
  machine the hypha, from outside the sandbox. From inside a sandbox a spawn starts pi alone,
  by its name and no path, on one plain line, with no word but
  its model, its thinking level and the session it carries on:
  any other command is refused, since a command word runs outside every
  sandbox. `fence` is right only
  when the work needs none of the desktop's own credentials and
  reads no stranger's text.
- **The fence by default on the person's own machine**: a fresh
  pi a spawn starts on a machine that is no room, which nobody
  declared a fence for, declares the fence itself, so each new
  session an agent starts there runs its commands fenced (on 18
  December all 17 live agent sessions there ran as the person's
  account). Its starter says `fence: "none"` with the why in
  `reason` where the work needs what the fence refuses there,
  which the `fence` argument's words list; none is refused from
  inside a sandbox and over a fence the hypha declares. The why
  is listed beside the session (`lib/internal/fence/fence-begun.ts`)
  and `pi-fence census` says it. Said with the id of a hypha
  whose session was begun fenced by default, it begins that
  session again with none, on its own conversation and log, from
  its next start. Where that session has ended, so the call itself
  starts it, its node is first asked to lower the fence it kept
  for it (`lib/internal/fence/fence-begun-again.ts`), by which it judges the
  session's senses: a no starts nothing and leaves the session
  listed as it was, and the answer quotes a lowering for its
  caller to send the risk desk, or says what stays refused where
  the node is older than the ask or none answers. A session a
  host or a holder still has is reached as before, its node
  asked nothing. A reopen, a start on another machine, a room,
  a machine whose declaration says pi fences itself
  (`lib/internal/fence/fence-machine-says.ts`)
  and a command that isn't pi are as they were. One the launcher
  starts is listed for the fence by its id, since the launcher
  hands on no environment.
- **A pi on a cloud room**: a room's launcher starts each
  session at the fence its node began the hold in, whatever
  the session's own words say, so a pi that would start
  strict on one (a `cloud` need, or a machine a provider
  named), declared so or undeclared under a strict spawner,
  is asked of the room's node as strict
  (`lib/internal/room/strict-fence.ts`). It never stays looser than
  that. Before anything is shared or started the room's own
  declaration is read from the node
  (`lib/mesh/strict-start.ts`): a room that declares no
  launcher for its strict fence, or that no agent's session
  starts in it, is asked for nothing, and so is one whose
  declaration can't be read. Once started, the fence its
  node says the hold began in is read from the start's
  answer: the spawn's answer says it, and a hold that began
  in any other, or in one its node didn't say, is ended
  through the node, the refusal saying what it began in and
  that it was ended, or how to end it where the node
  wouldn't. A start that drew no answer to read names no
  hold, so none can be ended: it is never said as started,
  and the refusal says its fence is unread and that the
  spawn asked again under its kept name reads it back.
  Each refusal says the room first and then the
  cause, and ends naming `fence: "fence"`, the two tests
  and the person's own machine. Not seen: a room whose node
  says the hold began strict and whose launcher then ends
  the session as it begins, which answers as started; and
  a hold that began looser runs, told its first words,
  until its end lands. A room known by neither a `cloud`
  need nor the room names the asking machine's config
  tells is read as no room, as before. One
  handed no fence starts, and the answer says it runs at the
  room's fence level. Each of those lines, and the refusal of a pi whose
  words a cloud machine can't take, sends work a cloud machine
  can't run to the person's own machine, by the name the asking
  machine's config tells (see The Person's Own Machine). The
  room's launcher starts a session only for a
  command whose first word, after `env` and its variables, is
  `pi`, so a room's pi is told word for word, through no
  shell, and one whose words a shell would read as more than
  themselves is refused here. A command of the caller's own
  starts as before, through `sh`. The room's node can't enter
  its worker's home, and a room begins a session only under
  its trees, so a pi's start names a folder there: one under
  `/world/trees` the call itself chose (the folder it named,
  or the one the session it reopens ran in), or else a folder
  of the lane's own, made first through `mycelium run` and
  named for the hypha and the start, for work in a repository
  too, whose checkout the room may not hold. A lane spawn
  resolved by itself is the asker's own on the room it asks
  from, which no other machine holds, so it is named to none:
  another room's pi gets a lane of its own, a command of the
  caller's begins in `/world/trees`, and a machine that is no
  room begins it in its home. The answer, a plan's too, names
  the folder left out and says a folder given as `cwd` is
  named as it is. One that can't be made
  leaves the start in `/world/trees`, said in the answer, and
  the lane is told to make its own. Its hypha is shared to the
  room with `mycelium share --for-a-session`, so what the lane
  writes of its record comes home and no more than a read
  share's files go out; a mycelium that doesn't know the word
  is asked by its older one, `--seat`, and one that knows
  neither shares it to read alone, and the answer says so. A
  plan names both words. It is never asked
  for `--write`, which sends the hypha's whole scratch. Where
  the share lifted a taking back of the hypha from that
  machine, as the node's line says, the answer says so and
  when it was made, and so does the hypha's journal. Where the
  line gives no time for a lift, as an older node's gives none,
  mycelium's words to the person on its stderr are quoted, and
  so is why a share failed: each between two marks drawn after
  the words were read, so nothing in them reads as the answer's
  own. Where the share's line names files that machine holds cut
  to nothing by its own writer (`cut_there`), which the share
  counts as held, a session given first words reads one more
  line after them (`verbs/spawn-cut-there.ts`): that they are
  empty there by that machine's own writer, how many there are
  in all, and the twenty at the most the line names, each as it
  shows and between two such marks. A line that names none, or
  nothing that reads as a list of names, adds no line and
  refuses nothing.
- **What a hypha's model calls draw on**: `budget` with `ref`
  names a hypha's budget (`none` for the session's default,
  `inherit` to take its own away), and without `ref` says what
  it draws on and which hypha named it. A ramus draws on its
  nearest ancestor's. The workflow hosts the budget providers
  (`lib/budget/`): when the session starts, after each hypha
  action and at each turn's end, it asks them what the loaded
  hypha's budget means and lays the variables they answer over
  the session's own environment, keeping what they replaced and
  putting it back when the hypha draws on none or is put down.
  Model providers read their keys as each request is made, so
  the next one draws on it, and the commands and subagents the
  session starts afterwards inherit it. A session spawned for
  another hypha does not: its terminal starts with the
  environment as it was before any budget, and it draws on its
  own hypha's. The footer says the budget drawn on, through
  spend-workflow, which hears it on the bus (`budget:settled:v1`)
  each time it settles. A name no provider knows, or one it can't
  draw on yet, leaves the session on what it inherited (the budget
  it was started on, or else the default) and says so, naming the
  budget and what's missing: in a notice once a name, in the
  system's journal at warning, and in the log's `budget` entry
  (`"unresolved": {"budget": "delta", "missing": ...}`), which
  draws a line in the session. Started on the very budget the hypha
  names, with its keys listed in `PI_BUDGET_KEYS`, nothing is missed
  and nothing is said; its name alone bills the host's key, so that
  is a miss. A missed budget is
  asked for again at the next keep, since a restart's load has mostly
  passed by then; a retry that misses waits a minute before the next,
  doubling each miss to 16 minutes, and says nothing new. Each retry
  holds its turn for up to the providers' 5 s. An unresolved entry
  doesn't always mean the person's key: its `name` says what the
  calls drew on, so spend-watch counts by `name` and reads
  `unresolved` as which budget was missed. A provider ranked above
  the answer that fails or is late saying a folder's budget is
  journalled too. Nothing of it reaches the prompt.
  The session's log says it too: a `budget` entry
  (`{"v": 1, "name": "delta", "label": ..., "provider": ...}`,
  `name` null for the default) at start and each time what it
  draws on changes, read from `PI_BUDGET`, which is laid with the
  budget's variables. So whatever prices the log (spend-watch,
  the ledger) gives each request the budget of the nearest entry
  before it on its branch, and a session started under a budget
  with no hypha of its own records the one it inherited.
  A provider has 5 s to answer before it counts as unavailable,
  and the session waits on it only before a model call, never at
  start. Switching budgets mid-session costs one full cache
  write on the next turn, since the new key's cache is cold.
  A reload or a session switch ends the old load's keeping: an
  answer still on its way when it lands is dropped, laying and
  writing nothing, rather than read with a context that now
  throws, and the next load asks again.
  A hypha made, or spawned, with no budget named anywhere above
  it (`none` counts as named) takes the one a provider's
  optional `budgetFor` says the folder's work draws on: the
  creating session's folder for `germinate`, the folder a spawn
  starts in for `inoculate`, which names it before the session
  starts. The answer's first line says which budget and whose
  word it was, and the Journey says it too; `hypha budget`
  names another. A dry run names nothing, and a provider that
  fails or takes more than 5 s is passed over.
  A `germinate` no folder names one for either is judged: a
  provider's optional `budgetForWork` is handed its title,
  summary, folder and seeded link, with the session's classifier
  (the first Jev with credentials, or the one
  `PI_BUDGET_CLASSIFIER` names as `provider/model`, `off` for
  none). A sure judgement names the budget; a sure `none` names
  nothing, so the hyphae under it still ask their folders; an
  unsure one names nothing. The first line and the Journey say
  which, whose and why either way. A provider has 20 s to judge.
  `budget-sweep` does the same for every live hypha with nothing
  named on or above it, from the folder its newest session ran
  in, four at a time, and says what it named, judged personal
  and was unsure of; with `dryRun` it writes nothing. Its
  judging is the sweeping session's classifier calls, so it
  bills the budget that session draws on, and the answer says
  which.
  A session on no hypha draws on what its folder names, else on
  what a sure judgement of its folder and first prompt names,
  asked before that prompt's model call, and says so once. Only a
  person's words are judged, in an interactive or hosted
  conversation: a print or JSON run, as a subagent is, keeps the
  budget it inherited or its folder's, and one started by a hypha
  whose budget is `none` keeps to none. A session that has been on
  a hypha isn't judged once it leaves it, since its first words
  were the hypha's. A judged session's first prompt, up to 1,500
  characters, goes to the classifier the session lends.
- **The realm's own agent**: a spawn that runs pi, fresh or
  resuming, runs instead the command the chosen machine's node
  declares for the session's realm (`declared.agents`), here or
  held. On the desktop the personal realm declares `pi-claude`, so a
  session spawned there stays on Joel's Claude plan and off the
  work mesh. A command the call names, a machine that declares
  none, and a node that doesn't answer keep plain pi.
- **Queries**: `find`, `who`, `links`, `locate` (the inverse
  index: resolve a document id, alias ref or session id to the
  hypha that owns it), `ancestors` (trace a hypha's parent chain
  up to the root), `sessions` (the sessions at work right now,
  one row each, live first; `workspace`, its old name, is still
  taken).

Destructive verbs take typed parameters, not free-form
prose:

- `tree-release` takes `force: true` to override safety
  refusals.

An action renamed to the glossary's word is still taken under
its old name, so a skill or habit that says `tree-prune` gets
`tree-release`; the schema offers only the new name.

The `note` parameter is plain prose attached to a Journey
entry; it never triggers behaviour.

Hypha calls run one at a time, even when pi runs a batch of
tool calls concurrently: every verb reads the hypha, waits on
something, then writes it back, and two interleaved calls would
each act on what the other had already changed. A call stopped
while it waits its turn leaves without running.

## What It Owns

- The loaded hypha and focused document state.
- The stage machine for the focused document (subsumes the
  prior plan-workflow's stage machine, generalised across
  document kinds).
- Discipline: a classification gate over every write, edit
  and bash redirect. While a focused plan is in `think` or
  `draft`, only edits to already-tracked code in the
  hypha's trees defer to build, or in any tree while the
  hypha tracks none. In `build`, writes flow inside any tree
  the hypha tracks, into any hypha's record and into any
  hypha's scratch folder; a write inside an untracked git tree
  adopts that tree and goes ahead, and a homeless write goes
  ahead and is noted for the hypha. Across stages, `/dev` nodes
  always flow. The agent's commands run with `TMPDIR` set
  to `$XDG_RUNTIME_DIR/pi-quest-<ID>` on Linux, where that folder
  is the account's alone, and to `/tmp/pi-quest-<ID>` elsewhere: a
  link to the loaded hypha's scratch folder's `tmp/`, out of a
  `/tmp` anything may empty, and laid alone in the fence's runtime
  folder, so nothing fenced plants another. Where `PI_QUEST_WORKSPACES`
  names another store for the scratches, as a cloud room does, that
  store is its node's group's to write, so the link leads to
  `quest-temp/<ID>/` in the cache folder instead: a folder of the
  account's alone that no group can write, nor any folder above it,
  which conclude and retire remove with the scratch and a carry
  takes nothing of. What the scratch folder's `tmp/` still holds
  from before the link led there is moved into it as a command starts:
  what the account made itself, no link, and never over a name that
  stands there. `GOCACHE` and
  `GOMODCACHE` lie in the scratch folder's `cache/`. Conclude and retire remove the whole scratch
  folder, unless a process still works in it, which leaves it to the
  disk guard, or a carry from this machine is still owed a settle
  (`harness/lib/internal/carry/left-unsettled.ts`), whose done file
  lies in it, or a record of one there can't be read: the seal then leaves it, and the answer says
  whose trees stand and who asks their settle. Only the seal's hand is held: the machine's node and
  its disk guard still take an ended hypha's scratch by their own rules; a path named in system temp is refused with that remedy. Bash targets resolve as the shell
  would, so `~` is the home directory and a `cd` counts.
- A retired hypha's drafts: a retire closes each draft the
  hypha's own record names that the account signed in to its host
  wrote and nobody else reviewed or commented on, and names each
  one closed, with what opens it again, in its answer and its
  Journey (`lib/mesh/looks/own-drafts.ts`). A change out of
  draft, one another account wrote or spoke on, one another live
  hypha's record keeps as open, one an open change is stacked on,
  and one whose host can't say which it is stay open and are
  named with why. Where any change the hypha proposed can't be
  read, none is closed, since the row that holds a retire for
  the person's word says how many drafts close with it and no
  count then stands. A close its host refuses is said, and the
  retire goes on. The first close a retire makes from a machine
  tells its session to send the person's steward the change's
  link and how its host reads it before another hypha is
  retired. A conclude closes nothing, and the branch of a draft
  so closed stays.
- Sharing the machine by hypha: the agent's commands and
  subagents carry `PI_QUEST`, the loaded hypha's id, and on
  Linux every session keeps `$XDG_RUNTIME_DIR/jobs/quests.json`,
  each open hypha's id to a cgroup weight by its priority
  (driving 400, active 200, queued 100, bench 50, someday 25),
  rewritten at session start and after a hypha action when it
  would change. A machine that sorts work into a cgroup per
  hypha reads both; elsewhere nothing reads them. Beside it,
  `first.json` lists the open hyphae marked `queue: first`, which
  the machine's queue reads (see priority-workflow), and
  `parents.json` maps each open ramus to its parent's id, so
  a sorter placing work by tier walks a hypha up to the nearest
  ancestor its tier map names.
- Edits to a document's body: `journal` adds a dated
  Journey entry, to the hypha `id` names or else the loaded
  one, in this machine's file for the day under
  `attachments/journey/` (the README's Journey section only
  points there, and every Journey writer, core's verbs
  included, writes that file alone),
  `tick` and `untick` set a checkbox item by
  its number, its text or a unique start of it, and `section` replaces
  one `##` section. Each reads and writes under the hypha
  lock and leaves the front matter byte for byte, since the
  workflow rewrites these files between a hand edit's read
  and its write. A hand edit that changes a field the
  workflow owns (a document's `stage`, `id`, `kind` or
  `quest`, a hypha's `id`, `kind` or `status`) is refused
  with the verb that changes it.
- Reads of a document's body: `show` given a document's id
  answers its outline (each `##` section with its size and
  the line it starts at, the document's count of lines, the
  open checkbox items and the next), and with `title` one
  section, or, where no `##` section bears the name, a
  deeper heading up to the next at its level, or with
  `query` one item and the notes nested
  under it, matched as `section` and `tick` match them. Words
  in `query` that no item reads list the lines holding them
  instead (`a|b` for either), each whole, with its section,
  the item it sits under by the number or place that names
  it, and its number in the file for a `read` with an
  offset. A line past 900 characters is cut round what it
  holds and the answer says so; the lines listed stop at
  6,000 bytes or 40, and the rest are stored. A shell search
  gave a line whole and numbered, and a search here first
  cut each to 200 characters: 3 sessions on one machine
  searched a plan from the shell 5 times in the day to
  18 December 2026 for the lines of a rule. A bare
  number is an item wherever the document has any, and words
  to find in one with none. The search reads the front
  matter too, said as what a line found there sits under. A
  README's search reads its
  hypha's Journey too, file by file under
  `attachments/journey/` and the two whole files from
  before, since a README's Journey section only points
  there: each line found is listed under its file with its
  number there, its entry's stamp and the part of the entry
  that holds the words. Where no line holds the words as
  written, the search lists the lines holding the most of
  them, in any order: at least two, and more than half of
  them or of those of three letters or more. A word of one
  or two letters, or a mark, is held only where it stands
  by itself (`lib/internal/quest/documents/sought.ts`). A
  read of one item named by words says the line it is on
  and the lines outside it that hold those words. A session
  remembers a row of its record by a few of its words, in
  another order or form than the record says them. A search
  that finds nothing says so in a line, without the list of
  items a `tick` that names none is given. A search of a
  plan that finds no
  line names the call that searches the Journey. With
  neither an id nor either of those, `show` projects the
  hypha as before. Plans grow past 400 KB, mostly as notes
  under done items, and sessions hunted them with grep and
  sed instead. A shell command that searches or prints a
  document, or a `read` of a whole one, is refused with the
  `show` call that answers it (`quest-document-read`, in
  redirect: asked again, it goes through). For a `grep` or
  an `rg` the refusal says the one call: `show` with the
  document's id and the search's own words as `query`, or
  with the id alone where it searched for the headings
  (`lib/internal/quest/documents/shell-search.ts`). A codemode
  script's read goes through at once, since only what the
  script returns reaches the context. The tool's own answers
  say the road where they name a document, so a session meets
  it before the refusal: `colonise` answers every line of the
  document it made with the verbs that write and read it, an
  outline says how to search for either of two words, and a
  hypha's list of its documents says each is read by `show`
  with its id.
- A hypha a room wasn't given (`verbs/far/`): a room's own
  files are the hyphae it was given, and any other is kept by
  the machine the room hangs from. Where the machine names a
  node's worker socket and its files hold nothing by an id,
  `show` asks the node for that one hypha
  (`lib/mesh/hyphae.ts`, mycelium's hyphae ask), which asks
  that machine in turn: it answers the hypha's record, its
  documents by name and its README's outline, one section or
  item with `title` or `query`, and a document of a hypha
  shown this way by that document's id. A long id the node
  knows no hypha by is asked for once more as the hypha's
  other id, `QEST-` for `HYPH-` and back, so a hypha renamed
  where it is kept is still read by the id it had. A tag no
  folder here ends in is given the one long id ending in it
  that the
  session holds, asking nothing: a hypha it was shown this
  way, the one such a record sits under, or the one a cell
  the mesh shows is on. With two, the refusal names them.
  With none, the node is asked by the tag itself, and its
  record says the long id; where it names none, its no is
  said and the refusal says to give the long id.
  Nothing is laid on the
  room's disk and no verb that edits takes such an id; `load`
  keeps its own refusal and says where such a hypha is read,
  asking nothing, and names word for word the share that lets
  a session work on it there (`mycelium share ID --to MACHINE
  --for-a-session`, and `--seat` for a mycelium that knows
  only that), since a share without it gives it to read
  only. The ask is made after the tool's shared
  turn, since a node may wait a minute and three quarters on
  the machine it hangs from, and a stopped call ends it.
  Words searched in such a hypha's README are searched in its
  Journey too (`lib/internal/quest/documents/far-journey.ts`):
  the node lists the
  hypha's attachments under the name `attachments` and
  answers each file by name, so the Journey's files are asked
  for one by one, the newest day first, 40 at the most and
  none after an ask that failed. Where the node gives no
  list, a list that leaves files unnamed, no text of a file
  or more files than are asked for, the answer counts what
  was not read and names `mesh_recall` with the words sought,
  and says only of the part that was read that it holds
  nothing. `show` also takes such a hypha with what is read
  beneath it after a slash: a document's id, read in one call
  with its hypha never shown; `attachments`, which lists what
  the hypha attaches; or one of those by the name the list
  gives, said whole where it is short and outlined as a
  document is where it is long
  (`lib/internal/quest/documents/far-attached.ts`). A
  refusal says the node's own words, on one line; a node from
  before the ask leaves the room's own refusal as it was. A
  list or a `find` is still the room's own files alone. A
  machine that names no worker socket, as a person's laptop,
  asks its realm's node at that node's own socket instead, the
  same way, and its words say this machine and no room. Where
  the node says which machine's copy it read, `show` names it.
  The verbs that only read say of such a hypha where it is
  kept: `locate` answers it with the
  call that reads it, `ancestors` the hypha its record names
  above it, and `expand`, which reads what only the keeping
  machine's files say, is refused in words that name that
  machine and `hypha show ID`. `sessions` of such a hypha
  answers the cells the mesh shows extending it, each by the
  address a message reaches it at, with what it is doing, the
  machine it runs on and when it was last heard: the one
  signing with the hypha's own address first, eight named and
  the rest counted. It says that this is the mesh's word and
  that the sessions its README lists are read only where the
  hypha is kept, and where the mesh shows no cell on it, that
  and where a need about its work goes. `sessions` of one
  hypha this machine holds, with no session at work here, says
  the same cells after its own answer, since a session on
  another machine leaves no log here to be read as at work
  (`verbs/far/cells.ts`). On a machine that
  names neither a worker socket nor a realm nothing is asked.
  `autolyse` and `regress` of such a hypha close nothing, since
  whose work a hypha is can be judged only from what the machine
  that keeps its record holds: its README, its sessions' logs
  and its node's word on who asked their start. Their refusal
  says, for each hypha named that this machine's files hold no
  record of, the machine its node says keeps it and the cells
  the mesh shows there, to ask one to close it by `mesh_send`
  (`verbs/far/close.ts`); the node's no, its silence or a
  machine that names no node is said in that place.
- The gates are guards under the guard policy:
  `quest-record`, `quest-owned-fields` and
  `quest-plan-stage` block. `quest-document-read` and
  `quest-temp` redirect: the agent hears the refusal
  and its remedy, and the same write made again goes
  through as an override you see. `quest-homeless` redirects
  by letting the write through and noting it, said once per
  session, since nearly every write it refused was made
  again; `/guards quest-homeless block` restores the refusal.
  Each path those let
  through, outside every tree, is noted in the hypha's
  scratch folder (`outside-writes.jsonl`), and `autolyse` names
  them in its message and Journey, so a hypha accounts for
  everything it touched. A path already noted there flows
  from then on, since the hypha has accounted for it.
  `quest-untracked-tree`
  redirects by adopting the tree. A
  main checkout cannot be adopted without force, so a write
  into one goes ahead untracked, said once per session.
  `/guards quest-untracked-tree block` restores the refusal
  with `tree-adopt` guidance. See
  [guard-policy-workflow](../guard-policy-workflow/README.md).
- The hypha's line above the editor: its kind and status
  glyphs, its title, what its cell is for where the hypha states
  a mission, the focused document's stage, the step count and the
  next item, with the hypha id right-aligned and dimmed. Short of
  room, the next item goes first, then the document, then the
  purpose is cut at a whole word. Where too little of it would
  be left, the purpose takes a row of its own under the line,
  starting under the title and cut at a whole word, and the line
  reads as a hypha's with no mission does, its title shortening
  last; the glyphs, the step count and the id always stay. The
  row is there because his windows of the three days to
  18 December were 156, 136 and 73 columns wide and at 73 the
  line held no stated purpose; a window too narrow for a row to
  hold two dozen columns of it draws none.
  The purpose is read from the hypha's README
  (`wiring/purpose-shown.ts`), so no session writes it: on
  18 December Joel asked a cell at its window what it was for,
  of a hypha that stated it where the window didn't.
- Auto-load on session start when the cwd is inside a
  hypha's directory tree.
- A hypha says in its front matter the realm it was made in, its
  parent's where that names one, else its session's, and beside
  it, as `realm-chosen-by`, the word of the starter that chose that
  realm: its parent's own line, or what its session's presence on
  disk says where a starter chose that same realm for it
  (`sessions/realm-at-birth.ts`). A hypha whose maker only took
  the realm its machine starts in says no such line, and nothing
  writes one after.
- The first hypha a session makes on a machine with a worker
  socket, with no hypha loaded, says in its front matter's
  `split-from` the cell its node counted the session's start
  toward (`sessions/split-at-birth.ts`), as a hypha made from a
  sprout's seed says the cell the seed names. A lane a cell
  sprouts there is handed no seed and makes its hypha by calling
  create. It says none where the node names no cell or doesn't
  answer within three seconds, and in a conversation a host runs.
  Beside it the hypha says `split-at`, when the node counted the
  start, as a UTC time. Where the node's answer names no word of
  the person's (none asked it, none stands behind it, none was
  typed), it also says `split-told`: when the cell it split from
  was last told that its work had outgrown one cell, as that
  cell's presence says on this machine, taken only where it is no
  later than the start and no more than a day before it. Home
  keeps every hypha's folder, so a day's count of cells a cell
  started on that telling, with no person's word, is the hyphae
  at home whose `split-at` is in the day and that say a
  `split-told`, each pair of `split-from` and `split-at` taken
  once, since a session that makes a second hypha with none
  loaded says the same start again. It counts short otherwise: a cell told again
  between the start and the hypha's making, one that ended or
  moved before then, and a started session that makes no hypha
  of its own leave no `split-told`; and a lead's word is told
  from no record, so a start a lead asked for counts.

  Only the first: a `split-said` entry of the session's log keeps
  that it was said, written once the hypha is, so a hypha made
  once that one was let go counts the start no second time and a
  create that was refused leaves the next hypha the first. On a machine with both a seed
  and a worker socket the node's word is written as the hypha is
  made, and the seed's cell is kept only where the node named none.
- The hypha a sprout's start made from its seed is retired when
  its session quits with nothing written under it
  (`sessions/seeded-hypha-end.ts`): no tree, no other session, no
  alias but the sprout's marks and its seed's link, a Journey that
  holds only its making, and no file in its folder or its scratch
  folder beyond its README, harness log, Journey and sessions. Its
  Journey says which session quit and that nothing was written.
  Only where the session's node, asked at the quit, names the
  cell that asked its start and nobody behind it, and its log
  holds no line of the person's: a start they asked, one whose
  asking cell said they were behind it, and one no node vouches
  for all leave it standing, as does a close of it that waits on
  their word, held on a row or left by them to stay open. A reload, a park, a swap and a
  signal that takes the session away close nothing, nor does a
  session with no record of how it ended; a pi that is killed
  runs none of this, and no sweep takes what it leaves.
- A hypha the person asked for closes with something open only
  on their word (`verbs/seal-asked.ts`). A hypha says who asked
  for it as it is made, in its front matter's `asker`
  (`sessions/asker-at-birth.ts`): `person` where the run that
  makes it is on a line of theirs, one their line began or one
  they typed into (`lib/internal/session/run-on-their-line.ts`),
  else the address of the hypha that session is on. A hypha a
  session makes in any other run, as one a peer's message or a
  job's report began, is made by its own judgement, however many
  lines they typed to it before: it is the work of the hypha the
  session is on, and that session closes it on its own word, with
  no row. On 18 December a session's regress of a ramus it had
  germinated itself was held for their word, and the end of a
  trial ramus's session stood on their list 31 minutes. A ramus
  never says `person`: where a line of theirs would name them it
  names the hypha that leads it, whether its maker is on that
  hypha or on another, since a piece cut off a hypha is that
  hypha's to close and their say is on the hypha. On 18 December
  a session's regress of a ramus under its own hypha, made in a
  run their lines began, rang on their machine while their keys
  were in another session. A session
  on no hypha names `person` where a line of theirs stands
  anywhere in its log, else the
  cell its node says asked the session's start
  (`sessions/cell-asked-at-birth.ts`), else nothing. The cell is
  named also where it said the person was behind it, which says
  whose voice a post may carry and not who asked for the work,
  and never where the node may say the person asked the start.
  It is named by its hypha's address, or by its session's own
  where it has no hypha: that one ends with its session, and
  reads as an asker that ended once the session's presence names
  its end (`lib/mesh/own-flow.ts`). A machine the person sits at
  has no node to ask, so there the hypha names the cell its
  sprout's seed says the session came from, as `split-from`
  takes it: the word of whoever started pi, which no node
  vouches for.
  A hypha is theirs where it says `person`, or says
  nothing and no hypha leads it. One led by another that says
  nothing is read as asked for by the hypha that leads it, by its
  address, and never as theirs, whatever that hypha's record
  says: their say stays on the hypha that leads it, which a live
  hypha under it holds open. A record made before 18 December
  says `person` wherever they had ever typed to its maker, and no
  session can correct one, so the close of a hypha that says
  `person` reads it again first (`sessions/says-at-close.ts`). A
  ramus is read as the work of the hypha that leads it while that
  hypha stands, neither sealed nor missing from this machine
  (`lib/internal/quest/fields/ramus-leading.ts`): it closes on its
  session's word, its Journey says so, and what an autolyse of it
  leaves unticked goes to that hypha. Any other is read by its
  making:
  where the log of the session that made it is on this machine
  and shows a session on a hypha made it in a run no line of
  theirs began or came into, it closes as that hypha's work, on
  its session's word, and its Journey says whose log it was read
  from. Made on their line, by a session on no hypha, or its
  maker's log not here, rolled past the start of that run or not
  to be read, it is held as theirs. A session's own end reads the
  record alone. Until a cell's harness runs this, it calls no
  regress, autolyse or `mesh_end` on such a ramus and leaves it
  latent. A regress of a ramus read as its leading hypha's is
  never silent (`lib/internal/quest/sessions/ramus-given-up.ts`):
  once it has gone on, the session of the leading hypha is told
  what was given up and why, in the regress's own answer where it
  is the one that regressed and else as a finding to the leading
  hypha's address, and says it in its next reply to the person
  where they asked for that piece in words or it can't tell.
  Where the words reach nobody, the session that regressed is
  told to say them by address or write them into that hypha's
  Journey. An autolyse gives nothing up and tells nobody so. A
  hypha made
  before its record named a cell says no `asker`, so the cell
  its `split-from` names is read as its asker
  (`lib/internal/quest/fields/asker.ts`), and the session's own
  record and end go by that. `split-from` is written also for a
  start the person asked through a cell, so as such a hypha
  closes on a worker machine its node is asked once more who
  asked the session's start, and it is held as theirs where the
  node may say they did or gives no answer: the stricter of the
  two readings. A line of theirs in a session a cell asked for
  does not make that cell's work their ask: the line is what is
  theirs, and it is delivered once the run it began ends on a
  finished reply. So a hypha a cell asked for is held as theirs
  by the session that closes it only where the newest line they
  typed there has no finished reply (its run failed, was cut
  short or never began), and the row says so
  (`lib/internal/session/line-unanswered.ts`); a session's own
  end by `mesh_end` holds for the same, by the one judge of
  whose a hypha's work is (`lib/mesh/whose-work.ts`). The
  first such hold of a close, and its first for a split its
  node names no cell for, writes one line in the hypha's
  Journey, the line `mesh_end`'s first telling writes, to the
  letter (`heldCounted` in `lib/mesh/told-theirs.ts`): one
  line a hold, by its case, whichever of the two holds first,
  so the count of such holds reads both. The logs
  of the hypha's other sessions are read the same way
  (`unansweredInAnother` in
  `lib/internal/quest/sessions/wrote-in-another.ts`): each its
  record lists and each another machine keeps beside its
  README holds the close only where the newest line they typed
  there has no finished reply, and the refusal and the row name
  that session by its address; a line that had its reply holds
  nothing, whatever it said. One whose log another machine
  keeps is read by the word that machine says of it beside the
  README, in `attachments/lines-from-<machine>.json`: `never`,
  no line was typed to it; `answered`, its newest typed line
  has a finished reply; `unanswered`, it has none; never a
  line's words or when it was typed
  (`lib/internal/quest/sessions/lines-said.ts`). A session's
  own harness says its word as it changes, at a line of theirs
  and at that line's run's end, in every hypha on its machine
  that lists it (`sessions/own-line-word.ts`), and a close
  says what it read in the log of a session listed detached. A
  word is believed only where every machine that lists the
  session says one for the process it lists: one machine's
  alone, or of several the word of the process that started
  last; a close's word only of a session listed detached, and
  alone. Where none is believed the hypha stays open with no
  row, as before, and the refusal names the machines that list
  the session, to ask the close on: one refused there for a
  log it lacks itself leaves its own logs' words beside the
  record, so a hypha whose sessions kept their logs on two
  machines closes at the second ask. Known wrong: a word
  reaches another machine some seconds after it is written;
  the file is as open to a process of its account as a log is;
  the word is read from this machine's copy and no node is
  asked at the close; and a session that left the hypha and is
  typed to while it extends another keeps its old word where
  that process runs a harness from before these words, or on a
  machine that holds no copy of the first hypha, a line that
  is the other hypha's to hold. In a
  hypha whose record names nobody, a line that only answered
  what its session asked them
  takes nothing up and holds no close: an answer picked from
  their look list, and a plain yes or a plain no said while an
  ask of the session's stood, which a reply marked `Needs you:`
  or a run ended `Blocked:` is
  (`lib/internal/quest/sessions/only-answered.ts`). Each line
  so left out is written in the hypha's Journey as it closes, by
  its session and the second it was written, never its words.
  Any other words after an ask are their writing: they hold the
  close on a row that says they wrote there after it asked, and
  the second of that line. A plain yes no ask stood before is a
  line like any other. One whose
  log this machine can't read may hold a line of theirs, and a
  maybe is no reason to ask them: the hypha neither closes nor
  raises a row, and its session is told to have it closed by a
  cell on the machine that keeps that log, or to say what is
  open to the cell that asked for the work. A log is read
  whole once a process, and again only once it has grown. One
  whose record names nobody at all is theirs too, but a row for
  it rings them, and on a worker machine a cell begun for
  another cell's need makes such a record. So there its node is
  asked, as it closes, whether they asked the session's start or
  stood behind it: where it says so, or a line of theirs stands
  in a log of its sessions that can be read, the close is held
  for their word; else it neither closes nor raises a row, and
  its session is told to write who asked into the record, or to
  say what is open to the cell that started it. A session that
  closes it by id and is none of its own asks no node, so there
  only a line of theirs holds it. With no worker socket it is
  held as before. Where a
  session concludes its own hypha of theirs with items of its
  plan unchecked, child hyphae live, changes it proposed open
  (each asked of its host as the hypha concludes, so one merged
  since it was last read holds nothing, and what holds is named
  as read open or as given no answer by its host;
  `lib/mesh/looks/own-open.ts`),
  changes it merged that no machine they work at yet holds
  (`lib/mesh/looks/undelivered.ts`, each named with the machine)
  or things waiting on them, or retires it, nothing is sealed:
  the act is held for their word. No item of a sporulated plan
  is counted, nor of an aborted one once a change of the hypha's
  is known to be on a machine of theirs, since on 18 December a
  conclude was held for the one box an aborted plan was made
  with; the close then says in its Journey line and its answer
  that the plan was aborted, why, and what was delivered in its
  place. With nothing delivered an aborted plan does not make
  its hypha landed: its items hold the conclude, and the session
  is pointed at regress, which asks them once. A conclude
  refused for a plan's items tells its session, and never their
  row, the plan by its id, the first unchecked item by its
  number and first words, how many more follow and the ways on
  (`lib/internal/quest/documents/plan-at-close.ts`). A
  conclude that gives no
  `reason` raises no row: it is refused with the two ways, to
  close what is open or to conclude by the same call with a
  `reason`, since on 16 December two sessions settled what was
  open within the minute and a row had stood for each. The
  second way is said with what it costs: the row rings them and
  is for work they asked for or took up, and the reason for
  closing a hypha a cell asked for goes to that cell, with no
  row. With a
  `reason`, as a retire always has, the act is held on a row of
  the session's own, which says what is open and that reason,
  answered
  Autolyse It (or Regress It) or Keep It Open, and the session
  is told the answer. It is one ask: a close tried again keeps
  its row, its start and the reason first said, and is raised in
  place only where what is open, or what a retire closes, has
  changed, since on 17 December a retire raised three rows in
  four minutes. A line they type that is no yes is kept as their
  answer, as Keep It Open is, for half a day: the same call
  raises no row and is told they wrote. Their word still reaches
  it (`sessions/left-close.ts`): the first refusal has the
  session tell them a yes as their next line closes it, and their
  next line once that run has ended on a reply, where a yes,
  takes it with no row (after a run stopped or failed no yes is
  awaited); and a close tried
  inside a run a line of theirs began puts the row they left
  back as it was, with no bell, for their press: one a line
  lowered under the count it had, and one they answered Keep It
  Open a start's count past that, so the press they gave is no
  answer to it. Their Keep It Open still holds the hypha open
  against a delivery's close until they answer the row that came
  back, and a session that takes that row back leaves it as they
  answered it. A row that came back, either way, says what its
  close asks at that moment: where what is open changed since
  they left it, it says the new words, and first that it changed
  since their press or their typing, under the count it had, so
  nothing rings, and the Journey says it was asked anew. In a
  run no line of theirs began it is lowered instead, as they
  left it, which the Journey says too. Their yes closes only
  what they were shown or told: one pressed on that row, typed
  while it stands, or typed as their next line after the session
  told them, is let go where the close asks another thing at
  the call. A close whose row was lowered so, or whose yes was
  let go, is told that, awaits no typed yes, and is back for
  their press at their next line.
  Each
  such line of theirs is written whole in the hypha's Journey.
  The row is kept in a file of its session
  (`lib/guardian/kept-rows.ts`), so it stands through a start of
  that session, as when a new harness is laid on its machine:
  raised again dated and worded as it was, and answered once.
  Where the session parks, the row is named in its presence and
  lowered (`heldAsks`, `lib/internal/session/held-asks.ts`), so
  it stays on their list, and their answer wakes the session,
  which raises the row before it takes the answer.
  Where the changes it merged that no machine of theirs holds
  are all that is open, no row is raised, with a `reason` or
  without, since no word of theirs puts a change on a machine,
  and five such rows rang on 16 December: the session alone is
  told each change and the machine it is not on, and that the
  same call concludes the hypha once they are there; no yes
  typed in its window takes it. Such a call lowers a row that
  stood from before, unless they answered it Keep It Open, as
  does any seal that goes on, a cell's hypha among them. A
  conclude with nothing open seals on no
  word of theirs and lowers the row; where items of its plan
  left by an edit and not a tick since a conclude was refused,
  its Journey line counts them ("Autolysed the hypha, with 2
  items of its plan reworded, not ticked."). A session's hypha, and
  any hypha where nothing shows the session's rows to the
  person, seals as before. A conclude held with nothing open
  but a merge that is not yet on their machines is kept beside
  the hypha's record of what it proposed
  (`../../lib/mesh/looks/awaited.ts`),
  so its session need not wait to ask again: once it has gone
  and the merge is delivered, the machine's turn at hyphae
  nobody is on concludes it
  (`../mesh-workflow/peer/delivery-closes.ts`). A hypha closed
  by id from a session that doesn't have it loaded is read the
  same way, under the same act (`sessions/held-by-id.ts`): on
  16 December a session put its hypha down and concluded it by
  id, round a row that stood on over it. The rest of a list is
  swept and the answer names each one held; one whose close
  another session holds on a row is not closed from there, and
  no second row is raised. The rows one such call raises ring
  them once between them: each after the first is said a
  start's count past the one before it, which the bell of
  their shell reads as that ask said again
  (`sessions/one-ring.ts`). A session that puts a hypha down, or
  takes up another in its place, lowers the row it raised and
  is told so, and a row they answered Keep It Open stays
  (`sessions/put-down.ts`). A session with no window has no typed
  yes, so where they answer it in a line of their own, it says
  the close again with `answered: true`. Their newest line in
  its log since the row rose is then read, the launcher's frame
  taken off, as a window reads a typed line: a plain yes closes,
  a plain no is kept as Keep It Open, and any other line answers
  nothing, so the call is refused and the row stands, as where
  no line of theirs does. The answer and the hypha's Journey
  quote their yes and say when it was written
  (`sessions/answered-in-log.ts`).
- A hypha a cell asked for that is autolysed with lines
  unticked puts them to that cell
  (`lib/internal/quest/documents/unticked-at-seal.ts`): every
  unticked box of its README and its documents, whole, in one
  message to the address its record names as asker, sent as a
  finding over the mesh's road for harness code
  (`lib/mesh/address-road.ts`) once the seal has gone on. The
  sealed README's front matter keeps that it did, for a reader
  of open work: `unticked-put-to` (the asker's address, then
  each holder's, comma-separated), `unticked-put-as` (the
  message), `unticked-put-at` and `unticked-count`; its Journey
  says it in a line. A line its cell ended `(held by ADDRESS)`,
  the address in capitals as the mesh writes one, before
  sealing is that cell's word of who holds it: it goes to the
  asker as written, is said in a Journey line of its own, and
  its holder is named in `unticked-put-to`. Where the lines go
  nowhere, as from a session off the mesh or to an address no
  live cell answers to, the hypha is sealed all the same, no
  key is written, what an earlier seal kept of its put is taken
  off, and the Journey and the answer say they were put to
  nobody and why. A hypha the person asked for, one whose
  record names no cell, one closed by id from another session
  and one with nothing unticked are sealed as they were.
- A session on screen ends itself once its hypha has ended
  (`ends-with-quest.ts`), as Joel asked on 4 November: "make
  sure we are closing any pi processes and/or kitty windows
  that are no longer needed". Once a minute it reads its loaded
  hypha's status afresh, since another session may have
  concluded it; when the hypha is concluded or retired and, at
  two looks in a row, no turn runs, no message waits and nothing
  is typed in the prompt, it shuts pi down and its window closes
  with it. In a host, the host closes it, and its journal names
  the hypha that ended it and the session that sealed it, where this
  machine's journal of such changes says which did. A session with no hypha loaded, or one that loaded
  another, is left running. Concluding or retiring a hypha wakes each
  session parked with it loaded, which then ends itself the same way,
  and a session whose hypha has ended may not park again first.
  That wake is a file the session's marker names, which reaches
  only one parked on this machine under a holder that watches it.
  One parked on a worker machine, whose marker names no file, or
  on another machine, is woken by its node for a message alone: the
  call asks the mesh to send each such session its ending's ask
  (`lib/internal/session/sealed-parks.ts`), and says after its
  answer, and in the hypha's log, whom the mesh sent it and whom
  nothing reached. Only a hypha the call itself sealed is asked of.
  Before it ends, the session is asked once to write its
  necromass line, `necromass: {"learnt": [...], "undone": [...]}`
  alone on a line of its reply, for the next cell on its hypha,
  unless its log already ends on one. The ask starts a turn, and
  the session ends only at two quiet looks after it, line or none,
  so words typed meanwhile still keep it; a hypha reopened
  meanwhile ends nothing, and its next end asks afresh.
- A session starting on a hypha with no turns yet reads, as one
  message shown to the person, the newest necromass core's sweep
  keeps for that hypha in this machine's humus
  (`sessions/first-read.ts`): how and when the last cell ended, its
  tip, what it learnt and left undone, held to the sweep's limits
  and framed as that cell's notes rather than instructions.
  `necromass` lists every one from the humus's newest 14 days,
  newest first (`limit`, default 5), as `omni necromass show`
  does.
- Telling the model which hypha and document it is on. The
  line is frozen into the system prompt the first time a
  session renders it, and a later load, focus or stage change
  is said once as an appended message, so a hypha action
  never rewrites the cached conversation. What was frozen and
  last said is persisted, so a reload renders the same bytes;
  a compaction resets it so a changed state is said again.
- What's on top: a few hyphae the person put first, why in
  their words, and until when, read from
  `$XDG_STATE_HOME/mission/top.json` (`wiring/on-top.ts`). Nothing
  here writes it yet: the orchestrator writes it by hand until a
  `hypha top` action lands, as `{"hyphae": [{"id", "title"}],
  "why", "until": "YYYY-MM-DD" or null, "at", "by"}`, and every
  session hears it as a standing context at its next turn, so
  telling them costs no turn of its own. It lapses after its
  `until` day, and a file that doesn't parse leaves the last
  one standing, while a whole file naming no hypha takes it
  down. Each session that reads a top leaves its id under
  `mission/top-reads/<at>/`, so the count is the receipt; a new
  top takes the older tops' reads away.

## What It Doesn't Own

- The on-disk format. That's the `hypha-format` skill plus
  the `lib/quest/` library.
- The methodology. That's the `hypha-convention` and
  `planning-guide` skills.
- URL fetching, people resolution and ref parsing. Those
  are the `lib/refs/`, `lib/people/` libraries.
- Terminal launching. That's `lib/terminal/`.

## Storage

Hypha directories live under the `questsRoot`. The default
is `~/.local/share/pi/agentic-harness.pi/quest-workflow/quests/`
(per XDG); override it by setting `questsRoot` in the
`quest-workflow` section of the package config file at
`~/.config/pi/agentic-harness.pi/config.json`. The same section
takes `spawnHost` (see Spawn into a host by default),
`startHost` (see Start into a host) and `budgetWhenCapped`: the
budget a session drawing on none moves to when the person's own key
is refused for its cap, a budget's name (letters, digits, dots,
dashes and underscores, at most 64). The move lasts an hour by the
wall clock, then the session draws on its own key again, and moves
back if the cap still refuses. It is written into the log's `budget`
entry with a `because`, and said once in the session. Unset, a cap
refusal ends the turn; a config that can't be read ends it too, with
a line in the journal saying why.

```json
{ "sections": { "quest-workflow": { "spawnHost": "background", "startHost": "attended", "budgetWhenCapped": "tidewater" } } }
```

### The Person's Own Machine

The package holds no machine's name, so the machine the person
sits at, which holds their credentials, is told by the package
config's `workplace` section, read by
`lib/internal/workplace/workplace.ts`:

```json
{ "sections": { "workplace": { "ownMachine": "tern" } } }
```

`ownMachine` is the machine's short name as a spawn's `machine`
takes it: letters, digits and hyphens, at most 63, with no dot. A
spawn reads the config of the machine it is asked on, so each
machine that spawns needs the section in its own. Told a name, a
line that sends work there names it. Told nothing, the line says a
machine of the person's own, leaves its name to whoever spawns and
says the config names none. Where the section isn't in that shape,
its key is spelt another way (`ownmachine`, `own_machine`), or
`workplace` is written beside `sections` rather than in it, the line
says the same role and which it was. A config that won't load at all
refuses the spawn before any of this, in the loader's own words, as
it did before; the reader keeps fixed words for it all the same, for
a config that breaks between the two reads and for readers other
than a spawn. `hypha config` says the machine the config names and
whether this machine, by the name it goes by, is that one, or why
the config names none, so whoever set it can see it took: the
guards on work there (`extensions/priority-workflow`) refuse nothing
on a machine the name isn't, a label's case apart.

The same section tells the projects whose runs the queue times, as
`timedProjects` (`extensions/priority-workflow`), and `hypha config`
says them on a line of their own, that none is told, or why none is
read. It tells the heavy builders and heavy checkouts too, as
`heavyBuilders` and `heavyCheckouts`, and `hypha config` says each on
a line (`lib/internal/priority/heavy-said.ts`): what is told, or that none is, or
why none is read, with what the queue reads in its place. It says the
places the machine hides of its own on a line after those,
as the fence reads them (`lib/internal/fence/fence-hidden.ts`): how
many, from which file, and by its number each row whose place holds
nothing or couldn't be looked in, which a fenced session isn't told,
or the fence's own refusal where it doesn't take them. Each key
is read on its own: a list out of shape leaves the
person's own machine told, and a name out of shape leaves the list.
A section that isn't an object tells neither, and the line says so. A `workplace` beside
`sections` is a fault only of a key it names and the section in
`sections` doesn't tell, so one left there after its keys moved
takes nothing; where both are written, the line says a second
`workplace` lies beside `sections`, where nothing reads it.

The section's `hidden` names the places the machine hides from fenced
commands of its own (`lib/internal/workplace/hidden.ts`), which the
fence reads, not a spawn: unlike the keys above, one that can't be
read runs nothing fenced on that machine (`lib/internal/fence`), and
neither does a section named `workplace` in another case or with its
letters parted. The fence reads them from the home folder's own
config alone, whatever config home pi was started with. A strict pi
started where its folder lies in or holds such a place opens in its
hypha's workspace, as for any place the fence hides; where the rows
can't be read its folder stays, and its own sandbox says why.

Four more keys name what the package holds no name of, and
`hypha config` says each on a line of its own. `changeHost` is the
host the machine's changes live on
(`lib/internal/workplace/change-host.ts`): a host's name in lower
case, with no scheme, port or path. The fence asks for that host's
token outside and hands it to fenced commands. `changeHostToken` is
how (`lib/internal/workplace/change-host-token.ts`): the program
that prints the token, as a bare name looked for in `/usr/local/bin`
alone, with the words before the host, the word after it that asks
for a fresh one, and the two variables a fenced command reads the
token and the host from, one ending `_TOKEN` and one `_HOST`,
neither a name the fence itself sets or leaves out. The program
must print a JWT that names its expiry. Untold, the token is asked
as it was before a config could say, and the report says by which
program; unread, none is handed on. `tokenCommand` is the
launcher's command that prints a host's gateway key
(`lib/internal/workplace/token-command.ts`): a list of 1 to 16 plain
words, its program first, as a bare name or a path from the root,
which `host/service` runs as written, by no shell, where its
environment holds no key. The report says that command by its
program and how many words follow it, never the words. `room` is
how the place's cloud machines are laid out
(`lib/internal/workplace/room.ts`): the root each keeps what its
sessions share under, the bare repository there that marks one, any
further folders under the root whose repositories pi's git accepts,
each of plain parts, the opening each cloud machine's name has, by
which one is known from afar, and the path under each home folder by
which the trees are reached, which names the folder a carry lays a
heavy checkout's tree in and the trees a ledger names by their zone.
Untold or unread, a machine goes by
the layout the package held before a config could say
(`lib/internal/room/layout-told-before.ts`), and the report says
which. Told another root on a machine that layout marks, the report
says no fence keeps the work folder there.

All four are read from the home folder's own config alone
(`lib/internal/workplace/own-config.ts`), as `hidden` is, and only
where no link on the way to the file strays from the home's
`.config`, which the fence keeps read-only, by the rule the fence's
own reader of that file holds to: one names a host a token is asked
for, two a program run as the person outside every fence, and the
last the folders a fence keeps and pi's git runs in, so none comes from a config home the process names or from a
file reached through a link out of the settings, and the report says
so of one that is. None is refused for: a machine told no host, or
one that can't be read, is handed no token, and a host told no command
resolves no key and says which setting names one. A host told a
command as it starts keeps it, so a changed one waits for the host's
restart; a host told none reads the config again at each request
until a command it names prints a key, and again once that command
fails or the gateway refuses that key, so a first one needs no
restart. A changed host, or a changed way of asking for its token,
is heard at the fence's next ask, within a quarter hour.

### A Room's Sessions Lie Beside the README

On a room (a machine whose environment names mycelium's worker
socket) a hypha is a copy shared from the machine that holds it,
and a file changed on both ends is kept aside rather than taken
(mycelium's PROTOCOL.md). A seat that attached itself in the
README's `sessions:` changed its copy in its first minute, while
home's moves on all day, so the node kept the room's copy aside
and the ticks and sections a seat wrote never showed at home
(seen on 5 December). So on a room
the sessions a seat attaches, renames or detaches are written to
`attachments/sessions-from-<machine>.json` in the hypha's folder
(`lib/internal/quest/sessions/seat-sessions.ts`), and the README is
written only when something else in it changes, with the sessions
it already held. The file holds the room's `sessions`, in the
README's own shape, and `gone`, the ids the README names that the
room took out. Every read lays it over the README's list: the
index, which feeds the record the node reads for which hypha a
session is on, the tree verbs' own read, `pi-carry`'s read of what
a hypha has here, and the mesh's search for the hyphae a session
answered to before. The file is opened as any machine's file beside
a record is (`lib/internal/carry/beside-record.ts`): a link or a
pipe under its name reads as none kept, and nothing is written
through an `attachments` that is a link. One that is there and
can't be opened refuses the write, README and all, since writing
would replace the sessions it holds. A transform that changes
nothing still stamps the README's `updated`, as it does at home. A
machine that is no room writes the README as before.
