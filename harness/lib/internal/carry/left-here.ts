/**
 * A branch on this machine that stands where the arriving session's
 * own leaving of this machine left it, which gives way to the one the
 * session comes back with ([`settle-tree.ts`](settle-tree.ts) asks
 * before it refuses a branch holding commits the carried one lacks).
 *
 * A tree stays where it stands once its session is carried on, its
 * branch at the commit the session left with. A session that then
 * winds that branch back on another machine, by a rebase, an amend or
 * a reset, comes back with a head that lacks commits the branch here
 * holds, and its arrival refused the tree as it does a stranger's
 * commits. On 18 December two sessions were refused so after each had
 * quit where it left, and ran on no machine for five and thirteen
 * minutes. Those commits are no stranger's: the session carried them
 * off itself and dropped them since.
 *
 * So the branch gives way where three things hold, and stays, refused
 * as before, where any doesn't:
 *
 * - The done file this machine wrote of the session's last leaving
 *   names the tree on that branch at the very commit the branch still
 *   stands at, with no changes left uncommitted. A commit made here
 *   since, by anyone, is one that leaving never took, and stays.
 * - The work tool's records name a tree there and say this session
 *   alone holds it. A done file lies where a fenced command can write
 *   one, so its word alone would let a session move a branch in a
 *   checkout that is the person's; the records lie where none writes.
 * - The carry arriving hasn't arrived in that tree before, by the
 *   carries its records keep: one started again finds what the session
 *   did since, which is not what it comes back with.
 *
 * Nothing is lost by it. The commit the branch stood at is first held
 * under a ref of its own in `refs/pi-aside/`, made only where nothing
 * stands at the name and read back, and the checkout is noted for the
 * sweep that takes kept work past its days
 * ([`aside-refs.ts`](../../core/work/kept-work/aside-refs.ts)), so the
 * ref goes by the same rule as every other and the session is told
 * how long it has. Where the ref can't be made the branch stays.
 *
 * What it doesn't do: let a tree give way that the session left with
 * changes never committed, which stands dirty and is refused before
 * any branch is asked of; or one in a room's shared trees, which is
 * put aside whole ([`earlier-tree.ts`](earlier-tree.ts)). A note that
 * can't be written leaves a ref no sweep reads: the branch has moved
 * by then, so the line still names the ref.
 */

import { basename, dirname, join } from "node:path";
import {
	ASIDE_CHECKOUTS,
	noteAsideCheckout,
} from "../../core/work/kept-work/aside-refs.ts";
import { SWEEP_NUMBERS } from "../../core/work/sweep-numbers.ts";
import { FROM_MACHINE, sessionAddress } from "../../mesh/address.ts";
import { giveSteer } from "../../mesh/steer.ts";
import { count } from "../../ui/count.ts";
import { stateDir } from "../paths.ts";
import { real, treeGit } from "../sandbox/tree-git.ts";
import {
	arrivedOf,
	followed,
	type Holding,
	memoryOf,
} from "./arrival-holds.ts";
import {
	doneFileOf,
	type HandedTree,
	readHandover,
	underHome,
} from "./handover.ts";
import { checkoutSaid } from "./last-copy.ts";
import { PI_CARRY } from "./ordered.ts";
import type { ViewGit } from "./origin-view.ts";

/**
 * Asks a branch standing at `local` in the tree at `path` to give way
 * to the carried `tree`; answers the ref its commit is kept under
 * once it may be moved, or nothing where it stays.
 */
export type GivesWay = (
	git: ViewGit,
	tree: HandedTree,
	path: string,
	local: string,
) => Promise<string | undefined>;

/** What says whether a branch here is the arriving session's own to move. */
export interface LeftHere {
	/** The folder this machine writes its own carries of the hypha in. */
	readonly from: string;
	/** Whose arrival asks, and where the work tool's records lie. */
	readonly holding: Holding;
	/**
	 * The folder of the notes naming each checkout whose repository
	 * keeps a ref aside; the work state folder's own, left out.
	 */
	readonly notes?: string;
	/** Now, in epoch milliseconds; the clock's, left out. */
	readonly now?: () => number;
}

/** `now` as a ref's name carries it: the day and the time, in UTC. */
function stampOf(now: number): string {
	return new Date(now)
		.toISOString()
		.replace(/\.\d+Z$/, "Z")
		.replace(/[-:]/g, "");
}

/**
 * Whether the done file this machine wrote of the session's leaving
 * names the tree at `path` on `branch` at `local`, with nothing left
 * uncommitted.
 */
function leftSo(
	{ from, holding }: LeftHere,
	path: string,
	branch: string,
	local: string,
): boolean {
	const { session, home } = holding;
	const left = readHandover(doneFileOf(from, session));
	if (left === undefined || left.session !== session) return false;
	// The folder is the hypha's own, so a done file there of another's
	// is one something else wrote.
	if (left.quest !== basename(dirname(dirname(from)))) return false;
	return left.trees.some(
		(one) =>
			underHome(one.path, home) === path &&
			one.branch === branch &&
			one.head === local &&
			one.patch === undefined,
	);
}

/**
 * Whether the work tool's records name a tree at `path` that the
 * arriving session alone holds and its carry hasn't arrived in
 * before. Records that can't be read say neither.
 */
function ownAlone({ holding }: LeftHere, path: string): boolean {
	const { session, carry } = holding;
	if (carry === undefined) return false;
	let held: ReturnType<ReturnType<typeof memoryOf>["recall"]>;
	try {
		held = memoryOf(holding).recall();
	} catch {
		// Unread, so nothing says whose the tree is.
		return false;
	}
	const lies = followed(path);
	const trees = held.filter(
		(one) => one.path === path || followed(one.path) === lies,
	);
	if (trees.length === 0) return false;
	const alone = (sessions: unknown) =>
		Array.isArray(sessions) && sessions.length === 1 && sessions[0] === session;
	return trees.every(
		(one) => alone(one.sessions) && !arrivedOf(one).carries.includes(carry),
	);
}

/**
 * The checkout whose repository holds the refs of the tree at `path`,
 * read from the disk alone: the one a worktree was cut from, or the
 * tree itself. A fenced git's word of it would be its session's.
 */
function checkoutOf(path: string, home: string): string {
	const common = treeGit(real(path), real(home))?.common;
	return common !== undefined && basename(common) === ".git"
		? dirname(common)
		: path;
}

/**
 * What asks a branch here to give way for an arrival of `left`'s
 * session, or nothing where the arrival knows no leaving of this
 * machine or writes no tree down, so every such branch stays.
 */
export function givesWay(left: Partial<LeftHere>): GivesWay | undefined {
	const { from, holding } = left;
	if (from === undefined || holding === undefined) return undefined;
	const asked: LeftHere = { ...left, from, holding };
	const notes = left.notes ?? join(stateDir("work"), ASIDE_CHECKOUTS);
	const now = left.now ?? Date.now;
	return async (git, tree, path, local) => {
		if (!leftSo(asked, path, tree.branch, local)) return undefined;
		if (!ownAlone(asked, path)) return undefined;
		const ref = `refs/pi-aside/${stampOf(now())}-left-${local.slice(0, 12)}`;
		// Made only where nothing stands at the name, and read back:
		// the branch moves only once its commit is held there.
		const made = await git.run("update-ref", ref, local, "");
		const kept = await git.said("rev-parse", "--verify", "-q", ref);
		if (made.code !== 0 || kept !== local) return undefined;
		try {
			noteAsideCheckout(notes, checkoutOf(path, holding.home));
		} catch {
			// The ref stands and its line names it; only the sweep's
			// reading of this repository is lost.
		}
		return ref;
	};
}

/** One line an arrival said, as much of it as this telling reads. */
interface Said {
	readonly kind: string;
	readonly path?: string;
	readonly gaveWay?: string;
}

/** The most trees a steer names; the rest it counts. */
const MOST_TOLD = 5;

/**
 * Tells the arriving session, through its own steer inbox under
 * `root`, of each tree its arrival `said` had a branch give way in,
 * and the ref that branch's commit is kept under, as the machine's
 * pi-carry rather than the person. A place holds what a done file
 * wrote, so it is in quotes. Answers the steer's file name, or
 * nothing where no branch gave way.
 */
export function tellGaveWay(
	root: string,
	session: string,
	said: readonly Said[],
): string | undefined {
	const gave = said.flatMap(({ kind, path, gaveWay }) =>
		kind === "tree" && path !== undefined && gaveWay !== undefined
			? [`${checkoutSaid(path)}: ${gaveWay}.`]
			: [],
	);
	if (gave.length === 0) return undefined;
	const more = gave.length - MOST_TOLD;
	const rest =
		more > 0
			? ` And ${count(more, "more tree")} likewise: \`git for-each-ref refs/pi-aside/\` in each names its ref.`
			: "";
	const days = count(SWEEP_NUMBERS.keptWorkDays, "day");
	return giveSteer(root, sessionAddress(session), {
		text: `This machine still held ${count(gave.length, "tree")} of this session's on the branch and at the commit the session left with when it was carried from here, and the branch it came back with lacks commits of that one. Each branch here was moved to what came back, and the commit it stood at is kept for ${days} under a ref in its repository. ${gave.slice(0, MOST_TOLD).join(" ")}${rest} \`git log\` of a ref reads what it holds, and \`git branch\` with a name and the ref keeps it past those days.`,
		from: FROM_MACHINE,
		by: PI_CARRY,
		at: new Date().toISOString(),
	});
}
