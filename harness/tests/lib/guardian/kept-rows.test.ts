/**
 * The file a session's rows are kept in, so a start of the session
 * raises again what it held for its person's word: what it reads as
 * a row, what it reads as none, and when it goes. The sweep itself
 * is tested where it lives (tests/lib/internal/files/swept-daily.test.ts).
 */

import * as fs from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	dropKeptRowsOf,
	type KeptRow,
	keptRowOf,
	readKeptRows,
	sweepKeptRows,
	takeKeptRows,
	touchKeptRows,
	writeKeptRows,
} from "../../../lib/guardian/kept-rows.ts";

const NOON = 1_800_000_000_000;
const HOUR = 60 * 60_000;

const CLOSE: KeptRow = {
	key: "seal:conclude:H1",
	what: "concluding the hypha Calm Water",
	at: NOON,
	typed: false,
	yes: "Conclude It",
	leave: "Keep It Open",
	since: "you asked for this hypha",
};
const MERGE: KeptRow = {
	key: "merge:a#1",
	what: "merging a#1",
	at: NOON + 1,
	typed: true,
	yes: "Merge a#1",
};

let dir: string;

beforeEach(() => {
	dir = fs.mkdtempSync(join(tmpdir(), "kept-rows-"));
});
afterEach(() => fs.rmSync(dir, { recursive: true, force: true }));

/** Write `text` as the file of the session `id` names. */
const lies = (id: string, text: string) =>
	fs.writeFileSync(join(dir, `${id}.json`), text);

describe("a session's kept rows", () => {
	it("are read as they were written, each with every word it says", () => {
		writeKeptRows("s-1", [CLOSE, MERGE], dir);

		expect(readKeptRows("s-1", dir)).toEqual([CLOSE, MERGE]);
	});

	it("keep that they were left on their row", () => {
		writeKeptRows("s-1", [{ ...CLOSE, left: true }], dir);

		expect(readKeptRows("s-1", dir)).toEqual([{ ...CLOSE, left: true }]);
	});

	it("are one session's alone", () => {
		writeKeptRows("s-1", [CLOSE], dir);

		expect(readKeptRows("s-2", dir)).toEqual([]);
	});

	it("are for their owner alone to read", () => {
		writeKeptRows("s-1", [CLOSE], dir);

		expect(fs.statSync(join(dir, "s-1.json")).mode & 0o777).toBe(0o600);
	});

	it("leave no file once none stands", () => {
		writeKeptRows("s-1", [CLOSE], dir);

		writeKeptRows("s-1", [], dir);

		expect(
			fs.readdirSync(dir).filter((name) => name.endsWith(".json")),
		).toEqual([]);
	});

	it("lie in their folder whatever a session is called", () => {
		writeKeptRows("../../elsewhere", [CLOSE], dir);

		expect(readKeptRows("../../elsewhere", dir)).toEqual([CLOSE]);
		expect(
			fs.existsSync(join(dir, "..", "..", "elsewhere.json")),
			"a file was written outside the folder",
		).toBe(false);
	});

	it("cost nothing where their folder takes no write", () => {
		const file = join(dir, "a-file");
		fs.writeFileSync(file, "");

		expect(() => writeKeptRows("s-1", [CLOSE], file)).not.toThrow();
		expect(readKeptRows("s-1", file)).toEqual([]);
	});
});

describe("what a session's file says of no row", () => {
	it("is no file at all", () => {
		expect(readKeptRows("s-1", dir)).toEqual([]);
	});

	it("is a file cut short", () => {
		lies("s-1", '{"rows":[{"key":"seal');

		expect(readKeptRows("s-1", dir)).toEqual([]);
	});

	it("is a file that names no list of rows", () => {
		lies("s-1", JSON.stringify({ rows: "none" }));
		lies("s-2", JSON.stringify([CLOSE]));

		expect(readKeptRows("s-1", dir)).toEqual([]);
		expect(readKeptRows("s-2", dir)).toEqual([]);
	});

	it("is an entry that lacks its act, its words, its yes or when it was held", () => {
		const { key: _key, ...noAct } = CLOSE;
		const { what: _what, ...noWords } = CLOSE;
		const { yes: _yes, ...noYes } = CLOSE;
		lies(
			"s-1",
			JSON.stringify({
				rows: [noAct, noWords, noYes, { ...CLOSE, at: "noon" }, null, MERGE],
			}),
		);

		expect(readKeptRows("s-1", dir)).toEqual([MERGE]);
	});

	it("is an earlier entry of an act said again: the last one stands", () => {
		lies(
			"s-1",
			JSON.stringify({ rows: [CLOSE, { ...CLOSE, at: NOON + HOUR }] }),
		);

		expect(readKeptRows("s-1", dir)).toEqual([{ ...CLOSE, at: NOON + HOUR }]);
	});

	it("keeps the name a row was raised under, and reads none from what is no count or no time", () => {
		const began = new Date(NOON - HOUR).toISOString();
		lies(
			"s-1",
			JSON.stringify({
				rows: [
					{ ...CLOSE, raised: NOON + 3, began },
					{ ...MERGE, raised: "third", began: "before lunch" },
				],
			}),
		);

		expect(readKeptRows("s-1", dir)).toEqual([
			{ ...CLOSE, raised: NOON + 3, began },
			MERGE,
		]);
	});

	it("is an entry held at a time that is no date, which no row could be dated from", () => {
		lies(
			"s-1",
			JSON.stringify({ rows: [{ ...CLOSE, at: 8.64e15 + 1 }, MERGE] }),
		);

		expect(readKeptRows("s-1", dir)).toEqual([MERGE]);
	});

	it("takes an entry that doesn't say whether a typed yes takes it as one it does", () => {
		const { typed: _typed, ...unsaid } = MERGE;
		lies("s-1", JSON.stringify({ rows: [unsaid] }));

		expect(readKeptRows("s-1", dir)).toEqual([MERGE]);
	});
});

describe("the rows a session takes from the one it carries on from", () => {
	it("are that session's, which keeps none after", () => {
		writeKeptRows("s-1", [CLOSE, MERGE], dir);

		takeKeptRows("s-1", "s-2", dir);

		expect(readKeptRows("s-2", dir)).toEqual([CLOSE, MERGE]);
		expect(
			fs.existsSync(join(dir, "s-1.json")),
			"the session it was kept its file",
		).toBe(false);
	});

	it("stand beside its own, and under its own row of the same act", () => {
		const later = { ...CLOSE, at: NOON + HOUR };
		writeKeptRows("s-1", [CLOSE, MERGE], dir);
		writeKeptRows("s-2", [later], dir);

		takeKeptRows("s-1", "s-2", dir);

		expect(readKeptRows("s-2", dir)).toEqual([MERGE, later]);
	});

	it("are none where that session kept none, or is the session itself", () => {
		writeKeptRows("s-2", [CLOSE], dir);

		takeKeptRows("s-1", "s-2", dir);
		takeKeptRows("s-2", "s-2", dir);

		expect(readKeptRows("s-2", dir)).toEqual([CLOSE]);
	});
});

describe("an act done by another road than its session", () => {
	it("leaves every session's file without its row, and with the rows of other acts", () => {
		const retire = { ...CLOSE, key: "seal:retire:H1" };
		writeKeptRows("s-1", [CLOSE, MERGE], dir);
		writeKeptRows("s-2", [CLOSE, retire], dir);
		writeKeptRows("s-3", [MERGE], dir);
		fs.writeFileSync(join(dir, "note.txt"), "no session's file");

		dropKeptRowsOf([CLOSE.key, retire.key], dir);

		expect(readKeptRows("s-1", dir)).toEqual([MERGE]);
		expect(readKeptRows("s-2", dir)).toEqual([]);
		expect(readKeptRows("s-3", dir)).toEqual([MERGE]);
		expect(fs.readFileSync(join(dir, "note.txt"), "utf8")).toBe(
			"no session's file",
		);
	});

	it("is known as left where any session's file says so of it, as standing where one holds it, and as neither where none does", () => {
		const none = keptRowOf(CLOSE.key, dir);
		writeKeptRows("s-1", [CLOSE, { ...MERGE, left: true }], dir);
		const stands = keptRowOf(CLOSE.key, dir);
		writeKeptRows("s-2", [{ ...CLOSE, left: true }], dir);

		expect(none).toBeUndefined();
		expect(stands).toBe("stands");
		expect(keptRowOf(CLOSE.key, dir)).toBe("left");
		expect(keptRowOf(CLOSE.key, join(dir, "none"))).toBeUndefined();
	});

	it("does nothing where no session kept a row", () => {
		expect(() => dropKeptRowsOf([CLOSE.key], join(dir, "none"))).not.toThrow();
	});
});

describe("a sweep of kept rows", () => {
	/** Say the file of `id` was last written at `at`. */
	const writtenAt = (id: string, at: number) =>
		fs.utimesSync(join(dir, `${id}.json`), at / 1000, at / 1000);

	it("takes the file of a session nothing wrote to in the time given, and leaves the sweeper's own", () => {
		for (const id of ["old", "fresh", "s-1"]) writeKeptRows(id, [CLOSE], dir);
		writtenAt("old", NOON - 12 * HOUR);
		writtenAt("fresh", NOON - 12 * HOUR + 1);
		writtenAt("s-1", NOON - 24 * HOUR);

		sweepKeptRows(NOON, 12 * HOUR, "s-1", dir);

		expect(readKeptRows("old", dir)).toEqual([]);
		expect(readKeptRows("fresh", dir)).toEqual([CLOSE]);
		expect(readKeptRows("s-1", dir)).toEqual([CLOSE]);
	});

	// A parked session writes nothing, and a start that raises its
	// rows as they were kept writes nothing either.
	it("leaves the file of a session that started within the time given, though nothing wrote to it", () => {
		writeKeptRows("old", [CLOSE], dir);
		writtenAt("old", NOON - 24 * HOUR);

		touchKeptRows("old", NOON - HOUR, dir);
		sweepKeptRows(NOON, 12 * HOUR, "s-1", dir);

		expect(readKeptRows("old", dir)).toEqual([CLOSE]);
	});

	it("is told of no start by a session that keeps no file, which makes none", () => {
		touchKeptRows("none", NOON, dir);

		expect(fs.readdirSync(dir)).toEqual([]);
	});

	it("is made once a day for the machine", () => {
		sweepKeptRows(NOON, 12 * HOUR, "s-1", dir);
		writeKeptRows("old", [CLOSE], dir);
		writtenAt("old", NOON - 24 * HOUR);

		sweepKeptRows(NOON + 23 * HOUR, 12 * HOUR, "s-1", dir);
		const within = readKeptRows("old", dir);
		sweepKeptRows(NOON + 24 * HOUR, 12 * HOUR, "s-1", dir);

		expect(within, "it swept twice in a day").toEqual([CLOSE]);
		expect(readKeptRows("old", dir)).toEqual([]);
	});
});
