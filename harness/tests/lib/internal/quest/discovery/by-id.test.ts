/**
 * The index read by a hypha's id under either prefix: a record renamed
 * from the one to the other is found by the id it had, and the hyphae
 * that still name it above them by that id are listed under it.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { createQuestState } from "../../../../../extensions/quest-workflow/state.ts";
import { addressOf } from "../../../../../extensions/quest-workflow/verbs/address.ts";
import {
	sameHypha,
	sameLeading,
	twinOf,
} from "../../../../../lib/internal/quest/creation/id.ts";
import {
	clearDiscoveryCache,
	discoverQuests,
} from "../../../../../lib/internal/quest/discovery/discovery.ts";

const RENAMED = "HYPH-20261114-AAA111";
const BEFORE = "QEST-20261114-AAA111";
const UNDER_OLD = "QEST-20261115-BBB222";
const UNDER_NEW = "QEST-20261116-CCC333";

let root = "";

function write(id: string, parent: string | null): void {
	mkdirSync(join(root, id), { recursive: true });
	writeFileSync(
		join(root, id, "README.md"),
		[
			"---",
			`id: ${id}`,
			"kind: quest",
			`parent: ${parent ?? "null"}`,
			"status: active",
			"priority: active",
			"rank: 1",
			"started: 2026-11-14",
			"updated: 2026-11-14",
			"aliases: []",
			"sessions: []",
			"---",
			"",
			`# ${id}`,
			"",
		].join("\n"),
	);
}

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "by-id-"));
	clearDiscoveryCache();
	write(RENAMED, null);
	write(UNDER_OLD, BEFORE);
	write(UNDER_NEW, RENAMED);
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
	clearDiscoveryCache();
});

describe("a hypha's two ids", () => {
	it("are one another's twin, keeping the day and the tag", () => {
		expect(twinOf(BEFORE)).toBe(RENAMED);
		expect(twinOf(RENAMED)).toBe(BEFORE);
		expect(twinOf("PLAN-20261114-AAA111")).toBeUndefined();
		expect(twinOf("AAA111")).toBeUndefined();
	});

	it("name one hypha, and no other's", () => {
		expect({
			twins: sameHypha(BEFORE, RENAMED),
			itself: sameHypha(RENAMED, RENAMED),
			another: sameHypha(BEFORE, "HYPH-20261114-AAA112"),
		}).toEqual({ twins: true, itself: true, another: false });
		expect({
			twins: sameLeading(BEFORE, RENAMED),
			neither: sameLeading(null, null),
			one: sameLeading(null, RENAMED),
		}).toEqual({ twins: true, neither: true, one: false });
	});
});

describe("an id a renamed hypha had, named to a verb", () => {
	it("is the record's own id and folder from there on", () => {
		const state = createQuestState({ questsRoot: root });

		expect(addressOf(state, BEFORE, { focused: false })).toEqual({
			questId: RENAMED,
			questDir: join(root, RENAMED),
			path: join(root, RENAMED, "README.md"),
			loaded: false,
		});
	});
});

describe("the index of a store holding a renamed hypha", () => {
	it("finds the record by the id it had, as the record it is", () => {
		const { quests } = discoverQuests(root).index;

		expect(quests.get(BEFORE)?.doc.frontMatter.id).toBe(RENAMED);
		expect([BEFORE, RENAMED].filter((id) => quests.has(id))).toEqual([
			BEFORE,
			RENAMED,
		]);
		expect(quests.get(RENAMED)?.dir).toBe(join(root, RENAMED));
	});

	it("lists the record once, under its own id", () => {
		const { quests } = discoverQuests(root).index;

		expect([...quests.keys()].sort()).toEqual(
			[RENAMED, UNDER_OLD, UNDER_NEW].sort(),
		);
		expect(quests.size).toBe(3);
	});

	it("lists under it the hyphae that name it by either id, asked by either", () => {
		const { children } = discoverQuests(root).index;

		expect(children.get(RENAMED)?.sort()).toEqual([UNDER_OLD, UNDER_NEW]);
		expect(children.get(BEFORE)?.sort()).toEqual([UNDER_OLD, UNDER_NEW]);
		expect([BEFORE, RENAMED].filter((id) => children.has(id))).toEqual([
			BEFORE,
			RENAMED,
		]);
		expect(children.get("")).toEqual([RENAMED]);
	});

	it("answers no record for an id whose day or tag is another's", () => {
		const { quests, children } = discoverQuests(root).index;

		expect(quests.get("QEST-20261114-AAA112")).toBeUndefined();
		expect(["QEST-20261113-AAA111"].filter((id) => quests.has(id))).toEqual([]);
		expect(children.get("QEST-20261114-AAA112")).toBeUndefined();
	});

	it("answers each of two records that stand under both ids with its own", () => {
		write(BEFORE, null);
		clearDiscoveryCache();

		const { quests } = discoverQuests(root).index;

		expect(quests.get(BEFORE)?.dir).toBe(join(root, BEFORE));
		expect(quests.get(RENAMED)?.dir).toBe(join(root, RENAMED));
	});

	it("keeps finding it by the id it had after a look that read one folder again", () => {
		discoverQuests(root);
		write(UNDER_OLD, BEFORE);

		const { quests, children } = discoverQuests(root).index;

		expect(quests.get(BEFORE)?.doc.frontMatter.id).toBe(RENAMED);
		expect(children.get(RENAMED)?.sort()).toEqual([UNDER_OLD, UNDER_NEW]);
	});
});
