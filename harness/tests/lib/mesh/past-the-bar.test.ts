/**
 * When a quest is past a bar with nothing live, what its one line
 * says, and when the line is new, stands or is taken back.
 */

import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { Undelivered } from "../../../lib/mesh/looks/undelivered.ts";
import {
	type BarRow,
	barAt,
	barKeptIn,
	barNext,
	barSaid,
	keepBar,
	liveOf,
} from "../../../lib/mesh/past-the-bar.ts";

const QUEST = "QEST-20261201-ABC123";
const NOON = Date.parse("2026-12-08T12:00:00Z");
const PULL = "https://github.com/acme/widgets/pull/51";

/** A quest that merged nothing in the window. */
const NOTHING: Undelivered = { notOn: [], unread: 0, landed: 0 };

/** One that merged a change no machine of theirs holds yet. */
const NOT_ON: Undelivered = {
	notOn: [{ url: PULL, machines: ["kestrel"], nowhere: true }],
	unread: 0,
	landed: 1,
};

/** One whose only merge is on a machine of theirs. */
const LIVE: Undelivered = { notOn: [], unread: 0, landed: 1 };

/** One whose only merge is in a repository no machine is built from. */
const UNREAD: Undelivered = { notOn: [], unread: 1, landed: 1 };

/** The quest's row having spent `here` dollars on this machine. */
const row = (here: number, undelivered = NOTHING, open = 0): BarRow => ({
	quest: QUEST,
	spent: { here, said: 0 },
	undelivered,
	open,
});

describe("the bar a quest's spend is at", () => {
	it("is the first at a hundred dollars and doubles from there", () => {
		expect([0, 99.99, 100, 199, 200, 399, 400, 1700].map(barAt)).toEqual([
			undefined,
			undefined,
			100,
			100,
			200,
			200,
			400,
			1600,
		]);
	});

	it("is none for what is no amount", () => {
		expect([Number.NaN, Number.POSITIVE_INFINITY, -5].map(barAt)).toEqual([
			undefined,
			undefined,
			undefined,
		]);
	});
});

describe("whether anything a quest merged is on a machine", () => {
	it("is none where it merged nothing, or each merge is on no machine", () => {
		expect([liveOf(NOTHING), liveOf(NOT_ON)]).toEqual(["none", "none"]);
	});

	it("is some where one is on a machine, though another is on only some", () => {
		const behindOnOne: Undelivered = {
			notOn: [{ url: PULL, machines: ["osprey"], nowhere: false }],
			unread: 0,
			landed: 1,
		};

		expect([liveOf(LIVE), liveOf(behindOnOne)]).toEqual(["some", "some"]);
	});

	it("is unknown where a merge can't be placed and none is known live", () => {
		expect(liveOf(UNREAD)).toBe("unknown");
	});
});

describe("the one line", () => {
	it("says the spend and that it merged nothing, by this machine's record", () => {
		expect(barSaid(row(412.5))).toBe(
			`${QUEST} has spent $412.50 in seven days, and by this machine's record it merged nothing in them.`,
		);
	});

	it("names what it merged that is on no machine, and what may be open", () => {
		expect(
			barSaid({
				quest: QUEST,
				spent: { here: 300, said: 30.25 },
				undelivered: NOT_ON,
				open: 2,
			}),
		).toBe(
			`${QUEST} has spent $330.25 in seven days ($30.25 of it said from other machines), and by this machine's record nothing it merged in them is on a machine of the person's: 1 change merged and not yet on kestrel (widgets#51). 2 changes it proposed may be open.`,
		);
	});
});

describe("what is kept of a quest's bar", () => {
	it("is a line told to the web the first time a bar is crossed with nothing live", () => {
		expect(barNext(undefined, row(150), NOON)).toEqual({
			kept: { bar: 100, said: barSaid(row(150)), at: NOON },
			tell: true,
		});
	});

	it("is nothing new under the first bar, or at the bar a line was said at", () => {
		const kept = { bar: 100, said: "said", at: NOON };

		expect([
			barNext(undefined, row(99), NOON),
			barNext(kept, row(199), NOON),
		]).toEqual([undefined, undefined]);
	});

	it("is a new line once the spend is at the next bar", () => {
		const kept = { bar: 100, said: "said", at: NOON };

		expect(barNext(kept, row(200), NOON + 1)).toMatchObject({
			kept: { bar: 200, at: NOON + 1 },
			tell: true,
		});
	});

	it("takes the line back, telling nobody, once something is on a machine", () => {
		const kept = { bar: 200, said: "said", at: NOON };

		expect(barNext(kept, row(250, LIVE), NOON + 1)).toEqual({
			kept: { bar: 200, said: null, at: NOON + 1 },
			tell: false,
		});
	});

	it("takes the line back once the spend in seven days is under the first bar", () => {
		const kept = { bar: 100, said: "said", at: NOON };

		expect(barNext(kept, row(40), NOON + 1)).toMatchObject({
			kept: { bar: 100, said: null },
			tell: false,
		});
	});

	it("waits for a higher bar after a line was taken back", () => {
		const taken = { bar: 200, said: null, at: NOON };

		expect([
			barNext(taken, row(250), NOON),
			barNext(taken, row(250, LIVE), NOON),
			barNext(taken, row(400), NOON)?.tell,
		]).toEqual([undefined, undefined, true]);
	});

	it("changes nothing where a merge can't be placed, said or not", () => {
		const kept = { bar: 100, said: "said", at: NOON };

		expect([
			barNext(undefined, row(500, UNREAD), NOON),
			barNext(kept, row(500, UNREAD), NOON),
		]).toEqual([undefined, undefined]);
	});
});

describe("keeping a quest's bar", () => {
	let dir: string;

	beforeEach(() => {
		dir = mkdtempSync(join(tmpdir(), "past-the-bar-"));
	});

	afterEach(() => {
		rmSync(dir, { recursive: true, force: true });
	});

	it("reads back what was kept, a line or one taken back", () => {
		const kept = { bar: 200, said: "said", at: NOON };

		expect(keepBar(dir, QUEST, kept), "the bar was not kept").toBe(true);
		expect(barKeptIn(dir, QUEST)).toEqual(kept);

		keepBar(dir, QUEST, { ...kept, said: null });
		expect(barKeptIn(dir, QUEST)?.said).toBeNull();
	});

	it("is nothing where none is kept, the file is torn, or the name is no quest's", () => {
		writeFileSync(join(dir, "QEST-20261201-TORN00.json"), "{");

		expect([
			barKeptIn(dir, QUEST),
			barKeptIn(dir, "QEST-20261201-TORN00"),
			barKeptIn(dir, "../escape"),
			keepBar(dir, "../escape", { bar: 100, said: "said", at: NOON }),
		]).toEqual([undefined, undefined, undefined, false]);
	});
});
