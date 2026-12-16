/**
 * The one mark of a showing, and what a press that carries it lets
 * go: the draft of that mark, whatever the two machines' clocks say
 * of which came first.
 */

import { describe, expect, it } from "vitest";
import type { Marked } from "../../../../lib/core/review/posting/as-shown.ts";
import {
	pressLetsGo,
	SHOWN_ENTRY,
	showingMark,
	showingOf,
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

const approval = draft({ verdict: "approve" });

/** A showing of `one` as a session's log keeps it, written at `at`. */
const entry = (at: string, one: Marked = draft()) => ({
	type: "custom",
	customType: SHOWN_ENTRY,
	timestamp: at,
	data: showingOf(CHANGE, one),
});

const dated = (one: unknown) =>
	Date.parse((one as { timestamp: string }).timestamp);

const mark = (one: Marked = draft()) => showingMark(showingOf(CHANGE, one));

describe("the mark of a showing", () => {
	it("is sixty-four hex letters, as a node keeps one", () => {
		expect(mark()).toMatch(/^[0-9a-f]{64}$/);
	});

	it("is the same for the same items in another order", () => {
		expect(mark(draft({ items: [...draft().items].reverse() }))).toBe(mark());
	});

	it.each<[string, Marked]>([
		["another verdict", approval],
		["another summary", draft({ summary: "Ship it." })],
		["no verdict", draft({ verdict: undefined })],
		["one item fewer", draft({ items: [draft().items[0]] })],
		[
			"an item's words changed",
			draft({ items: [finding("1", "The pool is fine."), draft().items[1]] }),
		],
	])("is another's for a draft with %s", (_what, one) => {
		expect(mark(one)).not.toBe(mark());
	});

	it("is another's for the same draft of another change", () => {
		expect(showingMark(showingOf("another", draft()))).not.toBe(mark());
	});
});

describe("what a press that names its showing lets go", () => {
	const FIRST = "2026-12-15T18:00:00.000Z";
	const SECOND = "2026-12-15T18:02:00.000Z";
	const log = [entry(FIRST), entry(SECOND, approval)];
	// Said as a word, so a failure says which way the press went.
	const press = (
		pressed: string,
		named: string,
		one: Marked,
		branch: unknown[] = log,
	) =>
		pressLetsGo(branch, CHANGE, Date.parse(pressed), one, dated, named)
			? "goes"
			: "held";

	it("lets go the draft of its mark, though its clock reads before that was shown", () => {
		expect(press("2026-12-15T17:00:00.000Z", mark(), draft())).toBe("goes");
	});

	it("holds a draft shown since, though the press was made after that showing too", () => {
		const late = "2026-12-15T18:05:00.000Z";

		expect(press(late, mark(), approval)).toBe("held");
		expect(press(late, mark(approval), approval)).toBe("goes");
	});

	it("lets nothing go where the log holds no showing of its mark", () => {
		expect(press("2026-12-15T18:05:00.000Z", "0".repeat(64), draft())).toBe(
			"held",
		);
	});

	it("is spent as any press is, by what its publish left", () => {
		const pressed = "2026-12-15T18:05:00.000Z";
		const nothing = draft({
			items: [],
			verdict: undefined,
			summary: undefined,
		});
		const went = {
			type: "custom",
			customType: WENT_ENTRY,
			timestamp: "2026-12-15T18:06:00.000Z",
			data: {
				change: CHANGE,
				pressed: Date.parse(pressed),
				left: showingOf(CHANGE, nothing),
			},
		};

		expect(press(pressed, mark(), draft(), [...log, went])).toBe("held");
	});
});
