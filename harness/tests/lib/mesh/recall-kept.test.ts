/**
 * A day's recalls kept a line each, and let go of with the week.
 */

import { mkdtempSync, readdirSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { beforeEach, describe, expect, it } from "vitest";
import {
	forgetRecalls,
	keepRecall,
	type RecallKept,
	recallsFile,
} from "../../../lib/mesh/recall-kept.ts";

let mesh = "";
beforeEach(() => {
	mesh = mkdtempSync(join(tmpdir(), "recall-kept-"));
});

const at = (iso: string) => Date.parse(iso);

/** A recall asked at `when`, found in one record with a live cell. */
function kept(when: string): RecallKept {
	return {
		asker: "7M6JKG",
		at: at(when),
		words: ["night", "repack"],
		found: [{ hypha: "QEST-20261025-KESTRL", cells: ["5HJZ8Z"] }],
		read: 12,
		by: "recall",
	};
}

describe("recalls kept", () => {
	it("keeps each recall as a line of its UTC day's file", async () => {
		await keepRecall(mesh, kept("2026-12-16T23:59:00Z"));
		await keepRecall(mesh, { ...kept("2026-12-16T23:59:30Z"), by: "need" });
		await keepRecall(mesh, kept("2026-12-17T00:00:10Z"));

		const day = readFileSync(
			recallsFile(mesh, at("2026-12-16T12:00:00Z")),
			"utf8",
		)
			.trim()
			.split("\n")
			.map((line) => JSON.parse(line));
		expect(day).toEqual([
			kept("2026-12-16T23:59:00Z"),
			{ ...kept("2026-12-16T23:59:30Z"), by: "need" },
		]);
		expect(readdirSync(join(mesh, "recalls"))).toContain("2026-12-17.jsonl");
	});

	it("lets go of a day once it ended before the time given, and of no other", async () => {
		await keepRecall(mesh, kept("2026-12-08T10:00:00Z"));
		await keepRecall(mesh, kept("2026-12-09T10:00:00Z"));

		forgetRecalls(mesh, at("2026-12-09T00:00:00Z"));

		expect(readdirSync(join(mesh, "recalls"))).toEqual(["2026-12-09.jsonl"]);
	});

	it("lets go of nothing where none was ever kept", () => {
		expect(() => forgetRecalls(mesh, at("2026-12-09T00:00:00Z"))).not.toThrow();
	});
});
