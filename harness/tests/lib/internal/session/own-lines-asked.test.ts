/**
 * The lines that ask a cell what it is for: which shapes count, and
 * that the count of a span holds how many and to how many sessions,
 * of the lines typed or said from the launcher alone.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	keepOwnLine,
	type OwnLine,
} from "../../../../lib/internal/session/own-lines.ts";
import {
	asksWhatFor,
	countAsked,
} from "../../../../lib/internal/session/own-lines-asked.ts";

const ALPHA = "019a0000-0000-7000-8000-0000abcd1234";
const BRAVO = "019a0000-0000-7000-8000-0000dcba4321";

/** Noon on a Friday, UTC. */
const NOON = Date.UTC(2026, 11, 11, 12);
const MINUTE = 60_000;
const HOUR = 60 * MINUTE;

describe("a line that asks a cell what it is for", () => {
	it.each([
		"what is your purpose, and what is left to do?",
		"so, is your mission something that gets done, or do you stand?",
		"does this cell serve any purpose anymore?",
		"where are you at with this cell and its purpose?",
		"explain the purpose of this cell first",
		"what do you believe your role is as a cell",
		"focus on your actual purpose, has it been met yet?",
		"is that not supposed to be your mandate?",
		"you need no leave for this, it's why you exist",
		"do we have anything left for this cell, or is it sidetracked?",
	])("asks after its purpose: %s", (words) => {
		expect(asksWhatFor(words), words).toBe(true);
	});

	it.each([
		"give yourself a better quest title and so on",
		"please give this quest a better title",
		"give this cell a better name and quest details",
		"make sure we give this cell a good title and spirit",
	])("asks for its name: %s", (words) => {
		expect(asksWhatFor(words), words).toBe(true);
	});

	it.each([
		"is this the cell looking at the signing change?",
		"which cell is this",
		"what is this session for",
	])("asks which it is: %s", (words) => {
		expect(asksWhatFor(words), words).toBe(true);
	});

	it.each([
		"give the pull request a better title",
		"rebase onto main and run the gate",
		"what is the purpose of this function?",
		"is this the right branch?",
		"we have nothing left on the list",
	])("is not one: %s", (words) => {
		expect(asksWhatFor(words), words).toBe(false);
	});
});

describe("the lines of a span that ask", () => {
	let folder: string;
	beforeEach(() => {
		folder = join(mkdtempSync(join(tmpdir(), "own-lines-asked-")), "own-lines");
	});
	afterEach(() => {
		rmSync(join(folder, ".."), { recursive: true, force: true });
	});

	/** Keep a line said `at`, as the record's writer does. */
	function said(at: number, words: string, given: Partial<OwnLine> = {}): void {
		const why = keepOwnLine(
			folder,
			{ at, session: ALPHA, machine: "kestrel", words, how: "typed", ...given },
			"UTC",
		);
		expect(why, "the line was kept").toBeUndefined();
	}

	it("are counted with the sessions asked, beside every line typed", () => {
		said(NOON, "what is your purpose?");
		said(NOON + MINUTE, "give yourself a better quest title");
		said(NOON + 2 * MINUTE, "is this the cell on the gate?", {
			session: BRAVO,
			how: "outside",
		});
		said(NOON + 3 * MINUTE, "rebase and push");

		expect(countAsked(folder, NOON - HOUR, NOON + HOUR)).toEqual({
			asked: 3,
			askedOf: 2,
			said: 4,
			files: 1,
		});
	});

	it("leave out what a program or a session wrote, and what lies outside the span", () => {
		said(NOON, "what is your purpose?", { how: "start" });
		said(NOON, "what is your purpose?", { how: "look" });
		said(NOON, "what is your purpose?", { how: "skill" });
		said(NOON - 2 * HOUR, "what is your purpose?");
		said(NOON + 2 * HOUR, "what is your purpose?");

		expect(countAsked(folder, NOON - HOUR, NOON + HOUR)).toMatchObject({
			asked: 0,
			askedOf: 0,
			said: 0,
		});
	});

	it("give back no word of any line", () => {
		said(NOON, "what is your purpose, harbour master?");

		const counted = countAsked(folder, NOON - HOUR, NOON + HOUR);

		expect(JSON.stringify(counted)).not.toContain("harbour");
	});

	it("count nothing where the record was never kept", () => {
		expect(countAsked(folder, NOON - HOUR, NOON + HOUR)).toEqual({
			asked: 0,
			askedOf: 0,
			said: 0,
			files: 0,
		});
	});
});
