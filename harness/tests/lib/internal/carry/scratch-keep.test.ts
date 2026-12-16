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

describe("a session's list of what it keeps, right in its quest's scratch", () => {
	it("takes a path it names out of a folder left as made again, and opens the archive", async () => {
		const at = places();
		wrote(at.scratch, "KEEP", "target/release/app\ntmp/run/\nwt-target\n");
		wrote(at.scratch, "a-first.md", "first by name\n");
		wrote(at.scratch, "target/release/app", "the binary\n");
		wrote(at.scratch, "target/debug/app.o", "o".repeat(40));
		wrote(at.scratch, "tmp/run/out.log", "measured\n");
		wrote(at.scratch, "tmp/other.log", "passing\n");
		wrote(at.scratch, "wt-target/CACHEDIR.TAG", TAG);
		wrote(at.scratch, "wt-target/node_modules/kept.js", "kept\n");

		expect(await packed(at)).toMatchObject({
			files: 6,
			stayed: [
				{ path: "target/", ...BUILT, bytes: 51 },
				{ path: "tmp/", why: "the quest's temporary folder", needed: false },
			],
			stayedNeeded: 0,
		});
		expect(Object.keys(heldIn(join(at.into, NAME)))).toEqual([
			"KEEP",
			"a-first.md",
			"target/release/app",
			"tmp/run",
			"tmp/run/out.log",
			"wt-target",
			"wt-target/CACHEDIR.TAG",
			"wt-target/node_modules",
			"wt-target/node_modules/kept.js",
		]);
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
				"handover/optimus/a.done.json",
				".hidden",
			].join("\n"),
		);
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
				{ path: ".hidden", why: "a hidden name", needed: true },
				{ path: "target/.cargo/config", why: "a hidden name", needed: true },
				{ path: "target/clone/", why: "a git checkout", needed: true },
				{ path: "target/id_rsa", why: "named for a secret", needed: true },
				{ path: "target/linked", why: "a link", needed: true },
				{ path: "target/", ...BUILT },
			],
			stayedNeeded: 5,
		});
		expect(Object.keys(heldIn(join(at.into, NAME)))).toEqual(["KEEP"]);
	});

	it("is read as a stranger's: its lines held to paths under the scratch", () => {
		const keep = keepOf(
			Buffer.from(
				"/etc/passwd\n../up/target\nlabs/../../out\n\nlabs//x\r\n  target/release/ \nlabs/./y\n",
			),
		);

		expect(keep.under("")).toEqual(["target/release"]);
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
