/**
 * How a machine is asked to sync the one disk a folder lies on
 * (lib/internal/carry/disk-synced.ts), by a `sync` the cases stand in
 * for: what it is asked, and what is answered where it can't be.
 */

import { describe, expect, it } from "vitest";
import { diskSynced } from "../../../../lib/internal/carry/disk-synced.ts";

describe("the disk a folder lies on, synced whole", () => {
	it("is asked of the system's sync, by the folder and no other", () => {
		const asked: unknown[] = [];
		const run = (command: string, words: readonly string[]) => {
			asked.push([command, ...words]);
		};

		expect(diskSynced("/scratch/Q-ONE", "linux", run)).toBeUndefined();
		expect(asked).toEqual([["sync", "-f", "--", "/scratch/Q-ONE"]]);
	});

	it("answers why where the system's sync isn't there or refuses", () => {
		const gone = () => {
			throw Object.assign(new Error("spawnSync sync ENOENT"), {
				code: "ENOENT",
			});
		};
		const refuses = () => {
			throw new Error("Command failed: sync -f -- /scratch/Q-ONE");
		};

		expect([
			diskSynced("/scratch/Q-ONE", "linux", gone),
			diskSynced("/scratch/Q-ONE", "linux", refuses),
		]).toEqual(["ENOENT", "Command failed: sync -f -- /scratch/Q-ONE"]);
	});

	it("is asked of no system but Linux, whose sync takes one disk", () => {
		let asked = 0;
		const run = () => {
			asked += 1;
		};

		expect([diskSynced("/scratch/Q-ONE", "darwin", run), asked]).toEqual([
			"this system syncs no one disk by itself",
			0,
		]);
	});
});
