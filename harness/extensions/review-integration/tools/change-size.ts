/**
 * How big a change is, measured rather than claimed, for the PR
 * format's depth: a change of enough changed lines may go deeper inside
 * its sections, and the writer's word for that is never taken.
 *
 * A proposal has no change yet, so its size is the checkout's diff from
 * where its base and head part. An edit has one, and its size is what
 * the backend reports, on the change or, where the change leaves it
 * out as Delta's does, from the provider's own count. Either can fail
 * to say, and then the size is unknown with the reason, which the
 * refusal passes on, rather than a guess that would read as "too
 * small".
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import {
	type DiffModel,
	outweighs,
	parseUnifiedDiff,
	type Size,
	sizeOf,
	sizeSaid,
} from "../../../lib/core/review/diff.ts";
import type { Change, ChangesFacet } from "../../../lib/core/review/index.ts";
import type { ChangeSize } from "../../../lib/core/sections/shape.ts";

const INSERTIONS = /(\d+) insertions?\(\+\)/;
const DELETIONS = /(\d+) deletions?\(-\)/;

/** Changed lines from one line of `git diff --shortstat`, 0 for no output. */
function linesOf(shortstat: string): number {
	const added = Number(INSERTIONS.exec(shortstat)?.[1] ?? 0);
	const deleted = Number(DELETIONS.exec(shortstat)?.[1] ?? 0);
	return added + deleted;
}

/**
 * The lines a head changes from where it parts with its base, in the
 * checkout at `cwd`. Each base is tried in turn, so a trunk can be read
 * from its remote-tracking branch first, which is what the change will
 * be compared against once it is up, and from the local branch when
 * there is no remote one.
 */
export async function checkoutSize(
	host: Pick<ExtensionAPI, "exec">,
	cwd: string,
	bases: readonly string[],
	head: string,
): Promise<ChangeSize> {
	for (const base of bases) {
		try {
			const result = await host.exec("git", [
				"-C",
				cwd,
				"diff",
				"--shortstat",
				`${base}...${head}`,
			]);
			if (result.code === 0) return { lines: linesOf(result.stdout) };
		} catch {
			// No git here, or the ref is missing. The next base may still
			// answer, and the last says why none could.
		}
	}
	return {
		unknown: `git could not compare ${bases.join(" or ")} with ${head} in this checkout`,
	};
}

/**
 * The lines a hosted change touches, as its backend reports them: on
 * the change, or else from the changes facet's own count.
 */
export async function hostedSize(
	change: Change,
	provider: string,
	changes?: Pick<ChangesFacet, "size">,
): Promise<ChangeSize> {
	const said = linesSaid(change);
	if (said !== undefined) return { lines: said };
	if (changes?.size) {
		try {
			const counted = linesSaid(await changes.size(change.ref));
			if (counted !== undefined) return { lines: counted };
		} catch (error) {
			return {
				unknown: `the ${provider} provider could not count the lines this change touches: ${error instanceof Error ? error.message : String(error)}`,
			};
		}
	}
	return {
		unknown: `the ${provider} provider does not report how many lines this change touches`,
	};
}

/**
 * The line a change's size is said in by what its lines are, from its
 * diff as `read` gives it, parsed or as git's text; or that it went
 * unread and why, since a size left out reads as one too small to say.
 */
export async function sizeLine(
	read: () => Promise<DiffModel | string>,
): Promise<string> {
	const size = await sizeFrom(read);
	return typeof size === "string" ? size : `size: ${sizeSaid(size)}`;
}

/** A change's size from its diff, or the line saying it went unread. */
async function sizeFrom(
	read: () => Promise<DiffModel | string>,
): Promise<Size | string> {
	try {
		const diff = await read();
		return sizeOf(typeof diff === "string" ? parseUnifiedDiff(diff) : diff);
	} catch (error) {
		const why = error instanceof Error ? error.message : String(error);
		// Its first line: the rest is a remedy for one who asked for the diff.
		return `size not read: ${why.split("\n")[0]}`;
	}
}

/** Where a writer's why is kept: the change's own remarks. */
export interface WhyKept {
	/** The commit the change's head stands at, when its host says. */
	readonly head: () => Promise<string | undefined>;
	/** What the change's remarks say, each whole. */
	readonly remarks: () => Promise<readonly string[]>;
	/** The writer's why, when this call gave one. */
	readonly why?: string;
}

/** What marking a change ready reads of its size. */
export interface ReadySize {
	/** The line its size is said in. */
	readonly line: string;
	/** What its writer is asked before it is marked, when asked. */
	readonly asks?: string;
	/** The remark that keeps the writer's why on the change. */
	readonly keeps?: string;
}

/**
 * A change's size as it is marked ready, and what that asks. Where its
 * tests, comments and documents outweigh its program (`outweighs`),
 * its writer says why in one line, and the why is kept on the change
 * as a remark that opens with the head's commit: so it is asked once
 * for a head, and anybody reading the change reads it. A change whose
 * host keeps no remarks (`kept` left out) is asked nothing, since a
 * why said nowhere helps nobody, as is one whose diff went unread.
 * A head or remarks its host can't read fail the call as its host
 * said it, rather than ask for a why that may stand already.
 */
export async function readySize(
	read: () => Promise<DiffModel | string>,
	kept?: WhyKept,
): Promise<ReadySize> {
	const size = await sizeFrom(read);
	if (typeof size === "string") return { line: size };
	const said = sizeSaid(size);
	const line = `size: ${said}`;
	if (kept === undefined || !outweighs(size)) return { line };
	const head = await kept.head();
	const opens = `Size at ${head?.slice(0, 7) ?? "its head"}: `;
	const why = kept.why?.trim();
	if (why) return { line, keeps: `${opens}${said}. Why: ${why}` };
	const remarks = await kept.remarks();
	if (remarks.some((remark) => remark.startsWith(opens))) return { line };
	return {
		line,
		asks: `${said}. Say in one line, as comment, why its tests, comments and documents must outweigh its program so, which is kept on the change; or cut them down first: a row in a standing table over a new test.`,
	};
}

/** Added and deleted lines together, when both are said. */
function linesSaid(
	size: Pick<Change, "additions" | "deletions">,
): number | undefined {
	return size.additions === undefined || size.deletions === undefined
		? undefined
		: size.additions + size.deletions;
}
