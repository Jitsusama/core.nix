/**
 * An owner row whose process is gone, ended by the one reader that can
 * see it: a sweep in the machine's own pid namespace. A fence's pi
 * counts its pids apart, so a session started anew in another fence
 * read the row of the pi before it as «unknown» for good, and was
 * refused a tree nobody held.
 */

import { existsSync, statSync, utimesSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, expect, it } from "vitest";
import { createGitHistory } from "../../../lib/core/work/history.ts";
import { endRowsSeenGone } from "../../../lib/core/work/rows-ended.ts";
import { sweepEndedTrees } from "../../../lib/core/work/sweep.ts";
import {
	KEPT_UNCOMMITTED,
	orphanedTrees,
} from "../../../lib/core/work/tidy.ts";
import type {
	SpacedOwner,
	TickFacts,
} from "../../../lib/internal/process-ticks.ts";
import {
	above,
	BOOTED,
	beside,
	endedAt,
	heldByRows,
	reader,
	row,
	said,
} from "./support/fenced-rows.ts";
import { disposeAll, exec, landed, settle } from "./support/sweep-live.ts";

afterEach(disposeAll);

/** A tree whose record names `owners`, and a pass over its records. */
async function held(owners?: readonly SpacedOwner[]) {
	const made = await heldByRows(owners);
	const end = (facts: TickFacts, now = 42) =>
		endRowsSeenGone(made.records, made.memory, { facts, now: () => now });
	return { ...made, end };
}

const STAMP = endedAt(42);

it("ends a row whose process is gone below the machine's own namespace, once", async () => {
	const { tree, rows, end } = await held();

	expect(await end(above())).toEqual({
		ended: [said(tree)],
		wrongly: [],
		unwritten: [],
	});
	expect(
		rows(),
		"the row stays, so the record still names who held it",
	).toEqual([{ ...row(500), ended: STAMP }]);
	expect((await end(above(), 99)).ended, "a row ended is ended once").toEqual(
		[],
	);
	expect(rows()).toEqual([{ ...row(500), ended: STAMP }]);
});

it("leaves a row whose process runs, and one a listing can't speak for", async () => {
	const { rows, end } = await held([row(500), row(600)]);

	expect((await end(above([500, 600]))).ended).toEqual([]);
	expect(
		(await end(above([], false))).ended,
		"a listing that didn't see every process says nobody is absent",
	).toEqual([]);
	expect(rows()).toEqual([row(500), row(600)]);
});

it("ends the row gone beside a holder that runs, and keeps the holder", async () => {
	const { tree, rows, end } = await held([row(500), row(600)]);

	expect((await end(above([600]))).ended).toEqual([said(tree)]);
	expect(rows()).toEqual([{ ...row(500), ended: STAMP }, row(600)]);
});

it("writes no end from a fence, nor where there is no pid namespace", async () => {
	const { rows, end } = await held();
	const mac = reader(undefined, 900);

	for (const facts of [beside, mac]) {
		expect(await end(facts)).toEqual({ ended: [], wrongly: [], unwritten: [] });
	}
	expect(rows()).toEqual([row(500)]);
});

it("dates no ask by it: the record's file keeps its time", async () => {
	const { file, rows, end } = await held();
	const asked = new Date(BOOTED);
	utimesSync(file, asked, asked);

	await end(above());

	expect(rows()).toEqual([{ ...row(500), ended: STAMP }]);
	expect(
		statSync(file).mtime,
		"a sweep reads that time as when the tree was last asked for",
	).toEqual(asked);
});

it("leaves a record a removal has marked", async () => {
	const { tree, memory, rows, end } = await held();
	const marked = memory.recall().find((one) => one.path === tree);
	memory.remember({ ...marked, going: { by: row(700), at: 1 } } as never);

	expect((await end(above())).ended).toEqual([]);
	expect(rows()).toEqual([row(500)]);
});

it("takes an end off a row it sees running, and says so", async () => {
	const { tree, forge, rows, end } = await held();
	forge([{ ...row(500), ended: STAMP }]);

	expect(
		await end(above([500])),
		"a record is a file a fenced command can write: its word never outranks the process",
	).toEqual({ ended: [], wrongly: [said(tree)], unwritten: [] });
	expect(rows()).toEqual([row(500)]);
});

it("lets a session in another fence have the tree, which it was refused", async () => {
	const { tree, memory, end } = await held();

	expect(
		await memory.otherHolders(tree, beside),
		"from a fence the row's process can't be seen ended",
	).toEqual([row(500)]);

	await end(above());

	expect(await memory.otherHolders(tree, beside)).toEqual([]);
});

it("takes no tree by it, and the ended rules judge the tree after", async () => {
	const { cut, memory, lockPath, state, end } = await held();
	const tree = await landed(cut, "landed");
	await settle(tree);

	await end(above());

	expect(existsSync(tree), "ending a row removes nothing").toBe(true);
	expect(
		memory.recall().some((one) => one.path === tree),
		"and forgets no record",
	).toBe(true);

	const swept = await sweepEndedTrees({
		exec,
		memory,
		claims: [],
		lockPath,
		facts: above(),
	});

	expect(
		swept.taken.find((one) => one.path === tree)?.why,
		`a record whose rows are ended still names somebody, all gone; the sweep kept ${JSON.stringify(swept.kept)} under ${state}`,
	).toMatch(/^every session its record named had ended/);
});

it("keeps a tree with an uncommitted change from a fenced session's reclaim", async () => {
	const { tree, main, memory, end } = await held();
	writeFileSync(join(tree, "README.md"), "changed and never committed\n");
	const heldHere = async () =>
		(await memory.heldNow(beside)).map((one) => one.path);
	expect(await heldHere(), "held, while its row can't be seen ended").toEqual([
		tree,
	]);

	await end(above());

	const remembered = await heldHere();
	expect(remembered, "no holder is left to keep it from a reclaim").toEqual([]);
	const plan = orphanedTrees({
		mainPath: main,
		worktrees: await createGitHistory({ exec }).worktrees(main, "main"),
		remembered,
	});
	expect(plan.reclaimable).toEqual([]);
	expect(plan.retained).toContainEqual({ path: tree, why: KEPT_UNCOMMITTED });
});
