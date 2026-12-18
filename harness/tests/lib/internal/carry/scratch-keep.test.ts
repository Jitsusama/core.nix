/**
 * A session's list of what it keeps, the file `KEEP` right in its
 * quest's scratch (lib/internal/carry/scratch-keep.ts): a path it
 * names goes though it lies in a folder left as made again, the
 * machine it lands on lays it by the list the archive opens with,
 * and the list is read as a stranger's on both.
 */

import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { BOUNDS } from "../../../../lib/internal/carry/scratch-goes.ts";
import { keepOf } from "../../../../lib/internal/carry/scratch-keep.ts";
import { layScratch } from "../../../../lib/internal/carry/scratch-laid.ts";
import { packScratch } from "../../../../lib/internal/carry/scratch-packed.ts";
import { folder, removeAll } from "./support/machines.ts";
import {
	archiveOf,
	heldIn,
	linked,
	type Places,
	placesIn,
	wrote,
} from "./support/scratch-archive.ts";

const NAME = "keeper.scratch.tar";
const NOW = 1_797_100_000_000;

/** What cargo writes in each folder it builds into. */
const TAG = "Signature: 8a477f597d28d172789f06886806bc55\n# cargo's\n";

const BUILT = { why: "build output", needed: false };

/** Why a line of a list that names no path keeps nothing. */
const NO_PATH = "a line of its list that is no path under the scratch";

/** Why a path a list names, where nothing stands, is said. */
const NOT_THERE = "its list names it, and nothing is there";

/** Why a list longer than one is read stays. */
const LONG = "a list past 64 KiB or 256 lines, which keeps nothing";

const made: string[] = [];
afterEach(() => removeAll(made));

const places = (name = "kept"): Places =>
	placesIn(folder(made, name), "QEST-20261216-KEEPER");

const packed = (at: Places) => packScratch({ ...at, name: NAME, taken: [] });

/** The archive at `at` laid into a scratch of another machine's. */
function laidElsewhere(at: Places) {
	const there = places("there");
	const archive = join(at.into, NAME);
	const laid = layScratch({ archive, scratch: there.scratch, now: NOW });
	return { laid, there };
}

describe("a session's list of what it keeps, right in its hypha's scratch", () => {
	it("takes a path it names out of a folder left as made again, and opens the archive", async () => {
		const at = places();
		wrote(at.scratch, "KEEP", "target/release/app\ntmp/run/\nwt-target\n");
		wrote(at.scratch, "0-first.md", "first by name\n");
		wrote(at.scratch, "a-first.md", "then this\n");
		wrote(at.scratch, "target/release/app", "the binary\n");
		wrote(at.scratch, "target/debug/app.o", "o".repeat(40));
		wrote(at.scratch, "tmp/run/out.log", "measured\n");
		wrote(at.scratch, "tmp/other.log", "passing\n");
		wrote(at.scratch, "wt-target/CACHEDIR.TAG", TAG);
		wrote(at.scratch, "wt-target/node_modules/kept.js", "kept\n");

		expect(await packed(at)).toMatchObject({
			files: 7,
			stayed: [
				{ path: "target/", ...BUILT, bytes: 40 },
				{ path: "tmp/", why: "the hypha's temporary folder", needed: false },
			],
			stayedNeeded: 0,
		});
		expect(Object.keys(heldIn(join(at.into, NAME)))).toEqual([
			"KEEP",
			"0-first.md",
			"a-first.md",
			"wt-target",
			"wt-target/CACHEDIR.TAG",
			"wt-target/node_modules",
			"wt-target/node_modules/kept.js",
			// What it took out of a folder left goes last: a harness from
			// before the list lays all that lies ahead of it.
			"target/release/app",
			"tmp/run",
			"tmp/run/out.log",
		]);
	});

	it("says what of it keeps nothing, a line that is no path counted as needed", async () => {
		const at = places();
		wrote(
			at.scratch,
			"KEEP",
			"./target/release/app\n/etc/passwd\ntarget/../up\ntarget/relese/app\n\n",
		);
		wrote(at.scratch, "target/release/app", "the binary\n");

		expect(await packed(at)).toMatchObject({
			files: 2,
			stayed: [
				{ path: "/etc/passwd", why: NO_PATH, needed: true },
				{ path: "target/../up", why: NO_PATH, needed: true },
				{ path: "target/", ...BUILT, bytes: 0 },
				{ path: "target/relese/app", why: NOT_THERE, needed: false },
			],
			stayedNeeded: 2,
		});
	});

	it("names a path it keeps that is past the archive's entries, and takes the rest", async () => {
		const at = places();
		wrote(at.scratch, "KEEP", "target/big\ntarget/small\n");
		for (const n of [1, 2, 3, 4]) wrote(at.scratch, `target/big/${n}.o`, "o\n");
		wrote(at.scratch, "target/small/app", "the binary\n");
		const bounds = { ...BOUNDS, entries: 4 };

		expect(
			await packScratch({ ...at, name: NAME, taken: [], bounds }),
		).toMatchObject({
			files: 2,
			stayed: [
				{ path: "target/big/", why: "past 4 entries in all", needed: true },
				{ path: "target/", ...BUILT, bytes: 8 },
			],
			stayedNeeded: 1,
		});
		expect(Object.keys(heldIn(join(at.into, NAME)))).toEqual([
			"KEEP",
			"target/small",
			"target/small/app",
		]);
	});

	it("speaks of the scratch alone, never of the hypha's folder apart", async () => {
		const at = places();
		const apart = folder(made, "apart");
		wrote(at.scratch, "KEEP", "tmp/pad.txt\n");
		wrote(at.scratch, "tmp/pad.txt", "the scratch's\n");
		wrote(apart, "tmp/pad.txt", "the folder apart's\n");

		const said = await packScratch({ ...at, name: NAME, taken: [], apart });

		expect(said?.stayed.map((one) => one.path)).toEqual([
			`${apart}/tmp/`,
			"tmp/",
		]);
		expect(heldIn(join(at.into, NAME))).toEqual({
			KEEP: "tmp/pad.txt\n",
			"tmp/pad.txt": "the scratch's\n",
		});
	});

	it("leaves the harness's cache in a temporary folder it keeps whole", async () => {
		const at = places();
		wrote(at.scratch, "KEEP", "tmp\n");
		wrote(at.scratch, "tmp/jiti/compiled.cjs", "compiled\n");
		wrote(at.scratch, "tmp/run/out.log", "measured\n");
		const brought = places("brought");
		archiveOf(join(brought.into, NAME), [
			{ path: "KEEP", holds: "tmp\n" },
			{ path: "tmp/jiti/compiled.cjs", holds: "another's\n" },
		]);

		expect(await packed(at)).toMatchObject({ stayed: [], stayedNeeded: 0 });
		expect(Object.keys(heldIn(join(at.into, NAME)))).toEqual([
			"KEEP",
			"tmp",
			"tmp/run",
			"tmp/run/out.log",
		]);
		expect(laidElsewhere(brought).laid).toMatchObject({
			laid: false,
			files: 1,
			stayed: [
				{
					path: NAME,
					why: 'entry 2 of the archive "tmp/jiti/compiled.cjs" can\'t be laid (a name the harness keeps), so nothing after it was read',
				},
			],
		});
	});

	it("is laid by where it lands, with each path it names", async () => {
		const at = places();
		wrote(at.scratch, "KEEP", "target/release/app\nwt-target\n");
		wrote(at.scratch, "target/release/app", "the binary\n");
		wrote(at.scratch, "wt-target/CACHEDIR.TAG", TAG);
		wrote(at.scratch, "wt-target/node_modules/kept.js", "kept\n");
		await packed(at);

		const { laid, there } = laidElsewhere(at);

		expect(laid).toMatchObject({ laid: true, files: 4, stayed: [] });
		expect(await packed(there)).toMatchObject({ files: 4, stayedNeeded: 0 });
		expect(heldIn(join(there.into, NAME))).toEqual(heldIn(join(at.into, NAME)));
	});

	it("keeps nothing for an archive that doesn't open with it", () => {
		const at = places();
		archiveOf(join(at.into, NAME), [
			{ path: "notes.md", holds: "read\n" },
			{ path: "KEEP", holds: "target/release/app\n" },
			{ path: "target/release/app", holds: "the binary\n" },
		]);

		expect(laidElsewhere(at).laid).toMatchObject({
			laid: false,
			files: 2,
			stayed: [
				{
					path: NAME,
					why: 'entry 3 of the archive "target/release/app" can\'t be laid (build output), so nothing after it was read',
				},
			],
		});
	});

	it("takes no path out of what stays for another reason", async () => {
		const at = places();
		wrote(
			at.scratch,
			"KEEP",
			[
				"target/.cargo/config",
				"target/id_rsa",
				"target/linked/app",
				"target/clone/src/main.rs",
				"target/gone/app",
				"target/.gone",
				"tmp/run/out.log",
				".hidden",
			].join("\n"),
		);
		wrote(at.scratch, "tmp/.git/HEAD", "ref: refs/heads/main\n");
		wrote(at.scratch, "tmp/run/out.log", "a checkout's\n");
		wrote(at.scratch, "target/.cargo/config", "hidden\n");
		wrote(at.scratch, "target/id_rsa", "a key\n");
		wrote(at.scratch, "target/clone/.git/HEAD", "ref: refs/heads/main\n");
		wrote(at.scratch, "target/clone/src/main.rs", "fn main() {}\n");
		wrote(at.scratch, ".hidden", "unseen\n");
		const elsewhere = folder(made, "elsewhere");
		wrote(elsewhere, "app", "another's\n");
		linked(join(at.scratch, "target"), "linked", elsewhere);

		expect(await packed(at)).toMatchObject({
			files: 1,
			stayed: [
				// The needed by their weight, then by path: 34 bytes each of
				// the checkouts, 7 of each hidden name, 6 of the key.
				{ path: "target/clone/", why: "a git checkout", needed: true },
				{ path: "tmp/", why: "a git checkout", needed: true },
				{ path: ".hidden", why: "a hidden name", needed: true },
				{ path: "target/.cargo/config", why: "a hidden name", needed: true },
				{ path: "target/id_rsa", why: "named for a secret", needed: true },
				{ path: "target/linked", why: "a link", needed: true },
				{ path: "target/", ...BUILT },
				{ path: "target/.gone", why: NOT_THERE, needed: false },
				{ path: "target/gone/app", why: NOT_THERE, needed: false },
				{ path: "tmp/", why: "the hypha's temporary folder", needed: false },
			],
			stayedNeeded: 6,
		});
		expect(Object.keys(heldIn(join(at.into, NAME)))).toEqual(["KEEP"]);
	});

	it("lays no path it names that stays for another reason", () => {
		const at = places();
		archiveOf(join(at.into, NAME), [
			{ path: "KEEP", holds: "target/id_rsa\nhandover/skiff/a.done.json\n" },
			{ path: "target/id_rsa", holds: "a key\n" },
		]);

		expect(laidElsewhere(at).laid).toMatchObject({
			laid: false,
			files: 1,
			stayed: [
				{
					path: NAME,
					why: 'entry 2 of the archive "target/id_rsa" can\'t be laid (named for a secret), so nothing after it was read',
				},
			],
		});
	});

	it("is read as a stranger's: its lines held to paths under the scratch", () => {
		const keep = keepOf(
			Buffer.from(
				"/etc/passwd\n../up/target\nlabs/../../out\n\nlabs//x\r\n  target/release/ \nlabs/./y\n./tmp/run\n",
			),
		);

		expect(keep.under("")).toEqual(["target/release", "tmp/run"]);
		expect(keep.amiss.map((one) => one.path)).toEqual([
			"/etc/passwd",
			"../up/target",
			"labs/../../out",
			"labs//x",
			"labs/./y",
		]);
		const held = ["target/release/app", "target/released", "target"];
		expect(held.filter((path) => keep.holds(path))).toEqual([
			"target/release/app",
		]);
		expect(keep.under("target")).toEqual(["target/release"]);
	});

	it("names once a path it names twice, or under another it names", () => {
		const keep = keepOf(
			Buffer.from("target/release/app\ntarget/release\ntarget/release/\n"),
		);

		expect(keep.under("target")).toEqual(["target/release"]);
	});

	it("reads a line of many names at once, and keeps nothing by it", () => {
		const deep = `${"a/".repeat(30_000)}a`;

		const keep = keepOf(Buffer.from(`${deep}\ntarget/release\n`));

		expect(keep.under("")).toEqual(["target/release"]);
		expect(keep.holds(deep), "the line of 30,001 names").toBe(false);
		expect(keep.amiss).toEqual([{ path: deep, why: NO_PATH, needed: true }]);
	});

	it.each([
		["257 lines", "target/a\n".repeat(257)],
		[
			"more than 64 KiB",
			`${"target/release/app\n".repeat(200)}${"#".repeat(64 * 1024)}\n`,
		],
	])("stays itself, named and needed, where it holds %s", async (_, list) => {
		const at = places();
		wrote(at.scratch, "KEEP", list);
		wrote(at.scratch, "target/release/app", "the binary\n");

		expect(await packed(at)).toMatchObject({
			files: 0,
			stayed: [
				{ path: "KEEP", why: LONG, needed: true },
				{ path: "target/", ...BUILT, bytes: 11 },
			],
			stayedNeeded: 1,
		});
	});

	it("keeps nothing where it is longer than a list is read, or no plain file", async () => {
		const lines = keepOf(Buffer.from("target/a\n".repeat(257)));
		const bytes = keepOf(Buffer.from(`target/${"a".repeat(64 * 1024)}\n`));
		const at = places();
		mkdirSync(join(at.scratch, "KEEP"));
		wrote(at.scratch, "KEEP/target-release", "a folder's\n");
		wrote(at.scratch, "target/release/app", "the binary\n");

		expect(lines.under("target"), "of 257 lines").toEqual([]);
		expect(bytes.under("target"), "of a line past 64 KiB").toEqual([]);
		expect(
			keepOf(Buffer.from("target/a\n".repeat(256))).under("target"),
			"of 256 lines",
		).toEqual(["target/a"]);
		expect((await packed(at))?.stayed).toEqual([
			{ path: "target/", ...BUILT, bytes: 11 },
		]);
	});
});
