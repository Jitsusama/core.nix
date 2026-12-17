/**
 * How big a change is, measured rather than claimed, for the PR
 * format's depth: a change of enough changed lines may go deeper inside
 * its sections, and the writer's word for that is never taken.
 *
 * A proposal has no change yet, so its size is the checkout's diff from
 * where its base and head part. An edit has one, and its size is what
 * the backend reports, on the change or, where the change leaves it
 * out as one host's does, from the provider's own count. Either can fail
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
import type {
	BoundTarget,
	Change,
	ChangeRef,
	ChangesFacet,
} from "../../../lib/core/review/index.ts";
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
}

/**
 * Where the why of `change` is kept on `bound`'s host: its remarks,
 * where the host keeps any. `head` is its head's commit where the
 * caller already holds it, as the answer to a propose may.
 */
export function whyKeptOn(
	bound: BoundTarget,
	change: ChangeRef,
	head?: string,
): WhyKept | undefined {
	const remarks = bound.provider.conversation;
	return (
		remarks && {
			head: async () =>
				head ?? (await bound.provider.changes?.fetch(change))?.headCommit,
			remarks: async () =>
				(await remarks.messages(change)).map((said) => said.body),
		}
	);
}

/** What marking a change ready reads of its size. */
export interface ReadySize {
	/** The line its size is said in. */
	readonly line: string;
	/** What its writer is asked before it is marked, when asked. */
	readonly asks?: string;
	/** How the remark that answers it opens, when asked. */
	readonly opens?: string;
}

/**
 * A change's size as it is marked ready, and what that asks. Where its
 * tests, comments and documents outweigh its program (`outweighs`),
 * its writer says why first, as a remark on the change that opens
 * with the head's commit: so it is asked once for a head, anybody
 * reading the change reads it, and it goes out as any remark does,
 * under a remark's own holds. This only reads: the call that marks
 * it ready gives the why, and `offer-ready.ts` says it.
 *
 * A change whose host keeps no remarks (`kept` left out) or names no
 * head is asked nothing, since a why tied to nothing helps nobody,
 * as is one whose diff went unread. A head or remarks its host can't
 * read fail the call as its host said it.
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
	if (head === undefined) return { line };
	const opens = `Size at ${head.slice(0, 7)}: `;
	const remarks = await kept.remarks();
	if (remarks.some((remark) => remark.startsWith(opens))) return { line };
	return {
		line,
		opens,
		asks: `${said}. Mark it ready again with comment set to one line of why its tests, comments and documents must outweigh its program so (review_offer ready), which is said on the change as a remark opening "${opens}"; or cut them down first: a row in a standing table over a new test.`,
	};
}

/** What a draft is told of its size as it goes up. */
export interface DraftSize {
	/** The line its size is said in. */
	readonly line: string;
	/** What marking it ready will ask of its writer, when it will. */
	readonly ahead?: string;
}

/**
 * A draft's size as it goes up, and what marking it ready will ask of
 * it, by the judge ready uses ({@link readySize}): five refusals in
 * three sessions in a day on one machine were ready asking for a
 * why nothing had said was wanted. It names no head, since the head
 * moves before ready and ready fills it in. The change is up by now, so a
 * head or remarks its host can't read leave its size said and nothing
 * asked, rather than failing a proposal that went through.
 */
export async function draftSize(
	read: () => Promise<DiffModel | string>,
	kept?: WhyKept,
): Promise<DraftSize> {
	let sized: ReadySize;
	try {
		sized = await readySize(read, kept);
	} catch {
		// Its host couldn't say the head or the remarks. Ready asks them
		// again and says so there; here only the size is owed.
		return { line: await sizeLine(read) };
	}
	if (sized.opens === undefined) return { line: sized.line };
	return {
		line: sized.line,
		ahead:
			"Marking it ready at this size asks why: give comment on that call (review_offer ready), one line of why its tests, comments and documents need to outweigh its program, which is said on the change as a remark at its head then; or cut them down first.",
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
