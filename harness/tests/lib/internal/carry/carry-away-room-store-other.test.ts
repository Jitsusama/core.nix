/**
 * A carry away from a cloud room asks the room's store nothing of a
 * tree of another repository (lib/internal/carry/carry-away.ts,
 * lib/internal/carry/room-store.ts). The store is one repository's,
 * and a carry asked it what it held of every tree's commits: of a
 * tree of another repository it holds none, and saying so of each
 * remote branch that tree views took minutes. Through real git: a
 * store of one origin, and a tree of another seated beside its trees.
 */

import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Exec } from "../../../../lib/core/exec/index.ts";
import { git } from "../../../support/git-fixture.ts";
import {
	bareOrigin,
	cloneAt,
	commit,
	exec,
	removeAll,
} from "./support/machines.ts";
import type { TestRoom } from "./support/room.ts";
import { roomCarries } from "./support/room-carry.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const { seated, pushed, carried, twoRooms } = roomCarries(made);

/** A tree of an origin the room's store names no remote at, a commit past its main. */
async function ofAnother(room: TestRoom) {
	const other = await bareOrigin(made);
	const led = await cloneAt(other, join(room.trees, "other", "src"));
	const base = await git(led, "rev-parse", "HEAD");
	await git(led, "checkout", "-q", "-b", "topic");
	const head = await commit(led, "work.txt", "never pushed\n");
	return { led, base, head };
}

/** `exec`, with the words of each git that names `store` as its repository kept. */
function hearing(store: string) {
	const asked: string[][] = [];
	const through: Exec = (command, args) => {
		if (args.includes(`--git-dir=${store}`)) asked.push([...args]);
		return exec(command, args);
	};
	return { asked, through };
}

describe("a carry away from a room whose store's settings can't be read", () => {
	// Such a tree leaves out only what the store's own branch holds, so
	// with no store named it would leave as its whole history.
	it("still names the store to a tree that views no remote's branch", async () => {
		const { origin, room, base } = await twoRooms();
		const led = await seated(room, origin);
		await git(led, "update-ref", "-d", "refs/remotes/origin/main");
		await commit(led, "work.txt", "never pushed\n");
		const unread: Exec = (command, args) =>
			args[0] === "config" && args.includes("--list")
				? Promise.resolve({ code: 128, stdout: "", stderr: "fatal: unread" })
				: exec(command, args);

		const { tree: went } = await carried(room, led, true, unread);

		expect(went?.needs).toEqual([{ commit: base, on: "origin/main" }]);
	});
});

describe("a carry away from a room, of a tree of another repository than its store's", () => {
	it("asks the store of none of that tree's commits", async () => {
		const { room } = await twoRooms();
		const { led } = await ofAnother(room);
		const { asked, through } = hearing(room.store);

		await carried(room, led, true, through);

		expect(asked).toEqual([]);
	});

	it("names what its bundle needs as a machine that is no room does", async () => {
		const { room } = await twoRooms();
		const { led, base, head } = await ofAnother(room);

		const { tree } = await carried(room, led);
		const { tree: plain } = await carried(room, led, false);

		expect(tree?.head).toBe(head);
		expect(tree?.needs).toEqual([{ commit: base, on: "origin/main" }]);
		expect(tree?.needs).toEqual(plain?.needs);
	});

	it("still asks the store of a tree whose origin it names a remote at", async () => {
		const { origin, room } = await twoRooms();
		const led = await seated(room, origin);
		await pushed(led);
		const { asked, through } = hearing(room.store);

		await carried(room, led, true, through);

		expect(asked.length, "gits that named the store").toBeGreaterThan(0);
	});
});
