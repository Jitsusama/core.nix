/**
 * Load: what an hour takes of a cell, and the bars it is held to.
 */
import { describe, expect, it } from "vitest";
import {
	answeringShare,
	byHour,
	dayOf,
	isSaidLoad,
	type LoadMark,
	MOST_RUNS_FOR_OTHERS_AN_HOUR,
	MOST_UNASKED_AN_HOUR,
	NO_LOAD,
	overBar,
	overNow,
	roomLeft,
	type SaidLoad,
	saidWith,
	tellsAnew,
	unasked,
} from "../../../lib/mesh/load.ts";

const four = Date.parse("2026-12-16T04:10:00.000Z");
const five = Date.parse("2026-12-16T05:10:00.000Z");

function handed(at: number, over: Partial<LoadMark> = {}): LoadMark {
	return {
		kind: "handed",
		at,
		heard: 1,
		awaited: 0,
		beside: 0,
		glanced: 0,
		asked: false,
		...over,
	} as LoadMark;
}

describe("a cell's hours", () => {
	it("add up what each took of it, by the UTC hour, earliest first", () => {
		const hours = byHour([
			handed(five, { heard: 3, awaited: 1, glanced: 2, asked: true }),
			handed(four, { heard: 2, beside: 1 }),
			{ kind: "shed", at: four, shed: 4 },
			{ kind: "ran", at: four, by: "others" },
			{ kind: "called", at: four, by: "others" },
			{ kind: "ran", at: four, by: "own" },
			{ kind: "called", at: four, by: "own" },
			{ kind: "called", at: four, by: "own" },
			{ kind: "ran", at: five, by: "person" },
		]);

		expect(hours).toEqual([
			{
				hour: "2026-12-16T04",
				heard: 2,
				awaited: 0,
				beside: 1,
				glanced: 0,
				shed: 4,
				asked: 0,
				runs: 2,
				byOthers: 1,
				calls: 3,
				forOthers: 1,
			},
			{
				hour: "2026-12-16T05",
				heard: 3,
				awaited: 1,
				beside: 0,
				glanced: 2,
				shed: 0,
				asked: 1,
				runs: 1,
				byOthers: 0,
				calls: 0,
				forOthers: 0,
			},
		]);
	});

	it("say the share of calls made for others, and none where it made no call", () => {
		expect(answeringShare({ calls: 4, forOthers: 1 })).toBe(0.25);
		expect(answeringShare({ calls: 0, forOthers: 0 })).toBeUndefined();
	});
});

describe("a cell's bars", () => {
	it("are passed by what it had not asked for, never by answers it awaited", () => {
		const awaited = {
			...NO_LOAD,
			heard: MOST_UNASKED_AN_HOUR * 3,
			awaited: MOST_UNASKED_AN_HOUR * 2,
		};
		expect(unasked(awaited)).toBe(MOST_UNASKED_AN_HOUR);
		expect(overBar(awaited)).toEqual([]);
		expect(overBar({ ...awaited, heard: awaited.heard + 1 })).toEqual([
			"unasked",
		]);
	});

	it("are passed by the runs other cells start in it", () => {
		const within = { ...NO_LOAD, byOthers: MOST_RUNS_FOR_OTHERS_AN_HOUR };
		expect(overBar(within)).toEqual([]);
		expect(overBar({ ...within, byOthers: within.byOthers + 1 })).toEqual([
			"runs",
		]);
	});

	it("are never passed by a cell that spends its every call answering", () => {
		expect(
			overBar({ ...NO_LOAD, runs: 4, byOthers: 4, calls: 45, forOthers: 45 }),
		).toEqual([]);
	});
});

describe("what a cell says of its load", () => {
	const nextDay = Date.parse("2026-12-17T00:05:00.000Z");
	const said = (...marks: LoadMark[]): SaidLoad | undefined =>
		marks.reduce<SaidLoad | undefined>(saidWith, undefined);

	it("counts the hour under way, and ends it into its day at the next", () => {
		const load = said(
			handed(four, { heard: 20, awaited: 2, beside: 9 }),
			{ kind: "shed", at: four, shed: 4 },
			handed(five, { heard: 3 }),
		);

		expect(load?.now).toMatchObject({ hour: "2026-12-16T05", heard: 3 });
		expect(load?.today).toEqual({
			day: "2026-12-16",
			heard: 20,
			unasked: 18,
			beside: 9,
			shed: 4,
			byOthers: 0,
			overHours: 1,
			peak: { hour: "2026-12-16T04", heard: 20, unasked: 18, byOthers: 0 },
		});
	});

	it("reads a day whole with its hour under way, and keeps the day before", () => {
		const load = said(
			handed(four, { heard: 20 }),
			handed(five, { heard: 3 }),
			handed(nextDay, { heard: 1 }),
		);

		expect(load && dayOf(load, "2026-12-16")).toMatchObject({
			heard: 23,
			overHours: 1,
		});
		expect(load && dayOf(load, "2026-12-17")).toMatchObject({ heard: 1 });
		expect(load && dayOf(load, "2026-12-15")).toBeUndefined();
	});

	it("has room for what a cell had not asked for up to the bar", () => {
		const some = said(handed(four, { heard: 12, awaited: 2 }));
		const full = said(handed(four, { heard: MOST_UNASKED_AN_HOUR }));

		expect(roomLeft(undefined, four)).toBe(MOST_UNASKED_AN_HOUR);
		expect(roomLeft(some, four)).toBe(MOST_UNASKED_AN_HOUR - 10);
		expect(roomLeft(full, four)).toBe(0);
		// A new hour has taken nothing yet, whatever the last one took.
		expect(roomLeft(full, five)).toBe(MOST_UNASKED_AN_HOUR);
	});

	it("has no room once others' runs have put the hour over a bar", () => {
		const ran: LoadMark = { kind: "ran", at: four, by: "others" };
		const runs = Array.from(
			{ length: MOST_RUNS_FOR_OTHERS_AN_HOUR + 1 },
			() => ran,
		);

		expect(roomLeft(said(...runs), four)).toBe(0);
		expect(overNow(said(...runs), four)).toEqual(["runs"]);
		expect(overNow(said(...runs), five)).toEqual([]);
	});

	it("tells a reader something new only where an edge it acts on is crossed or the hour turns", () => {
		const some = said(handed(four, { heard: 3 }));
		const more = said(handed(four, { heard: 9 }), {
			kind: "called",
			at: four,
			by: "own",
		});
		const full = said(handed(four, { heard: MOST_UNASKED_AN_HOUR }));
		const over = said(handed(four, { heard: MOST_UNASKED_AN_HOUR + 1 }));
		const farOver = said(handed(four, { heard: MOST_UNASKED_AN_HOUR + 30 }));
		const ran: LoadMark = { kind: "ran", at: four, by: "others" };
		const byRuns = said(
			...Array.from({ length: MOST_RUNS_FOR_OTHERS_AN_HOUR + 1 }, () => ran),
		);
		const next = said(handed(four, { heard: 3 }), handed(five));
		const told = (was: SaidLoad | undefined, now: SaidLoad | undefined) =>
			now !== undefined && tellsAnew(was, now);

		expect(
			[
				told(undefined, some),
				told(some, full),
				told(full, over),
				told(some, byRuns),
				told(some, next),
			],
			"its first word, its room gone, a bar passed either way, a new hour",
		).toEqual([true, true, true, true, true]);
		expect(
			[told(some, some), told(some, more), told(over, farOver)],
			"a count that moved and crossed nothing",
		).toEqual([false, false, false]);
	});

	it("is told from anything else a presence may hold", () => {
		const load = said(handed(four, { heard: 20 }), handed(nextDay));

		const told = [
			JSON.parse(JSON.stringify(load)),
			{ now: { hour: "2026-12-16T04" } },
			undefined,
		].map(isSaidLoad);

		expect(told).toEqual([true, false, false]);
	});
});
