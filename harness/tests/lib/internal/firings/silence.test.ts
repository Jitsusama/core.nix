/**
 * A mechanism whose condition held and which never fired is silent,
 * and its silence is raised once, by one session, until it fires again.
 */

import { existsSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { Held } from "../../../../lib/internal/firings/kept.ts";
import {
	countHeld,
	SILENT_AFTER,
	type Silence,
	silenceOf,
	silenceUntold,
	silentMark,
} from "../../../../lib/internal/firings/silence.ts";

const HOUR = 60 * 60_000;
const NOON = Date.parse("2026-12-15T12:00:00.000Z");

/** A holding `hoursAgo` before noon. */
const held = (
	hoursAgo: number,
	fired: number,
	more: Partial<Held> = {},
): Held => ({
	at: new Date(NOON - hoursAgo * HOUR).toISOString(),
	mechanism: "warmer",
	fired,
	session: "session-a",
	...more,
});

describe("whether a mechanism is silent", () => {
	it("takes three holdings in a day with none fired as a silence", () => {
		const rows = [held(5, 0), held(3, 0), held(1, 0, { why: "not warming" })];

		expect(silenceOf(rows, "warmer", NOON)).toEqual({
			mechanism: "warmer",
			held: 3,
			since: rows[0]?.at,
			why: "not warming",
		});
	});

	it("takes fewer as none", () => {
		expect(SILENT_AFTER).toBe(3);
		expect(silenceOf([held(3, 0), held(1, 0)], "warmer", NOON)).toBeUndefined();
	});

	it("takes a mechanism that fired once in the day as not silent", () => {
		const rows = [held(5, 0), held(4, 1), held(3, 0), held(1, 0)];

		expect(silenceOf(rows, "warmer", NOON)).toBeUndefined();
	});

	it("counts nothing older than a day, fired or not", () => {
		const rows = [held(30, 2), held(25, 0), held(5, 0), held(3, 0), held(1, 0)];

		expect(silenceOf(rows, "warmer", NOON)?.held).toBe(3);
	});

	it("counts each mechanism by its own holdings", () => {
		const rows = [
			held(5, 0),
			held(4, 1, { mechanism: "classifier" }),
			held(3, 0),
			held(1, 0),
		];

		expect(silenceOf(rows, "warmer", NOON)?.held).toBe(3);
		expect(silenceOf(rows, "classifier", NOON)).toBeUndefined();
	});
});

describe("counting a holding", () => {
	let folder: string;
	beforeEach(() => {
		folder = join(mkdtempSync(join(tmpdir(), "firings-silence-")), "firings");
	});
	afterEach(() => {
		rmSync(join(folder, ".."), { recursive: true, force: true });
	});

	it("raises a silence once, however many holdings follow it", async () => {
		const raised: (Silence | undefined)[] = [];
		for (const hoursAgo of [6, 5, 4, 3, 2, 1]) {
			raised.push(await countHeld(folder, held(hoursAgo, 0)));
		}

		expect(raised.map((silence) => silence?.held)).toEqual([
			undefined,
			undefined,
			3,
			undefined,
			undefined,
			undefined,
		]);
		expect(existsSync(silentMark(folder, "warmer")), "the mark is made").toBe(
			true,
		);
	});

	it("raises it to one of two sessions that find it together", async () => {
		await countHeld(folder, held(6, 0));
		await countHeld(folder, held(5, 0));

		const found = await Promise.all([
			countHeld(folder, held(1, 0, { session: "session-b" })),
			countHeld(folder, held(1, 0, { session: "session-c" })),
		]);

		expect(found.filter((silence) => silence !== undefined)).toHaveLength(1);
	});

	it("ends the silence at a firing, and raises the next one afresh", async () => {
		for (const hoursAgo of [30, 29, 28]) {
			await countHeld(folder, held(hoursAgo, 0));
		}
		await countHeld(folder, held(27, 1));
		expect(
			existsSync(silentMark(folder, "warmer")),
			"a firing removes the mark",
		).toBe(false);

		const raised: (Silence | undefined)[] = [];
		for (const hoursAgo of [3, 2, 1]) {
			raised.push(await countHeld(folder, held(hoursAgo, 0)));
		}

		expect(raised.map((silence) => silence?.held)).toEqual([
			undefined,
			undefined,
			3,
		]);
	});

	it("raises it again where nobody could be told of it", async () => {
		for (const hoursAgo of [6, 5]) await countHeld(folder, held(hoursAgo, 0));
		expect((await countHeld(folder, held(4, 0)))?.held).toBe(3);

		await silenceUntold(folder, "warmer");

		expect(
			existsSync(silentMark(folder, "warmer")),
			"the mark, with nobody told",
		).toBe(false);
		expect((await countHeld(folder, held(3, 0)))?.held).toBe(4);
		expect(await countHeld(folder, held(2, 0))).toBeUndefined();
	});

	it("raises nothing, and throws nothing, where nothing can be kept", async () => {
		const unwritable = join("/dev/null", "firings");

		for (const hoursAgo of [3, 2, 1]) {
			expect(await countHeld(unwritable, held(hoursAgo, 0))).toBeUndefined();
		}
	});
});
