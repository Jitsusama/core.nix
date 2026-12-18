/**
 * What a folder read as asked keeps of a kind's files: one only ever
 * laid whole is answered unread while it is the file it was, and
 * everything kept goes once what the kind's parses go by says other.
 * And what a listing off the thread costs: each file's stat is taken on
 * the thread, and a file two listings want at once is read once.
 */
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { folderRead } from "../../../../lib/internal/files/folder-mirror.ts";
import type { MirroredFiles } from "../../../../lib/internal/files/mirrored-files.ts";
import { born, stats } from "./support/born.ts";
import { lay as layAt, touch as touchAt } from "./support/laid.ts";

// Each stat says the birth a case sets, whatever its disk would say of one.
vi.mock("node:fs", async (real) =>
	(await import("./support/born.ts")).onThread(await real()),
);
vi.mock("node:fs/promises", async (real) =>
	(await import("./support/born.ts")).offThread(await real()),
);

describe("what a folder read as asked keeps", () => {
	let dir: string;
	let reads: string[];
	let goesBy: string;
	/** A file's words, each read named, parsed by what `goesBy` then says. */
	const said = (path: string, words: string) => {
		reads.push(path.slice(dir.length + 1));
		return `${words} by ${goesBy}`;
	};
	const WORDS: MirroredFiles<string> = {
		suffix: ".txt",
		read: (path) => said(path, readFileSync(path, "utf8")),
		readOff: async (path) => said(path, await readFile(path, "utf8")),
	};
	const WHOLE: MirroredFiles<string> = { ...WORDS, laidWhole: true };
	const KEYED: MirroredFiles<string> = { ...WHOLE, by: () => goesBy };
	const lay = (name: string, words: string) => layAt(join(dir, name), words);
	const touch = (name: string, minute: number) =>
		touchAt(join(dir, name), minute);

	beforeEach(() => {
		dir = mkdtempSync(join(tmpdir(), "folder-kept-"));
		reads = [];
		stats.off = 0;
		goesBy = "kestrel";
		born.at = Date.UTC(2026, 11, 17, 9);
	});

	afterEach(() => {
		rmSync(dir, { recursive: true, force: true });
		delete born.at;
	});

	it("answers a touched file of a kind laid whole unread, however asked", async () => {
		const folder = folderRead(dir, WHOLE);
		lay("a.txt", "first");
		folder.files();

		touch("a.txt", 1);
		const onThread = [...folder.files().values()];
		touch("a.txt", 2);
		const offThread = [...(await folder.refresh()).values()];
		touch("a.txt", 3);
		const alone = folder.file(join(dir, "a.txt"));

		expect([onThread, offThread, alone]).toEqual([
			["first by kestrel"],
			["first by kestrel"],
			"first by kestrel",
		]);
		expect(reads, "read once, though its time moved three times").toEqual([
			"a.txt",
		]);
	});

	it("reads a touched file of a kind that may be written in place", () => {
		const folder = folderRead(dir, WORDS);
		lay("a.txt", "first");
		folder.files();

		touch("a.txt", 1);
		folder.files();

		expect(reads).toEqual(["a.txt", "a.txt"]);
	});

	it("reads a file laid again at the size it was", () => {
		const folder = folderRead(dir, WHOLE);
		lay("a.txt", "first");
		folder.files();

		lay("a.txt", "other");
		touch("a.txt", 1);

		expect([...folder.files().values()]).toEqual(["other by kestrel"]);
	});

	it.each([
		[
			"a listing on the thread",
			(folder: ReturnType<typeof folderRead>) => folder.files(),
		],
		[
			"a listing off the thread",
			(folder: ReturnType<typeof folderRead>) => folder.refresh(),
		],
	])(
		"lets go all it kept before %s answers, once its parses go by other",
		async (_, listed) => {
			const folder = folderRead(dir, KEYED);
			lay("touched.txt", "first");
			lay("untouched.txt", "second");
			folder.files();
			reads = [];

			goesBy = "osprey";
			touch("touched.txt", 1);
			const second = [...(await listed(folder)).values()];

			expect(second.sort()).toEqual(["first by osprey", "second by osprey"]);
			expect(reads.sort()).toEqual(["touched.txt", "untouched.txt"]);
		},
	);

	it("lets go all it kept before one file answers, once its parses go by other", () => {
		const folder = folderRead(dir, KEYED);
		lay("a.txt", "first");
		folder.files();

		goesBy = "osprey";

		expect(folder.file(join(dir, "a.txt"))).toBe("first by osprey");
	});

	it("hands each read what its parses went by at the ask it is of", async () => {
		const handed: (string | undefined)[] = [];
		const folder = folderRead(dir, {
			...KEYED,
			read: (path, _was, by) => {
				handed.push(by);
				return said(path, readFileSync(path, "utf8"));
			},
			readOff: async (path, _was, by) => {
				handed.push(by);
				return said(path, await readFile(path, "utf8"));
			},
		});
		lay("a.txt", "first");
		folder.files();

		goesBy = "osprey";
		await folder.refresh();
		lay("b.txt", "second");
		folder.file(join(dir, "b.txt"));

		expect(handed).toEqual(["kestrel", "osprey", "osprey"]);
	});

	it("takes no file's stat off the thread for a listing off it", async () => {
		const folder = folderRead(dir, WHOLE);
		lay("a.txt", "first");
		lay("b.txt", "second");

		const listed = [...(await folder.refresh()).values()];
		touch("a.txt", 1);
		await folder.refresh();

		expect(listed.sort()).toEqual(["first by kestrel", "second by kestrel"]);
		expect(stats.off, "stats sent to the thread pool").toBe(0);
		expect(reads.sort(), "each read once, off the thread").toEqual([
			"a.txt",
			"b.txt",
		]);
	});

	it("reads a file once for two listings off the thread that ask at once", async () => {
		const folder = folderRead(dir, WHOLE);
		lay("a.txt", "first");

		const both = await Promise.all([folder.refresh(), folder.refresh()]);

		expect(both.map((listed) => [...listed.values()])).toEqual([
			["first by kestrel"],
			["first by kestrel"],
		]);
		expect(reads).toEqual(["a.txt"]);
	});

	it("reads a file again for a listing after one whose read failed", async () => {
		let fails = true;
		const folder = folderRead(dir, {
			...WHOLE,
			readOff: async (path) => {
				if (fails) throw new Error("the disk said no");
				return said(path, await readFile(path, "utf8"));
			},
		});
		lay("a.txt", "first");
		await expect(folder.refresh()).rejects.toThrow("the disk said no");

		fails = false;

		expect([...(await folder.refresh()).values()]).toEqual([
			"first by kestrel",
		]);
	});

	it("keeps what it read while its parses go by what they did", () => {
		const folder = folderRead(dir, KEYED);
		lay("a.txt", "first");
		folder.files();

		folder.files();
		folder.file(join(dir, "a.txt"));

		expect(reads).toEqual(["a.txt"]);
	});
});
