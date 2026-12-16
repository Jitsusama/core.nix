/**
 * A folder a cache's tag marks, in a scratch a carry packs
 * (lib/internal/carry/scratch-tagged.ts): it stays whole as made
 * again whatever it is named, with its bytes said, and an archive
 * that brings such a tag is laid no further.
 */

import { symlinkSync } from "node:fs";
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
			{ path: "tmp/", why: "the quest's temporary folder", needed: false },
		]);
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

	it("is laid no further where an archive brings such a tag", () => {
		const at = places();
		const archive = archiveOf(join(at.into, NAME), [
			{ path: "notes.md", holds: "read\n" },
			{ path: "work/", type: "5" },
			{ path: "work/CACHEDIR.TAG", holds: TAG },
			{ path: "work/kept.txt", holds: "kept\n" },
		]);

		const laid = layScratch({ archive, scratch: at.scratch, now: Date.now() });

		expect(laid).toMatchObject({ laid: false, files: 1 });
		expect(laid.stayed).toEqual([
			{
				path: NAME,
				why: `entry 3 of the archive "work/CACHEDIR.TAG" can't be laid (${CACHE}), so nothing after it was read`,
				needed: true,
			},
		]);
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
