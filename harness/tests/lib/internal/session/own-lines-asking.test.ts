/**
 * The lines that ask a cell where it stands, what holds it or what it
 * is for: which shapes count as which, that a line is one kind at
 * most, and that the count of a span says each kind and the hyphae
 * asked, of the realm's sessions alone.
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
	askingOf,
	countAsking,
} from "../../../../lib/internal/session/own-lines-asking.ts";

const ALPHA = "019a0000-0000-7000-8000-0000abcd1234";
const BRAVO = "019a0000-0000-7000-8000-0000dcba4321";
const GATE = "QEST-20261211-GATE01";
const PAGE = "QEST-20261211-PAGE02";

/** Noon on a Friday, UTC. */
const NOON = Date.UTC(2026, 11, 11, 12);
const MINUTE = 60_000;
const HOUR = 60 * MINUTE;

describe("what a line asks of the cell it is typed to", () => {
	it.each([
		"where are we at",
		"where are we at overall?",
		"where is this at now",
		"where are you?",
		"i really don't understand where you are, what you have done, and what is next",
		"what are you doing",
		"what is this cell working on right now",
		"what have you done so far",
		"status?",
		"any progress?",
		"what's the status here",
		"give me an update",
		"what is left",
		"are you done",
		"is this still running",
		"did you finish",
		"how is this going",
	])("asks where it stands: %s", (words) => {
		expect(askingOf(words), words).toBe("status");
	});

	it.each([
		"what is stalling you",
		"are you stalled?",
		"what is blocking this",
		"what's holding you up",
		"why are you stopped",
		"why have we not moved on this",
		"why haven't you merged it",
		"what are you waiting on",
		"tell me what you are waiting on me for",
		"what do you need from me",
		"what do you need me for?",
		"what do you want from me?",
		"are you blocked",
		"why is this taking so long",
		"why no progress",
		"where are you at, and what is blocking you",
	])("asks what holds it: %s", (words) => {
		expect(askingOf(words), words).toBe("stall");
	});

	it.each([
		"what is the purpose of this cell?",
		"what is your purpose, and what is left to do?",
		"is this the cell looking at the signing change?",
		"give yourself a better quest title",
	])("asks what it is for, as the count of those reads it: %s", (words) => {
		expect(askingOf(words), words).toBe("purpose");
	});

	it.each([
		"fix the status line so it keeps the branch",
		"merge it",
		"where are the logs kept",
		"where is the test for this",
		"rebase onto main and run the gate",
		"the page should say where each ask stands",
		"make the progress bar thinner",
		"update the lock and push",
		"what is left of the disk on that machine",
		"how is the cache keyed",
		"is this the right branch?",
	])("asks none of them: %s", (words) => {
		expect(askingOf(words), words).toBeUndefined();
	});
});

describe("the lines of a span, by what they ask", () => {
	let folder: string;
	beforeEach(() => {
		folder = join(
			mkdtempSync(join(tmpdir(), "own-lines-asking-")),
			"own-lines",
		);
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

	it("are counted a kind each, under the hypha whose session was asked", () => {
		said(NOON, "where are we at", { quest: GATE });
		said(NOON + MINUTE, "what is stalling you", { quest: GATE });
		said(NOON + 2 * MINUTE, "what is the purpose of this cell?", {
			session: BRAVO,
			quest: PAGE,
		});
		said(NOON + 3 * MINUTE, "any progress?");
		said(NOON + 4 * MINUTE, "rebase and push", { quest: GATE });

		const counted = countAsking(folder, NOON - HOUR, NOON + HOUR);

		expect({ ...counted, asked: [...counted.asked] }).toEqual({
			status: 2,
			stall: 1,
			purpose: 1,
			said: 5,
			asked: [
				[GATE, { status: 1, stall: 1, purpose: 0 }],
				[PAGE, { status: 0, stall: 0, purpose: 1 }],
				["", { status: 1, stall: 0, purpose: 0 }],
			],
			files: 1,
			passedOver: 0,
		});
	});

	it("leave out the lines of a session the realm's record doesn't name", () => {
		said(NOON, "where are we at", { quest: GATE });
		said(NOON, "where are we at", { session: BRAVO, quest: PAGE });

		const counted = countAsking(
			folder,
			NOON - HOUR,
			NOON + HOUR,
			(session) => session === ALPHA,
		);

		expect(counted).toMatchObject({ status: 1, said: 1 });
		expect([...counted.asked.keys()]).toEqual([GATE]);
	});

	it("leave out what a program or a session wrote, and what lies outside the span", () => {
		said(NOON, "where are we at", { how: "start" });
		said(NOON, "where are we at", { how: "look" });
		said(NOON - 2 * HOUR, "where are we at");

		expect(countAsking(folder, NOON - HOUR, NOON + HOUR)).toMatchObject({
			status: 0,
			said: 0,
		});
	});

	it("give back no word of any line", () => {
		said(NOON, "where are we at, harbour master?", { quest: GATE });

		const counted = countAsking(folder, NOON - HOUR, NOON + HOUR);

		expect(
			JSON.stringify({ ...counted, asked: [...counted.asked] }),
		).not.toContain("harbour");
	});

	it("count nothing, and throw nothing, where no record is kept or the span is no time", () => {
		expect(countAsking(folder, NOON - HOUR, NOON + HOUR)).toMatchObject({
			said: 0,
			files: 0,
			passedOver: 0,
		});
		said(NOON, "where are we at");
		expect(countAsking(folder, Number.NaN, NOON)).toMatchObject({ said: 0 });
	});
});
