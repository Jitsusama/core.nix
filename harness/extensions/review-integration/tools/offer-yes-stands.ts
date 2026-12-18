/**
 * A gate's yes that already stands on the head at its host.
 *
 * A repository's gate may write its yes where the host shows it, as a
 * commit status on the head, and the host may refuse a merge without
 * that status. The harness then runs the gate only to earn it. On
 * 17 December a worker machine's gate program was older than the one
 * its repository's own branch builds and refused in half a second,
 * twice, a head that already held its yes from a run on another
 * machine; its writer could not merge its own head. So a repository
 * says which status its gate's yes is written as, in a file beside
 * the gate's:
 *
 *   .pi/merge-gate-yes.json   { "status": "merge-net/ready", "minutes": 2 }
 *
 * and `review_offer merge` reads the head's statuses on the host
 * before it runs the gate. A yes found standing goes on to the merge,
 * where the host judges as ever, and the answer says the gate was not
 * run again here. The file is its own, not a key of the gate's file,
 * because a harness that reads no such key refuses every merge of a
 * gate file that holds one.
 *
 * A yes stands only where all of this holds, and anything else runs
 * the gate as before, with why said ahead of a refusal:
 *
 * - The newest status of that name on the head, by its whole name, is
 *   a success. A later no stands over an earlier yes.
 * - It was written no more than the repository's minutes ago: a bound
 *   that ends a keeping, after which the gate is asked again.
 * - Its words name the base it was said with, as `with main at` and
 *   twelve characters of a commit, for a change bound for main. A
 *   status that says no such thing is no yes here.
 * - That commit is where the base stands on origin now, or an
 *   ancestor of it, and the base has moved no path since then that
 *   the change moves. The gate weighed the head against the base it
 *   names, so a base that has moved a file of the change's since is a
 *   pair nothing weighed. This reads paths alone, not what a moved
 *   neighbour means to the change: the minutes are the cover for that.
 * - Where the change moves a path the repository names as weighed
 *   against the whole tree, that commit is where the base stands on
 *   origin now, and nothing less. On 18 December a change lowered a
 *   held count to main's own figure; two merges after its yes added
 *   repeated lines in files it never touched, the yes was taken a
 *   minute old, and main failed the count for six minutes. So the
 *   file may hold a third key:
 *
 *     "wholeTree": ["counts/held.txt", "rules/"]
 *
 *   paths whose checks weigh the whole tree, so a change that moves
 *   one keeps a yes only for the very base it was said with. Each is a
 *   path from the repository's top, a file or a folder with all under
 *   it, and no pattern. A session from before the key reads a file
 *   that holds it as no yes at all, and runs the gate at every merge.
 *
 * The file is read as the gate's is (../repo-gate.ts): from the commit of
 * origin's own branch the gate was read at, so never in a sandboxed
 * session, and never where a machine's config names the gate. What
 * the checkout is asked of the base and the head is asked of git's
 * own objects. A checkout that doesn't hold where the base stands on
 * origin now fetches the base first, since a base that moves every
 * minute is one no checkout holds for long; where that fetch fails,
 * or a commit is still lacking, the gate runs instead.
 *
 * A base that moves while the gate itself reads the head is weighed
 * the same way (`movedUnder`, asked by offer-gate-reads.ts): core's
 * main took a merge every minute that day and refused a head three
 * times in nine minutes that no landing had touched. There a move
 * that couldn't be read is refused, and one that moved a path of the
 * change's, or any path under a change that moves a path weighed
 * against the whole tree, has the gate read the head again: neither
 * is told to rebase, which costs the head its gate.
 *
 * Whoever holds the host's token can write the status by hand, as
 * they could merge by hand: the host holds the gate, and this spares
 * a second run of it, no more.
 */

import type { CommitStatus } from "../../../lib/core/review/index.ts";
import { isRecord } from "../../../lib/internal/record.ts";
import { count } from "../../../lib/ui/count.ts";
import { type GateRun, quoted, type RunGate } from "../merge-gate.ts";
import {
	ended,
	heldAt,
	type OriginsOwn,
	READ_MS,
	stopped,
} from "../repo-gate.ts";

/** Where a repository says which status its gate's yes is written as. */
export const REPO_YES_FILE = ".pi/merge-gate-yes.json";

/** The longest a repository may let a yes stand, in minutes. */
const MOST_YES_MINUTES = 60;

/** Milliseconds in a minute. */
const MINUTE_MS = 60_000;

/**
 * How far ahead of this machine's clock a status's time may be and
 * still be read: two clocks disagree by seconds, and past this the
 * yes's age can't be told.
 */
const AHEAD_MS = MINUTE_MS;

/** How many characters of a commit a sentence names it by. */
const SHORT = 12;

/** The most of a status's own words that are said back. */
const MOST_WORDS = 300;

/** The keys the file may hold. */
const YES_KEYS = new Set(["status", "minutes", "wholeTree"]);

/** What a repository says of its gate's yes. */
interface YesNamed {
	readonly status: string;
	readonly minutes: number;
	/** The paths it names as weighed against the whole tree, no slash ending one. */
	readonly whole: readonly string[];
}

/** What a merge is asked of a yes on its head. */
export interface YesAsked {
	/** The commit of origin's own branch the gate was read at. */
	readonly own: OriginsOwn;
	/** The gate's command, as the answer names it. */
	readonly command: string;
	/** The head, by its whole name. */
	readonly head: string;
	/** The base the change lands on, and where it stands on origin now. */
	readonly base: { readonly name: string; readonly at: string };
	/** The host, as a sentence names it. */
	readonly host: string;
	/** The host's read of a commit's statuses, where it has one. */
	readonly statuses: ((commit: string) => Promise<CommitStatus[]>) | undefined;
	readonly run: RunGate;
	/** This machine's clock, in milliseconds. */
	readonly now?: () => number;
}

/** A change and its base as it stands on origin now, for `movedUnder`. */
export interface BaseMoved {
	/** The checkout whose objects are asked. */
	readonly cwd: string;
	readonly head: string;
	readonly base: { readonly name: string; readonly at: string };
	readonly run: RunGate;
	/** What the base's earlier commit is, said after the base's name. */
	readonly was: string;
	/** The paths the repository names as weighed against the whole tree. */
	readonly whole: readonly string[];
}

/**
 * Why a base's move can't be passed: it `moved` under the change, by
 * a path of the change's or by no longer holding where it was; it
 * moved at all, and the change moves a path `weighed` against the
 * whole tree; or whether it did went `unread`.
 */
export interface Unpassed {
	readonly kind: "moved" | "weighed" | "unread";
	readonly why: string;
}

/** Whether the gate's yes stands on the head at its host. */
export type Standing =
	/** The repository names no status, so nothing was read. */
	| { readonly kind: "unnamed" }
	/** It stands: what the merge's answer says of it. */
	| { readonly kind: "stands"; readonly said: string }
	/**
	 * It doesn't, or that couldn't be told: why. `whole` is the paths
	 * the repository names as weighed against the whole tree, where
	 * its file was read, and `weighed` is set where the yes stood but
	 * for one of them, which a gate that then passes says too.
	 */
	| {
			readonly kind: "not";
			readonly why: string;
			readonly whole: readonly string[];
			readonly weighed?: true;
	  };

/** A commit as a sentence names it. */
function short(commit: string): string {
	return commit.slice(0, SHORT);
}

/** A status's own words as a sentence quotes them: one line, bounded. */
function words(status: CommitStatus): string {
	return JSON.stringify((status.description ?? "").slice(0, MOST_WORDS));
}

/**
 * Whether `named` is a path from a repository's top: words between
 * slashes, none of them empty or a step up or in place, with at most
 * one slash ending it.
 */
function fromTheTop(named: unknown): named is string {
	if (typeof named !== "string") return false;
	const steps = named.replace(/\/$/, "").split("/");
	return steps.every((step) => step !== "" && step !== "." && step !== "..");
}

/** Whether the repository names `path`, or a folder over it, in `whole`. */
function weighedWhole(path: string, whole: readonly string[]): boolean {
	return whole.some((named) => path === named || path.startsWith(`${named}/`));
}

/**
 * What `text` says of a gate's yes, or why it says none that can be
 * read; `where` is how that is said.
 */
function yesNamed(text: string, where: string): YesNamed | string {
	let named: unknown;
	try {
		named = JSON.parse(text);
	} catch {
		return `${where} isn't JSON`;
	}
	const stray = isRecord(named)
		? Object.keys(named).filter((key) => !YES_KEYS.has(key))
		: [];
	const status = isRecord(named) ? named.status : undefined;
	const minutes = isRecord(named) ? named.minutes : undefined;
	const whole = (isRecord(named) ? named.wholeTree : undefined) ?? [];
	if (
		typeof status !== "string" ||
		status.trim() === "" ||
		typeof minutes !== "number" ||
		!Number.isInteger(minutes) ||
		minutes < 1 ||
		minutes > MOST_YES_MINUTES ||
		!Array.isArray(whole) ||
		!whole.every(fromTheTop) ||
		stray.length > 0
	) {
		return `${where} should be { "status": ..., "minutes": ... } and may hold "wholeTree" beside them, with status the name of the commit status the gate's yes is written as, minutes a whole number from 1 to ${MOST_YES_MINUTES} and wholeTree a list of paths from the repository's top, each a file or a folder with all under it`;
	}
	return {
		status: status.trim(),
		minutes,
		whole: whole.map((path) => path.replace(/\/$/, "")),
	};
}

/** A minute as a sentence says it, from the host's own time. */
function minuteOf(written: number): string {
	return `${new Date(written).toISOString().slice(0, 16)}Z`;
}

/** How long before now a yes was written, in whole minutes. */
function ago(age: number): string {
	const minutes = Math.floor(age / MINUTE_MS);
	if (minutes < 1) return "under a minute before";
	return `${count(minutes, "minute")} before`;
}

/** The paths a `git diff --name-only -z` listed. */
function pathsOf(listed: string): string[] {
	return listed.split("\0").filter((path) => path !== "");
}

/**
 * Whether the gate's yes already stands on the head at its host, as
 * the file's header says one does.
 */
export async function standingYes(asked: YesAsked): Promise<Standing> {
	const { own, head, base, run } = asked;
	// None until the file is read: a no before then names none.
	let whole: readonly string[] = [];
	const not = (why: string): Standing => ({ kind: "not", why, whole });
	const where = `${REPO_YES_FILE} on ${own.tracking}`;
	const held = await heldAt(own, REPO_YES_FILE, run);
	if (held.kind === "absent") return { kind: "unnamed" };
	if (held.kind === "unread") return not(`${held.what} ${held.how}`);
	if (held.kind === "no-file") return not(`${where} is no file`);
	const named = yesNamed(held.text, where);
	if (typeof named === "string") return not(named);
	const { status, minutes } = named;
	whole = named.whole;
	const on = `on ${short(head)}`;

	if (asked.statuses === undefined) {
		return not(`${asked.host} reads no commit's statuses`);
	}
	let statuses: CommitStatus[];
	try {
		statuses = await asked.statuses(head);
	} catch (error) {
		return not(
			`the statuses ${on} couldn't be read: ${error instanceof Error ? error.message : String(error)}`,
		);
	}
	// The host lists them newest first, so the first of the name is the
	// one that stands over the others.
	const newest = statuses.find((one) => one.context === status);
	if (newest === undefined) {
		return not(`the host holds no status "${status}" ${on}`);
	}
	const the = `the newest status "${status}" ${on}`;
	if (newest.state !== "success") {
		return not(`${the} is ${newest.state || "no state"}, not success`);
	}
	const written = Date.parse(newest.at ?? "");
	const age = (asked.now ?? Date.now)() - written;
	if (!Number.isFinite(age) || age < -AHEAD_MS) {
		return not(
			`${the} says no time it was written that this machine's clock can hold it to`,
		);
	}
	if (age > minutes * MINUTE_MS) {
		return not(
			`${the} was written at ${minuteOf(written)}, more than the ${count(minutes, "minute")} ago a yes stands for`,
		);
	}
	const saidWith = new RegExp(
		`\\bwith ${base.name.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")} at ([0-9a-f]{${SHORT}})\\b`,
	).exec(newest.description ?? "")?.[1];
	if (saidWith === undefined) {
		return not(
			`${the} doesn't say the ${base.name} it was said with, as "with ${base.name} at" and ${SHORT} characters of its commit: ${words(newest)}`,
		);
	}
	const stands = `Its merge gate \`${asked.command}\` was not run again here: the gate's yes already stood ${on} at its host, as the status "${status}" written at ${minuteOf(written)}, ${ago(Math.max(age, 0))}: ${words(newest)}.`;
	if (base.at.startsWith(saidWith)) {
		return {
			kind: "stands",
			said: `${stands} Origin's ${base.name} still stands at ${saidWith}.`,
		};
	}

	const moved = await movedUnder(
		{ cwd: own.cwd, head, base, run, was: "the yes was said with", whole },
		saidWith,
	);
	if (moved?.kind === "weighed") {
		return { kind: "not", why: moved.why, whole, weighed: true };
	}
	if (moved !== undefined) return not(moved.why);
	return {
		kind: "stands",
		said: `${stands} Origin's ${base.name}, now at ${short(base.at)}, holds ${saidWith} and has moved no path since that the change moves.`,
	};
}

/**
 * Why a yes said with the base at `saidWith` can't stand now the base
 * has moved on origin, or nothing where it can: the base it named is
 * an ancestor of where the base stands now, and the base has moved no
 * path since that the change moves, and no path at all where the
 * change moves one of `whole`. Asked of the checkout's own
 * objects, the base fetched from origin first where the checkout
 * doesn't hold where it stands now. A gate that read the head while
 * the base moved from `saidWith` asks the same.
 */
export async function movedUnder(
	moved: BaseMoved,
	saidWith: string,
): Promise<Unpassed | undefined> {
	const { cwd, head, base, run } = moved;
	const from = `${short(saidWith)}, the ${base.name} ${moved.was}`;
	// Told to fetch nothing by itself: a clone that keeps only part of
	// its history would otherwise pull what it lacks over the machine's line.
	const git = (args: string) =>
		run(`git --no-lazy-fetch ${args}`, cwd, READ_MS);
	const holds = (commit: string) =>
		git(`cat-file -e ${quoted(`${commit}^{commit}`)}`);
	const unread = (why: string): Unpassed => ({ kind: "unread", why });
	const under = (why: string): Unpassed => ({ kind: "moved", why });
	const failed = (what: string, ran: GateRun) =>
		unread(`reading ${what} in ${cwd} ${ended(ran)}`);
	const lacks = (what: string) =>
		unread(`the checkout at ${cwd} doesn't hold ${what}`);

	// The one fetch: the base alone, whole, as the checkout's own
	// settings fetch it, where what is held can't say how it moved.
	const now = await holds(base.at);
	if (stopped(now)) return failed(short(base.at), now);
	if (now.code !== 0) {
		const fetched = await run(
			`git fetch --quiet origin ${quoted(`refs/heads/${base.name}`)}`,
			cwd,
			READ_MS,
		);
		if (stopped(fetched) || fetched.code !== 0) {
			return unread(
				`fetching ${base.name} from origin in ${cwd} ${ended(fetched)}`,
			);
		}
	}

	const resolved = await git(
		`rev-parse --verify --quiet ${quoted(`${saidWith}^{commit}`)}`,
	);
	if (stopped(resolved)) return failed(short(saidWith), resolved);
	const said = resolved.stdout.trim();
	if (resolved.code !== 0 || said === "") return lacks(from);
	for (const [commit, what] of [
		[base.at, `${short(base.at)}, where ${base.name} stands on origin now`],
		[head, `the head ${short(head)}`],
	] as const) {
		const there = await holds(commit);
		if (stopped(there)) return failed(short(commit), there);
		if (there.code !== 0) return lacks(what);
	}

	const within = await git(
		`merge-base --is-ancestor ${quoted(said)} ${quoted(base.at)}`,
	);
	if (stopped(within) || within.code > 1) {
		return failed(`whether ${short(saidWith)} is in ${short(base.at)}`, within);
	}
	if (within.code === 1) {
		return under(
			`${from}, is no ancestor of ${short(base.at)}, where ${base.name} stands on origin now`,
		);
	}

	// Each path whole, a moved file's old place too, so a rename on
	// either side is two paths and not one git paired up.
	const names = "diff --name-only --no-renames -z";
	const since = await git(`${names} ${quoted(said)} ${quoted(base.at)}`);
	if (stopped(since) || since.code !== 0) {
		return failed(
			`what ${base.name} has moved since ${short(saidWith)}`,
			since,
		);
	}
	const moves = await git(`${names} ${quoted(`${base.at}...${head}`)}`);
	if (stopped(moves) || moves.code !== 0) {
		return failed(`what ${short(head)} moves`, moves);
	}
	const changed = new Set(pathsOf(moves.stdout));
	const theirs = pathsOf(since.stdout);
	const both = theirs.filter((path) => changed.has(path));
	/** That the base has moved `paths`, the first named and the rest counted. */
	const hasMoved = ([first, ...rest]: string[]) =>
		`${base.name} has moved ${first}${rest.length === 0 ? "" : ` and ${rest.length} more`} since ${from}`;
	if (both.length > 0) {
		return under(
			`${hasMoved(both)}, and the change moves ${both.length === 1 ? "it" : "them"} too`,
		);
	}
	// A tree the base left as it was is the one the head was weighed with.
	if (theirs.length === 0) return undefined;
	const weighed = [...changed].find((path) => weighedWhole(path, moved.whole));
	if (weighed === undefined) return undefined;
	return {
		kind: "weighed",
		why: `the change moves ${weighed}, which ${REPO_YES_FILE} names as weighed against the whole tree, and ${hasMoved(theirs)}`,
	};
}

/**
 * What a refusal of the gate opens with, where a yes was looked for
 * on the host and not taken, for `why`.
 */
export function yesNotTaken(why: string): string {
	return `The gate's yes was not taken from the host (${why}), so the gate ran here.`;
}
