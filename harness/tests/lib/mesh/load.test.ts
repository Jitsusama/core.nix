/**
 * Load: what an hour takes of a cell, and the bars it is held to.
 */
import { describe, expect, it } from "vitest";
import {
	answeringShare,
	byHour,
	createLoadWindow,
	LOAD_HOUR_MS,
	type LoadMark,
	MOST_RUNS_FOR_OTHERS_AN_HOUR,
	MOST_UNASKED_AN_HOUR,
	NO_LOAD,
	overBar,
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

describe("a cell's last hour", () => {
	it("counts what the hour before a look took, and lets go of what is older", () => {
		const window = createLoadWindow();
		window.mark(handed(four, { heard: 5 }));
		window.mark(handed(four + LOAD_HOUR_MS / 2, { heard: 2, awaited: 2 }));

		expect(window.lastHour(four + LOAD_HOUR_MS - 1)).toMatchObject({
			heard: 7,
			awaited: 2,
		});
		expect(window.lastHour(four + LOAD_HOUR_MS)).toMatchObject({ heard: 2 });
		expect(window.held()).toHaveLength(1);
		expect(window.lastHour(four + 2 * LOAD_HOUR_MS)).toEqual(NO_LOAD);
	});
});
