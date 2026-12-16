/**
 * A host's own sweep paces its takes, five a run with two seconds
 * between, only where no sweeper outside the hosts has said it starts
 * on the machine.
 */

import { mkdtempSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { hostPaced } from "../../../extensions/work-integration/host-paced.ts";
import {
	markSweeperHere,
	SWEEPER_HERE_STANDS_MS,
} from "../../../lib/core/work/sweep-rest.ts";

let root: string;
let lock: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "host-paced-"));
	lock = join(root, "sweep.lock");
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

const NOW = Date.parse("2026-12-16T07:00:00.000Z");

describe("a host's own sweep", () => {
	it("paces five takes a run, two seconds apart, where no sweeper outside starts", async () => {
		const waited: number[] = [];

		const paced = hostPaced(lock, NOW, async (ms) => {
			waited.push(ms);
		});
		await paced.betweenIdleTakes?.();

		expect(paced.pacedTakes).toBe(5);
		expect(waited).toEqual([2000]);
	});

	it("stays as it was where a sweeper outside has said it starts, whatever that loads", () => {
		// One that loads none of this host's providers still paces its
		// own takes on this machine.
		markSweeperHere(lock, NOW - 60 * 1000, ["another-provider"]);

		expect(hostPaced(lock, NOW)).toEqual({});
	});

	it.each([
		["won't read", NOW - 60 * 1000],
		["is dated a moment ahead", NOW + 5 * 1000],
	])("stays as it was where a sweeper's word %s", (_how, written) => {
		// Half written, or stamped by a clock a moment on: a sweeper's all
		// the same, never a reason for a host to take on its work.
		writeFileSync(`${lock}.sweeper`, '{"loads": ["git-wor');
		utimesSync(`${lock}.sweeper`, new Date(written), new Date(written));

		expect(hostPaced(lock, NOW)).toEqual({});
	});

	it("paces again once a sweeper's word is over a week old", () => {
		markSweeperHere(lock, NOW - SWEEPER_HERE_STANDS_MS - 1000, [
			"git-worktree",
		]);

		expect(hostPaced(lock, NOW).pacedTakes).toBe(5);
	});
});
