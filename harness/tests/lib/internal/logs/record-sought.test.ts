/**
 * A record asked after an entry reads its log from the end back to
 * that entry, not from its first byte: a follower asks again every
 * few minutes, after an entry near the end of a log that only grows.
 * And a log that became shorter, or that another was put in the place
 * of, under a reader is a fault said, not a record with nothing new.
 */

import { appendFileSync, renameSync, rmSync, statSync } from "node:fs";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	following,
	type RecordLine,
} from "../../../../lib/internal/logs/record.ts";
import { logsFolder, typed, writeLog } from "../../../support/written-logs.ts";

/** What the disk gave the reader. */
const disk = vi.hoisted(() => ({ bytes: 0 }));

vi.mock("node:fs", async (importOriginal) => {
	const real = await importOriginal<typeof import("node:fs")>();
	const readSync = ((
		fd: number,
		buffer: NodeJS.ArrayBufferView,
		offset: number,
		length: number,
		position: number | null,
	) => {
		const got = real.readSync(fd, buffer, offset, length, position);
		disk.bytes += got;
		return got;
	}) as typeof real.readSync;
	return { ...real, readSync };
});

let folder: string;

beforeEach(() => {
	folder = logsFolder("record-sought");
	disk.bytes = 0;
});

afterEach(() => {
	rmSync(folder, { recursive: true, force: true });
});

const HEADER = { type: "session", version: 3, cwd: "/src" };

/** What one call for more says. */
function more(of: ReturnType<typeof following>): RecordLine[] {
	const lines: RecordLine[] = [];
	of.more((line) => lines.push(line));
	return lines;
}

const entry = (one: unknown): RecordLine => ({
	type: "entry",
	entry: one as Record<string, unknown>,
});

/** Entries `e0` on, each of about a hundred bytes. */
const many = (count: number) =>
	Array.from({ length: count }, (_, at) => typed(`e${at}`, "x".repeat(80)));

describe("a record asked after an entry near its log's end", () => {
	it("reads the log's end and its first line, not the log from its first byte", () => {
		const entries = many(400);
		const log = writeLog(folder, "t_one.jsonl", entries);
		const size = statSync(log).size;

		expect(more(following(() => log, "e398", { chunkBytes: 1024 }))).toEqual([
			{ type: "header", header: HEADER },
			entry(entries[399]),
			{ type: "caught-up", last: "e399" },
		]);
		expect(disk.bytes, `of a log of ${size} bytes`).toBeLessThan(size / 4);
		expect(
			disk.bytes,
			"the count is of the reader's own reads",
		).toBeGreaterThan(0);
	});

	it("reads a log shorter than one read of it once, and no more of it again than its first line", () => {
		const log = writeLog(folder, "t_one.jsonl", many(400));
		const size = statSync(log).size;

		more(following(() => log, "e398"));

		expect(disk.bytes, `of a log of ${size} bytes`).toBeGreaterThanOrEqual(
			size,
		);
		expect(disk.bytes, `of a log of ${size} bytes`).toBeLessThan(size + 8192);
	});

	it("reads on from the newest of two entries of one id, as the log's end is where it is sought from", () => {
		const entries = [
			typed("a1", "one"),
			typed("b2", "two"),
			typed("a1", "again"),
			typed("c3", "three"),
		];
		const log = writeLog(folder, "t_one.jsonl", entries);

		expect(more(following(() => log, "a1"))).toEqual([
			{ type: "header", header: HEADER },
			entry(entries[3]),
			{ type: "caught-up", last: "c3" },
		]);
	});

	it("takes no later entry that holds the id inside it for the one sought", () => {
		const entries = [
			typed("a1", "one"),
			{ type: "custom", id: "b2", data: { id: "a1" } },
			typed("c3", "three"),
		];
		const log = writeLog(folder, "t_one.jsonl", entries);

		expect(more(following(() => log, "a1"))).toEqual([
			{ type: "header", header: HEADER },
			entry(entries[1]),
			entry(entries[2]),
			{ type: "caught-up", last: "c3" },
		]);
	});

	it("says what follows an entry found in an earlier read back, from where it ended", () => {
		const entries = many(40);
		const log = writeLog(folder, "t_one.jsonl", entries);

		expect(more(following(() => log, "e3", { chunkBytes: 256 }))).toEqual([
			{ type: "header", header: HEADER },
			...entries.slice(4).map(entry),
			{ type: "caught-up", last: "e39" },
		]);
	});

	it("says a line still being written after the entry once it is whole", () => {
		const entries = many(3);
		const log = writeLog(folder, "t_one.jsonl", entries);
		const next = JSON.stringify(typed("e3", "late"));
		appendFileSync(log, next.slice(0, 20));
		const record = following(() => log, "e2");

		expect(more(record)).toEqual([
			{ type: "header", header: HEADER },
			{ type: "caught-up", last: "e2" },
		]);
		appendFileSync(log, `${next.slice(20)}\n`);
		expect(more(record)).toEqual([entry(typed("e3", "late"))]);
	});
});

describe("a log that changed under its reader", () => {
	it("reads on in a log put in its place that holds the last entry said, as a session carried back is", () => {
		const entries = many(12);
		const log = writeLog(folder, "t_one.jsonl", entries);
		const record = following(() => log);
		more(record);

		const arrived = [...entries, typed("n1", "new"), typed("n2", "newer")];
		renameSync(writeLog(folder, "t_other.jsonl", arrived), log);

		expect(more(record)).toEqual([entry(arrived[12]), entry(arrived[13])]);
	});

	it("reads on in a log written shorter that holds the last entry said", () => {
		const log = writeLog(folder, "t_one.jsonl", many(12));
		const record = following(() => log);
		more(record);

		const lean = [typed("e11", "x"), typed("n1", "new")];
		writeLog(folder, "t_one.jsonl", lean);

		expect(more(record)).toEqual([entry(lean[1])]);
	});

	it("fails where the log became shorter than what was read of it and holds no entry said", () => {
		const log = writeLog(folder, "t_one.jsonl", many(12));
		const record = following(() => log);
		more(record);

		writeLog(folder, "t_one.jsonl", many(2));

		expect(() => more(record)).toThrow("became shorter");
	});

	it("fails where another log was put in its place that holds no entry said", () => {
		const log = writeLog(folder, "t_one.jsonl", many(12));
		const record = following(() => log);
		more(record);

		const other = Array.from({ length: 40 }, (_, at) =>
			typed(`z${at}`, "x".repeat(80)),
		);
		renameSync(writeLog(folder, "t_other.jsonl", other), log);

		expect(() => more(record)).toThrow("another log");
	});
});
