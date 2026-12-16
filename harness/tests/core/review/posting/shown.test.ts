/**
 * A review as the person was shown it on a row: what a showing keeps
 * of a draft, which later draft it covers, and which showing a
 * session's log holds for a change.
 */

import { describe, expect, it } from "vitest";
import type { Marked } from "../../../../lib/core/review/posting/as-shown.ts";
import {
	covers,
	SHOWN_ENTRY,
	showingOf,
	shownIn,
} from "../../../../lib/core/review/posting/shown.ts";

const CHANGE = "https://harbour.example/wren/oars/pull/12";

const finding = (id: string, body: string) => ({ kind: "finding", id, body });

const draft = (over: Partial<Marked> = {}): Marked => ({
	id: "draft-1",
	items: [
		finding("1", "The pool leaks at the deep end."),
		finding("2", "The ladder is short a rung."),
	],
	verdict: "request-changes",
	summary: "Two things before it floats.",
	...over,
});

const shown = showingOf(CHANGE, draft());

describe("what a showing covers", () => {
	it("covers the draft it was made of", () => {
		expect(covers(shown, draft())).toBe(true);
	});

	it("covers what is left of it once part has landed", () => {
		const rest = draft({
			items: [finding("2", "The ladder is short a rung.")],
			verdict: undefined,
			summary: undefined,
		});

		expect(covers(shown, rest)).toBe(true);
		expect(covers(shown, draft({ items: [] }))).toBe(true);
	});

	it.each<[string, Partial<Marked>]>([
		[
			"holds an item written since",
			{ items: [...draft().items, finding("3", "And the tiles are loose.")] },
		],
		[
			"holds an item whose words changed",
			{ items: [finding("1", "The pool is fine.")] },
		],
		["says another verdict", { verdict: "approve" }],
		["says another summary", { summary: "Ship it." }],
	])("covers no draft that %s", (_what, over) => {
		expect(covers(shown, draft(over))).toBe(false);
	});

	it("covers no verdict where the draft shown had none", () => {
		const bare = showingOf(CHANGE, draft({ verdict: undefined }));

		expect(covers(bare, draft())).toBe(false);
	});
});

/** A showing as a session's log keeps one, written at `at`. */
const entry = (at: string, showing: unknown = shown) => ({
	type: "custom",
	customType: SHOWN_ENTRY,
	timestamp: at,
	data: showing,
});

const dated = (one: unknown) =>
	Date.parse((one as { timestamp: string }).timestamp);

describe("the showing a log holds for a change", () => {
	const earlier = entry("2026-12-15T18:00:00.000Z");
	const later = entry(
		"2026-12-15T19:00:00.000Z",
		showingOf(CHANGE, draft({ verdict: "approve" })),
	);

	it("is the newest one, with when it was written", () => {
		expect(shownIn([earlier, later], CHANGE, dated)).toEqual({
			showing: later.data,
			at: Date.parse("2026-12-15T19:00:00.000Z"),
		});
	});

	it("is the newest the caller counts, as one made before a press", () => {
		const before = Date.parse("2026-12-15T18:30:00.000Z");

		expect(
			shownIn([earlier, later], CHANGE, dated, (at) => at < before)?.showing,
		).toEqual(shown);
	});

	it("is none for another change, an entry of another kind, or one that reads as no showing", () => {
		const other = entry(
			"2026-12-15T18:00:00.000Z",
			showingOf("another", draft()),
		);
		const posted = { ...earlier, customType: "review-posted" };
		const torn = entry("2026-12-15T18:00:00.000Z", { change: CHANGE });

		expect(shownIn([other, posted, torn], CHANGE, dated)).toBeUndefined();
	});

	it("is none where its entry is dated by nothing", () => {
		expect(shownIn([earlier], CHANGE, () => undefined)).toBeUndefined();
	});
});
