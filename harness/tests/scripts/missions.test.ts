/**
 * The day's missions kept as data for the daily measure: a file a UTC
 * day, holding what the rows came to and every row in the order it is
 * read.
 */

import { describe, expect, it } from "vitest";
import type { MissionsInput } from "../../extensions/spend-workflow/missions.ts";
import { missionsDay, missionsDayFile } from "../../scripts/missions.ts";

const NOW = Date.parse("2026-12-16T06:00:00Z");

/** A row that spent `here`, a dollar of it the day before, and landed `live` changes that are live. */
const row = (quest: string, here: number, live: number) => ({
	quest,
	here,
	said: 0,
	day: 1,
	live: Array.from({ length: live }, (_, at) => ({
		url: `https://github.com/acme/widgets/pull/${at + 1}`,
		at: NOW - 1,
	})),
	merged: [],
	unknown: [],
	open: 0,
	unread: 0,
	whole: true,
});

describe("a day's missions as data", () => {
	it("is kept in the file of its UTC day", () => {
		expect([
			missionsDayFile("/state/missions", NOW),
			missionsDayFile("/state/missions", NOW - 7 * 3_600_000),
		]).toEqual([
			"/state/missions/2026-12-16.json",
			"/state/missions/2026-12-15.json",
		]);
	});

	it("says when and where it was read, what it came to and each row in reading order, its changes named", () => {
		const input: MissionsInput = {
			now: NOW,
			rows: [
				row("QEST-20261201-SHIPS1", 5, 1),
				row("QEST-20261203-TALKS1", 9, 0),
			],
			unnamed: 2,
			unplaced: 0,
			built: undefined,
			held: [],
		};
		const kept = JSON.parse(missionsDay(input, "kestrel"));

		expect([
			kept.v,
			kept.at,
			kept.machine,
			kept.count,
			kept.unnamed,
			kept.built,
			kept.rows.map((one: { quest: string }) => one.quest),
			kept.rows[1].live,
		]).toEqual([
			2,
			NOW,
			"kestrel",
			{
				missions: 2,
				here: 14,
				said: 0,
				nothingLive: { missions: 1, spent: 9 },
				whole: 2,
				day: {
					on: "2026-12-15",
					missions: 2,
					spent: 2,
					whole: 2,
					nothingLive: { missions: 1, spent: 1 },
				},
			},
			2,
			null,
			["QEST-20261203-TALKS1", "QEST-20261201-SHIPS1"],
			[
				{
					url: "https://github.com/acme/widgets/pull/1",
					at: NOW - 1,
					ref: "widgets#1",
				},
			],
		]);
	});

	// On 18 December a lead's row read one change against $558 in seven
	// days, with some 25 merged changes built for it on hyphae of their
	// own, and nothing in the file said which rows those were.
	it("says the hypha each row is under, what the rows beneath a lead came to and how many rows are unplaced, in the same version", () => {
		const under = {
			quests: 1,
			here: 5,
			said: 0,
			live: 1,
			merged: 0,
			unknown: 0,
			open: 0,
			unread: 0,
			whole: true,
		};
		const input: MissionsInput = {
			now: NOW,
			rows: [
				{
					...row("QEST-20261201-SHIPS1", 5, 1),
					parent: "QEST-20261203-TALKS1",
				},
				{ ...row("QEST-20261203-TALKS1", 9, 0), under },
			],
			unnamed: 0,
			unplaced: 3,
			built: undefined,
			held: [],
		};
		const kept = JSON.parse(missionsDay(input, "kestrel"));

		expect([
			kept.v,
			kept.unplaced,
			kept.rows.map((one: Record<string, unknown>) => [
				one.quest,
				one.parent,
				one.under,
			]),
		]).toEqual([
			2,
			3,
			[
				["QEST-20261203-TALKS1", undefined, under],
				["QEST-20261201-SHIPS1", "QEST-20261203-TALKS1", undefined],
			],
		]);
	});
});
