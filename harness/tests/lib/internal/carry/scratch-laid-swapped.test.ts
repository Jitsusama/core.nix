/**
 * A carried scratch laid while another hand moves what stands under
 * the laying (lib/internal/carry/scratch-laid.ts). A fenced command
 * of the quest may write its scratch where the session lands, so it
 * can put a link where a folder stood once the laying has looked at
 * that folder, or where a file stood once the laying has looked at
 * that file. Nothing is laid, and nothing read, through such a link.
 */

import { createHash } from "node:crypto";
import type { PathLike, StatSyncOptions } from "node:fs";
import {
	lstatSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	renameSync,
	rmSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { folder, removeAll } from "./support/machines.ts";
import {
	archiveOf,
	linked,
	writtenAt,
	wrote,
} from "./support/scratch-archive.ts";

/** What another hand does once, after one act of the laying. */
interface Wait {
	readonly act: "renamed" | "looked";
	/** How the name acted on ends. */
	readonly ends: string;
	readonly does: () => void;
}

const hand = vi.hoisted(() => {
	const waits: Wait[] = [];
	return {
		waits,
		/** Whether a folder held open has a path of its own here. */
		descriptors: { here: true },
		/** Whether the disk takes no more bytes. */
		full: { here: false },
		did: (act: Wait["act"], path: unknown): void => {
			const at = waits.findIndex(
				(wait) => wait.act === act && String(path).endsWith(wait.ends),
			);
			if (at !== -1) waits.splice(at, 1)[0]?.does();
		},
	};
});

vi.mock("node:fs", async (original) => {
	const real = await original<typeof import("node:fs")>();
	return {
		...real,
		existsSync: (path: PathLike) =>
			(path !== "/proc/self/fd" || hand.descriptors.here) &&
			real.existsSync(path),
		renameSync: (from: PathLike, to: PathLike) => {
			real.renameSync(from, to);
			hand.did("renamed", to);
		},
		writeSync: (...asked: Parameters<typeof real.writeSync>) => {
			if (!hand.full.here) return real.writeSync(...asked);
			throw Object.assign(new Error("ENOSPC: no space left on device"), {
				code: "ENOSPC",
			});
		},
		lstatSync: (path: PathLike, options?: StatSyncOptions) => {
			const stood = real.lstatSync(path, options);
			hand.did("looked", path);
			return stood;
		},
	};
});

const NOW = 1_797_350_000;

const made: string[] = [];
let layScratch: typeof import("../../../../lib/internal/carry/scratch-laid.ts").layScratch;
let layParts: typeof import("../../../../lib/internal/carry/scratch-parts-laid.ts").layParts;

beforeEach(async () => {
	// Read afresh, so the laying's own file calls are the ones above.
	vi.resetModules();
	({ layScratch } = await import(
		"../../../../lib/internal/carry/scratch-laid.ts"
	));
	({ layParts } = await import(
		"../../../../lib/internal/carry/scratch-parts-laid.ts"
	));
});

afterEach(() => {
	hand.waits.length = 0;
	hand.descriptors.here = true;
	hand.full.here = false;
	removeAll(made);
});

/** Lays `archive` into `scratch` at the cases' own hour. */
function laid(archive: string, scratch: string): void {
	layScratch({ archive, scratch, now: NOW * 1000 });
}

/** The name of part `n` of the scratch a session brought in parts. */
const named = (n: number) => `01a19111-swap.scratch.${n}.tar`;

/**
 * A scratch and two parts of a file each where the node brought
 * them, as a done file says them; and the laying of them.
 */
function inParts() {
	const scratch = folder(made, "scratch");
	const from = join(scratch, "bulk", "skiff");
	mkdirSync(from, { recursive: true });
	const parts = ["first", "second"].map((holds, at) => {
		const file = named(at + 1);
		const path = `${holds}.txt`;
		const held = readFileSync(
			archiveOf(join(from, file), [{ path, holds: `${holds}\n` }]),
		);
		const sha256 = createHash("sha256").update(held).digest("hex");
		return { file, bytes: held.length, sha256 };
	});
	const lay = () => layParts({ parts, from, scratch, now: NOW * 1000 });
	return { scratch, from, lay };
}

describe.each([
	["goes by the folder it holds open", true],
	["has only the folder's path to go by", false],
])("a scratch's parts laid where the laying %s", (_how, descriptors) => {
	it("are laid whole, and taken away", () => {
		hand.descriptors.here = descriptors;
		const { scratch, from, lay } = inParts();

		expect(lay()).toMatchObject({ laid: true, files: 2, stayed: [] });
		expect(readdirSync(from)).toEqual([]);
		expect(readdirSync(scratch).sort()).toEqual([
			"bulk",
			"first.txt",
			"second.txt",
		]);
	});

	it("lay no part written again since its sum was counted", () => {
		hand.descriptors.here = descriptors;
		const { scratch, from, lay } = inParts();
		const other = join(folder(made, "other"), "b.tar");
		archiveOf(other, [{ path: "theirs.txt", holds: "theirs\n" }]);
		hand.waits.push({
			act: "renamed",
			ends: "/first.txt",
			does: () => renameSync(other, join(from, named(2))),
		});

		const said = lay();

		expect(hand.waits).toEqual([]);
		expect(said).toMatchObject({ laid: false, files: 1, partsHere: true });
		expect(said.stayed[0]).toMatchObject({
			path: `bulk/skiff/${named(2)}`,
			why: "it was written since its sum was counted, and it stays here, as does each part after it",
		});
		expect(readdirSync(scratch).sort()).toEqual(["bulk", "first.txt"]);
	});

	it("lay nothing from a folder put where theirs stood since it was opened", () => {
		hand.descriptors.here = descriptors;
		const { scratch, from, lay } = inParts();
		hand.waits.push({
			act: "renamed",
			ends: "/first.txt",
			does: () => {
				renameSync(from, join(scratch, "bulk", "moved"));
				mkdirSync(from);
				archiveOf(join(from, named(2)), [
					{ path: "theirs.txt", holds: "theirs\n" },
				]);
			},
		});

		lay();

		expect(hand.waits).toEqual([]);
		expect(readdirSync(scratch)).not.toContain("theirs.txt");
	});
});

describe.each([
	["goes by the folders it holds open", true],
	["has only each folder's path to go by", false],
])("a carried scratch laid where the laying %s", (_how, descriptors) => {
	it("lays nothing through a link put where a folder it laid into stood", () => {
		hand.descriptors.here = descriptors;
		const scratch = folder(made, "scratch");
		const outside = folder(made, "outside");
		const archive = archiveOf(join(folder(made, "came"), "a.scratch.tar"), [
			{ path: "labs/first.txt", holds: "mine\n" },
			{ path: "labs/pre-commit", holds: "mine\n" },
		]);
		hand.waits.push({
			act: "renamed",
			ends: "/first.txt",
			does: () => {
				renameSync(join(scratch, "labs"), join(scratch, "labs-moved"));
				linked(scratch, "labs", outside);
			},
		});

		laid(archive, scratch);

		expect(hand.waits).toEqual([]);
		expect(readdirSync(outside)).toEqual([]);
	});

	it("lays into a folder another arrival made since the look for it", () => {
		hand.descriptors.here = descriptors;
		const scratch = folder(made, "scratch");
		const archive = archiveOf(join(folder(made, "came"), "a.scratch.tar"), [
			{ path: "labs/first.txt", holds: "mine\n" },
		]);
		hand.waits.push({
			act: "looked",
			ends: "/labs",
			does: () => mkdirSync(join(scratch, "labs")),
		});

		laid(archive, scratch);

		expect(hand.waits).toEqual([]);
		expect(readdirSync(join(scratch, "labs"))).toEqual(["first.txt"]);
	});

	it("leaves no file beside a name where the write of it fails", () => {
		hand.descriptors.here = descriptors;
		const scratch = folder(made, "scratch");
		const archive = archiveOf(join(folder(made, "came"), "a.scratch.tar"), [
			{ path: "labs/out.txt", holds: "mine\n" },
		]);
		hand.full.here = true;

		laid(archive, scratch);

		expect(readdirSync(join(scratch, "labs"))).toEqual([]);
	});

	it("reads nothing through a link put at a file's name after the look at it", () => {
		hand.descriptors.here = descriptors;
		const scratch = folder(made, "scratch");
		const outside = folder(made, "outside");
		wrote(outside, "theirs.txt", "same\n");
		writtenAt(wrote(scratch, "same.txt", "stood"), NOW - 3600);
		const archive = archiveOf(join(folder(made, "came"), "a.scratch.tar"), [
			{ path: "same.txt", holds: "same\n", modified: NOW - 60 },
		]);
		hand.waits.push({
			act: "looked",
			ends: "/same.txt",
			does: () => {
				rmSync(join(scratch, "same.txt"));
				linked(scratch, "same.txt", join(outside, "theirs.txt"));
			},
		});

		laid(archive, scratch);

		expect(hand.waits).toEqual([]);
		expect(
			lstatSync(join(scratch, "same.txt")).isSymbolicLink(),
			"a link still stands at the file's name",
		).toBe(false);
	});
});
