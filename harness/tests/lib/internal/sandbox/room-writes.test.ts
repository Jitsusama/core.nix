/**
 * Which paths on a cloud room a sandboxed command there writes: those
 * in a folder whose repositories pi's git accepts, the package's own
 * two and the further ones the room's layout tells. A program a
 * repository's setting names in one is such a command's to write, so
 * git is kept from running it.
 */

import { describe, expect, it } from "vitest";
import { roomWrites } from "../../../../lib/internal/sandbox/tree-git.ts";
import { roomAt } from "../../../support/room-disk.ts";

const ROOM = roomAt("/atoll");

describe("the paths on a room a sandboxed command there writes", () => {
	it.each([
		["/atoll/src/skiff/hook", "under the room's checkouts"],
		["/atoll/trees/lane/src/hook", "under the room's trees"],
		["/atoll/home/basin/git/hook", "under a further folder the layout tells"],
		["/atoll/home/basin/trees/t/hook", "under another it tells"],
	])("are %s, %s", (path) => {
		expect(roomWrites(path, ROOM), path).toBe(true);
	});

	it.each([
		["/atoll/home/basin/scratch/hook", "beside the told folders"],
		["/atoll/reef.git/hooks/hook", "in the bare repository"],
		["/atoll/runs/hook", "elsewhere under the root"],
		["/usr/bin/hook", "off the room"],
		["home/basin/git/hook", "not named whole"],
	])("are not %s, %s", (path) => {
		expect(roomWrites(path, ROOM), path).toBe(false);
	});

	it("are none of a further folder a layout doesn't tell", () => {
		const bare = { ...ROOM, repositories: [] };
		expect(
			roomWrites("/atoll/home/basin/git/hook", bare),
			"untold, so not a sandboxed command's by this rule",
		).toBe(false);
	});
});
