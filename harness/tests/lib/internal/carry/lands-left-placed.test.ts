/**
 * A cloud room asked what it would refuse of a session's way back,
 * where the tree its hypha cut still stands as the session left it,
 * says what its arrival then does, through real git: the ask is made
 * first and the arrival after. A yes the arrival then refuses is what
 * the ask is there to end, and a no to a way back the arrival would
 * take keeps a session from the machine it left.
 */

import { existsSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	doneFileOf,
	readHandover,
} from "../../../../lib/internal/carry/handover.ts";
import {
	type AskedTree,
	type Landing,
	landsRefusals,
} from "../../../../lib/internal/carry/lands.ts";
import { git } from "../../../support/git-fixture.ts";
import { comesBack, type Trip, wentAndCameBack } from "./support/came-back.ts";
import * as machines from "./support/machines.ts";
import { SESSION } from "./support/settling.ts";

const { commit, exec, removeAll } = machines;

const made: string[] = [];
afterEach(() => removeAll(made));

/** How the ask says a branch held where another tree has it out. */
const HELD = "has its branch checked out in a checkout that shares it";

/**
 * Asks the machine the session left what it would refuse of its way
 * back, as `more` shapes the machine; answers what it refused. The
 * ask must have told of the tree and changed nothing in the one left.
 */
async function asked(trip: Trip, more: Partial<Landing> = {}) {
	const said = readHandover(doneFileOf(trip.back, SESSION))?.trees[0];
	if (said === undefined) throw new Error("the carry back named no tree");
	const tree: AskedTree = {
		path: said.path,
		origin: said.origin,
		branch: said.branch,
		head: said.head,
		...(said.patch === undefined ? {} : { uncommitted: true }),
	};
	const before = await git(trip.at.tree, "status", "--porcelain");
	const { refusals, unjudged } = await landsRefusals(
		{
			exec,
			home: trip.at.home,
			trees: join(trip.at.home, "trees"),
			records: trip.records,
			machine: "kestrel",
			session: SESSION,
			handover: trip.back,
			leftFrom: trip.at.from,
			room: trip.room,
			runsHere: () => false,
			working: () => [],
			seated: () => undefined,
			now: () => new Date("2026-12-18T17:05:00.000Z"),
			...more,
		},
		{ from: "osprey", trees: [tree] },
	);
	expect(unjudged, "the ask judged the tree").toBe(0);
	expect(existsSync(trip.at.tree), "the ask let nothing go").toBe(true);
	expect(
		await git(trip.at.tree, "status", "--porcelain"),
		"and changed nothing in the tree left",
	).toBe(before);
	return refusals;
}

/**
 * Asks as {@link asked} does, then arrives there the same way;
 * answers what the ask refused and whether the arrival refused.
 */
async function askedThenCameBack(trip: Trip, more: Partial<Landing> = {}) {
	const refusals = await asked(trip, more);
	const { seated, leftFrom } = more;
	const { tree: line } = await comesBack(made, trip, {
		...("seated" in more ? { seated } : {}),
		...("leftFrom" in more ? { leftFrom } : {}),
	});
	expect(line, "the arrival said a line of the tree").toBeDefined();
	return { refusals, refused: line?.did === "refused" };
}

describe("a cloud room asked of a session's way back to the tree it left", () => {
	it("refuses nothing where its arrival lets the tree left go", async () => {
		const trip = await wentAndCameBack(made);

		const { refusals, refused } = await askedThenCameBack(trip);

		expect(refusals, "the ask refuses nothing").toEqual([]);
		expect(refused, "and the arrival takes the tree").toBe(false);
	});

	it("refuses the tree where the one left holds a commit made since", async () => {
		const trip = await wentAndCameBack(made);
		await commit(trip.at.tree, "since.txt", "made after it left\n");

		const { refusals, refused } = await askedThenCameBack(trip);

		expect(refusals, "the ask refuses the one tree").toHaveLength(1);
		expect(refusals[0], "for its branch held there").toContain(HELD);
		expect(refused, "and the arrival refuses it too").toBe(true);
	});

	it("refuses the tree while another session of its hypha may run there", async () => {
		const trip = await wentAndCameBack(made);

		const { refusals, refused } = await askedThenCameBack(trip, {
			seated: () => "Session s-2 of its hypha runs on this machine, or may.",
		});

		expect(refusals[0], "the ask refuses it for its branch held").toContain(
			HELD,
		);
		expect(refused, "and the arrival refuses it too").toBe(true);
	});

	it("refuses the tree as before where it knows no leaving of its own", async () => {
		const trip = await wentAndCameBack(made);

		const { refusals, refused } = await askedThenCameBack(trip, {
			leftFrom: undefined,
		});

		expect(refusals[0], "the ask refuses it for its branch held").toContain(
			HELD,
		);
		expect(refused, "and the arrival refuses it too").toBe(true);
	});

	it("refuses the tree where judging the one left outlasts the ask's time", async () => {
		const trip = await wentAndCameBack(made);
		const until = Date.parse("2026-12-18T17:05:10.000Z");
		// Its time is up once the first git is asked of the tree left.
		let late = false;

		const refusals = await asked(trip, {
			until,
			now: () => new Date(late ? until + 1 : until - 1),
			exec: (command, args) => {
				const ran = exec(command, args);
				late ||= command === "git" && args.includes(trip.at.tree);
				return ran;
			},
		});

		expect(late, "the tree left was asked of").toBe(true);
		expect(refusals, "the ask refuses the one tree").toHaveLength(1);
		expect(refusals[0], "for its branch held there").toContain(HELD);
	});
});
