/**
 * The asks that reached the person, written by each machine where a
 * run from another reads them and read from every machine's file of
 * the day.
 */
import { describe, expect, it } from "vitest";
import { tally } from "../../scripts/ask-sensor.ts";
import {
	asksOffered,
	asksRealmSection,
	dayIn,
	readRealm,
	renderRealm,
	sharedAsks,
} from "../../scripts/asks-of-realm.ts";
import { notHeld, wordsOf } from "../../scripts/counts-shared.ts";

const DAY = "2026-12-15";

/** Three days of one machine: an ask sent back as the session's own, then quiet. */
const days = tally(
	[
		{
			asks: [
				{
					session: "session",
					at: Date.parse("2026-12-14T09:00:00Z"),
					how: "needs-you",
					said: "may I rename it.",
					kind: "go-ahead",
					outcome: "yours-to-settle",
					restated: 0,
				},
				{
					session: "session",
					at: Date.parse(`${DAY}T09:00:00Z`),
					how: "look",
					said: "does the page read right.",
					kind: "taste",
					outcome: "not-understood",
					restated: 0,
				},
			],
			sentBack: [
				{ session: "session", at: Date.parse("2026-12-14T09:05:00Z") },
			],
			heldFirst: [
				{
					session: "session",
					at: Date.parse(`${DAY}T10:00:00Z`),
					said: "may I merge it.",
					kind: "go-ahead",
					next: "went-on",
				},
			],
			lines: 2,
		},
	],
	Date.parse("2026-12-14"),
	Date.parse("2026-12-16T01:00:00Z"),
);

/** A machine's file of the day, as its count writes it. */
function file(over: Record<string, unknown> = {}, asks = 3): string {
	return JSON.stringify({
		schema: "pi.counts/1",
		section: "asks-reached",
		day: DAY,
		rows: [
			{ kind: "day", day: "2026-12-14", asks: 40, settleable: 9 },
			{
				kind: "day",
				day: DAY,
				asks,
				settleable: 1,
				"why-ask-me": 1,
				"not-understood": 2,
				"held-first": 4,
				"went-on": 1,
			},
		],
		...over,
	});
}

describe("a machine's days, where a run from another machine reads them", () => {
	const shared = sharedAsks(days, DAY);

	it("are a row a day up to the closed day, of numbers alone", () => {
		expect(shared.name).toBe("asks-reached");
		expect(shared.day).toBe(DAY);
		expect(shared.rows.map((row) => row.day)).toEqual(["2026-12-14", DAY]);
		expect(shared.rows[0]).toMatchObject({
			kind: "day",
			asks: 1,
			settleable: 1,
			"why-ask-me": 1,
			"yours-to-settle": 1,
			"needs-you": 1,
			"held-first": 0,
		});
		expect(shared.rows[1]).toMatchObject({
			asks: 1,
			settleable: 0,
			"not-understood": 1,
			look: 1,
			"held-first": 1,
			"went-on": 1,
		});
	});

	it("hold only what the section's list lets a count say", () => {
		expect(
			notHeld(shared.rows, wordsOf("asks-reached") ?? [], undefined),
			"why the rows may not be written",
		).toBeUndefined();
	});

	it("stay on a machine whose sessions can't be told apart by realm", () => {
		expect(asksOffered(days, DAY, () => undefined)).toEqual(shared);
		expect(asksOffered(days, DAY, () => "it keeps two realms")).toEqual({
			name: "asks-reached",
			leftOut: "it keeps two realms",
		});
	});
});

describe("a machine's answer", () => {
	it("gives the day's own row", () => {
		expect(dayIn(file(), DAY)).toEqual({
			asks: 3,
			settleable: 1,
			whyAskMe: 1,
			notUnderstood: 2,
			heldFirst: 4,
			wentOn: 1,
		});
	});

	it.each([
		["text that is no file", "{", "its answer is no file of a count"],
		[
			"another count's file",
			file({ section: "waits-on-one" }),
			"its answer is no count of this day",
		],
		[
			"another day's file",
			file({ day: "2026-12-14" }),
			"its answer is no count of this day",
		],
		["a file with no rows", file({ rows: "none" }), "its answer holds no rows"],
		[
			"a file with no row of the day",
			file({ rows: [{ kind: "day", day: "2026-12-14", asks: 1 }] }),
			"its count holds no row of this day",
		],
	])("is unread where it is %s", (_what, answer, why) => {
		expect(dayIn(answer, DAY)).toBe(why);
	});

	it("is unread, with no word of it said, where a row holds a sentence", () => {
		const why = dayIn(
			file({ rows: [{ kind: "day", day: DAY, asks: "may I merge it." }] }),
			DAY,
		);
		expect(why).toContain('the column "asks" of row 1');
		expect(why).not.toContain("merge");
	});
});

describe("the realm's day", () => {
	const ask = async (machine: string) =>
		({
			kestrel: file(),
			osprey: file({}, 10),
			gull: file({ rows: [{ kind: "day", day: DAY, asks: 0 }] }),
			skiff: "not a file",
		})[machine];
	const machines = ["kestrel", "tern", "osprey", "gull", "skiff"];

	it("says the machines with anything by their asks, their sum and who gave none", async () => {
		const report = renderRealm(DAY, await readRealm(machines, DAY, ask));
		expect(report).toContain(
			"# Asks That Reached the Person Across the Realm, 2026-12-15\n",
		);
		expect(report).toContain("3 of the 5 machines asked gave their day.");
		expect(report).toContain(
			[
				"| osprey | 10 | 1 | 1 | 2 | 4 | 1 |",
				"| kestrel | 3 | 1 | 1 | 2 | 4 | 1 |",
				"| **All 3** | 13 | 2 | 2 | 4 | 8 | 2 |",
			].join("\n"),
		);
		expect(report, "a day of none is no row").not.toContain("| gull |");
		expect(report).toContain(
			"1 of them gave a day with no ask and none held.\n",
		);
		expect(report).toContain(
			"- 1: it gave no file of the day, or no answer (tern)\n",
		);
		expect(report).toContain("- 1: its answer is no file of a count (skiff)\n");
	});

	it("is the report under a heading one step down, as a section of the daily measure", async () => {
		const section = await asksRealmSection(DAY, () => ["kestrel"], ask);
		expect(section).toMatch(
			/^## Asks That Reached the Person Across the Realm, 2026-12-15\n/,
		);
		expect(section).toContain("| kestrel | 3 | 1 | 1 | 2 | 4 | 1 |");
		expect(section).not.toMatch(/^# /m);
	});

	it("says a node that lists no machines, and a reading that throws, in the section's place", async () => {
		expect(await asksRealmSection(DAY, () => undefined)).toBe(
			"## Asks That Reached the Person Across the Realm, 2026-12-15\n\nThis machine's node lists no machines to ask.\n",
		);
		expect(
			await asksRealmSection(
				DAY,
				() => ["kestrel"],
				() => Promise.reject(new Error("the node went away")),
			),
		).toContain("Not read this time: the node went away\n");
	});
});
