/**
 * The sweep of a folder that keeps one file a session: which files
 * go, which stay, and how often the folder is listed at all.
 */

import * as fs from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { sweepUnwritten } from "../../../../lib/internal/files/swept-daily.ts";

const NOON = 1_800_000_000_000;
const HOUR = 60 * 60_000;

/** Swept once a day, of files half a day unwritten. */
const BY = { every: 24 * HOUR, staged: 60_000, unwritten: 12 * HOUR };

let dir: string;

beforeEach(() => {
	dir = fs.mkdtempSync(join(tmpdir(), "swept-daily-"));
});
afterEach(() => fs.rmSync(dir, { recursive: true, force: true }));

/** Lay the file `name` in the folder, last written at `at`. */
function laid(name: string, at: number): string {
	const file = join(dir, name);
	fs.writeFileSync(file, "{}");
	fs.utimesSync(file, at / 1000, at / 1000);
	return file;
}

/** The files the folder holds but its stamp, in order. */
const held = () =>
	fs
		.readdirSync(dir)
		.filter((name) => name !== ".swept")
		.sort();

describe("a sweep of a folder of one file a session", () => {
	it("takes away each file nothing wrote to in the time given, and no other", () => {
		laid("old.json", NOON - 12 * HOUR);
		laid("fresh.json", NOON - 12 * HOUR + 1);

		sweepUnwritten(dir, NOON, BY);

		expect(held()).toEqual(["fresh.json"]);
	});

	it("leaves the one file it is told to, however old", () => {
		const own = laid("s-1.json", NOON - 24 * HOUR);
		laid("s-2.json", NOON - 24 * HOUR);

		sweepUnwritten(dir, NOON, { ...BY, but: own });

		expect(held()).toEqual(["s-1.json"]);
	});

	it("leaves what is no kept file, and asks nothing of a folder not yet made", () => {
		fs.mkdirSync(join(dir, "notes"));
		laid("README", 0);

		sweepUnwritten(dir, NOON, BY);
		expect(() => sweepUnwritten(join(dir, "none"), NOON, BY)).not.toThrow();

		expect(held()).toEqual(["README", "notes"]);
		expect(fs.existsSync(join(dir, "none")), "it made the folder").toBe(false);
	});

	it("is made once in the time given, whoever asks", () => {
		sweepUnwritten(dir, NOON, BY);
		laid("old.json", NOON - 24 * HOUR);

		sweepUnwritten(dir, NOON + 23 * HOUR, BY);
		const within = held();
		sweepUnwritten(dir, NOON + 24 * HOUR, BY);

		expect(within, "it swept twice in a day").toEqual(["old.json"]);
		expect(held()).toEqual([]);
	});

	it("takes what a writer that died left staged, and leaves what is being written", () => {
		fs.mkdirSync(join(dir, ".writing"));
		const dead = laid(join(".writing", "s-9.json.1.abcd"), NOON - HOUR);
		const live = laid(join(".writing", "s-8.json.1.abcd"), NOON - 1000);

		sweepUnwritten(dir, NOON, BY);

		expect(fs.existsSync(dead), "what was staged an hour ago lay on").toBe(
			false,
		);
		expect(fs.existsSync(live), "what was staged a second ago went").toBe(true);
	});
});
