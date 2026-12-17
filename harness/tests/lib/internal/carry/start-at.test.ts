/**
 * Whether a path a carry takes is the checkout its session was
 * started in (start-placed.ts), where a fenced command can turn that
 * checkout's folder into a link between two looks: the carry's own
 * git is started in a path read as some other tree, so the name
 * decides before anything is followed.
 */

import { describe, expect, it, vi } from "vitest";
import { startAt } from "../../../../lib/internal/carry/start-placed.ts";

// A folder that leads somewhere else each time it is followed, as one
// a fenced command swaps for a link and back does.
let looks = 0;
vi.mock("../../../../lib/internal/carry/held-once.ts", async (original) => ({
	...(await original<
		typeof import("../../../../lib/internal/carry/held-once.ts")
	>()),
	folderAt: (path: string) => `${path}@${looks++}`,
}));

describe("whether a path is the checkout its session was started in", () => {
	it("tells it by its name, whatever the folder leads to between two looks", () => {
		const start = { folder: "/home/kestrel/projects/app", place: "/trees/app" };

		expect(startAt("/home/kestrel/projects/app", start)).toBe(start);
	});

	it("answers nothing for another path, or where no start goes", () => {
		const start = { folder: "/home/kestrel/projects/app", place: "/trees/app" };

		expect([
			startAt("/home/kestrel/projects/lib", start),
			startAt("/home/kestrel/projects/app", undefined),
		]).toEqual([undefined, undefined]);
	});
});
