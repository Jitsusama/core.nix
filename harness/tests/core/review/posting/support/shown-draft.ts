/**
 * The draft the showing tests show: one review of one change, with
 * two findings, a verdict and a summary, and how a log's entry is
 * dated.
 */

import type { Marked } from "../../../../../lib/core/review/posting/as-shown.ts";

/** The change the draft reviews, spelled as a bidding on it is. */
export const CHANGE = "https://harbour.example/wren/oars/pull/12";

/** A finding of the draft, by its `id` and its words. */
export const finding = (id: string, body: string) => ({
	kind: "finding",
	id,
	body,
});

/** The draft, with `over` laid over it. */
export const draft = (over: Partial<Marked> = {}): Marked => ({
	id: "draft-1",
	items: [
		finding("1", "The pool leaks at the deep end."),
		finding("2", "The ladder is short a rung."),
	],
	verdict: "request-changes",
	summary: "Two things before it floats.",
	...over,
});

/** When a session-log entry was written, by its timestamp. */
export const dated = (one: unknown) =>
	Date.parse((one as { timestamp: string }).timestamp);
