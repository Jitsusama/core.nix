/**
 * A done file that says its hypha's scratch went in parts, read by
 * an arrival: a scratch past one archive's bounds goes by a road of
 * the node's own, in parts the node brings under `bulk` in the
 * scratch before it asks any start, and the arrival lays them from
 * there or says the scratch didn't come, never nothing.
 */

import { createHash } from "node:crypto";
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { doneFileOf } from "../../../../lib/internal/carry/handover.ts";
import type { ScratchLaid } from "../../../../lib/internal/carry/scratch-laid.ts";
import { arrivals, QUEST, SESSION, scratchOf } from "./support/arriving.ts";
import { folder, removeAll } from "./support/machines.ts";
import { archiveOf, type RawEntry, wrote } from "./support/scratch-archive.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const { carried, arriveAt } = arrivals(made);

const SUM = "ab".repeat(32);

/** What a done file says of a scratch that went in two parts. */
const IN_PARTS = {
	files: 3,
	bytes: 6_000_000_000,
	parts: [
		{ file: `${SESSION}.scratch.1.tar`, bytes: 1_073_741_824, sha256: SUM },
		{ file: `${SESSION}.scratch.2.tar`, bytes: 4_926_258_176, sha256: SUM },
	],
	stayed: [],
	stayedNeeded: 0,
};

/**
 * Arrives by a done file saying `scratch`, over what the carry of
 * the scratch at `left` said where one is named, once `brought` has
 * put what the node brings under the scratch it lands in; what it
 * was told of it, that scratch, and the same arrival asked again.
 */
async function toldOf(
	scratch: (landing: string) => Record<string, unknown>,
	left?: string,
) {
	const { from } = await carried(undefined, { scratch: left });
	const landing = scratchOf(from);
	const file = doneFileOf(from, SESSION);
	const done = JSON.parse(readFileSync(file, "utf8"));
	const said = { ...done, scratch: { ...done.scratch, ...scratch(landing) } };
	writeFileSync(file, JSON.stringify(said));
	const home = folder(made, "arriving");
	/** Arrives, as asked the first time or again; what it was told. */
	const arrived = async () => {
		const told: ScratchLaid[] = [];
		const { whole } = await arriveAt(home, from, undefined, [], {
			scratchLaid: (laid) => told.push(laid),
		});
		return { whole, told };
	};
	return { ...(await arrived()), landing, again: arrived };
}

/**
 * Writes each of `parts` where the node brings them for a session
 * that left kestrel, under the scratch at `landing`; what a done
 * file says of them.
 */
function brought(landing: string, parts: readonly (readonly RawEntry[])[]) {
	const into = join(landing, "bulk", "kestrel");
	mkdirSync(into, { recursive: true });
	return parts.map((entries, at) => {
		const file = `${SESSION}.scratch.${at + 1}.tar`;
		const held = readFileSync(archiveOf(join(into, file), entries));
		const sha256 = createHash("sha256").update(held).digest("hex");
		return { file, bytes: held.length, sha256 };
	});
}

describe("a done file that says its scratch went in parts", () => {
	it("has them laid from where the node brought them, and taken away", async () => {
		const { whole, told, landing } = await toldOf((at) => ({
			files: 2,
			bytes: 13,
			parts: brought(at, [
				[{ path: "labs/out.txt", holds: "ran\n" }],
				[{ path: "notes.md", holds: "read it\n" }],
			]),
			stayed: [],
			stayedNeeded: 0,
		}));

		expect(whole, "the arrival ended whole").toBe(true);
		expect(told).toEqual([
			{
				laid: true,
				files: 2,
				bytes: 12,
				stayed: [],
				stayedNeeded: 0,
				packed: { stayed: [] },
			},
		]);
		expect(readFileSync(join(landing, "labs", "out.txt"), "utf8")).toBe(
			"ran\n",
		);
		expect(readdirSync(join(landing, "bulk", "kestrel")), "the parts").toEqual(
			[],
		);
	});

	it("is told again as laid where its arrival is asked again, the parts gone", async () => {
		const first = await toldOf((at) => ({
			files: 1,
			bytes: 4,
			parts: brought(at, [[{ path: "labs/out.txt", holds: "ran\n" }]]),
			stayed: [],
			stayedNeeded: 0,
		}));

		const again = await first.again();

		expect(first.told[0]).toMatchObject({ laid: true, files: 1 });
		expect(again.told).toEqual(first.told);
	});

	it("is told as a scratch whose parts follow where none was brought yet, and stops no arrival", async () => {
		const { whole, told } = await toldOf(() => IN_PARTS);

		expect(whole, "the arrival ended whole").toBe(true);
		expect(told).toEqual([
			{
				laid: false,
				files: 0,
				bytes: 0,
				stayed: [
					{
						path: "bulk/kestrel/",
						why: "its parts aren't all here yet, 2 of them and 5722.0 MiB by its done file: kestrel's node sends them once the session has started here, and `pi-carry lays` lays them once all have landed",
						needed: true,
					},
				],
				stayedNeeded: 1,
				packed: { stayed: [] },
			},
		]);
	});

	it("is told as not laid where its list is none a carry writes", async () => {
		const shapes = [
			{ ...IN_PARTS, parts: "two" },
			{ ...IN_PARTS, files: 0, parts: [{}] },
			{ parts: [IN_PARTS.parts[1]] },
		];
		const told: ScratchLaid[][] = [];
		for (const scratch of shapes) {
			told.push((await toldOf(() => scratch)).told);
		}

		expect(told.map((one) => [one[0]?.laid, one[0]?.stayed])).toEqual([
			[
				false,
				[
					{
						path: "./",
						why: "its done file names parts in no list",
						needed: true,
					},
				],
			],
			[
				false,
				[
					{
						path: "./",
						why: "its done file names part 1 as no carry writes one",
						needed: true,
					},
				],
			],
			[
				false,
				[
					{
						path: "./",
						why: "its done file names part 1 as no carry writes one",
						needed: true,
					},
				],
			],
		]);
	});

	// No carry writes both, and a done file is a fenced command's to
	// write too: the archive that came is laid, the parts said.
	it("has no part laid beside an archive its done file names too", async () => {
		const left = join(folder(made, "left"), QUEST);
		wrote(left, "labs/out.txt", "ran\n");

		const { told, landing } = await toldOf(
			(at) => ({
				parts: brought(at, [[{ path: "notes.md", holds: "read it\n" }]]),
			}),
			left,
		);

		expect(told).toEqual([
			{
				laid: false,
				files: 1,
				bytes: 4,
				stayed: [
					{
						path: "./",
						why: "its done file names an archive and 1 part, where a carry writes one or the other, so no part was laid",
						needed: true,
					},
				],
				stayedNeeded: 1,
				packed: { stayed: [] },
			},
		]);
		expect(readdirSync(landing), "the part's file").not.toContain("notes.md");
	});

	it("is told nothing of where it names no parts", async () => {
		const { parts: _, ...none } = IN_PARTS;

		expect((await toldOf(() => ({ ...none, parts: [] }))).told).toEqual([]);
		expect((await toldOf(() => none)).told).toEqual([]);
	});
});
