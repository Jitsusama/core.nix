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
	".local/state/nix",
	".local/state/tec/toolchain",
	".local/state/pi",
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
	// desktop (85PKB2, bd2f7caf). Still writable beside it, since an
	// orchestrator writes there by hand: what the person put on top. As
	// every entry here, it is the folder under the home's own state,
	// wherever XDG_STATE_HOME points.
	".local/state/mission/waiting",
	// The desktop daemon's verdicts, which settle a to-do: the folder it
	// alone writes (core.nix's to-do daemon, `--own`), the only place
	// they are read from (mesh/waiting.ts's `verdictsFile`). The file
	// the daemon also writes beside it is replaced whole at each write,
	// so no bind closes it, and nothing settles by it.
	".local/state/mission/verdicts",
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
