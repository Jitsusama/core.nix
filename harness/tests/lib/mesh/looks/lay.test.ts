/**
 * A look names the lay it is: a short mark made where it is laid
 * anew, so an answer kept for one look can't be handed to a later one
 * that reads the same. Laid again in place it keeps what it had, a
 * mark or none, and a look laid before looks carried one has none for
 * as long as it stands.
 */

import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { askFrom } from "../../../../lib/internal/session/wants.ts";
import { pointAt, withdrawLook } from "../../../../lib/mesh/looks/looks.ts";

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "looks-lay-"));
});
afterEach(() => rmSync(dir, { recursive: true, force: true }));

const who = { session: "S1", address: "85PKB2", quest: "QEST-1" };

/** A look that asks whether to merge a change. */
const merge = {
	kind: "page" as const,
	target: "https://example.test/tour",
	title: "The tour",
	why: "It is ready.",
	ask: "Merge it?",
	choices: ["Merge It", "Leave It"],
};

const FIRST = new Date("2026-12-17T09:00:00.000Z");
const LATER = new Date("2026-12-17T09:05:00.000Z");

describe("the lay a look names", () => {
	it("differs for two looks in the same words at one target, the second laid after the first ended", () => {
		const first = pointAt(dir, merge, who, FIRST);
		withdrawLook(dir, who, merge.kind, merge.target, FIRST);

		const second = pointAt(dir, merge, who, LATER);

		expect(first.lay).toMatch(/^[0-9a-f]{12}$/);
		expect(second.lay).toMatch(/^[0-9a-f]{12}$/);
		expect(second.lay).not.toBe(first.lay);
	});

	it("is kept by a look laid again in place, whatever its words become", () => {
		const first = pointAt(dir, merge, who, FIRST);

		const again = pointAt(dir, { ...merge, title: "Said better" }, who, LATER);

		expect(again.id).toBe(first.id);
		expect(again.lay).toBe(first.lay);
	});

	it("stays unsaid on a look laid before looks carried one, laid again in place", () => {
		const first = pointAt(dir, merge, who, FIRST);
		const file = join(dir, `${first.id}.json`);
		const { lay: _, ...older } = JSON.parse(readFileSync(file, "utf8"));
		writeFileSync(file, JSON.stringify(older));

		const again = pointAt(dir, { ...merge, title: "Said better" }, who, LATER);

		expect("lay" in again, "a look that had none gained a lay").toBe(false);
	});
});

describe("an ask read from outside", () => {
	it.each([
		["twelve hex", "0123456789ab", "0123456789ab"],
		["a longer word", "0123456789abcdef", undefined],
		["other letters", "0123456789xy", undefined],
		["a number", 12, undefined],
	])("lets its lay through only as %s", (_what, lay, read) => {
		expect(askFrom({ choices: [], lay })?.lay).toBe(read);
	});
});
