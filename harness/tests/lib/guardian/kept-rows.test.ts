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
	keptElsewhere,
	keptRowOf,
	readKeptRows,
	readKeptUnanswered,
	sweepKeptRows,
	takeKeptRows,
	touchKeptRows,
	writeKeptRows,
	writeKeptUnanswered,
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

describe("what a panel left unanswered began, kept beside a session's rows", () => {
	const BEGAN = new Date(NOON - HOUR).toISOString();
	const MARKED = { since: NOON, began: BEGAN };

	/** What the file of the session `id` names holds, as it lies. */
	const lying = (id: string): unknown =>
		JSON.parse(fs.readFileSync(join(dir, `${id}.json`), "utf8"));

	it("is read as it was written, with that its mark came down where it did", () => {
		writeKeptUnanswered("s-1", MARKED, dir);
		writeKeptUnanswered("s-2", { ...MARKED, lowered: true }, dir);

		expect(readKeptUnanswered("s-1", dir)).toEqual(MARKED);
		expect(readKeptUnanswered("s-2", dir)).toEqual({
			...MARKED,
			lowered: true,
		});
	});

	it("lies beside an array of rows, empty where none stands, as an older harness reads a file", () => {
		writeKeptUnanswered("s-1", MARKED, dir);

		expect(lying("s-1")).toEqual({ rows: [], unanswered: MARKED });
	});

	it("is kept through a write of the rows, and leaves the rows as they lie", () => {
		writeKeptRows("s-1", [CLOSE], dir);
		writeKeptUnanswered("s-1", MARKED, dir);
		writeKeptRows("s-1", [CLOSE, MERGE], dir);

		expect(readKeptUnanswered("s-1", dir)).toEqual(MARKED);
		expect(readKeptRows("s-1", dir)).toEqual([CLOSE, MERGE]);
	});

	it("keeps the file while it stands with no row, which goes once neither does", () => {
		writeKeptRows("s-1", [CLOSE], dir);
		writeKeptUnanswered("s-1", MARKED, dir);

		writeKeptRows("s-1", [], dir);
		const kept = fs.existsSync(join(dir, "s-1.json"));
		writeKeptUnanswered("s-1", undefined, dir);

		expect(kept, "with it standing").toBe(true);
		expect(fs.existsSync(join(dir, "s-1.json")), "with neither").toBe(false);
	});

	it("goes alone where rows stand, which are left", () => {
		writeKeptRows("s-1", [CLOSE], dir);
		writeKeptUnanswered("s-1", MARKED, dir);

		writeKeptUnanswered("s-1", undefined, dir);

		expect(lying("s-1")).toEqual({ rows: [CLOSE] });
	});

	it.each([
		["no time", { since: "noon" }],
		["a time that is no date", { since: 9e15 }],
		["no object", true],
	])("says none where the file says %s", (_, unanswered) => {
		lies("s-1", JSON.stringify({ rows: [], unanswered }));

		expect(readKeptUnanswered("s-1", dir)).toBeUndefined();
	});

	it("says no start for its mark where the one written is no time", () => {
		lies(
			"s-1",
			JSON.stringify({ rows: [], unanswered: { since: NOON, began: "then" } }),
		);

		expect(readKeptUnanswered("s-1", dir)).toEqual({ since: NOON });
	});

	// A park refused for a mark, or an act held back for one, would be a
	// new wrong: every reader of the folder reads rows alone.
	it("with no row is a session holding no row, to every reader of the folder", () => {
		writeKeptUnanswered("s-1", MARKED, dir);

		expect(readKeptRows("s-1", dir)).toEqual([]);
		expect(keptRowOf(CLOSE.key, dir)).toBeUndefined();
		expect(keptElsewhere([CLOSE.key], "s-2", dir)).toBeUndefined();
		dropKeptRowsOf([CLOSE.key], dir);
		expect(readKeptUnanswered("s-1", dir), "an act done drops none").toEqual(
			MARKED,
		);
	});

	it("goes with its file by the same age as any, at a sweep", () => {
		writeKeptUnanswered("old", MARKED, dir);
		fs.utimesSync(
			join(dir, "old.json"),
			NOON / 1000 - 86_400,
			NOON / 1000 - 86_400,
		);

		sweepKeptRows(NOON, 12 * HOUR, "s-1", dir);

		expect(readKeptUnanswered("old", dir)).toBeUndefined();
	});

	it("goes with the rows to the session that carries on, so a log that rolls keeps its mark", () => {
		writeKeptRows("s-1", [CLOSE], dir);
		writeKeptUnanswered("s-1", MARKED, dir);

		takeKeptRows("s-1", "s-2", dir);

		expect(lying("s-2")).toEqual({ rows: [CLOSE], unanswered: MARKED });
		expect(fs.readdirSync(dir), "the files left").not.toContain("s-1.json");
	});

	it("leaves a file that lies unread whole, as a start leaves it", () => {
		lies("s-1", '{"rows":[{"key":"seal');

		writeKeptUnanswered("s-1", MARKED, dir);

		expect(fs.readFileSync(join(dir, "s-1.json"), "utf8")).toBe(
			'{"rows":[{"key":"seal',
		);
	});

	it("goes alone to the session that carries on, where no row stood", () => {
		writeKeptUnanswered("s-1", MARKED, dir);

		takeKeptRows("s-1", "s-2", dir);

		expect(readKeptUnanswered("s-2", dir)).toEqual(MARKED);
		expect(fs.readdirSync(dir), "the files left").not.toContain("s-1.json");
	});

	it("stands under the one the session that carries on keeps of its own", () => {
		const own = { since: NOON + HOUR };
		writeKeptUnanswered("s-1", MARKED, dir);
		writeKeptUnanswered("s-2", own, dir);

		takeKeptRows("s-1", "s-2", dir);

		expect(readKeptUnanswered("s-2", dir)).toEqual(own);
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
