/**
 * Which folder a spawn made for a session: only the one its start
 * names under the room's trees, told by the session's own id, so a
 * folder of another shape, another session's or one lying elsewhere
 * is never read as it.
 */

import { join } from "node:path";
import { describe, expect, it } from "vitest";
import {
	laneMadeFor,
	roomLaneFor,
} from "../../../../lib/internal/room/lane.ts";
import { ROOM_BEFORE } from "../../../../lib/internal/room/layout-told-before.ts";

const ROOM = { ...ROOM_BEFORE, root: "/room" };
const SESSION = "01a28593-3178-728d-8d7b-8dfb74670931";
const OTHER = "01a28583-3177-7743-834e-8e41d2907047";
const HYPHA = "QEST-20261217-MMPFVF";

describe("the folder a spawn names for a session's lane", () => {
	it("is named for its hypha, the second its start was named and its name's end", () => {
		expect(roomLaneFor(HYPHA, SESSION, ROOM)).toBe(
			"/room/trees/mmpfvf-1217195545-74670931",
		);
	});

	it("is known again by the session it was made for, whatever hypha it was for", () => {
		expect(
			laneMadeFor(roomLaneFor(HYPHA, SESSION, ROOM), SESSION, ROOM),
			"the folder its own start names",
		).toBe(true);
		expect(
			laneMadeFor("/room/trees/other-1217195545-74670931", SESSION, ROOM),
			"one named for it under another hypha",
		).toBe(true);
	});

	it("is not one made for another session", () => {
		expect(
			laneMadeFor(roomLaneFor(HYPHA, OTHER, ROOM), SESSION, ROOM),
			"another session's lane",
		).toBe(false);
	});

	it.each([
		["a tree the work tool cut", "/room/trees/w-fix-the-thing"],
		["a snapshot", "/room/trees/s-d03e25fc08cc"],
		["a lane with no hypha's id", "/room/trees/1217195545-74670931"],
		["a folder within the lane", "/room/trees/mmpfvf-1217195545-74670931/src"],
		["the trees themselves", "/room/trees"],
		["one of that name elsewhere", "/home/mmpfvf-1217195545-74670931"],
		["one of that name deeper", "/room/trees/a/mmpfvf-1217195545-74670931"],
	])("is not %s", (what, folder) => {
		expect(laneMadeFor(folder, SESSION, ROOM), what).toBe(false);
	});

	it("is not a name a session with no time in its id would be given", () => {
		expect(
			laneMadeFor(join("/room/trees", "lane"), "", ROOM),
			"the name a start with no time in it is given",
		).toBe(false);
	});
});
