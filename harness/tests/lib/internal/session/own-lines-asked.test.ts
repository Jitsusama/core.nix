/**
 * The lines that ask a cell what it is for: which shapes count, and
 * that the count of a span holds how many and to how many sessions,
 * of the lines typed or said from the launcher alone.
 */

import { mkdtempSync, readdirSync, rmSync, symlinkSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { steerText } from "../../../../extensions/mesh-workflow/steer.ts";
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
		"do you have any more work to do towards the aim of this cell's hypha?",
		"so there is no more work left under your quest?",
	])("asks after its purpose: %s", (words) => {
		expect(asksWhatFor(words), words).toBe(true);
	});

	it.each([
		"give yourself a better quest title and so on",
		"please give this quest a better title",
		"give this cell a better name and quest details",
		"make sure we give this cell a good title and spirit",
		"we need a clearer name for this session",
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
		"is there any more work on the pull request?",
		"no more work on that branch, then read this session log",
		"read that script and tell me its purpose",
		"does the laptop still import its role?",
		"was your revert on purpose?",
		"use your general-purpose agent for it",
		"what's the role of a session cookie here",
		"is this the one that fails on main?",
		"is this the session log you meant?",
		"give the PR a better title, then end the session",
		"give your change a better title",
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

	/** `words` as the harness hands a busy session a line from the launcher. */
	const outside = (words: string) =>
		steerText(
			{ text: words, from: "person", file: "steer.json" },
			{ busy: true },
		);

	it("are counted with the sessions asked, beside every line typed", () => {
		said(NOON, "what is your purpose?");
		said(NOON + MINUTE, "give yourself a better quest title");
		said(NOON + 2 * MINUTE, outside("is this the cell on the gate?"), {
			session: BRAVO,
			how: "outside",
		});
		said(NOON + 3 * MINUTE, "rebase and push");

		expect(countAsked(folder, NOON - HOUR, NOON + HOUR)).toEqual({
			asked: 3,
			askedOf: 2,
			said: 4,
			files: 1,
			passedOver: 0,
		});
	});

	it("judge a line from the launcher by his words, not the frame round them", () => {
		said(NOON, outside("give the pull request a better title"), {
			how: "outside",
		});

		expect(countAsked(folder, NOON - HOUR, NOON + HOUR)).toMatchObject({
			asked: 0,
			said: 1,
		});
	});

	it("take the first and last instants of the span, and nothing a millisecond past either", () => {
		said(NOON - HOUR, "what is your purpose?");
		said(NOON + HOUR, "what is your purpose?");
		said(NOON - HOUR - 1, "what is your purpose?");
		said(NOON + HOUR + 1, "what is your purpose?");

		expect(countAsked(folder, NOON - HOUR, NOON + HOUR)).toMatchObject({
			asked: 2,
			said: 2,
		});
	});

	it("read a line kept in a file named for a day ahead of UTC's", () => {
		const why = keepOwnLine(
			folder,
			{
				at: NOON,
				session: ALPHA,
				machine: "kestrel",
				words: "what is your purpose?",
				how: "typed",
			},
			"Pacific/Kiritimati",
		);
		expect(why, "the line was kept").toBeUndefined();
		expect(readdirSync(folder).join(" ")).toContain("2026-12-12");

		expect(countAsked(folder, NOON - HOUR, NOON + HOUR)).toMatchObject({
			asked: 1,
			said: 1,
		});
	});

	it("say a file they could not read as passed over, never as holding no line", () => {
		said(NOON, "what is your purpose?");
		symlinkSync(
			join(folder, readdirSync(folder)[0] ?? ""),
			join(folder, "2026-12-11-from-osprey.jsonl"),
		);

		expect(countAsked(folder, NOON - HOUR, NOON + HOUR)).toEqual({
			asked: 1,
			askedOf: 1,
			said: 1,
			files: 1,
			passedOver: 1,
		});
	});

	it("count nothing, and throw nothing, for a span that is no time", () => {
		said(NOON, "what is your purpose?");

		expect(countAsked(folder, Number.NaN, NOON)).toMatchObject({ said: 0 });
		expect(
			countAsked(folder, NOON - HOUR, Number.MAX_SAFE_INTEGER),
		).toMatchObject({ said: 1 });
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
			passedOver: 0,
		});
	});
});
