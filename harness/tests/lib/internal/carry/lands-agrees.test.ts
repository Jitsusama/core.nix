/**
 * A machine asked what it would refuse says of a tree what its
 * arrival then does with it, through real git: the same landing is
 * asked first and arrived at after, case by case. A yes the arrival
 * then refuses is what the ask is there to end.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	type ArrivalLine,
	arrive,
} from "../../../../lib/internal/carry/arrive.ts";
import { carryAway } from "../../../../lib/internal/carry/carry-away.ts";
import {
	doneFileOf,
	readHandover,
} from "../../../../lib/internal/carry/handover.ts";
import {
	type AskedTree,
	landsRefusals,
} from "../../../../lib/internal/carry/lands.ts";
import { git } from "../../../support/git-fixture.ts";
import { fakeClock, QUEST, SESSION, scratchOf } from "./support/arriving.ts";
import { cuttingAhead, namedAhead } from "./support/cut-ahead.ts";
import * as machines from "./support/machines.ts";
import { TREES } from "./support/room.ts";
import { worktreesCarried } from "./support/worktrees-carried.ts";

const { bareOrigin, cloneAt, commit, exec, folder, removeAll } = machines;

const made: string[] = [];
afterEach(() => removeAll(made));

/** A session's tree at `~/src/app` on `topic`, one commit no remote has, carried. */
async function carried(changed: boolean) {
	const origin = await bareOrigin(made);
	const home = folder(made, "leaving");
	const tree = await cloneAt(origin, join(home, "src", "app"));
	await git(tree, "checkout", "-q", "-b", "topic");
	await commit(tree, "work.txt", "unpushed\n");
	if (changed) writeFileSync(join(tree, "draft.txt"), "never added\n");
	const from = join(folder(made, "scratch"), QUEST, "handover", "kestrel");
	await carryAway({
		exec,
		into: from,
		home,
		quest: QUEST,
		session: { id: SESSION, cwd: tree },
		trees: [tree],
	});
	const said = readHandover(doneFileOf(from, SESSION))?.trees[0];
	if (said === undefined) throw new Error("the carry named no tree");
	const asked: AskedTree = {
		path: said.path,
		origin: said.origin,
		branch: said.branch,
		head: said.head,
		...(said.patch === undefined ? {} : { uncommitted: true }),
	};
	return { origin, tree, from, asked };
}

/** The machine it would land on: its home, where its tree goes, and its records. */
function landing() {
	const home = folder(made, "arriving");
	return {
		home,
		place: join(home, "src", "app"),
		trees: join(home, "trees"),
		records: join(folder(made, "state"), "cut"),
		store: folder(made, "store"),
	};
}

type Carried = Awaited<ReturnType<typeof carried>>;
type Here = ReturnType<typeof landing>;

/**
 * Asks `here` what it would refuse, then arrives there; answers
 * both. The ask must have told of the tree and the arrival must have
 * said a line of it, so neither agrees by saying nothing.
 */
async function askedThenArrived(here: Here, from: Carried) {
	const { refusals, unjudged } = await landsRefusals(
		{
			exec,
			home: here.home,
			trees: here.trees,
			records: here.records,
			machine: "osprey",
			session: SESSION,
			handover: from.from,
			runsHere: () => false,
			now: () => new Date("2026-12-18T05:00:00.000Z"),
		},
		{ from: "kestrel", trees: [from.asked] },
	);
	const said: ArrivalLine[] = [];
	await arrive({
		exec,
		from: from.from,
		session: SESSION,
		home: here.home,
		scratch: scratchOf(from.from),
		sessions: here.store,
		clock: fakeClock(),
		say: (line) => said.push(line),
		timed: () => {},
		takeNotes: async (_quest, notes) => notes.length,
		trees: here.trees,
		records: here.records,
		inUse: () => undefined,
	});
	const line = said.find((one) => one.kind === "tree");
	expect(unjudged, "the ask judged the tree").toBe(0);
	expect(line, "the arrival said a line of the tree").toBeDefined();
	return { asked: refusals.length > 0, arrived: line?.did === "refused" };
}

/** A clone of the carried tree's origin at its place, on `topic` at the carried commit. */
async function standsAtCarried(here: Here, from: Carried): Promise<string> {
	const tree = await cloneAt(from.origin, here.place);
	await git(tree, "fetch", "-q", from.tree, "topic");
	await git(tree, "checkout", "-q", "-b", "topic", "FETCH_HEAD");
	return tree;
}

/** What stands on the landing before the session is carried there, and whether it is refused. */
const CASES: readonly {
	readonly stands: string;
	readonly changed?: true;
	readonly refused: boolean;
	readonly shape: (here: Here, from: Carried) => Promise<unknown>;
}[] = [
	{ stands: "nothing", refused: false, shape: async () => {} },
	{
		stands: "the tree as carried",
		refused: false,
		shape: standsAtCarried,
	},
	{
		stands: "a tree behind the carried one, clean",
		refused: false,
		shape: (here, from) => cloneAt(from.origin, here.place),
	},
	{
		stands: "its branch with a commit the carried one lacks",
		refused: true,
		shape: async (here, from) =>
			commit(await standsAtCarried(here, from), "more.txt", "made since\n"),
	},
	{
		stands: "a tree with a file never added",
		refused: true,
		shape: async (here, from) =>
			writeFileSync(
				join(await cloneAt(from.origin, here.place), "own.txt"),
				"its own\n",
			),
	},
	{
		stands: "the carried commit, clean, where the carried tree is changed",
		changed: true,
		refused: false,
		shape: standsAtCarried,
	},
	{
		stands: "a folder that is no git tree",
		refused: true,
		shape: async (here) => {
			mkdirSync(here.place, { recursive: true });
			writeFileSync(join(here.place, "notes.txt"), "notes\n");
		},
	},
	{
		stands: "a file",
		refused: true,
		shape: async (here) => {
			mkdirSync(join(here.place, ".."), { recursive: true });
			writeFileSync(here.place, "a file\n");
		},
	},
	{
		stands: "a tree with a tracked file changed",
		refused: true,
		shape: async (here, from) =>
			writeFileSync(
				join(await cloneAt(from.origin, here.place), "README.md"),
				"changed here\n",
			),
	},
	{
		stands: "a tree of another origin",
		refused: true,
		shape: async (here) => cloneAt(await bareOrigin(made), here.place),
	},
];

describe("a machine asked what it would refuse, then arrived at", () => {
	it.each(CASES)(
		"says of a tree what its arrival does where $stands stands there",
		async ({ changed, refused, shape }) => {
			const from = await carried(changed === true);
			const here = landing();
			await shape(here, from);

			const { asked, arrived } = await askedThenArrived(here, from);

			expect({ asked, arrived }).toEqual({ asked: refused, arrived: refused });
		},
	);

	it("says nothing of a tree cut there ahead of its carry, which its arrival takes up", async () => {
		const { carriedWorktrees, arrivingHome, arriveAt } = worktreesCarried(made);
		const origin = await bareOrigin(made);
		const { from, handed } = await carriedWorktrees(origin, 1);
		const { home } = await arrivingHome(origin);
		await cuttingAhead(made, home, from).cut(namedAhead(handed));
		const [named] = handed;
		if (named === undefined) throw new Error("the carry named no tree");
		const { path, branch, head, patch } = named;

		const lands = await landsRefusals(
			{
				exec,
				home,
				trees: join(home, TREES),
				records: folder(made, "records"),
				machine: "osprey",
				session: SESSION,
				handover: from,
				runsHere: () => false,
				now: () => new Date("2026-12-18T05:00:00.000Z"),
			},
			{
				from: "kestrel",
				trees: [
					{
						path,
						origin,
						branch,
						head,
						...(patch === undefined ? {} : { uncommitted: true as const }),
					},
				],
			},
		);
		const arrived = await arriveAt(home, from);

		expect(lands).toEqual({ refusals: [], unjudged: 0 });
		expect(arrived.trees.map((line) => line.did)).toEqual(["cloned"]);
	}, 60_000);
});
