/**
 * A search of a quest's Journey where it is kept: every machine's file
 * for a day, and the two whole files from before.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	FORMER_JOURNEY_FILE,
	JOURNEY_FILE,
	JOURNEY_FOLDER,
	JOURNEY_POINTER,
	journeyLinesHolding,
} from "../../../lib/internal/quest/documents/journey.ts";

let questDir: string;

beforeEach(() => {
	questDir = mkdtempSync(join(tmpdir(), "journey-search-"));
});

afterEach(() => {
	rmSync(questDir, { recursive: true, force: true });
});

function keep(file: string, lines: readonly string[]): void {
	const path = join(questDir, file);
	mkdirSync(dirname(path), { recursive: true });
	writeFileSync(path, `${lines.join("\n")}\n`);
}

const holding = (word: string) => (line: string) => line.includes(word);

describe("journeyLinesHolding", () => {
	it("finds nothing in a quest nobody has journaled", () => {
		expect(journeyLinesHolding(questDir, holding("socket"))).toEqual([]);
	});

	it("names the file, the line as the file counts it, and the entry's stamp", () => {
		const file = `${JOURNEY_FOLDER}/2026-12-05-from-tern.md`;
		keep(file, [
			"# 🌄 Journey",
			"",
			"- **2026-12-05 18:12 -05:00**: Chose the node's own socket.",
			"- **2026-12-05 09:00 -05:00**: Began.",
		]);
		expect(journeyLinesHolding(questDir, holding("socket"))).toEqual([
			{
				file,
				line: 3,
				stamp: "2026-12-05 18:12 -05:00",
				text: "Chose the node's own socket.",
			},
		]);
	});

	it("gives a line that continues an entry that entry's stamp", () => {
		keep(`${JOURNEY_FOLDER}/2026-12-05-from-tern.md`, [
			"# 🌄 Journey",
			"",
			"- **2026-12-05**: Surveyed the ways in.",
			"  The socket won.",
		]);
		expect(journeyLinesHolding(questDir, holding("socket"))).toMatchObject([
			{ line: 4, stamp: "2026-12-05", text: "The socket won." },
		]);
	});

	it("reads every machine's files, the newest day first, then the whole files from before", () => {
		const entry = (day: string) => ["# 🌄 Journey", "", `- **${day}**: socket`];
		keep(`${JOURNEY_FOLDER}/2026-12-05-from-tern.md`, entry("2026-12-05"));
		keep(`${JOURNEY_FOLDER}/2026-12-06-from-skiff.md`, entry("2026-12-06"));
		keep(JOURNEY_FILE, entry("2026-12-03"));
		keep(FORMER_JOURNEY_FILE, entry("2026-12-01"));
		expect(
			journeyLinesHolding(questDir, holding("socket")).map((one) => one.file),
		).toEqual([
			`${JOURNEY_FOLDER}/2026-12-06-from-skiff.md`,
			`${JOURNEY_FOLDER}/2026-12-05-from-tern.md`,
			JOURNEY_FILE,
			FORMER_JOURNEY_FILE,
		]);
	});

	it("never finds a file's title or a pointer swept into it", () => {
		keep(JOURNEY_FILE, [
			"# 🌄 Journey",
			"",
			JOURNEY_POINTER,
			"- **2026-12-03**: Began.",
		]);
		expect(journeyLinesHolding(questDir, holding("Journey"))).toEqual([]);
		expect(journeyLinesHolding(questDir, holding("newest first"))).toEqual([]);
	});
});
