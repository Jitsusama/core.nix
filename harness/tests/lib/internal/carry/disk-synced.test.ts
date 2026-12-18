/**
 * How a machine is asked to sync the one disk a folder lies on
 * (lib/internal/carry/disk-synced.ts): what its `sync` is asked, what
 * is answered where it fails or the system has none, and the system's
 * own run once for real.
 */

import { afterEach, describe, expect, it } from "vitest";
import { diskSynced } from "../../../../lib/internal/carry/disk-synced.ts";
import { folder, removeAll } from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

describe("the disk a folder lies on, synced whole", () => {
	it("is asked of the system's sync, by the folder and no other", () => {
		const asked: unknown[] = [];
		const run = (command: string, words: readonly string[]) => {
			asked.push([command, ...words]);
		};

		const synced = diskSynced("linux", run)?.("/scratch/Q-ONE");

		expect([synced, asked]).toEqual([
			true,
			[["sync", "-f", "--", "/scratch/Q-ONE"]],
		]);
	});

	it("answers that it isn't where the system's sync isn't there or fails", () => {
		const gone = () => {
			throw Object.assign(new Error("spawnSync sync ENOENT"), {
				code: "ENOENT",
			});
		};
		const fails = () => {
			throw new Error("Command failed: sync -f -- /scratch/Q-ONE");
		};

		expect([
			diskSynced("linux", gone)?.("/scratch/Q-ONE"),
			diskSynced("linux", fails)?.("/scratch/Q-ONE"),
		]).toEqual([false, false]);
	});

	it("has no way on a system but Linux, whose sync alone takes one disk", () => {
		expect(diskSynced("darwin")).toBeUndefined();
	});

	it.skipIf(process.platform !== "linux")(
		"is synced by this system's own sync, and isn't where no folder stands",
		() => {
			const here = folder(made, "synced");

			expect([diskSynced()?.(here), diskSynced()?.(`${here}/none`)]).toEqual([
				true,
				false,
			]);
		},
	);
});
