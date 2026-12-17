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
import { MACHINES_OWN } from "../../../lib/internal/process/pid-namespace.ts";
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

it("ends only a row of this boot, named by its ticks, counted in a fence", async () => {
	const { startTicks: _, ...unticked } = row(500);
	const others = [
		{ ...row(500), bootId: "boot-b" },
		unticked,
		{ ...row(500), pidSpace: MACHINES_OWN },
	];
	const { rows, end } = await held(others);

	expect(
		(await end(above())).ended,
		"a start read off a drifting clock, another boot's pid and the machine's own table end no row",
	).toEqual([]);
	expect(rows()).toEqual(others);
});

it("writes no end from a fence, nor where there is no pid namespace", async () => {
	const { pidSpace: _, ...unspaced } = row(600);
	const { rows, end } = await held([row(500), unspaced]);
	// Each lists the processes below it, as every Linux reader does, and
	// sees neither row there.
	const lists = { nested: above().nested };

	for (const facts of [
		{ ...beside, ...lists },
		{ ...reader(undefined, 900), ...lists },
	]) {
		expect(await end(facts)).toEqual({ ended: [], wrongly: [], unwritten: [] });
	}
	expect(rows()).toEqual([row(500), unspaced]);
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

it("writes over nothing a session wrote since the rows were judged", async () => {
	const { tree, records, memory, rows } = await held([row(500), row(600)]);
	const record = () => {
		const [one] = memory.recall();
		if (one === undefined) throw new Error("the tree's record is gone");
		return one;
	};
	let listed = [record()];
	// Since the listing: a session took the tree up, and another's row
	// was written anew.
	const reowned = { ...row(600), session: "s-1" };
	memory.remember({ ...record(), owners: [row(500), reowned, row(700)] });
	let asked = 0;
	const stale = {
		recall: () => (asked++ === 0 ? listed : memory.recall()),
		remember: memory.remember.bind(memory),
	};

	expect(
		(await endRowsSeenGone(records, stale, { facts: above() })).ended,
	).toEqual([said(tree)]);
	expect(
		rows(),
		"the row judged is ended; the rows written since stand as they were written",
	).toEqual([
		{ ...row(500), ended: endedAt(expect.any(Number)) },
		reowned,
		row(700),
	]);

	listed = [{ ...record(), owners: [row(700)] }];
	memory.remember({ ...record(), going: { by: row(700), at: 1 } });
	asked = 0;
	await endRowsSeenGone(records, stale, { facts: above() });
	expect(
		rows().at(-1),
		"a record a removal marked since the listing is its remover's",
	).toEqual(row(700));
});

it("says a record it couldn't rewrite, and stops at a lock held past its wait", async () => {
	const { tree, records, cut, memory, forge, rows } = await held();
	forge([{ ...row(500), ended: STAMP }]);
	const other = await cut("right", ["-b", "right", "@", "main"], [row(600)]);
	const failing = (error: Error) => ({
		recall: memory.recall.bind(memory),
		remember: () => {
			throw error;
		},
	});
	const pass = (error: Error) =>
		endRowsSeenGone(records, failing(error), { facts: above([500]) });

	const unwritten = await pass(new Error("read-only"));
	expect({ ...unwritten, unwritten: new Set(unwritten.unwritten) }).toEqual({
		ended: [],
		wrongly: [],
		unwritten: new Set([
			{ path: tree, why: "read-only", running: 1 },
			{ path: other, why: "read-only", running: 0 },
		]),
	});
	const held10s = Object.assign(new Error("held"), { code: "ELOCKHELD" });
	expect(
		(await pass(held10s)).unwritten.map((one) => one.held),
		"the records after it wait for a run after this one, so a pass waits on one lock at most",
	).toEqual([true]);
	expect(rows()).toEqual([{ ...row(500), ended: STAMP }]);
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
	const tree = await landed((key, how) => cut(key, how, [row(600)]), "landed");
	await settle(tree);

	expect((await end(above())).ended).toContainEqual(said(tree, 600));

	expect(existsSync(tree), "ending a row removes nothing").toBe(true);
	expect(
		memory.recall().find((one) => one.path === tree)?.owners,
		"and forgets no record: the row stays on it, ended",
	).toEqual([{ ...row(600), ended: STAMP }]);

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

it("lets a fenced session's own sweep judge the tree, by the ended rules alone", async () => {
	const { cut, memory, lockPath, end } = await held();
	const tree = await landed((key, how) => cut(key, how, [row(600)]), "landed");
	await settle(tree);
	const fenced = () =>
		sweepEndedTrees({ exec, memory, claims: [], lockPath, facts: beside });

	const unseen = await fenced();
	expect(
		[unseen.taken, unseen.heldUnseen],
		"a fence that can't see the holder ended asks nothing of the tree",
	).toEqual([[], 2]);

	await end(above());

	expect(
		(await fenced()).taken.find((one) => one.path === tree)?.why,
		"the rules the sweep outside goes by, and no other: clean and landed",
	).toMatch(/^every session its record named had ended/);
});
