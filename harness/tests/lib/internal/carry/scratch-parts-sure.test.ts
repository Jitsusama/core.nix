/**
 * How the parts of a carried scratch are made sure of on the disk
 * before one is taken away (lib/internal/carry/scratch-parts-laid.ts):
 * one sync a part, or each file flushed. The cases stand in for the
 * sync and count the flushes the laying really asks of the system.
 */

import { createHash } from "node:crypto";
import {
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	truncateSync,
	utimesSync,
} from "node:fs";
import { basename, join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { Part } from "../../../../lib/internal/carry/scratch-parts.ts";
import { layParts } from "../../../../lib/internal/carry/scratch-parts-laid.ts";
import { folder, removeAll } from "./support/machines.ts";
import { archiveOf, type RawEntry } from "./support/scratch-archive.ts";

/** Each file held open, by its descriptor, and each flushed, in order. */
const seen = vi.hoisted(() => ({
	opened: new Map<number, string>(),
	flushed: [] as string[],
}));

vi.mock("node:fs", async (importOriginal) => {
	const real = await importOriginal<typeof import("node:fs")>();
	return {
		...real,
		openSync: (...args: Parameters<typeof real.openSync>) => {
			const fd = real.openSync(...args);
			seen.opened.set(fd, String(args[0]));
			return fd;
		},
		fsyncSync: (fd: number) => {
			real.fsyncSync(fd);
			seen.flushed.push(seen.opened.get(fd) ?? "");
		},
	};
});

const SESSION = "01a19222-sure";

/** The landing machine's clock, in milliseconds. */
const NOW = 1_797_350_000_000;

/** When a case's entries were written where they left, in seconds. */
const WRITTEN = 1_797_000_000;

const made: string[] = [];
afterEach(() => {
	removeAll(made);
	seen.opened.clear();
	seen.flushed.length = 0;
});

const named = (n: number) => `${SESSION}.scratch.${n}.tar`;

/** A scratch where a session lands, its parts' folder and its record. */
function landing() {
	const scratch = join(folder(made, "sure"), "QEST-20261218-SURE01");
	const from = join(scratch, "bulk", "tern");
	mkdirSync(from, { recursive: true });
	const carry = "2026-12-18T09:00:00.000Z";
	const record = { scratch, name: `${SESSION}@tern.parts.json`, carry };
	return { scratch, from, record };
}

/** Where a landing's record lies: beside its scratch's arrivals' records. */
const recordIn = (at: ReturnType<typeof landing>) =>
	join(at.scratch, "arrivals", at.record.name);

/** Writes each of `parts` under `from`; what a done file says of them. */
const partsIn = (from: string, parts: readonly (readonly RawEntry[])[]) =>
	parts.map((entries, at): Part => {
		const held = readFileSync(archiveOf(join(from, named(at + 1)), entries));
		const sha256 = createHash("sha256").update(held).digest("hex");
		return { file: named(at + 1), bytes: held.length, sha256 };
	});

/** Two parts of a file each. */
const two = (from: string) =>
	partsIn(from, [
		[{ path: "a.md", holds: "first\n" }],
		[{ path: "b.md", holds: "second\n" }],
	]);

const whole = { laid: true, files: 2, bytes: 13, stayed: [], stayedNeeded: 0 };

/**
 * Each of the scratch's own files flushed, in order: by its name
 * where it stood under it, and as beside it where it had yet to take
 * it.
 */
const flushes = () =>
	seen.flushed
		.map((path) => basename(path))
		.filter((name) => name.includes(".md"))
		.map((name) => name.replace(/\.laying-.*$/, ", beside its name"));

/** The part the laying stands at, and the parts still in their folder. */
const stoodAt = (at: ReturnType<typeof landing>) => ({
	next: existsSync(recordIn(at))
		? JSON.parse(readFileSync(recordIn(at), "utf8")).next
		: 0,
	parts: readdirSync(at.from).sort(),
});

/**
 * A laying ended where a power loss ends one: its part's files
 * written, its disk not yet synced, nothing written down.
 */
function cutBeforeItsSync(
	at: ReturnType<typeof landing>,
	parts: readonly Part[],
) {
	const cut = () => {
		throw new Error("the power failed");
	};
	layParts({ ...at, parts, now: NOW, synced: cut });
	seen.flushed.length = 0;
}

describe("the parts of a carried scratch, made sure of on the disk", () => {
	it("are synced with their disk once a part, before the part is written down as laid or taken away, and no file of theirs is flushed", () => {
		const at = landing();
		const parts = two(at.from);
		const stood: unknown[] = [];
		const synced = (scratch: string) => {
			stood.push({ scratch, ...stoodAt(at) });
			return true;
		};

		const said = layParts({ ...at, parts, now: NOW, synced });

		expect(said).toEqual(whole);
		expect(stood).toEqual([
			{ scratch: at.scratch, next: 0, parts: [named(1), named(2)] },
			{ scratch: at.scratch, next: 1, parts: [named(2)] },
		]);
		expect(flushes(), "the files flushed").toEqual([]);
	});

	it("are neither synced a part nor flushed a file where they are laid into a folder of a pass ahead's own, which whoever lays it flushes once", () => {
		const at = landing();
		const parts = two(at.from);
		const into = folder(made, "sure-ahead");
		let asked = 0;
		const synced = () => {
			asked += 1;
			return true;
		};

		const said = layParts({ ...at, into, parts, now: NOW, synced });

		expect([said, asked]).toEqual([whole, 0]);
		expect(readdirSync(into).sort()).toEqual(["a.md", "b.md"]);
		expect(flushes(), "the files flushed").toEqual([]);
	});

	it("are laid a file at a time, each flushed before it takes its name, where their disk syncs no way", () => {
		const at = landing();
		const parts = two(at.from);

		const said = layParts({ ...at, parts, now: NOW, synced: false });

		expect(said).toEqual(whole);
		expect(flushes()).toEqual([
			"a.md, beside its name",
			"b.md, beside its name",
		]);
		expect(stoodAt(at)).toEqual({ next: 2, parts: [] });
	});

	it("are laid over a file at a time from the part their sync fails after, what stands of it flushed where it stands, and no sync asked again", () => {
		const at = landing();
		const parts = two(at.from);
		const stood: unknown[] = [];
		const fails = () => {
			stood.push(stoodAt(at));
			return false;
		};

		const said = layParts({ ...at, parts, now: NOW, synced: fails });

		expect(said).toEqual(whole);
		expect(stood).toEqual([{ next: 0, parts: [named(1), named(2)] }]);
		expect(flushes()).toEqual(["a.md", "b.md, beside its name"]);
		expect(stoodAt(at)).toEqual({ next: 2, parts: [] });
	});

	it("lay over a file a power loss left short under its name, at the asking after", () => {
		const at = landing();
		const parts = two(at.from);
		cutBeforeItsSync(at, parts);
		const short = join(at.scratch, "a.md");
		truncateSync(short, 2);
		utimesSync(short, WRITTEN, WRITTEN);

		const said = layParts({ ...at, parts, now: NOW, synced: () => true });

		expect(said).toEqual(whole);
		expect(readFileSync(short, "utf8")).toBe("first\n");
		expect(stoodAt(at)).toEqual({ next: 2, parts: [] });
	});

	it("flush what an asking cut before its sync laid, where the asking after finds their disk syncs no way", () => {
		const at = landing();
		const parts = two(at.from);
		cutBeforeItsSync(at, parts);

		const said = layParts({ ...at, parts, now: NOW, synced: false });

		expect(said).toEqual(whole);
		expect(flushes()).toEqual(["a.md", "b.md, beside its name"]);
	});

	it("flush a file dated ahead of this clock before it takes its name, though their disk is synced: one left short is never laid over", () => {
		const at = landing();
		const ahead = NOW / 1000 + 3600;
		const parts = partsIn(at.from, [
			[
				{ path: "a.md", holds: "first\n" },
				{ path: "ahead.md", holds: "second\n", modified: ahead },
			],
		]);

		const said = layParts({ ...at, parts, now: NOW, synced: () => true });

		expect(said).toEqual(whole);
		expect(flushes()).toEqual(["ahead.md, beside its name"]);
	});

	it("ask nothing of their disk where an earlier laying laid each of them", () => {
		const at = landing();
		const parts = two(at.from);
		layParts({ ...at, parts, now: NOW, synced: () => true });
		let asked = 0;
		const synced = () => {
			asked += 1;
			return true;
		};

		const again = layParts({ ...at, parts, now: NOW, synced });

		expect([again, asked]).toEqual([whole, 0]);
	});
});
