/**
 * What the idle snapshot cases stand on: snapshots a live session
 * pinned and left alone for a while, and a record changed as no ask
 * writes it. The sweep they are taken by is the idle worktree cases'.
 */

import { utimesSync } from "node:fs";
import { join } from "node:path";
import type { HeldTree } from "../../../../lib/core/work/broker.ts";
import { IDLE_HELD_MS } from "../../../../lib/core/work/sweep-idle.ts";
import { git } from "../../../support/git-fixture.ts";
import { OPEN_SESSION, type Setup, untouchedFor } from "./idle-worktree.ts";
import { pinnedWhereNoRefHolds, RUNNING } from "./sweep-live.ts";

/** Past the snapshot idle window by a minute. */
export const IDLE = IDLE_HELD_MS + 60_000;

/**
 * A snapshot pinned by {@link RUNNING}, a session still open, left
 * alone `ago` milliseconds: its record's use, its folder and its git, as
 * a review that asked for it, read it and ended leaves it.
 */
export async function leftAlone(
	setup: Setup,
	name: string,
	ago: number,
): Promise<{ tree: string; commit: string }> {
	const tree = join(setup.state, name);
	const commit = await pinnedWhereNoRefHolds(setup.main, setup.memory, tree, [
		RUNNING,
	]);
	const record = find(setup, tree);
	if (record === undefined) throw new Error(`${tree} has no record`);
	setup.memory.remember({
		...record,
		sessions: [OPEN_SESSION],
		usedAt: Date.now() - ago,
	});
	recordWritten(setup, record, ago);
	await untouchedFor(tree, ago);
	return { tree, commit };
}

/** Date a tree's record file `ago` milliseconds back, as its last ask. */
export function recordWritten(
	setup: Setup,
	record: HeldTree,
	ago: number,
): void {
	const file = join(
		setup.state,
		"cut",
		`${record.identity.key.replaceAll("/", "-")}.json`,
	);
	const then = new Date(Date.now() - ago);
	utimesSync(file, then, then);
}

/** The files git moves in a tree as it is used. */
export async function movedByGit(tree: string): Promise<string[]> {
	const gitDir = (await git(tree, "rev-parse", "--absolute-git-dir")).trim();
	return ["HEAD", "index", join("logs", "HEAD")].map((one) =>
		join(gitDir, one),
	);
}

/**
 * Change a tree's record as `change` says, leaving its file dated as it
 * was, as no ask wrote it.
 */
export function rewrite(
	setup: Setup,
	tree: string,
	change: (record: HeldTree) => object,
): void {
	const record = find(setup, tree);
	if (record === undefined) throw new Error(`${tree} has no record`);
	const asked = setup.memory.askedAt(tree) ?? Date.now();
	setup.memory.remember({ ...record, ...change(record) });
	recordWritten(setup, record, Date.now() - asked);
}

/** A tree's record, if it has one. */
export function find(setup: Setup, tree: string): HeldTree | undefined {
	return setup.memory.recall().find((one) => one.path === tree);
}
