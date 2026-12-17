/**
 * The folders a start names on a cloud room lie where the room's
 * layout puts them: a repository's checkout under its checkouts, a
 * lane's own folder under its trees, and a folder under its root named
 * as it is. The layout is a config's to tell, so each is judged on one
 * the cases tell themselves.
 */

import { describe, expect, it } from "vitest";
import {
	folderFor,
	roomFolderFor,
} from "../../../../extensions/quest-workflow/verbs/spawn-held.ts";
import { roomLaneFor } from "../../../../lib/internal/room/lane.ts";
import type { RoomLayout } from "../../../../lib/internal/room/layout.ts";
import { ROOM_BEFORE } from "../../../../lib/internal/room/layout-told-before.ts";

const ATOLL: RoomLayout = {
	root: "/srv/atoll",
	store: "reef.git",
	repositories: [],
};

const HOME = "/home/someone";

/** No folder holds a `.git` file: none is a tree of another checkout. */
const plain = () => undefined;

describe("the folders a start names on a room laid out as its config tells", () => {
	it("names a repository's checkout under the room's checkouts", () => {
		expect(roomFolderFor(`${HOME}/src/skiff`, HOME, plain, ATOLL)).toBe(
			"/srv/atoll/src/skiff",
		);
	});

	it("names a lane's own folder under the room's trees", () => {
		expect(roomLaneFor("", "", ATOLL)).toBe("/srv/atoll/trees/lane");
	});

	it("names the room's root and a folder under it as they are, from any machine", () => {
		expect(folderFor("/srv/atoll", HOME, false, ATOLL)).toBe("/srv/atoll");
		expect(folderFor("/srv/atoll/src/skiff", HOME, false, ATOLL)).toBe(
			"/srv/atoll/src/skiff",
		);
	});

	it("names no folder that only opens as the root does, nor one above it", () => {
		expect(folderFor("/srv/atolls", HOME, false, ATOLL)).toBeUndefined();
		expect(folderFor("/srv", HOME, false, ATOLL)).toBeUndefined();
	});

	// A start must not take the root the package held before beside the
	// one its config tells.
	it("names no folder under the root held before a config could tell one", () => {
		const before = `${ROOM_BEFORE.root}/src/skiff`;
		expect(folderFor(before, HOME, false, ATOLL)).toBeUndefined();
		expect(folderFor(before, HOME, false, ROOM_BEFORE)).toBe(before);
	});
});
