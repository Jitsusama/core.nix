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
 * minutes. Those commits are no stranger's: the session left with
 * them, and what it comes back with dropped them.
 *
 * So the branch gives way where each of these holds, and stays,
 * refused with which one didn't, where any doesn't:
 *
 * - The done file this machine wrote of the session's last leaving
 *   names the tree on that branch at the very commit the branch still
 *   stands at, with no changes left uncommitted. A commit made here
 *   since, by anyone, is one that leaving never took, and stays.
 * - The carry arriving was made after that leaving, by the two done
 *   files' times: one made before it and started again would wind
 *   back what the session did here since. Two machines' clocks are
 *   compared, so a carry back sooner than they disagree by stays.
 * - The work tool's records name a tree there, say this session alone
 *   holds it, and name no arrival of this carry in it. A done file
 *   lies where a fenced command can write one, so its word alone
 *   would let a session move a branch in a checkout that is the
 *   person's; the records lie where none writes.
 * - No pi here runs the session, and nothing works in the tree, as a
 *   tree put aside whole is asked ([`earlier-tree.ts`](earlier-tree.ts)).
 * - The tree is on that branch. A worktree shares every branch with
 *   its checkout, so a record of the tree says nothing of a branch it
 *   isn't on, which may be another tree's or the person's.
 *
 * Nothing is lost by it. The commit the branch stood at is first held
 * under a ref of its own in `refs/pi-aside/`, read back before the
 * branch is asked to move, and the branch moves only where it still
 * stands at that commit ([`settle-tree.ts`](settle-tree.ts)). The
 * checkout is noted, before the ref is made, for the sweep that takes
 * kept work past its days
 * ([`aside-refs.ts`](../../core/work/kept-work/aside-refs.ts)), where
 * that sweep's git runs in it: a note of a repository that keeps no
 * ref is dropped, and a ref no note names is never read.
 *
 * What it doesn't do: let a tree give way that the session left with
 * changes never committed, which stands dirty and is refused before
 * any branch is asked of; or one in a room's shared trees, which is
 * put aside whole. It doesn't ask that the folder there is the one
 * the record was written for: one put there since gives way only at
 * the very commit the done file names, which is then kept. A ref in a
 * repository the sweep's git won't run in, as a fenced session's own
 * clone is, stays until that clone is given back whole at its hypha's
 * end, which takes the ref with it whatever its age. The sweep reads
 * the commit's own message for a record of kept work, so a message
 * shaped as one keeps its ref past its days.
 */

import { basename, dirname, join } from "node:path";
import { workingIn } from "../../core/internal/quest/workspace.ts";
import {
	ASIDE_CHECKOUTS,
	noteAsideCheckout,
} from "../../core/work/kept-work/aside-refs.ts";
import { SWEEP_NUMBERS } from "../../core/work/sweep-numbers.ts";
import { FROM_MACHINE, sessionAddress } from "../../mesh/address.ts";
import { giveSteer } from "../../mesh/steer.ts";
import { count } from "../../ui/count.ts";
import { stateDir } from "../paths.ts";
import { real, refusedIn, treeGit } from "../sandbox/tree-git.ts";
import { cutTreeDir } from "../work-records.ts";
import {
	arrivedOf,
	carryOf,
	followed,
	type Holding,
	memoryOf,
} from "./arrival-holds.ts";
import type { Working } from "./earlier-tree.ts";
import {
	doneFileOf,
	type HandedTree,
	readHandover,
	underHome,
} from "./handover.ts";
import { checkoutSaid } from "./last-copy.ts";
import { messageOf } from "./message.ts";
import { PI_CARRY } from "./ordered.ts";
import type { ViewGit } from "./origin-view.ts";

/** What a branch asked to give way answers: the ref its commit is kept under, or why it stays. */
export type GaveWay = { readonly ref: string } | { readonly stays: string };

/**
 * Asks a branch standing at `local` in the tree at `path` to give way
 * to the carried `tree`; answers the ref its commit is kept under
 * once it may be moved, or why it stays.
 */
export type GivesWay = (
	git: ViewGit,
	tree: HandedTree,
	path: string,
	local: string,
) => Promise<GaveWay>;

/**
 * Why a branch standing at `local` in the tree at `path` would stay
 * where the carried `tree` came, or nothing where it may give way.
 * It reads this machine's done file, the work tool's records and
 * git, and writes nothing: no ref, no note of a checkout and no
 * record. So a machine asked before a carry is made asks it too
 * ([`lands.ts`](lands.ts)).
 */
export type BranchStays = (
	git: ViewGit,
	tree: Pick<HandedTree, "branch">,
	path: string,
	local: string,
) => Promise<string | undefined>;

/** What an arrival is handed of this machine that says whether a branch here is its session's own to move. */
export interface LeftArriving {
	/**
	 * The folder this machine writes its own carries of the arriving
	 * session's hypha in, where a tree the session left here is known
	 * by the done file of its leaving. Left out, as on an arrival from
	 * before it, no branch here gives way.
	 */
	readonly leftFrom?: string;
	/** Where the work tool cuts trees; its own folder unless a test names one. */
	readonly trees?: string;
	/**
	 * What works in a folder, asked before a returning session's earlier
	 * tree is put aside or its branch gives way; what the machine says
	 * unless a test says otherwise.
	 */
	readonly working?: Working;
	/**
	 * Whether a pi on this machine runs the arriving session by now,
	 * asked before its earlier tree is put aside or its branch gives
	 * way, which then stays. Left out, one counts as running, so a
	 * caller that never says moves nothing from under its pi.
	 */
	readonly runsHere?: () => boolean;
	/**
	 * Where a checkout keeping a ref aside is noted, and the time a
	 * ref's name carries, in epoch milliseconds: the work state
	 * folder's own and the clock's unless a test names them.
	 */
	readonly aside?: { readonly notes?: string; readonly now?: () => number };
}

/** An arrival that knows a leaving of this machine, and whose it is. */
interface LeftHere extends LeftArriving {
	readonly leftFrom: string;
	readonly holding: Holding;
}

/** What a ref that keeps a branch's commit is named, after `refs/pi-aside/`. */
const LEFT = /^refs\/pi-aside\/\d{8}T\d{6}Z-left-[0-9a-f]{12}$/;

/** `now` as a ref's name carries it: the day and the time, in UTC. */
function stampOf(now: number): string {
	return new Date(now)
		.toISOString()
		.replace(/\.\d+Z$/, "Z")
		.replace(/[-:]/g, "");
}

/**
 * Why the done file this machine wrote of the session's leaving
 * doesn't make the branch `branch`, at `local` in the tree at `path`,
 * one the arriving carry left here and came back for; nothing where
 * it does.
 */
function notLeftSo(
	{ leftFrom, holding }: LeftHere,
	path: string,
	branch: string,
	local: string,
): string | undefined {
	const { session, home, carry } = holding;
	const left = readHandover(doneFileOf(leftFrom, session));
	if (left === undefined) {
		return "this machine holds no done file of the session leaving it";
	}
	// The folder is the hypha's own, so a done file there of another's
	// is one something else wrote.
	if (
		left.session !== session ||
		left.quest !== basename(dirname(dirname(leftFrom)))
	) {
		return "the done file in this machine's folder of the session's leavings names another session or hypha";
	}
	const leaving = Date.parse(carryOf(left.at) ?? "");
	if (carry === undefined || !(leaving < Date.parse(carry))) {
		return "the carry arriving isn't one made since the session last left this machine, by the times of the two done files";
	}
	const named = left.trees.some(
		(one) =>
			underHome(one.path, home) === path &&
			one.branch === branch &&
			one.head === local &&
			one.patch === undefined,
	);
	return named
		? undefined
		: "the done file of the session's last leaving of this machine names no tree there that is on that branch, at the commit it stands at, with nothing uncommitted";
}

/**
 * Why the tree at `path` isn't the arriving session's own to have a
 * branch moved in, by the work tool's records and what runs here;
 * nothing where it is.
 */
function notOwnAlone(asked: LeftHere, path: string): string | undefined {
	const { session, carry } = asked.holding;
	let held: ReturnType<ReturnType<typeof memoryOf>["recall"]>;
	try {
		held = memoryOf(asked.holding).recall();
	} catch (error) {
		return `the work tool's records couldn't be read: ${messageOf(error)}`;
	}
	const lies = followed(path);
	const trees = held.filter(
		(one) => one.path === path || followed(one.path) === lies,
	);
	if (trees.length === 0) return "the work tool's records name no tree there";
	const alone = (sessions: unknown) =>
		Array.isArray(sessions) && sessions.length === 1 && sessions[0] === session;
	if (!trees.every((one) => alone(one.sessions))) {
		return "the work tool's records don't say this session alone holds the tree";
	}
	if (
		carry !== undefined &&
		trees.some((one) => arrivedOf(one).carries.includes(carry))
	) {
		return "this carry arrived in that tree before";
	}
	// As a tree put aside whole is asked: left unsaid, one counts as running.
	if ((asked.runsHere ?? (() => true))()) {
		return "a pi on this machine runs this session by now, or its record here can't say that none does";
	}
	const there = (asked.working ?? workingIn)(path).map((one) =>
		typeof one === "number" ? `process ${one}` : `session ${one}`,
	);
	if (there.length === 0) return undefined;
	return `${there.join(" and ")} ${there.length === 1 ? "works" : "work"} in the tree`;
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
 * The ref an arrival before this one kept `local` under on the day
 * `day`, as a ref's name carries one, where one stands. The sweep
 * counts a ref's days from the stamp in its name, so one of an
 * earlier day would leave the commit only the days it has left: that
 * one stands as it is, and a ref of this day is made beside it.
 */
async function keptBefore(
	git: ViewGit,
	local: string,
	day: string,
): Promise<string | undefined> {
	const listed = await git.said(
		"for-each-ref",
		"--points-at",
		local,
		"--format=%(refname) %(symref)",
		"refs/pi-aside/",
	);
	// A ref that names another ref keeps no commit: it moves with the
	// branch it names, so one is never taken for the commit kept.
	return listed
		?.split("\n")
		.map((line) => line.split(" "))
		.find(
			([ref = "", names = ""]) =>
				names === "" &&
				LEFT.test(ref) &&
				ref.startsWith(`refs/pi-aside/${day}T`),
		)?.[0];
}

/**
 * What says whether a branch here would stay for the arrival `left`
 * is handed for, whose records `holding` names, before anything is
 * kept; nothing where the arrival knows no leaving of this machine
 * or writes no tree down, so every such branch stays.
 */
export function branchStays(
	left: LeftArriving,
	holding: Holding | undefined,
): BranchStays | undefined {
	const { leftFrom } = left;
	if (leftFrom === undefined || holding === undefined) return undefined;
	const asked: LeftHere = { ...left, leftFrom, holding };
	return async (git, tree, path, local) => {
		const stays =
			notLeftSo(asked, path, tree.branch, local) ?? notOwnAlone(asked, path);
		if (stays !== undefined) return stays;
		return (await git.said("symbolic-ref", "-q", "--short", "HEAD")) ===
			tree.branch
			? undefined
			: "the tree there is on another branch, and a branch it isn't on may be another tree's";
	};
}

/**
 * What asks a branch here to give way for the arrival `left` is
 * handed for, whose records `holding` names; nothing where the
 * arrival knows no leaving of this machine or writes no tree down, so
 * every such branch stays.
 */
export function givesWay(
	left: LeftArriving,
	holding: Holding | undefined,
): GivesWay | undefined {
	const judged = branchStays(left, holding);
	if (judged === undefined || holding === undefined) return undefined;
	const notes = left.aside?.notes ?? join(stateDir("work"), ASIDE_CHECKOUTS);
	const now = left.aside?.now ?? Date.now;
	// What the sweep's git is held to, which runs fenced whoever asks.
	const sweeps = {
		home: real(holding.home),
		fenced: true,
		trees: left.trees ?? cutTreeDir(),
	};
	return async (git, tree, path, local) => {
		const stays = await judged(git, tree, path, local);
		if (stays !== undefined) return { stays };
		const checkout = checkoutOf(path, holding.home);
		if (refusedIn(checkout, sweeps) === undefined) {
			try {
				noteAsideCheckout(notes, checkout);
			} catch {
				// The ref is made and its line names it all the same: only
				// the sweep's reading of this repository is lost.
			}
		}
		const stamp = stampOf(now());
		const before = await keptBefore(git, local, stamp.slice(0, 8));
		const ref = before ?? `refs/pi-aside/${stamp}-left-${local.slice(0, 12)}`;
		// Made only where nothing stands at the name, and read back:
		// the branch moves only once its commit is held there.
		const made =
			before === undefined
				? await git.run("update-ref", ref, local, "")
				: undefined;
		if ((await git.said("rev-parse", "--verify", "-q", ref)) === local) {
			return { ref };
		}
		const said = made?.stderr.trim();
		return {
			stays: `the commit it stands at couldn't be kept under a ref first${said ? ` (${said})` : ""}`,
		};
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
			? ` And ${count(more, "more tree")} likewise: \`git for-each-ref refs/pi-aside/\` in a tree of this session's lists the refs its repository keeps.`
			: "";
	const days = count(SWEEP_NUMBERS.keptWorkDays, "day");
	return giveSteer(root, sessionAddress(session), {
		text: `This machine held ${count(gave.length, "tree")} of this session's on the branch and at the commit the session left with when it was carried from here, and the branch it came back with lacks commits of that one. Each branch here was moved to what came back, and the commit it stood at is kept under a ref in its repository, which may hold the only copy of those commits. ${gave.slice(0, MOST_TOLD).join(" ")}${rest} The sweep of kept work takes such a ref after ${days} where it reads that repository, and a tree given back whole at its hypha's end takes its ref with it sooner. \`git log\` of a ref reads what it holds, and \`git branch\` with a name and the ref keeps it.`,
		from: FROM_MACHINE,
		by: PI_CARRY,
		at: new Date().toISOString(),
	});
}
