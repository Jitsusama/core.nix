/**
 * Settling a carry that named a hypha's own tree at a place of its
 * own, through real git: the tree is judged and let go where it
 * stood on the machine left, by either name, and a done file that
 * doesn't say where it stood settles as it did before one could.
 */

import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { carryAway } from "../../../../lib/internal/carry/carry-away.ts";
import { doneFileOf } from "../../../../lib/internal/carry/handover.ts";
import { git } from "../../../support/git-fixture.ts";
import {
	bareOrigin,
	cloneAt,
	commit,
	exec,
	folder,
	removeAll,
} from "./support/machines.ts";
import {
	type Cut,
	carriedPlaced,
	cutByHypha,
	HYPHA,
} from "./support/placed.ts";
import { SESSION, settledSaid } from "./support/settling.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** The trees a done file names, each as it was written. */
function treesOf(done: string): Record<string, unknown>[] {
	return JSON.parse(readFileSync(done, "utf8")).trees;
}

/**
 * Has `done` say `stood` of where each of its trees stood; nothing,
 * left out, as an older harness wrote one.
 */
function sayingStood(done: string, stood?: unknown): void {
	const said = JSON.parse(readFileSync(done, "utf8"));
	said.trees = said.trees.map(
		({ pathLeft: _stood, ...tree }: Record<string, unknown>) =>
			stood === undefined ? tree : { ...tree, pathLeft: stood },
	);
	writeFileSync(done, JSON.stringify(said));
}

/** Whether the checkout of `at` still lists a worktree where its tree stood. */
async function listed(at: Cut): Promise<boolean> {
	const trees = await git(at.checkout, "worktree", "list", "--porcelain");
	return trees.split("\n").includes(`worktree ${at.tree}`);
}

describe("a carry that names a hypha's tree at a place of its own", () => {
	it("says in its done file where the tree stood, beside the place it is named at", async () => {
		const at = await cutByHypha(made);

		const [tree, ...more] = treesOf(await carriedPlaced(at));

		expect(more, "it carried the one tree").toEqual([]);
		expect(tree?.path, "it is named at its place").toBe(at.place);
		expect(tree?.own, "and marked the hypha's own").toBe(true);
		expect(tree?.pathLeft, "and where it stood is said").toBe(at.stood);
	});

	it("says no such thing of the checkout its session was started in, which is no tree of its hypha's", async () => {
		const home = folder(made, "home");
		const checkout = await cloneAt(
			await bareOrigin(made),
			join(home, "projects", "app"),
		);
		const from = join(folder(made, "scratch"), HYPHA, "handover", "kestrel");
		await carryAway({
			exec,
			into: from,
			home,
			quest: HYPHA,
			session: { id: SESSION, cwd: checkout },
			trees: [checkout],
			start: { folder: checkout, place: join(home, "trees", "app-started") },
		});

		const [tree] = treesOf(doneFileOf(from, SESSION));

		expect(tree?.path, "it is named at its place").toBe("~/trees/app-started");
		expect(tree?.own, "and marked the session's own").toBe(true);
		expect(tree, "with no word of where it stood").not.toHaveProperty(
			"pathLeft",
		);
	});
});

describe("settling a carry that named a hypha's tree at a place of its own", () => {
	it("lets the tree go where it stood, and says it by that folder", async () => {
		const at = await cutByHypha(made);
		await carriedPlaced(at);

		const { whole, lines, forgot } = await settledSaid(at);

		expect(lines, "its line names where it stood").toEqual([
			{ kind: "tree", path: at.stood, did: "let go" },
			{ kind: "settled", session: SESSION, let: 1 },
		]);
		expect(whole, "it settled").toBe(true);
		expect(forgot, "the record of that folder is dropped").toEqual([at.tree]);
		expect(existsSync(at.tree), "the tree is gone from where it stood").toBe(
			false,
		);
		expect(await listed(at), "its checkout lists it no more").toBe(false);
		expect(
			await git(at.checkout, "rev-parse", "--verify", "-q", "placed-topic"),
			"its branch still names its commits",
		).toMatch(/^[0-9a-f]{40}$/u);
	});

	it.each([
		["the whole path it stood at", (at: Cut) => at.tree],
		["where it stood, within home", (at: Cut) => at.stood],
		["the place its carry named it at", (at: Cut) => at.place],
		["that place's whole path", (at: Cut) => at.placed],
	])("lets it go asked by %s", async (_what, asked) => {
		const at = await cutByHypha(made);
		await carriedPlaced(at);

		const { whole, lines } = await settledSaid(at, { tree: asked(at) });

		expect(lines, "the one tree goes").toEqual([
			{ kind: "tree", path: at.stood, did: "let go" },
			{ kind: "settled", session: SESSION, let: 1 },
		]);
		expect(whole, "it settled").toBe(true);
		expect(existsSync(at.tree), "the tree is gone").toBe(false);
	});

	it("keeps it with why where it holds a commit made since the carry", async () => {
		const at = await cutByHypha(made);
		await carriedPlaced(at);
		await commit(at.tree, "later.txt", "after the carry\n");

		const { whole, lines } = await settledSaid(at);

		expect(lines, "it is kept where it stood").toEqual([
			{
				kind: "tree",
				path: at.stood,
				did: "kept",
				why: expect.stringMatching(/commits since the carry/u),
			},
			{
				kind: "failed",
				why: expect.stringContaining("hold work the carry lacks"),
			},
		]);
		expect(whole, "it didn't settle").toBe(false);
		expect(
			existsSync(join(at.tree, "later.txt")),
			"nothing of it was lost",
		).toBe(true);
	});

	it("keeps it where its changes are no longer the ones carried", async () => {
		const at = await cutByHypha(made);
		await carriedPlaced(at);
		writeFileSync(join(at.tree, "README.md"), "changed again since\n");

		const { whole, lines } = await settledSaid(at);

		expect(lines[0], "it is kept where it stood").toEqual({
			kind: "tree",
			path: at.stood,
			did: "kept",
			why: "Its uncommitted changes differ from the ones carried.",
		});
		expect(whole, "it didn't settle").toBe(false);
		expect(existsSync(at.tree), "it stands").toBe(true);
	});

	it("stays, holding the settle back from nothing, while another session of its hypha may run here", async () => {
		const at = await cutByHypha(made);
		await carriedPlaced(at);
		const seated = "Session s-2 of its hypha runs on this machine.";

		const { whole, lines } = await settledSaid(at, { seated: () => seated });

		expect(lines, "it stays for the hypha's other session").toEqual([
			{ kind: "tree", path: at.stood, did: "stays", why: seated },
			{ kind: "settled", session: SESSION, let: 0 },
		]);
		expect(whole, "the carry settles all the same").toBe(true);
		expect(existsSync(at.tree), "the tree stands").toBe(true);
	});

	it("says it gone once it is gone from where it stood too", async () => {
		const at = await cutByHypha(made);
		await carriedPlaced(at);
		await git(at.checkout, "worktree", "remove", "--force", at.tree);

		const { whole, lines } = await settledSaid(at);

		expect(lines, "nothing is left to let go").toEqual([
			{ kind: "tree", path: at.stood, did: "gone" },
			{ kind: "settled", session: SESSION, let: 0 },
		]);
		expect(whole, "it settled").toBe(true);
	});

	it("judges the tree at its place where one stands there", async () => {
		const at = await cutByHypha(made);
		await carriedPlaced(at);
		mkdirSync(dirname(at.placed), { recursive: true });
		await git(at.checkout, "worktree", "move", at.tree, at.placed);

		const { whole, lines } = await settledSaid(at);

		expect(lines, "the tree at the place is the one judged").toEqual([
			{ kind: "tree", path: at.place, did: "let go" },
			{ kind: "settled", session: SESSION, let: 1 },
		]);
		expect(whole, "it settled").toBe(true);
		expect(existsSync(at.placed), "it is gone from its place").toBe(false);
	});
});

describe("settling a carry whose done file doesn't say where its tree stood", () => {
	it("says the place gone and leaves the tree where it stood", async () => {
		const at = await cutByHypha(made);
		sayingStood(await carriedPlaced(at));

		const { whole, lines } = await settledSaid(at);

		expect(lines, "as a settle said before a done file told it").toEqual([
			{ kind: "tree", path: at.place, did: "gone" },
			{ kind: "settled", session: SESSION, let: 0 },
		]);
		expect(whole, "it settled").toBe(true);
		expect(existsSync(at.tree), "the tree stands where it stood").toBe(true);
	});

	it.each([
		["a path that climbs", "~/src/../src/origin"],
		["a path from no folder", "src/origin"],
		["what is no text", 7],
	])("does the same where it says %s", async (_what, stood) => {
		const at = await cutByHypha(made);
		sayingStood(await carriedPlaced(at), stood);

		const { whole, lines } = await settledSaid(at);

		expect(lines, "the done file holds up, and names no folder so").toEqual([
			{ kind: "tree", path: at.place, did: "gone" },
			{ kind: "settled", session: SESSION, let: 0 },
		]);
		expect(whole, "it settled").toBe(true);
		expect(existsSync(at.tree), "the tree stands where it stood").toBe(true);
	});

	it("lets nothing go asked by where the tree stood, naming the place", async () => {
		const at = await cutByHypha(made);
		sayingStood(await carriedPlaced(at));

		const { whole, lines } = await settledSaid(at, { tree: at.tree });

		expect(lines, "the ask names no tree of the carry's").toEqual([
			{
				kind: "failed",
				why: `This machine's record of session ${SESSION}'s carry names no tree at ${at.tree}, so none is let go; name one of those it left: ${at.place}.`,
			},
		]);
		expect(whole, "it didn't settle").toBe(false);
		expect(existsSync(at.tree), "the tree stands").toBe(true);
	});
});
