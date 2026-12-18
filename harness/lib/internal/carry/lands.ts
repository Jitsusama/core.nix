/**
 * What this machine would refuse of a session's trees, asked before
 * the session quits where it runs.
 *
 * A carry has a session quit, then puts its trees in place on the
 * machine it goes to ([`arrive-tree.ts`](arrive-tree.ts)). A tree
 * refused there is refused once nothing runs the session: two were
 * so on 18 December, and ran nowhere for five and thirteen minutes.
 * Each was refused by what stood on the machine before the carry
 * began, which a look could have said.
 *
 * This is that look. It is handed what a done file would say of each
 * tree (its place, its origin, its branch and the commit it stands
 * at, whether it holds uncommitted changes and whether it is a
 * checkout of the session's own) and answers a sentence for each the
 * arrival would refuse by what stands here now. It judges by what
 * the arrival itself judges by ([`stands-there.ts`](stands-there.ts),
 * [`settle-tree.ts`](settle-tree.ts), [`room-tree.ts`](room-tree.ts),
 * [`earlier-tree.ts`](earlier-tree.ts)), so the two can't come to
 * differ by a rule written twice. A branch here that holds commits
 * the one to carry lacks is asked whether it would give way, as the
 * arrival asks it ([`left-here.ts`](left-here.ts)), short of keeping
 * its commit under a ref. It reads git and the work tool's
 * records, writes nothing, git's own index included, and asks no
 * origin anything. A branch held by the tree the session left where
 * its hypha cut it is asked whether that tree would be let go, as
 * the arrival asks it ([`left-placed.ts`](left-placed.ts)), short
 * of letting it go: that one tree is judged as a settle judges it,
 * by the room's own git and not the guard's, which writes the
 * tree's changes as objects into its checkout's store and an index
 * of its own in a temporary folder. It is held to the ask's time as
 * every git here is: none of its gits starts past that time, and a
 * judgement that ends past it is no yes.
 *
 * Another machine names the trees it reads and says whether their
 * session runs in a fence, and it runs as this machine's own account
 * in no fence, for a session a fenced command may write the trees
 * of. So every git it runs is held to the guard a fenced session's
 * git is held to (`../sandbox/tree-git.ts`), whatever fence was
 * named: a repository's own settings are put aside, no repository
 * inside a tree is entered, and a tree the guard runs no git in is
 * not read. Each is told to fetch nothing it lacks and to leave its
 * index as it is. A room's shared trees are read by the room's own
 * look ([`room-tree.ts`](room-tree.ts)), told besides to pass by
 * what a submodule's folder holds.
 *
 * On a machine that keeps more than one realm, whose trees and
 * checkouts are the machine's and kept once for all of them, it
 * reads a tree only where the work tool's records name the session
 * asked for on it, and of any other place reads nothing on the disk
 * and says nothing but that its names are none git takes: a session
 * of one realm learns nothing of another's trees, not whether one
 * stands. That the
 * session asked for is one of the realm that asks is its node's to
 * hold, which starts this as it starts an arrival, as the same
 * account with the same environment.
 *
 * It can't say what only the carry settles, so an arrival may still
 * refuse a tree this said nothing of: a commit this machine doesn't
 * hold, what its origin gives, a tree whose changes can only be told
 * from the carried ones with the carried ones in hand, a tree a
 * strict fence runs no git in, a submodule whose own folder holds
 * changes, a branch that moves between the ask and the arrival, a
 * branch that gives way by this machine's clock where the carry's
 * own time, which the machine left writes by its clock, isn't after
 * the session's last leaving of this one, and time or disk that
 * runs out. Where it can't tell, it says nothing
 * of the tree and counts it ({@link Lands}): a git the guard
 * refused or that was stopped, a tree past the ask's time, and one
 * no record names the session on where another realm is kept. So a
 * list with none in it and a count of none is a look that found
 * nothing, and one with a count is a look that didn't see it all.
 */

import { existsSync, statSync } from "node:fs";
import {
	EXIT_ABORTED,
	EXIT_SAID_TOO_MUCH,
	EXIT_TIMED_OUT,
	type Exec,
} from "../../core/exec/index.ts";
import { codesShown } from "../../mesh/one-line.ts";
import type { FenceKind } from "../../mesh/presence.ts";
import { isMachineName } from "../machine/machine.ts";
import { commandAt, NOT_ENTERED } from "../sandbox/nested-gits.ts";
import { GIT_REFUSED, guardedExec, within } from "../sandbox/tree-git.ts";
import {
	type ArrivalMemory,
	arrivalMemory,
	followed,
} from "./arrival-holds.ts";
import { placedFor } from "./arrival-place.ts";
import type { TreesArriving } from "./arrive-tree.ts";
import { holderOf } from "./cut.ts";
import { notOwnEarlier, type Working } from "./earlier-tree.ts";
import {
	flagIn,
	type HandedTree,
	helperIn,
	isHandedTree,
	underHome,
} from "./handover.ts";
import { branchStays } from "./left-here.ts";
import { leftWouldGo } from "./left-placed.ts";
import { gitIn, type ViewGit } from "./origin-view.ts";
import { type Room, standingAt } from "./room-tree.ts";
import { aheadHere, stoodAgainst } from "./settle-tree.ts";
import { changedThere, noCloneFor, notTreeOf } from "./stands-there.ts";
import { guardedCheckoutOf } from "./twin.ts";

/** One tree asked of: what a done file would say of it, and no file beside it. */
export interface AskedTree {
	/** Where it is, within home: `~/src/...`. */
	readonly path: string;
	readonly origin: string;
	readonly branch: string;
	/** The commit its branch stands at. */
	readonly head: string;
	/** Set where it holds changes no commit has. */
	readonly uncommitted?: true;
	/** Set where it is a checkout of the session's own. */
	readonly own?: true;
}

/** What a machine is asked: the trees a session would be carried to it with. */
export interface LandsAsked {
	/** The machine the session would leave. */
	readonly from: string;
	/** The fence its commands run under; left out for none. */
	readonly fence?: FenceKind;
	readonly trees: readonly AskedTree[];
}

/** The most an ask may hold, in bytes, and no more is read than that. */
export const ASKED_MOST = 256 * 1024;

/** The most trees an ask may name, as the node that asks holds itself to. */
export const TREES_MOST = 64;

/** How an ask is put, said where one is put wrongly. */
const ASKED_HOW =
	'Hand it one JSON object on standard input: {"from": "<the machine the session would leave>", "fence": "fence" or "strict" (left out for none), "trees": [{"path", "origin", "branch", "head", "uncommitted": true (left out where clean), "own": true (left out where not)}]}.';

/**
 * What `text` asks, or why it asks nothing: it is too long, no JSON
 * object, names no machine, a fence that is none, or a tree a done
 * file couldn't name.
 */
export function landsAskedOf(text: string): LandsAsked | { why: string } {
	const no = (why: string) => ({ why: `${why} ${ASKED_HOW}` });
	if (Buffer.byteLength(text) > ASKED_MOST) {
		return no(`What it was handed is over ${ASKED_MOST} bytes.`);
	}
	let asked: unknown;
	try {
		asked = JSON.parse(text);
	} catch {
		return no("What it was handed is no JSON.");
	}
	if (typeof asked !== "object" || asked === null || Array.isArray(asked)) {
		return no("What it was handed is no JSON object.");
	}
	const { from, fence, trees } = asked as Record<string, unknown>;
	if (!isMachineName(from)) {
		return no("What it was handed names no machine the session would leave.");
	}
	if (fence !== undefined && fence !== "fence" && fence !== "strict") {
		return no("What it was handed names a fence that is neither.");
	}
	if (!Array.isArray(trees)) return no("What it was handed lists no trees.");
	if (trees.length > TREES_MOST) {
		return no(`What it was handed lists more than ${TREES_MOST} trees.`);
	}
	const named: AskedTree[] = [];
	for (const one of trees as Record<string, unknown>[]) {
		const { uncommitted, ...tree } = one ?? {};
		const asTree = { ...tree, needs: [] };
		const plain =
			isHandedTree(asTree) &&
			asTree.bundle === undefined &&
			asTree.patch === undefined &&
			(uncommitted === undefined || uncommitted === true);
		if (!plain) {
			return no(
				`What it was handed lists a tree, the ${named.length + 1}. of them, that no done file could name.`,
			);
		}
		const { path, origin, branch, head } = asTree;
		named.push({
			path,
			origin,
			branch,
			head,
			...(uncommitted === true ? { uncommitted } : {}),
			...(asTree.own === true ? { own: true } : {}),
		});
	}
	return { from, ...(fence === undefined ? {} : { fence }), trees: named };
}

/** The machine asked, as its arrival would be handed it. */
export interface Landing
	extends Pick<TreesArriving, "session" | "fenceFor" | "seated"> {
	readonly exec: Exec;
	readonly home: string;
	/** The work broker's trees here. */
	readonly trees: string;
	/** The work tool's records here. */
	readonly records: string;
	/** This machine's name, which each refusal opens with. */
	readonly machine: string;
	/**
	 * The folder a carry of the hypha from the machine asked of is
	 * handed over in here, which says the hypha a room's folder is
	 * marked for.
	 */
	readonly handover: string;
	/**
	 * The folder this machine writes its own carries of that hypha in,
	 * whose done file of the session's leaving says a branch here is
	 * the session's own to give way (left-here.ts). Left out, none is.
	 */
	readonly leftFrom?: string;
	/** On a room, the trees its sessions share and what an arrival makes them with. */
	readonly room?: Room;
	/** Whether a pi here runs the session by now. */
	readonly runsHere: () => boolean;
	/** Whether this machine keeps another realm's records beside this one's. */
	readonly manyRealms?: boolean;
	/** What works in a folder here; left out, the machine is asked. */
	readonly working?: Working;
	readonly now: () => Date;
	/** When the ask's time is up, after which no tree is read; left out, never. */
	readonly until?: number;
}

/** What a machine asked answers. */
export interface Lands {
	/** Each refusal its arrival would make, in the order asked. */
	readonly refusals: readonly string[];
	/** How many of the trees asked of it could tell nothing of. */
	readonly unjudged: number;
}

/** Why a tree would be refused, and how each is said: what stands in the way, then a way past it. */
const SAID = {
	names:
		"names what git would read as an option or a program: rename its branch, or point its origin at an address git reaches itself.",
	place:
		"is no place a machine puts a carried tree: move the work to a tree the work tool cut, then carry.",
	held: "has its branch checked out in a checkout that shares it: carry to another machine.",
	among:
		"lies among the checkouts a fence guards, where none is made for a fenced session: carry to a machine that has it.",
	strict:
		"would be a clone, which a strict fence runs no git in: carry to a room, or to a machine with a guarded checkout of its origin.",
	other:
		"holds something that is no git tree of its own: carry to another machine.",
	origin: "holds a tree of another origin: carry to another machine.",
	changes:
		"holds a tree with changes no commit has, which an arrival never writes over: carry to another machine.",
	ahead:
		"holds its branch with commits the one to carry lacks: take them in first, or carry to another machine.",
	notOwn:
		"holds a tree that isn't this session's own to put aside: carry to another machine.",
	apart:
		"holds something that isn't the tree to carry, which a room's arrival never writes into: carry to another machine.",
} as const;

/** Why a tree would be refused. */
type Cause = keyof typeof SAID;

/** A refusal is one line of under this many bytes, as the node that passes it on holds it to. */
const REFUSAL_UNDER = 240;

/** What a place cut short opens with. */
const CUT = "…";

/**
 * The refusal of the tree placed at `place` on `machine` for
 * `cause`: the machine, the tree's place, what stands in its way and
 * a way past it. A place too long for the line is cut from its
 * start, so the tree's own name and the way past stay whole.
 */
export function refusalOf(
	machine: string,
	place: string,
	cause: Cause,
): string {
	// The place is the asker's word: said on one line, whatever it holds.
	const letters = [...codesShown(place)];
	const most = REFUSAL_UNDER - 1;
	// A name too long for the line gives way to the cut's mark and the way.
	const rest = Buffer.byteLength(`: ${CUT} ${SAID[cause]}`);
	const name = machine.slice(0, Math.max(0, most - rest));
	const said = (at: string) => `${name}: ${at} ${SAID[cause]}`;
	let room = most - Buffer.byteLength(said(""));
	const whole = Buffer.byteLength(letters.join(""));
	if (whole <= room) return said(letters.join(""));
	// Kept from its end by whole characters, so no pass reads it twice.
	room -= Buffer.byteLength(CUT);
	let from = letters.length;
	while (from > 0) {
		const bytes = Buffer.byteLength(letters[from - 1] ?? "");
		if (bytes > room) break;
		room -= bytes;
		from -= 1;
	}
	return said(CUT + letters.slice(from).join(""));
}

/** How a git ends that was stopped before it answered. */
const STOPPED: ReadonlySet<number> = new Set([
	EXIT_ABORTED,
	EXIT_TIMED_OUT,
	EXIT_SAID_TOO_MUCH,
]);

/** How a git ends that told nothing of what it was asked: the guard ran none, or it was stopped. */
const TOLD_NOTHING: ReadonlySet<number> = new Set([GIT_REFUSED, ...STOPPED]);

/** What every git of an ask is told: to fetch nothing it lacks and leave its index be. */
const READS_ONLY = ["--no-lazy-fetch", "--no-optional-locks"] as const;

/** One ask's reading of this machine. */
interface Reading {
	/** Git held to the guard, for every tree but a room's shared ones. */
	readonly guarded: Exec;
	/**
	 * The same git for the search among a place's neighbours for the
	 * checkout a tree would be cut from: one the guard runs no git in
	 * is none a tree is cut from, so its refusal there is an answer.
	 */
	readonly searching: Exec;
	/** Git for the room's own look, which puts a tree's settings aside itself. */
	readonly roomed: Exec;
	/** What judges a tree the session left (left-placed.ts): held to the ask's time alone. */
	readonly judging: Exec;
	/** Whether the ask's time is up. */
	readonly late: () => boolean;
	/** Whether each git run since this was last asked gave an answer. */
	readonly answered: () => boolean;
	/** The work tool's records, opened once for the whole ask. */
	readonly memory: ArrivalMemory;
}

/**
 * `args` with a status told to pass by what a submodule's folder
 * holds: a `.gitmodules` in the tree outranks the setting that says
 * so, and the option outranks both.
 */
function notEntering(args: readonly string[]): string[] {
	const at = commandAt(args);
	const told =
		args[at] === "status"
			? [
					...args.slice(0, at + 1),
					"--ignore-submodules=dirty",
					...args.slice(at + 1),
				]
			: args;
	return [...NOT_ENTERED, ...told];
}

/** The reading `landing` is asked by. */
function readingOf(landing: Landing): Reading {
	let unanswered = false;
	const { home, trees, until } = landing;
	// Under the guard, so the guard's own git reads so too.
	const reads: Exec = (command, args) =>
		landing.exec(command, command === "git" ? [...READS_ONLY, ...args] : args);
	const late = () => until !== undefined && landing.now().getTime() > until;
	const stderr = "the ask's time was up before git was run";
	const counted =
		(exec: Exec, unanswering = TOLD_NOTHING): Exec =>
		async (command, args) => {
			if (command !== "git") return exec(command, args);
			if (late()) {
				unanswered = true;
				return { code: EXIT_TIMED_OUT, stdout: "", stderr };
			}
			const ran = await exec(command, args);
			// Past 128 a signal ended it, which is no answer either.
			if (unanswering.has(ran.code) || ran.code > 128) unanswered = true;
			return ran;
		};
	const guard = guardedExec(reads, () => ({ home, fenced: true, trees }));
	return {
		guarded: counted(guard),
		searching: counted(guard, STOPPED),
		roomed: counted((command, args) =>
			reads(command, command === "git" ? notEntering(args) : args),
		),
		// A judgement cut short says the tree stays, which is an answer.
		judging: async (command, args) =>
			late()
				? { code: EXIT_TIMED_OUT, stdout: "", stderr }
				: landing.exec(command, args),
		late,
		answered: () => {
			const was = !unanswered;
			unanswered = false;
			return was;
		},
		memory: arrivalMemory(landing.records, landing.session),
	};
}

/**
 * What this machine's arrival would refuse of `asked`'s trees by
 * what stands here now, in the order asked, and how many of them it
 * could tell nothing of.
 */
export async function landsRefusals(
	landing: Landing,
	asked: LandsAsked,
): Promise<Lands> {
	const reading = readingOf(landing);
	const refusals: string[] = [];
	let unjudged = 0;
	// A git that can't be started answers nothing of any tree.
	const runs = (await landing.exec("git", ["--version"])).code === 0;
	for (const tree of asked.trees) {
		const cause = runs
			? await causeOf(landing, reading, asked.fence, tree)
			: UNJUDGED;
		// Asked of every tree, so one tree's silence isn't the next one's.
		const answered = reading.answered();
		if (cause === UNJUDGED || !answered) unjudged += 1;
		else if (cause !== undefined) {
			refusals.push(refusalOf(landing.machine, tree.path, cause));
		}
	}
	return { refusals, unjudged };
}

/** A tree nothing could be told of, which is no yes. */
const UNJUDGED = Symbol("unjudged");

/** Whether the work tool's records here name the session asked for on the tree at `path`; not where they can't be read. */
function namesSession(
	landing: Landing,
	memory: ArrivalMemory,
	path: string,
): boolean {
	const lies = followed(path);
	try {
		return memory
			.recall()
			.some(
				(one) =>
					(one.path === path || followed(one.path) === lies) &&
					Array.isArray(one.sessions) &&
					one.sessions.includes(landing.session),
			);
	} catch {
		// Unread, so nothing says the tree is the session's.
		return false;
	}
}

/** Whether a folder lies at `path`, links followed. */
function isFolder(path: string): boolean {
	try {
		return statSync(path).isDirectory();
	} catch {
		// Gone since it was seen, or not to be looked at.
		return false;
	}
}

/** Why `landing`'s arrival would refuse `asked`, by what stands there now; nothing where it wouldn't, and {@link UNJUDGED} where that can't be told. */
async function causeOf(
	landing: Landing,
	reading: Reading,
	named: FenceKind | undefined,
	asked: AskedTree,
): Promise<Cause | typeof UNJUDGED | undefined> {
	const { home, trees, room } = landing;
	const { guarded, searching, memory } = reading;
	const { uncommitted, ...said } = asked;
	const tree: HandedTree = { ...said, needs: [] };
	if (flagIn(tree) !== undefined || helperIn(tree) !== undefined) {
		return "names";
	}
	const path = underHome(tree.path, home);
	// Before the disk is read: what stands at a place no record names
	// the session on is another realm's to know.
	if (landing.manyRealms === true && !namesSession(landing, memory, path)) {
		return UNJUDGED;
	}
	const placed = placedFor(path, home, trees, room?.trees, landing.handover);
	if ("refused" in placed) return "place";
	// A tree that stands there changed, at the commit of one that is
	// carried changed, stands as carried only where its changes are the
	// carried ones, which no ask holds: it is taken as carried, so
	// nothing is refused on a guess.
	const asCarried = async (git: ViewGit): Promise<boolean> => {
		const stood = await stoodAgainst(git, tree);
		if (stood === "elsewhere") return false;
		return uncommitted === true ? stood === "changed" : stood === "clean";
	};
	// The carried head is here only where this machine holds it already.
	// Answers the commit a branch here stands at that the carried one lacks.
	const ahead = async (git: ViewGit): Promise<string | undefined> =>
		(await git.ok("cat-file", "-e", `${tree.head}^{commit}`))
			? aheadHere(git, tree)
			: undefined;
	const stands = existsSync(
		room !== undefined && placed.lies === "room" ? placed.at : path,
	);
	const fence = landing.fenceFor?.(landing.session, named);
	if (room !== undefined && placed.lies === "room") {
		if (!stands) return undefined;
		const first = await standingAt(
			reading.roomed,
			tree,
			placed.at,
			room,
			asCarried,
			(seen, builtOn) =>
				notOwnEarlier(
					{
						records: landing.records,
						session: landing.session,
						// No carry is made yet, so none it could be has arrived.
						carry: landing.now().toISOString(),
						memory,
					},
					path,
					placed.at,
					landing.runsHere,
					landing.working,
					seen,
					builtOn,
				),
		);
		if (first?.stays === undefined) return undefined;
		return first.behind ? "notOwn" : "apart";
	}
	if (!stands) {
		if (within(path, trees)) {
			// As an arrival finds the checkout the tree is cut from
			// ([`cut-beside.ts`](cut-beside.ts)), its two looks apart.
			const { origin, branch } = tree;
			const checkout = await guardedCheckoutOf(searching, path, origin, home);
			const holder =
				checkout === undefined
					? undefined
					: await holderOf(guarded, checkout, branch);
			const held = holder !== undefined && tree.own !== true;
			// As the arrival lets the tree its session left there go first.
			const exec = reading.judging;
			const left = held
				? await leftWouldGo({ ...landing, exec, memory }, branch, path, holder)
				: undefined;
			const freed = left !== undefined && "goes" in left && !reading.late();
			if (held && !freed) return "held";
			if (checkout !== undefined && (holder === undefined || freed)) {
				// No tree stands there, so no branch is one its session left in it.
				const local = await ahead(gitIn(guarded, checkout));
				return local === undefined ? undefined : "ahead";
			}
		}
		return noCloneFor(
			fence !== undefined,
			fence?.strict,
			placed.lies === "checkouts",
		);
	}
	// What is no folder is no tree, which no git need say.
	if (!isFolder(path)) return "other";
	const git = gitIn(guarded, path);
	const another = await notTreeOf(git, path, tree.origin);
	// Only a fence says a tree is unread, and the ask runs in none.
	if (another?.is === "unread") return UNJUDGED;
	if (another !== undefined) return another.is;
	if (await asCarried(git)) return undefined;
	if (await changedThere(git)) return "changes";
	const local = await ahead(git);
	if (local === undefined) return undefined;
	// As the arrival asks before it refuses (settle-tree.ts), short of
	// keeping the commit. No carry is made yet, so this machine's clock
	// stands in for the time the machine left will write on one.
	const { records, session, leftFrom, runsHere, working } = landing;
	const carry = landing.now().toISOString();
	const stays = branchStays(
		{
			trees,
			runsHere,
			...(leftFrom && { leftFrom }),
			...(working && { working }),
		},
		{ records, home, session, carry, memory },
	);
	const gives = (await stays?.(git, tree, path, local)) === undefined;
	return stays !== undefined && gives ? undefined : "ahead";
}
