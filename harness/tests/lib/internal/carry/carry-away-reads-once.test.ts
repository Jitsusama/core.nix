/**
 * A carry reads what a tree holds uncommitted once, where it patches
 * it (lib/internal/carry/changes.ts). The bundle of its commits names
 * no file, so bundling asks git for no status: on a tree of 635 MB of
 * index that one ask took 3.6 s of a carry's 29.5 s (15 Dec 2026).
 * Through real git.
 */

import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Exec } from "../../../../lib/core/exec/index.ts";
import { commit, exec, removeAll } from "./support/machines.ts";
import { roomCarries } from "./support/room-carry.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const { seated, carried, twoRooms } = roomCarries(made);

describe("a carry of a tree with commits and changes of its own", () => {
	it("asks git for the tree's status never, its changes being patched", async () => {
		const { origin, room } = await twoRooms();
		const led = await seated(room, origin);
		await commit(led, "work.txt", "never pushed\n");
		writeFileSync(join(led, "loose.txt"), "never committed\n");
		const asked: string[][] = [];
		const through: Exec = (command, args) => {
			if (args.includes("status")) asked.push([...args]);
			return exec(command, args);
		};

		const { tree: went } = await carried(room, led, false, through);

		expect(went?.bundle, "its commit went in a bundle").toBeDefined();
		expect(went?.patch, "its loose file went in a patch").toBeDefined();
		expect(asked).toEqual([]);
	});
});
