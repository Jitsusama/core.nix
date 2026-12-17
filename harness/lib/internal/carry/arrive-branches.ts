/**
 * The other local branches of a carried checkout, as an arrival makes
 * them.
 *
 * A done file names each beside the branch its tree was on, at the
 * commit it stood at, with a bundle of what they hold that the tree's
 * own branch doesn't (branches-along.ts). Once the tree stands as
 * carried, each is made where no branch of its name stands, and only
 * there: a branch here is never moved, since what it holds may be
 * work done here. One that stands where the carried one did, or past
 * it, is whole; one that lacks commits the carried one held is left
 * and said. A branch whose commit isn't here once the bundle is
 * taken, as one a remote held that this machine never fetched, is
 * said too, with the commit, so it can be fetched and made by hand.
 *
 * The bundle is fetched under names of this arrival's own, aside,
 * which claim nothing and are removed once the branches are made:
 * fetched onto the branches themselves it would move one that stands.
 * Git is given each name only as a whole ref, never as a word of its
 * own, so none reads as an option, and runs by the git its tree was
 * made with, on whichever road that was.
 *
 * Nothing here refuses the tree, which stands either way. What didn't
 * come is said on the tree's line and, since no one reads an
 * arrival's lines once the hold that ran it ends, told to the session
 * as the arrival ends ({@link tellBranches}). A done file lies where
 * a fenced command can write one, so its words are held to a line
 * and a bound, and each name to less.
 *
 * What it doesn't do: fetch a commit it lacks from origin; set a
 * branch's upstream; or write anything where its tree was found
 * standing in a room's shared trees, which an arrival only reads.
 */

import { randomBytes } from "node:crypto";
import { join } from "node:path";
import { FROM_MACHINE, sessionAddress } from "../../mesh/address.ts";
import { cutMiddle, oneLine } from "../../mesh/one-line.ts";
import { giveSteer } from "../../mesh/steer.ts";
import { count } from "../../ui/count.ts";
import { namesOf } from "./branches-along.ts";
import type { HandedTree, OtherBranch } from "./handover.ts";
import { checkoutSaid } from "./last-copy.ts";
import { PI_CARRY } from "./ordered.ts";
import { saidOf, type ViewGit } from "./origin-view.ts";

/** What became of a tree's other branches, as its line says it. */
export interface BranchesCame {
	/** How many were made, stood already and weren't made. */
	readonly branches?: string;
	/** Which didn't come, and why. */
	readonly branchesLeft?: string;
}

/** Under which every local branch is. */
const HEADS = "refs/heads/";

/** Under which each arrival fetches a bundle of them aside, in a folder of its own. */
const ASIDE = "refs/carry/branches/";

/** The most said of which stayed on the machine left, a done file's word. */
const MOST_STAYED_SAID = 600;

/** `said` ended as a sentence, so another may follow it. */
const sentence = (said: string): string =>
	/[.!?]$/.test(said) ? said : `${said}.`;

/**
 * Makes each other branch `tree`'s done file names, in the tree `git`
 * runs in, from the bundle beside the done file in `from`; answers
 * what its line says of them, or nothing where it names none.
 */
export async function branchesArrive(
	git: ViewGit,
	tree: HandedTree,
	from: string,
): Promise<BranchesCame> {
	const { others } = tree;
	if (others === undefined) return {};
	const left: string[] = [];
	if (others.stayed !== undefined) {
		left.push(cutMiddle(oneLine(others.stayed), MOST_STAYED_SAID));
	}
	const told = (branches?: string): BranchesCame => ({
		...(branches === undefined ? {} : { branches }),
		...(left.length === 0 ? {} : { branchesLeft: left.join(" ") }),
	});
	if (others.branches.length === 0) return told();
	const aside = `${ASIDE}${randomBytes(6).toString("hex")}/`;
	if (others.bundle !== undefined) {
		const bundle = join(from, others.bundle);
		const fetched = await git.run(
			"fetch",
			"-q",
			"--no-tags",
			bundle,
			`+${HEADS}*:${aside}*`,
		);
		if (fetched.code !== 0) {
			left.push(
				`git couldn't take the bundle of its other branches, kept at ${checkoutSaid(bundle)}: ${sentence(saidOf(fetched))}`,
			);
		}
	}
	const counted = await madeOf(git, others.branches, left);
	const kept = await unheld(git, aside);
	if (kept !== undefined) left.push(kept);
	return told(counted);
}

/**
 * Makes those of `branches` that may be made, adding to `left` each
 * kind that wasn't and why; answers how many were made, stood
 * already and weren't made, or nothing where git couldn't say what
 * stands here or where each stood already, as a clone's trunk does
 * on every arrival.
 */
async function madeOf(
	git: ViewGit,
	branches: readonly OtherBranch[],
	left: string[],
): Promise<string | undefined> {
	const sorted = await sortedOut(git, branches);
	if (typeof sorted === "string") {
		left.push(
			`None of its ${count(branches.length, "other local branch", "other local branches")} was made, since ${sentence(sorted)}`,
		);
		return undefined;
	}
	const unmade = await made(git, sorted.make);
	const lacking = sorted.absent;
	if (lacking.length > 0) {
		left.push(
			`${count(lacking.length, "branch", "branches")} not made, since the commit ${lacking.length === 1 ? "it" : "each"} stood at isn't here: ${namesOf(lacking, "at")}. One a remote held as it left is made by fetching it from origin.`,
		);
	}
	if (sorted.elsewhere.length > 0) {
		const several = sorted.elsewhere.length > 1;
		left.push(
			`${count(sorted.elsewhere.length, "branch", "branches")} left as ${several ? "they stand" : "it stands"} here, lacking commits the carried one held: ${namesOf(sorted.elsewhere, "carried at")}.`,
		);
	}
	if (unmade !== undefined) {
		left.push(
			`git couldn't make ${count(unmade.branches.length, "branch", "branches")}: ${sentence(unmade.why)} Not made: ${namesOf(unmade.branches, "at")}.`,
		);
	}
	const not =
		lacking.length + sorted.elsewhere.length + (unmade?.branches.length ?? 0);
	const came = sorted.make.length - (unmade?.branches.length ?? 0);
	if (came === 0 && not === 0) return undefined;
	const parts = [
		[came, "made here"],
		[sorted.stood, "here already"],
		[not, "not made"],
	] as const;
	return `Its other local branches: ${parts
		.filter(([n]) => n > 0)
		.map(([n, what]) => `${n} ${what}`)
		.join(", ")}.`;
}

/** How a tree's other branches lie against what stands in it. */
interface Sorted {
	/** Those to make: no branch of the name stands, and the commit is here. */
	readonly make: readonly OtherBranch[];
	/** How many stand already where the carried one did, or past it. */
	readonly stood: number;
	/** Those whose commit isn't here. */
	readonly absent: readonly OtherBranch[];
	/** Those that stand here lacking commits the carried one held. */
	readonly elsewhere: readonly OtherBranch[];
}

/** Sorts `branches` by what stands in the tree; or why git couldn't say. */
async function sortedOut(
	git: ViewGit,
	branches: readonly OtherBranch[],
): Promise<Sorted | string> {
	const listed = await git.run(
		"for-each-ref",
		"--format=%(objectname) %(refname)",
		HEADS,
	);
	if (listed.code !== 0) {
		return `git couldn't read which branches stand here: ${saidOf(listed)}`;
	}
	const stands = new Map(
		listed.stdout.split("\n").flatMap((line): [string, string][] => {
			const [commit = "", ref = ""] = line.split(" ");
			return ref.startsWith(HEADS) ? [[ref.slice(HEADS.length), commit]] : [];
		}),
	);
	const held = await git.run(
		"rev-list",
		"--no-walk",
		"--ignore-missing",
		...new Set(branches.map(({ head }) => head)),
	);
	if (held.code !== 0) {
		return `git couldn't say which of their commits are here: ${saidOf(held)}`;
	}
	const here = new Set(held.stdout.split("\n"));
	const sorted = {
		make: [] as OtherBranch[],
		stood: 0,
		absent: [] as OtherBranch[],
		elsewhere: [] as OtherBranch[],
	};
	for (const one of branches) {
		const at = stands.get(one.branch);
		if (at === undefined) {
			(here.has(one.head) ? sorted.make : sorted.absent).push(one);
		} else if (
			at === one.head ||
			(here.has(one.head) &&
				(await git.ok("merge-base", "--is-ancestor", one.head, at)))
		) {
			sorted.stood += 1;
		} else {
			sorted.elsewhere.push(one);
		}
	}
	return sorted;
}

/**
 * Makes each of `branches`, only where no ref of its name stands: at
 * once, or, where git refuses the lot, as for one name that can't be
 * a ref beside another, each by itself. Answers those not made and
 * why the last of them wasn't, or nothing.
 */
async function made(
	git: ViewGit,
	branches: readonly OtherBranch[],
): Promise<
	| { readonly branches: readonly OtherBranch[]; readonly why: string }
	| undefined
> {
	if (branches.length === 0) return undefined;
	const atOnce = await git.fed(
		branches.map(({ branch, head }) => `create ${HEADS}${branch} ${head}`),
		"update-ref",
		"--stdin",
	);
	if (atOnce.code === 0) return undefined;
	const unmade: OtherBranch[] = [];
	let why = "";
	for (const one of branches) {
		// The old value of noughts has git write it only where none stands.
		const alone = await git.run(
			"update-ref",
			HEADS + one.branch,
			one.head,
			"0".repeat(one.head.length),
		);
		if (alone.code === 0) continue;
		unmade.push(one);
		why = saidOf(alone);
	}
	return unmade.length === 0 ? undefined : { branches: unmade, why };
}

/**
 * Removes the names under `aside` a bundle was fetched under; answers
 * what to say where one stays, which holds its commits here and
 * claims nothing.
 */
async function unheld(
	git: ViewGit,
	aside: string,
): Promise<string | undefined> {
	const listed = await git.run("for-each-ref", "--format=%(refname)", aside);
	const refs = listed.stdout.split("\n").filter((ref) => ref.startsWith(aside));
	let why = listed.code === 0 ? undefined : saidOf(listed);
	for (const ref of refs) {
		const gone = await git.run("update-ref", "-d", ref);
		if (gone.code !== 0) why = saidOf(gone);
	}
	return why === undefined
		? undefined
		: `git couldn't remove the names their bundle was fetched under, ${aside}, which claim nothing: ${sentence(why)}`;
}

/** One line an arrival said, as much of it as the telling reads. */
interface Said {
	readonly kind: string;
	readonly path?: string;
	readonly branchesLeft?: string;
}

/** The most trees a steer names; the rest it counts. */
const MOST_TOLD = 5;

/** The most said of which of one tree's branches didn't come. */
const MOST_LEFT_SAID = 1200;

/**
 * Tells the arriving session, through its own steer inbox under
 * `root`, of each tree its arrival `said` came without some of its
 * other local branches, and what its line said of them, as the
 * machine's pi-carry rather than the person. A place and what a line
 * said hold what a done file wrote, so each is held to one line and a
 * bound, and the place is in quotes. Answers the steer's file name,
 * or nothing where every branch came.
 */
export function tellBranches(
	root: string,
	session: string,
	said: readonly Said[],
): string | undefined {
	const left = said.flatMap(({ kind, path, branchesLeft }) =>
		kind === "tree" && path !== undefined && branchesLeft !== undefined
			? [
					`${checkoutSaid(path)}: ${cutMiddle(oneLine(branchesLeft), MOST_LEFT_SAID)}`,
				]
			: [],
	);
	if (left.length === 0) return undefined;
	const more = left.length - MOST_TOLD;
	const rest =
		more > 0
			? ` And ${count(more, "more tree")} came without some of theirs: \`git branch\` in each says which stand.`
			: "";
	return giveSteer(root, sessionAddress(session), {
		text: `This session arrived on this machine without some of the local branches ${count(left.length, "tree")} of its own held where it left, beside the branch each was on. ${left.slice(0, MOST_TOLD).join(" ")}${rest} Nothing brings them later, so what such a branch holds that no remote has is only on the machine it left, or in the bundle named here: take it up from there before that machine goes.`,
		from: FROM_MACHINE,
		by: PI_CARRY,
		at: new Date().toISOString(),
	});
}
