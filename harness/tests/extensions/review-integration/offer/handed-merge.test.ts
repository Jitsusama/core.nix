/**
 * The line a writer leaves under a change's description for whoever
 * merges it: where it sits, what it leaves as it was, and that the
 * gate a description is held to lets it stand.
 *
 * The tool's own part, that a handed merge merges nothing and keeps
 * the line with the session, is in merging-is-letting-go.test.ts.
 */

import { describe, expect, it } from "vitest";
import { withHandedBlock } from "../../../../extensions/review-integration/tools/offer-handed.ts";
import { revised } from "../../../../extensions/review-integration/tools/sections.ts";
import { proposalComplaint } from "../../../../lib/core/review/conventions.ts";
import {
	composePrBody,
	readPrFields,
} from "../../../../lib/core/sections/index.ts";

const BLOCK = "> Landing line: Panels now cover what they're drawn over.";

const SECTIONS = {
	tldr: "Merging with a short commit id now works the first time.",
	problem: "Merging failed 23 times in two months on a short commit id.",
	solution:
		"Merge expands a short id to the full one before it asks, because the host wants the full one.",
	validation: "A test sends a short id and checks the full one arrives.",
};

describe("a description that carries a landing's line", () => {
	it("holds it under the TL;DR, the four sections as they were", () => {
		const body = withHandedBlock(composePrBody(SECTIONS), BLOCK);

		expect(readPrFields(body)).toEqual({ fields: SECTIONS, context: [BLOCK] });
	});

	it("keeps a stack note beside it", () => {
		const note = "> [!NOTE]\n> Second of three.";

		const body = withHandedBlock(composePrBody(SECTIONS, [note]), BLOCK);

		expect(readPrFields(body).context).toEqual([note, BLOCK]);
	});

	it("holds one line, the newest, however often it is handed", () => {
		const once = withHandedBlock(
			composePrBody(SECTIONS),
			"> Landing line: An earlier line.\n>\n> Landing kind: interest",
		);

		expect(readPrFields(withHandedBlock(once, BLOCK)).context).toEqual([BLOCK]);
	});

	// A TL;DR a few words short of the most the gate lets through: with
	// the block's words counted as its own it would be refused.
	it("passes the gate a description is held to, the line no part of its TL;DR", () => {
		const tldr = `${Array.from({ length: 47 }, () => "words").join(" ")}.`;
		const inline = `${tldr.slice(0, -1)} ${BLOCK.slice(2).replace(/[:.']/g, "")}.`;

		const body = withHandedBlock(composePrBody({ ...SECTIONS, tldr }), BLOCK);

		expect(proposalComplaint(undefined, body)).toBeUndefined();
		expect(
			proposalComplaint(
				undefined,
				composePrBody({ ...SECTIONS, tldr: inline }),
			),
			"the same words written into the TL;DR",
		).toBeDefined();
	});

	it("keeps the line through a later edit of one section", () => {
		const body = withHandedBlock(composePrBody(SECTIONS), BLOCK);

		const next = revised(body, { problem: "It failed 24 times, not 23." });

		expect("body" in next && readPrFields(next.body).context).toEqual([BLOCK]);
	});

	// Written anew from its four sections, such a description would lose
	// what stands outside them, with nothing shown of the loss.
	it("keeps every line of a description that holds more than its four sections", () => {
		const more = `Read this first.\n\n${composePrBody(SECTIONS)}\n### Rollout\n\n\nBy hand.\n`;

		const once = withHandedBlock(more, "> Landing line: An earlier line.");
		const twice = withHandedBlock(once, BLOCK);

		expect(once).toBe(`${more}\n> Landing line: An earlier line.\n`);
		expect(twice).toBe(`${more}\n${BLOCK}\n`);
	});

	it("goes at the end of a description in another shape, in place of an earlier one", () => {
		const plain = "It did not cover the panel.\n";

		const once = withHandedBlock(plain, "> Landing line: An earlier line.");

		expect(withHandedBlock(once, BLOCK)).toBe(
			`It did not cover the panel.\n\n${BLOCK}\n`,
		);
	});
});
