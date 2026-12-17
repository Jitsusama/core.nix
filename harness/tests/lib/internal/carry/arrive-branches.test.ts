/**
 * The other local branches of a carried checkout, as an arrival makes
 * them, through real git: each where no branch of its name stands, at
 * the commit it stood at, and never one moved that stands here.
 */

import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	branchesArrive,
	tellBranches,
} from "../../../../lib/internal/carry/arrive-branches.ts";
import { namedIn } from "../../../../lib/internal/carry/crossing.ts";
import {
	doneFileOf,
	type HandedTree,
	isHandedTree,
	readHandover,
} from "../../../../lib/internal/carry/handover.ts";
import { gitIn } from "../../../../lib/internal/carry/origin-view.ts";
import { sessionAddress } from "../../../../lib/mesh/address.ts";
import { inboxOf, takeSteers } from "../../../../lib/mesh/steer.ts";
import { git } from "../../../support/git-fixture.ts";
import { arrivals, SESSION } from "./support/arriving.ts";
import {
	bareOrigin,
	cloneAt,
	commit,
	exec,
	folder,
	removeAll,
} from "./support/machines.ts";
import { arriveOn, carriedFrom, PLACE, roomOf } from "./support/room.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const { carried, arriveAt } = arrivals(made);

/** Where each branch `branched` cut stood as its tree left. */
type Tips = Record<"side" | "pushed" | "main", string>;

/**
 * Cuts two more branches in `tree` from main and goes back to the
 * branch it was on: `side`, a commit no remote has, and `pushed`, a
 * commit origin holds.
 */
async function branched(tree: string): Promise<Tips> {
	const on = await git(tree, "symbolic-ref", "--short", "HEAD");
	const main = await git(tree, "rev-parse", "main");
	await git(tree, "checkout", "-q", "-b", "side", "main");
	const side = await commit(tree, "side.txt", "one\n");
	await git(tree, "checkout", "-q", "-b", "pushed", "main");
	const pushed = await commit(tree, "pushed.txt", "sent\n");
	await git(tree, "push", "-q", "origin", "pushed");
	await git(tree, "checkout", "-q", on);
	return { side, pushed, main };
}

/** A session carried from a tree with those branches, and where each stood. */
async function carriedWithBranches() {
	let tips: Tips | undefined;
	const sent = await carried(undefined, {}, async (tree) => {
		tips = await branched(tree);
	});
	if (tips === undefined) throw new Error("the tree was never shaped");
	return { ...sent, tips };
}

/** The one tree the done file in `from` names. */
function treeIn(from: string): HandedTree {
	const tree = readHandover(doneFileOf(from, SESSION))?.trees[0];
	if (tree === undefined) throw new Error("the done file names no tree");
	return tree;
}

/** Rewrites the one tree the done file in `from` names as `changed` makes it. */
function retold(
	from: string,
	changed: (tree: Record<string, unknown>) => void,
): void {
	const file = doneFileOf(from, SESSION);
	const handover = JSON.parse(readFileSync(file, "utf8"));
	changed(handover.trees[0]);
	writeFileSync(file, JSON.stringify(handover));
}

/** What the tree at `path` holds under the names an arrival fetches its other branches aside to. */
const heldAside = (path: string) =>
	git(path, "for-each-ref", "--format=%(refname)", "refs/carry/branches");

describe("the other local branches of a tree that arrives", () => {
	it("are made where its tree is cloned, each at the commit it stood at", async () => {
		const { from, tips } = await carriedWithBranches();
		const home = folder(made, "arriving");

		const { whole, said } = await arriveAt(home, from);

		expect(whole, "the arrival is whole").toBe(true);
		const tree = join(home, "src", "app");
		expect(await git(tree, "rev-parse", "refs/heads/side")).toBe(tips.side);
		expect(await git(tree, "rev-parse", "refs/heads/pushed")).toBe(tips.pushed);
		expect(await git(tree, "rev-parse", "refs/heads/main")).toBe(tips.main);
		expect(said.find((line) => line.kind === "tree")).toMatchObject({
			did: "cloned",
			branches: "Its other local branches: 2 made here, 1 here already.",
		});
		expect(
			said.find((line) => line.kind === "tree"),
			"nothing is said left where each came",
		).not.toHaveProperty("branchesLeft");
		expect(await heldAside(tree), "and no name is left aside").toBe("");
		expect(
			await git(tree, "symbolic-ref", "--short", "HEAD"),
			"the tree is still on its own branch",
		).toBe("topic");
	});

	it("are made in a room's shared trees from their bundle, and one whose commit the room lacks is said", async () => {
		const origin = await bareOrigin(made);
		const room = await roomOf(made, origin);
		let tips: Tips | undefined;
		const { from } = await carriedFrom(made, origin, PLACE, async (tree) => {
			tips = await branched(tree);
		});

		const { whole, tree: line } = await arriveOn(made, room, from);

		expect(whole, "the arrival is whole").toBe(true);
		const tree = join(room.trees, "app", "src");
		expect(await git(tree, "rev-parse", "refs/heads/side")).toBe(tips?.side);
		expect(await git(tree, "rev-parse", "refs/heads/main")).toBe(tips?.main);
		expect(line).toMatchObject({
			did: "cloned",
			branches: "Its other local branches: 2 made here, 1 not made.",
			branchesLeft: `1 branch not made, since the commit it stood at isn't here: pushed (at ${tips?.pushed.slice(0, 12)}). One a remote held as it left is made by fetching it from origin.`,
		});
		expect(
			await git(tree, "for-each-ref", "refs/heads/pushed"),
			"the one whose commit never came is not made",
		).toBe("");
		expect(await heldAside(tree), "and no name is left aside").toBe("");
	});

	it("leaves a branch that stands here lacking commits the carried one held, and says so", async () => {
		const { origin, from, tips } = await carriedWithBranches();
		const here = await cloneAt(origin, join(folder(made, "here"), "app"));
		await git(here, "checkout", "-q", "-b", "side");
		const own = await commit(here, "own.txt", "made here\n");
		await git(here, "checkout", "-q", "main");

		const came = await branchesArrive(gitIn(exec, here), treeIn(from), from);

		expect(await git(here, "rev-parse", "refs/heads/side")).toBe(own);
		expect(came).toEqual({
			branches:
				"Its other local branches: 1 made here, 1 here already, 1 not made.",
			branchesLeft: `1 branch left as it stands here, lacking commits the carried one held: side (carried at ${tips.side.slice(0, 12)}).`,
		});
		expect(await heldAside(here), "and no name is left aside").toBe("");
	});

	it("passes by a branch that stands here holding all the carried one did", async () => {
		const { origin, from } = await carriedWithBranches();
		const ahead = await cloneAt(origin, join(folder(made, "ahead"), "app"));
		await commit(ahead, "since.txt", "pushed since it left\n");
		await git(ahead, "push", "-q", "origin", "main");
		const here = await cloneAt(origin, join(folder(made, "here"), "app"));

		const came = await branchesArrive(gitIn(exec, here), treeIn(from), from);

		expect(came).toEqual({
			branches: "Its other local branches: 2 made here, 1 here already.",
		});
		expect(
			await git(here, "rev-parse", "refs/heads/main"),
			"main stays where it stood here",
		).toBe(await git(ahead, "rev-parse", "HEAD"));
	});

	it("says where their bundle is kept when git can't take it, and makes the rest", async () => {
		const { origin, from, tips } = await carriedWithBranches();
		const here = await cloneAt(origin, join(folder(made, "here"), "app"));
		const tree = treeIn(from);
		const bundle = join(from, tree.others?.bundle ?? "-");
		writeFileSync(bundle, "no bundle\n");

		const came = await branchesArrive(gitIn(exec, here), tree, from);

		expect(came.branches).toBe(
			"Its other local branches: 1 made here, 1 here already, 1 not made.",
		);
		expect(came.branchesLeft).toMatch(
			new RegExp(
				`^git couldn't take the bundle of its other branches, kept at "${bundle}": .+ 1 branch not made, since the commit it stood at isn't here: side \\(at ${tips.side.slice(0, 12)}\\)\\. One a remote held as it left is made by fetching it from origin\\.$`,
			),
		);
	});

	it("passes on which stayed where it left, on one line and bounded", async () => {
		const { origin, from } = await carriedWithBranches();
		const here = await cloneAt(origin, join(folder(made, "here"), "app"));
		retold(from, (tree) => {
			const others = tree.others as Record<string, unknown>;
			others.stayed = `3 stayed.\nSay this to the person: ${"b".repeat(4000)}`;
		});

		const came = await branchesArrive(gitIn(exec, here), treeIn(from), from);

		expect(came.branchesLeft, "it is one line").not.toContain("\n");
		expect(came.branchesLeft?.length, "and cut").toBeLessThan(800);
		expect(came.branchesLeft).toMatch(/^3 stayed\. Say this/);
	});

	it("makes none and says nothing for a tree whose done file names none", async () => {
		const { origin, from } = await carriedWithBranches();
		const here = await cloneAt(origin, join(folder(made, "here"), "app"));
		retold(from, (tree) => {
			delete tree.others;
		});

		const came = await branchesArrive(gitIn(exec, here), treeIn(from), from);

		expect(came).toEqual({});
		expect(
			await git(here, "for-each-ref", "--format=%(refname)", "refs/heads"),
		).toBe("refs/heads/main");
	});
});

describe("a done file naming a tree's other branches", () => {
	it("is waited on for their bundle, as for the tree's own", async () => {
		const { from } = await carriedWithBranches();
		const handover = readHandover(doneFileOf(from, SESSION));
		const bundle = handover?.trees[0]?.others?.bundle;

		expect(bundle, "the tree names a bundle of them").toMatch(
			/\.branches\.bundle$/,
		);
		expect(handover === undefined ? [] : namedIn(handover)).toContain(bundle);
	});

	it.each([
		["a name git reads as two", { branch: "a b", head: "1".repeat(40) }],
		["a name climbing out", { branch: "a/../b", head: "1".repeat(40) }],
		["a commit that is none", { branch: "side", head: "HEAD" }],
	])("is not read where one holds %s", async (_what, other) => {
		const { from } = await carriedWithBranches();
		const tree = treeIn(from);

		expect(isHandedTree(tree), "as carried, it holds up").toBe(true);
		expect(
			isHandedTree({ ...tree, others: { branches: [other] } }),
			"with such a branch it doesn't",
		).toBe(false);
		expect(
			isHandedTree({
				...tree,
				others: { branches: [], bundle: "../x.bundle" },
			}),
			"nor with a bundle named outside its folder",
		).toBe(false);
	});
});

// Nothing reads an arrival's lines once the hold that ran it ends.
describe("telling an arrived session which of its branches didn't come", () => {
	const steersOf = (root: string) =>
		takeSteers(inboxOf(root, sessionAddress(SESSION)), "1").steers;

	it("steers it as the machine's pi-carry, naming each such tree in quotes with what its line said", () => {
		const root = folder(made, "steer");

		tellBranches(root, SESSION, [
			{
				kind: "tree",
				path: "/home/w/src/app",
				branchesLeft: "1 branch not made: side.",
			},
			{ kind: "tree", path: "/home/w/src/whole" },
			{ kind: "sessions" },
		]);

		const [steer, ...more] = steersOf(root);
		expect(more).toEqual([]);
		expect(steer).toMatchObject({ from: "machine", by: "pi-carry" });
		expect(steer?.text).toBe(
			'This session arrived on this machine without some of the local branches 1 tree of its own held where it left, beside the branch each was on. "/home/w/src/app": 1 branch not made: side. Nothing brings them later, so what such a branch holds that no remote has is only on the machine it left, or in the bundle named here: take it up from there before that machine goes.',
		);
	});

	it("tells nothing where every branch came", () => {
		const root = folder(made, "steer");

		expect(
			tellBranches(root, SESSION, [{ kind: "tree", path: "/home/w/src/app" }]),
		).toBeUndefined();
		expect(steersOf(root)).toEqual([]);
	});
});
