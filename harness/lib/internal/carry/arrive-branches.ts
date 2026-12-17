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
 * and said, unless origin's branch of its name here holds them, as a
 * trunk a pull behind does. A branch whose commit isn't here once the
 * bundle is taken, as one origin held that this machine never
 * fetched, is said too, with the commit, so it can be fetched and
 * made by hand. So is one whose name would read here as another's: a
 * remote's branch, or a branch that differs from it only by case,
 * which a disk that folds case reads as the same file.
 *
 * The bundle is unpacked, and nothing it lists is named. It isn't
 * fetched from, since a fetch ends by walking every file of what the
 * tree already holds (settle-tree.ts); what that walk alone refused,
 * a bundle that leaves out a folder or a file its commits name, is
 * looked for among what the commits the done file names changed,
 * each time a tree arrives: a commit being here says nothing of its
 * files, and one an earlier arrival's bundle left is here too. Where
 * something is lacking, a branch is made only of a commit that what
 * the tree holds whole reaches: a branch is a name others trust to
 * be whole. A tree that keeps only part of its repository rightly
 * lacks files, and is fetched into, under names of this arrival's
 * own, aside, which claim nothing.
 *
 * Once the branches are made, each that wasn't made and whose commit
 * is here is named aside, holding what was carried of it for as long
 * as the tree stands, and is said; no other name stays there. Git is
 * given each name only as a whole ref, never as a word of its own,
 * so none reads as an option, and runs by the git its tree was made
 * with, on whichever road that was.
 *
 * Nothing here refuses the tree, which stands either way: a bundle
 * that hadn't come, one git can't take, a name git won't make and a
 * throw are each a sentence. What didn't come is said on the tree's
 * line and, since no one reads an arrival's lines once the hold that
 * ran it ends, told to the session as the arrival ends
 * ({@link tellBranches}). A done file lies where a fenced command can
 * write one, so no more of its branches are looked at than a carry
 * names, its bundle is read only as a file of its own and within a
 * time, and its words, its names and what git says of its bundle are
 * said in quotes they can't close, as its own.
 *
 * What it doesn't do: fetch a commit it lacks from origin; set a
 * branch's upstream; take a bundle that lands after it looked; hold
 * what it unpacks to a `fetch.fsckObjects` the person set; or
 * write anything where its tree was found standing in a room's shared
 * trees, which an arrival only reads. In a tree cut from a checkout
 * the branches are made in that checkout, whose branches the tree
 * shares, and a carry onward from such a tree takes none of them.
 */

import { randomBytes } from "node:crypto";
import { lstatSync } from "node:fs";
import { join } from "node:path";
import { FROM_MACHINE, sessionAddress } from "../../mesh/address.ts";
import { cutMiddle, oneLine, plainQuotes } from "../../mesh/one-line.ts";
import { giveSteer } from "../../mesh/steer.ts";
import { count } from "../../ui/count.ts";
import { BOUNDS, namesOf } from "./branches-along.ts";
import type { HandedTree, OtherBranch } from "./handover.ts";
import { checkoutSaid } from "./last-copy.ts";
import { messageOf } from "./message.ts";
import { PI_CARRY } from "./ordered.ts";
import { saidOf, setRefs, type ViewGit } from "./origin-view.ts";
import { keepsPart, lacking } from "./settle-tree.ts";

/** What became of a tree's other branches, as its line says it. */
export interface BranchesCame {
	/** How many were made, stood already and weren't made. */
	readonly branches?: string;
	/** Which didn't come, and why. */
	readonly branchesLeft?: string;
}

/** Under which every local branch is. */
const HEADS = "refs/heads/";

/** Under which origin's branches are, as a tree views them. */
const ORIGINS = "refs/remotes/origin/";

/** Under which each arrival names what a bundle of them brought, aside, in a folder of its own. */
const ASIDE = "refs/carry/branches/";

/**
 * The most said of which stayed on the machine left, a done file's
 * word: what a carry writes there is three sentences at the most,
 * each naming as many branches as {@link namesOf} does.
 */
const MOST_STAYED_SAID = 2000;

/** The most said of what git or a throw said, which a bundle's writer may have worded. */
const MOST_OF_WHY = 300;

/**
 * How long git has to take a bundle of other branches, in seconds:
 * one as large as the share carries is read off this machine's disk
 * in far less, and what stands at its name may be no bundle at all.
 */
const TAKING = 600;

/** `said` ended as a sentence, so another may follow it. */
const sentence = (said: string): string =>
	/[.!?]$/.test(said) ? said : `${said}.`;

/** Words not this arrival's own, on one line, cut and in quotes they can't close. */
const quoted = (said: string, most = MOST_OF_WHY): string =>
	`"${plainQuotes(cutMiddle(oneLine(said), most))}"`;

/**
 * What `tree`'s done file says stayed on the machine it left, as its
 * line says it: all an arrival says of the other branches of a tree
 * it found standing in a room's shared trees, where it makes none.
 */
export function branchesStayed(tree: HandedTree): BranchesCame {
	const stayed = tree.others?.stayed;
	return stayed === undefined
		? {}
		: {
				branchesLeft: `Of its other local branches its done file says, in its own words, which nothing here checked: ${quoted(stayed, MOST_STAYED_SAID)}.`,
			};
}

/**
 * Makes each other branch `tree`'s done file names, in the tree `git`
 * runs in, from the bundle beside the done file in `from`; answers
 * what its line says of them, or nothing where it names none. `whole`
 * is what the tree holds whole, where what their bundle brought stops
 * being looked through: unsaid, all the tree's own names reach.
 */
export async function branchesArrive(
	git: ViewGit,
	tree: HandedTree,
	from: string,
	whole: readonly string[] = ["--all"],
): Promise<BranchesCame> {
	const { others } = tree;
	if (others === undefined) return {};
	const stayed = branchesStayed(tree).branchesLeft;
	const left = stayed === undefined ? [] : [stayed];
	let branches: string | undefined;
	try {
		const named = new Map(others.branches.map((one) => [one.branch, one]));
		const read = [...named.values()].slice(0, BOUNDS.branches);
		if (named.size > read.length) {
			left.push(
				`${named.size - read.length} more its done file names weren't looked at, past the ${BOUNDS.branches} an arrival makes beside a tree.`,
			);
		}
		if (read.length > 0) {
			const bundle =
				others.bundle === undefined ? undefined : join(from, others.bundle);
			branches = await broughtIn(git, read, bundle, whole, left);
		}
	} catch (error) {
		// The tree stands, and a throw here must not say otherwise.
		left.push(
			`Making its other local branches stopped short: ${quoted(messageOf(error))}.`,
		);
	}
	return {
		...(branches === undefined ? {} : { branches }),
		...(left.length === 0 ? {} : { branchesLeft: left.join(" ") }),
	};
}

/**
 * Takes `bundle` under names aside and makes those of `branches` that
 * may be made, adding to `left` each kind that wasn't and why;
 * answers how many were made, stood already and weren't made, or
 * nothing where git couldn't say what stands here or where each stood
 * already, as a clone's trunk does on every arrival.
 */
async function broughtIn(
	git: ViewGit,
	branches: readonly OtherBranch[],
	bundle: string | undefined,
	whole: readonly string[],
	left: string[],
): Promise<string | undefined> {
	const aside = `${ASIDE}${randomBytes(6).toString("hex")}/`;
	const part = await keepsPart(git);
	const untaken =
		bundle === undefined
			? undefined
			: await taken(git, bundle, part ? aside : undefined);
	if (untaken !== undefined) left.push(untaken);
	const short = part ? undefined : await foundShort(git, branches, whole);
	if (short !== undefined) left.push(short.said);
	const sorted = await sortedOut(git, branches, short?.reached);
	if (typeof sorted === "string") {
		const kept =
			bundle === undefined || untaken !== undefined
				? ""
				: part
					? ` What their bundle brought is kept under ${aside}, which claims nothing.`
					: ` \`git fetch\` takes them from their bundle, kept at ${checkoutSaid(bundle)}.`;
		left.push(
			`None of its ${count(branches.length, "other local branch", "other local branches")} was made, since ${sentence(sorted)}${kept}`,
		);
		return undefined;
	}
	const unmade = await made(git, sorted.make);
	const absent = sorted.absent;
	if (absent.length > 0) {
		left.push(
			`${count(absent.length, "branch", "branches")} not made, since the commit ${absent.length === 1 ? "it" : "each"} stood at isn't here: ${namesOf(absent, "at")}. One origin still holds is made once its commit is fetched from there.`,
		);
	}
	if (sorted.elsewhere.length > 0) {
		const several = sorted.elsewhere.length > 1;
		left.push(
			`${count(sorted.elsewhere.length, "branch", "branches")} left as ${several ? "they stand" : "it stands"} here, lacking commits the carried one held: ${namesOf(sorted.elsewhere, "carried at")}.`,
		);
	}
	if (sorted.barred.length > 0) {
		left.push(
			`${count(sorted.barred.length, "branch", "branches")} not made, since ${sorted.barred.length === 1 ? "its name" : "each name"} would read here as another's, a remote's branch or a branch that differs only by case: ${namesOf(sorted.barred, "at")}.`,
		);
	}
	if (unmade !== undefined) {
		left.push(
			`git couldn't make ${count(unmade.branches.length, "branch", "branches")}: ${quoted(unmade.why)}. Not made: ${namesOf(unmade.branches, "at")}.`,
		);
	}
	const notMade = [
		...sorted.elsewhere,
		...sorted.barred,
		...(unmade?.branches ?? []),
	];
	const kept = await keptAside(
		git,
		aside,
		notMade.filter(({ head }) => sorted.here.has(head)),
	);
	if (kept !== undefined) left.push(kept);
	const not = absent.length + notMade.length;
	const came = sorted.make.length - (unmade?.branches.length ?? 0);
	if (came === 0 && not === 0) return undefined;
	const parts = [
		[came, "made here"],
		[sorted.stood, "here already"],
		[sorted.behind, "here behind what origin's own holds"],
		[not, "not made"],
	] as const;
	return `Its other local branches: ${parts
		.filter(([n]) => n > 0)
		.map(([n, what]) => `${n} ${what}`)
		.join(", ")}.`;
}

/**
 * Unpacks the bundle at `bundle`, naming nothing it lists; or, in a
 * tree that keeps part of its repository, fetches its branches under
 * `aside`. Answers what to say where it wasn't taken. Only a file of
 * its own is given to git, and within a time: what stands at a name a
 * done file gives may be a folder git would read as a repository, or
 * a pipe it would wait on.
 */
async function taken(
	git: ViewGit,
	bundle: string,
	aside: string | undefined,
): Promise<string | undefined> {
	let found: ReturnType<typeof lstatSync> | undefined;
	try {
		found = lstatSync(bundle);
	} catch {
		// Not there, or out of reach: it hadn't come.
	}
	if (found === undefined) {
		return `The bundle of its other branches hadn't come as its tree arrived, so a branch only it holds isn't made; where it lands, at ${checkoutSaid(bundle)}, \`git fetch\` takes them from it.`;
	}
	if (!found.isFile()) {
		return `The bundle of its other branches, ${checkoutSaid(bundle)}, is no file of its own, so it wasn't read.`;
	}
	const untaken = (why: string) =>
		`git couldn't take the bundle of its other branches, kept at ${checkoutSaid(bundle)}: ${quoted(why)}.`;
	const timed = git.within(TAKING);
	const took =
		aside === undefined
			? await timed.run("bundle", "unbundle", bundle)
			: await timed.run(
					"fetch",
					"-q",
					"--no-tags",
					bundle,
					`+${HEADS}*:${aside}*`,
				);
	return took.code === 0 ? undefined : untaken(saidOf(took));
}

/**
 * Looks through the commits `branches` stood at that are here, as far
 * as `whole`, for a folder or a file one names that isn't here
 * ({@link lacking}); answers nothing where each is whole, or what to
 * say and which of them what the tree holds whole reaches, which lack
 * nothing. Asked each time, whatever became of their bundle: a commit
 * an earlier arrival's bundle left is here, and no more whole for it.
 */
async function foundShort(
	git: ViewGit,
	branches: readonly OtherBranch[],
	whole: readonly string[],
): Promise<
	{ readonly said: string; readonly reached: ReadonlySet<string> } | undefined
> {
	const held = await hereOf(git, branches);
	// Git's own word on why it couldn't say is the sorting's to give.
	if (typeof held === "string") return undefined;
	const heads = [...held].filter((commit) => commit !== "");
	if (heads.length === 0) return undefined;
	const lacks = await lacking(git, heads, whole);
	if (lacks === undefined) return undefined;
	const past = await git
		.within(TAKING)
		.run("rev-list", ...heads, "--not", ...whole);
	// Where git can't say which are past what is whole, each counts as past it.
	const unreached = new Set(past.code === 0 ? past.stdout.split("\n") : heads);
	return {
		said: `Not all its other branches' commits name is here, so a commit of theirs is counted as not here unless what the tree holds whole reaches it: ${quoted(lacks)}.`,
		reached: new Set(heads.filter((commit) => !unreached.has(commit))),
	};
}

/** Which of the commits `branches` stood at are here; or why git couldn't say. */
async function hereOf(
	git: ViewGit,
	branches: readonly OtherBranch[],
): Promise<Set<string> | string> {
	const held = await git.run(
		"rev-list",
		"--no-walk",
		"--ignore-missing",
		...new Set(branches.map(({ head }) => head)),
	);
	return held.code === 0
		? new Set(held.stdout.split("\n"))
		: `git couldn't say which of their commits are here: ${quoted(saidOf(held))}`;
}

/** How a tree's other branches lie against what stands in it. */
interface Sorted {
	/** Those to make: no branch of the name stands, and the commit is here. */
	readonly make: readonly OtherBranch[];
	/** How many stand already where the carried one did, or past it. */
	readonly stood: number;
	/** How many stand behind the carried one, which origin's branch of the name here holds. */
	readonly behind: number;
	/** Those whose commit isn't here. */
	readonly absent: readonly OtherBranch[];
	/** Those that stand here lacking commits the carried one held. */
	readonly elsewhere: readonly OtherBranch[];
	/** Those whose name would read here as a remote's branch, or as a branch differing only by case. */
	readonly barred: readonly OtherBranch[];
	/** Each commit of theirs that is here. */
	readonly here: ReadonlySet<string>;
}

/**
 * Sorts `branches` by what stands in the tree; or why git couldn't
 * say. A commit counts as here only where `trusted` holds it, where
 * that is said: those found whole where not all were
 * ({@link foundShort}).
 */
async function sortedOut(
	git: ViewGit,
	branches: readonly OtherBranch[],
	trusted?: ReadonlySet<string>,
): Promise<Sorted | string> {
	const listed = await git.run(
		"for-each-ref",
		"--format=%(objectname) %(refname)",
		HEADS,
	);
	const remotes = await git.run("remote");
	const unread = [listed, remotes].find(({ code }) => code !== 0);
	if (unread !== undefined) {
		return `git couldn't read which branches stand here: ${quoted(saidOf(unread))}`;
	}
	const stands = new Map(
		listed.stdout.split("\n").flatMap((line): [string, string][] => {
			const [commit = "", ref = ""] = line.split(" ");
			return ref.startsWith(HEADS) ? [[ref.slice(HEADS.length), commit]] : [];
		}),
	);
	const folded = new Set([...stands.keys()].map((name) => name.toLowerCase()));
	const theirs = new Set(remotes.stdout.split("\n"));
	const held = await hereOf(git, branches);
	if (typeof held === "string") return held;
	const here =
		trusted === undefined
			? held
			: new Set([...held].filter((commit) => trusted.has(commit)));
	const sorted = {
		make: [] as OtherBranch[],
		stood: 0,
		behind: 0,
		absent: [] as OtherBranch[],
		elsewhere: [] as OtherBranch[],
		barred: [] as OtherBranch[],
		here,
	};
	const holds = (ref: string, { head }: OtherBranch) =>
		here.has(head) && git.ok("merge-base", "--is-ancestor", head, ref);
	for (const one of branches) {
		const at = stands.get(one.branch);
		const [first = "", ...deeper] = one.branch.split("/");
		if (at === undefined) {
			if (
				folded.has(one.branch.toLowerCase()) ||
				(deeper.length > 0 && theirs.has(first))
			) {
				sorted.barred.push(one);
			} else (here.has(one.head) ? sorted.make : sorted.absent).push(one);
		} else if (at === one.head || (await holds(at, one))) {
			sorted.stood += 1;
		} else if (await holds(ORIGINS + one.branch, one)) {
			sorted.behind += 1;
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
 * Leaves under `aside` only a name for each of `keep`, the branches
 * not made whose carried commit is here, at that commit, removing the
 * rest a bundle's branches were fetched under; answers what to say of
 * those kept, or of names it couldn't set, which hold their commits
 * here and claim nothing.
 */
async function keptAside(
	git: ViewGit,
	aside: string,
	keep: readonly OtherBranch[],
): Promise<string | undefined> {
	const listed = await git.run("for-each-ref", "--format=%(refname)", aside);
	const wanted = new Map(
		keep.map(({ branch, head }) => [aside + branch, head]),
	);
	const gone = listed.stdout
		.split("\n")
		.filter((ref) => ref.startsWith(aside) && !wanted.has(ref));
	const why =
		listed.code === 0
			? await setRefs(git, gone, [...wanted], "set them")
			: saidOf(listed);
	if (why !== undefined) {
		return `The names under ${aside}, which claim nothing, couldn't be set to those of the branches not made: ${quoted(why)}.`;
	}
	return keep.length === 0
		? undefined
		: `What was carried of ${count(keep.length, "branch", "branches")} not made is kept here under ${aside} and its name, which claims nothing: \`git branch\` makes a branch of one.`;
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
const MOST_LEFT_SAID = 3000;

/**
 * Tells the arriving session, through its own steer inbox under
 * `root`, of each tree its arrival `said` came without some of its
 * other local branches, and what its line said of them, as the
 * machine's pi-carry rather than the person. A place holds what a
 * done file wrote, so it is in quotes, and what a line said holds a
 * done file's words only in quotes of its own (above); each is held
 * to one line and a bound. Answers the steer's file name, or nothing
 * where every branch came.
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
		text: `This session arrived on this machine without some of the local branches ${count(left.length, "tree")} of its own held where it left, beside the branch each was on. ${left.slice(0, MOST_TOLD).join(" ")}${rest} Nothing brings them later. What is kept here under a name is safe; a branch that stayed on the machine it left, or whose commit isn't here, holds what no remote has only there or in a bundle named here, so take it up from there before that machine goes.`,
		from: FROM_MACHINE,
		by: PI_CARRY,
		at: new Date().toISOString(),
	});
}
