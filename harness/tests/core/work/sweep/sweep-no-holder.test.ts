/**
 * Taking back a tree whose record names no holder, out of a real
 * repository, as the idle cases beside it do. A record from before the
 * broker stamped who cut a tree, or what session, read as held for
 * good, and nothing took it: on 16 December a Mac kept 16 such trees.
 * The idle rules judge one all the same, and say so.
 */

import { existsSync } from "node:fs";
import { afterEach, expect, it } from "vitest";
import {
	find,
	leftAlone,
	rewrite,
	IDLE as SNAPSHOT_IDLE,
} from "../support/idle-snapshot.ts";
import {
	branchAt,
	HOUR,
	leaveAlone,
	pushedAndLeft,
	sweepWhileOpen,
	IDLE as WORKTREE_IDLE,
} from "../support/idle-worktree.ts";
import { disposeAll, setUp } from "../support/sweep-live.ts";

afterEach(disposeAll);

it("takes an idle snapshot whose record names no holder, saying so, and keeps one a process works in", async () => {
	// The idle rule never goes by who holds a snapshot.
	const setup = await setUp();
	const nobodys = await leftAlone(setup, "nobodys", SNAPSHOT_IDLE + HOUR);
	const stoodIn = await leftAlone(setup, "stood-in", SNAPSHOT_IDLE);
	// Such a record has no list of holders at all; one a later broker
	// wrote with none in it reads the same.
	rewrite(setup, nobodys.tree, () => ({ owners: undefined, sessions: [] }));
	rewrite(setup, stoodIn.tree, () => ({ owners: [], sessions: [] }));
	expect(
		"owners" in (find(setup, nobodys.tree) ?? {}),
		"the record lists holders",
	).toBe(false);

	const outcome = await sweepWhileOpen(setup, {
		busyAmong: async () => new Set([stoodIn.tree]),
	});

	expect(outcome.taken).toEqual([
		{
			path: nobodys.tree,
			commit: nobodys.commit,
			why: "unused for 5 h, its record naming no holder",
		},
	]);
	expect(existsSync(nobodys.tree), `${nobodys.tree} stands`).toBe(false);
	expect(existsSync(stoodIn.tree), `${stoodIn.tree} went`).toBe(true);
});

it("takes an idle worktree whose record names no holder, its branch holding all it has, saying so", async () => {
	// No holder and no session: a record from before the broker stamped
	// either.
	const setup = await setUp();
	const { tree, commit } = await pushedAndLeft(setup, "unowned", WORKTREE_IDLE);
	const record = find(setup, tree);
	if (record === undefined) throw new Error(`${tree} has no record`);
	// Such a record has no list of holders at all.
	setup.memory.remember({ ...record, owners: undefined });
	await leaveAlone(setup, tree, WORKTREE_IDLE, []);
	expect(
		"owners" in (find(setup, tree) ?? {}),
		"the record lists holders",
	).toBe(false);

	const outcome = await sweepWhileOpen(setup);

	expect(outcome.taken).toEqual([
		{
			path: tree,
			branch: "unowned",
			commit,
			remote: "origin/unowned",
			why: "unused for 24 h, its record naming no holder, its branch on origin/unowned",
		},
	]);
	expect(existsSync(tree), `${tree} is still there`).toBe(false);
	expect(await branchAt(setup.main, "unowned"), "its branch").toBe(commit);
});
