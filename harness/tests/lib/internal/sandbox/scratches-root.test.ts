/**
 * Where the hyphae's scratches lie as a sandbox reads it, and the
 * stores it keeps whole beside its root: by a caller's word where it
 * says one, by a room's own store where it says none, and by the cache
 * on a machine that is no room, with a room's store kept whole under
 * any caller that named another.
 */

import {
	mkdirSync,
	mkdtempSync,
	realpathSync,
	renameSync,
	rmSync,
	symlinkSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { cacheDir } from "../../../../lib/internal/paths.ts";
import {
	scratchesKeptWhole,
	scratchesRoot,
	tempsRoot,
} from "../../../../lib/internal/sandbox/scratches-root.ts";

describe("the scratches' root as a sandbox reads it", () => {
	let named: string | undefined;
	let cache: string | undefined;
	let base = "";
	/** A room's own store, as its node's cache holds it. */
	let room = "";

	beforeEach(() => {
		named = process.env.PI_QUEST_WORKSPACES;
		cache = process.env.XDG_CACHE_HOME;
		delete process.env.PI_QUEST_WORKSPACES;
		base = realpathSync(mkdtempSync(join(tmpdir(), "scratches-root-")));
		// A cache of the cases' own, its store standing as a home's does.
		process.env.XDG_CACHE_HOME = join(base, "cache");
		mkdirSync(cacheDir("quest-workspace"), { recursive: true });
		room = join(base, "node", "cache", "quest-workspace");
		mkdirSync(room, { recursive: true });
	});

	afterEach(() => {
		if (named === undefined) delete process.env.PI_QUEST_WORKSPACES;
		else process.env.PI_QUEST_WORKSPACES = named;
		if (cache === undefined) delete process.env.XDG_CACHE_HOME;
		else process.env.XDG_CACHE_HOME = cache;
		rmSync(base, { recursive: true, force: true });
	});

	it("is the cache folder's on a machine that is no room, as before", () => {
		expect(scratchesRoot(undefined)).toBe(cacheDir("quest-workspace"));
		// The suite's own layout holds no node's cache, so none is read.
		expect(scratchesRoot()).toBe(cacheDir("quest-workspace"));
		expect(tempsRoot(), "each temporary folder its scratch's own").toBe(
			undefined,
		);
		expect(scratchesKeptWhole(undefined)).toEqual([]);
		expect(scratchesKeptWhole()).toEqual([]);
	});

	// 18 December 2026: a run a room's node started through a launcher
	// was handed no word of the store, read the home's cache as the root
	// and wrote every hypha's scratch on the room.
	it("is a room's own store where the caller names none", () => {
		expect(scratchesRoot(room)).toBe(room);
	});

	it("is the store the caller names, on a room too", () => {
		process.env.PI_QUEST_WORKSPACES = join(base, "named");
		expect(scratchesRoot(room)).toBe(join(base, "named"));
		expect(scratchesRoot(undefined)).toBe(join(base, "named"));
	});

	it("has the temporary folders lie apart wherever its root is no cache's own", () => {
		process.env.PI_QUEST_WORKSPACES = join(base, "named");
		expect(tempsRoot()).toBe(cacheDir("quest-temp"));
	});

	describe("and the stores it keeps whole", () => {
		it("are a room's own where the caller names another", () => {
			process.env.PI_QUEST_WORKSPACES = join(base, "named");
			expect(scratchesKeptWhole(room)).toEqual([room]);
		});

		// Kept whole, the session's own root would be bound read-only last.
		it("are none where the caller names the room's own, as written or through a link", () => {
			process.env.PI_QUEST_WORKSPACES = room;
			expect(scratchesKeptWhole(room), "as written").toEqual([]);
			process.env.PI_QUEST_WORKSPACES = `${room}/`;
			expect(scratchesKeptWhole(room), "with a slash after").toEqual([]);
			process.env.PI_QUEST_WORKSPACES = join(room, "..", "quest-workspace");
			expect(scratchesKeptWhole(room), "by another spelling").toEqual([]);
			symlinkSync(room, join(base, "linked"));
			process.env.PI_QUEST_WORKSPACES = join(base, "linked");
			expect(scratchesKeptWhole(room), "through a link").toEqual([]);
		});

		// The cache's name lies in ground a fenced command writes: a link
		// planted there, followed, would have a later run bind whatever it
		// led to read-only over what its fence had emptied.
		it("are nothing where a link stands at a store's own name, wherever it leads", () => {
			const planted = join(base, "planted");
			mkdirSync(planted);
			rmSync(cacheDir("quest-workspace"), { recursive: true });
			symlinkSync(planted, cacheDir("quest-workspace"));
			expect(scratchesKeptWhole(room), "the cache's").toEqual([]);
			renameSync(room, join(base, "moved"));
			symlinkSync(planted, room);
			process.env.PI_QUEST_WORKSPACES = join(base, "named");
			expect(scratchesKeptWhole(room), "the room's").toEqual([]);
		});

		it("are nothing where no folder stands at a store's name", () => {
			rmSync(cacheDir("quest-workspace"), { recursive: true });
			expect(scratchesKeptWhole(room)).toEqual([]);
		});

		// Scratches made before a room named its store still lie in the
		// home's cache, which a run that named no store read as its root.
		it("are the cache folder's where the caller names none and the room's is read", () => {
			expect(scratchesKeptWhole(room)).toEqual([cacheDir("quest-workspace")]);
		});

		it("are the room's alone under a caller that named a store, the cache as before", () => {
			process.env.PI_QUEST_WORKSPACES = cacheDir("quest-workspace");
			expect(scratchesKeptWhole(room)).toEqual([room]);
		});
	});
});
