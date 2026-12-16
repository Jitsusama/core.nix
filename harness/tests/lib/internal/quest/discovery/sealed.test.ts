/**
 * Whether a quest is finished, as what a machine keeps for it asks:
 * concluded or retired in the first realm that knows it, never one no
 * realm knows, and read a realm once by a reader that is asked of many.
 */

import { mkdtempSync, rmSync } from "node:fs";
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
import { questIn } from "../support/discovery-tree.ts";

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
const quest = (id: string, status: string) =>
	questIn(join(root, "data"), id, status);

const CONCLUDED = "QEST-20261201-AAAAAA";
const RETIRED = "QEST-20261201-BBBBBB";
const UNDER_WAY = "QEST-20261201-CCCCCC";
const UNKNOWN = "QEST-20261201-DDDDDD";

describe("whether a quest is finished", () => {
	it("is so of one concluded or retired, and of no other", () => {
		quest(CONCLUDED, "concluded");
		quest(RETIRED, "retired");
		quest(UNDER_WAY, "active");

		expect({
			concluded: questSealed(CONCLUDED),
			retired: questSealed(RETIRED),
			underWay: questSealed(UNDER_WAY),
			noRealmKnows: questSealed(UNKNOWN),
		}).toEqual({
			concluded: true,
			retired: true,
			underWay: false,
			noRealmKnows: false,
		});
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
