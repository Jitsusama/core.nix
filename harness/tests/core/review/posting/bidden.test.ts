/**
 * What the person's bidding on a change, and their arrangement with
 * its author, mean for a post in their name: it goes, or it is held
 * and the session is told what to do instead.
 */

import { describe, expect, it } from "vitest";
import {
	arrangedBy,
	biddenBy,
} from "../../../../lib/core/review/posting/bidden.ts";
import type { Arrangement, Bidding } from "../../../../lib/mesh/biddings.ts";

const AT = Date.parse("2026-12-15T18:00:00.000Z");

const bidding = (mode: Bidding["mode"]): Bidding => ({
	change: "https://harbour.example/wren/oars/pull/12",
	mode,
	by: "press",
	surface: "launcher",
	at: AT,
});

const arrangement = (over: Partial<Arrangement> = {}): Arrangement => ({
	host: "harbour.example",
	author: "morgan",
	repository: "wren/oars",
	paths: [],
	mode: "post",
	by: "press",
	surface: "launcher",
	at: AT,
	...over,
});

const touching =
	(...paths: string[]) =>
	() =>
		Promise.resolve(paths);

describe("what a bidding means for a post", () => {
	it("says nothing where they bid a post of a draft they were not shown before it", () => {
		expect(biddenBy(bidding("post"), false)).toBeUndefined();
	});

	it("lets go the draft they were shown before they bid a post, and says which say let it", () => {
		expect(biddenBy(bidding("post"), true)).toEqual({
			says: "post",
			on: {
				by: "bidding",
				surface: "launcher",
				at: "2026-12-15T18:00:00.000Z",
			},
		});
	});

	it("holds it where they bid to be shown first, and tells the session to finish and show the review", () => {
		const held = biddenBy(bidding("show"), true);

		expect(held).toMatchObject({ says: "hold", since: AT });
		expect(held).toHaveProperty(
			"why",
			"The person bid at their launcher on 2026-12-15T18:00:00.000Z that a review of this change is shown to them before it is posted, and has not asked this session to post it since, so nothing is posted here yet. Finish the review whole and show it to them: review_draft's render shows a draft as a document. Say in your reply that it is held for them. It goes by this same call once they say so to this session themselves; ask them for no word.",
		);
	});

	it("says in a sentence why one they asked to see waits, for the row it is shown on", () => {
		expect(biddenBy(bidding("show"), false)).toHaveProperty(
			"waits",
			"The person bid at their launcher on 2026-12-15T18:00:00.000Z that a review of this change is shown to them before it is posted, and has not asked this session to post it since, so nothing is posted here yet.",
		);
	});

	it("holds it where they declined, shows it on no row, and never tells the session to ask them", () => {
		const held = biddenBy(bidding("decline"), true);

		expect(held).toMatchObject({ says: "hold", since: AT });
		expect(held).not.toHaveProperty("waits");
		expect(held).toHaveProperty(
			"why",
			"The person declined a post in their name on this change at their launcher on 2026-12-15T18:00:00.000Z, and has not asked this session since, naming the change, to post on it, so nothing is posted here: no verdict, finding, reply or reaction. Read it, and write for the person alone: review_draft's render shows a draft as a document. It is theirs to bid again; ask them for no word.",
		);
	});
});

describe("what an arrangement means for a post", () => {
	it("lets it go where it says post for the whole repository, reading no paths", async () => {
		const unread = () => Promise.reject(new Error("the paths were read"));

		expect(await arrangedBy(arrangement(), unread)).toEqual({
			says: "post",
			on: {
				by: "arrangement",
				surface: "launcher",
				at: "2026-12-15T18:00:00.000Z",
			},
		});
	});

	it("holds it where it says each review is shown first", async () => {
		const held = await arrangedBy(arrangement({ mode: "show" }), touching());

		expect(held).toMatchObject({ says: "hold", since: AT });
		expect(held?.says === "hold" && held.why).toMatch(
			/^What the person arranged at their launcher on 2026-12-15T18:00:00\.000Z for morgan's requests in wren\/oars is that each review is shown to them before it is posted, and they have not asked this session to post this one since, so nothing is posted here yet\. Finish the review whole /,
		);
		expect(held).toHaveProperty(
			"waits",
			expect.stringMatching(/^What the person arranged .* posted here yet\.$/),
		);
	});

	it("covers a change that stays inside its paths, by whole steps", async () => {
		const narrowed = arrangement({ paths: ["charts", "docs/tide"] });

		expect(
			await arrangedBy(narrowed, touching("charts/a.md", "docs/tide/b.md")),
		).toMatchObject({ says: "post" });
		expect(await arrangedBy(narrowed, touching("charts"))).toMatchObject({
			says: "post",
		});
	});

	it.each([
		["strays outside them", ["charts/a.md", "lib/pool.rb"]],
		["touches a folder that only begins as one of them", ["charts-old/a.md"]],
		["shows no paths to judge it by", []],
	])("says nothing of a change that %s", async (_what, touched) => {
		const narrowed = arrangement({ paths: ["charts"] });

		expect(await arrangedBy(narrowed, touching(...touched))).toBeUndefined();
	});
});
