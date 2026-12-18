/**
 * The day's count of what sessions were told of their own record,
 * read from the lines a machine keeps of each saying and from its
 * humus: the bars a hand read with a script until now, and what of
 * them a run from another machine may read.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { notHeld, wordsOf } from "../../scripts/counts-shared.ts";
import {
	endsOf,
	judged,
	TOLD_COUNT,
	toldCounted,
	toldOfDay,
} from "../../scripts/readings-day.ts";

const DAY = "2026-12-17";
const BEFORE = "2026-12-16";

/** A reading's line, as a machine keeps one, said at `at` of the day. */
function told(
	session: string,
	at: string,
	counts: Record<string, unknown> = {},
): Record<string, unknown> {
	return {
		kind: "reading",
		session,
		cell: "HARBOR",
		at: at.includes("T") ? at : `${DAY}T${at}.000Z`,
		when: "landing",
		undelivered: 1,
		open: 1,
		landings: 2,
		reached: 1,
		merged_only: 1,
		mission: "stated",
		unanswered: 0,
		spent_7d: 1.5,
		not_known: 0,
		mission_at: "2026-12-10T09:00:00.000Z",
		...counts,
	};
}

/** A humus line of a session that ended at `ended` on kestrel. */
function ended(
	session: string,
	at: string,
	more: Record<string, unknown> = {},
): Record<string, unknown> {
	return {
		session,
		cell: "HARBOR",
		machine: "kestrel",
		how: "concluded",
		ended: at,
		...more,
	};
}

const folders: string[] = [];
/** A folder made for one case. */
function folder(): string {
	const made = mkdtempSync(join(tmpdir(), "readings-day-"));
	folders.push(made);
	return made;
}
afterEach(() => {
	for (const made of folders.splice(0)) {
		rmSync(made, { recursive: true, force: true });
	}
});

/** Keeps `lines` as the file `name` of `dir`, a JSON object a line. */
function keeps(dir: string, name: string, lines: readonly unknown[]): void {
	mkdirSync(dir, { recursive: true });
	writeFileSync(
		join(dir, `${name}.jsonl`),
		lines.map((line) => `${JSON.stringify(line)}\n`).join(""),
	);
}

describe("judged", () => {
	it("counts the day's sayings, their sessions and cells, and when each was said", () => {
		const day = judged(
			DAY,
			[
				told("s-quay", `${BEFORE}T23:00:00.000Z`, { open: 4 }),
				told("s-quay", "01:00:00", { open: 3 }),
				told("s-quay", "02:00:00", { open: 2, when: "idle" }),
				told("s-pier", "03:00:00", { cell: "PIERCE" }),
			],
			undefined,
		);

		expect(day).toMatchObject({
			day: DAY,
			readings: 3,
			sessions: 2,
			cells: 2,
			landing: 2,
			idle: 1,
			saidElsewhere: 0,
			saidUnchanged: 0,
			fell: [],
			fellNotJudged: [],
			ends: undefined,
			holds: true,
		});
	});

	it("counts a saying at neither moment as said elsewhere, which fails the day", () => {
		const day = judged(
			DAY,
			[told("s-quay", "01:00:00", { when: "start" })],
			undefined,
		);

		expect(day.saidElsewhere).toBe(1);
		expect(day.holds, "a saying elsewhere fails a bar").toBe(false);
	});

	it("counts a saying whose counts equal the session's saying before as unchanged", () => {
		const day = judged(
			DAY,
			[
				told("s-quay", `${BEFORE}T23:00:00.000Z`),
				told("s-quay", "01:00:00", { spent_7d: 9, mission_at: null }),
				told("s-quay", "02:00:00", { unanswered: 1 }),
			],
			undefined,
		);

		expect(day.saidUnchanged).toBe(1);
		expect(day.holds, "a saying unchanged fails a bar").toBe(false);
	});

	it("counts a line two files hold, as a carried session's is, once", () => {
		const line = told("s-quay", "01:00:00");

		const day = judged(DAY, [line, { ...line }], undefined);

		expect(day.readings).toBe(1);
		expect(day.saidUnchanged).toBe(0);
	});

	it("reads a fall of what is not known as a saying, where both lines say it", () => {
		const fall = judged(
			DAY,
			[
				told("s-quay", "01:00:00", { not_known: 2 }),
				told("s-quay", "02:00:00", { not_known: 1 }),
			],
			undefined,
		);
		const unsaid = judged(
			DAY,
			[
				told("s-quay", "01:00:00", { not_known: null }),
				told("s-quay", "02:00:00", { not_known: 1 }),
			],
			undefined,
		);

		expect(fall.saidUnchanged).toBe(0);
		expect(unsaid.saidUnchanged).toBe(1);
	});

	it("judges a fall of landings only between two lines of one mission's time", () => {
		const day = judged(
			DAY,
			[
				told("s-quay", "01:00:00", { landings: 5 }),
				told("s-quay", "02:00:00", { landings: 0 }),
				told("s-pier", "01:00:00", { landings: 3, cell: "PIERCE" }),
				told("s-pier", "02:00:00", {
					landings: 1,
					cell: "PIERCE",
					mission_at: "2026-12-17T01:30:00.000Z",
				}),
				told("s-mole", "01:00:00", {
					landings: 4,
					cell: "MOLE01",
					mission_at: undefined,
				}),
				told("s-mole", "02:00:00", { landings: 2, cell: "MOLE01" }),
			],
			undefined,
		);

		expect(day.fell).toEqual([{ cell: "HARBOR", from: 5, to: 0 }]);
		expect(day.fellNotJudged).toEqual([{ cell: "MOLE01", from: 4, to: 2 }]);
		expect(day.holds, "a fall under one mission fails a bar").toBe(false);
	});

	it("counts the day's sayings that say their mission's time, by which a fall is judged", () => {
		const day = judged(
			DAY,
			[
				told("s-quay", `${BEFORE}T23:00:00.000Z`),
				told("s-quay", "01:00:00", { open: 3 }),
				told("s-pier", "02:00:00", { mission_at: null }),
				told("s-mole", "03:00:00", { mission_at: undefined }),
				told("s-mole", "04:00:00", { open: 2, mission_at: 5 }),
				told("s-spit", "05:00:00", { open: 0 }),
			],
			undefined,
		);

		expect(day.readings).toBe(5);
		expect(day.missionTimeSaid).toBe(2);
	});

	it("counts the sessions told no mission is stated, and those told one within a day", () => {
		const day = judged(
			DAY,
			[
				told("s-quay", "01:00:00", { mission: "unstated" }),
				told("s-quay", "05:00:00", { mission: "stated", open: 2 }),
				told("s-pier", "01:00:00", { mission: "unstated" }),
			],
			undefined,
		);

		expect(day.unstatedTold).toBe(2);
		expect(day.statedWithinADay).toBe(1);
	});

	it("sorts each end by what its session's last reading said", () => {
		const day = judged(
			DAY,
			[
				told("s-open", "01:00:00", { undelivered: 1, open: 2 }),
				told("s-cell", "01:00:00", { undelivered: 0, open: 1, cell: "PIERCE" }),
				told("s-none", "01:00:00", { undelivered: 1, open: 0 }),
				told("s-clear", "01:00:00", { undelivered: 0, open: 0 }),
			],
			new Map([
				["s-open", ended("s-open", `${DAY}T04:30:00+00:00`)],
				[
					"s-cell",
					ended("s-cell", `${DAY}T02:00:00+00:00`, { cell: "PIERCE" }),
				],
				["s-none", ended("s-none", `${DAY}T02:00:00+00:00`)],
				["s-clear", ended("s-clear", `${DAY}T02:00:00+00:00`)],
				["s-untold", ended("s-untold", `${DAY}T02:00:00+00:00`)],
			]),
		);

		expect(day.ends).toEqual({
			ended: 5,
			neverTold: 1,
			withWorkOpen: [
				{ cell: "HARBOR", undelivered: 1, open: 2, hoursSinceTold: 3 },
			],
			openForACell: [
				{ cell: "PIERCE", undelivered: 0, open: 1, hoursSinceTold: 1 },
			],
			undeliveredOnly: 1,
		});
		expect(day.holds, "his work open at an end fails a bar").toBe(false);
	});

	it("takes the reading a humus line carries where it is the newer", () => {
		const day = judged(
			DAY,
			[told("s-quay", "01:00:00", { undelivered: 1, open: 1 })],
			new Map([
				[
					"s-quay",
					ended("s-quay", `${DAY}T04:00:00+00:00`, {
						last_reading: {
							at: `${DAY}T03:00:00.000Z`,
							undelivered: 1,
							open: 0,
						},
					}),
				],
			]),
		);

		expect(day.ends?.withWorkOpen).toEqual([]);
		expect(day.ends?.undeliveredOnly).toBe(1);
	});
});

describe("endsOf", () => {
	it("keeps the newest line of each session that ended on the UTC day on the machine", () => {
		const humus = folder();
		keeps(join(humus, "kestrel"), DAY, [
			ended("s-quay", `${DAY}T02:00:00+00:00`, { how: "idle" }),
			ended("s-quay", `${DAY}T05:00:00+00:00`),
			ended("s-elsewhere", `${DAY}T05:00:00+00:00`, { machine: "osprey" }),
			ended("s-carried", `${DAY}T05:00:00+00:00`, { how: "septum" }),
			ended("s-words", `${DAY}T05:00:00+00:00`, {
				how: "septum",
				undone: ["a thing left"],
			}),
			ended("s-evening", `${DAY}T20:27:15-05:00`),
			{ cell: "HARBOR", ended: `${DAY}T05:00:00+00:00` },
			"not a line",
		]);
		keeps(join(humus, "kestrel"), BEFORE, [
			ended("s-late", `${BEFORE}T21:00:00-05:00`),
		]);

		const ends = endsOf(humus, DAY, "kestrel");

		expect([...(ends ?? new Map()).keys()].sort()).toEqual([
			"s-late",
			"s-quay",
			"s-words",
		]);
		expect(ends?.get("s-quay")).toMatchObject({ how: "concluded" });
	});

	it.each([
		["no humus", (humus: string) => join(humus, "none")],
		[
			"a humus with no machine's folder",
			(humus: string) => {
				mkdirSync(humus, { recursive: true });
				return humus;
			},
		],
		[
			"a machine's folder with no day's file",
			(humus: string) => {
				mkdirSync(join(humus, "kestrel"), { recursive: true });
				return humus;
			},
		],
	])("says nothing was read of %s, never that nothing ended", (_what, at) => {
		expect(endsOf(at(folder()), DAY, "kestrel")).toBeUndefined();
	});
});

describe("toldCounted", () => {
	it("offers the day and each named cell in the words its list in code holds", () => {
		const day = judged(
			DAY,
			[
				told("s-open", "01:00:00", { landings: 5 }),
				told("s-open", "02:00:00", { landings: 1 }),
				told("s-long", "01:00:00", {
					cell: "a cell of a longer name",
					landings: 3,
					mission_at: null,
				}),
				told("s-long", "02:00:00", {
					cell: "a cell of a longer name",
					landings: 1,
				}),
			],
			new Map([["s-open", ended("s-open", `${DAY}T04:00:00+00:00`)]]),
		);

		const counted = toldCounted(day, undefined);

		expect(counted).toEqual({
			name: TOLD_COUNT,
			day: DAY,
			rows: [
				{
					kind: "day",
					day: DAY,
					readings: 4,
					sessions: 2,
					cells: 2,
					landing: 4,
					idle: 0,
					"said-elsewhere": 0,
					"said-unchanged": 0,
					"landings-fell": 1,
					"fell-not-judged": 1,
					"unstated-told": 0,
					"stated-within-a-day": 0,
					"mission-time-said": 3,
					ends: "read",
					ended: 1,
					"ended-never-told": 0,
					"ended-with-work-open": 1,
					"ended-open-for-a-cell": 0,
					"ended-undelivered-only": 0,
					holds: "no",
				},
				{ kind: "landings-fell", cell: "HARBOR", from: 5, to: 1 },
				{ kind: "fell-not-judged", cell: "another cell", from: 3, to: 1 },
				{
					kind: "ended-with-work-open",
					cell: "HARBOR",
					undelivered: 1,
					open: 1,
					"hours-since-told": 2,
				},
			],
		});
		const rows = "rows" in counted ? counted.rows : [];
		expect(notHeld(rows, wordsOf(TOLD_COUNT) ?? [], new Set())).toBeUndefined();
	});

	it("says the ends were not kept where no humus was read, and gives none a nought", () => {
		const counted = toldCounted(
			judged(DAY, [told("s-quay", "01:00:00")], undefined),
			undefined,
		);

		const rows = "rows" in counted ? counted.rows : [];
		expect(rows).toHaveLength(1);
		expect(rows[0]).toMatchObject({ ends: "not-kept", holds: "yes" });
		expect(Object.keys(rows[0] ?? {})).not.toContain("ended");
		expect(notHeld(rows, wordsOf(TOLD_COUNT) ?? [], new Set())).toBeUndefined();
	});
});

/** Places that take every session as this realm's, and the realm as work. */
const OURS = { ours: () => true, notWork: () => undefined };

describe("toldOfDay", () => {
	it("reads the day beside the days before it and the machine's own ends", () => {
		const state = folder();
		const readings = join(state, "readings");
		const humus = join(state, "humus");
		keeps(readings, "2026-12-12", [
			told("s-quay", "2026-12-12T09:00:00.000Z", { landings: 6 }),
		]);
		keeps(readings, DAY, [
			told("s-quay", "01:00:00", { landings: 2 }),
			"not a line",
		]);
		keeps(readings, "2026-12-18", [told("s-quay", "2026-12-18T01:00:00.000Z")]);
		keeps(join(humus, "kestrel"), DAY, [
			ended("s-quay", `${DAY}T03:00:00+00:00`),
		]);

		const { section, counted } = toldOfDay(DAY, {
			readings,
			humus,
			machine: "kestrel",
			...OURS,
		});

		expect(section).toContain(
			`## What Sessions Were Told of Their Own Record, ${DAY}\n`,
		);
		expect(section).toContain("- Sayings: 1, to 1 sessions of 1 cells");
		expect(section).toContain(
			"- Sayings with fewer landings than the one before, under one mission: 1 (HARBOR 6 to 2)",
		);
		expect(section).toContain(
			"- Sayings that say their mission's time, by which a fall is judged: 1 of 1",
		);
		expect(section).toContain(
			"- Ended with work of the person's open: 1 (HARBOR, open 1, told 2 hours before)",
		);
		expect(section).toContain("It does not hold.");
		expect(counted).toMatchObject({
			name: TOLD_COUNT,
			day: DAY,
			rows: [
				{ kind: "day", readings: 1, "landings-fell": 1, ended: 1 },
				{ kind: "landings-fell", cell: "HARBOR", from: 6, to: 2 },
				{ kind: "ended-with-work-open", cell: "HARBOR" },
			],
		});
	});

	it("says a day with no saying and no humus as it is, and offers its noughts", () => {
		const state = folder();

		const { section, counted } = toldOfDay(DAY, {
			readings: join(state, "readings"),
			humus: join(state, "humus"),
			machine: "kestrel",
			...OURS,
		});

		expect(section).toContain("- Sayings: 0, to 0 sessions of 0 cells");
		expect(section).toContain(
			"This machine keeps no humus, so no end of the day is read.",
		);
		expect(counted).toMatchObject({
			rows: [{ kind: "day", readings: 0, ends: "not-kept" }],
		});
	});

	it("sets aside the sayings and ends of sessions this realm's record doesn't name", () => {
		const state = folder();
		const readings = join(state, "readings");
		const humus = join(state, "humus");
		keeps(readings, DAY, [
			told("s-quay", "01:00:00"),
			told("s-other", "01:00:00", { when: "start", cell: "PIERCE" }),
			told("s-other", "02:00:00", { when: "start", cell: "PIERCE" }),
		]);
		keeps(join(humus, "kestrel"), DAY, [
			ended("s-other", `${DAY}T03:00:00+00:00`),
		]);

		const { section, counted } = toldOfDay(DAY, {
			readings,
			humus,
			machine: "kestrel",
			ours: (session) => session === "s-quay",
			notWork: () => undefined,
		});

		expect(section).toContain("- Sayings: 1, to 1 sessions of 1 cells");
		expect(section).toContain(
			"Set aside, as of sessions this realm's record of sessions doesn't name: 2 sayings and 1 ends.",
		);
		expect(section).toContain("It holds.");
		expect(counted).toMatchObject({
			rows: [{ kind: "day", readings: 1, ended: 0, holds: "yes" }],
		});
	});

	it("offers nothing where the machine's first realm is not the work realm", () => {
		const state = folder();

		const { counted } = toldOfDay(DAY, {
			readings: join(state, "readings"),
			humus: join(state, "humus"),
			machine: "kestrel",
			ours: () => true,
			notWork: () => "this machine's sessions are not the work realm's",
		});

		expect(counted).toEqual({
			name: TOLD_COUNT,
			leftOut: "this machine's sessions are not the work realm's",
		});
	});
});
