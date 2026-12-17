/**
 * The top of a tree an arrival makes in a room's shared trees, through
 * real git: laid so another account may stand in it and reads nothing
 * of what it holds, since the node's account must stand in a session's
 * folder to start it again.
 */

import { chmodSync, mkdirSync, statSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { bareOrigin, removeAll } from "./support/machines.ts";
import { arriveOn, carriedFrom, PLACE, roomOf } from "./support/room.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** What each account may do with the folder at `path`, its set bits too. */
const modeOf = (path: string) => statSync(path).mode & 0o7777;

/** A room, and a tree carried to lie at `place` within its home. */
async function carriedTo(place: readonly string[]) {
	const origin = await bareOrigin(made);
	const room = await roomOf(made, origin);
	const { from } = await carriedFrom(made, origin, [...place]);
	return { room, from };
}

describe("the top of a tree an arrival makes on a room", () => {
	it("is a folder another account may enter and lists nothing to it, where it made the folder for its src", async () => {
		const { room, from } = await carriedTo(PLACE);

		const { whole, tree } = await arriveOn(made, room, from);

		expect(whole, "the arrival is whole").toBe(true);
		expect(tree, "nothing is said shut").not.toHaveProperty("topShut");
		expect(modeOf(join(room.trees, "app")).toString(8)).toBe("711");
		expect(
			modeOf(join(room.trees, "app", "src")),
			"nothing under the top changes: its src is as it was made",
		).toBe(0o777 & ~process.umask());
	});

	it.each([
		["only its owner could enter", 0o700, "711"],
		["others could read too", 0o755, "755"],
		["it kept a bit of its own", 0o1700, "1711"],
	])(
		"gains only the entering it lacked, where the folder stood and %s",
		async (_what, stood, laid) => {
			const { room, from } = await carriedTo(PLACE);
			mkdirSync(join(room.trees, "app"));
			chmodSync(join(room.trees, "app"), stood);

			const { whole } = await arriveOn(made, room, from);

			expect(whole, "the arrival is whole").toBe(true);
			expect(modeOf(join(room.trees, "app")).toString(8)).toBe(laid);
		},
	);

	it("is the tree itself, laid the same, where it lies right in the shared trees", async () => {
		const { room, from } = await carriedTo(PLACE.slice(0, -1));

		const { whole } = await arriveOn(made, room, from);

		expect(whole, "the arrival is whole").toBe(true);
		expect(modeOf(join(room.trees, "app")).toString(8)).toBe("711");
	});
});
