/**
 * The other local branches of a carried checkout, as its carry takes
 * them.
 *
 * A carry bundles the branch a tree is on, and a done file named that
 * one. A checkout of its own holds more: a session that worked there
 * for days cut a branch for each change it stacked, and on a move
 * between rooms one such tree left with 1 of its 59 local branches,
 * the rest staying on a machine about to go. So a tree that is a
 * checkout of its own goes with each of its other branches named, at
 * the commit it stood at, and with what they hold that neither its
 * own branch nor a remote does in a second bundle, which an arrival
 * makes them from (arrive-branches.ts).
 *
 * The second bundle leaves out only what the tree's own branch holds,
 * which is what the machine it arrives on is sure to have once the
 * tree stands: a remote's commits a room's store lacks would refuse
 * the whole bundle there. A branch whose tip a remote holds goes by
 * its name and commit alone, and is made where that commit is. So a
 * branch cut from a newer trunk than the tree's own brings that
 * trunk's commits between with it, which is why what a bundle may
 * hold is bounded ({@link BOUNDS}), and by what the share carries.
 *
 * Nothing here refuses a tree: it leaves on the branch it is on
 * whatever becomes of the others. Each branch that doesn't go is
 * counted and named in the done file's `stayed`, which the arrival
 * passes on to the session, so none stays unsaid.
 *
 * What it doesn't do: take the branches of a tree cut from a checkout
 * or a store, which are that checkout's and each another tree's to
 * carry; take a branch's upstream, a tag or a stash; or run for a
 * tree carried by its folder inside a fence (start-fenced.ts), whose
 * bundle is made there.
 */

import { existsSync, lstatSync, mkdirSync, rmSync, statSync } from "node:fs";
import { join } from "node:path";
import type { Exec } from "../../core/exec/index.ts";
import { whyNot } from "../../core/work/carry-store.ts";
import { cutMiddle } from "../../mesh/one-line.ts";
import { count } from "../../ui/count.ts";
import {
	COMMIT,
	isBranch,
	type OtherBranch,
	type OtherBranches,
} from "./handover.ts";
import { SHARE_TAKES, sized } from "./log-copy.ts";

/** How much of a tree's other branches a carry takes beside it. */
export interface Bounds {
	/** The most branches it reads. */
	readonly branches: number;
	/** The most commits it bundles. */
	readonly commits: number;
	/** The most commits no remote has that it walks to tell which branches hold one. */
	readonly walked: number;
	/** The largest bundle the share carries, in bytes. */
	readonly largest: number;
}

/**
 * What a carry takes of them unless told otherwise. The one tree
 * measured held 59; two thousand commits is some days of a busy
 * trunk, which a branch cut from a newer one than the tree's brings.
 */
export const BOUNDS: Bounds = {
	branches: 500,
	commits: 2000,
	walked: 20_000,
	largest: SHARE_TAKES,
};

/** How the bundle of a tree's other branches ends, after the tree's name in its handover. */
export const BRANCHES_BUNDLE = ".branches.bundle";

/** Under which every local branch is. */
const HEADS = "refs/heads/";

/** The most branches a sentence names; the rest it counts. */
const MOST_NAMED = 10;

/** The most of one branch's name a sentence says. */
const MOST_OF_NAME = 80;

/** Whether `path` holds a `.git` folder of its own, borrowing no other's branches. */
function ownCheckout(path: string): boolean {
	const own = join(path, ".git");
	try {
		return lstatSync(own).isDirectory() && !existsSync(join(own, "commondir"));
	} catch {
		// No `.git` there, or one that can't be looked at: no checkout read.
		return false;
	}
}

/** The first of `branches` by name, and how many more there are. */
export function namesOf(branches: readonly OtherBranch[], note = ""): string {
	const named = branches
		.slice(0, MOST_NAMED)
		.map(({ branch, head }) =>
			note === ""
				? cutMiddle(branch, MOST_OF_NAME)
				: `${cutMiddle(branch, MOST_OF_NAME)} (${note} ${head.slice(0, 12)})`,
		)
		.join(", ");
	const more = branches.length - MOST_NAMED;
	return more > 0 ? `${named} and ${more} more` : named;
}

/** That `branches` stayed, and `why`, as a done file says it. */
function stayedFor(branches: readonly OtherBranch[], why: string): string {
	return `${branches.length} of its other local branches stayed on the machine it left, ${why}: ${namesOf(branches)}.`;
}

/**
 * The other local branches of the tree at `path`, which is on `on`,
 * with the bundle of what they hold written to `into` as
 * `<name>.branches.bundle`; or nothing where it has none, or is no
 * checkout of its own.
 */
export async function branchesAlong(
	exec: Exec,
	path: string,
	into: string,
	name: string,
	on: string,
	bounds: Bounds = BOUNDS,
): Promise<OtherBranches | undefined> {
	if (!ownCheckout(path)) return undefined;
	const git = (...args: string[]) => exec("git", ["-C", path, ...args]);
	const listed = await git(
		"for-each-ref",
		"--format=%(objectname) %(refname)",
		HEADS,
	);
	if (listed.code !== 0) {
		return {
			branches: [],
			stayed: `git couldn't list its other local branches, so any it has stayed on the machine it left: ${whyNot(listed)}`,
		};
	}
	const all = listed.stdout.split("\n").flatMap((line): OtherBranch[] => {
		const [head = "", ref = ""] = line.split(" ");
		const branch = ref.slice(HEADS.length);
		return ref.startsWith(HEADS) && branch !== on && COMMIT.test(head)
			? [{ branch, head }]
			: [];
	});
	if (all.length === 0) return undefined;
	// A name a done file can't hold would have the whole of it unread.
	const sayable = all.filter(({ branch }) => isBranch(branch));
	const read = sayable.slice(0, bounds.branches);
	const stayed: string[] = [];
	if (sayable.length > read.length) {
		stayed.push(
			stayedFor(
				sayable.slice(bounds.branches),
				`past the ${bounds.branches} a carry takes beside a tree`,
			),
		);
	}
	if (all.length > sayable.length) {
		stayed.push(
			`${all.length - sayable.length} more stayed there whose names a done file can't hold.`,
		);
	}
	const held = await bundled(git, read, into, name, bounds);
	return {
		...(held.bundle === undefined ? {} : { bundle: held.bundle }),
		branches: held.branches,
		...(stayed.length + held.stayed.length === 0
			? {}
			: { stayed: [...held.stayed, ...stayed].join(" ") }),
	};
}

/** Which of the branches read go, the bundle some go in, and which stayed with why. */
interface Held {
	readonly bundle?: string;
	readonly branches: readonly OtherBranch[];
	readonly stayed: readonly string[];
}

/**
 * Bundles those of `read` that hold a commit neither the tree's own
 * branch nor a remote does, leaving out what its own branch holds.
 */
async function bundled(
	git: (...args: string[]) => ReturnType<Exec>,
	read: readonly OtherBranch[],
	into: string,
	name: string,
	bounds: Bounds,
): Promise<Held> {
	if (read.length === 0) return { branches: [], stayed: [] };
	const tips = read.map(({ head }) => head);
	// One more than is walked, so a walk cut short is told from a whole one.
	const walked = await git(
		"rev-list",
		`--max-count=${bounds.walked + 1}`,
		...tips,
		"--not",
		"HEAD",
		"--remotes",
	);
	const own = new Set(walked.stdout.split("\n").filter((line) => line !== ""));
	if (walked.code !== 0 || own.size > bounds.walked) {
		// Which of them a remote holds isn't known, so none is named as held.
		const why =
			walked.code !== 0
				? `since git couldn't say which of them a remote holds: ${whyNot(walked)}`
				: `since they hold more than the ${bounds.walked} commits no remote has that a carry walks`;
		return { branches: [], stayed: [stayedFor(read, why)] };
	}
	const ahead = read.filter(({ head }) => own.has(head));
	const rest = read.filter(({ head }) => !own.has(head));
	if (ahead.length === 0) return { branches: rest, stayed: [] };
	const no = (why: string): Held => ({
		branches: rest,
		stayed: [stayedFor(ahead, why)],
	});
	const counted = await git(
		"rev-list",
		"--count",
		...ahead.map(({ head }) => head),
		"--not",
		"HEAD",
	);
	if (counted.code !== 0 || !/^\d+$/.test(counted.stdout.trim())) {
		return no(
			`since git couldn't count the commits their bundle would hold: ${whyNot(counted, "git answered no number")}`,
		);
	}
	const commits = Number(counted.stdout);
	if (commits > bounds.commits) {
		return no(
			`since they hold ${count(commits, "commit")} its own branch doesn't, more than the ${bounds.commits} a carry bundles beside a tree`,
		);
	}
	const bundle = name + BRANCHES_BUNDLE;
	const file = join(into, bundle);
	mkdirSync(into, { recursive: true });
	const made = await git(
		"bundle",
		"create",
		file,
		...ahead.map(({ branch }) => HEADS + branch),
		"--not",
		"HEAD",
	);
	if (made.code !== 0) {
		rmSync(file, { force: true });
		return no(`since git couldn't bundle them: ${whyNot(made)}`);
	}
	const size = statSync(file).size;
	if (size > bounds.largest) {
		rmSync(file, { force: true });
		return no(
			`since their bundle is ${sized(size)}, over the ${sized(bounds.largest)} the share carries`,
		);
	}
	return { bundle, branches: read, stayed: [] };
}
