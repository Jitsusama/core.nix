/**
 * The resource figures' folder kept to a bound: a session's file goes
 * ninety days after its last turn was written to it, and the report
 * says how far back its figures can reach.
 */

import {
	mkdirSync,
	mkdtempSync,
	readdirSync,
	rmSync,
	symlinkSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	formatUse,
	SAMPLES_KEPT_MS,
	sweepSamples,
	useByQuest,
} from "../../../extensions/spend-workflow/resources.ts";

let dir: string;

beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "resources-swept-"));
});

afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

/** Noon on 16 December 2026. */
const NOON = Date.parse("2026-12-16T12:00:00.000Z");
const DAY = 24 * 60 * 60_000;

/** A file of `bytes` in the folder, last written `ago` before noon. */
function written(name: string, ago: number, bytes = 100): string {
	const file = join(dir, name);
	writeFileSync(file, "x".repeat(bytes));
	const at = new Date(NOON - ago);
	utimesSync(file, at, at);
	return file;
}

describe("a sweep of the resource figures", () => {
	it("keeps a session's file for ninety days after its last write", () => {
		expect(SAMPLES_KEPT_MS).toBe(90 * DAY);
		written("kept.jsonl", 90 * DAY);

		const swept = sweepSamples(dir, NOON);

		expect(swept).toEqual({ files: 0, bytes: 0 });
		expect(readdirSync(dir)).toEqual(["kept.jsonl"]);
	});

	it("takes a file last written more than ninety days ago, and says its bytes", () => {
		written("old.jsonl", 90 * DAY + 1, 300);
		written("host-skiff-12-34.jsonl", 200 * DAY, 200);
		written("new.jsonl", DAY);

		const swept = sweepSamples(dir, NOON);

		expect(swept).toEqual({ files: 2, bytes: 500 });
		expect(readdirSync(dir)).toEqual(["new.jsonl"]);
	});

	it("takes only the figures' own files: nothing of another name, no folder, nothing behind a link", () => {
		written("notes.txt", 200 * DAY);
		mkdirSync(join(dir, "folder.jsonl"));
		const outside = mkdtempSync(join(tmpdir(), "resources-outside-"));
		const target = join(outside, "elsewhere.jsonl");
		writeFileSync(target, "kept");
		utimesSync(target, new Date(NOON - 200 * DAY), new Date(NOON - 200 * DAY));
		symlinkSync(target, join(dir, "linked.jsonl"));

		const swept = sweepSamples(dir, NOON);

		expect(swept).toEqual({ files: 0, bytes: 0 });
		expect(readdirSync(dir).sort()).toEqual([
			"folder.jsonl",
			"linked.jsonl",
			"notes.txt",
		]);
		expect(readdirSync(outside)).toEqual(["elsewhere.jsonl"]);
		rmSync(outside, { recursive: true, force: true });
	});

	it("takes nothing from a folder that isn't there", () => {
		expect(sweepSamples(join(dir, "absent"), NOON)).toEqual({
			files: 0,
			bytes: 0,
		});
	});

	it("takes nothing where the clock reads before a file's last write", () => {
		written("ahead.jsonl", -200 * DAY);

		expect(sweepSamples(dir, NOON)).toEqual({ files: 0, bytes: 0 });
	});
});

describe("the report", () => {
	it("says a session's figures go ninety days after its last turn", () => {
		const samples = new Map([
			[
				"s1",
				[
					{
						at: "2026-10-23T05:30:00.000Z",
						cpuSelfMs: 1000,
						cpuChildrenMs: 0,
						readBytes: 0,
						writeBytes: 0,
						rssBytes: 1,
					},
				],
			],
		]);

		const text = formatUse(useByQuest(samples, []), "2026-10-23", 12);

		expect(text).toContain(
			"A session's figures are kept 90 days past its last turn",
		);
	});
});
