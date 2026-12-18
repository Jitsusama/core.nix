/**
 * Where the own-council gate reads the two ends of a change's range in
 * a checkout, and what it says of an end the checkout lacks.
 *
 * The gate read a base as origin has it, else by its name, and said of
 * every range it couldn't read "Push the branch, or pass repo naming a
 * checkout that has it". On one cloud machine that refused a proposal
 * five times in five sessions in a day, each with its branch pushed:
 * the tree, cut from a monorepo, held no main and no origin/main, only
 * main as another remote views it, so the end it lacked was the base
 * and no push could mend it.
 *
 * So a base is read by the first name the checkout has, in this order:
 *
 * 1. origin's, since what goes up is the pushed branch and its base is
 *    read as the remote has it (`reviewed-first.ts`);
 * 2. the name as given, a branch or a commit of the checkout's own;
 * 3. origin's as a prefetch keeps it, which is origin's own and is read
 *    in place of a fetch wherever one is kept (`upstream-base.ts`);
 * 4. the one the remote the head was pushed to views, where that is not
 *    origin: the base as the change's own remote has it;
 * 5. the one other remote's whose history the head shares, as the work
 *    tool judges a tree's trunk (`trunk-judged.ts`) and a proposal names
 *    its base (`offer-checkout.ts`): two of them name no one base.
 *
 * Where none is there, the base is fetched from the remote the head
 * was pushed to and read at the commit that fetch brought. The fetch
 * is bounded by its caller's clock, names one branch, asks for no
 * depth and writes no setting; with no destination named it writes no
 * ref either, past the tracking ref a remote's own refspec keeps, so a
 * tree that tracks no branch of that remote's is left tracking none.
 * It is made only where the checkout holds the head, since a folder
 * that holds neither end may be another repository's.
 *
 * A range still unread is said by the end the checkout lacks, the
 * checkout first, and with the way on for that end.
 */

import { EXIT_TIMED_OUT, type Exec } from "../../lib/core/exec/index.ts";
import { TRUNK_FETCH_MS } from "../../lib/core/review/upstream-base.ts";
import { trunkFetchExec } from "./commands.ts";

/** The remote a branch is read as pushed to, where nothing says another. */
const ORIGIN = "origin";

/** How many remotes other than origin are asked for a view of the base. */
const REMOTES_ASKED = 8;

/** A commit's id whole, as a fetch leaves it. */
const COMMIT_ID = /^[0-9a-f]{40}$/;

/** A name that is a commit's id, whole or short, and no branch's. */
const COMMIT_NAME = /^[0-9a-f]{7,40}$/;

/** How much of a commit id a session reads. */
const SHORT_SHA = 12;

/** Seconds in a millisecond count, for saying how long a fetch ran. */
const MS_PER_SECOND = 1000;

/** The most of git's own words about a failed fetch that is said. */
const FAILURE_SAID = 200;

/** The range asked about: its checkout and its ends as the change names them. */
export interface RangeAsked {
	readonly checkout: string;
	readonly base: string;
	readonly head: string;
	/** A commit known to be its head, when the backend says. */
	readonly headCommit?: string;
}

/** A range the checkout can't read: why, and the way on from it. */
export interface Unread {
	readonly unread: string;
	readonly way: string;
}

/** The two ends as the checkout reads them. */
export interface Ends {
	readonly base: string;
	readonly head: string;
}

type Git = (...args: string[]) => ReturnType<Exec>;

/**
 * The base and head of `change` by names its checkout has, or what it
 * lacks. The head is read as the gate always read it, the backend's
 * commit or origin's branch or the name given, and is looked for only
 * where the base is not there; `fetch` runs the base's fetch, and
 * should stop it after `TRUNK_FETCH_MS`.
 */
export async function rangeEnds(
	exec: Exec,
	change: RangeAsked,
	fetch: Exec = trunkFetchExec,
): Promise<Ends | Unread> {
	// A name is somebody's string, and git reads one opening with a dash
	// as an option however it is placed.
	for (const name of [change.base, change.head]) {
		if (name.startsWith("-")) {
			return {
				unread: `"${name}" isn't a ref`,
				way: "Name each end as git has it, then ask again.",
			};
		}
	}
	const git: Git = (...args) => exec("git", ["-C", change.checkout, ...args]);
	const pushedHead = `${ORIGIN}/${change.head}`;
	const head =
		change.headCommit ??
		((await there(git, pushedHead)) ? pushedHead : change.head);
	for (const base of [`${ORIGIN}/${change.base}`, change.base]) {
		if (await there(git, base)) return { base, head };
	}
	const held = await there(git, head);
	const read = await baseElsewhere(git, fetch, change, held ? head : undefined);
	if (typeof read !== "string") return held ? read : lacksBoth(change);
	return held ? { base: read, head } : lacksHead(change);
}

/**
 * What is said of a range whose ends were both read and whose commits
 * git then couldn't list: the head as the end it lacks, where it does.
 */
export async function unwalked(
	exec: Exec,
	change: RangeAsked,
	{ base, head }: Ends,
): Promise<Unread> {
	const git: Git = (...args) => exec("git", ["-C", change.checkout, ...args]);
	if (!(await there(git, head))) return lacksHead(change);
	return {
		unread: `${change.checkout} holds both ends (${base}, ${head}), and git couldn't list the commits between them or the branches that hold them`,
		way: "Ask again, and where it fails the same way pass repo naming another checkout that has it.",
	};
}

/** Whether `name` is a commit in the checkout. */
async function there(git: Git, name: string): Promise<boolean> {
	const known = await git(
		"rev-parse",
		"--verify",
		"--quiet",
		"--end-of-options",
		`${name}^{commit}`,
	);
	return known.code === 0;
}

/**
 * The base by a name past origin's and its own, else fetched where the
 * checkout holds `head`, else what is said of a checkout that holds the
 * head and no base.
 */
async function baseElsewhere(
	git: Git,
	fetch: Exec,
	change: RangeAsked,
	head: string | undefined,
): Promise<string | Unread> {
	const remotes = await remotesOf(git);
	const branch = await branchNamed(git, change.base, remotes);
	if (branch === undefined) {
		return lacksBase(
			change,
			`${change.base} names no commit there`,
			`Pass a base that checkout has, or pass repo naming a checkout that has ${change.base}, then ask again.`,
		);
	}
	const pushedTo = await remoteOf(git, change.head, remotes);
	const kept = [
		`${ORIGIN}/${branch}`,
		`refs/prefetch/remotes/${ORIGIN}/${branch}`,
		...(pushedTo === undefined || pushedTo === ORIGIN
			? []
			: [`${pushedTo}/${branch}`]),
	];
	for (const name of kept) if (await there(git, name)) return name;
	const others = await viewsOf(git, branch, head, remotes);
	const [other] = others;
	if (other !== undefined && others.length === 1) return other;
	const own = change.base === branch ? `${branch} of its own` : change.base;
	const viewed =
		others.length === 0
			? `no other remote's ${branch}`
			: `${branch} under ${others.length} other remotes, which name no one base`;
	const names = `it has no ${ORIGIN}/${branch}, no ${own} and ${viewed}`;
	if (pushedTo === undefined || head === undefined) {
		return lacksBase(
			change,
			`${names}, and no remote to fetch ${branch} from`,
			`Pass a base that checkout has, or pass repo naming a checkout that has ${branch}, then ask again.`,
		);
	}
	const fetched = await fetchedBase(git, fetch, change, pushedTo, branch);
	if ("commit" in fetched) return fetched.commit;
	return lacksBase(
		change,
		`${names}, and fetching ${branch} from ${pushedTo} failed (${fetched.failed})`,
		`Fetch ${branch} into that checkout (git -C ${change.checkout} fetch --no-tags ${pushedTo} refs/heads/${branch}:refs/remotes/${pushedTo}/${branch}), or pass repo naming a checkout that has it, then ask again.`,
	);
}

/** The checkout's remotes, origin first where it has one. */
async function remotesOf(git: Git): Promise<string[]> {
	const listed = await git("remote");
	if (listed.code !== 0) return [];
	const names = listed.stdout.split("\n").filter((name) => name !== "");
	const others = names.filter((name) => name !== ORIGIN);
	return [
		...(names.includes(ORIGIN) ? [ORIGIN] : []),
		...others.slice(0, REMOTES_ASKED),
	];
}

/**
 * The branch `base` names, without a remote's name or `refs/heads/`
 * before it, or nothing for a commit's id or a name git takes for no
 * branch.
 */
async function branchNamed(
	git: Git,
	base: string,
	remotes: readonly string[],
): Promise<string | undefined> {
	const before = [
		"refs/heads/",
		...remotes.flatMap((name) => [`refs/remotes/${name}/`, `${name}/`]),
	].find((prefix) => base.startsWith(prefix));
	const branch = before === undefined ? base : base.slice(before.length);
	if (branch === "" || COMMIT_NAME.test(branch)) return undefined;
	const taken = await git("check-ref-format", `refs/heads/${branch}`);
	return taken.code === 0 ? branch : undefined;
}

/**
 * The remote `head` was pushed to: the first, origin before the others,
 * that tracks a branch of its name; else origin, where the gate reads
 * every branch as pushed; else the only remote there is.
 */
async function remoteOf(
	git: Git,
	head: string,
	remotes: readonly string[],
): Promise<string | undefined> {
	for (const remote of remotes) {
		if (await there(git, `refs/remotes/${remote}/${head}`)) return remote;
	}
	if (remotes.includes(ORIGIN)) return ORIGIN;
	return remotes.length === 1 ? remotes[0] : undefined;
}

/**
 * `branch` as each remote other than origin views it, where `head`
 * shares its history: a remote of another repository's, kept beside
 * this one, says nothing of this base. A head the checkout lacks is
 * asked of none.
 */
async function viewsOf(
	git: Git,
	branch: string,
	head: string | undefined,
	remotes: readonly string[],
): Promise<string[]> {
	const views: string[] = [];
	for (const remote of remotes) {
		const view = `${remote}/${branch}`;
		if (remote === ORIGIN || !(await there(git, view))) continue;
		const meets =
			head === undefined ||
			(await git("merge-base", "--end-of-options", view, head)).code === 0;
		if (meets) views.push(view);
	}
	return views;
}

/**
 * The commit `branch` is at on `remote`, fetched by that one name, or
 * why it couldn't be. No tags, no maintenance, no depth and nothing
 * written to config, as the trunk's own fetch is made; the commit is
 * read from what the fetch says it brought.
 */
async function fetchedBase(
	git: Git,
	fetch: Exec,
	change: RangeAsked,
	remote: string,
	branch: string,
): Promise<{ commit: string } | { failed: string }> {
	const ran = await fetch("git", [
		"-C",
		change.checkout,
		"-c",
		"gc.auto=0",
		"-c",
		"maintenance.auto=false",
		"fetch",
		"--no-tags",
		"--no-auto-maintenance",
		"--end-of-options",
		remote,
		`refs/heads/${branch}`,
	]);
	if (ran.code === EXIT_TIMED_OUT) {
		return { failed: `git fetch ran past ${TRUNK_FETCH_MS / MS_PER_SECOND} s` };
	}
	if (ran.code !== 0) {
		// Its first line names the cause; the rest is advice for a person.
		const said = ran.stderr.trim().split("\n")[0]?.trim() ?? "";
		return {
			failed: said.slice(0, FAILURE_SAID) || `git fetch exited ${ran.code}`,
		};
	}
	const brought = await git(
		"rev-parse",
		"--verify",
		"--quiet",
		"--end-of-options",
		"FETCH_HEAD^{commit}",
	);
	const commit = brought.stdout.trim();
	return brought.code === 0 && COMMIT_ID.test(commit)
		? { commit }
		: { failed: "git fetch brought no commit that can be read" };
}

/** A checkout that holds the head and no base: `why`, and its way on. */
function lacksBase(change: RangeAsked, why: string, way: string): Unread {
	return {
		unread: `${change.checkout} holds its head and not its base: ${why}`,
		way,
	};
}

/** A checkout that holds the base and no head, and its way on. */
function lacksHead(change: RangeAsked): Unread {
	const holds = `${change.checkout} holds its base and not its head`;
	if (change.headCommit !== undefined) {
		return {
			unread: `${holds}: the commit ${change.headCommit.slice(0, SHORT_SHA)} its host names for ${change.head} isn't there`,
			way: `Fetch ${change.head} into that checkout, or push it from there where its own ${change.head} is the newer, or pass repo naming a checkout that has it, then ask again.`,
		};
	}
	return {
		unread: `${holds}: it has no ${ORIGIN}/${change.head} and no ${change.head} of its own`,
		way: `Pass repo naming the checkout ${change.head} is in, or fetch it into that one, then ask again.`,
	};
}

/** A checkout that holds neither end, and its way on. */
function lacksBoth(change: RangeAsked): Unread {
	const head = change.headCommit?.slice(0, SHORT_SHA) ?? change.head;
	return {
		unread: `${change.checkout} holds neither end: no ${change.base} and no ${head} is there under a name it reads`,
		way: "Pass repo naming a checkout of this repository that has both, then ask again.",
	};
}
