/**
 * Letting go of a scratch that left in parts, on the machine its
 * session left: it stood there twice, the files and the parts packed
 * from them under `bulk/<that machine>/`, and nothing took either.
 * The files go on the landing's word that it took every part, held
 * against this machine's own parts, each summed here; the parts stay.
 */

import { createHash } from "node:crypto";
import * as disk from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	type LeftAsked,
	type LeftLine,
	shedLeft,
} from "../../../../lib/internal/carry/settle-scratch.ts";
import { standsAsRead } from "../../../../lib/internal/carry/settle-scratch-parts.ts";
import {
	A,
	doneAnew,
	IN_PARTS,
	landedInParts,
	leftInParts,
	type Machine,
	machine as machineIn,
	partIn,
	partOf,
} from "./support/left-scratch.ts";
import { folder, removeAll } from "./support/machines.ts";
import { SESSION } from "./support/settling.ts";

const made: string[] = [];
afterEach(() => removeAll(made));
const machine = () => machineIn(made);

const FIRST =
	"No settle on this machine had named an entry of a scratch that would go, so this one names it and takes none. The same asking made again takes it.";

/** An asking of the carry in `from`, and what it said. */
async function asked(at: Machine, from: string, over: Partial<LeftAsked> = {}) {
	const lines: LeftLine[] = [];
	const ran = await shedLeft({
		from,
		here: "kestrel",
		session: SESSION,
		handed: over.handed ?? landedInParts(from),
		apart: false,
		seated: () => undefined,
		away: () => true,
		shared: () => [],
		holderOf: async () => undefined,
		openIn: async () => undefined,
		state: at.state,
		say: (line) => lines.push(line),
		...over,
	});
	return { ran, lines };
}

/** A machine one of whose askings has named an entry that would go. */
async function machineThatListed() {
	const at = machine();
	await asked(at, (await leftInParts(at, "QEST-20261116-FIRST")).from);
	return at;
}

/** What the machine's record holds of the hypha {@link A}, each line without its time. */
function recorded(at: Machine) {
	return disk
		.readFileSync(join(at.state, "shed.jsonl"), "utf8")
		.trim()
		.split("\n")
		.map((line) => JSON.parse(line))
		.filter((line) => line.hypha === A)
		.map(({ at: _at, hypha: _hypha, session: _session, ...line }) => line);
}

/** The names that stand right in `scratch`. */
const standing = (scratch: string) => disk.readdirSync(scratch).sort();

/** Each part in `into`, by its name, with the sum of its bytes. */
const partsIn = (into: string) =>
	Object.fromEntries(
		disk
			.readdirSync(into)
			.sort()
			.map((name) => [
				name,
				createHash("sha256")
					.update(disk.readFileSync(join(into, name)))
					.digest("hex"),
			]),
	);

/** The one line an asking said, of the whole scratch staying, and why. */
function staysWhole(lines: readonly LeftLine[], scratch: string) {
	expect(lines).toHaveLength(1);
	expect(lines[0]).toMatchObject({ path: scratch, did: "stays" });
	return lines[0]?.why ?? "";
}

describe("a scratch that left in parts, on the machine its session left", () => {
	it("has each entry named at the machine's first asking, and nothing taken", async () => {
		const at = machine();
		const { scratch, from } = await leftInParts(at);

		const { ran, lines } = await asked(at, from);

		const line = { kind: "scratch", did: "listed", why: FIRST };
		expect(ran, "a carry lay there").toBe(true);
		expect(lines).toEqual([
			{ ...line, path: join(scratch, "node_modules"), bytes: 1 },
			{ ...line, path: join(scratch, "notes.md"), bytes: 5 },
			{ ...line, path: join(scratch, "runs"), bytes: 4 },
		]);
		expect(standing(scratch)).toEqual([
			"bulk",
			"handover",
			"node_modules",
			"notes.md",
			"runs",
			"tmp",
		]);
	});

	it("lets its files go at the next asking, each written down first with the landing's word, and keeps its parts as they were", async () => {
		const at = await machineThatListed();
		const { scratch, from, into, parts } = await leftInParts(at);
		const before = partsIn(into);
		const { on, arrival } = landedInParts(from);

		const { lines } = await asked(at, from);

		const went = (name: string, bytes: number) => ({
			kind: "scratch",
			path: join(scratch, name),
			did: "let go",
			bytes,
		});
		expect(lines).toEqual([
			went("node_modules", 1),
			went("notes.md", 5),
			went("runs", 4),
		]);
		expect(standing(scratch), "the files are gone").toEqual([
			"bulk",
			"handover",
			"tmp",
		]);
		expect(partsIn(into), "its own parts, byte for byte").toEqual(before);
		expect(Object.entries(before)).toEqual(
			parts.map((part) => [part.file, part.sha256]),
		);
		const rests = { on, partsTaken: arrival.scratchPartsTaken };
		expect(
			recorded(at).filter((line) => line.did === "going"),
			"each going, before it went",
		).toEqual([
			{ path: join(scratch, "node_modules"), did: "going", bytes: 1, rests },
			{ path: join(scratch, "notes.md"), did: "going", bytes: 5, rests },
			{ path: join(scratch, "runs"), did: "going", bytes: 4, rests },
		]);
	});

	it("keeps an entry a file of which was written since it was packed, or made since, and lets the rest go", async () => {
		const at = await machineThatListed();
		const { scratch, from } = await leftInParts(at);
		disk.writeFileSync(join(scratch, "notes.md"), "kept, and more\n");
		disk.writeFileSync(join(scratch, "runs", "one", "new.txt"), "since\n");

		const { lines } = await asked(at, from);

		expect(lines).toEqual([
			{
				kind: "scratch",
				path: join(scratch, "node_modules"),
				did: "let go",
				bytes: 1,
			},
			{
				kind: "scratch",
				path: join(scratch, "notes.md"),
				did: "stays",
				why: '"notes.md" was written here after it was packed, so this machine holds the newer one.',
			},
			{
				kind: "scratch",
				path: join(scratch, "runs"),
				did: "stays",
				why: '"runs/one/new.txt" is neither in the parts that went nor made again by this machine\'s rules, so this machine holds the only copy of it.',
			},
		]);
		expect(standing(scratch)).toEqual([
			"bulk",
			"handover",
			"notes.md",
			"runs",
			"tmp",
		]);
	});

	it.each([
		[
			"says nothing of parts taken, as a harness from before this doesn't",
			{ scratchPartsTaken: undefined },
			/^osprey doesn't say that one laying there counted every part of the scratch against its done file, laid each and took it away/,
		],
		[
			"names an archive taken and no parts",
			{
				scratchPartsTaken: undefined,
				scratchTaken: {
					file: `${SESSION}.scratch.tar`,
					bytes: 2048,
					sha256: "ab".repeat(32),
					at: "2026-12-18T19:00:00.000Z",
				},
			},
			/^osprey doesn't say that one laying there counted every part/,
		],
		[
			"doesn't say the scratch was laid whole",
			{ scratch: { laid: false, files: 0, stayed: [] } },
			/^osprey doesn't say the scratch was laid whole there\.$/,
		],
	])("stays whole where the landing's word %s", async (_what, over, why) => {
		const at = await machineThatListed();
		const { scratch, from } = await leftInParts(at);

		const { lines } = await asked(at, from, {
			handed: landedInParts(from, over),
		});

		expect(staysWhole(lines, scratch)).toMatch(why);
		expect(standing(scratch)).toContain("notes.md");
	});

	it.each([
		["one part fewer", (taken: Taken) => ({ ...taken, parts: 1 })],
		["other bytes", (taken: Taken) => ({ ...taken, bytes: taken.bytes + 1 })],
		["another sum", (taken: Taken) => ({ ...taken, sha256: "ab".repeat(32) })],
	])(
		"stays whole where the landing's word names %s than its done file's parts come to",
		async (_what, change) => {
			const at = await machineThatListed();
			const { scratch, from } = await leftInParts(at);
			const handed = landedInParts(from);
			const scratchPartsTaken = change(handed.arrival.scratchPartsTaken);

			const { lines } = await asked(at, from, {
				handed: landedInParts(from, { scratchPartsTaken }),
			});

			expect(staysWhole(lines, scratch)).toBe(
				"osprey took other parts, by their count, their bytes or the sum of their sums, than this carry's done file names.",
			);
		},
	);

	it("stays whole where one of this machine's own parts is gone", async () => {
		const at = await machineThatListed();
		const { scratch, from, into } = await leftInParts(at);
		disk.rmSync(join(into, partOf(2)));

		const { lines } = await asked(at, from);

		expect(staysWhole(lines, scratch)).toBe(
			`Part 2 of 2 parts, "bulk/kestrel/${partOf(2)}", is gone from this machine, so nothing here says which carry osprey laid.`,
		);
		expect(standing(scratch)).toContain("notes.md");
	});

	it("stays whole where one of this machine's own parts is another, by its sum, than its done file names", async () => {
		const at = await machineThatListed();
		const { scratch, from, into } = await leftInParts(at);
		// The same file under the same name at another time: as many
		// bytes, another sum, and it holds against the scratch.
		const [second] = IN_PARTS[1] ?? [];
		if (second === undefined) throw new Error("no second part");
		partIn(into, 2, [{ ...second, modified: 1_797_000_001 }]);

		const { lines } = await asked(at, from);

		expect(staysWhole(lines, scratch)).toBe(
			`Part 2 of 2 parts, "bulk/kestrel/${partOf(2)}", isn't the part this carry's done file names, by its SHA-256, so the scratch stays whole here.`,
		);
		expect(standing(scratch)).toContain("runs");
	});

	it("reads no part where no entry of the scratch is left to judge", async () => {
		const at = await machineThatListed();
		const { scratch, from, into } = await leftInParts(at);
		for (const name of standing(scratch)) {
			if (!["bulk", "handover", "tmp"].includes(name)) {
				disk.rmSync(join(scratch, name), { recursive: true });
			}
		}
		// A part that would keep the scratch whole, were it read.
		disk.appendFileSync(join(into, partOf(1)), Buffer.alloc(512));

		const { ran, lines } = await asked(at, from);

		expect(ran, "a carry lay there").toBe(true);
		expect(lines, "no line: nothing is left to say of").toEqual([]);
	});

	it("takes a part for the one it read only where nothing of it changed since, the time it was last changed too", () => {
		const stood = disk.statSync(import.meta.filename);
		const since = Object.assign(Object.create(stood), {
			ctimeMs: stood.ctimeMs + 1,
		});

		expect(standsAsRead(stood, stood), "as it was read").toBe(true);
		expect(
			standsAsRead(stood, since),
			"written in place, its time set back",
		).toBe(false);
	});

	it("stays whole where one of this machine's own parts holds other bytes than its done file says", async () => {
		const at = await machineThatListed();
		const { scratch, from, into } = await leftInParts(at);
		disk.appendFileSync(join(into, partOf(1)), Buffer.alloc(512));

		const { lines } = await asked(at, from);

		expect(staysWhole(lines, scratch)).toMatch(
			/^Part 1 of 2 parts, "bulk\/kestrel\/s-1\.scratch\.1\.tar", doesn't hold against the scratch: it holds 2,?560 bytes where its done file says 2048\.$/,
		);
	});

	it("stays whole where a part holds a file that stands here changed and no newer", async () => {
		const at = await machineThatListed();
		const { scratch, from } = await leftInParts(at);
		disk.writeFileSync(join(scratch, "notes.md"), "other\n");
		disk.utimesSync(join(scratch, "notes.md"), 1, 1);

		const { lines } = await asked(at, from);

		expect(staysWhole(lines, scratch)).toMatch(
			/^Part 1 of 2 parts, .* doesn't hold against the scratch: 1 file it holds stands there changed and no newer than it came, "notes\.md" the first\.$/,
		);
	});

	it("reads no part through a link: not the part, nor the folder the parts lie in", async () => {
		const at = await machineThatListed();
		const one = await leftInParts(at);
		const elsewhere = folder(made, "elsewhere");
		disk.renameSync(join(one.into, partOf(1)), join(elsewhere, partOf(1)));
		disk.symlinkSync(join(elsewhere, partOf(1)), join(one.into, partOf(1)));
		const linked = await asked(at, one.from);

		const two = await leftInParts(at, "QEST-20261116-LINKED");
		disk.renameSync(two.into, join(elsewhere, "kestrel"));
		disk.symlinkSync(join(elsewhere, "kestrel"), two.into);
		const folded = await asked(at, two.from);

		expect(staysWhole(linked.lines, one.scratch)).toMatch(
			/^Part 1 of 2 parts, .* doesn't hold against the scratch: it couldn't be opened \(ELOOP\)\.$/,
		);
		expect(staysWhole(folded.lines, two.scratch)).toBe(
			"This machine's own parts of the scratch are gone, or the folder they lie in, \"bulk/kestrel/\", is no folder of the scratch's own, so nothing here says which carry osprey laid.",
		);
		expect(standing(two.scratch)).toContain("notes.md");
	});

	it("stays whole where its done file says part of it crossed ahead of the carry", async () => {
		const at = await machineThatListed();
		const { scratch, from } = await leftInParts(at);
		const handed = landedInParts(from);
		doneAnew(from, (done) => ({
			...done,
			scratch: { ...(done.scratch as object), ahead: { files: 1 } },
		}));

		const { lines } = await asked(at, from, { handed });

		expect(staysWhole(lines, scratch)).toMatch(/crossed ahead of the carry/);
	});
});

/** A landing's word of the parts it took. */
type Taken = ReturnType<typeof landedInParts>["arrival"]["scratchPartsTaken"];
