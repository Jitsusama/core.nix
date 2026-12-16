/**
 * The parts of a carried scratch laid where its session lands
 * (lib/internal/carry/scratch-parts-laid.ts), from parts the cases
 * write themselves: what a carry packs, and what it never would.
 */

import { createHash } from "node:crypto";
import {
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	renameSync,
	symlinkSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Part } from "../../../../lib/internal/carry/scratch-parts.ts";
import { layParts } from "../../../../lib/internal/carry/scratch-parts-laid.ts";
import { folder, removeAll } from "./support/machines.ts";
import { archiveOf, type RawEntry, wrote } from "./support/scratch-archive.ts";

const SESSION = "01a19111-parts";
const QUEST = "QEST-20261216-PARTS1";

/** The landing machine's clock, in milliseconds. */
const NOW = 1_797_350_000_000;

/** What a cache's tag opens with. */
const TAG = "Signature: 8a477f597d28d172789f06886806bc55\n";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A scratch and the folder its parts lie in. */
interface Landing {
	readonly scratch: string;
	readonly from: string;
}

/** A scratch where a session lands, and where its parts lie. */
function landing(): Landing {
	const scratch = join(folder(made, "landing"), QUEST);
	const from = join(scratch, "bulk", "skiff");
	mkdirSync(from, { recursive: true });
	return { scratch, from };
}

/** The name of part `n` of the session's scratch. */
const named = (n: number) => `${SESSION}.scratch.${n}.tar`;

/** Writes each of `parts` in `from`; what a done file says of them. */
function partsIn(from: string, parts: readonly (readonly RawEntry[])[]) {
	return parts.map((entries, at): Part => {
		const file = named(at + 1);
		const held = readFileSync(archiveOf(join(from, file), entries));
		const sha256 = createHash("sha256").update(held).digest("hex");
		return { file, bytes: held.length, sha256 };
	});
}

/** Lays `parts` from where `at` says they lie. */
const laid = (
	at: Landing,
	parts: readonly Part[],
	bounds?: { readonly entries: number },
) => layParts({ ...at, parts, now: NOW, ...(bounds && { bounds }) });

/** The first of what `said` says stayed, and whether anything was laid. */
const firstStayed = (said: ReturnType<typeof layParts>) => ({
	laid: said.laid,
	files: said.files,
	path: said.stayed[0]?.path,
	why: said.stayed[0]?.why,
});

describe("the parts of a carried scratch, laid where its session lands", () => {
	it("are laid as one scratch, and taken away once they are", () => {
		const at = landing();
		const parts = partsIn(at.from, [
			[
				{ path: "labs/", type: "5" },
				{ path: "labs/out.txt", holds: "ran\n" },
			],
			[
				{ path: "labs/more.txt", holds: "ran again\n" },
				{ path: "notes.md", holds: "read\n" },
			],
		]);

		expect(laid(at, parts)).toEqual({
			laid: true,
			files: 3,
			bytes: 4 + 10 + 5,
			stayed: [],
			stayedNeeded: 0,
		});
		expect(readFileSync(join(at.scratch, "labs", "more.txt"), "utf8")).toBe(
			"ran again\n",
		);
		expect(readdirSync(at.scratch).sort()).toEqual(["labs", "notes.md"]);
	});

	it("lay a file larger than is read at once, whole", () => {
		const at = landing();
		const large = "0123456789abcdef".repeat(170_000);
		const parts = partsIn(at.from, [[{ path: "run/large.bin", holds: large }]]);

		expect(laid(at, parts)).toMatchObject({
			laid: true,
			files: 1,
			bytes: large.length,
		});
		const came = readFileSync(join(at.scratch, "run", "large.bin"), "utf8");
		expect(came === large, "the file came as it was packed").toBe(true);
	});

	it("take the session's list from the first part for every part", () => {
		const at = landing();
		const parts = partsIn(at.from, [
			[{ path: "KEEP", holds: "target/release/app\n" }],
			[
				{ path: "target/release/app", holds: "built\n" },
				{ path: "notes.md", holds: "read\n" },
			],
		]);

		expect(laid(at, parts)).toMatchObject({ laid: true, files: 3 });
		expect(
			readFileSync(join(at.scratch, "target", "release", "app"), "utf8"),
		).toBe("built\n");
	});

	it("pass over a folder a tag marked in an earlier part", () => {
		const at = landing();
		const parts = partsIn(at.from, [
			[{ path: "out/CACHEDIR.TAG", holds: TAG }],
			[
				{ path: "out/built.o", holds: "made again\n" },
				{ path: "notes.md", holds: "read\n" },
			],
		]);

		const said = laid(at, parts);

		expect(said).toMatchObject({ laid: true, files: 1, stayedNeeded: 0 });
		expect(said.stayed, "with what every part brought of it").toEqual([
			{
				path: "out/",
				why: "a cache its tag marks",
				needed: false,
				bytes: TAG.length + 11,
			},
		]);
		expect(readdirSync(at.scratch)).toEqual(["notes.md"]);
	});

	it("lay nothing where one part's sum or bytes differ, and stay", () => {
		const at = landing();
		const [first, second] = partsIn(at.from, [
			[{ path: "a.md", holds: "first\n" }],
			[{ path: "b.md", holds: "second\n" }],
		]) as [Part, Part];
		const other = { ...second, sha256: "cd".repeat(32) };
		const longer = { ...second, bytes: 4096 };

		const said = [laid(at, [first, other]), laid(at, [first, longer])];

		expect(said.map(firstStayed)).toEqual([
			{
				laid: false,
				files: 0,
				path: named(2),
				why: "its sum isn't the one its done file says, so no part was laid",
			},
			{
				laid: false,
				files: 0,
				path: named(2),
				why: "it holds 2048 bytes where its done file says 4096, so no part was laid",
			},
		]);
		expect(readdirSync(at.scratch)).toEqual(["bulk"]);
		expect(readdirSync(at.from).sort()).toEqual([named(1), named(2)]);
	});

	it("lay nothing where a part isn't there, naming it", () => {
		const at = landing();
		const parts = partsIn(at.from, [
			[{ path: "a.md", holds: "first\n" }],
			[{ path: "b.md", holds: "second\n" }],
		]);
		renameSync(join(at.from, named(2)), join(at.from, `${named(2)}.partial`));

		const said = laid(at, parts);

		expect(firstStayed(said)).toEqual({
			laid: false,
			files: 0,
			path: named(2),
			why: "it isn't here, so no part was laid",
		});
		expect(said.stayedNeeded).toBe(1);
	});

	it("are read through no link: not a part, nor a folder on the way to one", () => {
		const elsewhere = folder(made, "elsewhere");
		const real = partsIn(elsewhere, [[{ path: "a.md", holds: "first\n" }]]);
		const linkedPart = landing();
		symlinkSync(join(elsewhere, named(1)), join(linkedPart.from, named(1)));
		const linkedFolder = join(folder(made, "landing"), QUEST);
		mkdirSync(join(linkedFolder, "bulk"), { recursive: true });
		symlinkSync(elsewhere, join(linkedFolder, "bulk", "skiff"));
		const linkedBulk = join(folder(made, "landing"), QUEST);
		mkdirSync(linkedBulk, { recursive: true });
		mkdirSync(join(elsewhere, "skiff"));
		renameSync(join(elsewhere, named(1)), join(elsewhere, "skiff", named(1)));
		symlinkSync(elsewhere, join(linkedBulk, "bulk"));
		const under = (scratch: string) => ({
			scratch,
			from: join(scratch, "bulk", "skiff"),
		});

		const said = [
			laid(linkedPart, real),
			laid(under(linkedFolder), real),
			laid(under(linkedBulk), real),
		];

		const no =
			"the folder its parts lie in here is no folder of the scratch's own";
		expect(said.map(firstStayed)).toEqual([
			{
				laid: false,
				files: 0,
				path: named(1),
				why: "it is a link, so no part was laid",
			},
			{ laid: false, files: 0, path: "bulk/skiff/", why: no },
			{ laid: false, files: 0, path: "bulk/skiff/", why: no },
		]);
	});

	it("judge every name again, ending at one no carry packs, and stay", () => {
		const at = landing();
		const parts = partsIn(at.from, [
			[{ path: "a.md", holds: "first\n" }],
			[
				{ path: ".env", holds: "NAME=1\n" },
				{ path: "z.md", holds: "last\n" },
			],
			[{ path: "c.md", holds: "third\n" }],
		]);

		const said = laid(at, parts);

		expect(said).toMatchObject({ laid: false, files: 1, stayedNeeded: 1 });
		expect(said.stayed[0]?.path).toBe(named(2));
		expect(said.stayed[0]?.why).toContain(
			`entry 1 of the archive ".env" can't be laid (`,
		);
		expect(said.stayed[0]?.why).toContain(
			"so nothing after it was read, and it stays here, as does each part after it",
		);
		expect(readdirSync(at.from).sort()).toEqual([named(2), named(3)]);
		expect(existsSync(join(at.scratch, "c.md")), "a later part's file").toBe(
			false,
		);
	});

	it("hold each part to a part's entries", () => {
		const at = landing();
		const parts = partsIn(at.from, [
			[
				{ path: "a.md", holds: "first\n" },
				{ path: "b.md", holds: "second\n" },
				{ path: "c.md", holds: "third\n" },
			],
		]);

		const said = laid(at, parts, { entries: 2 });

		expect(said).toMatchObject({ laid: false, files: 2 });
		expect(said.stayed[0]?.why).toBe(
			`entry 3 of the archive "c.md" can't be laid (past 2 entries in all), so nothing after it was read, and it stays here, as does each part after it`,
		);
	});

	it("leave what a session wrote beside them under the folder", () => {
		const at = landing();
		const parts = partsIn(at.from, [[{ path: "a.md", holds: "first\n" }]]);
		wrote(at.from, "mine.txt", "a session's own\n");
		wrote(at.from, `${named(2)}.partial`, "half");

		expect(laid(at, parts)).toMatchObject({ laid: true, files: 1 });
		expect(readdirSync(at.from).sort()).toEqual([
			`${named(2)}.partial`,
			"mine.txt",
		]);
	});
});
