/**
 * A parked session's timed wake that a boot passed over: its will is
 * kept while restore still offers the session, and its first start
 * after is read as that wake, once, late, and says by how much.
 */

import { mkdtempSync, rmSync, utimesSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	keepWill,
	lateSaid,
	type ParkDoor,
	takeWoken,
	WILL_KEPT_MS,
	type Will,
	wakeDue,
	willOf,
} from "../../../lib/mesh/own-wake.ts";

const NOON = Date.parse("2026-12-16T12:00:00Z");
const HOUR = 60 * 60_000;
const DAY = 24 * HOUR;
const OSPREY = "01a15f3a-2255-7463-9909-afa624b025fe";

let flow: string;
beforeEach(() => {
	flow = mkdtempSync(join(tmpdir(), "own-wake-boot-"));
});
afterEach(() => rmSync(flow, { recursive: true, force: true }));

/** A will to be woken an hour before noon, kept in the boot `boot`. */
const will = (boot?: string): Will => ({
	session: OSPREY,
	cell: "OSPREY",
	since: NOON - 26 * HOUR,
	wakes_at: new Date(NOON - HOUR).toISOString(),
	...(boot === undefined ? {} : { boot }),
});

/** A door at which nothing is parked: the boot cleared every marker. */
const cleared = (offered: boolean): ParkDoor => ({
	parked: () => undefined,
	wake: () => {
		throw new Error("no holder is left to ask");
	},
	offered: () => offered,
});

/** This boot, by its token, on a machine that says no boot time. */
const boot = (token: string) => ({
	token: () => token,
	booted: () => undefined,
});

describe("a will a boot passed over", () => {
	it("is kept, however late, while restore still offers its session", () => {
		keepWill(flow, will("first"));
		const sixteenDaysOn = NOON + 16 * DAY;

		expect(wakeDue(flow, sixteenDaysOn, cleared(true))).toBeUndefined();

		expect(willOf(flow, OSPREY)).toEqual(will("first"));
	});

	it("is let go a day past its time where restore offers its session no more", () => {
		keepWill(flow, will("first"));

		wakeDue(flow, NOON - HOUR + WILL_KEPT_MS + 1, cleared(false));

		expect(willOf(flow, OSPREY)).toBeUndefined();
	});

	it("is made at its session's first start after, once, and says how late", () => {
		keepWill(flow, will("first"));
		const sixteenDaysOn = NOON - HOUR + 16 * DAY + 3 * HOUR;

		const woken = takeWoken(flow, OSPREY, sixteenDaysOn, false, boot("second"));

		expect(woken).toEqual({
			late: { wakesAt: will().wakes_at, byMs: 16 * DAY + 3 * HOUR },
		});
		expect(willOf(flow, OSPREY), "the will is spent").toBeUndefined();
		expect(
			takeWoken(flow, OSPREY, sixteenDaysOn + 1000, false, boot("second")),
			"and no start after is its time's",
		).toBeUndefined();
	});

	it("is no wake where its time has not come by that start", () => {
		keepWill(flow, will("first"));

		expect(
			takeWoken(flow, OSPREY, NOON - 2 * HOUR, false, boot("second")),
		).toBeUndefined();
		expect(willOf(flow, OSPREY), "left for the start to void").toBeDefined();
	});

	it("is no wake in the boot it was kept in, where something else started it", () => {
		keepWill(flow, will("first"));

		expect(takeWoken(flow, OSPREY, NOON, false, boot("first"))).toBeUndefined();
	});

	it("is told from this boot by its file's time where it names no boot", () => {
		keepWill(flow, will());
		const file = join(flow, "wakes", `${OSPREY}.json`);
		const written = new Date(NOON - 20 * HOUR);
		utimesSync(file, written, written);
		const bootedSince = { token: () => undefined, booted: () => NOON - HOUR };
		const bootedBefore = {
			token: () => undefined,
			booted: () => NOON - 30 * HOUR,
		};

		expect(takeWoken(flow, OSPREY, NOON, false, bootedBefore)).toBeUndefined();
		expect(takeWoken(flow, OSPREY, NOON, false, bootedSince)).toEqual({
			late: { wakesAt: will().wakes_at, byMs: HOUR },
		});
	});

	it("says on a worker machine too that a boot made it late", () => {
		keepWill(flow, will("first"));

		expect(takeWoken(flow, OSPREY, NOON, true, boot("second"))).toEqual({
			late: { wakesAt: will().wakes_at, byMs: HOUR },
		});
	});
});

describe("what a late wake says", () => {
	it("names the time it was due and how late it comes", () => {
		expect(
			lateSaid({
				wakesAt: "2026-12-16T11:00:00.000Z",
				byMs: 16 * DAY + 3 * HOUR,
			}),
		).toBe(
			"This reading was due at 2026-12-16T11:00:00.000Z, the time this session named as it parked, and comes 16 days 3 hours late: the machine stopped before then, and this is the session's first start since. The quiet counted above holds that stop.",
		);
	});

	it.each([
		[40 * 60_000, "40 minutes"],
		[HOUR, "1 hour"],
		[DAY, "1 day"],
		[2 * DAY + HOUR, "2 days 1 hour"],
		[30_000, "under a minute"],
	])("says %i ms as %s", (byMs, said) => {
		expect(lateSaid({ wakesAt: "2026-12-16T11:00:00.000Z", byMs })).toContain(
			`comes ${said} late`,
		);
	});
});
