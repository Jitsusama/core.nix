/**
 * The parent of a rolled log laid in pi's store: the log's record
 * written to name its place, and the parent laid there whole, by its
 * bytes and their sum, or not at all.
 */

import { createHash } from "node:crypto";
import {
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { gzipSync } from "node:zlib";
import { afterEach, describe, expect, it } from "vitest";
import type { Handover } from "../../../../lib/internal/carry/handover.ts";
import { PARENT } from "../../../../lib/internal/carry/log-rolled.ts";
import {
	layParent,
	namesParentAt,
	type ParentRecorded,
	parentArrives,
	parentPlaceOf,
	placeHolds,
} from "../../../../lib/internal/carry/parent-laid.ts";
import { folder, removeAll } from "./support/machines.ts";
import { HEADER, line, rolledOf } from "./support/rolling.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const NAME = "2026-12-10_s-1.jsonl";
const WHOLE = `${[HEADER, line("a", null), line("b", "a")].join("\n")}\n`;

/** A handover folder holding `bytes` as a parent named `file`, and pi's store with the log placed. */
function landed(bytes: Buffer | string, file = `${NAME}${PARENT}.gz`) {
	const from = folder(made, "handover");
	writeFileSync(join(from, file), bytes);
	const sessions = folder(made, "sessions");
	const log = join(sessions, "--x--", NAME);
	mkdirSync(join(sessions, "--x--"));
	writeFileSync(log, `${HEADER}\n`);
	const parent: ParentRecorded = {
		file,
		bytes: Buffer.byteLength(bytes),
		sha256: createHash("sha256").update(bytes).digest("hex"),
		place: parentPlaceOf(log),
	};
	return { from, sessions, log, parent };
}

/** What lies beside the log in pi's store. */
const beside = (log: string) => readdirSync(join(log, "..")).sort();

describe("the record a rolled log ends with, as the log is placed", () => {
	it("is written to name where the parent is laid, the lines before it left as they were", () => {
		const plain = join(folder(made, "tmp"), NAME);
		const record = {
			type: "custom",
			id: "r",
			parentId: "b",
			customType: "session-rollover",
			data: rolledOf("/left/there.jsonl", ["b"]).record,
		};
		const lines = [HEADER, line("b", null), JSON.stringify(record)];
		writeFileSync(plain, `${lines.join("\n")}\n`);

		expect(
			namesParentAt(plain, "/here/log.jsonl.parent"),
			"a roll's record was found last and named anew",
		).toBe(true);

		const after = readFileSync(plain, "utf8").trimEnd().split("\n");
		expect(after.slice(0, 2)).toEqual(lines.slice(0, 2));
		expect(JSON.parse(after[2] ?? "")).toEqual({
			...record,
			data: { ...record.data, parentSession: "/here/log.jsonl.parent" },
		});
	});

	// A log that took lines where it stood since its roll holds the
	// record further back.
	it("is written where it lies behind lines the log took since, each of those as it was", () => {
		const plain = join(folder(made, "tmp"), NAME);
		const record = rolledOf("/left/log.jsonl.parent", ["b"]).entries[1];
		const lines = [
			HEADER,
			line("b", null),
			JSON.stringify(record),
			line("c", "rec-1"),
			line("d", "c"),
		];
		writeFileSync(plain, `${lines.join("\n")}\n`);

		expect(
			namesParentAt(plain, "/here/log.jsonl.parent"),
			"a roll's record was found mid-file and named anew",
		).toBe(true);

		const after = readFileSync(plain, "utf8").split("\n");
		expect(JSON.parse(after[2] ?? "").data.parentSession).toBe(
			"/here/log.jsonl.parent",
		);
		expect([...after.slice(0, 2), ...after.slice(3)]).toEqual([
			...lines.slice(0, 2),
			...lines.slice(3),
			"",
		]);
		expect(readdirSync(join(plain, "..")), "no other file is left").toEqual([
			NAME,
		]);
	});

	it("leaves a log that holds no record of a roll as it came", () => {
		const plain = join(folder(made, "tmp"), NAME);
		writeFileSync(plain, WHOLE);

		expect(
			namesParentAt(plain, "/here/log.jsonl.parent"),
			"no record of a roll to name anew",
		).toBe(false);

		expect(readFileSync(plain, "utf8")).toBe(WHOLE);
	});
});

describe("a parent laid from beside its done file", () => {
	it("lays one that came gzipped, unzipped, at its place", async () => {
		const { from, log, parent } = landed(gzipSync(WHOLE));

		expect(await layParent(from, "s-1", parent)).toEqual({ laid: true });

		expect(readFileSync(parent.place, "utf8")).toBe(WHOLE);
		expect(beside(log), "nothing else is left there").toEqual([
			NAME,
			`${NAME}${PARENT}`,
		]);
	});

	it("lays one that came as it is", async () => {
		const { from, parent } = landed(WHOLE, `${NAME}${PARENT}`);

		expect(await layParent(from, "s-1", parent)).toEqual({ laid: true });

		expect(readFileSync(parent.place, "utf8")).toBe(WHOLE);
	});

	it("takes one that isn't there, or holds other bytes than its done file names, as still to land", async () => {
		const { from, log, parent } = landed(gzipSync(WHOLE));

		const absent = await layParent(from, "s-1", { ...parent, file: "no" });
		const short = await layParent(from, "s-1", {
			...parent,
			bytes: parent.bytes + 1,
		});

		expect(absent).toEqual(
			expect.objectContaining({ laid: false, landed: false }),
		);
		expect(short).toEqual({
			laid: false,
			landed: false,
			why: `${parent.file} holds ${parent.bytes} bytes of the ${parent.bytes + 1} bytes its done file names`,
		});
		expect(beside(log), "nothing is laid").toEqual([NAME]);
	});

	it("lays nothing of one whose bytes sum to another than its done file names", async () => {
		const { from, log, parent } = landed(gzipSync(WHOLE));

		const laying = await layParent(from, "s-1", {
			...parent,
			sha256: "0".repeat(64),
		});

		expect(laying).toEqual({
			laid: false,
			landed: true,
			why: `${parent.file} wasn't laid as ${NAME}${PARENT}: its bytes aren't the ones its done file names, by their sum`,
		});
		expect(beside(log), "nothing is left at its place").toEqual([NAME]);
	});

	it("lays nothing of one whose header names another session, or that unzips past the most arriving unzips", async () => {
		const { from, log, parent } = landed(gzipSync(WHOLE));

		const other = await layParent(from, "s-2", parent);
		const long = await layParent(from, "s-1", parent, WHOLE.length - 1);

		expect(other).toEqual(
			expect.objectContaining({
				landed: true,
				why: `${parent.file} wasn't laid as ${NAME}${PARENT}: its header doesn't name session s-2`,
			}),
		);
		expect(long).toEqual(
			expect.objectContaining({
				landed: true,
				why: `${parent.file} wasn't laid as ${NAME}${PARENT}: it holds more than ${WHOLE.length - 1} bytes unzipped, the most arriving unzips`,
			}),
		);
		expect(beside(log), "nothing is left at its place").toEqual([NAME]);
	});

	it("reads none through a link under its name", async () => {
		const { from, log, parent } = landed(gzipSync(WHOLE));
		const elsewhere = join(folder(made, "elsewhere"), "kept");
		writeFileSync(elsewhere, gzipSync(WHOLE));
		symlinkSync(elsewhere, join(from, "linked.gz"));

		const laying = await layParent(from, "s-1", {
			...parent,
			file: "linked.gz",
		});

		expect(laying).toEqual(
			expect.objectContaining({ laid: false, landed: false }),
		);
		expect(beside(log), "nothing is laid").toEqual([NAME]);
	});
});

describe("the parent an arrival's done file names", () => {
	/** A done file of the session `s-1` that names `sessionParent` beside its rolled log. */
	const naming = (sessionParent: unknown): Handover => ({
		session: "s-1",
		quest: "QEST-20261217-ROLLED",
		cwd: "~",
		sessionFile: `${NAME}.gz`,
		trees: [],
		sessionParent,
	});

	it("is laid as the arrival places its log, where it has landed, and said with when", async () => {
		const { from, log, parent } = landed(gzipSync(WHOLE));
		const { place, ...said } = parent;

		const came = await parentArrives(from, naming(said), log, { now: 0 });

		expect(came).toEqual({ parent, parentLaid: "1970-01-01T00:00:00.000Z" });
		expect(readFileSync(place, "utf8")).toBe(WHOLE);
	});

	it("is only named where it has yet to land, and nothing is said where the done file names none", async () => {
		const { from, log, parent } = landed(gzipSync(WHOLE));
		const { place, ...said } = parent;
		const longer = { ...said, bytes: said.bytes + 1 };

		const came = await parentArrives(from, naming(longer), log, { now: 0 });
		const none = await parentArrives(from, naming(undefined), log, { now: 0 });

		expect(came).toEqual({ parent: { ...longer, place } });
		expect(none).toBeUndefined();
		expect(existsSync(place), "nothing is laid").toBe(false);
	});

	it("is said as read and not laid where it landed and doesn't hold up", async () => {
		const { from, log, parent } = landed(gzipSync(WHOLE));
		const { place: _place, ...said } = parent;
		const other = { ...said, sha256: "0".repeat(64) };

		const came = await parentArrives(from, naming(other), log, { now: 0 });

		expect(came?.parentLaid).toBeUndefined();
		expect(came?.parentTried).toEqual({
			at: "1970-01-01T00:00:00.000Z",
			why: expect.stringContaining("by their sum"),
		});
	});
});

describe("the place a record names for a parent", () => {
	it("holds where it is a log's name in pi's store with the parent's ending, and that log is the session's", () => {
		const { sessions, parent } = landed("");

		expect(
			placeHolds(parent.place, "s-1", sessions),
			"the place it was laid at holds that session's whole log",
		).toBe(true);
	});

	it("doesn't hold for another session's log, a place outside pi's store, one that climbs, or one named otherwise", () => {
		const { sessions, log, parent } = landed("");
		const others = [
			undefined,
			log,
			`${log}.other`,
			`${sessions}/--x--/../--x--/${NAME}${PARENT}`,
			join(folder(made, "elsewhere"), `${NAME}${PARENT}`),
			join(sessions, "--x--", `absent.jsonl${PARENT}`),
		];

		for (const other of others) {
			expect(placeHolds(other, "s-1", sessions), String(other)).toBe(false);
		}
		expect(
			placeHolds(parent.place, "s-2", sessions),
			"another session's whole log",
		).toBe(false);
	});
});
