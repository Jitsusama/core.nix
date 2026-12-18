/**
 * A session carried back to the cloud room it left, where the tree
 * its hypha cut still stands in its checkout's hidden folder of
 * trees, on the branch the session comes back with, through real
 * git. Its carry away named that tree at a place of its own, so the
 * way back finds nothing at the place and the branch held where the
 * tree was left. A session was refused so on 18 December, thirty
 * seconds after it left, and ran on the machine it was sent from
 * again.
 */

import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { nameFor } from "../../../../lib/internal/carry/handed-name.ts";
import { doneFileOf } from "../../../../lib/internal/carry/handover.ts";
import { git } from "../../../support/git-fixture.ts";
import { comesBack, type Trip, wentAndCameBack } from "./support/came-back.ts";
import * as machines from "./support/machines.ts";
import { BRANCH, HYPHA } from "./support/placed.ts";
import { SESSION } from "./support/settling.ts";

const { commit, removeAll } = machines;

const made: string[] = [];
afterEach(() => removeAll(made));

/** What an arrival says of a branch held where another tree has it out. */
const held = (trip: Trip) =>
	`Its branch ${BRANCH} is checked out at ${trip.at.tree}, which shares its branches, so it isn't moved from under it.`;

/** Rewrites each tree the done file at `done` names, as `shaped` gives it. */
function renamed(
	done: string,
	shaped: (tree: Record<string, unknown>) => Record<string, unknown>,
): void {
	const said = JSON.parse(readFileSync(done, "utf8"));
	said.trees = said.trees.map(shaped);
	writeFileSync(done, JSON.stringify(said));
}

/** Holds that the tree left stands and nothing was made at its place. */
function stoodAsLeft(trip: Trip): void {
	expect(existsSync(trip.at.tree), "the tree it left still stands").toBe(true);
	expect(existsSync(trip.at.placed), "and nothing is made at its place").toBe(
		false,
	);
}

describe("a session carried back to where its hypha's tree was left", () => {
	it("lands in a tree cut anew at its place, and the tree it left is let go", async () => {
		const trip = await wentAndCameBack(made);

		const { whole, tree } = await comesBack(made, trip);

		expect(tree?.why, "its tree is refused for nothing").toBeUndefined();
		expect(whole, "the arrival is whole").toBe(true);
		expect(tree?.path, "its tree is said at its place").toBe(trip.at.placed);
		expect(existsSync(trip.at.tree), "the tree it left is gone").toBe(false);
		expect(
			(await git(trip.at.placed, "rev-parse", "HEAD")).trim(),
			"the tree at its place stands at the commit carried back",
		).toBe(trip.head);
		expect(
			(await git(trip.at.placed, "symbolic-ref", "--short", "HEAD")).trim(),
			"on its branch",
		).toBe(BRANCH);
		expect(
			readFileSync(join(trip.at.placed, "README.md"), "utf8"),
			"with the change no commit has",
		).toBe("changed, never committed\n");
		expect(
			await git(trip.at.checkout, "worktree", "list", "--porcelain"),
			"and its checkout lists the tree it left no more",
		).not.toContain(trip.at.tree);
	});

	it("comes back with the work done while it was away", async () => {
		const trip = await wentAndCameBack(made, (tree) =>
			commit(tree, "away.txt", "made on the far machine\n"),
		);

		const { whole } = await comesBack(made, trip);

		expect(whole, "the arrival is whole").toBe(true);
		expect(
			readFileSync(join(trip.at.placed, "away.txt"), "utf8"),
			"the commit made away is in the tree at its place",
		).toBe("made on the far machine\n");
		expect(existsSync(trip.at.tree), "the tree it left is gone").toBe(false);
	});

	it("is refused where the tree it left holds a commit made since", async () => {
		const trip = await wentAndCameBack(made);
		await commit(trip.at.tree, "since.txt", "made after it left\n");

		const { whole, tree } = await comesBack(made, trip);

		expect(whole, "the arrival is not whole").toBe(false);
		expect(tree?.did, "its tree is refused").toBe("refused");
		expect(tree?.why, "for the branch held there").toContain(held(trip));
		expect(tree?.why, "and what the tree left holds").toContain(
			"It has commits since the carry",
		);
		stoodAsLeft(trip);
	});

	it("is refused where the tree it left was changed since", async () => {
		const trip = await wentAndCameBack(made);
		writeFileSync(join(trip.at.tree, "README.md"), "changed again\n");

		const { tree } = await comesBack(made, trip);

		expect(tree?.why, "for the branch held there").toContain(held(trip));
		expect(tree?.why, "and what the tree left holds").toContain(
			"Its uncommitted changes differ from the ones carried.",
		);
		stoodAsLeft(trip);
	});

	it("is refused while a pi on the machine runs the session", async () => {
		const trip = await wentAndCameBack(made);

		const { tree } = await comesBack(made, trip, { runsHere: () => true });

		expect(tree?.why, "for the branch held there").toContain(held(trip));
		expect(tree?.why, "and the session running there").toContain(
			`Session ${SESSION} runs on this machine again`,
		);
		stoodAsLeft(trip);
	});

	it("is refused while something works in the tree it left", async () => {
		const trip = await wentAndCameBack(made);

		const { tree } = await comesBack(made, trip, {
			working: (folder) => (folder === trip.at.tree ? [4242] : []),
		});

		expect(tree?.why, "for the branch held there").toContain(held(trip));
		expect(tree?.why, "and what works in it").toContain(
			"Process 4242 works inside it",
		);
		stoodAsLeft(trip);
	});

	it("is refused while another session of its hypha may run there", async () => {
		const trip = await wentAndCameBack(made);
		const seated = "Session s-2 of its hypha runs on this machine, or may.";

		const { tree } = await comesBack(made, trip, { seated: () => seated });

		expect(tree?.why, "for the branch held there").toContain(held(trip));
		expect(tree?.why, "and the session that may").toContain(seated);
		stoodAsLeft(trip);
	});

	it("is refused as before on a machine that is no cloud room", async () => {
		const trip = await wentAndCameBack(made);

		const { tree } = await comesBack(made, trip, { room: undefined });

		expect(tree?.why, "in the sentence it had").toBe(held(trip));
		stoodAsLeft(trip);
	});

	it("is refused as before where the machine knows no leaving of its own", async () => {
		const trip = await wentAndCameBack(made);

		const { tree } = await comesBack(made, trip, { leftFrom: undefined });

		expect(tree?.why, "in the sentence it had").toBe(held(trip));
		stoodAsLeft(trip);
	});

	it("is refused as before where its leaving's done file says no tree stood there", async () => {
		const trip = await wentAndCameBack(made);
		renamed(
			doneFileOf(trip.at.from, SESSION),
			({ pathLeft: _stood, ...tree }) => tree,
		);

		const { tree } = await comesBack(made, trip);

		expect(tree?.why, "in the sentence it had").toBe(held(trip));
		stoodAsLeft(trip);
	});

	it("is refused as before where its leaving's done file says another tree stood", async () => {
		const trip = await wentAndCameBack(made);
		renamed(doneFileOf(trip.at.from, SESSION), (tree) => ({
			...tree,
			pathLeft: "~/src/origin/.worktrees/another",
		}));

		const { tree } = await comesBack(made, trip);

		expect(tree?.why, "in the sentence it had").toBe(held(trip));
		stoodAsLeft(trip);
	});

	it("is refused as before where its leaving's done file is another session's", async () => {
		const trip = await wentAndCameBack(made);
		const done = doneFileOf(trip.at.from, SESSION);
		const said = JSON.parse(readFileSync(done, "utf8"));
		writeFileSync(done, JSON.stringify({ ...said, session: "s-2" }));

		const { tree } = await comesBack(made, trip);

		expect(tree?.why, "in the sentence it had").toBe(held(trip));
		stoodAsLeft(trip);
	});

	it("is refused as before at a place its hypha's tree isn't carried under", async () => {
		const trip = await wentAndCameBack(made);
		const elsewhere = (tree: Record<string, unknown>) => ({
			...tree,
			path: "~/trees/elsewhere",
		});
		renamed(doneFileOf(trip.at.from, SESSION), elsewhere);
		renamed(doneFileOf(trip.back, SESSION), elsewhere);

		const { tree } = await comesBack(made, trip);

		expect(tree?.why, "in the sentence it had").toBe(held(trip));
		expect(existsSync(trip.at.tree), "the tree it left still stands").toBe(
			true,
		);
	});

	it("is refused as before for a tree left under another name than its hypha's", async () => {
		const trip = await wentAndCameBack(made);
		const other = join(trip.at.checkout, ".worktrees", "another");
		await git(trip.at.checkout, "worktree", "move", trip.at.tree, other);
		const place = `~/trees/${nameFor(other, HYPHA)}`;
		renamed(doneFileOf(trip.at.from, SESSION), (tree) => ({
			...tree,
			path: place,
			pathLeft: "~/src/origin/.worktrees/another",
		}));
		renamed(doneFileOf(trip.back, SESSION), (tree) => ({
			...tree,
			path: place,
		}));

		const { tree } = await comesBack(made, trip);

		expect(tree?.why, "in the sentence it had").toBe(
			held(trip).replace(trip.at.tree, other),
		);
		expect(existsSync(other), "the tree it left still stands").toBe(true);
	});
});
