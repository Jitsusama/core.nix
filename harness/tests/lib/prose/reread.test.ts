/**
 * The ask to read a finished reply again: what it says, and which
 * replies are long enough to earn it.
 */

import { describe, expect, it } from "vitest";
import {
	earnsReread,
	REREAD_MIN_WORDS,
	replacesDraft,
	rereadNote,
} from "../../../lib/prose/reread.ts";

/** The words that were measured, with the reader's name left open. */
const MEASURED =
	"[The harness asks, no person wrote this] " +
	"Before this reaches <reader>, read your draft as they will: " +
	"they have seen none of your work and read it once. " +
	"Find each place where they would have to stop and work out what " +
	"you mean, a name they have not been given, or a point that " +
	"depends on something said later. " +
	"Then write the reply again, whole, with those places mended. " +
	"Where the draft closes on a line that opens `Needs you:`, `Done:`, " +
	"`Blocked:` or `Waiting:`, close on that line as it stands, with the " +
	"lines under it. " +
	"Send only the new reply.";

describe("the ask's words", () => {
	it("are the ones measured, naming the reader given and nobody else", () => {
		expect(rereadNote("Ada")).toBe(MEASURED.replaceAll("<reader>", "Ada"));
		expect(rereadNote("Grace Hopper")).toBe(
			MEASURED.replaceAll("<reader>", "Grace Hopper"),
		);
	});
});

/** A reply of `count` words. */
const words = (count: number) =>
	Array.from({ length: count }, (_, n) => `w${n}`).join("  \n");

describe("a reply that earns a second reading", () => {
	it("is one of the fewest words or more, however they are spaced", () => {
		expect(
			earnsReread(words(REREAD_MIN_WORDS)),
			"a reply of the fewest words earns it",
		).toBe(true);
	});

	it("is not one a word short, nor an empty one", () => {
		expect(
			earnsReread(words(REREAD_MIN_WORDS - 1)),
			"a reply a word short earns it",
		).toBe(false);
		expect(earnsReread("  \n "), "an empty reply earns it").toBe(false);
	});
});

describe("a second reply that takes its draft's place", () => {
	it("is one of half the draft's words or more", () => {
		expect(
			replacesDraft(words(100), words(50)),
			"a second reply of half the draft's words takes its place",
		).toBe(true);
		expect(
			replacesDraft(words(100), words(140)),
			"a longer second reply takes its draft's place",
		).toBe(true);
	});

	it("is not one under half the draft's words", () => {
		expect(
			replacesDraft(words(100), words(49)),
			"a second reply under half the draft's words takes its place",
		).toBe(false);
	});
});
