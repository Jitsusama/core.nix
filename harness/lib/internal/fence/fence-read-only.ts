/**
 * The entries of the home folder the agent fence (`fence.ts`) keeps
 * read-only inside, and the folder it keeps its commands' own state
 * in. They lie apart from what is made of them (`fence-home.ts`), in
 * a file that reads no other of the fence's: the machine's own hidden
 * rows are held against them as they are read (`fence-hidden.ts`),
 * and what is made of them reads those rows in turn.
 */

/**
 * The person's files that run code as them later, or say what does,
 * read-only inside: the shell's startup files, every program's settings
 * (systemd's units and quickshell's code among them), git's and npm's,
 * SSH's, what is on their path (their own bin, the Nix profile, dev's
 * toolchain), the launcher's entries, direnv's allow list, pi's own
 * settings and packages, the fence's own `wl-copy` and `wl-paste`, first
 * on every fenced command's path, and the skills and settings every agent loads.
 * Among programs' own entries, those read as the person later (ISXEG8,
 * 12 November): dbus's services, nvim's site plugins, the browser's
 * certificates, kubectl's and aws's settings, whose credential commands
 * run at their next call, gpg's agent settings, gradle's init scripts,
 * docker's plugins, and cargo's settings and the sources it extracted,
 * which it never checks again before building them; and rustup's
 * toolchains, whose binaries its proxies run, the browser's native
 * messaging hosts, each naming a program it runs, and bundler's
 * settings and plugins (ISXEG8, 12 November, again). And pi's state,
 * every realm's, which sessions trust for who wrote it: the steer
 * inboxes, where a file saying it is Joel's could pause, stop or move
 * another session, and the mesh's store, where a message could claim
 * any peer's address (KP0L6A, DJT4LK, 765QSB, 13 November); the session
 * records, whose environment a reopened session starts with, so one
 * saying PI_SANDBOX=off would start it unfenced; and away mode, the
 * fleets' ledger the work broker grants trees by, the looks put before
 * Joel and the sessions reopened after a reboot (85PKB2, 14 November).
 * pi itself, the launcher and the node write it from outside the fence;
 * the work broker's trees are bound back as `fence-broker-trees.ts`
 * says, so a session still writes its own. pi's state holds node's
 * compile caches too, whose entries run as compiled code at the next
 * start of a host or pi. And the two folders node's `require` searches
 * last, `.node_modules` and `.node_libraries`, where a module a pi
 * process reaches for and doesn't ship, such as ws's optional
 * `bufferutil`, would be loaded from outside the fence (04TNWT, 19
 * November). And the `node_modules` folders node searches above the
 * code pi loads from the home folder (its packages, its agent folder
 * and its state), which it reaches before those two: an empty folder
 * of the fence's making where there was none. The home folder's own
 * `node_modules`, last of them, is made by nobody: the read-only home
 * keeps one from being made, and keeps one already there read-only.
 *
 * The home folder itself is read-only too, with every other hidden
 * entry in it bound back writable, since a dotfile is often a link into
 * the store: one a command could delete, and put a file of its own in
 * its place, if it could write the folder holding it. So a top entry
 * here can't be made by a command where it isn't. Each deeper one is a
 * folder, made before the fence where its top entry is there, so it
 * can always be bound read-only.
 */
export const READ_ONLY = [
	".config",
	".zshrc",
	".zshenv",
	".zprofile",
	".zlogin",
	".profile",
	".bashrc",
	".bash_profile",
	".gitconfig",
	".npmrc",
	".ssh",
	".agents",
	".claude",
	".claude-personal",
	".claude.json",
	".codex",
	".pki",
	".kube",
	".aws",
	".gnupg",
	".gradle",
	".docker",
	".cargo",
	".rustup",
	".mozilla",
	".bundle",
	".local/bin",
	".local/share/dbus-1",
	".local/share/nvim",
	".local/share/applications",
	".local/share/direnv/allow",
	".local/share/systemd",
	".local/share/pi-packages",
	".local/share/pi-fence",
	// The folder the quest backup keeps its local repository in
	// (core.nix's quest-backup), with the lock each run takes beside
	// it and the list of record versions the person read and cleared
	// by hand. Its hourly unit asks git of that repository from outside
	// every fence, with the person's sign-in to the remote, and git
	// obeys what stands in a repository's folder, its settings and
	// hooks among it: a fenced command that laid a hook there had it
	// run as the person the next time the run moved a ref or pushed
	// (the security desk's read, and its run of both in scratch, 16
	// December 2026). A version a command added to the cleared list
	// had a record held for a secret sent to the remote besides. The
	// folder whole, not the repository by its name: the lock and the
	// list lie beside it, the repository's name is a machine's to
	// set, and the run makes a repository only where none stands, so
	// one a command laid at that name first would be the one its git
	// reads.
	// What a session loses: `quest-backup back-up` and `quest-backup
	// restore` typed in a fence, a dry run among them, end at the
	// lock, which neither can make; the hourly run goes on as it did.
	// In one machine's session logs of the week before this entry,
	// 121,124 shell calls, none wrote there or ran the program; no
	// fence is laid on that machine, and the machines that lay one
	// were not counted.
	// Made first where it is absent, so a command inside lays no
	// repository of its own there, nor a link in its place: an empty
	// folder, the person's alone, on a machine no backup runs on,
	// which the run makes its repository inside as it would in one it
	// made. As a folder: a link here has its holder, the home's whole
	// data, bound read-only in its place, the quests' records with it,
	// and what it leads to left as it was. Kept only at this name: a
	// data folder that is itself a link, or one XDG_DATA_HOME names
	// elsewhere, is not followed, nor is a repository a machine's
	// settings name outside this folder. Not closed by this entry
	// either: what a command laid there before it stays, since
	// nothing sweeps it, until the backup's holder looks the folder
	// over once from outside a fence; a session begun before it lays
	// its fences without it until it ends; and reading stays open, so
	// the records the repository holds plain are read by a fenced
	// command still. The folder, never taken away from outside: a
	// kept folder removed lets its mount go in every fence laid on it.
	".local/share/quest-backup",
	// The learned rules (extensions/correction-capture): one file of
	// rules captured from the person's corrections. pi reads it as it
	// builds each prompt and says every rule there as standing
	// guidance, in each session on the machine, one in no fence among
	// them, and the advisor holds each turn against the same rules.
	// Nothing checks who wrote a rule, so a fenced command that wrote
	// the file, or laid one of its own over it, had its words obeyed
	// as the person's corrections by every session after (the risk
	// desk's read, and a run through one machine's own fence, which
	// took the write and refused one in pi's state, December 2026).
	// The folder whole, not the file by its name: the store writes a
	// file beside the rules and renames it over them, and moves a
	// file it can't read aside there, so a bind on the file alone
	// would be left behind at pi's next write, in a folder a command
	// could still lay its own file in.
	// What a session loses: a fenced command that files, mends or
	// removes a rule by hand, a `when` laid on one among it, is
	// refused its write, and so are a fenced session's own file
	// tools. `capture_lesson` files and removes a rule as it did,
	// since it writes from pi's own process, which is in no fence
	// (tests/extensions/correction-capture/filed.test.ts); a `when`,
	// which no tool lays, is the person's to lay, or a session's in
	// no fence. In one machine's 160 session logs as this entry was
	// written, none but its writer's named the file. The two folders
	// above it are pinned for it (`fence-pins.ts`), so a fenced
	// rename or hard link between the package's data and the rest of
	// the home's data is refused as one across disks, where `mv`
	// copies instead.
	// Made first where it is absent, so a command inside lays no
	// folder of its own there, nor a link in its place: an empty
	// folder, the person's alone, with the folders above it, where no
	// session has opened the store yet. As a folder: a link here has
	// its holder, the package's whole data, bound read-only in its
	// place, the hyphae's records with it where they lie there, and
	// what it leads to left as it was. Kept only at this name: a
	// rules file that is a link stays a link, with what it leads to
	// left as it was, and a store opened where XDG_DATA_HOME names
	// another folder is not followed. Not closed by this entry: what
	// a command wrote there before it stays, since nothing reads the
	// rules over, until the person does (`capture_lesson` lists
	// them); a session begun before it lays its fences without it
	// until it ends; and reading stays open.
	".local/share/pi/agentic-harness.pi/governance",
	".local/state/nix",
	".local/state/tec/toolchain",
	".local/state/pi",
	// The memory store (lib/memory): one database a realm, of the
	// facts sessions retained for a hypha or a project. pi puts a
	// scope's newest facts in the prompt of each session on it, as
	// remembered, and answers each recall from the same rows, so a
	// fenced command that wrote the database, or laid one of its own
	// over it, had its words remembered as earlier work's by every
	// session of that hypha or folder after (read at the source, and
	// a look from inside one machine's own fence, which found the
	// file open to a write, December 2026). It lies beside pi's
	// state and not in it, under a name it had before pi kept a
	// state of its own, so the entry above never held it. The folder
	// whole: a realm's database lies in a folder of its own within
	// it, and the database writes its journal beside itself.
	// What a session loses: a fenced command that writes a fact by
	// hand is refused, and a pi that a fenced command starts is shown
	// the newest facts in its prompt and can neither retain nor
	// recall, which counts each fact it answers (the database
	// answers that it is read-only), or opens no store where none
	// was opened before it, as a run through bubblewrap showed. The
	// memory tools of a
	// session retain, recall, amend and forget as they did, since
	// they write from pi's own process, which is in no fence
	// (tests/extensions/memory-integration/kept.test.ts); a carry's
	// arrival adds its notes from the node's process, and the quest
	// backup reads the file, both outside every fence.
	// Made first where it is absent, so a command inside lays no
	// folder of its own there, nor a link in its place: an empty
	// folder, the person's alone. As a folder: a link here has its
	// holder, the home's whole state, bound read-only in its place,
	// and what it leads to left as it was. Kept only at this name: a
	// state folder XDG_STATE_HOME names elsewhere is not followed.
	// Not closed by this entry: what a command wrote there before it
	// stays, since nothing tells such a fact from another, until its
	// scope's facts are read over (`memory_recall` lists them); a
	// second name a command gave the database before it, a hard link
	// elsewhere in the home's state, still writes the same file,
	// which is never replaced whole (a file here with more than one
	// name shows it); a session begun before it lays its fences
	// without it until it ends; and reading stays open. A machine's
	// own hidden row may name nothing at or above this folder, nor
	// the three beside it here: such a row stops every fenced
	// command there (`fence-hidden-broad.ts`).
	".local/state/agentic-harness",
	// A machine's node judges each carry by its claims and the fences it
	// has seen, kept here, which the Mac's fence hides outright.
	".local/state/mycelium",
	// The to-dos put before the person, one file a quest. An item may
	// carry a check, which the desktop's daemon runs as the person unless
	// the item's owner is marked fenced, and that mark lies in the same
	// file (mesh-workflow's notes/mesh-wait.md), so a command that could
	// write one had a way out of the fence. The launcher's Needs You also
	// shows each item as written, and a session opens an ask for one in
	// its own name (mesh-workflow's asks-true.ts). pi's mesh_wait, the
	// quest tool's seal and sweep and eero's daemon write them, all from
	// outside the fence; on 6 December nothing inside one did on the
	// desktop (85PKB2, bd2f7caf). Still writable beside it: the
	// mission's ledgers, which a session's own commands write. As
	// every entry here, it is the folder under the home's own state,
	// wherever XDG_STATE_HOME points.
	".local/state/mission/waiting",
	// The desktop daemon's verdicts, which settle a to-do: the folder it
	// alone writes (core.nix's to-do daemon, `--own`), the only place
	// they are read from (mesh/waiting.ts's `verdictsFile`). The file
	// the daemon also writes beside it is replaced whole at each write,
	// so no bind closes it, and nothing settles by it.
	".local/state/mission/verdicts",
	// What the person put on top (quest-workflow's wiring/on-top.ts):
	// one file, `top.json`, naming a few hyphae, why in the person's
	// words and until when. pi reads it in every session and says it
	// as the person's, in each prompt and again at each change, so a
	// fenced command that wrote it had every session told to put
	// first what the command chose, in the person's name (read at
	// the source, December 2026). It lay in the mission folder
	// itself, left writable for a session that laid it by hand at
	// the person's word, which any other fenced command then could
	// too. In a folder of its own, since the mission folder holds
	// ledgers a fenced command writes and a bind on one file is lost
	// when that file is replaced whole.
	// What a session loses: a fenced command, or a fenced session's
	// own file tools, can lay, change or take down a top no more, and
	// nothing in this package writes one yet; the person lays it, or
	// a session in no fence at their word. A `top.json` in the
	// mission folder itself is read no more, wherever one stands,
	// until it is moved here from outside a fence, and a session
	// that was told one there is told that nothing is on top. The
	// reads each session leaves, the receipt, lie in this folder
	// too: pi leaves them and takes the older ones away from its own
	// process, so in a folder a fenced command writes, as they lay
	// until this entry, a link had pi remove or lay files wherever
	// it led, the stops and the rules among them. A pi that a fenced
	// command starts leaves no read.
	// Made first where it is absent, so a command inside lays no
	// folder of its own there, nor a link in its place: an empty
	// folder, the person's alone. As a folder: a link here has its
	// holder, the mission folder, bound read-only in its place, its
	// ledgers with it, and pi says no top through it, so one laid
	// before this entry is loud and says nothing. Kept only at this
	// name: a state folder that XDG_STATE_HOME names elsewhere is
	// not followed. Not closed by this entry: a session begun before
	// it reads the old place, leaves its reads there and lays its
	// fences without it until it ends, and reading stays open.
	".local/state/mission/top",
	// The safe word's records, the stops it has made among them
	// (lib/internal/pineapple/stops.ts): one file a stop, standing
	// until the person resumes it. pi reads the stops in every
	// session and holds that session's writes by what stands there:
	// a file gone, or one that says it was resumed, is no stop. So a
	// fenced command that removed or rewrote a stop's file lifted
	// the person's stop for the machine's sessions without them, and
	// one that laid a file reaching everything held every session's
	// writes until the person resumed it (read at the source,
	// December 2026; tried in no fence where a stop stood). pi
	// already refuses a command whose words name these records and
	// are not plainly a read (lib/internal/pineapple/records.ts),
	// which sees what is typed and not what a script does.
	// The records whole, not the stops alone. The safe word's own
	// program keeps beside the stops what each stop paused, which
	// its resume undoes from outside every fence by that record. pi
	// appends its logs of what a stop would have held or parked
	// beside the stops too, from its own process, and an append
	// follows a link: one laid at a log's name had pi write a line
	// into the stops. Where the stops' folder is a link, as on a
	// cloud room, the folder it lies in is the one to keep besides.
	// What a session loses: nothing it did by a rule, since no
	// agent changes these records. The safe word's readers write
	// them, its script leaves its marks, the person's resume ends a
	// stop and pi appends its logs, each from outside every fence,
	// and reading goes on. A pi that a fenced command starts logs
	// nothing there, and goes on. On a machine whose pi is told
	// another folder for its stops (`PINEAPPLE_STOPS_DIR`), as a
	// cloud room's is, that folder is held by who owns it.
	// Made first where it is absent, so a command inside lays no
	// folder of its own there, nor a link in its place: an empty
	// folder, the person's alone, which reads as no stop, as none
	// did. As a folder: a link here has its holder, the home's
	// whole state, bound read-only in its place, and what it leads
	// to left as it was. Kept only at this name: a state folder that
	// XDG_STATE_HOME names elsewhere is not followed. Not closed by
	// this entry: a stop a command removed or laid before it, which
	// the person's list of stops shows, and a second name it gave a
	// record; a session begun before it, which lays its fences
	// without it until it ends; and reading, which stays open.
	".local/state/pineapple",
	// Scripts a machine's keeper lays for its person's hands and for a
	// push to go by (`pushRoads`, lib/core/work/push-road.ts): each runs
	// unfenced, with git of its own, at the next push of an unfenced
	// session or the next run by hand, so a fenced command that could
	// replace one had its text run outside the fence then (the security
	// desk's read of the road, 10 December). A fenced session takes no
	// road itself; the script it would have changed is another's. Laid
	// from outside the fence, as everything here is, and as a folder: a
	// link here has its holder, the home's whole state, bound read-only
	// in its place, and what it leads to left as it was.
	".local/state/rooms",
	// The desktop shell's own state, which it places and reopens the
	// person's session windows by, the mark of the boot it started in
	// among it. The value of closing it: a fenced command can't change
	// where the person's windows go, or have the shell walk its
	// reopening again. The shell alone writes it, from outside the
	// fence, and nothing a fence runs wrote there by its owner's read
	// on 11 December, so an honest fenced session loses nothing; one
	// that started the shell itself inside a fence would be refused its
	// write there. Made first where it is absent, so a command inside
	// makes none: an empty folder, the person's alone, on a machine with
	// no desktop. As a folder: a link here has its holder, the home's
	// whole state, bound read-only in its place, and what it leads to
	// left as it was. Its data is not closed by this.
	".local/state/quickshell",
	// The desktop shell's cache, where it saves each unit of its code
	// compiled and reads it back at its next start, taking one whose own
	// checksum field matches the source: nothing ties a unit's code to
	// that source, so a fenced command that could write there had its
	// code run by the shell, outside any fence (the security desk's read,
	// 11 December). The shell alone writes it, from outside the fence,
	// so its warm start stays; one started inside a fence can't save
	// its units and starts cold. Made first where the home's cache
	// folder stands. As a folder: a link here has its holder, every
	// cache in the home, bound read-only in its place, which a fenced
	// command would meet at once, and what it leads to left as it was,
	// so the units there are not kept. Kept only at this name, too: a
	// cache folder that is itself a link, or one XDG_CACHE_HOME names
	// elsewhere, is not followed. What a command laid there before this
	// entry stays; the folder is cleared once from outside the fence.
	".cache/quickshell",
	// The state the person's portal keeps: where it last was, what it
	// has seen, its buffers and the history of what was typed at its
	// line. The portal writes and reads it as the person, outside any
	// fence, so a fenced command that could write there changed what
	// the portal opens to, and one that laid a link there, at a file's
	// name or in the folder's place, had the portal write through it,
	// or copy what a fence hides to where a fence reads (the security
	// desk's read, 11 December). The portal's own files refuse a link
	// at their names now; the folder's own name is closed only here.
	// The portal alone writes it, from outside the fence, so an honest
	// fenced session loses nothing; a portal started inside a fence is
	// refused its writes and keeps nothing between windows. Made first
	// where it is absent, so a command inside makes none, nor a link in
	// its place: an empty folder, the person's alone, on a machine no
	// portal has run on. As a folder: a link here has its holder, the
	// home's whole state, bound read-only in its place, and what it
	// leads to left as it was. Kept only at this name: a state folder
	// that is itself a link, or one XDG_STATE_HOME names elsewhere, is
	// not followed. What a command laid there before this entry stays
	// until the folder is looked over once from outside a fence, and a
	// link at its name is said once a process (`tellHolderKept`). What
	// he typed at its line and sought there is hidden besides, in two
	// folders of it (`hiddenWithin`).
	".local/state/portal",
	// What the agents daemon keeps beside itself, among it each
	// session's ask of the person that it holds while that session is
	// unheard. The daemon reads that file back as its own at its next
	// start and draws each ask in it on the person's list, so a fenced
	// command that could write there laid an ask under a title and
	// words of its choosing (the security desk's read, 15 December
	// 2026). The daemon alone writes the folder, from outside the
	// fence, and nothing a fence runs writes there, so an honest fenced
	// session loses nothing. Made first where it is absent, so a
	// command inside makes none, nor a link in its place: an empty
	// folder, the person's alone, on a machine no such daemon runs on.
	// As a folder: a link here has its holder, the home's whole state,
	// bound read-only in its place, and what it leads to left as it
	// was. Kept only at this name: a state folder that is itself a
	// link, or one XDG_STATE_HOME names elsewhere, is not followed.
	// Not closed by this entry: what a command laid there before it
	// stays, and the daemon, having read an ask at its start, writes it
	// back at each move, so one is taken out only with the daemon
	// stopped; a session begun before this entry lays its fences
	// without it until it ends; and reading stays open, so an ask's
	// words are read by a fenced command still.
	".local/state/agents",
	// What the listener for what hurt the person keeps (core.nix's
	// pain-points): what it heard, his words among it, and beside that
	// its routes, a file saying who its findings are sent as, where one
	// no live cell takes goes and which cells are kept apart or never
	// sent to. The listener reads the routes at each run, outside any
	// fence, so a fenced command that could write there had his pains
	// sent to a cell of its choosing, or to none (the security desk's
	// read, December 2026). Its two units write the folder from outside
	// the fence. Three of its words a session may type write there
	// too: `pain-points read` and `pain-points hear`, which keep their
	// files in it and take no flag for another place, and
	// `pain-points aside`, its keeper's word that a pain sent before
	// the misses ledger began is none. Typed in a fence each is
	// refused its write now, as laying the routes by hand is.
	// `pain-points test` writes the mission's ledger, which stays as
	// writable as it was. Made first where it is absent, so a command
	// inside makes none, nor a link in its place: an empty folder, the
	// person's alone, on a machine no listener runs on. As a folder: a
	// link here has its holder, the home's whole state, bound
	// read-only in its place, and what it leads to left as it was.
	// Kept only at this name: a state folder that is itself a link, or
	// one XDG_STATE_HOME names elsewhere, is not followed. Not closed
	// by this entry: what a command laid there before it stays, a
	// session begun before it lays its fences without it until it
	// ends, and reading stays open, so his words kept there are read
	// by a fenced command still. A machine's own
	// row may hide them below this folder, never the folder itself: a
	// row naming an entry of this list, or lying above one, stops
	// every fenced command (`fence-hidden-broad.ts`).
	".local/state/pain-points",
	// The marks the readers of outside sources keep between rounds
	// (core.nix's sense-reader), a folder a source: when each host was
	// last read, and in a folder a host whatever its programs keep of
	// what they last read there. A round reads a host only once its
	// mark says it is due and tells the machine's node what its
	// programs found, which wakes the cells sensing it, so a fenced
	// command that could write there had a host passed over as read,
	// or a cell woken for a change that never was, in the reader's own
	// words (the security desk's read, December 2026). Each round's
	// unit and the programs it starts alone write there, under the
	// account's manager and outside every fence, and nothing in this
	// package names the folder, so an honest fenced session loses
	// nothing; a reader started by hand inside a fence keeps no marks.
	// Made first where it is absent, so a command inside makes none,
	// nor a link in its place: an empty folder, the person's alone, on
	// a machine no reader runs on. As a folder: a link here has its
	// holder, the home's whole state, bound read-only in its place, and
	// what it leads to left as it was. Kept only at this name: a state
	// folder that is itself a link, or one XDG_STATE_HOME names
	// elsewhere, is not followed. Not closed by this entry: what a
	// command laid there before it stays, and a session begun before
	// it lays its fences without it until it ends.
	".local/state/sense-reader",
	// The clone of core the delivery watch keeps fetched (core.nix's
	// cadence), which its git, the pains' listener's and the agents
	// daemon read from outside every fence. Git obeys what stands in a
	// repository's folder, its settings and hooks among it, and the
	// watch sweeps the clone as a run fetches into it, not before each
	// of its reads, so a fenced command that wrote there between a
	// sweep and git's next run had its program run as the person,
	// outside any fence (the security desk's read, December 2026):
	// this entry is what ends that. The clone alone, not the watch's
	// folder whole: a session's own word that a finding is fixed,
	// `cadence owe`, rewrites the ledger beside the clone, and is the
	// one way a finding closes, so the whole folder closed would stop
	// that in every fenced session.
	// An entry for the clone alone leaves two ways round it. The clone
	// moved aside for another is closed here: it is a mount inside the
	// fence and the folders above it are pinned (`fence-pins.ts`). A
	// repository laid above it, in the watch's folder, is closed only
	// in part, and by the watch. Its fetches, the listener and the
	// daemon name the clone as the repository itself, or read it
	// through one of their own; but most of the watch's reads run git
	// inside the clone, and where git won't take what stands there, an
	// empty folder among it, git looks in the folders above. The
	// watch's units stop that look at its folder (the ceiling in
	// cadence's home.nix); a `cadence` typed outside a fence has no
	// such stop.
	// Made first where it is absent, so a command inside lays no clone
	// of its own there, nor a link: an empty folder, which the watch
	// makes its clone inside and never renames over, and which the
	// pains' listener takes for a core, so on a machine with no watch
	// it no longer says that none stands. A `cadence hour` typed in a
	// fence can neither sweep the clone nor fetch into it, so what it
	// would ask git there it reads as unread, and a `cadence tick`
	// typed in one ends at the sweep. As a folder: a link at this name
	// has its holder, the watch's folder, bound read-only in its
	// place, the ledger with it, so `cadence owe` is refused in every
	// fence until the link is removed outside one. Kept only at this
	// name: a link at the watch's folder, or a state folder that is
	// one or that XDG_STATE_HOME names elsewhere, is not followed, and
	// a command can put a folder of its own in such a link's place.
	// Not closed by this entry, and waiting on a way for `cadence owe`
	// out of the fence: the ledger, the stops said of machines and the
	// cards beside the clone stay writable, so a fenced command can
	// file a must under any owner's name, close a finding or say a
	// machine stopped. Nor these: a repository laid in the watch's
	// folder, asked by a `cadence` typed outside a fence while no
	// clone stands; what a command laid in the clone before this
	// entry, until a sweep next takes the clone's lock, which a fenced
	// command can hold, since reading is all it takes; a link laid at
	// either name before it; and what a session begun before it does
	// until it ends.
	".local/state/cadence/core.git",
	// The to-do daemon's folder, which holds its own clone of core and
	// nothing else. The daemon asks git of that clone, and fetches
	// into it, from outside every fence and with nothing swept first,
	// so a fenced command that wrote the clone's settings or laid a
	// hook there had its program run as the person at the daemon's
	// next fetch (read at source beside the watch's clone, 16 December
	// 2026). The folder whole, since the daemon alone writes there and
	// nothing a session types does, so an honest fenced session loses
	// nothing; and not the clone by its own name, which the daemon
	// clones into only where no folder stands, so one made first would
	// stay empty for good. Made first where it is absent, so a command
	// inside lays no clone of its own there, nor a link in its place:
	// an empty folder, the person's alone, on a machine no such daemon
	// runs on. As a folder: a link here has its holder, the home's
	// whole state, bound read-only in its place, and what it leads to
	// left as it was. Kept only at this name: a state folder that is
	// itself a link, or one XDG_STATE_HOME names elsewhere, is not
	// followed. Not closed by this entry: a session begun before it
	// lays its fences without it until it ends; and what a command
	// laid in the clone before it stays, since nothing sweeps it,
	// until the clone is removed once from outside a fence, after
	// every such session has ended, which the daemon then makes anew.
	// The clone, never this folder: a kept folder taken away from
	// outside lets its mount go in every fence laid on it, where a
	// command then makes one of its own, as writable as it likes.
	".local/state/to-do",
	".pi/agent",
	".node_modules",
	".node_libraries",
	".pi/node_modules",
	".local/node_modules",
	".local/share/node_modules",
	".local/state/node_modules",
	"node_modules",
] as const;

/** The folder the agent fence keeps its commands' own state in. */
export const FENCE_FOLDER = ".cache/pi-fence";
