import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { cacheDir } from "../../../../../lib/internal/paths.ts";
import {
	questTempsRoot,
	questWorkspacesRoot,
} from "../../../../../lib/internal/quest/workspace/workspace-root.ts";

describe("questWorkspacesRoot", () => {
	let original: string | undefined;

	beforeEach(() => {
		original = process.env.PI_QUEST_WORKSPACES;
	});

	afterEach(() => {
		if (original === undefined) delete process.env.PI_QUEST_WORKSPACES;
		else process.env.PI_QUEST_WORKSPACES = original;
	});

	it("keeps workspaces in the cache folder when none is named", () => {
		delete process.env.PI_QUEST_WORKSPACES;
		expect(questWorkspacesRoot()).toBe(cacheDir("quest-workspace"));
	});

	it("keeps workspaces where PI_QUEST_WORKSPACES names, as a room's shared store", () => {
		// A quest given to a cloud room lands its scratch where the room's
		// node writes, which the room names to its sessions here.
		process.env.PI_QUEST_WORKSPACES = "/wharf/node/cache/quest-workspace";
		expect(questWorkspacesRoot()).toBe("/wharf/node/cache/quest-workspace");
	});
});

describe("questTempsRoot", () => {
	let original: string | undefined;

	beforeEach(() => {
		original = process.env.PI_QUEST_WORKSPACES;
	});

	afterEach(() => {
		if (original === undefined) delete process.env.PI_QUEST_WORKSPACES;
		else process.env.PI_QUEST_WORKSPACES = original;
	});

	it("is nothing where the scratches are the cache's own, each keeping its tmp/", () => {
		delete process.env.PI_QUEST_WORKSPACES;
		expect(questTempsRoot()).toBeUndefined();

		process.env.PI_QUEST_WORKSPACES = "";
		expect(questTempsRoot()).toBeUndefined();

		// Named, but as the folder they would lie in anyway.
		process.env.PI_QUEST_WORKSPACES = `${cacheDir("quest-workspace")}/`;
		expect(questTempsRoot()).toBeUndefined();
	});

	it("is a folder of the cache's own where another store is named for the scratches", () => {
		// A room's store is its node's group's to write, so a temporary
		// folder there is one a program asking who may write it refuses.
		process.env.PI_QUEST_WORKSPACES = "/store/cache/quest-workspace";
		expect(questTempsRoot()).toBe(cacheDir("quest-temp"));
	});

	// A sandbox reads a room's store as its root with none named.
	it("is judged by the root it is handed, whatever is named", () => {
		delete process.env.PI_QUEST_WORKSPACES;
		expect(questTempsRoot("/store/cache/quest-workspace")).toBe(
			cacheDir("quest-temp"),
		);
		process.env.PI_QUEST_WORKSPACES = "/store/cache/quest-workspace";
		expect(questTempsRoot(cacheDir("quest-workspace"))).toBeUndefined();
	});
});
