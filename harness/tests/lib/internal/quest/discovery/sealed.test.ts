/**
 * Whether a quest is finished, as what a machine keeps for it asks:
 * concluded or retired in the first realm that knows it, never one no
 * realm knows, and read a realm once by a reader that is asked of many.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	clearDiscoveryCache,
	discoverQuests,
} from "../../../../../lib/internal/quest/discovery/discovery.ts";
import {
	questSealed,
	sealedReader,
} from "../../../../../lib/internal/quest/discovery/sealed.ts";

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "quest-sealed-"));
	vi.stubEnv("XDG_DATA_HOME", join(root, "data"));
});

afterEach(() => {
	clearDiscoveryCache();
	vi.unstubAllEnvs();
	rmSync(root, { recursive: true, force: true });
});

/** Writes a quest's README under the stubbed data folder, at `status`. */
function quest(id: string, status: string): void {
	const folder = join(
		root,
		"data",
		"pi",
		"agentic-harness.pi",
		"quest-workflow",
		"quests",
		id,
	);
	mkdirSync(folder, { recursive: true });
	writeFileSync(
		join(folder, "README.md"),
		[
			"---",
			`id: ${id}`,
			"kind: quest",
			"parent: null",
			`status: ${status}`,
			"priority: active",
			"rank: 1",
			"started: 2026-12-01",
			"updated: 2026-12-01",
			"aliases: []",
			"sessions: []",
			"---",
			"",
			"# A Quest",
			"",
		].join("\n"),
	);
}

const CONCLUDED = "QEST-20261201-AAAAAA";
const RETIRED = "QEST-20261201-BBBBBB";
const UNDER_WAY = "QEST-20261201-CCCCCC";
const UNKNOWN = "QEST-20261201-DDDDDD";

describe("whether a quest is finished", () => {
	it("is so of one concluded or retired, and of no other", () => {
		quest(CONCLUDED, "concluded");
		quest(RETIRED, "retired");
		quest(UNDER_WAY, "active");

		expect(questSealed(CONCLUDED)).toBe(true);
		expect(questSealed(RETIRED)).toBe(true);
		expect(questSealed(UNDER_WAY)).toBe(false);
		expect(questSealed(UNKNOWN), "one no realm knows").toBe(false);
	});

	it("reads a realm's quests once for a reader asked of many", () => {
		quest(CONCLUDED, "concluded");
		quest(UNDER_WAY, "active");
		const reads: string[] = [];
		const sealed = sealedReader((questsRoot) => {
			reads.push(questsRoot);
			return discoverQuests(questsRoot).index;
		});

		const said = [CONCLUDED, UNDER_WAY, UNKNOWN, CONCLUDED].map(sealed);

		expect(said).toEqual([true, false, false, true]);
		expect(new Set(reads).size, "each realm read once").toBe(reads.length);
		expect(reads.length, "a reader that was asked read").toBeGreaterThan(0);
	});

	it("reads nothing for a reader nobody asks", () => {
		const reads: string[] = [];

		sealedReader((questsRoot) => {
			reads.push(questsRoot);
			return discoverQuests(questsRoot).index;
		});

		expect(reads).toEqual([]);
	});
});
