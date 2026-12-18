/**
 * How many runs in a row a sweep was refused each tree for the one
 * reason, kept beside the sweep's lock, and the one line a run says of
 * the trees it was refused again.
 *
 * A tree its provider refuses is asked again by every run, and every
 * run logged its refusal as though it were new: on 18 December a cloud
 * machine's log named the same three trees, for the same three reasons,
 * at each quarter hour, and nothing said that any of them had been
 * refused before, or for how long. So each tree a run is refused is
 * counted with its reason, and a run refused it again for that reason
 * says so, in one line for all such trees, with the runs and the time
 * of the first; the log's line names each with its reason. A tree
 * refused for another reason counts from one, and a tree a whole run
 * was not refused is forgotten.
 *
 * A tree whose release left it standing whole is kept, not refused
 * (`releaseMarked`, in `sweep.ts`), and is counted here all the same,
 * told by the words that keep opens with: it is its provider's refusal
 * by the other word a release has for one (`tree-ended.ts`).
 *
 * The count is the line's alone. Nothing is taken, kept or judged by
 * it, so one that can't be read counts from one and one that can't be
 * written says nothing, and the run ends as it would have.
 */

import { randomBytes } from "node:crypto";
import {
	mkdirSync,
	readFileSync,
	renameSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import type { LeftTree, SweepOutcome } from "./sweep.ts";

/** The file beside the sweep's lock that keeps the count. */
export const REFUSED_AGAIN = "refused-again.json";

/**
 * What the keep of a tree its release left standing opens with, before
 * the release's own words.
 */
export const RELEASE_LEFT_STANDING = "its release left it standing";

/** The most trees a run's line names, the rest counted. */
const MOST_NAMED = 5;

/** What is kept of one tree refused. */
interface Refusal {
	/** Why, in the provider's words or the sweep's. */
	why: string;
	/** How many runs in a row it was refused for `why`. */
	runs: number;
	/** When the first of those runs was, in milliseconds since the epoch. */
	since: number;
}

/** A tree refused again, as the log's line names it. */
interface Again {
	path: string;
	runs: number;
	/** When the first of its runs was, as an ISO time. */
	since: string;
	why: string;
}

/** What a run says of the trees it was refused again. */
export interface RefusedAgain {
	/** The one line for its journal, where it was refused any again. */
	says?: string;
	/** What its log's line gains: each such tree, or nothing. */
	log: { refusedAgain?: Again[] };
}

/** What of a run's outcome the count reads. */
type Swept = Pick<SweepOutcome, "refused" | "kept"> &
	Partial<
		Pick<SweepOutcome, "skipped" | "stoodDownFor" | "endedLeft" | "othersLeft">
	>;

/**
 * Count the trees the run that ended `swept` at `now` was refused,
 * beside the lock in `dir`, and say which of them it was refused
 * before for the same reason. Never throws.
 */
export function refusedAgain(
	dir: string,
	swept: Swept,
	now: number,
): RefusedAgain {
	// A run that never had its turn asked of no tree, and counts none.
	if (swept.skipped !== undefined) return { log: {} };
	const file = join(dir, REFUSED_AGAIN);
	const before = read(file);
	const refused = refusedBy(swept);
	if (before.size === 0 && refused.length === 0) return { log: {} };
	// A run that didn't reach every tree says nothing of those it left.
	const counted = new Map(reachedAll(swept) ? [] : before);
	for (const { path, why } of refused) {
		const met = before.get(path);
		counted.set(
			path,
			met?.why === why
				? { ...met, runs: met.runs + 1 }
				: { why, runs: 1, since: now },
		);
	}
	if (!write(file, counted)) return { log: {} };
	const again = refused.flatMap(({ path }) => {
		const one = counted.get(path);
		return one === undefined || one.runs < 2
			? []
			: [{ path, ...one, since: new Date(one.since).toISOString() }];
	});
	return again.length === 0
		? { log: {} }
		: { says: lineOf(again), log: { refusedAgain: again } };
}

/**
 * The trees a run's provider refused it: those it logs as refused, and
 * those kept because a release left them standing.
 */
function refusedBy(swept: Swept): LeftTree[] {
	return [
		...swept.refused,
		...swept.kept.filter((tree) => tree.why.startsWith(RELEASE_LEFT_STANDING)),
	];
}

/**
 * Whether the run asked of every ended tree: not one that stood down
 * part way or stopped judging with trees left.
 */
function reachedAll(swept: Swept): boolean {
	return (
		swept.stoodDownFor === undefined &&
		swept.endedLeft === undefined &&
		swept.othersLeft === undefined
	);
}

/** The one line a run says of the trees it was refused `again`. */
function lineOf(again: readonly Again[]): string {
	const one = again.length === 1;
	const named = again
		.slice(0, MOST_NAMED)
		.map(
			({ path, runs, since }) =>
				`${onOneLine(path)} for ${runs} runs since ${since.slice(0, 16)}Z`,
		);
	const more = again.length - named.length;
	return [
		`was refused ${again.length} ${one ? "tree" : "trees"} for the reason it was refused ${one ? "it" : "them"} before: `,
		named.join(", "),
		more > 0 ? `, and ${more} more` : "",
		`; ${one ? "it" : "each"} is asked again every run, and sweep.log's refusedAgain says ${one ? "its" : "each"} reason and what frees the tree`,
	].join("");
}

/**
 * `path` with each control character as a question mark: a folder's
 * name is a sandboxed command's to choose, and a line break in one
 * would start a line of its own in the journal.
 */
function onOneLine(path: string): string {
	return [...path]
		.map((one) => (one < " " || one === "\u007f" ? "?" : one))
		.join("");
}

/** What `file` keeps, or nothing where it can't be read as a count. */
function read(file: string): Map<string, Refusal> {
	const kept = new Map<string, Refusal>();
	try {
		const parsed: unknown = JSON.parse(readFileSync(file, "utf8"));
		if (typeof parsed !== "object" || parsed === null) return kept;
		for (const [path, one] of Object.entries(parsed)) {
			if (isRefusal(one)) kept.set(path, one);
		}
	} catch {
		// No file yet, or one cut off as it was written: every tree
		// counts from one, which costs a run its line and nothing else.
	}
	return kept;
}

/** Whether `one` is a tree's count as this file keeps it. */
function isRefusal(one: unknown): one is Refusal {
	return (
		typeof one === "object" &&
		one !== null &&
		"why" in one &&
		typeof one.why === "string" &&
		"runs" in one &&
		typeof one.runs === "number" &&
		"since" in one &&
		typeof one.since === "number" &&
		Number.isFinite(one.since)
	);
}

/**
 * Keep `counted` in `file`, whole or not at all, taking the file away
 * where nothing is counted; whether that was done.
 */
function write(file: string, counted: ReadonlyMap<string, Refusal>): boolean {
	// A name of its own, so two sweeps' writes never share a part file.
	const next = `${file}.${randomBytes(4).toString("hex")}`;
	try {
		if (counted.size === 0) {
			rmSync(file, { force: true });
			return true;
		}
		// A machine's first sweep counts before anything made the folder.
		mkdirSync(dirname(file), { recursive: true });
		writeFileSync(next, JSON.stringify(Object.fromEntries(counted)));
		renameSync(next, file);
		return true;
	} catch {
		// A full disk or a folder gone: the count is lost, and a run
		// that says a number it couldn't keep would say it wrong next.
		rmSync(next, { force: true });
		return false;
	}
}
