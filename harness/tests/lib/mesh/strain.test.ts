/**
 * A cell's own overload read as a strain: what counts as put to a
 * cell, where the bars stand, the words its need says and the record
 * kept of each move.
 */

import {
	existsSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { Message } from "../../../lib/mesh/message.ts";
import {
	easedFrom,
	forgetStrains,
	heardBy,
	keepStrain,
	MOST_FROM_ONE,
	medianHeard,
	NEED_PUT,
	needPutInLog,
	notOffered,
	OFFERED_UNDER,
	OVERLOADED_BY,
	OVERLOADED_FROM,
	OVERLOADED_TIMES,
	overloadedKey,
	overloadSaid,
	putToEach,
	type StrainLine,
	soughtOf,
	standsIn,
	standsOverloaded,
	strainFile,
	strainsKept,
	weighed,
} from "../../../lib/mesh/strain.ts";

/** Noon UTC on the day every line here is kept. */
const AT = Date.UTC(2026, 11, 16, 12, 0, 0);

/** A message to these groups. */
const to = (...groups: string[]) => ({ to: groups });

/** A whole message from `from` to these groups. */
function sent(from: string, groups: string[], more = {}): Message {
	return {
		v: 1,
		id: `${AT}-${from}-1-0000`,
		at: "2026-12-16T12:00:00.000Z",
		from,
		to: groups,
		intent: "fyi",
		text: "a word",
		pid: 1,
		...more,
	};
}

/** `count` messages from `from` to `address`. */
function many(count: number, from: string, address: string): Message[] {
	return Array.from({ length: count }, () => sent(from, [`@${address}`]));
}

describe("what is counted as put to a cell", () => {
	it("counts for nobody a message that names more cells than one is put to", () => {
		const many = ["@AAAAAA", "@BBBBBB", "@CCCCCC", "@DDDDDD", "@EEEEEE"];

		expect([...heardBy([to(...many)]).keys()]).toHaveLength(many.length);
		expect([...heardBy([to(...many, "@FFFFFF")])]).toEqual([]);
	});

	it("counts each address a message names once, and no group", () => {
		const by = heardBy([
			to("@KESTRL"),
			to("@KESTRL", "@OSPREY", "#quest/kestrl"),
			to("@KESTRL", "@KESTRL"),
			to("#all"),
		]);

		expect([...by]).toEqual([
			["KESTRL", 3],
			["OSPREY", 1],
		]);
	});

	it("takes the upper middle cell as the median, and one where none was sent", () => {
		expect(
			medianHeard(
				new Map([
					["A", 1],
					["B", 9],
					["C", 4],
					["D", 6],
				]),
			),
		).toBe(6);
		expect(medianHeard(new Map())).toBe(1);
	});
});

describe("what a cell was put, weighed against the other cells", () => {
	const live = (address: string) => address !== "NOCELL";

	it("counts what is put to any of its addresses once, and who put it", () => {
		const cell = weighed(
			[
				sent("OSPREY", ["@KESTRL", "@KESTR2"]),
				sent("OSPREY", ["@KESTR2"]),
				sent("TERN01", ["@KESTRL"]),
				sent("KESTRL", ["@KESTR2"]),
				sent("TERN01", ["#all"]),
			],
			["KESTRL", "KESTR2"],
			live,
		);

		expect(cell).toMatchObject({ heard: 3, by: 2 });
	});

	it("counts apart what asks something of it, a question or a finding", () => {
		const cell = weighed(
			[
				sent("OSPREY", ["@KESTRL"], { intent: "question" }),
				sent("TERN01", ["@KESTRL"], { intent: "finding" }),
				sent("TERN01", ["@KESTRL"]),
				sent("OSPREY", ["@TERN01"], { intent: "question" }),
				sent("OSPREY", ["#all"], { intent: "question" }),
			],
			["KESTRL"],
			live,
		);

		expect(cell).toMatchObject({ heard: 3, asks: 2 });
	});

	it("names the three senders that put it the most, the most first", () => {
		const cell = weighed(
			[
				...many(2, "TERN01", "KESTRL"),
				...many(4, "SKIFF1", "KESTRL"),
				...many(2, "OSPREY", "KESTRL"),
				...many(1, "HARBOR", "KESTRL"),
			],
			["KESTRL"],
			live,
		);

		expect(cell.most, "two that sent as many go by address").toEqual([
			{ from: "SKIFF1", sent: 4 },
			{ from: "OSPREY", sent: 2 },
			{ from: "TERN01", sent: 2 },
		]);
	});

	it("takes the median of the other cells, its own count left out", () => {
		const cell = weighed(
			[
				...many(9, "OSPREY", "KESTRL"),
				...many(1, "OSPREY", "SKIFF1"),
				...many(2, "OSPREY", "TERN01"),
				...many(3, "KESTRL", "OSPREY"),
			],
			["KESTRL"],
			live,
		);

		// With its own nine among them the upper middle of four is three.
		expect(cell).toMatchObject({ heard: 9, median: 2, cells: 3 });
	});

	it("takes no address into the median that no live cell answers to", () => {
		const cell = weighed(
			[...many(40, "OSPREY", "NOCELL"), ...many(2, "OSPREY", "TERN01")],
			["KESTRL"],
			live,
		);

		expect(cell).toMatchObject({ median: 2, cells: 1 });
	});

	it("counts for nobody what crossed from another realm or bears a receptor's name", () => {
		const cell = weighed(
			[
				sent("OSPREY", ["@KESTRL"], { fromRealm: "home" }),
				sent("reader@osprey", ["@KESTRL"]),
				sent("OSPREY", ["@TERN01"], { fromRealm: "home" }),
			],
			["KESTRL"],
			live,
		);

		expect(cell).toEqual({
			heard: 0,
			spread: 0,
			asks: 0,
			by: 0,
			most: [],
			median: 1,
			cells: 0,
		});
	});

	it("counts for nobody what a node or the person said, which no cell's address signs", () => {
		const cell = weighed(
			[
				sent("mycelium@osprey", ["@KESTRL"]),
				sent("person", ["@KESTRL"]),
				sent("mycelium@osprey", ["@TERN01"]),
			],
			["KESTRL"],
			live,
		);

		expect(cell).toMatchObject({ heard: 0, by: 0, cells: 0 });
	});

	it("counts toward the bar no more of one sender's lines than a funnel's share", () => {
		const cell = weighed(
			[
				...many(200, "OSPREY", "KESTRL"),
				...many(2, "TERN01", "KESTRL"),
				...many(MOST_FROM_ONE, "SKIFF1", "KESTRL"),
			],
			["KESTRL"],
			live,
		);

		expect(cell).toMatchObject({
			heard: 202 + MOST_FROM_ONE,
			spread: 2 * MOST_FROM_ONE + 2,
			by: 3,
		});
	});
});

describe("what asks something of a cell in an hour", () => {
	const own = ["AAAAAA"];
	const asks = (from: string, intent: string, more = {}) =>
		sent(from, ["@AAAAAA"], { intent, ...more });

	it("counts the questions and findings put to it by address, and the cells that put them", () => {
		const hour = [
			asks("BBBBBB", "question"),
			asks("BBBBBB", "finding"),
			asks("CCCCCC", "question"),
		];

		expect(soughtOf(hour, own, AT)).toEqual({ count: 3, by: 2 });
	});

	it("counts no news, none put to a group or to another, and none of its own or a node's", () => {
		const hour = [
			asks("BBBBBB", "fyi"),
			sent("BBBBBB", ["#repo/core"], { intent: "question" }),
			sent("BBBBBB", ["@CCCCCC"], { intent: "question" }),
			asks("AAAAAA", "question"),
			asks("mycelium@skiff", "question"),
			asks("BBBBBB", "question", { fromRealm: "home" }),
		];

		expect(soughtOf(hour, own, AT)).toEqual({ count: 0, by: 0 });
	});

	it("counts none stamped over an hour before", () => {
		const stamped = (at: number) =>
			asks("BBBBBB", "question", { at: new Date(at).toISOString() });
		const hour = [stamped(AT - 3_600_001), stamped(AT - 3_599_000)];

		expect(soughtOf(hour, own, AT)).toEqual({ count: 1, by: 1 });
	});
});

describe("where a cell stands overloaded", () => {
	const at = (spread: number, median: number, by = OVERLOADED_BY) => ({
		spread,
		median,
		by,
	});

	it("stands from the floor up, where that is the bar's times the median", () => {
		expect(standsOverloaded(at(OVERLOADED_FROM, 6)), "at the floor").toBe(true);
		expect(
			standsOverloaded(at(OVERLOADED_FROM - 1, 6)),
			"one under the floor",
		).toBe(false);
	});

	it("stands for no cell a loud realm's median cell is near", () => {
		const median = OVERLOADED_FROM / OVERLOADED_TIMES + 1;

		expect(
			standsOverloaded(at(OVERLOADED_FROM, median)),
			"at the floor, under the median's times",
		).toBe(false);
		expect(
			standsOverloaded(at(median * OVERLOADED_TIMES, median)),
			"at the median's times",
		).toBe(true);
	});

	it("stands for no cell that fewer senders than a funnel's put it all", () => {
		expect(
			standsOverloaded(at(OVERLOADED_FROM * 3, 1, OVERLOADED_BY - 1)),
			"three times the floor from one sender too few",
		).toBe(false);
	});

	it("takes a funnel's share to be the floor shared among the fewest senders", () => {
		expect(MOST_FROM_ONE * OVERLOADED_BY).toBe(OVERLOADED_FROM);
	});

	it("eases only under half the floor", () => {
		expect(easedFrom(OVERLOADED_FROM / 2), "at half the floor").toBe(false);
		expect(easedFrom(OVERLOADED_FROM / 2 - 1), "one under half").toBe(true);
	});
});

describe("which cell found is offered an overloaded cell's load", () => {
	it("is one that shares two words of the work and is put under half the bar", () => {
		expect(
			notOffered({ cell: "SKIFF1", by: ["funnel", "web"], heard: 29 }),
		).toBeUndefined();
	});

	it("is none that shares one word alone, or none, and says which", () => {
		expect(notOffered({ cell: "SKIFF1", by: ["work"], heard: 0 })).toBe(
			"SKIFF1 shares one word alone of this cell's work (work), too little to offer its load by",
		);
		expect(notOffered({ cell: "SKIFF1", by: [], heard: 0 })).toBe(
			"SKIFF1 shares no word, too little to offer its load by",
		);
	});

	it("is none that was itself put half the bar in the hour", () => {
		expect(
			notOffered({
				cell: "SKIFF1",
				by: ["funnel", "web"],
				heard: OFFERED_UNDER,
			}),
		).toBe(
			`SKIFF1 was itself sent ${OFFERED_UNDER} messages by address in the last hour, too many to offer more to`,
		);
	});

	it("is weighed by what each cell was put by its own realm's cells", () => {
		const each = putToEach([
			sent("HARBOR", ["@SKIFF1"]),
			sent("TERN01", ["@SKIFF1", "@KESTRL"]),
			sent("OSPREY", ["@SKIFF1"], { fromRealm: "home" }),
		]);

		expect([...each]).toEqual([
			["SKIFF1", 2],
			["KESTRL", 1],
		]);
	});
});

describe("what an overloaded cell's need says", () => {
	const said = overloadSaid({
		cell: "KESTRL",
		heard: 73,
		median: 6,
		by: 31,
		asks: 20,
		session: "01a2b3c4-kestrel",
		most: [
			{ from: "OSPREY", sent: 14 },
			{ from: "SKIFF1", sent: 12 },
			{ from: "TERN01", sent: 9 },
		],
	});

	it("says the counts and whose harness put it, with nobody's word", () => {
		expect(said).toContain(
			"KESTRL was sent 73 messages by address in the last hour by 31 cells, where the median cell was sent 6",
		);
		expect(said).toContain("with no turn of its model and nobody's word");
	});

	// A cell started for a lead's overload read 170 KB to learn that 87
	// of 110 asked nothing: the need now says so, and asks for that reading.
	it("says how much of it asks something and how much is news", () => {
		expect(said).toContain(
			"Of them 20 are questions and findings, which ask something of it, and 53 are news, which asks nothing",
		);
	});

	// The need gave its taker no lead: a started cell read a whole hour to
	// learn who sent it, where the harness that put the need had counted.
	it("names the cells that sent it the most, each with its count", () => {
		expect(said).toContain(
			"The most came from OSPREY (14), SKIFF1 (12) and TERN01 (9).",
		);
	});

	it("names one sender alone where one alone sent it", () => {
		const one = overloadSaid({
			cell: "KESTRL",
			heard: 73,
			median: 6,
			by: 1,
			asks: 0,
			session: "01a2b3c4-kestrel",
			most: [{ from: "OSPREY", sent: 73 }],
		});

		expect(one).toContain("The most came from OSPREY (73).");
	});

	// One started cell could read 15 of the 60 put to the cell it was
	// started for, and another none: the need never said where an hour
	// is kept.
	it("says where the hour it asks its taker to read is kept", () => {
		expect(said).toContain(
			"its own log holds it, `mycelium entries 01a2b3c4-kestrel --lean`, and where that is closed to you the mesh's record, `mycelium messages @KESTRL`",
		);
	});

	it("asks for what feeds the flood before any of its load", () => {
		expect(said).toContain(
			"Say once to KESTRL which cells send it the most and for what, and to the cell whose rule or habit sends the most what would stop it",
		);
		expect(said).toContain(
			"Where what is put to KESTRL is its own alone to answer, say that once and end: no cell can take it",
		);
		expect(said).not.toContain("where a part of its work wants a cell");
	});

	it("offers and orders nothing, and asks no answer of its taker", () => {
		expect(said).toContain("It is an offer and orders nothing");
		expect(said).toContain("Send KESTRL nothing that only says you read this");
	});
});

describe("a need a session's own log says its overload put", () => {
	const put = (at: string, need = "KESTRL/mxq2rpv4.f92126a923a4") => ({
		type: "custom",
		customType: NEED_PUT,
		data: { need, at },
	});

	it("stands for a day from when it was put", () => {
		const log = [{ type: "message" }, put("2026-12-16T02:00:00Z")];

		expect(needPutInLog(log, AT), "ten hours on").toBe(
			Date.UTC(2026, 11, 16, 2),
		);
		expect(
			needPutInLog(log, AT + 15 * 3_600_000),
			"a day and an hour on",
		).toBeUndefined();
	});

	it("reads the last of several, and none from a log that holds none", () => {
		const log = [put("2026-12-15T09:00:00Z"), put("2026-12-16T11:00:00Z")];

		expect(needPutInLog(log, AT)).toBe(Date.UTC(2026, 11, 16, 11));
		expect(needPutInLog([{ type: "message" }], AT)).toBeUndefined();
	});

	it("reads none from an entry of another kind or one that says no time", () => {
		const log = [
			{
				type: "custom",
				customType: "another",
				data: { at: "2026-12-16T11:00:00Z" },
			},
			put("when it was put"),
			{ type: "custom", customType: NEED_PUT, data: "a word" },
		];

		expect(needPutInLog(log, AT)).toBeUndefined();
	});
});

describe("the record a strain's moves are kept in", () => {
	let dir: string;
	const key = overloadedKey("KESTRL");
	const stands: StrainLine = {
		at: "2026-12-16T12:00:00Z",
		strain: key,
		moved: "stands",
		heard: 73,
		median: 6,
	};

	beforeEach(() => {
		dir = mkdtempSync(join(tmpdir(), "mesh-strain-"));
	});

	afterEach(() => {
		rmSync(dir, { recursive: true, force: true });
	});

	it("keeps a line a move in its UTC day's file", async () => {
		await keepStrain(dir, AT, stands);

		expect(strainFile(dir, AT)).toBe(join(dir, "strain", "2026-12-16.jsonl"));
		expect(readFileSync(strainFile(dir, AT), "utf8")).toBe(
			`${JSON.stringify(stands)}\n`,
		);
	});

	it("reads back the day's lines and the day before's, passing over a torn one", async () => {
		await keepStrain(dir, AT - 24 * 3_600_000, { ...stands, heard: 61 });
		await keepStrain(dir, AT, stands);
		writeFileSync(strainFile(dir, AT), '{"at":"2026-12-16T12:0', {
			flag: "a",
		});

		const kept = await strainsKept(dir, AT);

		expect(kept.map((line) => line.heard)).toEqual([61, 73]);
	});

	it("keeps nothing read where no day's file is there", async () => {
		expect(await strainsKept(dir, AT)).toEqual([]);
	});

	it("says a strain stands from its last stands line until it eased", () => {
		const needed: StrainLine = {
			at: "2026-12-16T12:00:05Z",
			strain: key,
			moved: "needed",
			need: "KESTRL/abc.123456",
			took: "OSPREY",
		};
		const eased: StrainLine = {
			at: "2026-12-16T13:10:00Z",
			strain: key,
			moved: "eased",
			heard: 12,
			stood: 4200,
			why: "fell",
		};
		const other = { ...stands, strain: overloadedKey("OSPREY") };

		const stood = Date.parse(stands.at);

		expect(standsIn([other], key, AT), "another cell's").toEqual({
			needed: false,
		});
		expect(standsIn([stands], key, AT)).toEqual({
			since: stood,
			said: stood,
			tried: 0,
			needed: false,
		});
		expect(standsIn([stands, needed], key, AT)).toEqual({
			since: stood,
			said: stood,
			tried: 0,
			needed: true,
		});
		expect(standsIn([stands, needed, eased], key, AT)).toEqual({
			needed: true,
		});
	});

	it("reads a strain kept under any address its cell answers to", () => {
		const other = overloadedKey("KESTR2");

		expect(standsIn([stands], [other, key], AT)).toMatchObject({
			since: Date.parse(stands.at),
		});
		expect(standsIn([stands], [other], AT)).toEqual({ needed: false });
	});

	it("keeps when it first stood where a later day says it stands again", () => {
		const first = { ...stands, at: "2026-12-15T22:00:00Z" };
		const again = { ...stands, since: first.at };

		expect(standsIn([first, again], key, AT)).toMatchObject({
			since: Date.parse(first.at),
			said: Date.parse(again.at),
		});
		expect(
			standsIn([again], key, AT),
			"the first day's file let go",
		).toMatchObject({
			since: Date.parse(first.at),
			said: Date.parse(again.at),
		});
	});

	it("counts a need being put that no later line answers as put", () => {
		const putting: StrainLine = {
			at: "2026-12-16T12:00:01Z",
			strain: key,
			moved: "putting",
			need: "KESTRL/abc.123456",
		};
		const none: StrainLine = {
			at: "2026-12-16T12:00:02Z",
			strain: key,
			moved: "unneeded",
			need: "KESTRL/abc.123456",
			why: "no node answered",
		};

		expect(
			standsIn([stands, putting], key, AT + 60_000),
			"its outcome never kept",
		).toMatchObject({ needed: true, tried: 0 });
		expect(
			standsIn([stands, putting, none], key, AT + 60_000),
			"answered with none",
		).toMatchObject({ needed: false, tried: 1 });
	});

	it("counts what held a need back as no try, and says why while it is the newest", () => {
		const held: StrainLine = {
			at: "2026-12-16T12:00:01Z",
			strain: key,
			moved: "unneeded",
			why: "a stop of the person's stands",
			held: true,
		};

		expect(standsIn([stands, held, held, held], key, AT + 60_000)).toEqual({
			since: Date.parse(stands.at),
			said: Date.parse(stands.at),
			tried: 0,
			needed: false,
			held: "a stop of the person's stands",
		});
		expect(
			standsIn([held, stands], key, AT + 60_000).held,
			"a later line of another kind",
		).toBeUndefined();
	});

	it("counts the tries since it stood that put no need", () => {
		const unneeded: StrainLine = {
			at: "2026-12-16T12:00:05Z",
			strain: key,
			moved: "unneeded",
			why: "no node answered",
		};

		const lines = [unneeded, stands, unneeded, unneeded];

		expect(standsIn(lines, key, AT + 60_000)).toMatchObject({ tried: 2 });
		expect(
			standsIn(lines, key, AT + 25 * 3_600_000).tried,
			"a day on, the tries are the new day's",
		).toBe(0);
	});

	it("counts a need for the day after it was put, whatever the calendar says", () => {
		const late: StrainLine = {
			at: "2026-12-15T23:58:00Z",
			strain: key,
			moved: "needed",
			need: "KESTRL/abc.123456",
			took: "OSPREY",
		};
		const midnight = Date.UTC(2026, 11, 16, 0, 3, 0);

		expect(
			standsIn([late], key, midnight),
			"five minutes on, past midnight",
		).toEqual({ needed: true });
		expect(
			standsIn([late], key, midnight + 24 * 3_600_000),
			"a day and five minutes on",
		).toEqual({ needed: false });
	});

	it("lets go of a day's file once its day ended before the time asked", async () => {
		await keepStrain(dir, AT, stands);
		const dayEnd = Date.UTC(2026, 11, 17);

		forgetStrains(dir, dayEnd - 1);
		expect(existsSync(strainFile(dir, AT)), "its day not yet over").toBe(true);
		forgetStrains(dir, dayEnd);
		expect(existsSync(strainFile(dir, AT)), "its day over").toBe(false);
	});
});
