/**
 * A change a carry brings is kept only where its mark is: one kept
 * with no mark would be read as put up by this machine's own tool,
 * and said to the person by the title its host gives.
 */

import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { keepArrivedProposed } from "../../../../lib/internal/carry/proposed-along.ts";
import {
	keptProposed,
	ownChangesBeside,
} from "../../../../lib/mesh/looks/own-changes.ts";
import { QUEST, SESSION } from "./support/arriving.ts";
import { folder, removeAll } from "./support/machines.ts";

// A mark that is never written and never there, as on a disk that
// fills between the two writes.
vi.mock("../../../../lib/mesh/looks/carried.ts", async (original) => ({
	...(await original<typeof import("../../../../lib/mesh/looks/carried.ts")>()),
	keepCarried: () => false,
	carriedOf: () => undefined,
}));

const made: string[] = [];
afterEach(() => removeAll(made));

const CHANGE = "https://github.com/kestrel/harbour/pull/1";

describe("a change a carry brings whose mark can't be written", () => {
	it("is not kept where it lands, and its session is told why", () => {
		const looks = join(folder(made, "state"), "looks");
		const record = ownChangesBeside(looks);
		const left: string[] = [];

		keepArrivedProposed(
			{
				session: SESSION,
				quest: QUEST,
				cwd: "src/app",
				trees: [],
				proposed: { quest: [{ url: CHANGE }], session: [CHANGE] },
			},
			{
				scratch: join(folder(made, "workspaces"), QUEST),
				looksInto: looks,
				wantsLeft: (why: string) => {
					left.push(why);
				},
			},
		);

		expect(keptProposed(record, [QUEST, SESSION])).toEqual([]);
		expect(left).toHaveLength(1);
		expect(left[0]).toMatch(
			/0 and 0 are kept here; 2 are not: 2 couldn't be written \(the mark of its carry couldn't be written\)\./,
		);
	});
});
