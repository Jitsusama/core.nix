/**
 * Which lines a plain pi read are the prompts its command line
 * started it with, as each reader counts them for itself.
 */

import { beforeEach, describe, expect, it } from "vitest";
import { runStarted } from "../../../../lib/internal/session/first-prompt.ts";
import { startsLine } from "../../../../lib/internal/session/start-line.ts";

const ONE = "test/start-line-one";
const OTHER = "test/start-line-other";

/** A line pi read at its terminal, idle. */
const typed = (text: string) => ({ source: "interactive" as const, text });

beforeEach(() => {
	// Kept for the process: each case begins as a pi just started.
	for (const kept of ["agentic-harness.pi/first-prompt", ONE, OTHER]) {
		delete (globalThis as Record<symbol, unknown>)[Symbol.for(kept)];
	}
});

describe("a line a plain pi read", () => {
	it("is the start's where it is the first idle line and the command line gave a prompt", () => {
		const argv = ["fix the build"];

		expect(startsLine(ONE, typed("fix the build"), argv), "the start's").toBe(
			true,
		);
		expect(startsLine(ONE, typed("fix the build"), argv), "once").toBe(false);
	});

	it("is the start's first whatever its words, since a file's text is joined to it", () => {
		expect(
			startsLine(ONE, typed("the file's text\nfix it"), ["@notes.md"]),
			"the start's, its words unread",
		).toBe(true);
	});

	it("is typed where the command line gave no prompt", () => {
		expect(
			startsLine(ONE, typed("hello"), ["--model", "one"]),
			"no prompt given, so typed",
		).toBe(false);
	});

	it("is the start's where it is a later prompt in its very words, until other words come", () => {
		const argv = ["first", "second", "third"];
		startsLine(ONE, typed("first"), argv);

		expect(startsLine(ONE, typed("second"), argv), "the next prompt").toBe(
			true,
		);
		expect(
			startsLine(ONE, typed("something else"), argv),
			"other words, so typed",
		).toBe(false);
		expect(startsLine(ONE, typed("third"), argv), "looked for no more").toBe(
			false,
		);
	});

	it("is typed where it was queued under a run, and leaves the start's still to come", () => {
		const argv = ["fix the build"];
		const queued = { ...typed("wait"), streamingBehavior: "steer" as const };

		expect(startsLine(ONE, queued, argv), "queued, so typed").toBe(false);
		expect(
			startsLine(ONE, typed("fix the build"), argv),
			"the start's still to come",
		).toBe(true);
	});

	it.each(["extension", "rpc"] as const)(
		"is none of the start's where it came from %s",
		(source) => {
			const argv = ["fix the build"];

			expect(
				startsLine(ONE, { source, text: "fix the build" }, argv),
				"not the person's line at all",
			).toBe(false);
			expect(
				startsLine(ONE, typed("fix the build"), argv),
				"still to come",
			).toBe(true);
		},
	);

	it("is counted by each reader for itself", () => {
		const argv = ["fix the build"];

		const read = (reader: string, text: string) =>
			startsLine(reader, typed(text), argv);

		expect(read(ONE, "fix the build"), "the start's to one").toBe(true);
		expect(read(OTHER, "fix the build"), "and to the other").toBe(true);
		expect(read(ONE, "next"), "typed to one").toBe(false);
		expect(read(OTHER, "next"), "and to the other").toBe(false);
	});

	it("is typed for a reader first asked once a run has started", () => {
		runStarted();

		expect(
			startsLine(ONE, typed("fix the build"), ["fix the build"]),
			"the start's prompt was read before it",
		).toBe(false);
	});
});
