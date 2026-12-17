/**
 * A cloud machine's layout is told by its home folder's own config,
 * since the package holds no place's folders. What reads it decides
 * where trees go and which repositories pi's git runs in, so only a
 * root, a bare repository's name and folders under the root are taken,
 * each of plain parts, and anything else leaves the key unread.
 */

import { describe, expect, it } from "vitest";
import type { ConfigLoadResult } from "../../../../lib/internal/config/loader.ts";
import {
	settledRoom,
	whyNoRoom,
} from "../../../../lib/internal/workplace/room.ts";

/** A config whose `workplace` section tells `room`. */
function telling(room: unknown): ConfigLoadResult {
	const sections = { workplace: { room } };
	return {
		ok: true,
		path: "/home/someone/config.json",
		config: { version: 1, sections },
	};
}

const TOLD = { root: "/atoll", store: "reef.git" };

describe("the layout a machine's config tells for its cloud machines", () => {
	it("is its root, its bare repository and the further folders, each as its parts", () => {
		expect(
			settledRoom(
				telling({ ...TOLD, repositories: ["home/basin/git", "holm"] }),
			),
		).toEqual({
			value: {
				root: "/atoll",
				store: "reef.git",
				repositories: [["home", "basin", "git"], ["holm"]],
			},
		});
	});

	it("has no further folders where it tells none, and a root of several parts", () => {
		expect(settledRoom(telling({ root: "/srv/atoll", store: "reef" }))).toEqual(
			{ value: { root: "/srv/atoll", store: "reef", repositories: [] } },
		);
	});

	it("is none where the config tells none", () => {
		expect(settledRoom(telling(undefined))).toEqual({});
		expect(
			settledRoom({
				ok: true,
				path: "/home/someone/config.json",
				config: { version: 1, sections: {} },
			}),
		).toEqual({});
	});

	it("is unread where the config didn't load", () => {
		expect(
			settledRoom({
				ok: false,
				path: "/home/someone/config.json",
				how: "parse",
				error: "not JSON",
			}),
		).toEqual({ unread: "config" });
	});

	// A root that isn't plain could name any folder on the machine by
	// its dot parts, or none at all.
	it.each([
		["no root", { store: "reef.git" }],
		["a root that isn't absolute", { ...TOLD, root: "atoll" }],
		["the disk's own root", { ...TOLD, root: "/" }],
		["a root ending in a slash", { ...TOLD, root: "/atoll/" }],
		["a root with an empty part", { ...TOLD, root: "/srv//atoll" }],
		["a root that climbs", { ...TOLD, root: "/atoll/../home" }],
		["a root with a dot part", { ...TOLD, root: "/atoll/." }],
		["a root with a space", { ...TOLD, root: "/the atoll" }],
		["a root of seventeen parts", { ...TOLD, root: "/a".repeat(17) }],
		["a root that is a list", { ...TOLD, root: ["/atoll"] }],
	])("is unread with %s", (_, room) => {
		expect(settledRoom(telling(room))).toEqual({ unread: "shape" });
	});

	// The store marks a machine as a cloud one beside the trees folder,
	// so it is one name under the root, and neither of the package's own.
	it.each([
		["no store", { root: "/atoll" }],
		["a store that is a path", { ...TOLD, store: "home/reef.git" }],
		["a store that climbs", { ...TOLD, store: ".." }],
		["a store named as the trees folder", { ...TOLD, store: "trees" }],
		["a store named as the checkouts folder", { ...TOLD, store: "src" }],
		["an empty store", { ...TOLD, store: "" }],
	])("is unread with %s", (_, room) => {
		expect(settledRoom(telling(room))).toEqual({ unread: "shape" });
	});

	// A further folder is one pi's git runs in outside the sandbox, so
	// none leaves the root and none is the bare repository itself.
	it.each([
		["an absolute folder", ["/home/basin/git"]],
		["a folder that climbs", ["../basin"]],
		["a folder climbing from within", ["home/../../basin"]],
		["a folder ending in a slash", ["home/basin/"]],
		["a folder in the store", ["reef.git/modules"]],
		["the store itself", ["reef.git"]],
		["a folder that isn't a word", [7]],
		["nine folders", ["a", "b", "c", "d", "e", "f", "g", "h", "i"]],
		["folders that are no list", "home/basin/git"],
	])("is unread with %s", (_, repositories) => {
		expect(settledRoom(telling({ ...TOLD, repositories }))).toEqual({
			unread: "shape",
		});
	});

	// The opening of each cloud machine's name tells one from afar, so
	// it is whole to its hyphen: a bare word would take in every
	// machine whose name merely opens with it.
	it("is the opening of each cloud machine's name too, where the config tells one", () => {
		expect(settledRoom(telling({ ...TOLD, machines: "skiff-room-" }))).toEqual({
			value: {
				root: "/atoll",
				store: "reef.git",
				repositories: [],
				machines: "skiff-room-",
			},
		});
	});

	it.each([
		["one with no hyphen at its end", "skiff"],
		["a hyphen alone", "-"],
		["one that opens with a hyphen", "-skiff-"],
		["capitals", "Skiff-"],
		["a dot", "skiff.room-"],
		["nothing in it", ""],
		["65 characters", `${"a".repeat(64)}-`],
		["a list", ["skiff-"]],
		["a number", 7],
	])("is unread with an opening that is %s", (_, machines) => {
		expect(settledRoom(telling({ ...TOLD, machines }))).toEqual({
			unread: "shape",
		});
	});

	// A carry lays a tree in the folder the path's first part names, so
	// the path is two parts or more, none hidden: one part would name
	// home itself, and a hidden folder holds settings.
	it("is the path under each home by which the trees are reached too, where the config tells one", () => {
		expect(settledRoom(telling({ ...TOLD, link: "shoal/trees" }))).toEqual({
			value: {
				root: "/atoll",
				store: "reef.git",
				repositories: [],
				link: ["shoal", "trees"],
			},
		});
	});

	it.each([
		["one part alone", "trees"],
		["one with a hidden part", ".config/trees"],
		["one with a hidden part further in", "shoal/.trees"],
		["one that climbs", "shoal/../trees"],
		["an absolute path", "/shoal/trees"],
		["one with a slash at its end", "shoal/trees/"],
		["nothing in it", ""],
		["a list", ["shoal", "trees"]],
		["a number", 7],
	])("is unread with a path from a home that is %s", (_, link) => {
		expect(settledRoom(telling({ ...TOLD, link }))).toEqual({
			unread: "shape",
		});
	});

	it.each([
		["a word", "/atoll"],
		["a list", [TOLD]],
		["nothing", null],
		["a number", 7],
	])("is unread where it is %s and no set", (_, room) => {
		expect(settledRoom(telling(room))).toEqual({ unread: "shape" });
	});

	it("is unread with a key it doesn't know, or the key spelt another way", () => {
		expect(settledRoom(telling({ ...TOLD, trees: "/atoll/trees" }))).toEqual({
			unread: "shape",
		});
		expect(
			settledRoom({
				ok: true,
				path: "/home/someone/config.json",
				config: { version: 1, sections: { workplace: { Room: TOLD } } },
			}),
		).toEqual({ unread: "shape" });
	});

	it("says the shape that would be read where it isn't in one", () => {
		const why = whyNoRoom("shape");
		expect(why).toContain("room, spelt so, is a set holding root");
		expect(why).toContain("store, one such part that is neither src nor trees");
		expect(why).toContain("none opening with the store");
		expect(why).toContain(
			"at most machines, the opening every cloud machine's name has, of 2 to 64 lower-case letters, digits and hyphens, a letter or digit first and a hyphen last",
		);
		expect(why).toContain(
			"at most link, the path under each home folder by which the trees are reached, of 2 to 16 such parts, none opening with a dot, with no slash at either end",
		);
	});
});
