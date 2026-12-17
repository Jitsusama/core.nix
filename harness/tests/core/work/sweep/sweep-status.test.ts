/**
 * What a sweep asks git's status of. On 25 November each hourly sweep
 * asked it of every worktree beside the ones it judged, about 2,000
 * across core.nix, the harness and World, eight at once, while Joel's
 * browser waited up to 11 s on the file system's commits.
 */

import { existsSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Exec } from "../../../../lib/core/exec/index.ts";
import { sweepEndedTrees } from "../../../../lib/core/work/sweep.ts";
import { git } from "../../../support/git-fixture.ts";
import { leftAlone, IDLE as SNAPSHOT_IDLE } from "../support/idle-snapshot.ts";
import {
	pushedAndLeft,
	sweepWhileOpen,
	IDLE as WORKTREE_IDLE,
} from "../support/idle-worktree.ts";
import { monitorWatch } from "../support/monitor-off.ts";
import {
	disposeAll,
	exec,
	leftWithWork,
	machine,
	RUNNING,
	setUp,
} from "../support/sweep-live.ts";

afterEach(disposeAll);

/** An exec that notes which trees git's status was asked of, and how many at once. */
function watching() {
	const asked: string[] = [];
	let running = 0;
	let most = 0;
	const watched: Exec = async (command, args) => {
		if (command !== "git" || !args.includes("status")) {
			return await exec(command, args);
		}
		asked.push(args[args.indexOf("-C") + 1] ?? "");
		running += 1;
		most = Math.max(most, running);
		try {
			// Held a moment, so statuses allowed to run at once overlap and
			// `most` sees it; without it three quick ones might never meet.
			await new Promise((done) => setTimeout(done, 20));
			return await exec(command, args);
		} finally {
			running -= 1;
		}
	};
	return { asked, most: () => most, watched };
}

describe("what a sweep asks git's status of", () => {
	it("asks only the trees it could take, one at a time", async () => {
		const { main, memory, lockPath, state, cut } = await setUp();
		// One after another: worktrees added at once race on the
		// repository's own locks.
		const ended: string[] = [];
		for (const key of ["one", "two", "three"]) {
			ended.push(await cut(key, ["-b", key, "@", "main"]));
		}
		const live = await cut("live", ["-b", "live", "@", "main"], [RUNNING]);
		const unrecorded = join(state, "someone-elses");
		await git(main, "worktree", "add", "-q", "-b", "theirs", unrecorded);
		const { asked, most, watched } = watching();

		await sweepEndedTrees({
			exec: watched,
			memory,
			claims: [],
			lockPath,
			facts: machine,
		});

		const trees = new Set([...ended, live, unrecorded, main]);
		const surveyed = asked.filter((path) => trees.has(path));
		expect(
			[...new Set(surveyed)].sort(),
			"the trees asked their status",
		).toEqual([...ended].sort());
		expect(most(), "how many statuses ran at once").toBe(1);
	});

	it("turns git's file monitor off at every read of a tree's index, the idle rules' and the paced take's included", async () => {
		// Where a repository sets the monitor on, any read of an index
		// that bears its mark asks the daemon and starts one a tree, which
		// never exits. The guard on pi's git turns it off too; a read says
		// so itself, as the listing's does.
		const setup = await setUp();
		const ended = await setup.cut("ended", ["-b", "ended", "@", "main"]);
		const pinned = await leftAlone(setup, "left", SNAPSHOT_IDLE);
		const pushed = await pushedAndLeft(setup, "pushed", WORKTREE_IDLE);
		const worked = await leftWithWork(setup.cut, "left-with-work");
		const { read, leftOn, watched } = monitorWatch(exec);

		const outcome = await sweepWhileOpen(setup, {
			exec: watched,
			betweenIdleTakes: async () => {},
		});

		expect(
			outcome.taken.map((tree) => tree.path).sort(),
			"the trees taken, the one put aside among them",
		).toEqual([ended, pinned.tree, pushed.tree, worked].sort());
		const by = (command: string) =>
			new Set(
				read.filter((one) => one.command === command).map((one) => one.tree),
			);
		expect(
			[ended, pinned.tree, pushed.tree, worked].filter(
				(tree) => !by("status").has(tree),
			),
			"the trees whose status wasn't asked",
		).toEqual([]);
		// Staged where it was moved to, a name beside its own.
		expect(
			[...by("add")].map((tree) => tree.replace(/\.going-[^/]*$/, "")),
			"the trees staged whole to be put aside",
		).toEqual([worked]);
		expect(by("ls-files").has(pushed.tree), "its index was listed").toBe(true);
		expect(
			leftOn,
			"the reads asked with the monitor left as the repository sets it",
		).toEqual([]);
	});

	it("keeps a dirty tree whose survey answered clean, as its take asks git again", async () => {
		const { memory, lockPath, cut } = await setUp();
		const dirty = await cut("dirty", ["-b", "dirty", "@", "main"]);
		writeFileSync(join(dirty, "notes.txt"), "unsaved\n");
		// A remembered answer gone stale: every tree reads clean.
		const stale: Exec = async (command, args) =>
			command === "git" && args.includes("status")
				? { code: 0, stdout: "", stderr: "" }
				: await exec(command, args);

		const outcome = await sweepEndedTrees({
			exec,
			statusExec: stale,
			memory,
			claims: [],
			lockPath,
			facts: machine,
		});

		expect(
			outcome.refused.map((tree) => tree.path),
			"the trees whose take git refused",
		).toEqual([dirty]);
		expect(existsSync(join(dirty, "notes.txt")), "the unsaved file").toBe(true);
	});
});
