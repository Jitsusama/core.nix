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
import { chmodSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { keepIn } from "../../../../lib/internal/carry/scratch-keep.ts";
import { layScratch } from "../../../../lib/internal/carry/scratch-laid.ts";
import { packScratch } from "../../../../lib/internal/carry/scratch-packed.ts";
import { folder, removeAll } from "./support/machines.ts";
import {
	linked,
	pathsHeldIn,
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

/** Why what a run kept from every other account stays, in that folder. */
const OWN = { why: "its owner's alone to read", needed: false };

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
const packed = (
	at: Places & { readonly apart?: string },
	bounds?: Bounds,
	lays = true,
) =>
	packScratch({
		...at,
		name: NAME,
		taken: [],
		...(lays ? { tmpGoes: true } : {}),
		...(bounds ? { bounds } : {}),
	});

const pathsIn = (at: Places) => pathsHeldIn(join(at.into, NAME));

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

	it("takes no entry an entry named after it needs, and leaves of it only what has no room", async () => {
		const at = places();
		wrote(at.scratch, "a.md");
		wrote(at.scratch, "tmp/one.log");
		wrote(at.scratch, "tmp/two.log");
		wrote(at.scratch, "zeta.md");

		expect(await packed(at, { ...WIDE, entries: 4 })).toMatchObject({
			files: 3,
			stayed: [
				{ path: "tmp/two.log", why: "past 4 entries in all", needed: true },
			],
		});
		expect(pathsIn(at)).toEqual(["a.md", "zeta.md", "tmp", "tmp/one.log"]);
	});

	it("leaves a folder of it with more entries than there is room for, and sends the rest", async () => {
		const at = places();
		wrote(at.scratch, "notes.md");
		wrote(at.scratch, "tmp/a.log");
		wrote(at.scratch, "tmp/unpacked/one");
		wrote(at.scratch, "tmp/unpacked/two");
		wrote(at.scratch, "tmp/unpacked/three");
		wrote(at.scratch, "tmp/z.log");

		expect(await packed(at, { ...WIDE, entries: 5 })).toMatchObject({
			files: 3,
			stayed: [
				{ path: "tmp/unpacked/", why: "past 5 entries in all", needed: true },
			],
			stayedNeeded: 1,
		});
		expect(pathsIn(at)).toEqual(["notes.md", "tmp", "tmp/a.log", "tmp/z.log"]);
	});

	it("is the last of it to stay, what a list keeps, where the archive's bytes are passed", async () => {
		const at = places();
		wrote(at.scratch, "KEEP", "tmp/run\n");
		wrote(at.scratch, "notes.md", "n".repeat(1000));
		wrote(at.scratch, "tmp/other.log", "o".repeat(1500));
		// The largest file of the folder, which its session named.
		wrote(at.scratch, "tmp/run/out.log", "k".repeat(2000));

		expect(await packed(at, { ...WIDE, archiveBytes: 7500 })).toMatchObject({
			files: 3,
			stayed: [
				{ path: "tmp/other.log", why: "past 7500 bytes in all", needed: true },
			],
		});
		expect(pathsIn(at)).toEqual([
			"KEEP",
			"notes.md",
			"tmp",
			"tmp/run",
			"tmp/run/out.log",
		]);
	});

	it("is walked first, what a list keeps of it, where its entries are passed", async () => {
		const at = places();
		wrote(at.scratch, "KEEP", "tmp/run\n");
		wrote(at.scratch, "notes.md");
		wrote(at.scratch, "tmp/a.log");
		wrote(at.scratch, "tmp/run/out.log", "measured\n");
		wrote(at.scratch, "tmp/z.log");

		expect(await packed(at, { ...WIDE, entries: 5 })).toMatchObject({
			files: 3,
			stayed: [
				{ path: "tmp/a.log", why: "past 5 entries in all", needed: true },
				{ path: "tmp/z.log", why: "past 5 entries in all", needed: true },
			],
		});
		expect(pathsIn(at)).toEqual([
			"KEEP",
			"notes.md",
			"tmp",
			"tmp/run",
			"tmp/run/out.log",
		]);
	});

	it("neither takes nor names what the harness itself keeps in it", async () => {
		const at = places();
		wrote(at.scratch, "tmp/arriving-Ab12Cd/01a2.jsonl", "another's log\n");
		wrote(at.scratch, "tmp/jiti/compiled.cjs");
		wrote(at.scratch, "tmp/jiti.old-41-1797450000/compiled.cjs");
		wrote(at.scratch, "tmp/pi-web-chrome/41-ab12/Cookies", "signed in\n");
		wrote(at.scratch, "tmp/run/out.log", "measured\n");

		expect(await packed(at)).toMatchObject({ files: 1, stayed: [] });
		expect(pathsIn(at)).toEqual(["tmp", "tmp/run", "tmp/run/out.log"]);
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

	it("leaves what a run kept to its own account in it as not needed, and takes what a list names of that", async () => {
		const at = places();
		wrote(at.scratch, "KEEP", "tmp/asked.txt\ntmp/run-b2/out.log\n");
		const alone = [
			wrote(at.scratch, "labs/alone.txt", "a lab's own\n"),
			wrote(at.scratch, "tmp/tmp.Ab12Cd", "a sign-in for one run\n"),
			wrote(at.scratch, "tmp/asked.txt", "asked for\n"),
		];
		wrote(at.scratch, "tmp/run-a1/out.log", "one run's\n");
		wrote(at.scratch, "tmp/run-b2/out.log", "asked for\n");
		wrote(at.scratch, "tmp/open.log", "measured\n");
		for (const file of alone) chmodSync(file, 0o600);
		for (const run of ["run-a1", "run-b2"]) {
			chmodSync(join(at.scratch, "tmp", run), 0o700);
		}

		const said = await packed(at);

		expect(said).toMatchObject({ files: 5, stayedNeeded: 0 });
		const stayed = said?.stayed.map(({ path, why, needed }) => ({
			path,
			why,
			needed,
		}));
		expect(stayed).toHaveLength(3);
		expect(stayed).toEqual(
			expect.arrayContaining([
				{ path: "tmp/tmp.Ab12Cd", ...OWN },
				{ path: "tmp/run-a1/", ...OWN },
				{ path: "tmp/run-b2/", ...OWN },
			]),
		);
		expect(pathsIn(at).filter((path) => !path.endsWith("tmp"))).toEqual([
			"KEEP",
			"labs",
			"labs/alone.txt",
			"tmp/asked.txt",
			"tmp/run-b2/out.log",
			"tmp/open.log",
		]);
	});

	it.each([true, false])(
		"names a link in it that a list keeps as needed (lays it: %s)",
		async (lays) => {
			const at = places();
			wrote(at.scratch, "KEEP", "tmp/latest\n");
			wrote(at.scratch, "tmp/run/out.log");
			linked(at.scratch, "tmp/latest", "run");

			const said = await packed(at, undefined, lays);

			expect(said?.stayed).toContainEqual({
				path: "tmp/latest",
				why: "a link",
				needed: true,
			});
		},
	);

	it("is said nowhere where it holds the harness's own alone", async () => {
		const at = places();
		wrote(at.scratch, "notes.md");
		wrote(at.scratch, "tmp/jiti/compiled.cjs");
		wrote(at.scratch, "tmp/jiti.old-41-1797450000/compiled.cjs");

		for (const lays of [true, false]) {
			const into = places("again").into;
			const said = await packed({ ...at, into }, undefined, lays);
			expect(said, `lays it: ${lays}`).toMatchObject({ files: 1, stayed: [] });
			expect(pathsIn({ ...at, into })).toEqual(["notes.md"]);
		}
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

	it("is not needed where a list keeps all a session wrote in it", async () => {
		const at = places();
		wrote(at.scratch, "KEEP", "tmp/run\n");
		wrote(at.scratch, "tmp/run/out.log", "measured\n");
		wrote(at.scratch, "tmp/jiti/compiled.cjs");

		expect(await packed(at, undefined, false)).toMatchObject({
			files: 2,
			stayed: [{ path: "tmp/", why: TMP, needed: false }],
			stayedNeeded: 0,
		});
	});

	it("is not needed where it holds only what is made again or a run's leaving", async () => {
		const at = places();
		wrote(at.scratch, "tmp/node_modules/pkg/index.js");
		wrote(at.scratch, "tmp/target/debug/app");
		linked(at.scratch, "tmp/latest", "target");
		execFileSync("mkfifo", [join(at.scratch, "tmp", "pipe")]);

		expect(await packed(at, undefined, false)).toMatchObject({
			stayed: [{ path: "tmp/", why: TMP, needed: false }],
			stayedNeeded: 0,
		});
	});

	it("is not needed where all a session wrote in it was kept to its own account", async () => {
		const at = places();
		chmodSync(wrote(at.scratch, "tmp/tmp.Ab12Cd", "for one run\n"), 0o600);
		wrote(at.scratch, "tmp/run-a1/out.log", "one run's\n");
		chmodSync(join(at.scratch, "tmp", "run-a1"), 0o700);

		expect(await packed(at, undefined, false)).toMatchObject({
			stayed: [{ path: "tmp/", why: TMP, needed: false }],
			stayedNeeded: 0,
		});
	});

	it("is needed for a plain file named as build output is, and for a hidden name", async () => {
		for (const name of ["tmp/result", "tmp/.env"]) {
			const at = places();
			wrote(at.scratch, name, "a session's own\n");

			expect(await packed(at, undefined, false), name).toMatchObject({
				stayed: [{ path: "tmp/", why: TMP, needed: true }],
				stayedNeeded: 1,
			});
		}
	});
});

describe("the quest's temporary folder, in the quest's folder apart from its scratch", () => {
	/** The quest's folder under the cache's own workspaces, beside `at`. */
	const apartOf = (at: Places) =>
		join(at.into, "cache", "QEST-20261216-TMPGOE");

	it("stays whole and needed where the scratch holds one too", async () => {
		const at = places();
		const apart = apartOf(at);
		wrote(at.scratch, "tmp/out.log");
		wrote(apart, "tmp/other.log");

		expect(await packed({ ...at, apart })).toMatchObject({
			files: 1,
			stayed: [
				{
					path: `${apart}/tmp/`,
					why: "a name the scratch holds too",
					needed: true,
				},
			],
		});
	});

	it("goes last, and leaves of it only what has no room, where the scratch holds none", async () => {
		const at = places();
		const apart = apartOf(at);
		wrote(at.scratch, "notes.md");
		wrote(apart, "tmp/one.log");
		wrote(apart, "tmp/two.log");
		wrote(apart, "zeta.md");

		expect(
			await packed({ ...at, apart }, { ...WIDE, entries: 4 }),
		).toMatchObject({
			files: 3,
			stayed: [
				{
					path: `${apart}/tmp/two.log`,
					why: "past 4 entries in all",
					needed: true,
				},
			],
		});
		expect(pathsIn(at)).toEqual(["notes.md", "zeta.md", "tmp", "tmp/one.log"]);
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

	it("leaves a checkout it names, said as not needed: its session says it is made again", async () => {
		const at = places("leaves");
		wrote(at.scratch, "LEAVE", "clones/core\n");
		wrote(at.scratch, "clones/core/.git/HEAD", "ref: refs/heads/main\n");
		wrote(at.scratch, "clones/core/README.md", "r".repeat(79));

		expect(await packed(at)).toMatchObject({
			stayed: [{ path: "clones/core/", ...LEFT, bytes: 100 }],
			stayedNeeded: 0,
		});
	});

	it("still names as needed a tree its carry left under a path it names", async () => {
		const at = places("leaves");
		wrote(at.scratch, "LEAVE", "clones\n");
		const left = join(at.scratch, "clones", "core");
		wrote(left, ".git/HEAD", "ref: refs/heads/main\n");

		const said = await packScratch({
			...at,
			name: NAME,
			taken: [],
			left: [left],
			tmpGoes: true,
		});

		expect(said).toMatchObject({
			stayed: [
				{ path: "clones/core/", why: "a tree its carry left", needed: true },
				{ path: "clones/", ...LEFT },
			],
			stayedNeeded: 1,
		});
	});

	it("leaves by its good lines beside one that is no path", async () => {
		const at = places("leaves");
		wrote(at.scratch, "LEAVE", "../up\nlabs/data\n");
		wrote(at.scratch, "labs/data/a.bin", "a".repeat(100));
		wrote(at.scratch, "labs/x");

		expect(await packed(at)).toMatchObject({
			files: 2,
			stayed: [{ path: "labs/data/", ...LEFT, bytes: 100 }],
			stayedNeeded: 0,
		});
	});

	it("is read only where the walk met it by its own name", async () => {
		const at = places("leaves");
		wrote(at.scratch, "KEEP", "target/app\n");
		wrote(at.scratch, "LEAVE", "labs\n");

		const keepOnly = await keepIn(at.scratch, { keep: true, leave: false });
		const leaveOnly = await keepIn(at.scratch, { keep: false, leave: true });

		expect(
			[keepOnly.holds("target/app"), keepOnly.leaves("labs")],
			"asked for KEEP alone",
		).toEqual([true, false]);
		expect(
			[leaveOnly.holds("target/app"), leaveOnly.leaves("labs")],
			"asked for LEAVE alone",
		).toEqual([false, true]);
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
