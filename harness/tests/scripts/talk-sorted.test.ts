/**
 * What the most-addressed cells were sent on a day, sorted by what it
 * asks of them, and how much of the day a program wrote: read from the
 * messages on disk, and offered as counts that say no message's words.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Said } from "../../scripts/cell-load.ts";
import { notHeld, wordsOf } from "../../scripts/counts-shared.ts";
import {
	formatTalk,
	kindOf,
	lineOf,
	sorted,
	TALK_COUNT,
	talkCounted,
	talkOfDay,
} from "../../scripts/talk-sorted.ts";

const DAY = "2026-12-16";
const SHA = "0123456789abcdef0123456789abcdef01234567";

/** A message as the mesh keeps one, said at `hour` of the day. */
function said(
	from: string,
	to: readonly string[],
	text: string,
	intent = "fyi",
	hour = 4,
): Said {
	return {
		at: `${DAY}T${String(hour).padStart(2, "0")}:00:00.000Z`,
		from,
		to: [...to],
		intent,
		text,
	};
}

const MOVER = `[said on kestrel, a worker machine] [By a program on the hub, said from there under the name of SKIFF1; not typed by that session.]\nOSPREY's mover (said 04:00:01Z): kestrl-s2-01234567 is taken from your inbox and started through the door of run room tern at 16 cores.`;
const ENDED =
	"OSPREY's program (said at 04:20:01Z): kestrl-s2-01234567 on room tern ended: rc=0 END 2026-12-16T04:20:00Z";

describe("kindOf", () => {
	it("reads a round a program could do as an errand, whoever's yes rides with it", () => {
		expect(
			kindOf(
				said(
					"KESTRL",
					["@OSPREY"],
					`please gate widgets#12 at ${SHA}`,
					"question",
				),
			),
		).toBe("errand");
		expect(
			kindOf(
				said(
					"KESTRL",
					["@OSPREY"],
					`TERN00's yes is abc12345; the new whole sha is ${SHA}. Will you lay it?`,
					"question",
				),
			),
		).toBe("errand");
		expect(kindOf(said("SKIFF1", ["@OSPREY"], ENDED))).toBe("errand");
	});

	it("reads what reports and asks nothing as news", () => {
		expect(kindOf(said("KESTRL", ["@OSPREY"], " read "))).toBe("news");
		expect(
			kindOf(
				said(
					"KESTRL",
					["@OSPREY", "@TERN00", "@SKIFF1"],
					"the harbour's lamp is lit since noon",
				),
			),
		).toBe("news");
		expect(
			kindOf(
				said(
					"KESTRL",
					["@OSPREY"],
					"A MERGE, NOT A DELIVERY: widgets#12 is on main",
				),
			),
		).toBe("news");
	});

	it("tells a question that wants a yes from one about the cell's own work", () => {
		expect(
			kindOf(
				said(
					"KESTRL",
					["@OSPREY"],
					"may I take the quay's west berth?",
					"question",
				),
			),
		).toBe("ruling");
		expect(
			kindOf(
				said(
					"KESTRL",
					["@OSPREY"],
					"what did the tide table read at noon?",
					"question",
				),
			),
		).toBe("question");
	});

	it("leaves a line to one cell that no pattern reads as other", () => {
		expect(
			kindOf(said("KESTRL", ["@OSPREY"], "the lamp is lit since noon")),
		).toBe("other");
	});
});

describe("lineOf", () => {
	it("names a program's line by what it tells, and a session's as none", () => {
		expect(lineOf(said("SKIFF1", ["@OSPREY"], MOVER))).toBe("run-taken");
		expect(lineOf(said("SKIFF1", ["@OSPREY"], ENDED))).toBe("run-ended");
		expect(
			lineOf(
				said(
					"SKIFF1",
					["@OSPREY"],
					"OSPREY's mover (said 04:00:01Z): kestrl-s2-01234567's stop file stood in your inbox before the run was taken",
				),
			),
		).toBe("run-not-placed");
		expect(
			lineOf(
				said(
					"mycelium@kestrel",
					["@OSPREY"],
					"[said on kestrel, a worker machine] TERN0000 stands on skiff as the cell you asked for: held there as 0123abcd",
					"finding",
				),
			),
		).toBe("stands-as");
		expect(
			lineOf(
				said(
					"KESTRL",
					["#repo/widgets"],
					"KESTRL landed widgets#12, A Lamp. Said by the mesh; feedback to KESTRL.",
				),
			),
		).toBe("landing-note");
		expect(
			lineOf(
				said(
					"mycelium@kestrel",
					["@OSPREY"],
					"A lane you started or own has sat idle",
					"finding",
				),
			),
		).toBe("lane-idle");
		const told: [string, string, string][] = [
			[
				"OSPREY",
				'From TERN00 (its message 0123abcd), word for word; whole within a minute: "the lamp"',
				"passed-on",
			],
			[
				"OSPREY",
				"OSPREY's pass-on script passes on, whole and word for word, from TERN00",
				"passed-on",
			],
			[
				"SKIFF1",
				"OSPREY's stall teller (a program, 04:00Z): YOUR ROOM is slow",
				"stall",
			],
			[
				"SKIFF1",
				"OSPREY's disk watch (a program; read 04:00:00Z): room tern is at 71%",
				"disk-watch",
			],
			[
				"OSPREY",
				"OSPREY's program to KESTRL and TERN00 on 0123abcd: the copy ended rc=0",
				"program-to-cell",
			],
			[
				"mycelium@kestrel",
				"slack: 3 asked of you, up from 2; ",
				"asked-of-you",
			],
		];
		for (const [from, words, line] of told) {
			expect(lineOf(said(from, ["@KESTRL"], words))).toBe(line);
		}
		expect(
			lineOf(
				said("mycelium@kestrel", ["@OSPREY"], "something else", "finding"),
			),
		).toBe("other-line");
		expect(
			lineOf(said("KESTRL", ["@OSPREY"], "the lamp is lit")),
		).toBeUndefined();
	});
});

describe("sorted", () => {
	const day = [
		said("KESTRL", ["@OSPREY"], `please gate widgets#12 at ${SHA}`, "question"),
		said("TERN00", ["@OSPREY"], "may I take the west berth?", "question", 5),
		said("TERN00", ["@OSPREY", "@KESTRL"], "the lamp is lit", "fyi", 5),
		said("SKIFF1", ["@OSPREY"], MOVER, "fyi", 5),
		said("SKIFF1", ["@OSPREY"], ENDED, "fyi", 5),
		said("OSPREY", ["@KESTRL"], "gated", "fyi", 6),
		said("OSPREY", ["#repo/widgets"], "to the group alone", "fyi", 6),
	];

	it("counts what each most-addressed cell heard, alone, by kind and in its worst hour", () => {
		const talk = sorted(day, 1);
		expect(talk.messages).toBe(7);
		expect(talk.byProgram).toBe(2);
		expect(talk.cells).toEqual([
			{
				cell: "OSPREY",
				heard: 5,
				alone: 4,
				said: 2,
				saidByProgram: 0,
				askers: 3,
				byProgram: 2,
				mostInAnHour: 4,
				kinds: { news: 0, errand: 2, ruling: 1, question: 0, other: 2 },
			},
		]);
		expect(talk.lines).toEqual(
			new Map([
				["run-taken", 1],
				["run-ended", 1],
			]),
		);
	});

	it("says the share of the day that was to or from its busiest addresses", () => {
		const talk = sorted(day, 2);
		expect(talk.busiest.slice(0, 3)).toEqual([
			{
				cell: "OSPREY",
				touched: 7,
				said: 2,
				saidByProgram: 0,
				heard: 5,
				heardByProgram: 2,
			},
			{
				cell: "KESTRL",
				touched: 3,
				said: 1,
				saidByProgram: 0,
				heard: 2,
				heardByProgram: 0,
			},
			{
				cell: "SKIFF1",
				touched: 2,
				said: 2,
				saidByProgram: 2,
				heard: 0,
				heardByProgram: 0,
			},
		]);
		// Every message names OSPREY at one end or the other.
		expect(talk.throughBusiest).toBe(7);
		expect(sorted([], 8)).toEqual({
			messages: 0,
			byProgram: 0,
			busiest: [],
			throughBusiest: 0,
			cells: [],
			lines: new Map(),
		});
	});

	it("is a section that names cells and counts, and none of a message's words", () => {
		const section = formatTalk(DAY, sorted(day, 1));
		expect(section).toContain(`## What the Busiest Cells Were Sent, ${DAY}`);
		expect(section).toContain(
			"2 of 7 messages (28.6%) were written by a program",
		);
		expect(section).toContain(
			"7 (100.0%) were to or from the busiest five addresses (aim under 15%)",
		);
		// The busiest, by what each said and heard, and how much of it a program wrote.
		expect(section).toContain("\n| OSPREY | 7 | 2 | 0 | 5 | 2 |\n");
		expect(section).toContain("\n| SKIFF1 | 2 | 2 | 2 | 0 | 0 |\n");
		expect(section).toContain(
			"\n| OSPREY | 5 | 4 | 2 | 0 | 3 | 2 | 4 | 0 | 2 | 1 | 0 | 2 |\n",
		);
		expect(section).toContain("run-ended 1, run-taken 1.");
		expect(section).not.toContain("berth");
		expect(formatTalk(DAY, sorted([], 8))).toContain("holds no message");
	});
});

describe("talkCounted", () => {
	it("offers rows the folder of counts holds, a sender that is no cell named as a program", () => {
		const talk = sorted(
			[
				said("mycelium@kestrel", ["@OSPREY"], "something else", "finding"),
				said("mycelium@kestrel", ["@OSPREY"], "something else", "finding"),
				said("KESTRL", ["@OSPREY"], "the lamp is lit"),
			],
			1,
		);
		const counted = talkCounted(DAY, talk, () => "work");
		if ("leftOut" in counted) throw new Error(counted.leftOut);
		expect(counted.name).toBe(TALK_COUNT);
		expect(counted.rows).toEqual([
			{
				kind: "day",
				day: DAY,
				messages: 3,
				"by-program": 2,
				"through-five": 3,
			},
			{
				kind: "busiest",
				cell: "OSPREY",
				count: 3,
				said: 0,
				"said-by-program": 0,
				heard: 3,
				"by-program": 2,
			},
			{
				kind: "busiest",
				cell: "a program",
				count: 2,
				said: 2,
				"said-by-program": 2,
				heard: 0,
				"by-program": 0,
			},
			{
				kind: "busiest",
				cell: "KESTRL",
				count: 1,
				said: 1,
				"said-by-program": 0,
				heard: 0,
				"by-program": 0,
			},
			{
				kind: "cell",
				cell: "OSPREY",
				heard: 3,
				alone: 3,
				said: 0,
				"said-by-program": 0,
				askers: 2,
				"by-program": 2,
				"most-in-an-hour": 3,
				news: 0,
				errand: 0,
				ruling: 0,
				question: 0,
				other: 3,
			},
			{ kind: "line", line: "other-line", count: 2 },
		]);
		expect(
			notHeld(counted.rows, wordsOf(TALK_COUNT) ?? [], undefined),
		).toBeUndefined();
	});

	it("offers nothing where the mesh read is not the work realm's", () => {
		expect(talkCounted(DAY, sorted([], 8), () => "harbour")).toEqual({
			name: TALK_COUNT,
			leftOut: "this machine's mesh is not the work realm's",
		});
		expect(talkCounted(DAY, sorted([], 8), () => undefined)).toEqual({
			name: TALK_COUNT,
			leftOut: "this machine's mesh is not the work realm's",
		});
	});
});

describe("talkOfDay", () => {
	const made: string[] = [];
	afterEach(() => {
		for (const one of made.splice(0)) {
			rmSync(one, { recursive: true, force: true });
		}
	});

	it("reads the day's messages from its folder and the top, each once", () => {
		const mesh = mkdtempSync(join(tmpdir(), "talk-sorted-"));
		made.push(mesh);
		mkdirSync(join(mesh, "messages", DAY), { recursive: true });
		const file = (id: string, one: Said) => JSON.stringify({ id, ...one });
		const gate = said(
			"KESTRL",
			["@OSPREY"],
			`please gate widgets#12 at ${SHA}`,
			"question",
		);
		writeFileSync(join(mesh, "messages", DAY, "1-a.json"), file("1-a", gate));
		writeFileSync(join(mesh, "messages", "1-a.json"), file("1-a", gate));
		writeFileSync(
			join(mesh, "messages", "2-b.json"),
			file("2-b", said("SKIFF1", ["@OSPREY"], ENDED)),
		);
		writeFileSync(
			join(mesh, "messages", "3-c.json"),
			file("3-c", { ...gate, at: "2026-12-17T04:00:00.000Z" }),
		);
		writeFileSync(
			join(mesh, "messages", "4-d.json"),
			JSON.stringify({
				id: "4-d",
				at: `${DAY}T04:00:00.000Z`,
				from: "KESTRL",
				to: ["@OSPREY"],
			}),
		);
		writeFileSync(join(mesh, "messages", "5-e.json"), "{ half");

		const { section, counted } = talkOfDay(DAY, 8, mesh, () => "work");
		expect(section).toContain(
			"1 of 3 messages (33.3%) were written by a program",
		);
		if ("leftOut" in counted) throw new Error(counted.leftOut);
		expect(counted.rows[0]).toEqual({
			kind: "day",
			day: DAY,
			messages: 3,
			"by-program": 1,
			"through-five": 3,
		});
	});
});
