/**
 * One carried tree put in place on the machine it arrives on, as
 * [`arrive.ts`](arrive.ts) asks for each tree its done file names.
 *
 * A tree is cloned from its origin where it isn't, borrowing the objects
 * of a repository beside it with the same origin ([`twin.ts`](twin.ts)),
 * or cut as a worktree of a checkout the fence guards; or fetched where
 * it already is. It is then given what the bundle left out from the
 * remotes it names, the bundle's commits, checked out on its branch at
 * its head, and given its changes. A folder already there with another
 * origin or work of its own is refused, never written over; and so is a
 * branch here holding commits the carried one lacks. A tree that already
 * stands as carried is left as it is, so arriving again does no harm.
 *
 * Where the arriving session runs in a fence, the git of a tree made
 * from the address its done file names runs inside that fence, all of
 * it ([`fenced-git.ts`](fenced-git.ts)): the done file is a fenced
 * session's words, and out here its address would be asked with the
 * person's keys. Two trees keep the arrival's own git, since their
 * settings and their origin are the person's, which no fenced command
 * writes: one cut from a checkout the fence guards, and one that
 * stands as such a checkout or a worktree of one. What looks for
 * that checkout, and for a twin, stays the arrival's own as well: it
 * reads the settings of the repositories beside the tree's place and
 * gives git no address. A fence grants its session the trees the
 * records name it on, so the folder such a tree is cloned in is
 * written down for the session first ([`arrival-holds.ts`](arrival-holds.ts)),
 * and a place among the checkouts a fence guards is refused where
 * nothing stands: a clone there would be one a later arrival trusts.
 *
 * A tree placed in the trees a room's sessions share is made another
 * way, from the room's own store ([`room-tree.ts`](room-tree.ts)), and
 * the one its session left there before makes way for it whole
 * ([`earlier-tree.ts`](earlier-tree.ts)).
 */

import { existsSync, renameSync } from "node:fs";
import { join } from "node:path";
import type { Exec, ExecResult } from "../../core/exec/index.ts";
import type { FenceKind } from "../../mesh/presence.ts";
import { guardsGitFolder } from "../fence/fence.ts";
import { real, treeGit, within } from "../sandbox/tree-git.ts";
import { type Grants, grantsOf, type Holding } from "./arrival-holds.ts";
import { placedFor, placeRefused } from "./arrival-place.ts";
import {
	type BranchesCame,
	branchesArrive,
	branchesStayed,
} from "./arrive-branches.ts";
import { andLeft, claimed, letGoOf, strayClonesGone } from "./clone-aside.ts";
import { type Cut, cutFrom, holderOf, uncut } from "./cut.ts";
import { type FenceAt, fencedExec, unrunInFence } from "./fenced-git.ts";
import { flagIn, type HandedTree, helperIn, underHome } from "./handover.ts";
import { messageOf } from "./message.ts";
import {
	BOUNDED,
	gitIn,
	type Held,
	holdToOrigin,
	saidOf,
	takeView,
	timed,
	type ViewGit,
	wasStopped,
} from "./origin-view.ts";
import { LEFT_AFTER_MS, type Room, roomTree } from "./room-tree.ts";
import { standOnBranch, standsAsCarried, takeBundle } from "./settle-tree.ts";
import type { InTurn } from "./several-at-once.ts";
import { openWhereStood, standSparse } from "./sparse.ts";
import { cloningAt, guardedCheckoutOf, twinOf } from "./twin.ts";

/**
 * How long a tree has to clone or fetch its origin and fetch the commits
 * it needs, all told, over any transport. A tree far
 * behind a big trunk on a slow link takes long, so this only stops a
 * fetch that would never end; `BOUNDED` stops an http link that stalls
 * well before.
 */
export const CATCHING_UP = 3600;

/** What arriving says of one tree, as `pi-carry arrive` prints it; of its other branches, as arrive-branches.ts does. */
export interface TreeLine extends BranchesCame {
	readonly kind: "tree";
	readonly path: string;
	readonly branch: string;
	readonly did: "cloned" | "fetched" | "refused";
	readonly why?: string;
	/**
	 * For a tree that arrived, why it claims less of origin than
	 * origin holds, so a carry onward may bundle more.
	 */
	readonly unsure?: string;
	/**
	 * For a tree made on a room, each branch its store fetched from
	 * origin for a commit it lacked, the name it was fetched under and
	 * how long it took (room-store.ts).
	 */
	readonly asked?: string;
	/**
	 * For a tree that arrived, why the work broker's records don't say
	 * its session holds it, and what that costs (arrival-holds.ts).
	 */
	readonly unheld?: string;
	/**
	 * For a tree made in a room's shared trees, where the tree its
	 * session left there before was put aside whole to make way for it.
	 */
	readonly earlier?: string;
	/**
	 * For a tree refused in a room's shared trees, where a folder that
	 * isn't its session's lies: moved as the session's earlier tree was
	 * to be put aside, and not moved back.
	 */
	readonly stranded?: string;
	/**
	 * For a tree made as a folder's `src` on a room, why that folder
	 * bears no mark of its hypha (tree-mark.ts).
	 */
	readonly unmarked?: string;
	/**
	 * For a tree made on a room, why its top couldn't be laid for
	 * another account to enter (tree-top.ts).
	 */
	readonly topShut?: string;
}

/**
 * A tree's line as it came, and, for one made in a room's shared
 * trees, which folder was made (stands-as.ts): for the records alone,
 * so it is taken off before the line is said.
 */
type Came = TreeLine & { readonly stood?: string };

/** git run in one tree, three ways of hearing it, and its refs set. */
type TreeGit = ViewGit;

/** How a clone was made, before it is known which git its tree keeps. */
type Cloned =
	| { readonly kind: "cloned"; readonly unsure?: string }
	| { readonly kind: "refused"; readonly why: string };

/**
 * How a tree stood before it was given its commits, and the git the
 * rest of its arrival runs through: the arrival's own, or one inside
 * its session's fence.
 */
type Readied =
	| (Exclude<Cloned, { kind: "refused" }> & { readonly git: TreeGit })
	/** Cut as a worktree of a checkout the fence guards. */
	| ({ readonly kind: "cut"; readonly git: TreeGit } & Cut)
	| { readonly kind: "fetched" | "already"; readonly git: TreeGit }
	| { readonly kind: "refused"; readonly why: string };

/** Where a tree arrives, and the seconds it has left to reach origin in. */
interface Here {
	readonly home: string;
	readonly trees: string;
	readonly left: () => number;
	/** On a room, the trees its sessions share and the store they borrow. */
	readonly room?: Room;
	/** How trees made together take turns at the store; at once, left out. */
	readonly inTurn?: InTurn;
	/**
	 * The arriving session's runs inside its fence, standing in a
	 * folder, where its arrival names a fence; left out, a tree's git
	 * runs as the arrival does.
	 */
	readonly inFence?: FenceAt;
	/**
	 * Whether that fence is a strict one, which runs no command in a
	 * folder holding its own git folder, so no tree is cloned for it.
	 */
	readonly strict?: boolean;
	/** The arrival's own stop, which stops a git run inside the fence too. */
	readonly stopped?: AbortSignal;
	/**
	 * What writes the session down on a folder made here before a
	 * fence is laid in it (arrival-holds.ts); left out where the
	 * arrival writes no tree down, and never asked where no fence is.
	 */
	readonly grants?: Grants;
	/**
	 * Why the tree the records name `named`, standing at `at` in a
	 * room's shared trees, isn't the arriving session's own to put
	 * aside, or nothing where it is; left out where no session arrives.
	 * `seen` is the folder looked at there that a move is held to, and
	 * `builtOn` whether the carried tree builds on the one there.
	 */
	readonly notOwn?: (
		named: string,
		at: string,
		seen: string | undefined,
		builtOn: boolean,
	) => string | undefined;
}

/** What an arrival is handed of this machine for the trees it makes. */
export interface TreesArriving {
	/** The session asked to arrive, which a fence is laid for. */
	readonly session: string;
	/**
	 * On a room, the trees folder its sessions share and the store they
	 * borrow, where a tree placed in that folder is made; left out on any
	 * other machine, which takes no tree there.
	 */
	readonly room?: Room;
	/**
	 * A session's runs inside its fence on this machine, for the fence
	 * its done file names, or nothing where neither that nor this
	 * machine's word for the session names one (arrival-fence.ts). Left
	 * out, as a test does, every tree's git runs as the arrival does.
	 */
	readonly fenceFor?: (
		session: string,
		named: FenceKind | undefined,
	) => ArrivalFence | undefined;
	/** Aborted by a stop told to the arrival. */
	readonly signal?: AbortSignal;
}

/** The fence an arriving session's trees are made inside, and whether it is a strict one. */
export interface ArrivalFence {
	readonly at: FenceAt;
	readonly strict: boolean;
}

/**
 * Where `arriving`'s trees are made, for a done file naming the fence
 * `named`. The fence is laid for the session asked to arrive, never
 * the one the done file names: a fenced command can write that file.
 * `holding` and `written` are how the arrival writes its trees down,
 * which a tree made inside the fence is before git writes it.
 */
export function treesHere(
	arriving: TreesArriving,
	named: FenceKind | undefined,
	holding: Holding | undefined,
	written: <T>(work: () => Promise<T>) => Promise<T>,
): Pick<Here, "room" | "inFence" | "strict" | "stopped" | "grants"> {
	const fence = arriving.fenceFor?.(arriving.session, named);
	return {
		room: arriving.room,
		inFence: fence?.at,
		strict: fence?.strict,
		stopped: arriving.signal,
		grants: grantsOf(holding, written),
	};
}

/** The whole seconds left of `seconds` from now, as `clock` reads it. */
export function secondsLeft(
	clock: { now(): number },
	seconds: number,
): () => number {
	const ends = clock.now() + seconds * 1000;
	return () => Math.ceil((ends - clock.now()) / 1000);
}

/** What a clone left at its tree's own place asks of whoever reads it. */
const AT_PLACE =
	"take it out before arriving again, since the next arrival finds it there";

/** Why a call to origin isn't made: its tree's time ran out. */
const OUT_OF_TIME = `the ${CATCHING_UP} seconds its tree had to reach origin all told ran out`;

/**
 * Whether `tree` arrives as a repository of its own in a worker
 * machine's shared trees ([`room-tree.ts`](room-tree.ts)), so making
 * it writes into no checkout another tree arriving with it may share.
 */
export function ownInRoom(
	tree: Pick<HandedTree, "path">,
	here: Pick<Here, "home" | "trees" | "room">,
	from?: string,
): boolean {
	if (here.room === undefined) return false;
	const path = underHome(tree.path, here.home);
	const { home, trees, room } = here;
	const placed = placedFor(path, home, trees, room.trees, from);
	return !("refused" in placed) && placed.lies === "room";
}

/** One tree put in place here, or refused with why. */
export async function arriveTree(
	exec: Exec,
	tree: HandedTree,
	from: string,
	here: Here,
): Promise<Came> {
	const path = underHome(tree.path, here.home);
	const line = { kind: "tree" as const, path, branch: tree.branch };
	const flag = flagIn(tree);
	if (flag !== undefined) {
		return {
			...line,
			did: "refused",
			why: `Its done file names ${flag}, which git could read as an option, so it isn't given to git.`,
		};
	}
	const helper = helperIn(tree);
	if (helper !== undefined) {
		return {
			...line,
			did: "refused",
			why: `Its done file names an origin git would hand to a program named for ${helper}, so it isn't given to git.`,
		};
	}
	const judge = () =>
		placedFor(path, here.home, here.trees, here.room?.trees, from);
	const placed = judge();
	if ("refused" in placed) {
		return { ...line, did: "refused", why: placed.refused };
	}
	if (here.room !== undefined && placed.lies === "room") {
		// The tree is made where its place leads now, and put there only
		// while its place still leads there and is still taken.
		const astray = () => {
			const again = judge();
			if ("refused" in again) return again.refused;
			return again.at === placed.at
				? undefined
				: "Its place came to lead elsewhere while it was made, so it isn't put there.";
		};
		const { notOwn } = here;
		const made = await roomTree(
			exec,
			tree,
			from,
			placed.at,
			here.room,
			here.left,
			astray,
			notOwn === undefined
				? undefined
				: (seen, builtOn) => notOwn(path, placed.at, seen, builtOn),
			here.inTurn,
		);
		// One found standing there is only read, so all it says of the tree's
		// other branches is what its done file says stayed.
		const stayed = made.did === "fetched" ? branchesStayed(tree) : {};
		return { ...line, ...stayed, ...made };
	}
	const readied = await readyTree(
		exec,
		tree,
		from,
		path,
		here,
		placed.lies === "checkouts",
	);
	if (readied.kind === "refused") {
		return { ...line, did: "refused", why: readied.why };
	}
	// Inside its session's fence where one is laid, its other branches too.
	const git = readied.git;
	const along = () => branchesArrive(git, tree, from);
	if (readied.kind === "already") {
		return { ...line, ...(await along()), did: "fetched" };
	}
	const made = readied.kind === "cloned" || readied.kind === "cut";
	// Only a tree made here takes the sparse checkout it left in; one
	// already here keeps its own.
	const unsparse =
		made && tree.sparse !== undefined
			? await standSparse(git.run, tree.sparse)
			: undefined;
	const why =
		unsparse ??
		(await settleTree(git, tree, from, here.left)) ??
		(made && tree.sparse?.cone === true
			? await openWhereStood(git.run, git.said, path)
			: undefined);
	if (why === undefined) {
		const came = { ...line, ...(await along()) };
		if (readied.kind === "cut") return { ...came, did: "cloned" };
		return readied.kind === "cloned" && readied.unsure !== undefined
			? { ...came, did: readied.kind, unsure: readied.unsure }
			: { ...came, did: readied.kind };
	}
	// A tree made here holds nothing of anyone's, so arriving again starts
	// afresh; one cut leaves the checkout's branch where it stood.
	if (readied.kind === "cut") {
		// Cut on no branch, it is on its own only once settling checked it
		// out there, so a branch another brought to the head stays.
		const on = await git.run("symbolic-ref", "-q", "HEAD");
		const settled =
			on.code === 0 && on.stdout.trim() === `refs/heads/${tree.branch}`
				? tree.head
				: undefined;
		const cutLeft = await uncut(exec, readied, path, tree.branch, settled);
		const left = [unreadHead(on, tree, readied.before), cutLeft].filter(
			(one) => one !== undefined,
		);
		if (left.length > 0) {
			return { ...line, did: "refused", why: andLeft(why, ...left) };
		}
	}
	// A clone left at the tree's own place is what the next arrival finds
	// there, whether it refuses it or takes it up: say to take it out first.
	const atPlace =
		readied.kind === "cloned" ? letGoOf(path, AT_PLACE) : undefined;
	// What was written down of it for a fence goes with it.
	const fenced = readied.kind === "cloned" && here.inFence !== undefined;
	if (fenced && atPlace === undefined) await here.grants?.drop(path);
	return { ...line, did: "refused", why: andLeft(why, atPlace) };
}

/**
 * Why the branch a cut tree settled may be left at the carried head,
 * where git couldn't say which branch the tree was on, with where it
 * stood `before` the cut, or that it wasn't there, so it can be put
 * back by hand; nothing where git said, or the tree stood on no branch,
 * which `-q` answers with 1 alone. spawnExec answers for a git a
 * signal stopped with 137, saying so (#2119), never 1 alone, so one
 * reads as unsaid, not as on no branch.
 */
function unreadHead(
	on: ExecResult,
	tree: HandedTree,
	before: string | undefined,
): string | undefined {
	if (on.code === 0 || (on.code === 1 && on.stderr.trim() === "")) {
		return undefined;
	}
	const said = on.stderr.trim() || `git exited ${on.code}`;
	const stood =
		before === undefined
			? "though there was no such branch before"
			: `where it stood at ${before} before`;
	return `its branch ${tree.branch} may be left at ${tree.head}, ${stood}, since git couldn't say which branch the tree was on: ${said}`;
}

/**
 * Whether the tree that stands at `path` is a checkout the fence
 * guards or a worktree of one, read from the disk alone: its settings
 * and its origin are then the person's, which no fenced command
 * writes, so the arrival's own git runs there as it does where it
 * cuts one.
 */
function standsGuarded(path: string, home: string): boolean {
	const top = real(path);
	const own = real(home);
	if (guardsGitFolder(join(top, ".git"), own)) return true;
	const common = treeGit(top, own)?.common;
	return common !== undefined && guardsGitFolder(real(common), own);
}

/**
 * The tree cloned where nothing is, or fetched where it already stands
 * with the same origin and nothing of its own changed; or why not.
 * `exec` is the arrival's own; where `here` names the session's fence,
 * a tree made from its origin, and one that stands unguarded, is
 * given a git inside it.
 */
async function readyTree(
	exec: Exec,
	tree: HandedTree,
	from: string,
	path: string,
	here: Here,
	amongCheckouts: boolean,
): Promise<Readied> {
	const no = (why: string): Readied => ({ kind: "refused", why });
	const { inFence } = here;
	// Each command has the whole of what its tree may still take: the
	// tree's own count stops it sooner.
	const inside =
		inFence === undefined
			? undefined
			: (folder: string) =>
					fencedExec(inFence, folder, CATCHING_UP, here.stopped);
	if (!existsSync(path)) {
		// The tree isn't there yet: within judges it where it would be made.
		if (within(path, here.trees)) {
			const checkout = await guardedCheckoutOf(
				exec,
				path,
				tree.origin,
				here.home,
			);
			const holder =
				checkout === undefined
					? undefined
					: await holderOf(exec, checkout, tree.branch);
			if (holder !== undefined && tree.own !== true) {
				return no(
					`Its branch ${tree.branch} is checked out at ${holder}, which shares its branches, so it isn't moved from under it.`,
				);
			}
			// A checkout of the session's own whose branch is held there
			// is cloned below, apart, with branches of its own.
			if (checkout !== undefined && holder === undefined) {
				const cut = await cutFrom(exec, checkout, path, tree.branch);
				return "why" in cut
					? no(cut.why)
					: { kind: "cut", git: gitIn(exec, path), ...cut };
			}
		}
		if (inside !== undefined && amongCheckouts) {
			return no(
				"Its place lies among the checkouts a fence guards, whose git an arrival runs as its own, so no checkout is made there from an address this session's done file names. Where that checkout is yours to have here, clone it there yourself and arrive again.",
			);
		}
		// Said before a clone that may be all of World is made and thrown away.
		if (inside !== undefined && here.strict === true) {
			return no(
				"Its session runs in a strict fence, which runs no command in a folder that holds its own git folder, as a clone does, so a tree cloned for it could be given no git: it isn't cloned. A strict session's tree arrives where it is cut from a checkout the fence guards, or from a room's store.",
			);
		}
		const twin = await twinOf(exec, path, tree.origin);
		if (twin === undefined && here.left() <= 0) {
			return no(`It wasn't cloned, since ${OUT_OF_TIME}.`);
		}
		// Into a name of its own beside the tree's, renamed into place once
		// whole and, from a twin, held to origin, so a failed or killed clone
		// is only ever what it made itself, beside the tree, never a
		// half-made tree at its place. The name is taken first, so what is
		// taken out after is a folder this arrival made, never one that
		// stood at that name already.
		const cloning = cloningAt(path, Date.now());
		const unclaimed = claimed(cloning);
		if (unclaimed !== undefined) return no(unclaimed);
		// A fence grants the session what the records name it on, so a
		// clone made inside one is written down first, at each name.
		const grants = inside === undefined ? undefined : here.grants;
		// The clone taken out, and its record with it once it is gone.
		const without = async (why: string): Promise<Readied> => {
			const left = letGoOf(cloning);
			if (left === undefined) await grants?.drop(cloning);
			return no(andLeft(why, left));
		};
		if (grants) await strayClonesGone(grants, Date.now() - LEFT_AFTER_MS);
		const ungranted = await grants?.hold(cloning);
		if (ungranted !== undefined) {
			return without(
				`It wasn't cloned, since the folder made for it couldn't be written down for its session first, which is what a fence grants it by: ${ungranted}`,
			);
		}
		// The folder is there now, so a fence can be laid standing in it.
		const clones = inside?.(cloning) ?? exec;
		const bare = inside === undefined ? [] : UNTEMPLATED;
		const cloned =
			twin === undefined
				? await cloneOrigin(clones, tree, cloning, here.left(), bare)
				: await cloneTwin(clones, twin, tree, cloning, bare);
		if (cloned.kind === "refused") return without(cloned.why);
		if (existsSync(path)) {
			return without("Something arrived there while it was cloned.");
		}
		// Judged again, since a link above it may have moved while it cloned.
		const astray = placeRefused(path, here.home, here.trees);
		if (astray !== undefined) return without(astray);
		try {
			renameSync(cloning, path);
		} catch (error) {
			return without(`Its clone couldn't be put in place: ${messageOf(error)}`);
		}
		const unheld = await grants?.hold(path);
		await grants?.drop(cloning);
		if (unheld !== undefined)
			return no(andLeft(unheld, letGoOf(path, AT_PLACE)));
		// Laid anew at the tree's place, which is there only now.
		const git = gitIn(inside?.(path) ?? exec, path);
		// git's own words may name the clone's folder, now at the tree's place.
		const unsure = cloned.unsure?.replaceAll(cloning, () => path);
		return unsure === undefined
			? { kind: "cloned", git }
			: { kind: "cloned", git, unsure };
	}
	const git = gitIn(
		inside === undefined || standsGuarded(path, here.home)
			? exec
			: inside(path),
		path,
	);
	const asked = await git.run("rev-parse", "--show-toplevel");
	// A fence that ran nothing says nothing of what stands there.
	const unrun = unrunInFence(asked);
	if (unrun !== undefined) return no(`It couldn't be read: ${unrun}`);
	// A fenced git's answer is its session's word, and may name nothing.
	const top = asked.code === 0 ? real(asked.stdout.trim()) : undefined;
	if (top === undefined || top !== real(path)) {
		return no("Something is already there that isn't a git tree of its own.");
	}
	const origin = await git.said("config", "--get", "remote.origin.url");
	if (origin !== tree.origin) {
		return no(
			`The tree already there has another origin, ${origin ?? "none"}.`,
		);
	}
	if (await standsAsCarried(git, tree, from)) return { kind: "already", git };
	if (
		(await git.said("status", "--porcelain", "--untracked-files=all")) !== ""
	) {
		return no(
			"The tree already there has changes of its own, which arriving would write over.",
		);
	}
	if (here.left() <= 0)
		return no(`It didn't fetch its origin, since ${OUT_OF_TIME}.`);
	const fetched = await git
		.within(here.left())
		.run(...BOUNDED, "fetch", "-q", "origin");
	return fetched.code === 0
		? { kind: "fetched", git }
		: no(`git couldn't fetch its origin: ${saidOf(fetched)}`);
}

/**
 * What a clone made inside a fence is told beside: to copy no
 * template. Its hooks would be those of the folder git's settings
 * name in there, which the session writes.
 */
const UNTEMPLATED: readonly string[] = ["--template="];

/**
 * The tree's origin cloned at `cloning`, within the `left` seconds it
 * has, told `beside` what else a clone is told.
 */
async function cloneOrigin(
	exec: Exec,
	tree: HandedTree,
	cloning: string,
	left: number,
	beside: readonly string[],
): Promise<Cloned> {
	const cloned = await timed(left, () =>
		exec("git", [
			...BOUNDED,
			"clone",
			"-q",
			"--no-checkout",
			...beside,
			"--",
			tree.origin,
			cloning,
		]),
	);
	return cloned.code === 0
		? { kind: "cloned" }
		: {
				kind: "refused",
				why: `git couldn't clone ${tree.origin}: ${saidOf(cloned)}`,
			};
}

/**
 * The tree cloned from its twin here at `cloning`, never writing to it, then pointed
 * at its own origin, so the commits it needs come from there one branch
 * at a time.
 *
 * Not a clone of the origin with the twin as a reference: that still
 * asks the origin for every branch, and Delta refused one for World on
 * 23 November, as asking for 519,886 objects at once past its bound of
 * 200,000. A clone from the twin asks the network for nothing.
 *
 * A plain local clone, which hardlinks the twin's objects on one volume,
 * not `--shared`: a shared clone keeps needing the twin's objects, and
 * a gc in the twin after it deletes a branch leaves it broken. And its
 * branches are the twin's view of origin, not the twin's own branches,
 * which a clone would name as origin's: carrying it on would then leave
 * out commits only the twin holds, as though a remote had them.
 */
async function cloneTwin(
	exec: Exec,
	twin: string,
	tree: HandedTree,
	cloning: string,
	beside: readonly string[],
): Promise<Cloned> {
	const cloned = await exec("git", [
		"clone",
		"-q",
		"--no-checkout",
		...beside,
		"--",
		twin,
		cloning,
	]);
	if (cloned.code !== 0) {
		return {
			kind: "refused",
			why: `git couldn't clone ${twin}: ${cloned.stderr.trim()}`,
		};
	}
	const held = await asOrigin(gitIn(exec, cloning), twin, tree.origin);
	if (held.why === undefined) {
		return held.unsure === undefined
			? { kind: "cloned" }
			: { kind: "cloned", unsure: held.unsure };
	}
	return { kind: "refused", why: held.why };
}

/**
 * A tree cloned from `twin` made to hold only what `origin` holds: its
 * origin branches the twin's view of origin, held to origin's own list,
 * no branch of its own, and `origin` its remote. A twin with no view of
 * origin, such as a bare clone, lends its own branches as the view, since
 * origin's list then keeps only those that match. Answers why not, or
 * why it claims less of origin than origin holds, or nothing.
 */
async function asOrigin(
	git: TreeGit,
	twin: string,
	origin: string,
): Promise<Held> {
	// The one branch a clone makes, the twin's own, goes; checking out
	// the carried branch later makes it again from the carried head.
	const own = await git.said("symbolic-ref", "-q", "HEAD");
	if (
		own !== undefined &&
		(await git.said("rev-parse", "-q", "--verify", own))
	) {
		const dropped = await git.run("update-ref", "-d", own);
		if (dropped.code !== 0) {
			return {
				why: `git couldn't drop the twin's branch: ${dropped.stderr.trim()}`,
			};
		}
	}
	// The clone's pointer to the twin's own branch, which goes with it.
	await git.run("symbolic-ref", "-q", "-d", "refs/remotes/origin/HEAD");
	const why = await takeView(git, twin);
	if (why !== undefined) return { why };
	const pointed = await git.run("remote", "set-url", "origin", origin);
	if (pointed.code !== 0) {
		return {
			why: `git couldn't point it at ${origin}: ${pointed.stderr.trim()}`,
		};
	}
	return holdToOrigin(git);
}

/**
 * Gives the tree its commits, its branch at its head and its changes;
 * answers why not, or nothing once it stands as carried.
 */
async function settleTree(
	git: TreeGit,
	tree: HandedTree,
	from: string,
	left: () => number,
): Promise<string | undefined> {
	return (
		(await takeCommits(git, tree, from, left)) ??
		(await standOnBranch(git, tree, from))
	);
}

/**
 * Brings the commits the tree needs: what the bundle left out, from the
 * remote branch each was on, or failing that from that remote by the
 * commit itself, within the `left` seconds its tree has, then the
 * bundle's own. Answers why not, as the first asking that failed
 * went, or nothing once its head is here.
 */
async function takeCommits(
	git: TreeGit,
	tree: HandedTree,
	from: string,
	left: () => number,
): Promise<string | undefined> {
	const has = (commit: string) =>
		git.ok("cat-file", "-e", `${commit}^{commit}`);
	for (const need of tree.needs) {
		if (await has(need.commit)) continue;
		const needs = `It needs ${need.commit}${need.on ? ` from ${need.on}` : ""}`;
		const [remote, ...branch] = (need.on ?? "").split("/");
		if (
			!remote ||
			branch.length === 0 ||
			!(await git.ok("remote", "get-url", "--", remote))
		) {
			return `${needs}, which no remote here gave.`;
		}
		if (left() <= 0) {
			return `${needs}, but ${OUT_OF_TIME} before it was asked for.`;
		}
		// Past `--`, so neither reads as a flag, though arrival already
		// refuses a tree naming one that would.
		const asked = (what: string) =>
			git.within(left()).run(...BOUNDED, "fetch", "-q", "--", remote, what);
		const fetched = await asked(branch.join("/"));
		if (await has(need.commit)) continue;
		// The branch is named by the view the tree left with, and the
		// remote's may stand elsewhere or be gone since: one that still
		// holds the commit gives it when asked for the commit itself. A
		// remote that was stopped unanswered isn't asked again.
		const again =
			!wasStopped(fetched) && left() > 0 ? await asked(need.commit) : undefined;
		if (await has(need.commit)) continue;
		// Why its branch failed, else why the commit itself did.
		const failed = [fetched, again].find((one) => one && one.code !== 0);
		return failed === undefined
			? `${needs}, which no remote here gave.`
			: `${needs}, but git couldn't fetch it: ${saidOf(failed)}`;
	}
	// A need is known here only by its commit, which says nothing of
	// what it stands on: what the tree's own names reach is what's whole.
	return takeBundle(git, tree, from, ["--all"]);
}
