/**
 * The one read as asked of each folder of a kind's files: every reader
 * of a folder is answered from one parse of each file, a file laid anew
 * is read for them all, and each folder and each kind keeps its own.
 */
import {
	chmodSync,
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
} from "node:fs";
import { readFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { folderReads } from "../../../../lib/internal/files/folder-reads.ts";
import type { MirroredFiles } from "../../../../lib/internal/files/mirrored-files.ts";
import { lay } from "./support/laid.ts";

describe("a kind's read of each folder", () => {
	let dir: string;
	let other: string;
	let reads: string[];
	/** A file's words, each read of it named by its folder and file. */
	const said = (path: string, words: string) => {
		reads.push(path.slice(tmpdir().length + 1).replace(/-[^/]+\//, "/"));
		return { words };
	};
	const WORDS: MirroredFiles<{ words: string }> = {
		suffix: ".txt",
		read: (path) => said(path, readFileSync(path, "utf8")),
		readOff: async (path) => said(path, await readFile(path, "utf8")),
		laidWhole: true,
	};
	/** The same files read another way, as another kind would read them. */
	const SHOUTS: MirroredFiles<{ words: string }> = {
		...WORDS,
		read: (path) => said(path, readFileSync(path, "utf8").toUpperCase()),
	};

	beforeEach(() => {
		dir = mkdtempSync(join(tmpdir(), "reads-"));
		other = mkdtempSync(join(tmpdir(), "others-"));
		reads = [];
	});

	afterEach(() => {
		rmSync(dir, { recursive: true, force: true });
		rmSync(other, { recursive: true, force: true });
	});

	it("parses a file once for every reader of its folder", async () => {
		lay(join(dir, "kestrel.txt"), "hovers");
		const read = folderReads(WORDS);

		const [first] = read(dir).files().values();
		const [again] = read(dir).files().values();
		const [listed] = (await read(dir).refresh()).values();

		expect(first).toEqual({ words: "hovers" });
		expect(again).toBe(first);
		expect(listed).toBe(first);
		expect(read(dir).file(join(dir, "kestrel.txt"))).toBe(first);
		expect(reads).toEqual(["reads/kestrel.txt"]);
	});

	it("reads a file laid anew for a reader that asked before it was", () => {
		lay(join(dir, "kestrel.txt"), "hovers");
		const read = folderReads(WORDS);
		const before = read(dir);
		before.files();

		lay(join(dir, "kestrel.txt"), "stoops");
		const [next] = read(dir).files().values();

		expect(next).toEqual({ words: "stoops" });
		expect([...before.files().values()][0]).toBe(next);
		expect(reads).toEqual(["reads/kestrel.txt", "reads/kestrel.txt"]);
	});

	it("keeps each folder's files, and each kind's, apart", () => {
		lay(join(dir, "kestrel.txt"), "hovers");
		lay(join(other, "kestrel.txt"), "perches");
		const read = folderReads(WORDS);

		const here = [...read(dir).files().values()];
		const there = [...read(other).files().values()];
		const anotherKinds = [...folderReads(SHOUTS)(dir).files().values()];

		expect(here).toEqual([{ words: "hovers" }]);
		expect(there).toEqual([{ words: "perches" }]);
		expect(anotherKinds).toEqual([{ words: "HOVERS" }]);
		expect([...read(dir).files().values()][0]).toBe(here[0]);
		expect(reads).toEqual([
			"reads/kestrel.txt",
			"others/kestrel.txt",
			"reads/kestrel.txt",
		]);
	});

	it("reads a folder removed and made again as it now stands", () => {
		lay(join(dir, "kestrel.txt"), "hovers");
		const read = folderReads(WORDS);
		read(dir).files();

		rmSync(dir, { recursive: true });
		const gone = [...read(dir).files().values()];
		mkdirSync(dir);
		lay(join(dir, "merlin.txt"), "dashes");

		expect(gone).toEqual([]);
		expect([...read(dir).files().values()]).toEqual([{ words: "dashes" }]);
	});

	// Root reads a folder whatever its mode, so it meets no unreadable one.
	it.skipIf(process.getuid?.() === 0)(
		"answers what a folder last listed to a reader that asks while it can't be read",
		() => {
			lay(join(dir, "kestrel.txt"), "hovers");
			const read = folderReads(WORDS);
			const [first] = read(dir).files().values();

			chmodSync(dir, 0o000);
			let unreadable: unknown;
			try {
				[unreadable] = read(dir).files().values();
			} finally {
				chmodSync(dir, 0o700);
			}

			expect(first).toEqual({ words: "hovers" });
			expect(unreadable).toBe(first);
		},
	);
});
