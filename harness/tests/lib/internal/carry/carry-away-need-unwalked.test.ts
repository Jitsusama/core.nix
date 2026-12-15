/**
 * A need is named with no walk of every remote branch its tree views
 * wherever a branch of origin's stands at its commit, or the branch
 * origin's own HEAD names holds it (lib/core/work/carry-unwalked.ts).
 * Asking git which of a tree's remote branches hold a commit walks
 * each one's history, and a tree cut from origin's trunk needs a
 * commit that trunk stands at or has moved past. Through real git.
 */

import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Exec } from "../../../../lib/core/exec/index.ts";
import { git } from "../../../support/git-fixture.ts";
import {
	cloneAt,
	commit,
	exec,
	folder,
	removeAll,
} from "./support/machines.ts";
import { roomCarries } from "./support/room-carry.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const { seated, mainMoved, branchMade, carried, twoRooms } = roomCarries(made);

/** `exec`, with the words of each git that asks which branches hold a commit kept. */
function hearing() {
	const walked: string[][] = [];
	const through: Exec = (command, args) => {
		if (args.some((word) => word.startsWith("--contains"))) {
			walked.push([...args]);
		}
		return exec(command, args);
	};
	return { walked, through };
}

describe("a carry names a need with no walk of every remote branch its tree views", () => {
	it("by a branch of origin's that stands at its commit", async () => {
		const { origin, room, base } = await twoRooms();
		const led = await seated(room, origin);
		await commit(led, "work.txt", "never pushed\n");
		const { walked, through } = hearing();

		const { tree: went } = await carried(room, led, false, through);

		expect(went?.needs).toEqual([{ commit: base, on: "origin/main" }]);
		expect(walked).toEqual([]);
	});

	it("by the branch origin's own HEAD names, where that has moved past its commit, though another's name sorts first", async () => {
		const { origin, room, base } = await twoRooms();
		const led = await cloneAt(origin, join(folder(made, "cloned"), "src"));
		await git(led, "checkout", "-q", "-b", "topic");
		await branchMade(origin, "alpha");
		await mainMoved(origin);
		await git(led, "fetch", "-q", "origin");
		await commit(led, "work.txt", "never pushed\n");
		const { walked, through } = hearing();

		const { tree: went } = await carried(room, led, false, through);

		expect(await git(led, "symbolic-ref", "refs/remotes/origin/HEAD")).toBe(
			"refs/remotes/origin/main",
		);
		expect(went?.needs).toEqual([{ commit: base, on: "origin/main" }]);
		expect(walked).toEqual([]);
	});

	it("by that branch though another of origin's stands at its commit and sorts first", async () => {
		const { origin, room, base } = await twoRooms();
		const led = await cloneAt(origin, join(folder(made, "cloned"), "src"));
		await git(led, "checkout", "-q", "-b", "topic");
		await git(led, "update-ref", "refs/remotes/origin/alpha", base);
		await commit(led, "work.txt", "never pushed\n");
		const { walked, through } = hearing();

		const { tree: went } = await carried(room, led, false, through);

		expect(went?.needs).toEqual([{ commit: base, on: "origin/main" }]);
		expect(walked).toEqual([]);
	});

	it("by the first by name of those standing at its commit where the branch origin's HEAD names lacks it", async () => {
		const { origin, room } = await twoRooms();
		const side = await branchMade(origin, "side");
		const led = await cloneAt(origin, join(folder(made, "cloned"), "src"));
		await git(led, "checkout", "-q", "-b", "topic", "origin/side");
		await git(led, "update-ref", "refs/remotes/origin/aside", side);
		await commit(led, "work.txt", "never pushed\n");
		const { walked, through } = hearing();

		const { tree: went } = await carried(room, led, false, through);

		expect(went?.needs).toEqual([{ commit: side, on: "origin/aside" }]);
		expect(walked).toEqual([]);
	});

	// What works in a tree may write the file origin's HEAD is kept in.
	it("by no word of origin's HEAD that is none of its views", async () => {
		const { origin, room, base } = await twoRooms();
		const led = await cloneAt(origin, join(folder(made, "cloned"), "src"));
		await git(led, "checkout", "-q", "-b", "topic");
		writeFileSync(
			join(led, ".git", "refs", "remotes", "origin", "HEAD"),
			"ref: refs/remotes/origin/main~0\n",
		);
		await commit(led, "work.txt", "never pushed\n");

		const { tree: went } = await carried(room, led, false);

		expect(went?.needs).toEqual([{ commit: base, on: "origin/main" }]);
	});

	it("and by a walk of them where origin says no HEAD and none of its branches stands there", async () => {
		const { origin, room, base } = await twoRooms();
		const led = await seated(room, origin);
		await branchMade(origin, "alpha");
		await mainMoved(origin);
		await git(led, "fetch", "-q", "origin", "alpha", "main");
		await commit(led, "work.txt", "never pushed\n");
		const { walked, through } = hearing();

		const { tree: went } = await carried(room, led, false, through);

		expect(went?.needs).toEqual([{ commit: base, on: "origin/alpha" }]);
		expect(walked.length, "gits that walked every branch").toBe(1);
	});
});
