/**
 * A scratch past one archive's bounds packed in parts
 * (lib/internal/carry/scratch-parts-packed.ts), on bounds a case can
 * fill with a few thousand bytes: what its done file says, what lies
 * under `bulk/`, and that the parts lay again as the scratch they
 * were packed from.
 */

import { createHash } from "node:crypto";
import {
	chmodSync,
	cpSync,
	existsSync,
	readdirSync,
	readFileSync,
	symlinkSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Part } from "../../../../lib/internal/carry/scratch-parts.ts";
import { layParts } from "../../../../lib/internal/carry/scratch-parts-laid.ts";
import {
	laysFor,
	packedWhole,
} from "../../../../lib/internal/carry/scratch-parts-packed.ts";
import { folder, removeAll } from "./support/machines.ts";
import { heldIn, placesIn, wrote } from "./support/scratch-archive.ts";

const SESSION = "01a19111-packed";
const QUEST = "QEST-20261216-PACKED";
const ARCHIVE = `${SESSION}.scratch.tar`;

/** The machine the session leaves, which its parts' folder is named for. */
const MACHINE = "skiff";

/** One archive's bounds, small enough for a case to pass. */
const ONE = { archiveBytes: 4096, fileBytes: 2048, entries: 64 };

/** What a part is closed at here. */
const PART = { bytes: 8192, entries: 16 };

/** A disk with room for any case's parts. */
const ROOMY = async () => ({ used: 1_000_000, free: 99_000_000 });

const made: string[] = [];
afterEach(() => removeAll(made));

const places = () => placesIn(folder(made, "packed"), QUEST);

/** The name of part `n` of the session's scratch. */
const named = (n: number) => `${SESSION}.scratch.${n}.tar`;

/** Packs the scratch at `at` for a carry that may pack parts, or not. */
const packed = (
	at: { readonly scratch: string; readonly into: string },
	limits: Parameters<typeof packedWhole>[3] = {},
	may = true,
) =>
	packedWhole(
		{
			scratch: at.scratch,
			session: { id: SESSION },
			...(may && { parts: MACHINE }),
		},
		at.into,
		[[], []],
		{ one: ONE, part: PART, disk: ROOMY, ...limits },
	);

/** The folder the parts of the scratch at `scratch` lie in. */
const partsIn = (scratch: string) => join(scratch, "bulk", MACHINE);

/** The parts `said` names, or none. */
function partsOf(said: object | undefined): readonly Part[] {
	return said !== undefined && "parts" in said ? (said.parts as Part[]) : [];
}

/** A part as a done file is to say it, from the file itself. */
function partAt(scratch: string, n: number): Part {
	const held = readFileSync(join(partsIn(scratch), named(n)));
	const sha256 = createHash("sha256").update(held).digest("hex");
	return { file: named(n), bytes: held.length, sha256 };
}

/** A scratch of two files past one archive's largest, and a note. */
function large() {
	const at = places();
	wrote(at.scratch, "labs/a.bin", "a".repeat(3000));
	wrote(at.scratch, "labs/b.bin", "b".repeat(3000));
	wrote(at.scratch, "notes.md", "read\n");
	return at;
}

describe("a scratch past one archive's bounds, on a carry that may pack parts", () => {
	it("goes whole in parts under the scratch, which its done file names with their sums", async () => {
		const at = large();

		const went = await packed(at);

		expect(went).toEqual({
			said: {
				files: 3,
				bytes: 6005,
				parts: [partAt(at.scratch, 1), partAt(at.scratch, 2)],
				stayed: [],
				stayedNeeded: 0,
			},
			placed: [],
		});
		expect(readdirSync(partsIn(at.scratch)).sort()).toEqual([
			named(1),
			named(2),
		]);
		expect(Object.keys(heldIn(join(partsIn(at.scratch), named(1))))).toEqual([
			"labs",
			"labs/a.bin",
		]);
		expect(existsSync(join(at.into, ARCHIVE)), "the one archive").toBe(false);
	});

	it("lays again, where it lands, as the scratch it was packed from", async () => {
		const at = large();
		const went = await packed(at);
		const landing = join(folder(made, "landing"), QUEST);
		const from = join(landing, "bulk", MACHINE);
		cpSync(partsIn(at.scratch), from, { recursive: true });

		const laid = layParts({
			scratch: landing,
			from,
			parts: partsOf(went?.said),
			now: Date.now(),
		});

		expect(laid).toMatchObject({ laid: true, files: 3, bytes: 6005 });
		expect(readFileSync(join(landing, "labs", "b.bin"), "utf8")).toBe(
			"b".repeat(3000),
		);
		expect(readdirSync(landing).sort()).toEqual(["bulk", "labs", "notes.md"]);
		expect(readdirSync(from), "the parts, laid and taken away").toEqual([]);
	});

	it("closes a part at its entries, and gives a file larger than a part one of its own", async () => {
		const at = places();
		for (const name of ["a", "b", "c"]) wrote(at.scratch, `${name}.md`);
		wrote(at.scratch, "huge.bin", "h".repeat(10_000));

		const went = await packed(at, { part: { bytes: 8192, entries: 2 } });

		const parts = partsOf(went?.said);
		expect(parts.map((one) => one.file)).toEqual([
			named(1),
			named(2),
			named(3),
		]);
		const held = parts.map((one) =>
			Object.keys(heldIn(join(partsIn(at.scratch), one.file))),
		);
		expect(held).toEqual([["a.md", "b.md"], ["c.md"], ["huge.bin"]]);
		// Its header, its bytes filled to a block, and the archive's end.
		expect(parts[2]?.bytes).toBe(512 + 10_240 + 1024);
	});

	it("takes its session's list first and what the list keeps last", async () => {
		const at = large();
		wrote(at.scratch, "KEEP", "target/app\n");
		wrote(at.scratch, "target/app", "built\n");
		wrote(at.scratch, "target/debug/x.o", "made again\n");

		const went = await packed(at);

		const parts = partsOf(went?.said);
		const all = parts.flatMap((one) =>
			Object.keys(heldIn(join(partsIn(at.scratch), one.file))),
		);
		expect(all[0]).toBe("KEEP");
		expect(all.at(-1)).toBe("target/app");
		expect(all).not.toContain("target/debug/x.o");
	});

	it("goes in the one archive where it fits it, and makes no folder for parts", async () => {
		const at = places();
		wrote(at.scratch, "notes.md", "read\n");

		const went = await packed(at);

		expect(went).toEqual({
			said: {
				file: ARCHIVE,
				files: 1,
				bytes: 5,
				stamp: expect.any(String),
				stayed: [],
				stayedNeeded: 0,
			},
			placed: [ARCHIVE],
		});
		expect(existsSync(join(at.scratch, "bulk")), "a folder for parts").toBe(
			false,
		);
	});

	it("goes in the one archive, what is past it staying, on a carry that may pack none", async () => {
		const at = large();

		const went = await packed(at, {}, false);

		expect(went?.said).toMatchObject({
			file: ARCHIVE,
			files: 1,
			stayedNeeded: 2,
		});
		expect(went?.placed).toEqual([ARCHIVE]);
		expect(existsSync(join(at.scratch, "bulk")), "a folder for parts").toBe(
			false,
		);
	});

	it("writes no part that would take the disk it leaves past seventy hundredths, and says so", async () => {
		const at = large();
		const disk = async () => ({ used: 69_000, free: 31_000 });

		const went = await packed(at, { disk });

		expect(went?.said).toMatchObject({
			file: ARCHIVE,
			files: 1,
			stayedNeeded: 2,
			partsNot:
				"its 2 parts, 10752 bytes in all, would take the disk it leaves past 70 hundredths",
		});
		expect(went?.placed).toEqual([ARCHIVE]);
		expect(existsSync(join(at.scratch, "bulk")), "a folder for parts").toBe(
			false,
		);
	});

	it("writes no more parts than a done file names, and says so", async () => {
		const at = large();

		const went = await packed(at, { most: 1 });

		expect(went?.said).toMatchObject({
			file: ARCHIVE,
			partsNot: "it would go in 2 parts, and a carry writes 1 at most",
		});
		expect(existsSync(join(at.scratch, "bulk")), "a folder for parts").toBe(
			false,
		);
	});

	it("takes out the parts an earlier carry of its session left, and no other's", async () => {
		const at = large();
		wrote(at.scratch, `bulk/${MACHINE}/${named(9)}`, "an earlier carry's\n");
		wrote(
			at.scratch,
			`bulk/${MACHINE}/01b2-other.scratch.1.tar`,
			"another's\n",
		);

		await packed(at);

		expect(readdirSync(partsIn(at.scratch)).sort()).toEqual([
			named(1),
			named(2),
			"01b2-other.scratch.1.tar",
		]);
	});

	it("names a file it can't read as staying, and packs the rest", async () => {
		const at = large();
		chmodSync(wrote(at.scratch, "labs/locked.bin", "x".repeat(3000)), 0o000);

		const went = await packed(at);

		expect(went?.said).toMatchObject({
			files: 3,
			stayed: [
				{
					path: "labs/locked.bin",
					why: "it couldn't be read (EACCES)",
					needed: true,
					bytes: 3000,
				},
			],
			stayedNeeded: 1,
			stayedNeededBytes: 3000,
		});
		const parts = partsOf(went?.said);
		expect(parts.map((one) => one.sha256)).toEqual(
			parts.map((_, at0) => partAt(at.scratch, at0 + 1).sha256),
		);
	});

	it("writes through no link where its parts' folder is to lie, and goes in the one archive", async () => {
		const at = large();
		const elsewhere = folder(made, "elsewhere");
		symlinkSync(elsewhere, join(at.scratch, "bulk"));

		const went = await packed(at);

		expect(went?.said).toMatchObject({
			file: ARCHIVE,
			partsNot: "the folder its parts go in, bulk, is a link or no folder",
		});
		expect(readdirSync(elsewhere)).toEqual([]);
	});
});

describe("whether a carry may pack its scratch in parts", () => {
	/** A landing that reads its parts only as its arrival comes on. */
	const atOnce =
		'{"takes":1,"roomTrees":false,"wants":true,"scratchParts":true}';
	/** One that starts its session ahead of them and lays them once landed. */
	const lays = `${atOnce.slice(0, -1)},"scratchPartsAwaited":true}`;

	it("is yes only where its node says its bulk road reaches and the landing says it lays parts that follow", () => {
		expect(laysFor({ to: "tern", bulk: true, takes: lays }, MACHINE)).toEqual({
			parts: MACHINE,
		});
	});

	it("is no toward a landing that reads its parts only as it arrives, which a node's parts come after", () => {
		const awaitedAlone = '{"takes":1,"scratchPartsAwaited":true}';
		const notTrue = `${atOnce.slice(0, -1)},"scratchPartsAwaited":"yes"}`;
		for (const takes of [atOnce, awaitedAlone, notTrue]) {
			expect(
				laysFor({ to: "tern", bulk: true, takes }, MACHINE),
				takes,
			).toEqual({});
		}
	});

	it("is no where either word is missing, or the landing's is none it reads", () => {
		const older = '{"takes":1,"roomTrees":false,"wants":true}';
		for (const going of [
			{ to: "tern", takes: lays },
			{ to: "tern", bulk: true as const },
			{ to: "tern", bulk: true as const, takes: older },
			{ to: "tern", bulk: true as const, takes: "unsaid" },
			{ to: "tern", bulk: true as const, takes: `${lays.slice(0, -1)}` },
		]) {
			expect(laysFor(going, MACHINE), JSON.stringify(going)).toEqual({});
		}
	});
});

describe("whether a carry may bring only what changed since a pass ahead", () => {
	/** A landing whose arrival places a scratch sent ahead. */
	const places = '{"takes":1,"scratchAhead":true}';

	it("is yes only where its node numbers the pass that stands and the landing says it places one", () => {
		expect(laysFor({ to: "tern", ahead: 2, takes: places }, MACHINE)).toEqual({
			ahead: { from: MACHINE, to: "tern", pass: 2 },
		});
	});

	it("is no where either word is missing, or the landing's is none it reads", () => {
		for (const going of [
			{ to: "tern", takes: places },
			{ to: "tern", ahead: 2 },
			{ to: "tern", ahead: 2, takes: '{"takes":1,"scratchParts":true}' },
			{ to: "tern", ahead: 2, takes: "unsaid" },
			{ to: "tern", bulk: true as const, takes: places },
		]) {
			expect(laysFor(going, MACHINE), JSON.stringify(going)).toEqual({});
		}
	});
});
