import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	readStamped,
	readStampedOff,
	type Stamped,
} from "../../../../lib/internal/files/stamped-read.ts";
import { born } from "./support/born.ts";
import { lay as layAt, touch as touchAt } from "./support/laid.ts";

// A stat says the birth a case sets, so none goes by its disk's.
vi.mock("node:fs", async (real) =>
	(await import("./support/born.ts")).onThread(await real()),
);
vi.mock("node:fs/promises", async (real) =>
	(await import("./support/born.ts")).offThread(await real()),
);

/** A birth a file system says, and one a millisecond after it. */
const BORN = Date.UTC(2026, 11, 17, 10);
const BORN_LATER = BORN + 1;

describe("a stamped read", () => {
	let dir: string;
	let path: string;
	let parses: number;
	let kept: Map<string, Stamped<string>>;
	// A blank file stands for a torn one, which reads as nothing.
	const parse = (text: string) => {
		parses += 1;
		return text.trim() === "" ? undefined : text.trim();
	};
	const read = (at: string) => parse(readFileSync(at, "utf8"));
	const readOff = async (at: string) => parse(await readFile(at, "utf8"));
	const touch = (minute: number) => touchAt(path, minute);
	const lay = (words: string) => layAt(path, words);

	beforeEach(() => {
		dir = mkdtempSync(join(tmpdir(), "stamped-"));
		path = join(dir, "one.json");
		parses = 0;
		kept = new Map();
	});

	afterEach(() => {
		rmSync(dir, { recursive: true, force: true });
		delete born.at;
	});

	it("parses a file once while it stays the file it was", () => {
		writeFileSync(path, "first");

		expect(readStamped(kept, path, read)).toBe("first");
		expect(readStamped(kept, path, read)).toBe("first");
		expect(parses).toBe(1);
	});

	it("parses again once a new file is renamed in", () => {
		writeFileSync(path, "first");
		readStamped(kept, path, read);
		lay("second");

		expect(readStamped(kept, path, read)).toBe("second");
		expect(parses).toBe(2);
	});

	it("hands a read what the file read as, where only its time moved", async () => {
		const before: (string | undefined)[] = [];
		const saying = (text: string) => (_: string, was?: string) => {
			before.push(was);
			return text;
		};
		writeFileSync(path, "words");
		readStamped(kept, path, saying("first"));
		touch(1);
		readStamped(kept, path, saying("second"));
		touch(2);
		await readStampedOff(kept, path, async (at, was) =>
			saying("third")(at, was),
		);
		// Written in place at another size, then a new file of that size.
		writeFileSync(path, "other words");
		readStamped(kept, path, saying("fourth"));
		lay("words again");
		readStamped(kept, path, saying("fifth"));

		expect(before).toEqual([
			undefined,
			"first",
			"second",
			undefined,
			undefined,
		]);
	});

	it("answers a file laid whole unread, while it is the file it was at its size", async () => {
		born.at = BORN;
		writeFileSync(path, "first");
		readStamped(kept, path, read, true);

		touch(1);
		const touched = readStamped(kept, path, read, true);
		touch(2);
		const again = await readStampedOff(kept, path, readOff, true);

		expect([touched, again]).toEqual(["first", "first"]);
		expect(parses, "read once, though its time moved twice").toBe(1);
	});

	it("reads a file laid whole, where a new one of its size was renamed in", () => {
		born.at = BORN;
		writeFileSync(path, "first");
		readStamped(kept, path, read, true);

		lay("other");
		touch(1);

		expect(readStamped(kept, path, read, true)).toBe("other");
	});

	// Another birth: a file system saying a file's ctime for it, which a
	// touch moves, or an inode come round again to a file made since.
	it.each([
		["says no birth", 0, 0],
		["says another birth than it did", BORN, BORN_LATER],
	])("reads a file laid whole, where its file system %s", (_, first, then) => {
		const handed: (string | undefined)[] = [];
		born.at = first;
		writeFileSync(path, "first");
		readStamped(kept, path, read, true);

		born.at = then;
		touch(1);
		readStamped(
			kept,
			path,
			(at, was) => {
				handed.push(was);
				return read(at);
			},
			true,
		);

		expect(handed, "read, and handed what it read as").toEqual(["first"]);
	});

	it("reads a file laid whole that read as nothing, once its time moves", () => {
		born.at = BORN;
		writeFileSync(path, " ");
		readStamped(kept, path, read, true);

		touch(1);

		expect(readStamped(kept, path, read, true)).toBeUndefined();
		expect(parses, "a read that failed for a moment is tried again").toBe(2);
	});

	it("reads a touched file whose kind is not laid whole", () => {
		born.at = BORN;
		writeFileSync(path, "first");
		readStamped(kept, path, read);

		touch(1);
		readStamped(kept, path, read);

		expect(parses).toBe(2);
	});

	it("keeps what an unreadable file read as, until it changes", () => {
		writeFileSync(path, " ");

		expect(readStamped(kept, path, read)).toBeUndefined();
		expect(readStamped(kept, path, read)).toBeUndefined();
		expect(parses).toBe(1);
	});

	it("forgets a file gone since it was read", () => {
		writeFileSync(path, "first");
		readStamped(kept, path, read);
		rmSync(path);

		expect(readStamped(kept, path, () => "never read")).toBeUndefined();
		expect([...kept.keys()]).toEqual([]);
	});

	it("reads off the thread as it reads on it, sharing what each kept", async () => {
		writeFileSync(path, "first");
		let turned = false;
		setImmediate(() => {
			turned = true;
		});

		const off = await readStampedOff(kept, path, readOff);

		expect(turned, "the thread turned while the file was read").toBe(true);
		expect(off).toBe("first");
		expect(readStamped(kept, path, read)).toBe("first");
		expect(parses).toBe(1);
		rmSync(path);
		expect(
			await readStampedOff(kept, path, async () => "never read"),
		).toBeUndefined();
		expect([...kept.keys()]).toEqual([]);
	});
});
