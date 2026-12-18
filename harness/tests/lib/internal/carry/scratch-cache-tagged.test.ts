/**
 * A folder a cache's tag marks, in a scratch a carry packs
 * (lib/internal/carry/scratch-tagged.ts): it stays whole as made
 * again whatever it is named, with its bytes said, and an archive
 * that brings such a tag is laid but for that folder from its tag
 * on.
 */

import { existsSync, readdirSync, rmSync, symlinkSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { packedSaidIn } from "../../../../lib/internal/carry/scratch-goes.ts";
import { layScratch } from "../../../../lib/internal/carry/scratch-laid.ts";
import { packScratch } from "../../../../lib/internal/carry/scratch-packed.ts";
import { bytesUnder } from "../../../../lib/internal/carry/scratch-tagged.ts";
import { folder, removeAll } from "./support/machines.ts";
import {
	archiveOf,
	heldIn,
	type Places,
	placesIn,
	wrote,
} from "./support/scratch-archive.ts";

const SESSION = "0199aaaa-0000-7000-8000-00000000000c";
const NAME = `${SESSION}.scratch.tar`;

/** What cargo writes in each folder it builds into, whatever its name. */
const TAG =
	"Signature: 8a477f597d28d172789f06886806bc55\n# This file is a cache directory tag created by cargo.\n";

const CACHE = "a cache its tag marks";

const made: string[] = [];
afterEach(() => removeAll(made));

const places = (): Places =>
	placesIn(folder(made, "tagged"), "QEST-20261216-TAGGED");

const packed = (at: Places) => packScratch({ ...at, name: NAME, taken: [] });

describe("a folder a cache's tag marks, in a scratch a carry packs", () => {
	it("stays whole as made again whatever it is named, with its bytes said", async () => {
		const at = places();
		wrote(at.scratch, "wt-target/CACHEDIR.TAG", TAG);
		wrote(at.scratch, "wt-target/debug/deps/app", "b".repeat(4096));
		wrote(at.scratch, "labs/target-mycelium/CACHEDIR.TAG", TAG);
		wrote(at.scratch, "labs/target-mycelium/debug/a.o", "o".repeat(100));
		wrote(at.scratch, "labs/notes.md", "read\n");

		expect(await packed(at)).toEqual({
			file: NAME,
			files: 1,
			bytes: 5,
			stamp: expect.any(String),
			stayed: [
				{
					path: "labs/target-mycelium/",
					why: CACHE,
					needed: false,
					bytes: TAG.length + 100,
				},
				{
					path: "wt-target/",
					why: CACHE,
					needed: false,
					bytes: TAG.length + 4096,
				},
			],
			stayedNeeded: 0,
		});
		expect(heldIn(join(at.into, NAME))).toEqual({
			labs: "/",
			"labs/notes.md": "read\n",
		});
	});

	it("says the bytes of a folder left as build output too, and none of the temporary folder's", async () => {
		const at = places();
		wrote(at.scratch, "target/debug/app", "b".repeat(300));
		wrote(at.scratch, "tmp/run/out.log", "l".repeat(70));
		wrote(at.scratch, "notes.md");

		expect((await packed(at))?.stayed).toEqual([
			{ path: "target/", why: "build output", needed: false, bytes: 300 },
			{ path: "tmp/", why: "the hypha's temporary folder", needed: false },
		]);
	});

	it("says no bytes of a folder once its time to weigh is past", async () => {
		const at = places();
		wrote(at.scratch, "small/a", "ab");
		const now = () => 2001;

		expect(
			await bytesUnder(join(at.scratch, "small"), {
				left: 10,
				until: 2000,
				now,
			}),
		).toBeUndefined();
		expect(
			await bytesUnder(join(at.scratch, "small"), {
				left: 10,
				until: 2002,
				now,
			}),
		).toBe(2);
	});

	it("counts for nothing a file gone since its folder was listed", async () => {
		const at = places();
		const gone = wrote(at.scratch, "built/a.o", "gone by then");
		wrote(at.scratch, "built/b.o", "bb");
		let asked = 0;
		// The clock is asked once before a folder is listed, then before
		// its files are looked at: a build still running removes one there.
		const now = () => {
			asked += 1;
			if (asked === 2) rmSync(gone);
			return 1;
		};

		expect(
			await bytesUnder(join(at.scratch, "built"), { left: 10, until: 2, now }),
		).toBe(2);
	});

	it("says no bytes of a folder it has no entries left to weigh", async () => {
		const weighing = { left: 2 };
		const at = places();
		wrote(at.scratch, "small/a", "aa");
		wrote(at.scratch, "wide/a", "a");
		wrote(at.scratch, "wide/b", "b");

		expect(await bytesUnder(join(at.scratch, "small"), weighing)).toBe(2);
		expect(
			await bytesUnder(join(at.scratch, "wide"), weighing),
		).toBeUndefined();
	});

	it("says what a done file says a folder left held, where that is a count", () => {
		const said = packedSaidIn({
			stayed: [
				{ path: "wt-target/", why: CACHE, needed: false, bytes: 4096 },
				{ path: "target/", why: "build output", needed: false, bytes: -1 },
			],
		});

		expect(said?.stayed).toEqual([
			{ path: "wt-target/", why: CACHE, needed: false, bytes: 4096 },
			{ path: "target/", why: "build output", needed: false },
		]);
	});

	it("takes for a tag only a plain file that opens with the signature", async () => {
		const at = places();
		wrote(at.scratch, "unsigned/CACHEDIR.TAG", "Signature: none\n");
		wrote(at.scratch, "unsigned/kept.txt", "kept\n");
		const elsewhere = wrote(folder(made, "elsewhere"), "tag", TAG);
		wrote(at.scratch, "linked/kept.txt", "kept\n");
		symlinkSync(elsewhere, join(at.scratch, "linked", "CACHEDIR.TAG"));
		wrote(at.scratch, "foldered/CACHEDIR.TAG/inside.txt", TAG);

		expect(await packed(at)).toMatchObject({
			files: 4,
			stayed: [{ path: "linked/CACHEDIR.TAG", why: "a link" }],
			stayedNeeded: 1,
		});
		expect(Object.keys(heldIn(join(at.into, NAME)))).toEqual([
			"foldered",
			"foldered/CACHEDIR.TAG",
			"foldered/CACHEDIR.TAG/inside.txt",
			"linked",
			"linked/kept.txt",
			"unsigned",
			"unsigned/CACHEDIR.TAG",
			"unsigned/kept.txt",
		]);
	});

	it("keeps a git checkout that holds a tag as a checkout, and needed", async () => {
		const at = places();
		wrote(at.scratch, "clone/.git/HEAD", "ref: refs/heads/main\n");
		wrote(at.scratch, "clone/CACHEDIR.TAG", TAG);

		expect(await packed(at)).toMatchObject({
			stayed: [{ path: "clone/", why: "a git checkout", needed: true }],
			stayedNeeded: 1,
		});
	});

	// A harness from before the tag was known packs such a folder under
	// a name no rule knew, and machines hold different harnesses for
	// days: its session must not lose the rest of its scratch to a cache.
	it("is laid but for that folder from its tag on, where an archive brings such a tag", () => {
		const at = places();
		const archive = archiveOf(join(at.into, NAME), [
			{ path: "a.md", holds: "first\n" },
			{ path: "wt-target/", type: "5" },
			{ path: "wt-target/A.txt", holds: "before the tag\n" },
			{ path: "wt-target/CACHEDIR.TAG", holds: TAG },
			{ path: "wt-target/debug/", type: "5" },
			{ path: "wt-target/debug/y", holds: "built\n" },
			{ path: "wt-target/x", holds: "built\n" },
			{ path: "wt-target-2/", type: "5" },
			{ path: "wt-target-2/kept.txt", holds: "kept\n" },
			{ path: "z.md", holds: "last\n" },
		]);

		const laid = layScratch({ archive, scratch: at.scratch, now: Date.now() });

		expect(laid).toEqual({
			laid: true,
			files: 4,
			bytes: 6 + 15 + 5 + 5,
			// The tag and the two files after it: what came and was not laid.
			stayed: [
				{
					path: "wt-target/",
					why: CACHE,
					needed: false,
					bytes: TAG.length + 6 + 6,
				},
			],
			stayedNeeded: 0,
		});
		// What sorted before the tag in its folder was laid already.
		expect(readdirSync(join(at.scratch, "wt-target"))).toEqual(["A.txt"]);
		expect(readdirSync(at.scratch).sort()).toEqual([
			"a.md",
			"wt-target",
			"wt-target-2",
			"z.md",
		]);
		expect(
			existsSync(join(at.scratch, "wt-target-2", "kept.txt")),
			"a folder whose name only opens as the cache's is laid",
		).toBe(true);
	});

	it("still holds an entry of that folder to the archive's bounds", () => {
		const at = places();
		const archive = archiveOf(join(at.into, NAME), [
			{ path: "wt-target/", type: "5" },
			{ path: "wt-target/CACHEDIR.TAG", holds: TAG },
			{ path: "wt-target/x", holds: "built\n" },
			{ path: "z.md", holds: "last\n" },
		]);
		const bounds = { archiveBytes: 1 << 20, fileBytes: 1 << 20, entries: 2 };

		const laid = layScratch({
			archive,
			scratch: at.scratch,
			now: Date.now(),
			bounds,
		});

		expect(laid).toMatchObject({ laid: false, files: 0 });
		expect(laid.stayed.map((one) => one.why)).toEqual([
			`entry 3 of the archive can't be laid (past 2 entries in all), so nothing after it was read`,
			CACHE,
		]);
	});

	// The bytes said of such a folder are counted from headers, so one
	// that says more than the archive holds ends the laying, as it
	// does for a file that is laid.
	it("ends at an entry of that folder whose header says more than the archive holds", () => {
		const at = places();
		const archive = archiveOf(join(at.into, NAME), [
			{ path: "wt-target/", type: "5" },
			{ path: "wt-target/CACHEDIR.TAG", holds: TAG },
			{ path: "wt-target/x", holds: "built\n", says: 1024 ** 2 },
		]);

		const laid = layScratch({ archive, scratch: at.scratch, now: Date.now() });

		expect(laid.laid, "the laying ended before the archive's end").toBe(false);
		expect(laid.stayed).toEqual([
			{
				path: NAME,
				why: "entry 3 of the archive can't be laid (it ends inside a file), so nothing after it was read",
				needed: true,
			},
			{ path: "wt-target/", why: CACHE, needed: false, bytes: TAG.length },
		]);
	});

	it("lays a tag right in the scratch as the plain file a carry packs it as", () => {
		const at = places();
		const archive = archiveOf(join(at.into, NAME), [
			{ path: "CACHEDIR.TAG", holds: TAG },
			{ path: "notes.md", holds: "read\n" },
		]);

		expect(
			layScratch({ archive, scratch: at.scratch, now: Date.now() }),
		).toMatchObject({ laid: true, files: 2, stayed: [] });
	});

	it("lays a file of the tag's name that holds no signature", () => {
		const at = places();
		const archive = archiveOf(join(at.into, NAME), [
			{ path: "work/", type: "5" },
			{ path: "work/CACHEDIR.TAG", holds: "Signature: none\n" },
		]);

		expect(
			layScratch({ archive, scratch: at.scratch, now: Date.now() }),
		).toMatchObject({ laid: true, files: 1, stayed: [] });
	});
});
