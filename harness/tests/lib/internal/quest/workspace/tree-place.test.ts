/**
 * Where a quest's tree is, seen from the machine reading the quest.
 */

import { describe, expect, it } from "vitest";
import {
	machinesNaming,
	placedHere,
	standsHereUnrecorded,
	treePlace,
	treesHere,
	withHostsBackfilled,
} from "../../../../../lib/internal/quest/workspace/tree-place.ts";
import type { QuestTree } from "../../../../../lib/quest/types.ts";

const onOsprey = {
	host: "osprey",
	exists: (path: string) => path === "/here",
};
const tree = (path: string, host?: string): QuestTree => ({
	path,
	providerId: "git-worktree",
	...(host ? { host } : {}),
});

describe("where a tree is", () => {
	it("is here when it names this machine, whether or not its folder is", () => {
		expect(treePlace(tree("/here", "osprey"), onOsprey)).toBe("here");
		expect(treePlace(tree("/released", "osprey"), onOsprey)).toBe("here");
	});

	it("is elsewhere when it names another machine, even at a path that is here", () => {
		expect(treePlace(tree("/here", "kestrel"), onOsprey)).toBe("elsewhere");
	});

	it("is here for a tree from before machines were named, when its folder is here", () => {
		expect(treePlace(tree("/here"), onOsprey)).toBe("here");
	});

	it("can't be told for a tree that names no machine and isn't here", () => {
		expect(treePlace(tree("/somewhere"), onOsprey)).toBe("unplaced");
	});
});

describe("this machine's trees", () => {
	it("are the ones here, in the order the quest lists them", () => {
		const trees = [
			tree("/here"),
			tree("/a", "kestrel"),
			tree("/b", "osprey"),
			tree("/gone"),
		];
		expect(treesHere(trees, onOsprey).map((t) => t.path)).toEqual([
			"/here",
			"/b",
		]);
	});
});

describe("a tree that stands here under other machines' records only", () => {
	const cut = (path: string, host?: string): QuestTree => ({
		...tree(path, host),
		origin: "scaffolded",
	});

	it.each([
		["the quest cut it and its folder is here", cut("/here", "kestrel"), true],
		["its folder isn't here", cut("/away", "kestrel"), false],
		[
			"the quest adopted it",
			{ ...tree("/here", "kestrel"), origin: "adopted" as const },
			false,
		],
		["its record says nothing of who made it", tree("/here", "kestrel"), false],
		["its record names this machine", cut("/here", "osprey"), false],
		["its record names no machine", cut("/here"), false],
	])("is told where %s", (_where, one, stands) => {
		expect(standsHereUnrecorded(one, [one], onOsprey)).toBe(stands);
	});

	it("is no such tree where a record of this machine's names the path, named or not", () => {
		const theirs = cut("/here", "kestrel");
		for (const ours of [cut("/here", "osprey"), tree("/here")]) {
			expect(
				standsHereUnrecorded(theirs, [theirs, ours], onOsprey),
				`beside this machine's record ${JSON.stringify(ours)}`,
			).toBe(false);
		}
	});

	it("is one still beside this machine's record of another path", () => {
		const theirs = cut("/here", "kestrel");
		expect(
			standsHereUnrecorded(theirs, [theirs, cut("/b", "osprey")], onOsprey),
			"this machine's record names /b, not the folder at /here",
		).toBe(true);
	});

	it("names each machine whose record names its path, once, as listed", () => {
		const trees = [
			cut("/here", "kestrel"),
			cut("/b", "tern"),
			cut("/here", "skiff"),
			cut("/here", "kestrel"),
			cut("/here"),
		];
		expect(machinesNaming("/here", trees)).toEqual(["kestrel", "skiff"]);
	});
});

describe("naming the machine", () => {
	it("names this one on a tree it records", () => {
		expect(placedHere(tree("/here"), onOsprey).host).toBe("osprey");
	});

	it("backfills only untagged trees whose folder is here", () => {
		const trees = [tree("/here"), tree("/gone"), tree("/a", "kestrel")];
		expect(withHostsBackfilled(trees, onOsprey)).toEqual([
			tree("/here", "osprey"),
			tree("/gone"),
			tree("/a", "kestrel"),
		]);
	});

	it("says nothing needed it when every tree is named or can't be placed", () => {
		const trees = [tree("/gone"), tree("/a", "kestrel")];
		expect(withHostsBackfilled(trees, onOsprey)).toBeUndefined();
	});
});
