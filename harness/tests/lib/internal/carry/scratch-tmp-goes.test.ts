/**
 * The quest's temporary folder as a carry packs it
 * (lib/internal/carry/scratch-packed.ts), and the list of what a
 * session leaves, the file `LEAVE` right in its quest's scratch
 * (lib/internal/carry/scratch-keep.ts): the folder goes as the rest
 * of a scratch does, last and displacing none of it, where the
 * machine it goes to lays it, and a path a session names in its
 * list stays, said and not needed.
 */

import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { layScratch } from "../../../../lib/internal/carry/scratch-laid.ts";
import { packScratch } from "../../../../lib/internal/carry/scratch-packed.ts";
import { folder, removeAll } from "./support/machines.ts";
import {
	heldIn,
	linked,
	type Places,
	placesIn,
	wrote,
} from "./support/scratch-archive.ts";

const NAME = "tmp-goer.scratch.tar";

const BUILT = { why: "build output", needed: false };

/** Why a path its session's list names stays. */
const LEFT = { why: "its session's list leaves it", needed: false };

/** Why the folder stays whole for a machine that doesn't lay it. */
const TMP = "the quest's temporary folder";

/** Why a pipe stays, wherever it lies. */
const NO_FILE = "neither a plain file nor a folder";

interface Bounds {
	readonly archiveBytes: number;
	readonly fileBytes: number;
	readonly entries: number;
}

const WIDE: Bounds = { archiveBytes: 1 << 20, fileBytes: 1 << 16, entries: 64 };

const made: string[] = [];
afterEach(() => removeAll(made));

const places = (name = "goes"): Places =>
	placesIn(folder(made, name), "QEST-20261216-TMPGOE");

/** Packs for a machine that lays the temporary folder, unless `lays` says not. */
const packed = (at: Places, bounds?: Bounds, lays = true) =>
	packScratch({
		...at,
		name: NAME,
		taken: [],
		...(lays ? { tmpGoes: true } : {}),
		...(bounds ? { bounds } : {}),
	});

const pathsIn = (at: Places) => Object.keys(heldIn(join(at.into, NAME)));

/** The landing machine's clock, in milliseconds. */
const NOW = 1_797_450_000_000;

/** The archive at `at` laid into a scratch of another machine's. */
function laidElsewhere(at: Places) {
	const there = places("there");
	const archive = join(at.into, NAME);
	const laid = layScratch({ archive, scratch: there.scratch, now: NOW });
	return { laid, there };
}

describe("the quest's temporary folder, for a machine that lays it", () => {
	it("goes last, after all else and what a list keeps", async () => {
		const at = places();
		wrote(at.scratch, "KEEP", "target/release/app\n");
		wrote(at.scratch, "notes.md", "read\n");
		wrote(at.scratch, "zeta.md", "named after it\n");
		wrote(at.scratch, "target/release/app", "the binary\n");
		wrote(at.scratch, "tmp/run/out.log", "measured\n");

		expect(await packed(at)).toMatchObject({
			files: 5,
			stayed: [{ path: "target/", ...BUILT }],
			stayedNeeded: 0,
		});
		expect(pathsIn(at)).toEqual([
			"KEEP",
			"notes.md",
			"zeta.md",
			"target/release/app",
			"tmp",
			"tmp/run",
			"tmp/run/out.log",
		]);
	});

	it("is the first to stay where the archive's bytes are passed", async () => {
		const at = places();
		// The largest file of all lies outside it, and goes.
		wrote(at.scratch, "notes.md", "n".repeat(3000));
		wrote(at.scratch, "tmp/a.log", "a".repeat(2000));
		wrote(at.scratch, "tmp/b.log", "b".repeat(100));

		expect(await packed(at, { ...WIDE, archiveBytes: 7000 })).toMatchObject({
			files: 2,
			stayed: [
				{ path: "tmp/a.log", why: "past 7000 bytes in all", needed: true },
			],
			stayedNeeded: 1,
		});
		expect(pathsIn(at)).toEqual(["notes.md", "tmp", "tmp/b.log"]);
	});

	it("takes no entry an entry named after it needs", async () => {
		const at = places();
		wrote(at.scratch, "a.md");
		wrote(at.scratch, "tmp/one.log");
		wrote(at.scratch, "tmp/two.log");
		wrote(at.scratch, "zeta.md");

		expect(await packed(at, { ...WIDE, entries: 4 })).toMatchObject({
			files: 2,
			stayed: [{ path: "tmp/", why: "past 4 entries in all", needed: true }],
		});
		expect(pathsIn(at)).toEqual(["a.md", "zeta.md"]);
	});

	it("leaves in it what stays anywhere, and says nothing of the harness's cache", async () => {
		const at = places();
		wrote(at.scratch, "tmp/build/target/x.o", "o".repeat(10));
		wrote(at.scratch, "tmp/.cache/x");
		wrote(at.scratch, "tmp/repo/.git/HEAD", "ref: refs/heads/main\n");
		wrote(at.scratch, "tmp/jiti/compiled.cjs");
		wrote(at.scratch, "tmp/run/out.log", "measured\n");

		expect(await packed(at)).toMatchObject({
			files: 1,
			stayed: [
				{ path: "tmp/.cache/", why: "a hidden name", needed: true },
				{ path: "tmp/repo/", why: "a git checkout", needed: true },
				{ path: "tmp/build/target/", ...BUILT, bytes: 10 },
			],
			stayedNeeded: 2,
		});
		expect(pathsIn(at)).toEqual([
			"tmp",
			"tmp/build",
			"tmp/run",
			"tmp/run/out.log",
		]);
	});

	it("names a link and a pipe in it as not needed, which anywhere else are", async () => {
		const at = places();
		wrote(at.scratch, "labs/run/out.log");
		wrote(at.scratch, "tmp/run/out.log");
		linked(at.scratch, "labs/latest", "run");
		linked(at.scratch, "tmp/latest", "run");
		execFileSync("mkfifo", [join(at.scratch, "labs", "pipe")]);
		execFileSync("mkfifo", [join(at.scratch, "tmp", "pipe")]);

		expect(await packed(at)).toMatchObject({
			files: 2,
			stayed: [
				{ path: "labs/latest", why: "a link", needed: true },
				{ path: "labs/pipe", why: NO_FILE, needed: true },
				{ path: "tmp/latest", why: "a link", needed: false },
				{ path: "tmp/pipe", why: NO_FILE, needed: false },
			],
			stayedNeeded: 2,
		});
	});

	it("is said nowhere where it holds the harness's cache alone", async () => {
		const at = places();
		wrote(at.scratch, "notes.md");
		wrote(at.scratch, "tmp/jiti/compiled.cjs");

		expect(await packed(at)).toMatchObject({ files: 1, stayed: [] });
		expect(pathsIn(at)).toEqual(["notes.md"]);
	});
});

describe("the quest's temporary folder, laid where its session lands", () => {
	it("is laid as it was packed, beside the rest", async () => {
		const at = places();
		wrote(at.scratch, "notes.md", "read\n");
		wrote(at.scratch, "tmp/run/out.log", "measured\n");
		wrote(at.scratch, "tmp/pad.txt", "a thought\n");
		await packed(at);

		const { laid, there } = laidElsewhere(at);

		expect(laid).toMatchObject({ laid: true, files: 3, stayed: [] });
		expect(readFileSync(join(there.scratch, "tmp/run/out.log"), "utf8")).toBe(
			"measured\n",
		);
		expect(readFileSync(join(there.scratch, "tmp/pad.txt"), "utf8")).toBe(
			"a thought\n",
		);
	});
});

describe("the quest's temporary folder, for a machine that doesn't lay it", () => {
	it("stays whole, named and needed", async () => {
		const at = places();
		wrote(at.scratch, "notes.md");
		wrote(at.scratch, "tmp/run/out.log", "measured\n");

		expect(await packed(at, undefined, false)).toMatchObject({
			files: 1,
			stayed: [{ path: "tmp/", why: TMP, needed: true }],
			stayedNeeded: 1,
		});
		expect(pathsIn(at)).toEqual(["notes.md"]);
	});

	it("still sends what a list keeps of it", async () => {
		const at = places();
		wrote(at.scratch, "KEEP", "tmp/run\n");
		wrote(at.scratch, "tmp/run/out.log", "measured\n");
		wrote(at.scratch, "tmp/other.log");

		expect(await packed(at, undefined, false)).toMatchObject({
			files: 2,
			stayed: [{ path: "tmp/", why: TMP, needed: true }],
		});
		expect(pathsIn(at)).toEqual(["KEEP", "tmp/run", "tmp/run/out.log"]);
	});
});

describe("a session's list of what it leaves, right in its quest's scratch", () => {
	it("leaves a path it names, said with its bytes and not needed, and goes itself", async () => {
		const at = places("leaves");
		wrote(at.scratch, "LEAVE", "labs/data/\n./tmp/big.bin\n");
		wrote(at.scratch, "labs/data/a.bin", "a".repeat(100));
		wrote(at.scratch, "labs/notes.md");
		wrote(at.scratch, "tmp/big.bin", "b".repeat(50));
		wrote(at.scratch, "tmp/out.log");

		expect(await packed(at)).toMatchObject({
			files: 3,
			stayed: [
				{ path: "labs/data/", ...LEFT, bytes: 100 },
				{ path: "tmp/big.bin", ...LEFT, bytes: 50 },
			],
			stayedNeeded: 0,
		});
		expect(pathsIn(at)).toEqual([
			"LEAVE",
			"labs",
			"labs/notes.md",
			"tmp",
			"tmp/out.log",
		]);
	});

	it("leaves a folder whole, whatever a list keeps of it", async () => {
		const at = places("leaves");
		wrote(at.scratch, "KEEP", "target/release/app\n");
		wrote(at.scratch, "LEAVE", "target\n");
		wrote(at.scratch, "target/release/app", "the binary\n");

		expect(await packed(at)).toMatchObject({
			stayed: [{ path: "target/", ...LEFT, bytes: 11 }],
		});
		expect(pathsIn(at)).toEqual(["KEEP", "LEAVE"]);
	});

	it("leaves nothing by a line that is no path under the scratch, and says nothing of it", async () => {
		const at = places("leaves");
		wrote(at.scratch, "LEAVE", "../up\n/etc/passwd\nlabs//x\n");
		wrote(at.scratch, "labs/x");

		expect(await packed(at)).toMatchObject({ files: 2, stayed: [] });
		expect(pathsIn(at)).toEqual(["LEAVE", "labs", "labs/x"]);
	});

	it("leaves nothing where it is longer than a list is read", async () => {
		const at = places("leaves");
		wrote(at.scratch, "LEAVE", "labs\n".repeat(257));
		wrote(at.scratch, "labs/x");

		expect(await packed(at)).toMatchObject({ files: 2, stayed: [] });
	});

	it("is no list in a folder under the scratch", async () => {
		const at = places("leaves");
		wrote(at.scratch, "labs/LEAVE", "labs\n");
		wrote(at.scratch, "labs/x");

		expect(await packed(at)).toMatchObject({ files: 2, stayed: [] });
	});
});
