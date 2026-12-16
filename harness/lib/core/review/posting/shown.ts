/**
 * A review as the person was shown it on a row, which their press to
 * post is held to.
 *
 * A bidding names a change and nothing else, and stands thirty days,
 * so a press read by its change alone would let every later review of
 * that change go. A press is their say on the review the row showed
 * them. So the harness keeps what it showed, in the session's log as
 * it lays the row, and a bidding that says post lets a draft go only
 * where a showing made before the press holds every item the draft
 * holds now, with its verdict and summary as they were. The rest of a
 * review that landed in part still goes; an item written after the
 * press does not, and is shown again.
 *
 * Nothing is held to the change's head, which its author moves: a
 * draft held to one read as changed with not a word of it different
 * (lib/core/review/posting/as-shown.ts).
 */

import { createHash } from "node:crypto";
import { isRecord } from "../../../internal/record.ts";
import type { Marked } from "./as-shown.ts";

/** The session-log entry a showing is kept under. */
export const SHOWN_ENTRY = "review-shown";

/** What the person was shown of one change's review. */
export interface Showing {
	/** The change, spelled as a bidding on it is. */
	readonly change: string;
	/** A mark of each item the draft held. */
	readonly items: readonly string[];
	/** The verdict it would post, where it had one. */
	readonly verdict?: string;
	/** A mark of its summary; of no words where it had none. */
	readonly summary: string;
}

/** A mark of `value` that changes with any part of it. */
function markOf(value: unknown): string {
	return createHash("sha256").update(JSON.stringify(value)).digest("hex");
}

/** What `draft` shows of a review of `change`, as it stands. */
export function showingOf(change: string, draft: Marked): Showing {
	return {
		change,
		items: draft.items.map(markOf),
		...(draft.verdict === undefined ? {} : { verdict: draft.verdict }),
		summary: markOf(draft.summary ?? ""),
	};
}

/**
 * Whether `draft` is `shown` or what is left of it: every item it
 * holds was shown, and it says no verdict or summary but the one
 * shown. A draft with nothing left to send is covered, and sends
 * nothing.
 */
export function covers(shown: Showing, draft: Marked): boolean {
	const now = showingOf(shown.change, draft);
	const held = new Set(shown.items);
	return (
		now.items.every((item) => held.has(item)) &&
		(now.verdict === undefined || now.verdict === shown.verdict) &&
		((draft.summary ?? "") === "" || now.summary === shown.summary)
	);
}

/** Whether `data` is a showing as a log keeps one. */
function isShowing(data: unknown): data is Showing {
	return (
		isRecord(data) &&
		typeof data.change === "string" &&
		Array.isArray(data.items) &&
		data.items.every((item) => typeof item === "string") &&
		(data.verdict === undefined || typeof data.verdict === "string") &&
		typeof data.summary === "string"
	);
}

/**
 * The newest showing of `change` the log `branch` holds that
 * `counts` takes, each read with the time its entry was written by
 * `writtenAt`; nothing where it holds none, or none dated.
 */
export function shownIn(
	branch: readonly unknown[],
	change: string,
	writtenAt: (entry: unknown) => number | undefined,
	counts: (at: number) => boolean = () => true,
): { readonly showing: Showing; readonly at: number } | undefined {
	for (let place = branch.length - 1; place >= 0; place -= 1) {
		const entry = branch[place];
		if (
			!isRecord(entry) ||
			entry.type !== "custom" ||
			entry.customType !== SHOWN_ENTRY ||
			!isShowing(entry.data) ||
			entry.data.change !== change
		) {
			continue;
		}
		const at = writtenAt(entry);
		if (at !== undefined && counts(at)) return { showing: entry.data, at };
	}
	return undefined;
}
