/**
 * What a cell that ends unfinished leaves: its remains as one message
 * to the cells of its mission, what it keeps of having put them, who
 * took them up, whether the person has their say first, and the line
 * its end is kept as.
 */

import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Message } from "../../../lib/mesh/message.ts";
import { flowFile, keepFlow } from "../../../lib/mesh/own-flow.ts";
import type { OwnReading } from "../../../lib/mesh/own-reading.ts";
import {
	carriedOnLine,
	dropRemains,
	dropRowLaid,
	endedLately,
	endLine,
	hisSayFirst,
	isOwnEndRow,
	isRemainsSaid,
	isUnansweredSaid,
	keepRemains,
	keepRowLaid,
	keepSaid,
	type Remains,
	type RemainsKept,
	remainsKept,
	remainsSaid,
	remainsStand,
	rowLaid,
	rowLaidOn,
	saidAt,
	takenBy,
	unansweredSaid,
} from "../../../lib/mesh/remains.ts";

const REMAINS: Remains = {
	cell: "SKIFF1",
	quest: "QEST-20261215-SKIFF1",
	open: { planUnchecked: 3, liveChildren: 0, changes: 1, waiting: 0 },
	learnt: ["The tide table is cached a day."],
	undone: ["Item 4, the ferry's timetable, stands half written on its branch."],
};

const READING: OwnReading = {
	asker: { by: "cell", address: "HARBOR" },
	open: 4,
	landed: { reached: 0, mergedOnly: 0, unknown: 0 },
	unanswered: [],
	waits: 0,
};

/** Remains put to one cell at five, as a cell keeps that it put them. */
const KEPT_AT_FIVE: RemainsKept = {
	id: "1797400000000-abcd1234",
	to: ["HARBOR"],
	at: "2026-12-16T05:00:00.000Z",
	by: "web",
	said: "REMAINS OF A CELL ENDING UNFINISHED. SKIFF1 means to end.",
};

const made: string[] = [];
afterEach(() => {
	for (const dir of made.splice(0)) {
		rmSync(dir, { recursive: true, force: true });
	}
});

describe("a cell's remains as they are said", () => {
	it("opens as remains, names the cell and its hypha, and counts what its record holds open", () => {
		const said = remainsSaid(REMAINS);
		expect(isRemainsSaid(said), "it opens as remains do").toBe(true);
		expect(said).toContain("SKIFF1");
		expect(said).toContain("QEST-20261215-SKIFF1");
		expect(said).toContain(
			"3 unchecked plan items, 0 live hyphae under it, 1 open change and 0 rows waiting on the person",
		);
	});

	it("counts what it merged that is on no machine of the person's, where that was read", () => {
		const said = remainsSaid({
			...REMAINS,
			open: {
				planUnchecked: 3,
				liveChildren: 0,
				changes: 1,
				waiting: 0,
				undelivered: 2,
			},
		});

		expect(said).toContain(
			"0 rows waiting on the person, with 2 changes merged and on no machine of the person's; the hypha is left open, not sealed.",
		);
		expect(remainsSaid(REMAINS), "unread, it is not said").toContain(
			"0 rows waiting on the person; the hypha is left open, not sealed.",
		);
	});

	it("carries the cell's own words of what it learnt and leaves undone", () => {
		const said = remainsSaid(REMAINS);
		expect(said).toContain("The tide table is cached a day.");
		expect(said).toContain("Item 4, the ferry's timetable");
	});

	it("asks for one answer that takes them up or says to carry on", () => {
		expect(remainsSaid(REMAINS)).toMatch(
			/ONE ANSWER: say what of this you take up, or that it should carry on and with what\./u,
		);
	});

	it("says of a cell on no hypha that no record holds anything of it", () => {
		const said = remainsSaid({ cell: "SKIFF1", learnt: [], undone: [] });
		expect(said).toContain("on no hypha");
		expect(said).toContain("It left no words of its own.");
	});

	it("names what it asks the person, gone from their list as it ends", () => {
		const said = remainsSaid({
			...REMAINS,
			asks: [
				{
					kind: "approval",
					said: "Held for your word: conclude the tide table",
					since: "2026-12-16T16:36:30.000Z",
				},
			],
		});
		expect(said).toContain(
			"It asks the person 1 thing that only it could take an answer to, gone from their list as it ends: «Held for your word: conclude the tide table» (asked 2026-12-16T16:36Z).",
		);
		expect(said, "before what an answer means").toMatch(
			/asks again what still needs their word\. ONE ANSWER:/u,
		);
		expect(remainsSaid(REMAINS), "nothing where it asks nothing").not.toContain(
			"It asks the person",
		);
	});

	it("says a count it could not read as not known, never as none", () => {
		const said = remainsSaid({
			...REMAINS,
			open: {
				planUnchecked: undefined,
				liveChildren: 0,
				changes: 1,
				waiting: 0,
			},
		});
		expect(said).toContain("unchecked plan items not known, 0 live hyphae");
		expect(said).toContain("left open, not sealed");
	});
});

describe("whether the person has their say first", () => {
	it("is so where the record names the person and nothing is known to have reached them", () => {
		expect(
			hisSayFirst({ ...READING, asker: { by: "person" } }, 1),
			"the person's ask, unreached, is theirs to speak to first",
		).toBe(true);
	});

	it("is not so once every landing its record holds is known as reached", () => {
		expect(
			hisSayFirst(
				{
					...READING,
					asker: { by: "person" },
					landed: { reached: 2, mergedOnly: 0, unknown: 0 },
				},
				0,
			),
			"work known to have reached them needs no say",
		).toBe(false);
	});

	it("is so for a record naming nobody only where no cell is live on its mission", () => {
		const unnamed = { ...READING, asker: { by: "nobody" } } as const;
		expect(hisSayFirst(unnamed, 0), "no cell is left to take it").toBe(true);
		expect(hisSayFirst(unnamed, 2), "two cells live may take it").toBe(false);
	});

	it("is never so for a cell's ask, or a session on no hypha", () => {
		expect(hisSayFirst(READING, 0), "a cell's ask is not his").toBe(false);
		expect(
			hisSayFirst({ ...READING, asker: { by: "no-quest" } }, 0),
			"a session on no hypha holds no ask of his",
		).toBe(false);
	});
});

describe("what a cell keeps of having put its remains", () => {
	it("is kept by session and read back whole, then dropped", () => {
		const dir = mkdtempSync(join(tmpdir(), "remains-"));
		made.push(dir);
		const kept = {
			id: "1797400000000-abcd1234",
			to: ["HARBOR"],
			at: "2026-12-16T05:00:00.000Z",
			by: "web" as const,
			said: "REMAINS OF A CELL ENDING UNFINISHED. SKIFF1 means to end.",
		};

		expect(remainsKept(dir, "the-session")).toBeUndefined();
		expect(keepRemains(dir, "the-session", kept), "the remains are kept").toBe(
			true,
		);
		expect(remainsKept(dir, "the-session")).toEqual(kept);
		expect(remainsKept(dir, "another-session")).toBeUndefined();
		dropRemains(dir, "the-session");
		expect(remainsKept(dir, "the-session")).toBeUndefined();
	});

	it("keeps when the row for the person's say was laid, until it is dropped", () => {
		const dir = mkdtempSync(join(tmpdir(), "remains-"));
		made.push(dir);

		expect(rowLaid(dir, "the-session")).toBeUndefined();
		expect(
			keepRowLaid(dir, "the-session", "2026-12-16T05:00:00.000Z", "nobody"),
			"the row's laying is kept",
		).toBe(true);
		expect(rowLaid(dir, "the-session")).toBe("2026-12-16T05:00:00.000Z");
		dropRemains(dir, "the-session");
		expect(rowLaid(dir, "the-session")).toBeUndefined();
	});

	it("keeps who the record named as the row was laid, and names nobody for a mark that says none", () => {
		const dir = mkdtempSync(join(tmpdir(), "remains-"));
		made.push(dir);
		const at = "2026-12-16T05:00:00.000Z";

		expect(rowLaidOn(dir, "the-session")).toBeUndefined();
		keepRowLaid(dir, "the-session", at, "nobody");
		expect(rowLaidOn(dir, "the-session")).toBe("nobody");
		keepRowLaid(dir, "the-session", at, "person");
		expect(rowLaidOn(dir, "the-session")).toBe("person");
		expect(rowLaid(dir, "the-session")).toBe(at);

		// A mark from before this was kept holds a time alone.
		const mark = join(dir, "remains", "the-session.json.row");
		writeFileSync(mark, `${at}\n`);
		expect(rowLaid(dir, "the-session")).toBe(at);
		expect(rowLaidOn(dir, "the-session")).toBeUndefined();
		writeFileSync(mark, `${at}\nJoel\n`);
		expect(rowLaidOn(dir, "the-session")).toBeUndefined();
	});

	it("forgets a row it took back, and nothing else it keeps", () => {
		const dir = mkdtempSync(join(tmpdir(), "remains-"));
		made.push(dir);
		keepRemains(dir, "the-session", KEPT_AT_FIVE);
		keepRowLaid(dir, "the-session", "2026-12-16T05:00:00.000Z", "nobody");
		keepRowLaid(dir, "another-session", "2026-12-16T05:00:00.000Z", "nobody");

		dropRowLaid(dir, "the-session");

		expect(rowLaid(dir, "the-session")).toBeUndefined();
		expect(remainsKept(dir, "the-session")).toEqual(KEPT_AT_FIVE);
		expect(rowLaid(dir, "another-session")).toBeDefined();
	});

	it("reads a torn or foreign file as nothing kept", () => {
		const dir = mkdtempSync(join(tmpdir(), "remains-"));
		made.push(dir);
		keepRemains(dir, "the-session", {
			id: "1797400000000-abcd1234",
			to: [],
			at: "not a time",
			by: "web",
			said: "",
		});
		expect(remainsKept(dir, "the-session")).toBeUndefined();
	});

	it("reads one kept with no id, to learn the folder keeps, as nothing put", () => {
		const dir = mkdtempSync(join(tmpdir(), "remains-"));
		made.push(dir);
		const probe = { ...KEPT_AT_FIVE, id: "" };
		expect(keepRemains(dir, "the-session", probe), "the folder keeps").toBe(
			true,
		);
		expect(remainsKept(dir, "the-session")).toBeUndefined();
	});

	it("stands for an end for a day, and not from before it was kept", () => {
		const put = Date.parse(KEPT_AT_FIVE.at);
		const stands = [put, put + 86_399_999, put + 86_400_000, put - 1].map(
			(now) => remainsStand(KEPT_AT_FIVE, now),
		);
		expect(stands).toEqual([true, true, false, false]);
	});

	it("names a session's file by nothing a path could be read from", () => {
		const dir = mkdtempSync(join(tmpdir(), "remains-"));
		made.push(dir);
		expect(
			keepRemains(dir, "../../etc/passwd", KEPT_AT_FIVE),
			"an id that names a path keeps nothing",
		).toBe(false);
	});
});

describe("who took a cell's remains up", () => {
	const message = (over: Partial<Message>): Message => ({
		v: 1,
		id: "1797400009999-ffff0000",
		at: "2026-12-16T05:10:00.000Z",
		from: "HARBOR",
		to: ["@SKIFF1"],
		intent: "fyi",
		text: "taken",
		pid: 1,
		...over,
	});
	const KEPT = { ...KEPT_AT_FIVE, to: ["HARBOR", "KESTRL"] };

	it("is the first cell they were put to that answered them, by its address", () => {
		expect(
			takenBy(
				[
					message({ from: "OTHER1", re: "another-message" }),
					message({ from: "KESTRL", re: KEPT.id }),
					message({ from: "HARBOR", re: KEPT.id }),
				],
				KEPT,
			),
		).toBe("KESTRL");
	});

	it("is nobody where the cell itself, a cell not asked or a proposal wrote under them", () => {
		expect(
			takenBy(
				[
					message({ from: "SKIFF1", re: KEPT.id }),
					message({ from: "OSPREY", re: KEPT.id }),
					message({ from: "HARBOR", re: KEPT.id, proposes: true }),
				],
				KEPT,
			),
		).toBeUndefined();
	});

	it("knows a cell asked by one address that answers signing with another", () => {
		const aliases = (address: string) =>
			address === "HARBR2" ? ["HARBR2", "HARBOR"] : [address];
		expect(
			takenBy([message({ from: "HARBR2", re: KEPT.id })], KEPT, aliases),
		).toBe("HARBR2");
	});
});

describe("the person's own say on their row", () => {
	it("is kept by when they gave it, and goes with the remains", () => {
		const dir = mkdtempSync(join(tmpdir(), "remains-"));
		made.push(dir);

		expect(saidAt(dir, "the-session")).toBeUndefined();
		expect(
			keepSaid(dir, "the-session", "2026-12-16T05:30:00.000Z"),
			"their say is kept",
		).toBe(true);
		expect(saidAt(dir, "the-session")).toBe(Date.parse("2026-12-16T05:30:00Z"));
		expect(saidAt(dir, "another-session")).toBeUndefined();

		// One say stands for one end: it goes as the session ends or
		// carries on, so a later end asks them anew.
		dropRemains(dir, "the-session");
		expect(saidAt(dir, "the-session")).toBeUndefined();
	});

	it("is not kept for a session whose name is no file's", () => {
		const dir = mkdtempSync(join(tmpdir(), "remains-"));
		made.push(dir);

		expect(
			keepSaid(dir, "../elsewhere", "2026-12-16T05:30:00.000Z"),
			"no say is kept outside the folder",
		).toBe(false);
	});

	it("knows a row for their say by how its name opens", () => {
		expect(isOwnEndRow(" ends-unfinished-skiff1"), "a row's own name").toBe(
			true,
		);
		expect(isOwnEndRow("eero-login"), "another item's name").toBe(false);
	});
});

describe("what a session is told once its remains went unanswered", () => {
	it("names who they were put to and when, and the one road on", () => {
		const said = unansweredSaid({ ...KEPT_AT_FIVE, to: ["HARBOR", "KESTRL"] });

		expect(isUnansweredSaid(said), "it opens as that telling").toBe(true);
		expect(said).toContain("HARBOR, KESTRL at 05:00Z as [abcd1234]");
		expect(said).toContain("mesh_end on its own address");
		expect(said).toContain("run no search");
		expect(
			isUnansweredSaid("The remains this session put"),
			"bare words are not",
		).toBe(false);
	});
});

describe("whether the record holds an end a session just made", () => {
	const AT = Date.parse("2026-12-16T06:00:00Z");
	const end = (session: string, at: number) =>
		endLine({
			session,
			cell: "SKIFF1",
			at,
			quest: undefined,
			reading: READING,
			kept: undefined,
			takenBy: undefined,
			hisSay: false,
		});

	it("does for half an hour, for that session alone, until a line takes it back", () => {
		const dir = mkdtempSync(join(tmpdir(), "remains-"));
		made.push(dir);
		keepFlow(dir, end("the-session", AT));

		const lately = [
			endedLately(dir, "the-session", AT + 60_000),
			endedLately(dir, "the-session", AT + 30 * 60_000),
			endedLately(dir, "another-session", AT + 60_000),
			endedLately(join(dir, "nowhere"), "the-session", AT + 60_000),
		];
		keepFlow(
			dir,
			carriedOnLine("the-session", "SKIFF1", AT + 90_000, "it said so"),
		);

		expect(lately).toEqual([true, false, false, false]);
		expect(endedLately(dir, "the-session", AT + 120_000), "taken back").toBe(
			false,
		);
	});

	it("reads an end made just before midnight from the day before", () => {
		const dir = mkdtempSync(join(tmpdir(), "remains-"));
		made.push(dir);
		const late = Date.parse("2026-12-16T23:59:00Z");
		keepFlow(dir, end("the-session", late));

		expect(
			endedLately(dir, "the-session", late + 5 * 60_000),
			"across the day",
		).toBe(true);
	});
});

describe("the line a cell's end is kept as", () => {
	it("says it ended itself, on what, and who holds its remains", () => {
		const line = endLine({
			session: "the-session",
			cell: "SKIFF1",
			at: Date.parse("2026-12-16T06:00:00Z"),
			quest: "QEST-20261215-SKIFF1",
			reading: READING,
			kept: KEPT_AT_FIVE,
			takenBy: "HARBOR",
			hisSay: false,
		});

		expect(line).toEqual({
			kind: "end",
			session: "the-session",
			cell: "SKIFF1",
			at: "2026-12-16T06:00:00.000Z",
			by: "itself",
			quest: "QEST-20261215-SKIFF1",
			asker: "cell",
			open: 4,
			remains: "1797400000000-abcd1234",
			put_to: ["HARBOR"],
			put_by: "web",
			taken_by: "HARBOR",
			his_say: 0,
		});
	});

	it("is kept in the day's file beside the flow readings", () => {
		const dir = mkdtempSync(join(tmpdir(), "remains-"));
		made.push(dir);
		const line = endLine({
			session: "the-session",
			cell: "SKIFF1",
			at: Date.parse("2026-12-16T06:00:00Z"),
			quest: undefined,
			reading: { ...READING, asker: { by: "no-quest" } },
			kept: undefined,
			takenBy: undefined,
			hisSay: true,
		});
		expect(line).toMatchObject({
			quest: null,
			remains: null,
			put_to: [],
			put_by: null,
			taken_by: null,
			his_say: 1,
		});
		expect(keepFlow(dir, line), "the end's line is kept").toBe(true);
		expect(JSON.parse(readFileSync(flowFile(dir, line.at), "utf8"))).toEqual(
			line,
		);
	});
});
