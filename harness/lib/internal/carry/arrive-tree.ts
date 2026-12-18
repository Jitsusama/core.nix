/**
 * One carried tree put in place on the machine it arrives on, as
 * [`arrive.ts`](arrive.ts) asks for each tree its done file names.
 *
 * A tree is cloned from its origin where it isn't, or from a repository
 * beside it with the same origin ([`twin.ts`](twin.ts)), whose objects
 * it links or takes as one pack ([`twin-objects.ts`](twin-objects.ts)),
 * or cut as a worktree of a checkout the fence guards; or fetched where
 * it already is. It is then given what the bundle left out from the
 * remotes it names, the bundle's commits, checked out on its branch at
 * its head, and given its changes. A folder already there with another
 * origin or work of its own is refused, never written over; and so is a
 * branch here holding commits the carried one lacks, save the arriving
 * session's own, standing where it left it, which gives way
 * ([`left-here.ts`](left-here.ts)). A tree that already
 * stands as carried is left as it is, so arriving again does no harm.
 * A branch held by the tree its session left where its hypha cut it
 * is freed first, where that tree holds only what went
 * ([`left-placed.ts`](left-placed.ts)).
 * Trees cut from one checkout are each cut alone and then given their
 * commits and files beside one another ([`cut-beside.ts`](cut-beside.ts)).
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
import type { Exec, ExecResult } from "../../core/exec/index.ts";
import type { FenceKind } from "../../mesh/presence.ts";
import { within } from "../sandbox/tree-git.ts";
import { type Grants, grantsOf, type Holding } from "./arrival-holds.ts";
import { placedFor, placeRefused } from "./arrival-place.ts";
import {
	type BranchesCame,
	branchesArrive,
	branchesStayed,
} from "./arrive-branches.ts";
import {
	AT_ONCE,
	CATCHING_UP,
	OUT_OF_TIME,
	type Turn,
	takeCommits,
	turnAt,
} from "./catching-up.ts";
import { andLeft, claimed, letGoOf, strayClonesGone } from "./clone-aside.ts";
import { type Cut, cutFrom, uncut } from "./cut.ts";
import { cutOf } from "./cut-beside.ts";
import { type FenceAt, fencedExec } from "./fenced-git.ts";
import { flagIn, type HandedTree, helperIn, underHome } from "./handover.ts";
import { type GivesWay, givesWay, type LeftArriving } from "./left-here.ts";
import { type LetsLeftGo, letsLeftGo, type SeatedHere } from "./left-placed.ts";
import { messageOf } from "./message.ts";
import { BOUNDED, gitIn, saidOf, timed, type ViewGit } from "./origin-view.ts";
import { LEFT_AFTER_MS, type Room, roomTree } from "./room-tree.ts";
import { manyHands, standOnBranch, standsAsCarried } from "./settle-tree.ts";
import type { AloneOrBeside, InTurn } from "./several-at-once.ts";
import { openWhereStood, standSparse } from "./sparse.ts";
import {
	changedThere,
	gitThere,
	noCloneFor,
	notTreeOf,
} from "./stands-there.ts";
import { strayAhead, takenUpAhead } from "./trees-ahead-mark.ts";
import { cloningAt, twinOf } from "./twin.ts";
import { twinCloned } from "./twin-objects.ts";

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
	/**
	 * For a tree whose branch stood here where its session's own
	 * leaving of this machine left it, holding commits the carried one
	 * lacks: the ref the commit it stood at is kept under, the branch
	 * having been moved to what was carried (left-here.ts).
	 */
	readonly gaveWay?: string;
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
	/**
	 * How trees made together take turns at the store, or at the
	 * checkout they are cut from; at once, left out.
	 */
	readonly inTurn?: InTurn;
	/**
	 * How a tree outside a room's shared trees is made beside the
	 * arrival's others (cut-beside.ts): readied alone, and, where it was
	 * cut, given its commits and files beside those cut with it. Left
	 * out, each step goes as it is asked.
	 */
	readonly gate?: AloneOrBeside;
	/**
	 * How many trees cut beside one another share git's hands, this
	 * one among them, so git writes each one's files with fewer
	 * (settle-tree.ts); one, left out.
	 */
	readonly sharing?: number;
	/**
	 * Whether the tree stood cut ahead of its carry as the arrival
	 * began, of a shape made beside the others (trees-ahead-mark.ts):
	 * nothing is cut for it, so it is taken up beside them too.
	 */
	readonly ahead?: boolean;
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
	/**
	 * Asks a branch here that holds commits the carried one lacks to
	 * give way (left-here.ts); left out, every such branch stays.
	 */
	readonly gives?: GivesWay;
	/** Lets the tree its session left go where it has a branch out (left-placed.ts); left out, it stays. */
	readonly lets?: LetsLeftGo;
}

/** What an arrival is handed of this machine for the trees it makes. */
export interface TreesArriving extends LeftArriving, SeatedHere {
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
): Pick<
	Here,
	"room" | "inFence" | "strict" | "stopped" | "grants" | "gives" | "lets"
> {
	const fence = arriving.fenceFor?.(arriving.session, named);
	return {
		gives: givesWay(arriving, holding),
		lets: letsLeftGo(arriving, holding),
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

/** Why a tree isn't cloned: its time to reach origin ran out. */
const NOT_CLONED = `It wasn't cloned, since ${OUT_OF_TIME}.`;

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
	const gate = here.gate ?? UNGATED;
	const stands = (readied: Exclude<Readied, { kind: "refused" }>) =>
		stoodAsCarried(exec, tree, from, path, here, readied);
	// One that stands cut ahead is cut by nobody here, and a cut is all
	// the gate holds apart from a tree given its commits: taken up in
	// its turn, twenty such trees each waited out the gits of every one
	// before it, most of a second in all. One not taken up after all
	// is readied alone below, as any tree is.
	const taken = !here.ahead
		? undefined
		: await gate.beside(async (): Promise<Came | undefined> => {
				const ahead = await takenUpAhead(exec, tree, path, here);
				if (ahead === undefined) return undefined;
				if ("why" in ahead) return { ...line, did: "refused", why: ahead.why };
				const git = gitIn(exec, path);
				const stray = await strayAhead(git);
				return stray === undefined
					? stands({ kind: "cut", git, ...ahead })
					: { ...line, did: "refused", why: stray };
			});
	if (taken !== undefined) return taken;
	// Readied alone: the tree after it may be cloned from this one, or
	// read which branch it holds. Only one cut as a worktree gives the
	// others their turn before it is given its commits and files, which
	// it then takes beside them; any other keeps them waiting until it
	// stands.
	const readied = await gate.alone(async () => {
		const ready = await readyTree(
			exec,
			tree,
			from,
			path,
			here,
			placed.lies === "checkouts",
		);
		return ready.kind === "cut" || ready.kind === "refused"
			? ready
			: { came: await stands(ready) };
	});
	if ("came" in readied) return readied.came;
	if (readied.kind === "refused") {
		return { ...line, did: "refused", why: readied.why };
	}
	return gate.beside(async () => {
		// One that stood cut ahead is read first: it must hold git's files alone.
		const stray =
			readied.ahead === true ? await strayAhead(readied.git) : undefined;
		return stray === undefined
			? stands(readied)
			: { ...line, did: "refused", why: stray };
	});
}

/** A gate that holds nothing back: each piece of work goes as it is asked. */
const UNGATED: AloneOrBeside = {
	alone: (work) => work(),
	beside: (work) => work(),
};

/**
 * The tree at `path`, `readied` there, given its commits, its branch
 * at its head and its changes: its line once it stands as carried, or
 * refused with why, what was made for it here taken out again.
 */
async function stoodAsCarried(
	exec: Exec,
	tree: HandedTree,
	from: string,
	path: string,
	here: Here,
	readied: Exclude<Readied, { kind: "refused" }>,
): Promise<Came> {
	const line = { kind: "tree" as const, path, branch: tree.branch };
	// Inside its session's fence where one is laid, its other branches too.
	const git = readied.git;
	const along = () => branchesArrive(git, tree, from);
	// The ref a branch here that gave way is kept under, once it has.
	let gaveWay: string | undefined;
	const { gives } = here;
	const way =
		gives === undefined || readied.kind !== "fetched"
			? undefined
			: async (local: string) => {
					const gave = await gives(git, tree, path, local);
					if ("stays" in gave) return gave.stays;
					gaveWay = gave.ref;
					return undefined;
				};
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
	// One cut shares its checkout with the trees cut beside it.
	const shared =
		readied.kind === "cut"
			? {
					fetching: turnAt(here.inTurn, `${readied.checkout} fetched into`),
					sharing: here.sharing ?? 1,
				}
			: ALONE;
	const why =
		unsparse ??
		(await settleTree(git, tree, from, here.left, shared, way)) ??
		(made && tree.sparse?.cone === true
			? await openWhereStood(git.run, git.said, path)
			: undefined);
	// Named only where the branch moved, on a tree refused after it too:
	// a checkout that failed once the ref was made left it where it stood.
	const on = `refs/heads/${tree.branch}`;
	const moved =
		gaveWay !== undefined &&
		(why === undefined ||
			(await git.said("rev-parse", "--verify", "-q", on)) === tree.head);
	const gave = moved ? { gaveWay } : {};
	if (why === undefined) {
		const came = { ...line, ...(await along()), ...gave };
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
	return { ...line, ...gave, did: "refused", why: andLeft(why, atPlace) };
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

/** Why a fenced session is made no clone where nothing stands, as its arrival says each. */
const NO_CLONE = {
	among:
		"Its place lies among the checkouts a fence guards, whose git an arrival runs as its own, so no checkout is made there from an address this session's done file names. Where that checkout is yours to have here, clone it there yourself and arrive again.",
	// Said before a clone that may be all of a heavy checkout is made and thrown away.
	strict:
		"Its session runs in a strict fence, which runs no command in a folder that holds its own git folder, as a clone does, so a tree cloned for it could be given no git: it isn't cloned. A strict session's tree arrives where it is cut from a checkout the fence guards, or from a room's store.",
};

/**
 * The tree cloned where nothing is, or fetched where it already stands
 * with the same origin and nothing of its own changed; or why not.
 * `exec` is the arrival's own; where `here` names the session's fence,
 * a tree made from its origin, and one that stands unguarded, is
 * given a git inside it. What it reads before it writes anything is
 * judged in [`stands-there.ts`](stands-there.ts), which a machine
 * asked what it would refuse reads by too ([`lands.ts`](lands.ts)).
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
	// One cut ahead of its carry is taken up as one cut here a moment ago.
	const ahead = await takenUpAhead(exec, tree, path, here);
	if (ahead !== undefined) {
		return "why" in ahead
			? no(ahead.why)
			: { kind: "cut", git: gitIn(exec, path), ...ahead };
	}
	if (!existsSync(path)) {
		// The tree isn't there yet: within judges it where it would be made.
		if (within(path, here.trees)) {
			const of = await cutOf(exec, tree, path, here.home);
			if (of?.holder !== undefined && tree.own !== true) {
				const held = `Its branch ${tree.branch} is checked out at ${of.holder}, which shares its branches, so it isn't moved from under it.`;
				const left = await here.lets?.(exec, tree, path, of.holder);
				if (left === undefined) return no(held);
				if ("stays" in left) return no(`${held} ${left.stays}`);
				// The tree left is gone, so the place is cut as any is.
				return readyTree(exec, tree, from, path, here, amongCheckouts);
			}
			// A checkout of the session's own whose branch is held there
			// is cloned below, apart, with branches of its own.
			if (of !== undefined && of.holder === undefined) {
				const cut = await cutFrom(exec, of.checkout, path, tree.branch);
				return "why" in cut
					? no(cut.why)
					: { kind: "cut", git: gitIn(exec, path), ...cut };
			}
		}
		const none = noCloneFor(inside !== undefined, here.strict, amongCheckouts);
		if (none !== undefined) return no(NO_CLONE[none]);
		const twin = await twinOf(exec, path, tree.origin);
		if (twin === undefined && here.left() <= 0) {
			return no(NOT_CLONED);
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
				: await twinCloned(clones, twin, tree.origin, cloning, here.left, bare);
		if (cloned === "spent") return without(NOT_CLONED);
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
	const git = gitThere(exec, path, here.home, inside);
	const another = await notTreeOf(git, path, tree.origin);
	if (another !== undefined) return no(another.why);
	if (await standsAsCarried(git, tree, from)) return { kind: "already", git };
	if (await changedThere(git)) {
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

/** How a tree settles beside the trees that share its repository. */
interface Shared {
	/** The turn a fetch into that repository takes. */
	readonly fetching: Turn;
	/** How many trees are given their files at once, this one among them. */
	readonly sharing: number;
}

/** How a tree settles that shares its repository with none made beside it. */
const ALONE: Shared = { fetching: AT_ONCE, sharing: 1 };

/**
 * Gives the tree its commits, its branch at its head and its changes;
 * answers why not, or nothing once it stands as carried.
 */
async function settleTree(
	git: TreeGit,
	tree: HandedTree,
	from: string,
	left: () => number,
	shared: Shared,
	givesWay?: (local: string) => Promise<string | undefined>,
): Promise<string | undefined> {
	return (
		(await takeCommits(git, tree, from, left, shared.fetching)) ??
		(await standOnBranch(
			git,
			tree,
			from,
			await manyHands(git, undefined, shared.sharing),
			givesWay,
		))
	);
}
