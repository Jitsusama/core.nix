/**
 * Where the own-council gate reads the two ends of a change's range in
 * a checkout, and what it says of an end the checkout lacks.
 *
 * The gate read a base as origin has it, else by its name, and said of
 * every range it couldn't read "Push the branch, or pass repo naming a
 * checkout that has it". On one cloud machine that refused a proposal
 * five times in five sessions in a day, each with its branch pushed:
 * the tree, cut from a large repository, held no main and no origin/main, only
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
 * 4. the one the remote the head was pushed to views or a prefetch
 *    keeps of it, where that is not origin: the base as the change's
 *    own remote has it;
 * 5. the one other remote's, as the work tool judges a tree's trunk
 *    (`trunk-judged.ts`) and a proposal names its base
 *    (`offer-checkout.ts`): two of them name no one base.
 *
 * A name past the second stands in for the one given, so it is read
 * only where the head shares its history: a remote of another
 * repository's, kept beside this one, says nothing of this base. A
 * base named under a remote other than origin is read under no other
 * name, since that would be another remote's branch than the one
 * asked for. A stand-in can be behind the remote's own, as a local
 * branch nobody pulls can, and a range read from one holds trunk's
 * commits above it; they are told from the change's own as in every
 * range, by the branch's reflog and what a merge brought in.
 *
 * Where none is there, the remote the head was pushed to is asked
 * which commit the base is at, and where the checkout lacks that
 * commit it is fetched, by that one branch. Both follow the `work`
 * section's rule for the checkout (`fetch-rule-config.ts`), running
 * behind the turn it names, and each is stopped by its caller's
 * clock. The fetch asks for no depth and writes no setting, no
 * FETCH_HEAD and no ref past the tracking ref a remote's own refspec
 * keeps, so a tree that tracks no branch of that remote's is left
 * tracking none. The base is read at the commit the remote said, never
 * at what a fetch left behind, which another fetch in the same tree
 * could have written. Nothing is asked of a remote where the checkout
 * lacks the head, since a folder that holds neither end may be another
 * repository's.
 *
 * A range still unread is said by the end the checkout lacks, the
 * checkout first, and with the way on for that end.
 */

import { EXIT_TIMED_OUT, type Exec } from "../../lib/core/exec/index.ts";
import { TRUNK_FETCH_MS } from "../../lib/core/review/upstream-base.ts";
import { configuredFetchRule } from "../../lib/core/work/fetch-rule-config.ts";
import {
	behindThrough,
	type FetchRules,
} from "../../lib/core/work/fetch-rules.ts";
import { trunkFetchExec } from "./commands.ts";

/** The remote a branch is read as pushed to, where nothing says another. */
const ORIGIN = "origin";

/** How many remotes other than origin are asked for a view of the base. */
const REMOTES_ASKED = 8;

/** A commit's id whole, as a remote says it. */
const COMMIT_ID = /^[0-9a-f]{40}$/;

/** A name that is a commit's id, whole or short, and no branch's. */
const COMMIT_NAME = /^[0-9a-f]{7,40}$/;

/** A word a shell reads as itself, so a command holding it can be said. */
const PLAIN_WORD = /^[\w./-]+$/;

/** How much of a commit id a session reads. */
const SHORT_SHA = 12;

/** Seconds in a millisecond count, for saying how long a remote was asked. */
const MS_PER_SECOND = 1000;

/** The most of git's own words about a failure that is said. */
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
 * where the base is not there. `fetch` asks the remote for a base no
 * name has, and should stop each command after `TRUNK_FETCH_MS`;
 * `rules` says how the checkout's fetches are made.
 */
export async function rangeEnds(
	exec: Exec,
	change: RangeAsked,
	fetch: Exec = trunkFetchExec,
	rules: FetchRules = configuredFetchRule,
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
	const read = await baseElsewhere(git, change, held ? head : undefined, {
		fetch,
		rules,
	});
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
 * Whether `name` is a commit in the checkout whose history `head`
 * shares; a head the checkout lacks is asked of none.
 */
async function standsIn(
	git: Git,
	name: string,
	head: string | undefined,
): Promise<boolean> {
	if (!(await there(git, name))) return false;
	if (head === undefined) return true;
	const meets = await git("merge-base", "--end-of-options", name, head);
	return meets.code === 0;
}

/** How a remote is asked for a base: the exec, and the checkout's rule. */
interface Asking {
	readonly fetch: Exec;
	readonly rules: FetchRules;
}

/**
 * The base by a name past origin's and its own, else asked of the
 * remote where the checkout holds `head`, else what is said of a
 * checkout that holds the head and no base.
 */
async function baseElsewhere(
	git: Git,
	change: RangeAsked,
	head: string | undefined,
	asking: Asking,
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
			: [
					`${pushedTo}/${branch}`,
					`refs/prefetch/remotes/${pushedTo}/${branch}`,
				]),
	];
	for (const name of kept) if (await standsIn(git, name, head)) return name;
	const others: string[] = [];
	for (const remote of remotes) {
		const view = `${remote}/${branch}`;
		if (remote !== ORIGIN && (await standsIn(git, view, head)))
			others.push(view);
	}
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
	const asked = await askedOf(git, asking, change, pushedTo, branch);
	if ("commit" in asked && (await standsIn(git, asked.commit, head)))
		return asked.commit;
	const failed =
		"failed" in asked
			? asked.failed
			: `its ${branch} shares no history with the head`;
	const words = [change.checkout, pushedTo, branch];
	const command = words.every((word) => PLAIN_WORD.test(word))
		? ` (git -C ${change.checkout} fetch --no-tags ${pushedTo} refs/heads/${branch}:refs/remotes/${pushedTo}/${branch})`
		: ` from ${pushedTo}`;
	return lacksBase(
		change,
		`${names}, and fetching ${branch} from ${pushedTo} failed (${failed})`,
		`Fetch ${branch} into that checkout${command}, or pass repo naming a checkout that has it, then ask again.`,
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
 * The branch `base` names, without origin's name or `refs/heads/`
 * before it, or nothing for a commit's id, a name under another
 * remote or one git takes for no branch.
 */
async function branchNamed(
	git: Git,
	base: string,
	remotes: readonly string[],
): Promise<string | undefined> {
	const anothers = remotes.some(
		(name) =>
			name !== ORIGIN &&
			[`${name}/`, `refs/remotes/${name}/`].some((to) => base.startsWith(to)),
	);
	if (anothers) return undefined;
	const before = ["refs/heads/", `refs/remotes/${ORIGIN}/`, `${ORIGIN}/`].find(
		(prefix) => base.startsWith(prefix),
	);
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
 * The commit `branch` is at on `remote`, as the remote says, fetched by
 * that one branch where the checkout lacks it; or why it couldn't be.
 * No tags, no maintenance, no depth, no FETCH_HEAD and nothing written
 * to config, and each command behind the turn the checkout's rule
 * names, where it names one.
 */
async function askedOf(
	git: Git,
	{ fetch, rules }: Asking,
	change: RangeAsked,
	remote: string,
	branch: string,
): Promise<{ commit: string } | { failed: string }> {
	const folder = await git(
		"rev-parse",
		"--path-format=absolute",
		"--git-common-dir",
	);
	const rule =
		folder.code === 0 ? await rules(folder.stdout.trim()) : undefined;
	const through = rule?.through;
	const remotely = (...args: string[]) => {
		const words = ["-C", change.checkout, ...args];
		return through === undefined
			? fetch("git", words)
			: fetch("bash", behindThrough(through, "git", words));
	};
	const ref = `refs/heads/${branch}`;
	const listed = await remotely("ls-remote", "--end-of-options", remote, ref);
	if (listed.code !== 0) return { failed: failureOf(listed, "git ls-remote") };
	const commit = listed.stdout
		.split("\n")
		.map((line) => line.split("\t"))
		.find(([id, name]) => name === ref && COMMIT_ID.test(id ?? ""))?.[0];
	if (commit === undefined) return { failed: `${remote} has no ${branch}` };
	if (await there(git, commit)) return { commit };
	const ran = await remotely(
		"-c",
		"gc.auto=0",
		"-c",
		"maintenance.auto=false",
		"fetch",
		"--no-tags",
		"--no-auto-maintenance",
		"--no-write-fetch-head",
		"--end-of-options",
		remote,
		ref,
	);
	if (ran.code !== 0) return { failed: failureOf(ran, "git fetch") };
	return (await there(git, commit))
		? { commit }
		: { failed: "git fetch brought no commit that can be read" };
}

/** Why `what` failed: that it ran past its clock, or git's first line. */
function failureOf(ran: Awaited<ReturnType<Exec>>, what: string): string {
	if (ran.code === EXIT_TIMED_OUT) {
		return `${what} ran past ${TRUNK_FETCH_MS / MS_PER_SECOND} s`;
	}
	// Its first line names the cause; the rest is advice for a person.
	const said = ran.stderr.trim().split("\n")[0]?.trim() ?? "";
	return said.slice(0, FAILURE_SAID) || `${what} exited ${ran.code}`;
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
