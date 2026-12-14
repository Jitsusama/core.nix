/**
 * A draft as the person was shown it. Their word to post is held to
 * its words; the head of its change is kept beside them and voids
 * nothing, since on 11 December two approvals waited for "post both"
 * to be typed three times with not a word of them changed.
 */

import { describe, expect, it } from "vitest";
import { asItStands } from "../../../../lib/core/review/posting/as-shown.ts";

const DRAFT = {
	id: "draft-1",
	items: [{ kind: "finding", body: "This sinks where it is deep." }],
	verdict: "approve" as const,
	summary: "Fine in the shallow end.",
};

describe("a draft as it stands", () => {
	it("has the same mark whatever head its change is at", () => {
		expect(asItStands(DRAFT, "abc1234").mark).toBe(
			asItStands(DRAFT, "def5678").mark,
		);
		expect(asItStands(DRAFT).mark).toBe(asItStands(DRAFT, "abc1234").mark);
	});

	it.each([
		["a remark", { items: [...DRAFT.items, { kind: "finding", body: "x" }] }],
		["its verdict", { verdict: "comment" as const }],
		["its summary", { summary: "Sinks." }],
	])("has another mark once %s differs", (_what, other) => {
		expect(asItStands({ ...DRAFT, ...other }, "abc1234").mark).not.toBe(
			asItStands(DRAFT, "abc1234").mark,
		);
	});

	it("keeps its verdict, and the head it was read at beside the mark", () => {
		expect(asItStands(DRAFT, "abc1234")).toMatchObject({
			id: "draft-1",
			verdict: "approve",
			head: "abc1234",
		});
		expect(asItStands(DRAFT)).not.toHaveProperty("head");
	});
});
