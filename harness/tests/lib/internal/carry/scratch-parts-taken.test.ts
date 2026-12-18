/**
 * What a landing says of the parts of a scratch it laid and took
 * away (lib/internal/carry/scratch-parts-taken.ts): one sum of them,
 * said only by the laying that itself counted, laid and took every
 * one, never from the record of an earlier laying, which a fenced
 * command of the hypha can write. The machine the session left lets
 * go of the files it packed on that word.
 */

import { createHash } from "node:crypto";
import { mkdirSync, readdirSync, readFileSync, symlinkSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Part } from "../../../../lib/internal/carry/scratch-parts.ts";
import { layParts } from "../../../../lib/internal/carry/scratch-parts-laid.ts";
import {
	partsSummed,
	partsTakenBy,
	partsTakenIn,
} from "../../../../lib/internal/carry/scratch-parts-taken.ts";
import { folder, removeAll } from "./support/machines.ts";
import { archiveOf, type RawEntry } from "./support/scratch-archive.ts";

const SESSION = "01a19111-taken";
const QUEST = "QEST-20261218-TAKEN1";
const NOW = 1_797_620_000_000;
const AT = "2026-12-18T19:30:00.000Z";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A scratch where a session lands, and where its parts lie. */
function landing() {
	const scratch = join(folder(made, "landing"), QUEST);
	const from = join(scratch, "bulk", "skiff");
	mkdirSync(from, { recursive: true });
	return { scratch, from };
}

/** Writes each of `parts` in `from`; what a done file says of them. */
function partsIn(from: string, parts: readonly (readonly RawEntry[])[]) {
	return parts.map((entries, at): Part => {
		const file = `${SESSION}.scratch.${at + 1}.tar`;
		const held = readFileSync(archiveOf(join(from, file), entries));
		const sha256 = createHash("sha256").update(held).digest("hex");
		return { file, bytes: held.length, sha256 };
	});
}

/**
 * One laying of `parts` on a disk that syncs, remembered in its
 * scratch as a carry's is: what it said, and each part it was told
 * it took itself.
 */
function laying(
	at: ReturnType<typeof landing>,
	parts: readonly Part[],
	bounds?: { readonly entries: number },
) {
	const took: Part[] = [];
	const laid = layParts({
		...at,
		parts,
		now: NOW,
		synced: () => true,
		record: {
			scratch: at.scratch,
			name: `${SESSION}@skiff.parts.json`,
			carry: "2026-12-18T19:00:00.000Z",
		},
		took: (part) => took.push(part),
		...(bounds && { bounds }),
	});
	return { laid, took };
}

/** The sum of `parts` as a reader that shares no code with it counts it. */
function summedByHand(parts: readonly Part[]) {
	const lines = parts.map(
		(part) => `${part.file}\u0000${part.bytes}\u0000${part.sha256}\n`,
	);
	return {
		parts: parts.length,
		bytes: parts.reduce((sum, part) => sum + part.bytes, 0),
		sha256: createHash("sha256").update(lines.join("")).digest("hex"),
	};
}

const THREE: readonly (readonly RawEntry[])[] = [
	[{ path: "a.md", holds: "first\n" }],
	[
		{ path: "b.md", holds: "second\n" },
		{ path: "c.md", holds: "third\n" },
	],
	[{ path: "d.md", holds: "fourth\n" }],
];

describe("the parts a laying says it took", () => {
	it("are every one it counted, laid and took away, as one sum of their names, bytes and sums", () => {
		const at = landing();
		const parts = partsIn(at.from, THREE);

		const { laid, took } = laying(at, parts);

		expect(took, "each part, as it went").toEqual(parts);
		expect(readdirSync(at.from), "the parts").toEqual([]);
		expect(partsTakenBy(parts, took, laid, AT)).toEqual({
			...summedByHand(parts),
			at: AT,
		});
		expect(partsSummed(parts)).toEqual(summedByHand(parts));
	});

	it("are none where the laying was taken up from an earlier one's record, which a command can write", () => {
		const at = landing();
		const parts = partsIn(at.from, THREE);

		const cut = laying(at, parts, { entries: 1 });
		const after = laying(at, parts);

		expect(cut.laid).toMatchObject({ laid: false, partsHere: true });
		expect(cut.took, "the part laid before it ended").toEqual([parts[0]]);
		expect(partsTakenBy(parts, cut.took, cut.laid, AT)).toBeUndefined();
		expect(after.laid).toMatchObject({ laid: true, files: 4 });
		expect(after.took, "only those this laying took").toEqual(parts.slice(1));
		expect(
			partsTakenBy(parts, after.took, after.laid, AT),
			"the first is known laid by the record alone",
		).toBeUndefined();
	});

	it("are none where a laying asked again finds every part laid by the record", () => {
		const at = landing();
		const parts = partsIn(at.from, THREE);
		laying(at, parts);

		const again = laying(at, parts);

		expect(again.laid).toMatchObject({ laid: true, files: 4 });
		expect(again.took).toEqual([]);
		expect(partsTakenBy(parts, again.took, again.laid, AT)).toBeUndefined();
	});

	it("are none where a part stays for what stayed of it", () => {
		const at = landing();
		const parts = partsIn(at.from, [
			[{ path: "labs/out.txt", holds: "ran\n" }],
			[{ path: "notes.md", holds: "read\n" }],
		]);
		symlinkSync(folder(made, "elsewhere"), join(at.scratch, "labs"));

		const { laid, took } = laying(at, parts);

		expect(took, "the part that holds what stayed isn't taken").toEqual([
			parts[1],
		]);
		expect(partsTakenBy(parts, took, laid, AT)).toBeUndefined();
	});

	it("are none where every part went and the scratch isn't said laid whole", () => {
		const at = landing();
		const parts = partsIn(at.from, THREE);
		const { took } = laying(at, parts);
		const unlaid = { laid: false, files: 0, bytes: 0, stayed: [] };

		expect(partsTakenBy(parts, took, unlaid, AT)).toBeUndefined();
		expect(
			partsTakenBy(parts, [...took].reverse(), { laid: true, stayed: [] }, AT),
			"taken in another order than its done file names them",
		).toBeUndefined();
	});
});

describe("a landing's word of the parts it took", () => {
	const said = { parts: 2, bytes: 4096, sha256: "ab".repeat(32), at: AT };

	it("is read as it is written", () => {
		expect(partsTakenIn({ ...said, more: "is left out" })).toEqual(said);
	});

	it.each([
		["nothing", undefined],
		["a list of them", [said]],
		["no part", { ...said, parts: 0 }],
		["a count that is no whole number", { ...said, parts: 1.5 }],
		["no bytes", { ...said, bytes: 0 }],
		["bytes as text", { ...said, bytes: "4096" }],
		["a sum in capitals", { ...said, sha256: "AB".repeat(32) }],
		["a short sum", { ...said, sha256: "abc" }],
		["no time", { parts: 2, bytes: 4096, sha256: said.sha256 }],
		["a time no harness writes", { ...said, at: "x".repeat(4096) }],
	])("is none where it says %s", (_what, word) => {
		expect(partsTakenIn(word)).toBeUndefined();
	});
});
