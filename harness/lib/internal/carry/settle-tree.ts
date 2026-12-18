/**
 * The end of putting a carried tree in place, the same however the tree
 * came to hold what its bundle left out: the bundle's own commits taken,
 * the tree checked out on its branch at its head and given its changes;
 * and whether a tree already stands that way, as an arrival left it.
 */

import { availableParallelism } from "node:os";
import { join } from "node:path";
import type { ExecResult } from "../../core/exec/index.ts";
import type { HandedTree } from "./handover.ts";
import type { ViewGit } from "./origin-view.ts";

/**
 * Takes the bundle's own commits, once what it left out is here; answers
 * why not, or nothing once the tree's head is here.
 *
 * The bundle is unpacked, not fetched from. A fetch ends by walking
 * every file of the commits the tree already holds, to be sure what
 * came joins them: five seconds for a bundle of one commit in a tree
 * of a very large repository's store, where unpacking it takes less
 * than a tenth of one. Unpacking still refuses a bundle that stands
 * on a commit the tree lacks, and one whose bytes aren't the pack
 * they say they are; the head is looked for after, as it was; and
 * what that walk alone refused, a bundle that left out a folder or a
 * file its commits name, is looked for among what they changed
 * ({@link lacking}). Unpacking takes a bundle whatever branch it
 * names and only lists the one asked for, so one that lists none is
 * refused here, as a fetch refused it. It also opens the handover's
 * file only as a bundle, where a fetch took a folder of that name
 * for a repository and ran git in it.
 *
 * `whole` is what the tree already holds whole, as `rev-list` reads
 * it after `--not`, and the check stops there. In a room that is the
 * needs, each of which the store was asked of and holds whole. Any
 * other tree knows a need only by its commit being here, which a
 * bundle refused before may have left with a hole, so unsaid it is
 * `--all`: what the tree's own names reach, as the fetch's walk
 * stopped at.
 *
 * A tree that keeps only part of its repository rightly lacks files
 * its commits name, and asking for one would fetch it from origin or
 * call a whole bundle short, so there the bundle is fetched from, as
 * before.
 *
 * Not held: a person's `transfer.fsckObjects` or `fetch.fsckObjects`,
 * which a fetch from a bundle honours and unpacking one doesn't.
 */
export async function takeBundle(
	git: ViewGit,
	tree: HandedTree,
	from: string,
	whole: readonly string[] = ["--all"],
): Promise<string | undefined> {
	const came = async () =>
		(await git.ok("cat-file", "-e", `${tree.head}^{commit}`))
			? undefined
			: `Its head ${tree.head} didn't come.`;
	if (tree.bundle === undefined) return came();
	const bundle = join(from, tree.bundle);
	const branch = `refs/heads/${tree.branch}`;
	const inPart = await keepsPart(git);
	const taken = inPart
		? await git.run("fetch", "-q", bundle, branch)
		: await git.run("bundle", "unbundle", bundle, branch);
	if (taken.code !== 0) {
		return `git couldn't take its bundle: ${taken.stderr.trim()}`;
	}
	const listed = taken.stdout
		.split("\n")
		.some((line) => line.endsWith(` ${branch}`));
	if (!inPart && !listed) {
		return `git couldn't take its bundle: it holds no branch ${tree.branch}.`;
	}
	return (
		(await came()) ?? (inPart ? undefined : lacking(git, [tree.head], whole))
	);
}

/**
 * Whether the tree keeps only part of its repository, with a remote
 * that promises the rest; so too where git couldn't say.
 */
export async function keepsPart(git: ViewGit): Promise<boolean> {
	const said = await git.run(
		"config",
		"--get-regexp",
		"^(extensions\\.partialclone|remote\\..+\\.(promisor|partialclonefilter))$",
	);
	// git answers 1 where no setting has such a name.
	return said.code !== 1;
}

/**
 * How many seconds each git of {@link lacking} is given. A done file
 * is one a command may have written, and one that says its bundle
 * stands on nothing has every commit behind its head read.
 */
const READING = 60;

/** How git writes the side of a change where nothing is; so too no name at all. */
const NOTHING = /^0*$/;

/** How git writes the kind of a folder's entry that is another repository's commit. */
const ANOTHERS_COMMIT = "160000";

/**
 * Why the tree doesn't hold all its bundle was to bring; nothing where
 * it does.
 *
 * A bundle holds whatever its commits reach that the commits it
 * stands on don't, so one made wrongly, or written by a command, may
 * leave out a folder or a file, and its pack's own sum says nothing
 * of that. Its head would then be put under a branch, and in a room
 * that name is one every tree of the store trusts to be whole, while
 * the checkout after reads only the files inside the tree's cones.
 * So each commit the bundle brought is set against its parents, which
 * reads only the folders that differ and fails on one that isn't
 * there, and every folder and file a change put in place is asked
 * for. A commit with several parents is asked only for what differs
 * from every one of them: what it took from a parent, that parent
 * holds. So the files asked for follow what the commits changed,
 * never the size of what they stand on, nor how far a branch merged
 * into them had moved. A commit of another repository named by a
 * folder is in no pack of this one, and isn't asked for.
 *
 * What the bundle brought is its head less `whole`
 * ({@link takeBundle}); a bundle of several branches has a head for
 * each (arrive-branches.ts).
 */
export async function lacking(
	git: ViewGit,
	heads: readonly string[],
	whole: readonly string[],
): Promise<string | undefined> {
	const said = (asked: ExecResult) =>
		asked.stderr.trim() || `git exited ${asked.code}`;
	const timed = git.within(READING);
	const own = await timed.run("rev-list", ...heads, "--not", ...whole);
	if (own.code !== 0) {
		return `git couldn't list the commits its bundle brought: ${said(own)}`;
	}
	const commits = own.stdout.split("\n").filter((line) => line !== "");
	if (commits.length === 0) return undefined;
	const changed = await timed.fed(
		commits,
		"diff-tree",
		"--stdin",
		"-r",
		"-t",
		"-c",
		"--root",
		"--no-abbrev",
	);
	if (changed.code !== 0) {
		return `git couldn't set the commits its bundle brought against what they stand on, as it can't where a folder they name didn't come: ${said(changed)}`;
	}
	// Each change opens with a colon for each parent it is set against,
	// then a kind for each and the kind it has now, then a name for each
	// and the name it has now: ":<kind> <kind now> <name> <name now> M".
	const put = changed.stdout.split("\n").flatMap((line) => {
		const parents = /^:+/.exec(line)?.[0].length ?? 0;
		const words = line.split("\t")[0]?.split(" ") ?? [];
		const kind = words[parents] ?? "";
		const after = words[2 * parents + 1] ?? "";
		return parents === 0 || kind === ANOTHERS_COMMIT || NOTHING.test(after)
			? []
			: [after];
	});
	if (put.length === 0) return undefined;
	const held = await timed.fed([...new Set(put)], "cat-file", "--batch-check");
	if (held.code !== 0) {
		return `git couldn't say whether all its bundle was to bring came: ${said(held)}`;
	}
	const missing = held.stdout
		.split("\n")
		.filter((line) => line.endsWith(" missing"))
		.map((line) => line.split(" ")[0]);
	if (missing.length === 0) return undefined;
	const more = missing.length === 1 ? "" : ` and ${missing.length - 1} more`;
	return `Its bundle didn't bring ${missing[0]}${more}, which its commits name.`;
}

/**
 * How many hands git writes a tree's files with at the most as it
 * checks it out. Left to itself git writes them one by one: a tree
 * of 22,210 files took 1.42 and 1.53 s so on a cloud machine on 17
 * December, 0.45 and 0.49 s with eight hands, and 0.34 s with one
 * for each of its 96 cores, which is 96 processes on a machine other
 * sessions work on for a tenth of a second more.
 */
const HANDS = 8;

/**
 * What git is told before it checks out a tree made outside a room's
 * shared trees, so it writes the files with several hands:
 * {@link HANDS}, or its share of half the machine's `cores` where
 * that is fewer, and nothing where that leaves one. Its share is all
 * of them for a tree made alone, and one part in `sharing` for one
 * of `sharing` trees cut from a checkout together (cut-beside.ts),
 * which are never more than half the cores, so one arrival's trees
 * never write with more hands than half the cores between them, and
 * with one each where that is all there are: four trees of 22,000
 * files cut together on a machine of 48 cores took 1.9 to 2.1 seconds with one hand each, 0.95 to 1.0
 * with six, their share there, and 0.94 to 1.02 with eight (18
 * December). Nothing either where the tree's own settings, the
 * person's among them, say how many, which is theirs to say. A git
 * too old to know the word writes the files one by one as before.
 *
 * Not for a tree in a room's shared trees. Those are made several
 * together too, and the machine's turns count each as the one core a
 * checkout keeps busy (tree-turns.ts), which eight hands a tree would
 * make eight.
 */
export async function manyHands(
	git: ViewGit,
	cores: number = availableParallelism(),
	sharing = 1,
): Promise<readonly string[]> {
	if ((await git.said("config", "--get", "checkout.workers")) !== undefined) {
		return [];
	}
	const hands = Math.min(HANDS, Math.floor(cores / 2 / Math.max(1, sharing)));
	return hands > 1 ? ["-c", `checkout.workers=${hands}`] : [];
}

/**
 * The commit `tree`'s branch stands at here, where it holds commits
 * the carried head lacks; nothing where there is no such branch here
 * or the carried head has all of it. The carried head must be here,
 * as it is once its commits were taken: asked of one that isn't, git
 * can't say, which reads as lacking.
 */
export async function aheadHere(
	git: ViewGit,
	tree: Pick<HandedTree, "branch" | "head">,
): Promise<string | undefined> {
	const local = await git.said(
		"rev-parse",
		"--verify",
		"-q",
		`refs/heads/${tree.branch}`,
	);
	return local !== undefined &&
		!(await git.ok("merge-base", "--is-ancestor", local, tree.head))
		? local
		: undefined;
}

/**
 * Checks the tree out on its branch at its head and gives it its
 * changes; answers why not, or nothing once it stands as carried. A
 * branch here holding commits the carried one lacks is never moved,
 * save where `givesWay`, asked with the commit it stands at, answers
 * no reason it stays: the arriving session's own, standing where it
 * left it, with that commit kept under a name (left-here.ts), and
 * still at that commit once asked. Left out, none is.
 * git is told `told` first, which is nothing unless said.
 */
export async function standOnBranch(
	git: ViewGit,
	tree: HandedTree,
	from: string,
	told: readonly string[] = [],
	givesWay?: (local: string) => Promise<string | undefined>,
): Promise<string | undefined> {
	const local = await aheadHere(git, tree);
	if (local !== undefined) {
		const stands = () =>
			git.said("rev-parse", "--verify", "-q", `refs/heads/${tree.branch}`);
		const lacks = `Its branch ${tree.branch} here has commits the carried one lacks`;
		if (givesWay === undefined) return `${lacks}.`;
		// Asked again once it may move: the commit kept is the one asked
		// of, and a commit made on the branch meanwhile is under no name.
		const stays =
			(await givesWay(local)) ??
			((await stands()) === local
				? undefined
				: "it moved while it was asked to give way");
		if (stays !== undefined) {
			return `${lacks}, and stays, since ${stays}: a carry to a machine that holds no such branch lands the tree.`;
		}
	}
	const checkedOut = await git.run(
		...told,
		"checkout",
		"-q",
		"-B",
		tree.branch,
		tree.head,
	);
	if (checkedOut.code !== 0) {
		return `git couldn't check out ${tree.branch}: ${checkedOut.stderr.trim()}`;
	}
	if (tree.patch === undefined) return undefined;
	const patch = join(from, tree.patch);
	const applied = await git.run("apply", "--binary", patch);
	return applied.code === 0 ? undefined : standThroughIndex(git, patch);
}

/**
 * Gives the tree the changes of `patch` that a plain apply refused;
 * answers why not, or nothing once they stand. In a sparse checkout a
 * patch that changes a tracked file the checkout leaves out is refused
 * whole, since the file isn't there, and what it changes inside the
 * checkout with it (run on git 2.56.1, 9 December). Applied to the
 * index too, git writes such a file itself; the index is then put back
 * as the head has it, so the changes stand unstaged, as they left. The
 * tree was checked out at its head a moment before, so its index holds
 * nothing else to lose. Anywhere else this apply asks more than the
 * plain one did and says no for the same reason.
 *
 * A file the patch removes is read from the index before it is put
 * back: see {@link shownRemoved}.
 *
 * Not held: the steps are four, and a tree left between them, by a
 * git that failed or a carry stopped, stands with its changes staged,
 * or, past the third, unstaged with a file they remove marked to be
 * skipped again, its removal in no status. It is said so where git
 * answered; arriving again finds the files as carried and says the
 * tree stands, the removal still unshown (council 000086 on #3120;
 * read, not run). A tree cloned for the arrival is taken out when it
 * is refused, so this is one that stood there before.
 */
async function standThroughIndex(
	git: ViewGit,
	patch: string,
): Promise<string | undefined> {
	const applied = await git.run("apply", "--binary", "--index", patch);
	if (applied.code !== 0) {
		return `Its changes didn't apply: ${applied.stderr.trim()}`;
	}
	const removed = await git.run(
		"diff",
		"--cached",
		"--name-only",
		"--no-renames",
		"--diff-filter=D",
		"-z",
	);
	const unstaged = removed.code === 0 ? await git.run("reset", "-q") : removed;
	if (unstaged.code !== 0) {
		return `Its changes stand staged, since git couldn't take them out of its index: ${unstaged.stderr.trim()}`;
	}
	return shownRemoved(
		git,
		removed.stdout.split("\0").filter((path) => path !== ""),
	);
}

/** How many paths one git is given, well under what a command line holds. */
const PATHS_A_GIT = 100;

/**
 * Has the tree show each of `paths`, files its changes removed, as
 * removed; answers why not, or nothing once each shows.
 *
 * What it gives: putting the index back as the head has it gives an
 * entry the sparse checkout leaves out its mark to be skipped once
 * more, and git shows no removal of a file so marked: the tree said it
 * stood whole, the removal was in no status and no later commit, and
 * the tree it left was let go as carried (run on git 2.56.1, 9
 * December). The mark is taken off each, which changes nothing for a
 * path that has none. Its cost: one git for each hundred files removed.
 */
async function shownRemoved(
	git: ViewGit,
	paths: readonly string[],
): Promise<string | undefined> {
	for (let at = 0; at < paths.length; at += PATHS_A_GIT) {
		const shown = await git.run(
			"update-index",
			"--no-skip-worktree",
			"--",
			...paths.slice(at, at + PATHS_A_GIT),
		);
		if (shown.code !== 0) {
			return `Its changes remove a file git is told to skip, and git couldn't be told otherwise, so the removal doesn't show: ${shown.stderr.trim()}`;
		}
	}
	return undefined;
}

/**
 * How the tree `git` reads stands against the carried one: elsewhere
 * than on its branch at its head, or there, clean or with changes no
 * commit has.
 */
export async function stoodAgainst(
	git: ViewGit,
	tree: Pick<HandedTree, "branch" | "head">,
): Promise<"elsewhere" | "clean" | "changed"> {
	if (
		(await git.said("symbolic-ref", "-q", "--short", "HEAD")) !== tree.branch
	) {
		return "elsewhere";
	}
	if ((await git.said("rev-parse", "HEAD")) !== tree.head) return "elsewhere";
	return (await git.said("status", "--porcelain", "--untracked-files=all")) ===
		""
		? "clean"
		: "changed";
}

/**
 * Whether the tree already stands as carried: on its branch at its head,
 * with its changes in place, as arriving left it before.
 */
export async function standsAsCarried(
	git: ViewGit,
	tree: HandedTree,
	from: string,
): Promise<boolean> {
	const stood = await stoodAgainst(git, tree);
	if (stood === "elsewhere") return false;
	if (tree.patch === undefined) return stood === "clean";
	return (
		stood === "changed" &&
		git.ok("apply", "--binary", "--reverse", "--check", join(from, tree.patch))
	);
}
