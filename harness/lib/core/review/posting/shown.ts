/**
 * A review as the person was shown it on a row, which their press to
 * post is held to.
 *
 * A bidding names a change and nothing else, and stands thirty days,
 * so a press read by its change alone would let every later review of
 * that change go. A press is their say on the review the row showed
 * them. So the harness keeps what it showed, in the session's log as
 * it lays the row, and a bidding that says post lets a draft go only
 * where it is the very draft the newest showing before the press
 * showed: the same items, verdict and summary, none added and none
 * taken away. On 16 December our own council found that a draft cut
 * down after the press still went, so one shown with five remarks
 * could post its verdict alone.
 *
 * A press is spent by what it let go. Each publish it lets go keeps
 * what was left of the draft once it ended ({@link WENT_ENTRY}), and
 * the press then lets go that remainder and nothing else: the rest of
 * a review that landed in part still goes, and once nothing is left
 * the press lets nothing more go, however long the bidding stands.
 *
 * Which showing a press was made on is said by the press itself where
 * it can be: a row's choices carry one mark of what the row shows
 * ({@link showingMark}), their node keeps it with the bidding, and
 * the press then lets go the draft of that mark and no other. A
 * bidding that carries none, from a launcher or a node before the
 * mark, is read by its time: the newest showing before it, which is
 * two machines' clocks.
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

/** The session-log entry that keeps what a press's publish left. */
export const WENT_ENTRY = "review-went";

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
 * One mark of the whole of `shown`, which a press on its row carries
 * to the person's node and back: sixty-four hex letters that change
 * with its change, any item, its verdict or its summary, and not
 * with the order of its items.
 */
export function showingMark(shown: Showing): string {
	return markOf([
		shown.change,
		[...shown.items].sort(),
		shown.verdict ?? null,
		shown.summary,
	]);
}

/** Whether `one` and `other` show the same review, item for item. */
export function sameShowing(one: Showing, other: Showing): boolean {
	const held = new Set(one.items);
	return (
		one.change === other.change &&
		one.items.length === other.items.length &&
		other.items.every((item) => held.has(item)) &&
		one.verdict === other.verdict &&
		one.summary === other.summary
	);
}

/** Whether `shown` holds anything a publish would send. */
function sends(shown: Showing): boolean {
	return (
		shown.items.length > 0 ||
		shown.verdict !== undefined ||
		shown.summary !== markOf("")
	);
}

/**
 * A showing as the log keeps it: `after` is the press it was shown
 * again for, where it was, so that one press shows a review again
 * once and no more.
 */
export type KeptShowing = Showing & { readonly after?: number };

/** What a publish a press let go left of its draft, as the log keeps it. */
export interface Went {
	readonly change: string;
	/** The press, by the instant its bidding was made. */
	readonly pressed: number;
	/** The draft as it stood once the publish ended. */
	readonly left: Showing;
}

/** Whether `data` is a showing as a log keeps one. */
function isShowing(data: unknown): data is KeptShowing {
	return (
		isRecord(data) &&
		typeof data.change === "string" &&
		Array.isArray(data.items) &&
		data.items.every((item) => typeof item === "string") &&
		(data.verdict === undefined || typeof data.verdict === "string") &&
		typeof data.summary === "string" &&
		(data.after === undefined || typeof data.after === "number")
	);
}

/** The custom entries of `type` the log `branch` holds, newest first. */
function* kept(branch: readonly unknown[], type: string): Generator<unknown> {
	for (let place = branch.length - 1; place >= 0; place -= 1) {
		const entry = branch[place];
		if (
			isRecord(entry) &&
			entry.type === "custom" &&
			entry.customType === type
		) {
			yield entry;
		}
	}
}

/**
 * The newest showing of `change`, or of any change where none is
 * named, that the log `branch` holds and `counts` takes, each read
 * with the time its entry was written by `writtenAt`; nothing where
 * it holds none, or none dated.
 */
export function shownIn(
	branch: readonly unknown[],
	change: string | undefined,
	writtenAt: (entry: unknown) => number | undefined,
	counts: (at: number) => boolean = () => true,
): { readonly showing: KeptShowing; readonly at: number } | undefined {
	for (const entry of kept(branch, SHOWN_ENTRY)) {
		if (!isRecord(entry) || !isShowing(entry.data)) continue;
		if (change !== undefined && entry.data.change !== change) continue;
		const at = writtenAt(entry);
		if (at !== undefined && counts(at)) return { showing: entry.data, at };
	}
	return undefined;
}

/** The newest showing of `change` the log `branch` holds whose mark is `mark`. */
function markedIn(
	branch: readonly unknown[],
	change: string,
	mark: string,
): Showing | undefined {
	for (const entry of kept(branch, SHOWN_ENTRY)) {
		if (!isRecord(entry) || !isShowing(entry.data)) continue;
		if (entry.data.change !== change) continue;
		if (showingMark(entry.data) === mark) return entry.data;
	}
	return undefined;
}

/** What the newest publish the press made at `pressed` let go left. */
function leftBy(
	branch: readonly unknown[],
	change: string,
	pressed: number,
): Showing | undefined {
	for (const entry of kept(branch, WENT_ENTRY)) {
		const data = isRecord(entry) ? entry.data : undefined;
		if (
			isRecord(data) &&
			data.change === change &&
			data.pressed === pressed &&
			isShowing(data.left)
		) {
			return data.left;
		}
	}
	return undefined;
}

/**
 * Whether a press made at `pressed` lets `draft`, a review of
 * `change`, go, by what the log `branch` keeps: it is the draft the
 * press was made on, or, once a publish went by that press, what
 * that publish left; and it sends something. The draft it was made
 * on is the showing of `mark` where the press carries one, and the
 * newest showing before the press where it carries none.
 */
export function pressLetsGo(
	branch: readonly unknown[],
	change: string,
	pressed: number,
	draft: Marked,
	writtenAt: (entry: unknown) => number | undefined,
	mark?: string,
): boolean {
	const shown =
		mark === undefined
			? shownIn(branch, change, writtenAt, (at) => at < pressed)?.showing
			: markedIn(branch, change, mark);
	if (shown === undefined) return false;
	const owed = leftBy(branch, change, pressed) ?? shown;
	return sends(owed) && sameShowing(owed, showingOf(change, draft));
}
