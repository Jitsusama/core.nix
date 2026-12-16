/**
 * What a cell that ends unfinished leaves: its remains as one message
 * to the cells of its mission, what it keeps of having put them, who
 * took them up, whether the person has their say first, and the line
 * its end is kept as.
 */

import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Message } from "../../../lib/mesh/message.ts";
import { flowFile, keepFlow } from "../../../lib/mesh/own-flow.ts";
import type { OwnReading } from "../../../lib/mesh/own-reading.ts";
import {
	dropRemains,
	endLine,
	hisSayFirst,
	isRemainsSaid,
	keepRemains,
	keepRowLaid,
	MOST_PUT_TO,
	type Remains,
	remainsKept,
	remainsSaid,
	rowLaid,
	takenBy,
	UNTAKEN_AFTER_MS,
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

const made: string[] = [];
afterEach(() => {
	for (const dir of made.splice(0)) {
		rmSync(dir, { recursive: true, force: true });
	}
});

describe("a cell's remains as they are said", () => {
	it("opens as remains, names the cell and its quest, and counts what its record holds open", () => {
		const said = remainsSaid(REMAINS);
		expect(isRemainsSaid(said), "it opens as remains do").toBe(true);
		expect(said).toContain("SKIFF1");
		expect(said).toContain("QEST-20261215-SKIFF1");
		expect(said).toContain(
			"3 unchecked plan items, 0 live quests under it, 1 open change and 0 rows waiting on the person",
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

	it("says of a cell on no quest that no record holds anything of it", () => {
		const said = remainsSaid({ cell: "SKIFF1", learnt: [], undone: [] });
		expect(said).toContain("on no quest");
		expect(said).toContain("It left no words of its own.");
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
		expect(said).toContain("unchecked plan items not known, 0 live quests");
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

	it("is never so for a cell's ask, or a session on no quest", () => {
		expect(hisSayFirst(READING, 0), "a cell's ask is not his").toBe(false);
		expect(
			hisSayFirst({ ...READING, asker: { by: "no-quest" } }, 0),
			"a session on no quest holds no ask of his",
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
			keepRowLaid(dir, "the-session", "2026-12-16T05:00:00.000Z"),
			"the row's laying is kept",
		).toBe(true);
		expect(rowLaid(dir, "the-session")).toBe("2026-12-16T05:00:00.000Z");
		dropRemains(dir, "the-session");
		expect(rowLaid(dir, "the-session")).toBeUndefined();
	});

	it("reads a torn or foreign file as nothing kept", () => {
		const dir = mkdtempSync(join(tmpdir(), "remains-"));
		made.push(dir);
		keepRemains(dir, "the-session", {
			id: "",
			to: [],
			at: "not a time",
			by: "web",
		});
		expect(remainsKept(dir, "the-session")).toBeUndefined();
	});

	it("names a session's file by nothing a path could be read from", () => {
		const dir = mkdtempSync(join(tmpdir(), "remains-"));
		made.push(dir);
		expect(
			keepRemains(dir, "../../etc/passwd", {
				id: "1797400000000-abcd1234",
				to: ["HARBOR"],
				at: "2026-12-16T05:00:00.000Z",
				by: "web",
			}),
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
	const KEPT = {
		id: "1797400000000-abcd1234",
		to: ["HARBOR", "KESTRL"],
		at: "2026-12-16T05:00:00.000Z",
		by: "web" as const,
	};

	it("is the first cell that answered them, by its address", () => {
		expect(
			takenBy(
				[
					message({ from: "OTHER1", re: "another-message" }),
					message({ from: "KESTRL", re: KEPT.id }),
					message({ from: "HARBOR", re: KEPT.id }),
				],
				KEPT,
				["SKIFF1"],
			),
		).toBe("KESTRL");
	});

	it("is nobody where only the cell itself wrote under them, or a proposal", () => {
		expect(
			takenBy(
				[
					message({ from: "SKIFF1", re: KEPT.id }),
					message({ from: "HARBOR", re: KEPT.id, proposes: true }),
				],
				KEPT,
				["SKIFF1"],
			),
		).toBeUndefined();
	});

	it("leaves two hours for an answer", () => {
		expect(UNTAKEN_AFTER_MS).toBe(2 * 60 * 60_000);
		expect(MOST_PUT_TO).toBe(3);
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
			kept: {
				id: "1797400000000-abcd1234",
				to: ["HARBOR"],
				at: "2026-12-16T05:00:00.000Z",
				by: "web",
			},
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
