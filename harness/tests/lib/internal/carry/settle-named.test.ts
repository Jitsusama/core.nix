/**
 * Settling one tree a carried session names, as the machine it left
 * is asked by that session through its node: the tree goes or stays
 * by what it holds alone, nothing is said of the carry's other trees
 * or of its hypha's temporary folder, and a path the carry left no
 * tree at lets nothing go.
 */

import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { leftAt, noTreeAt } from "../../../../lib/internal/carry/settle.ts";
import { git } from "../../../support/git-fixture.ts";
import { commit, folder, removeAll } from "./support/machines.ts";
import {
	carriedAway,
	recordedIn,
	roomTree,
	SESSION,
	settledSaid,
	stateOf,
	worktreeIn,
} from "./support/settling.ts";

const HYPHA = "QEST-20261203-NAMED1";

const made: string[] = [];
afterEach(() => removeAll(made));

/**
 * A machine a session left two worktrees on, `~/trees/app-topic` and
 * `~/trees/app-other`, both carried away whole; and the folder its
 * hypha's scratch lies in.
 */
async function leftTwo() {
	const home = folder(made, "home");
	const topic = await worktreeIn(made, home);
	const other = join(home, "trees", "app-other");
	await git(
		join(home, "src", "app"),
		"worktree",
		"add",
		"-q",
		"-b",
		"other",
		other,
	);
	const scratches = folder(made, "scratch");
	const at = { home, from: join(scratches, HYPHA, "handover", "kestrel") };
	await carriedAway(at, HYPHA, [topic, other]);
	return { at, topic, other, scratches };
}

describe("settling the one tree a session names", () => {
	it("lets it go by its whole path and says nothing of the carry's other trees", async () => {
		const { at, topic, other } = await leftTwo();

		const { whole, lines, forgot } = await settledSaid(at, { tree: topic });

		expect(lines).toEqual([
			{ kind: "tree", path: "~/trees/app-topic", did: "let go" },
			{ kind: "settled", session: SESSION, let: 1 },
		]);
		expect(whole, "it settled").toBe(true);
		expect(forgot, "its record alone is dropped").toEqual([topic]);
		expect(existsSync(topic), "the named tree is gone").toBe(false);
		expect(existsSync(other), "the other stands").toBe(true);
	});

	it("takes the path as the carry's done file names it too", async () => {
		const { at, other } = await leftTwo();

		const { lines } = await settledSaid(at, { tree: "~/trees/app-other/" });

		expect(lines).toEqual([
			{ kind: "tree", path: "~/trees/app-other", did: "let go" },
			{ kind: "settled", session: SESSION, let: 1 },
		]);
		expect(existsSync(other), "it is gone").toBe(false);
	});

	it("lets it go though another of the carry's trees holds work the carry lacks", async () => {
		const { at, topic, other } = await leftTwo();
		await commit(other, "later.txt", "after the carry\n");

		const { whole, lines } = await settledSaid(at, { tree: topic });

		expect(whole, "it settled").toBe(true);
		expect(lines.map((line) => line.kind)).toEqual(["tree", "settled"]);
		expect(existsSync(topic), "the named tree is gone").toBe(false);
		expect(
			existsSync(join(other, "later.txt")),
			"the other's work stands",
		).toBe(true);
	});

	it("keeps it with why where it holds work the carry lacks, and ends failed", async () => {
		const { at, topic } = await leftTwo();
		await commit(topic, "later.txt", "after the carry\n");

		const { whole, lines } = await settledSaid(at, { tree: topic });

		expect(whole, "it didn't settle").toBe(false);
		expect(lines).toEqual([
			{
				kind: "tree",
				path: "~/trees/app-topic",
				did: "kept",
				why: expect.stringMatching(/commits since the carry/u),
			},
			{
				kind: "failed",
				why: expect.stringContaining("hold work the carry lacks"),
			},
		]);
		expect(existsSync(join(topic, "later.txt")), "nothing was lost").toBe(true);
	});

	it("lets nothing go for a path the carry left no tree at, naming those it left", async () => {
		const { at, topic, other } = await leftTwo();
		const asked = join(at.home, "src", "app");

		const { whole, lines } = await settledSaid(at, { tree: asked });

		expect(whole, "it didn't settle").toBe(false);
		expect(lines).toEqual([
			{
				kind: "failed",
				why: `This machine's record of session ${SESSION}'s carry names no tree at ${asked}, so none is let go; name one of those it left: ~/trees/app-topic, ~/trees/app-other.`,
			},
		]);
		expect(existsSync(topic) && existsSync(other), "both stand").toBe(true);
	});

	it("lets go a cloud room's tree named by its whole path, written down as it goes", async () => {
		const at = await roomTree(made, HYPHA);
		await carriedAway(at, HYPHA, [at.tree]);

		const { whole, lines } = await settledSaid(at, {
			tree: at.tree,
			room: { trees: at.trees },
		});

		expect(lines).toEqual([
			{ kind: "tree", path: at.tree, did: "let go" },
			{ kind: "settled", session: SESSION, let: 1 },
		]);
		expect(whole, "it settled").toBe(true);
		expect(existsSync(at.top), "the tree's folder is gone").toBe(false);
		expect(recordedIn(stateOf(at)), "its going is in the record").toEqual([
			{ path: at.tree, did: "going" },
			{ path: at.tree, did: "let go" },
		]);
	});

	it("keeps it where a tree of the same carry inside it holds work the carry lacks", async () => {
		const home = folder(made, "home");
		const topic = await worktreeIn(made, home);
		const checkout = join(home, "src", "app");
		const inner = join(topic, "lab");
		// Passed over by git in the outer tree, so that one reads whole.
		writeFileSync(join(checkout, ".git", "info", "exclude"), "/lab/\n");
		await git(checkout, "worktree", "add", "-q", "-b", "lab", inner);
		const from = join(folder(made, "scratch"), HYPHA, "handover", "kestrel");
		const at = { home, from };
		await carriedAway(at, HYPHA, [topic, inner]);
		await commit(inner, "later.txt", "after the carry\n");

		const { whole, lines } = await settledSaid(at, { tree: topic });

		expect(lines).toEqual([
			{
				kind: "tree",
				path: "~/trees/app-topic",
				did: "kept",
				why: expect.stringMatching(
					/^A tree of the same carry lies inside it, ~\/trees\/app-topic\/lab, and is kept \(It has commits since the carry.*\), so this one stays with it\.$/u,
				),
			},
			{
				kind: "failed",
				why: expect.stringContaining("hold work the carry lacks"),
			},
		]);
		expect(whole, "it didn't settle").toBe(false);
		expect(existsSync(join(inner, "later.txt")), "nothing was lost").toBe(true);
	});

	it("says why a checkout of its own stays, and settles with none let go", async () => {
		const home = folder(made, "home");
		await worktreeIn(made, home);
		const checkout = join(home, "src", "app");
		const from = join(folder(made, "scratch"), HYPHA, "handover", "kestrel");
		const at = { home, from };
		await carriedAway(at, HYPHA, [checkout]);

		const { whole, lines } = await settledSaid(at, { tree: checkout });

		expect(lines).toEqual([
			{
				kind: "tree",
				path: "~/src/app",
				did: "stays",
				why: "It is a checkout of its own, which a settle leaves to whoever made it; only a worktree, or a hypha's own tree on a cloud room, goes.",
			},
			{ kind: "settled", session: SESSION, let: 0 },
		]);
		expect(whole, "it settled").toBe(true);
		expect(existsSync(checkout), "it stands").toBe(true);
	});

	it("leaves the hypha's temporary folder unnamed and standing, for a settle of the whole carry to take", async () => {
		const home = folder(made, "home");
		const topic = await worktreeIn(made, home);
		const scratches = folder(made, "scratch");
		const scratch = join(scratches, HYPHA);
		const kept = join(scratch, "tmp", "core");
		mkdirSync(join(scratch, "tmp"), { recursive: true });
		writeFileSync(kept, "dump");
		const at = { home, from: join(scratch, "handover", "kestrel") };
		await carriedAway(at, HYPHA, [topic], scratch);
		const temp = { roots: [scratches], state: stateOf(at) };
		const scratchOf = (lines: readonly { kind: string }[]) =>
			lines.filter((line) => line.kind === "scratch");

		const named = await settledSaid(at, { tree: topic, temp });
		const first = await settledSaid(at, { temp });
		const stood = existsSync(kept);
		const second = await settledSaid(at, { temp });

		expect(named.lines.map((line) => line.kind)).toEqual(["tree", "settled"]);
		expect(
			scratchOf(first.lines),
			"the whole carry's settle is the machine's first to name it",
		).toEqual([expect.objectContaining({ did: "listed" })]);
		expect(stood, "it stood until a whole settle after that").toBe(true);
		expect(scratchOf(second.lines), "which takes it").toEqual([
			expect.objectContaining({ did: "let go" }),
		]);
		expect(existsSync(kept), "it is gone").toBe(false);
	});
});

describe("the trees a carry left at a path asked of", () => {
	const trees = [
		{ path: "~/trees/app-topic" },
		{ path: "/made/trees/w-x/src" },
	];

	it("are those named so within home, or by the whole path, a closing slash aside", () => {
		const found = (asked: string) =>
			leftAt(trees, "/home/kestrel", asked).map((tree) => tree.path);

		expect(found("/home/kestrel/trees/app-topic")).toEqual([
			"~/trees/app-topic",
		]);
		expect(found("~/trees/app-topic/")).toEqual(["~/trees/app-topic"]);
		expect(found("/made/trees/w-x/src")).toEqual(["/made/trees/w-x/src"]);
	});

	it.each([
		["a folder above one", "/home/kestrel/trees"],
		["a folder inside one", "/home/kestrel/trees/app-topic/src"],
		["a path from another folder", "trees/app-topic"],
		["a path that climbs", "/home/kestrel/trees/x/../app-topic"],
		["a path that stays in place", "/home/kestrel/trees/./app-topic"],
		["a doubled slash", "/home/kestrel//trees/app-topic"],
		["home alone", "~"],
		["the root", "/"],
		["no path", ""],
	])("are none for %s", (_what, asked) => {
		expect(leftAt(trees, "/home/kestrel", asked)).toEqual([]);
	});
});

describe("why nothing is let go for a path the carry left no tree at", () => {
	const named = (count: number) =>
		Array.from({ length: count }, (_, at) => ({ path: `~/trees/t${at + 1}` }));

	it("names at most four of the trees it left, and how many more", () => {
		expect(noTreeAt("s-1", "/x", named(6))).toBe(
			"This machine's record of session s-1's carry names no tree at /x, so none is let go; name one of those it left: ~/trees/t1, ~/trees/t2, ~/trees/t3, ~/trees/t4 and 2 more.",
		);
	});

	it("says the carry left none where it left none", () => {
		expect(noTreeAt("s-1", "/x", [])).toBe(
			"This machine's record of session s-1's carry names no tree at /x, so none is let go; it left none here.",
		);
	});

	it("shows what a path holds that draws as nothing, in the path asked and in those left", () => {
		const why = noTreeAt("s-1", "/x\u001b[8m", [{ path: "~/a\nb" }]);

		expect(why).toContain("no tree at /x\\x1b[8m,");
		expect(why).toContain("those it left: ~/a\\x0ab.");
	});
});
