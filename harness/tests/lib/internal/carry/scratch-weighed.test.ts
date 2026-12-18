/**
 * What a carry leaves of a scratch, weighed
 * (lib/internal/carry/scratch-weighed.ts), from real folders: each
 * needed path that stays says its bytes, a folder its entries too,
 * and a record names the heaviest first. On 18 December 2026 a done
 * file named sixty-four dot-names ahead of a folder of six gigabytes
 * left whole, and said no size of any.
 */

import { mkdirSync, symlinkSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	packedSaid,
	packedSaidIn,
	saidOf,
	WHY,
} from "../../../../lib/internal/carry/scratch-goes.ts";
import { packScratch } from "../../../../lib/internal/carry/scratch-packed.ts";
import { weighStayed } from "../../../../lib/internal/carry/scratch-weighed.ts";
import { folder, removeAll } from "./support/machines.ts";
import { wrote } from "./support/scratch-archive.ts";

const SESSION = "0199aaaa-0000-7000-8000-00000000000b";
const NAME = `${SESSION}.scratch.tar`;

const made: string[] = [];
afterEach(() => removeAll(made));

/** A hypha's scratch, and the folder its archive is written in. */
function places(): { readonly scratch: string; readonly into: string } {
	const at = folder(made, "scratch");
	const scratch = join(at, "QEST-20261218-WEIGHD");
	mkdirSync(scratch);
	const into = join(at, "staging");
	mkdirSync(into);
	return { scratch, into };
}

const BOUNDS = { archiveBytes: 1 << 20, fileBytes: 1 << 16, entries: 64 };

/** Packs the scratch at `at` under the session's name, on `bounds`. */
const packed = (
	at: { readonly scratch: string; readonly into: string },
	bounds = BOUNDS,
) => packScratch({ ...at, name: NAME, taken: [], bounds });

describe("what a carry leaves of a scratch, as its done file says it", () => {
	it("says the bytes of a file that stays and is needed", async () => {
		const at = places();
		wrote(at.scratch, "notes.md", "read\n");
		wrote(at.scratch, ".env", "KEY=value\n");

		expect(await packed(at)).toMatchObject({
			files: 1,
			stayed: [{ path: ".env", why: "a hidden name", needed: true, bytes: 10 }],
			stayedNeeded: 1,
			stayedNeededBytes: 10,
		});
	});

	it("says the bytes and the entries of a folder that stays and is needed, through no link", async () => {
		const at = places();
		wrote(at.scratch, "snap/repo/.git/HEAD", "ref: refs/heads/main\n");
		wrote(at.scratch, "snap/repo/.git/objects/ab/cdef", "x".repeat(700));
		wrote(at.scratch, "elsewhere.bin", "y".repeat(5000));
		symlinkSync(
			join(at.scratch, "elsewhere.bin"),
			join(at.scratch, "snap/repo/.git/linked"),
		);
		wrote(at.scratch, "snap/repo/read.md", "kept\n");

		const said = await packed(at);

		// .git, HEAD, objects, ab, cdef, the link and read.md: seven
		// entries, three of them files, and the link's own bytes uncounted.
		expect(said?.stayed).toEqual([
			{
				path: "snap/repo/",
				why: "a git checkout",
				needed: true,
				bytes: 726,
				entries: 7,
			},
		]);
		expect(said).toMatchObject({ stayedNeeded: 1, stayedNeededBytes: 726 });
	});

	// A folder with more entries than are left stays whole, as one
	// path: nothing of it went, so it is named ahead of all else.
	it("names first a top folder left whole for its count of entries, with its bytes and entries", async () => {
		const at = places();
		wrote(at.scratch, ".big-hidden", "h".repeat(4000));
		wrote(at.scratch, "a-few/one.txt", "one\n");
		for (const name of ["1", "2", "3", "4"]) {
			wrote(at.scratch, `many/${name}.txt`, "m".repeat(100));
		}

		const said = await packed(at, { ...BOUNDS, entries: 4 });

		expect(said?.stayed).toEqual([
			{
				path: "many/",
				why: "past 4 entries in all",
				needed: true,
				bytes: 400,
				entries: 4,
			},
			{ path: ".big-hidden", why: "a hidden name", needed: true, bytes: 4000 },
		]);
		expect(said).toMatchObject({ stayedNeeded: 2, stayedNeededBytes: 4400 });
		expect(said, "each was weighed").not.toHaveProperty(
			"stayedNeededUnweighed",
		);
	});

	it("says no total where nothing needed stays, or what stays holds nothing", async () => {
		const at = places();
		wrote(at.scratch, "labs/target/debug/big.o", "o".repeat(300));
		wrote(at.scratch, ".empty", "");

		const said = await packed(at);

		expect(said?.stayed).toEqual([
			{ path: ".empty", why: "a hidden name", needed: true, bytes: 0 },
			{ path: "labs/target/", why: "build output", needed: false, bytes: 300 },
		]);
		expect(said, "none above nothing").not.toHaveProperty("stayedNeededBytes");
	});
});

describe("weighing what stays", () => {
	it("weighs each folder on a count of its own, so one too large costs the next nothing", async () => {
		const at = places();
		for (const name of ["1", "2", "3", "4", "5"]) {
			wrote(at.scratch, `.vast/${name}`, "v".repeat(10));
		}
		wrote(at.scratch, ".small/one", "s".repeat(7));
		const stayed = [
			{ path: ".vast/", why: WHY.hidden },
			{ path: ".small/", why: WHY.hidden },
		];

		expect(await weighStayed(at, stayed, { most: 3 })).toEqual([
			{ path: ".vast/", why: "a hidden name" },
			{ path: ".small/", why: "a hidden name", bytes: 7, entries: 1 },
		]);
	});

	it("weighs no folder once its time is past, and still reads a file's length", async () => {
		const at = places();
		wrote(at.scratch, ".kept/one", "k".repeat(9));
		wrote(at.scratch, ".env", "e".repeat(3));
		const stayed = [
			{ path: ".kept/", why: WHY.hidden },
			{ path: ".env", why: WHY.hidden },
		];
		const past = { until: 10, now: () => 11 };

		expect(await weighStayed(at, stayed, past)).toEqual([
			{ path: ".kept/", why: "a hidden name" },
			{ path: ".env", why: "a hidden name", bytes: 3 },
		]);
	});

	it("leaves as it was what is made again, what says its bytes, a link, the scratch itself and a path that is gone", async () => {
		const at = places();
		wrote(at.scratch, "labs/target/x.o", "o".repeat(50));
		wrote(at.scratch, "there.txt", "t");
		symlinkSync(join(at.scratch, "there.txt"), join(at.scratch, "to-it"));
		const stayed = [
			{ path: "labs/target/", why: WHY.built, needed: false },
			{ path: "there.txt", why: WHY.moved, bytes: 99 },
			{ path: "to-it", why: WHY.link },
			{ path: "./", why: WHY.noFolder },
			{ path: "gone.txt", why: WHY.moved },
		];

		expect(await weighStayed(at, stayed)).toEqual(stayed);
	});

	// A session's list may hold a line that is no path, which stays
	// as it was written: it names nothing in the scratch to weigh.
	it("weighs nothing outside the scratch, by a path that climbs or starts at the root", async () => {
		const at = places();
		wrote(at.into, "outside.txt", "out of it\n");
		wrote(at.scratch, "in/side.txt", "in\n");
		const stayed = [
			{ path: "../staging/outside.txt", why: "no path" },
			{ path: "in/../../staging/", why: "no path" },
			{ path: join(at.into, "outside.txt"), why: "no path" },
			{ path: "in//side.txt", why: "no path" },
		];

		expect(await weighStayed(at, stayed)).toEqual(stayed);
	});

	it("weighs what stays of the hypha's folder apart, named from the root, and nothing beside it", async () => {
		const at = places();
		const apart = join(at.into, "apart");
		wrote(apart, ".kept/one", "k".repeat(6));
		wrote(at.into, "apart-not/.kept", "n".repeat(4));
		const stayed = [
			{ path: `${apart}/.kept/`, why: WHY.hidden },
			{ path: `${apart}-not/.kept`, why: WHY.hidden },
			{ path: `${apart}/../apart-not/.kept`, why: WHY.hidden },
		];

		expect(await weighStayed({ ...at, apart }, stayed)).toEqual([
			{ path: `${apart}/.kept/`, why: "a hidden name", bytes: 6, entries: 1 },
			{ path: `${apart}-not/.kept`, why: "a hidden name" },
			{ path: `${apart}/../apart-not/.kept`, why: "a hidden name" },
		]);
	});
});

describe("the order a record names what stayed in", () => {
	const hidden = (path: string, bytes?: number) => ({
		path,
		why: WHY.hidden,
		...(bytes === undefined ? {} : { bytes }),
	});

	it("names the needed heaviest first, those not weighed ahead of them, and a folder left whole for its entries ahead of all", () => {
		const said = saidOf([
			hidden("a/.keep", 0),
			hidden("b/.git/", 734_000_000),
			{ path: "tmp/", why: WHY.tmp, needed: false, bytes: 9_000_000_000 },
			hidden("c/.unread/"),
			{ path: "handover-in/", why: "past 500000 entries in all" },
			hidden("d/.env", 12),
			{ path: "one.bin", why: "past 500000 entries in all", bytes: 5 },
		]);

		expect(said.stayed.map((one) => one.path)).toEqual([
			"handover-in/",
			"c/.unread/",
			"b/.git/",
			"d/.env",
			"one.bin",
			"a/.keep",
			"tmp/",
		]);
	});

	it("names by path those of one weight, and those not needed", () => {
		const said = saidOf([
			hidden("b", 4),
			hidden("a", 4),
			{ path: "z/target/", why: WHY.built, needed: false, bytes: 1 },
			{ path: "y/target/", why: WHY.built, needed: false, bytes: 900 },
		]);

		expect(said.stayed.map((one) => one.path)).toEqual([
			"a",
			"b",
			"y/target/",
			"z/target/",
		]);
	});

	it("keeps the heaviest among the sixty-four it names, whatever their names", () => {
		const dots = Array.from({ length: 70 }, (_, at) =>
			hidden(`grp/.dot-${String(at).padStart(2, "0")}`, 1),
		);

		const said = packedSaid([...dots, hidden("s59/snap/repo/.git/", 734)]);

		expect(said.stayed[0]).toMatchObject({ path: "s59/snap/repo/.git/" });
		expect(said).toMatchObject({
			more: 7,
			stayedNeeded: 71,
			stayedNeededBytes: 804,
		});
	});
});

describe("the totals a packing says of what it left", () => {
	it("counts the needed folders it didn't weigh, and sums only the needed it did", () => {
		const said = packedSaid([
			{ path: "a/", why: "past 4 entries in all" },
			{ path: ".env", why: WHY.hidden, bytes: 30 },
			{ path: "to-it", why: WHY.link },
			{ path: "tmp/", why: WHY.tmp, needed: false, bytes: 5000 },
			{ path: "cache/", why: WHY.cache, needed: false },
		]);

		expect(said).toMatchObject({
			stayedNeeded: 3,
			stayedNeededBytes: 30,
			stayedNeededUnweighed: 1,
		});
	});

	it("says neither where nothing needed stayed", () => {
		expect(packedSaid([])).toEqual({ stayed: [], stayedNeeded: 0 });
	});

	// A done file lies where a fenced command can write one.
	it("is passed on by an arrival as far as each is a count, with a path's entries", () => {
		const scratch = {
			stayed: [
				{ path: "a/", why: "w", needed: true, bytes: 7, entries: 3 },
				{ path: "b", why: "w", needed: true, bytes: -1, entries: "many" },
			],
			stayedNeeded: 2,
			stayedNeededBytes: 7,
			stayedNeededUnweighed: 1,
		};

		expect(packedSaidIn(scratch)).toEqual({
			stayed: [
				{ path: "a/", why: "w", needed: true, bytes: 7, entries: 3 },
				{ path: "b", why: "w", needed: true },
			],
			stayedNeeded: 2,
			stayedNeededBytes: 7,
			stayedNeededUnweighed: 1,
		});
		expect(
			packedSaidIn({
				...scratch,
				stayedNeededBytes: "lots",
				stayedNeededUnweighed: 1.5,
			}),
		).toEqual({
			stayed: [
				{ path: "a/", why: "w", needed: true, bytes: 7, entries: 3 },
				{ path: "b", why: "w", needed: true },
			],
			stayedNeeded: 2,
		});
	});
});
