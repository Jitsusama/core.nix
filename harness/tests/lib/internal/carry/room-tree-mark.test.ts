/**
 * The mark an arrival leaves in the folder of a tree it makes as that
 * folder's `src` in a room's shared trees, through real git: the
 * hypha it arrived for, as a cut on the room leaves one, so a settle
 * there later knows the tree as that hypha's and lets it go.
 */

import {
	cpSync,
	existsSync,
	mkdirSync,
	readFileSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { QUEST } from "./support/arriving.ts";
import { bareOrigin, folder, removeAll } from "./support/machines.ts";
import {
	arriveOn,
	carriedFrom,
	PLACE,
	returningTo,
	roomOf,
	type TestRoom,
} from "./support/room.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** The folder a carried tree's `src` lies in on `room`. */
const folderOn = (room: TestRoom) => join(room.trees, "app");

/** The mark in that folder. */
const markOn = (room: TestRoom) => join(folderOn(room), ".quest");

/** The mark another hypha's cut left. */
const ANOTHERS = "qest-20261107-other1";

/** How a refusal opens for the place a done file names on `room`. */
const placedOn = (room: TestRoom) =>
	`Its done file places it at ${join(room.home, ...PLACE)}`;

/** A room, and a tree carried to be its `app/src`. */
async function carriedToRoom() {
	const origin = await bareOrigin(made);
	const room = await roomOf(made, origin);
	const { from } = await carriedFrom(made, origin, PLACE);
	return { room, from };
}

describe("a tree an arrival makes as a folder's src on a room", () => {
	it("leaves its folder marked with the hypha it arrived for", async () => {
		const { room, from } = await carriedToRoom();

		const { whole, tree } = await arriveOn(made, room, from);

		expect(whole, "the arrival is whole").toBe(true);
		expect(tree).toMatchObject({ did: "cloned" });
		expect(tree, "nothing is said unmarked").not.toHaveProperty("unmarked");
		expect(
			readFileSync(markOn(room), "utf8"),
			"its id in small letters, on a line",
		).toBe(`${QUEST.toLowerCase()}\n`);
	});

	it("is put in a folder that bears its hypha's mark, which stays as it stood", async () => {
		const { room, from } = await carriedToRoom();
		mkdirSync(folderOn(room));
		writeFileSync(markOn(room), `${QUEST}\n`);

		const { whole, tree } = await arriveOn(made, room, from);

		expect(whole, "the arrival is whole").toBe(true);
		expect(tree).toMatchObject({ did: "cloned" });
		expect(tree, "nothing is said unmarked").not.toHaveProperty("unmarked");
		expect(readFileSync(markOn(room), "utf8")).toBe(`${QUEST}\n`);
	});

	it("comes back to the folder its first arrival marked", async () => {
		const { room, records, from } = await returningTo(made);

		const { whole, tree } = await arriveOn(made, room, from, { records });

		expect(whole, "the arrival is whole").toBe(true);
		expect(tree).toMatchObject({ did: "cloned" });
		expect(tree, "its earlier tree is kept aside").toHaveProperty("earlier");
		expect(readFileSync(markOn(room), "utf8")).toBe(`${QUEST.toLowerCase()}\n`);
	});

	it("is refused a folder whose mark names another hypha, which stays as it was", async () => {
		const { room, from } = await carriedToRoom();
		mkdirSync(folderOn(room));
		writeFileSync(markOn(room), `${ANOTHERS}\n`);

		const { whole, why } = await arriveOn(made, room, from);

		expect(whole, "the arrival isn't whole").toBe(false);
		expect(why).toBe(
			`${placedOn(room)}, in a folder marked as ${ANOTHERS}'s, not the hypha this carry is of, so it isn't put there.`,
		);
		expect(
			existsSync(join(folderOn(room), "src")),
			"no tree is put there",
		).toBe(false);
		expect(readFileSync(markOn(room), "utf8")).toBe(`${ANOTHERS}\n`);
	});

	it("is refused a folder whose mark is a link, and writes nowhere it leads", async () => {
		const { room, from } = await carriedToRoom();
		const elsewhere = join(folder(made, "elsewhere"), "led-to");
		mkdirSync(folderOn(room));
		symlinkSync(elsewhere, markOn(room));

		const { whole, why } = await arriveOn(made, room, from);

		expect(whole, "the arrival isn't whole").toBe(false);
		expect(why).toBe(
			`${placedOn(room)}, in a folder whose .quest is no file of its own, which says nothing of whose the folder is, so it isn't put there.`,
		);
		expect(existsSync(elsewhere), "nothing is written where it leads").toBe(
			false,
		);
	});

	it("is not put under another's mark that came while it was made", async () => {
		const { room, from } = await carriedToRoom();

		const { whole, why } = await arriveOn(made, room, from, {
			// As the carried bundle is taken, which is after its place was judged.
			before: (args) => {
				if (!args.some((arg) => arg.startsWith(from))) return;
				mkdirSync(folderOn(room), { recursive: true });
				writeFileSync(markOn(room), `${ANOTHERS}\n`);
			},
		});

		expect(whole, "the arrival isn't whole").toBe(false);
		expect(why).toBe(
			`${placedOn(room)}, in a folder marked as ${ANOTHERS}'s, not the hypha this carry is of, so it isn't put there.`,
		);
		expect(
			existsSync(join(folderOn(room), "src")),
			"no tree is put there",
		).toBe(false);
		expect(readFileSync(markOn(room), "utf8")).toBe(`${ANOTHERS}\n`);
	});

	it("leaves no mark where its handover lies in no hypha's scratch", async () => {
		const { room, from } = await carriedToRoom();
		const astray = join(folder(made, "astray"), "no-hypha", "handover", "desk");
		cpSync(from, astray, { recursive: true });

		const { whole, tree } = await arriveOn(made, room, astray);

		expect(whole, "the arrival is whole").toBe(true);
		expect(tree).toMatchObject({ did: "cloned" });
		expect(existsSync(markOn(room)), "no mark is written").toBe(false);
	});
});

describe("a tree an arrival makes right in a room's shared trees", () => {
	// One named as a folder's tree is, too: the trees are no folder of its own.
	it.each(["app", "src"])(
		"is given no mark, in the trees or in itself, named %s",
		async (name) => {
			const origin = await bareOrigin(made);
			const room = await roomOf(made, origin);
			const { from } = await carriedFrom(made, origin, [
				"world",
				"trees",
				name,
			]);

			const { whole, tree } = await arriveOn(made, room, from);

			expect(whole, "the arrival is whole").toBe(true);
			expect(tree).toMatchObject({ did: "cloned" });
			expect(tree, "nothing is said unmarked").not.toHaveProperty("unmarked");
			expect(existsSync(join(room.trees, ".quest")), "none in the trees").toBe(
				false,
			);
			expect(
				existsSync(join(room.trees, name, ".quest")),
				"and none in the tree",
			).toBe(false);
		},
	);
});
