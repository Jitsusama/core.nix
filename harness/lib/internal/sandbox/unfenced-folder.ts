/**
 * Folders a sandbox won't let a command take as its own to write, since
 * what's written there is read later outside every sandbox: the home
 * folder's startup files, a repository's git folder, the records a
 * machine's mycelium node trusts, and the code pi's host compiled for
 * the next one, the folders in a kept repository home outside a repository's
 * work (but for pi-fence on Linux, whose bubblewrap keeps them read-only),
 * every path in the home folder the agent fence hides or keeps read-only,
 * npm's and Docker's configs among them, wherever their links lead,
 * and what it hides outside it, such as nix-offload's lenders' tokens,
 * which it keeps from its commands for the same reason. Strict makes a
 * command's folder writable, on Linux and the Mac alike, and pi's file
 * tools write it, so each asks here first, as pi-fence does for each kind:
 * one list, the fence's own, so what strict grants can't drift from what
 * the fence closes. Closing these to the fence's other commands is its own
 * lists' work: the node's records and pi's state are read-only there, and
 * node's and jiti's caches in the temporary folder are the fence's own
 * (fence-temp-caches.ts).
 */
import { lstatSync, realpathSync, statSync } from "node:fs";
import { basename, dirname, join, resolve, sep } from "node:path";
import { runtimeCompileFolders } from "../fence/compile-cache-place.ts";
import { lenderFolders } from "../fence/fence-builders.ts";
import { DISK } from "../fence/fence-disk.ts";
import { DOCKER_CONFIG } from "../fence/fence-docker.ts";
import {
	hiddenHome,
	type MachineHidden,
	machineHidden,
} from "../fence/fence-hidden.ts";
import {
	fenceFolders,
	keptHomeAbove,
	readOnlyPaths,
} from "../fence/fence-home.ts";
import { byHomeName, otherHomeNames } from "../fence/fence-home-names.ts";
import { NPMRC } from "../fence/fence-npmrc.ts";
import { namedRepositoryHomes } from "../fence/fence-repository-homes.ts";
import { fenceRuntimeDir } from "../fence/fence-runtime-dir.ts";
import {
	MAC_HIDDEN,
	MAC_PROGRAMS,
	MAC_READ_ONLY,
} from "../fence/fence-seatbelt.ts";
import { tempCodeCaches } from "../fence/fence-temp-caches.ts";
import { cacheDir, stateDir } from "../paths.ts";
import { cutTreeDir } from "../work-records.ts";
import { landsAt, linksOn } from "./leads-to.ts";
import { lies, namedGitFolder, real, within } from "./tree-git.ts";

/**
 * What a session's own refusal of its folder names as refusing: the
 * sandbox's variable set to strict, as `sandbox.ts` names them.
 */
export const ASKED = "PI_SANDBOX=strict";

/**
 * Where a machine's node reads what it trusts: pi's host records, which
 * say each hosted session's fence, and the node's own state. A command
 * that could write one could tell the node a session is fenced tighter
 * than it is (ISXEG8, 19 November). Strict refuses both as a command's
 * folder, and the agent fence keeps both read-only (fence-read-only.ts).
 */
export function nodeRecords(home: string): string[] {
	return unique([
		join(home, ".local/state/pi/agentic-harness.pi/hosts"),
		join(home, ".local/state/mycelium"),
		stateDir("hosts"),
	]);
}

/**
 * Where pi and its host keep the code they compiled, which the next one
 * started outside every sandbox runs as its own (ISXEG8, 19 November):
 * the host's cache and node's in the login's runtime folder, where they
 * now lie on Linux, and in pi's state, where they lie on a Mac and lay
 * before, with what node 22 stripped (stripped-source.mjs), and in the
 * cache folder, where an older install kept the
 * host's, and node's and jiti's in the temporary folder, where a pi left
 * to itself keeps them. The fence holds each closed to its other
 * commands; strict would make one writable as a command's own folder.
 */
export function compiledCode(
	home: string,
	env: NodeJS.ProcessEnv = process.env,
): string[] {
	return unique([
		...runtimeCompileFolders(env),
		join(home, ".local/state/pi/agentic-harness.pi/host-compile"),
		join(home, ".local/state/pi/agentic-harness.pi/node-compile-cache"),
		join(home, ".local/state/pi/agentic-harness.pi/stripped-source"),
		stateDir("host-compile"),
		stateDir("node-compile-cache"),
		stateDir("stripped-source"),
		join(home, ".cache/pi/agentic-harness.pi/host-compile"),
		cacheDir("host-compile"),
		...tempCodeCaches(),
	]);
}

/**
 * The paths the agent fence hides or keeps read-only, for the home folder
 * as spelled and as its links lead, and each as its own links lead: what
 * the fence keeps from its commands, on a Mac as its own fence closes
 * more, its programs' folders outside the home among them. Its hidden
 * files count too, since strict lays no hide of its own, so a folder
 * holding one would grant the file itself. With `hidden`, only what the
 * fence hides, which reading would already hand over: ~/.ssh among them,
 * which the fence empties but for what `FENCE_HIDDEN.sshKept` keeps.
 * Each is spelled as the list spells it; closedHere follows its links,
 * and pi's file tools spell a path the way the list does on a Mac.
 * `hides` is the fence's hidden list, the machine's own rows with it,
 * read from its config where it isn't handed.
 */
export function closedPaths(
	home: string,
	mac: boolean,
	hidden: boolean,
	elsewhere: boolean,
	hides: readonly string[] = hiddenHome(machineHidden(home)),
): string[] {
	const closedFrom = (from: string) => [
		...hides.map((entry) =>
			join(from, entry.endsWith("/") ? entry.slice(0, -1) : entry),
		),
		...(mac ? MAC_HIDDEN.map((entry) => join(from, entry)) : []),
		// The fence hands its commands an npm config without its tokens and
		// a Docker config without its logins, so reading either hands them over.
		join(from, NPMRC),
		join(from, DOCKER_CONFIG),
		...(hidden ? [join(from, ".ssh")] : readOnlyPaths(from)),
		...(mac && !hidden ? MAC_READ_ONLY.map((entry) => join(from, entry)) : []),
	];
	return unique([
		...unique([home, real(home)]).flatMap(closedFrom),
		...(mac && !hidden ? MAC_PROGRAMS : []),
		...(elsewhere ? closedElsewhere(hidden) : []),
	]);
}

/**
 * What the fence hides outside the home folder, which strict's own reach
 * leaves out but a working folder there would let in: each nix-offload
 * lender's folder, whose cloud token is Joel's own (fence-builders.ts),
 * the runtime folder, the system bus and X's sockets, each where it is
 * there, so a machine with none refuses no folder for them. With
 * `hidden`, not the bus's or X's, which hold only sockets, so reading
 * beside them hands over nothing.
 */
function closedElsewhere(hidden: boolean): string[] {
	// As the fence lays it, so a slashed name hides the folder it empties.
	const runtime = fenceRuntimeDir(process.env);
	const sockets = hidden ? [] : ["/run/dbus", "/tmp/.X11-unix"];
	return [
		...lenderFolders(DISK),
		...[...(runtime ? [runtime] : []), ...sockets].filter(isThere),
	];
}

/** The other names this machine's mount table gives the home folder. */
const homeNamesHere = (home: string) => otherHomeNames(home, DISK);

/**
 * A working folder as the home's own name says it. A machine's mount
 * table may give the home another name, and a folder by that name is
 * the same folder: strict judged it by name alone, so it started in the
 * home by the other name and its commands wrote the home's files (the
 * risk desk, 17 December 2026). `folder` is `asked` by the home's name
 * where it lies in the home by another, as named or as its links lead,
 * and `asked` itself anywhere else; `holdsHome` says `asked` is or
 * holds one of those names, as a folder that holds the home does.
 */
function byHomesName(
	asked: string,
	home: string,
	place: FolderPlace,
): { readonly folder: string; readonly holdsHome: boolean } {
	const others = (place.homeNames ?? homeNamesHere)(home);
	if (others.length === 0) return { folder: asked, holdsHome: false };
	const named = [resolve(asked), landsAt(asked)]
		.map((at) => ({ at, as: byHomeName(at, home, others) }))
		.find(({ at, as }) => as !== at);
	return {
		folder: named?.as ?? asked,
		holdsHome: others.some((other) => within(other, asked)),
	};
}

function unique(paths: string[]): string[] {
	return [...new Set(paths)];
}

/**
 * Whether anything is at `path`. A path whose folder is a file, or one
 * it can't look in, has nothing there, rather than throwing out of the
 * check: a command can turn a linked folder into a file.
 */
function isThere(path: string): boolean {
	try {
		return lstatSync(path, { throwIfNoEntry: false }) !== undefined;
	} catch {
		return false;
	}
}

/** Whether `folder` is a repository, as a `.git` of any kind in it says. */
function holdsGit(folder: string): boolean {
	return isThere(join(folder, ".git"));
}

/**
 * `path` as its volume spells it, or as given where it isn't there: on a
 * Mac a name in other case, or folded otherwise, is the folder it opens.
 */
export function onDisk(path: string): string {
	try {
		return realpathSync.native(path);
	} catch {
		// Not there yet: nothing on disk to spell it otherwise.
		return path;
	}
}

/** Where `path` really is, past its links, and on a Mac as its volume spells it. */
function reallyAt(path: string, mac: boolean): string {
	const really = real(resolve(path));
	return mac ? onDisk(really) : really;
}

/**
 * The git folder `cwd` lies in, as spelled or past its links: one named
 * `.git`, or a bare repository's, which holds `HEAD` and `objects`. The
 * search for a bare one stops at the first folder holding a `.git`, as
 * tree-git's foundGit does, so a worktree kept inside its bare
 * repository's folder is judged by its own git, not the repository's.
 */
function gitFolderOf(
	cwd: string,
	really: string,
	fold: (path: string) => string,
): string | undefined {
	const named = (path: string): string | undefined => {
		const parts = path.split(sep);
		const at = parts.findIndex((part) => fold(part) === ".git");
		return at < 0 ? undefined : parts.slice(0, at + 1).join(sep);
	};
	const found = named(resolve(cwd)) ?? named(really);
	if (found) return found;
	for (let folder = really; ; folder = dirname(folder)) {
		if (isBare(folder)) return folder;
		if (isThere(join(folder, ".git")) || dirname(folder) === folder) {
			return undefined;
		}
	}
}

/** Whether `folder` is a bare repository: a `HEAD` file and an `objects` folder. */
function isBare(folder: string): boolean {
	try {
		return (
			statSync(join(folder, "HEAD")).isFile() &&
			statSync(join(folder, "objects")).isDirectory()
		);
	} catch {
		return false;
	}
}

/**
 * The closed path `cwd` lies in or holds, and which, unless it lies in a
 * tree the broker cut. On a Mac each is matched folded, as its volumes
 * fold names, so `.SSH` is `.ssh`: folded only after its links are
 * followed, since a link's own target keeps the case it was written in.
 */
function closedHere(
	cwd: string,
	home: string,
	place: FolderPlace,
	hidden = false,
): { readonly path: string; readonly within: boolean } | undefined {
	const mac = place.mac ?? process.platform === "darwin";
	const spelled = (path: string) => (mac ? path.toLowerCase() : path);
	const at = spelled(resolve(cwd));
	const really = spelled(reallyAt(cwd, mac));
	const trees = spelled(real(resolve(place.treesRoot ?? cutTreeDir())));
	if (spelledWithin(really, trees) && really !== trees) return undefined;
	// A closed path the folder lies in before one it holds, so ~/.config
	// is named, not a hidden folder within it; each matched as the folder
	// is spelled first, so the refusal names it the way the folder reached
	// it, then as both really are, past links, still naming the first
	// closed path as the list spells it.
	// pi-fence's bubblewrap lays what it hides outside the home as its own.
	const elsewhere = !(place.cachesClosed && !mac);
	const closed = closedPaths(home, mac, hidden, elsewhere, place.hides).map(
		(path) => ({
			path,
			as: spelled(path),
			// One whose links can't be followed is matched where they lead and
			// spelled past that, as within judges the trees.
			is: spelled(landsAt(path)),
			// Each link on the way decides where it leads, so a folder holding
			// one may send it anywhere, a loop's links among them: one taken
			// out leaves a name a command may write.
			through: linksOn(path).map(spelled),
		}),
	);
	const lies =
		closed.find((each) => spelledWithin(at, each.as)) ??
		closed.find((each) => spelledWithin(really, each.is));
	if (lies) return { path: lies.path, within: true };
	// One that is there before one that isn't, so the refusal sends no
	// one looking for a key this machine never had.
	const there = (each: { readonly path: string }) => isThere(each.path);
	const holds = (each: (typeof closed)[number]) =>
		spelledWithin(each.as, at) ||
		spelledWithin(each.is, really) ||
		each.through.some((link) => spelledWithin(link, really));
	const held =
		closed.find((each) => holds(each) && there(each)) ??
		closed.find((each) => spelledWithin(each.as, at)) ??
		closed.find((each) => spelledWithin(each.is, really)) ??
		closed.find(holds);
	return held ? { path: held.path, within: false } : undefined;
}

/**
 * Whether strict lets pi's file tools read nothing in `cwd` either: the
 * home folder or one holding it, or a folder lying in or holding what the
 * fence hides. A folder strict refuses only for its commands, as a plain
 * checkout holding its git folder, is still read, so a session started
 * there keeps its repository's files and AGENTS.md.
 */
export function strictReadsNothingIn(
	cwd: string,
	home: string,
	place: FolderPlace = {},
): boolean {
	if (unfencedFolder(cwd, home, undefined, place) === undefined) return false;
	const { folder, holdsHome } = byHomesName(cwd, home, place);
	return (
		holdsHome ||
		within(home, folder) ||
		hiddenFolder(cwd, home, undefined, place) !== undefined
	);
}

/**
 * The folder a strict pi asked to start in `cwd` starts in instead, or
 * nothing where it stays: `workspace`'s, where strict would read
 * nothing in `cwd` and would read there. Both folders are judged by
 * the one reading of the machine's rows handed here. Where the rows
 * couldn't be read it stays: the session's own sandbox then refuses
 * every command and file tool in the reader's words, and no folder
 * chosen here would change that.
 */
export function strictStartsIn(
	cwd: string,
	home: string,
	machine: MachineHidden,
	workspace: () => string | undefined,
): string | undefined {
	if ("refused" in machine) return undefined;
	const place = { hides: hiddenHome(machine) };
	if (!strictReadsNothingIn(cwd, home, place)) return undefined;
	const folder = workspace();
	return folder !== undefined &&
		unfencedFolder(folder, home, undefined, place) === undefined
		? folder
		: undefined;
}

/**
 * Why pi's file tools can't read in `cwd` either, when it lies in or holds
 * a path the fence hides: reading there hands over what the fence empties.
 */
export function hiddenFolder(
	cwd: string,
	home: string,
	asker = ASKED,
	place: FolderPlace = {},
): string | undefined {
	const { folder } = byHomesName(cwd, home, place);
	const closed = closedHere(folder, home, place, true);
	if (!closed) return undefined;
	return `${asker} won't let pi's file tools read in ${cwd}, which ${closed.within ? "lies in" : "holds"} ${closed.path}, a path the fence hides. Start it in the folder it works on.`;
}

/**
 * Why the fence runs no command in `cwd`, when it lies in a folder the
 * fence empties: the command would start in the emptied folder and find
 * nothing of its work. A folder that only holds such a place runs, the
 * place emptied within it, and so does one in a file's row, which
 * empties no folder. The links above a hidden place are followed, as
 * the home's own may be one, and never a link standing at the place: a
 * fenced command can lay one where the folder isn't there yet, and the
 * fence leaves it shown or empties where it leads (`hiddenArgs` in
 * `fence.ts`), never the folders its target holds, so a link to the
 * home would otherwise stop every command under it.
 */
export function emptiedFolder(
	cwd: string,
	home: string,
	hides: readonly string[],
): string | undefined {
	const at = resolve(cwd);
	const really = real(at);
	const folders = hides
		.filter((entry) => entry.endsWith("/"))
		.map((entry) => entry.slice(0, -1));
	for (const from of unique([home, real(home)])) {
		for (const folder of folders) {
			const place = join(from, folder);
			if (isLink(place)) continue;
			// As the folder is named, then as both really lie, past the
			// links above the place.
			const lands = join(real(dirname(place)), basename(place));
			if (spelledWithin(at, place) || spelledWithin(really, lands)) {
				const where =
					at === place || really === lands ? "" : `, which lies in ${place}`;
				return `The fence runs no command in ${cwd}${where}, a place it hides: the command would find that folder empty. Start the session in the folder it works on.`;
			}
		}
	}
	return undefined;
}

/** Whether a link stands at `path`, one that can't be looked at standing as none. */
function isLink(path: string): boolean {
	try {
		return lstatSync(path).isSymbolicLink();
	} catch {
		return false;
	}
}

/** Whether `path` is `folder` or lies inside it, as both are spelled. */
function spelledWithin(path: string, folder: string): boolean {
	return path === folder || path.startsWith(`${folder}/`);
}

/** Where a folder is judged: the broker's trees, and whether on a Mac. */
export interface FolderPlace {
	/**
	 * Where the work broker cuts its trees, each of which the fence binds
	 * back writable inside pi's read-only state, so a folder in one is
	 * spared the fence's closed paths; the broker's own by default.
	 */
	readonly treesRoot?: string;
	/** Whether on a Mac, whose volumes fold case; this process's by default. */
	readonly mac?: boolean;
	/**
	 * Whether the run's own fence lays the temporary folder's code caches
	 * as its own mounts, as pi-fence's does, so a folder holding one is its
	 * to grant; strict's shell and file tools lay none, so they refuse
	 * them here, and every other compiled-code folder is refused for both.
	 * On Linux that fence also lays what it hides outside the home folder,
	 * so a folder such as /tmp, holding X's sockets, is its to grant too.
	 */
	readonly cachesClosed?: boolean;
	/**
	 * The fence's hidden list, the machine's own rows with it
	 * (`hiddenHome` in `fence-hidden.ts`); read from the machine's
	 * config where it is left out, so a caller that forgets it still
	 * refuses what its machine hides.
	 */
	readonly hides?: readonly string[];
	/**
	 * The other names the machine's mount table gives the home folder
	 * (`otherHomeNames` in `fence-home-names.ts`), read from the table
	 * where it is left out: a folder by one is judged as the home's own.
	 */
	readonly homeNames?: (home: string) => readonly string[];
}

/**
 * Why the sandbox can't let commands write `cwd`, when it can't: its
 * writes would reach what runs outside the sandbox later, as `asker` says.
 */
export function unfencedFolder(
	asked: string,
	home: string,
	asker = ASKED,
	place: FolderPlace = {},
) {
	const refusing = (holds: string) =>
		`${asker} won't let commands write ${asked}, which holds ${holds}, so no command runs. Start it in the folder it works on.`;
	// Judged by the home's own name, and refused in the name it was asked by.
	const { folder: cwd, holdsHome } = byHomesName(asked, home, place);
	// On a Mac, each also folded, as its volumes fold names.
	const mac = place.mac ?? process.platform === "darwin";
	const folded = (path: string) => reallyAt(path, mac).toLowerCase();
	// A link on the way to a folder that lies in the working folder is one a
	// command may take out and make again, leading the folder anywhere: one
	// to nothing at the fence's homes becomes the folder its cargo runs from.
	const landed = landsAt(cwd);
	const holdsLink = (link: string) =>
		lies(link, landed) ||
		(mac && lies(link.toLowerCase(), landed.toLowerCase()));
	const meets = (folder: string) =>
		within(folder, cwd) ||
		within(cwd, folder) ||
		linksOn(folder).some(holdsLink) ||
		(mac &&
			(spelledWithin(folded(cwd), folded(folder)) ||
				spelledWithin(folded(folder), folded(cwd))));
	if (
		holdsHome ||
		within(home, cwd) ||
		(mac && spelledWithin(folded(home), folded(cwd)))
	) {
		return refusing(
			"the home folder and the startup files that run outside the sandbox",
		);
	}
	// A repository home the settings name holds clones git outside the
	// sandbox trusts, so a folder holding one is refused as the home is.
	const named = namedRepositoryHomes(home).find((top) => within(top, cwd));
	if (named !== undefined) {
		return refusing(
			`${named}, a repository home the person's settings name, whose hooks and settings git runs outside the sandbox`,
		);
	}
	const records = nodeRecords(home);
	if (records.some(meets)) {
		return refusing(
			"or lies in the records this machine's node trusts (its own and pi's host records)",
		);
	}
	// The fence lays a tmpfs of its own over each: the temporary folder's
	// caches, and on Linux the runtime folder's, with the runtime folder
	// or alone (fence.ts's `compileRoots`).
	const caches = new Set(
		place.cachesClosed
			? [...tempCodeCaches(), ...(mac ? [] : runtimeCompileFolders())]
			: [],
	);
	const code = compiledCode(home).filter((folder) => !caches.has(folder));
	if (code.some(meets)) {
		return refusing(
			"or lies in the code pi and its host compiled, which the next one runs outside the sandbox",
		);
	}
	// The fence's cargo and gradle run what their homes hold, and its
	// gcloud reads its settings folder (fence-home.ts).
	if (Object.values(fenceFolders(home)).some(meets)) {
		return refusing(
			"or lies in the agent fence's own state, which its commands run later",
		);
	}
	const closed = closedHere(cwd, home, place);
	if (closed) {
		return closed.within
			? `${asker} won't let commands write ${asked}, which lies in ${closed.path}, a path the fence hides or keeps read-only, so no command runs. Start it in the folder it works on, or in a tree the work tool cuts.`
			: `${asker} won't let commands write ${asked}, which holds ${closed.path}, a path the fence hides or keeps read-only, so no command runs. Start it in a folder within, beside none of them, or in a tree the work tool cuts.`;
	}
	// Folded on a Mac too, whose volumes would reach ~/src spelled ~/SRC,
	// but only to compare: the disk is asked as the folders are spelled,
	// which a case-sensitive volume needs.
	const fold = (path: string) => (mac ? path.toLowerCase() : path);
	const really = reallyAt(cwd, mac);
	// Any git folder it lies in, wherever: its hooks and settings run
	// outside the sandbox at the next git, and the fence keeps them
	// read-only. A folder further above one is judged as any other.
	const git = gitFolderOf(cwd, really, fold);
	if (git) {
		return `${asker} won't let commands write ${asked}, which lies in ${git}, a repository's git folder, whose hooks and settings git runs outside the sandbox, so no command runs. Work in the repository's tree the work tool cuts (\`work tree\`) or a snapshot.`;
	}
	// pi-fence's bubblewrap keeps the repository homes read-only itself.
	const above =
		place.cachesClosed && !mac
			? undefined
			: unique([home, real(home)])
					.map((from) => keptHomeAbove(really, from, holdsGit, fold))
					.find((top) => top !== undefined);
	if (above) {
		return `${asker} won't let commands write ${asked}, which lies in ${above} outside any repository's work, where a command could write the hooks and settings git runs outside the sandbox, so no command runs. Work in a repository's tree the work tool cuts (\`work tree\`) or a snapshot.`;
	}
	// Its own git folder, or one its .git file names inside it, as where a
	// bare repository's worktrees sit beside it (`gitdir: ./.bare`).
	try {
		const named = namedGitFolder(cwd);
		if (
			statSync(join(cwd, ".git")).isDirectory() ||
			(named !== undefined && within(named, cwd))
		) {
			return `${asker} won't let commands write ${asked}, which holds its repository's git folder, whose hooks and settings git runs outside the sandbox, so no command runs. Work in a tree the work tool cuts (\`work tree\`) or a snapshot, whose git folder lies elsewhere; a plain clone won't do.`;
		}
	} catch {
		// No git folder here, or a worktree's .git file pointing elsewhere.
	}
	return undefined;
}
