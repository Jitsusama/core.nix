/**
 * A review as the person was shown it on a row: what a showing keeps
 * of a draft, which draft a press made after it lets go, and which
 * showing a session's log holds for a change.
 */

import { describe, expect, it } from "vitest";
import type { Marked } from "../../../../lib/core/review/posting/as-shown.ts";
import {
	pressLetsGo,
	SHOWN_ENTRY,
	sameShowing,
	showingOf,
	shownIn,
	WENT_ENTRY,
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

/** A showing as a session's log keeps one, written at `at`. */
const entry = (at: string, showing: unknown = shown) => ({
	type: "custom",
	customType: SHOWN_ENTRY,
	timestamp: at,
	data: showing,
});

const dated = (one: unknown) =>
	Date.parse((one as { timestamp: string }).timestamp);

const SHOWN_AT = "2026-12-15T18:00:00.000Z";
const PRESSED = Date.parse("2026-12-15T18:05:00.000Z");

/** What a publish the press at `PRESSED` let go left, as a log keeps it. */
const went = (left: Marked, pressed = PRESSED) => ({
	type: "custom",
	customType: WENT_ENTRY,
	timestamp: "2026-12-15T18:06:00.000Z",
	data: { change: CHANGE, pressed, left: showingOf(CHANGE, left) },
});

/** The half of the draft a publish left unsent. */
const rest = draft({
	items: [finding("2", "The ladder is short a rung.")],
	verdict: undefined,
	summary: undefined,
});

const nothing = draft({ items: [], verdict: undefined, summary: undefined });

describe("what a press lets go", () => {
	const log = [entry(SHOWN_AT)];
	// Said as a word, so a failure says which way the press went.
	const press = (branch: unknown[], one: Marked, pressed = PRESSED) =>
		pressLetsGo(branch, CHANGE, pressed, one, dated) ? "goes" : "held";

	it("lets go the draft they were shown before it", () => {
		expect(press(log, draft())).toBe("goes");
	});

	it("lets the same items go in another order", () => {
		expect(press(log, draft({ items: [...draft().items].reverse() }))).toBe(
			"goes",
		);
	});

	it.each<[string, Marked]>([
		[
			"holds an item written since",
			draft({
				items: [...draft().items, finding("3", "And the tiles are loose.")],
			}),
		],
		[
			"holds an item whose words changed",
			draft({ items: [finding("1", "The pool is fine."), draft().items[1]] }),
		],
		["says another verdict", draft({ verdict: "approve" })],
		["says another summary", draft({ summary: "Ship it." })],
		["was cut down to its verdict alone", draft({ items: [] })],
		["was cut down to one of its remarks", rest],
		["lost its summary", draft({ summary: undefined })],
		["lost its verdict", draft({ verdict: undefined })],
	])("lets go no draft that %s", (_what, one) => {
		expect(press(log, one)).toBe("held");
	});

	it("lets nothing go that was shown only after it", () => {
		expect(press(log, draft(), Date.parse(SHOWN_AT) - 1)).toBe("held");
		expect(press([], draft())).toBe("held");
	});

	it("is held to the newest showing before it, not an older one", () => {
		const reshown = entry(
			"2026-12-15T18:02:00.000Z",
			showingOf(CHANGE, draft({ verdict: "approve" })),
		);

		expect(press([...log, reshown], draft())).toBe("held");
		expect(press([...log, reshown], draft({ verdict: "approve" }))).toBe(
			"goes",
		);
	});

	it("lets go what a publish it let go left, and not the whole again", () => {
		const half = [...log, went(rest)];

		expect(press(half, rest)).toBe("goes");
		expect(press(half, draft())).toBe("held");
	});

	it("is spent once a publish it let go left nothing", () => {
		const whole = [...log, went(nothing)];

		expect(press(whole, draft())).toBe("held");
		expect(press(whole, nothing)).toBe("held");
		expect(press(whole, draft({ items: [] }))).toBe("held");
	});

	it("is not spent by what another press let go", () => {
		expect(press([...log, went(nothing, PRESSED - 1)], draft())).toBe("goes");
	});

	it("lets go no draft with nothing in it", () => {
		const empty = [entry(SHOWN_AT, showingOf(CHANGE, nothing))];

		expect(press(empty, nothing)).toBe("held");
	});
});

describe("whether two showings are of the same review", () => {
	it("says so of one draft shown twice", () => {
		expect(
			sameShowing(shown, { ...showingOf(CHANGE, draft()) }),
			"one draft shown twice is one showing",
		).toBe(true);
	});

	it("says not of another change's, though the draft is the same", () => {
		expect(
			sameShowing(shown, showingOf("another", draft())),
			"another change's showing is another showing",
		).toBe(false);
	});
});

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

	it("is the newest of any change where none is named", () => {
		const other = entry(
			"2026-12-15T20:00:00.000Z",
			showingOf("another", draft()),
		);

		expect(shownIn([earlier, other], undefined, dated)?.showing.change).toBe(
			"another",
		);
	});

	it("keeps the press a showing was made again for", () => {
		const again = entry("2026-12-15T21:00:00.000Z", {
			...shown,
			after: PRESSED,
		});

		expect(shownIn([again], CHANGE, dated)?.showing.after).toBe(PRESSED);
	});

	it("is none where its entry is dated by nothing", () => {
		expect(shownIn([earlier], CHANGE, () => undefined)).toBeUndefined();
	});
});
