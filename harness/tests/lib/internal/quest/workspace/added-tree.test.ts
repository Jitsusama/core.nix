/**
 * A tree a hypha added, written down for the session that added it
 * in a folder of its own: what the record names, when it says
 * nothing, and what a `tree-add` answer says where it couldn't be
 * written.
 */

import {
	mkdirSync,
	mkdtempSync,
	readdirSync,
	realpathSync,
	renameSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { QuestResult } from "../../../../../lib/core/quest/verbs/shared.ts";
import {
	addedTreeDir,
	addedTreesRead,
	holdAddedTree,
	withAddedHeld,
} from "../../../../../lib/internal/quest/workspace/added-tree.ts";
import {
	recordedTrees,
	treeRecordDir,
} from "../../../../../lib/internal/work-records.ts";

const ADDER = "the-session-that-added-it";

let root: string;
let records: string;
let tree: string;

beforeEach(() => {
	root = realpathSync(mkdtempSync(join(tmpdir(), "added-tree-")));
	records = join(root, "added");
	tree = mkdtempSync(join(root, "w-added-"));
});
afterEach(() => rmSync(root, { recursive: true, force: true }));

/** The record files there are. */
const files = (): string[] =>
	readdirSync(records).filter((name) => name.endsWith(".json"));

/** A `tree-add` answer naming the tree. */
const answered = (path: string): QuestResult => ({
	ok: true,
	message: "Tree ready.",
	details: { tree: { path } },
});

describe("a tree a hypha added is written down", () => {
	it("for the session that added it, at the folder its checkout stands in", () => {
		expect(holdAddedTree(tree, ADDER, records)).toBeUndefined();

		expect(addedTreesRead(records)).toEqual([
			{ path: tree, sessions: [ADDER] },
		]);
	});

	it("at its src, where the tree is a folder that holds its checkout there", () => {
		mkdirSync(join(tree, "src", ".git"), { recursive: true });

		expect(holdAddedTree(tree, ADDER, records)).toBeUndefined();

		expect(addedTreesRead(records)).toEqual([
			{ path: join(tree, "src"), sessions: [ADDER] },
		]);
	});

	it("by the path the disk has it at, however it was named", () => {
		const linked = join(root, "named-by-a-link");
		symlinkSync(tree, linked);

		expect(holdAddedTree(linked, ADDER, records)).toBeUndefined();

		expect(addedTreesRead(records)).toEqual([
			{ path: tree, sessions: [ADDER] },
		]);
	});

	it("anew for the session that adds one at the same place, naming no earlier one", () => {
		holdAddedTree(tree, "an-earlier-session", records);
		holdAddedTree(tree, ADDER, records);

		expect(addedTreesRead(records)).toEqual([
			{ path: tree, sessions: [ADDER] },
		]);
		expect(files(), "one record of the one folder").toHaveLength(1);
	});

	it("beside the work tool's records and not among them, so nothing that reads those reads it", () => {
		expect(dirname(addedTreeDir())).toBe(dirname(treeRecordDir()));
		expect(addedTreeDir()).not.toBe(treeRecordDir());

		holdAddedTree(tree, ADDER);

		expect(addedTreesRead()).toContainEqual({ path: tree, sessions: [ADDER] });
		expect(recordedTrees().map((one) => one.path)).not.toContain(tree);
	});
});

describe("the record of a tree a hypha added says nothing", () => {
	it("once its folder is gone, and is taken away as the next tree is added", () => {
		holdAddedTree(tree, ADDER, records);
		rmSync(tree, { recursive: true });

		expect(addedTreesRead(records)).toEqual([]);
		expect(files(), "kept until a tree is next added").toHaveLength(1);

		const next = mkdtempSync(join(root, "w-next-"));
		holdAddedTree(next, ADDER, records);

		expect(addedTreesRead(records)).toEqual([
			{ path: next, sessions: [ADDER] },
		]);
		expect(files(), "the gone tree's record with it").toHaveLength(1);
	});

	it("once a link stands where it was, leading to another folder", () => {
		holdAddedTree(tree, ADDER, records);
		const another = mkdtempSync(join(root, "another-"));
		renameSync(tree, join(root, "moved-aside"));
		symlinkSync(another, tree);

		expect(addedTreesRead(records)).toEqual([]);
	});

	it("once a link stands on the way to it", () => {
		const holder = mkdtempSync(join(root, "holder-"));
		const inside = join(holder, "tree");
		mkdirSync(inside);
		holdAddedTree(inside, ADDER, records);
		const another = mkdtempSync(join(root, "another-"));
		mkdirSync(join(another, "tree"));
		renameSync(holder, join(root, "moved-aside"));
		symlinkSync(another, holder);

		expect(addedTreesRead(records)).toEqual([]);
	});

	it("once another folder was made at its place while the first still stands elsewhere", () => {
		holdAddedTree(tree, ADDER, records);
		renameSync(tree, join(root, "moved-aside"));
		mkdirSync(tree);

		expect(addedTreesRead(records)).toEqual([]);
	});

	it.each([
		["no object", "[]"],
		["half written", '{"path": "/x", "sess'],
		["no sessions", (path: string) => JSON.stringify({ path, folder: "1:1" })],
		[
			"sessions that are no list",
			(path: string) =>
				JSON.stringify({ path, sessions: ADDER, folder: "1:1" }),
		],
		[
			"a session that is no text",
			(path: string) =>
				JSON.stringify({ path, sessions: [ADDER, 7], folder: "1:1" }),
		],
		[
			"no word of which folder it was",
			(path: string) => JSON.stringify({ path, sessions: [ADDER] }),
		],
	])("where its file holds %s", (_what, text) => {
		mkdirSync(records, { recursive: true });
		writeFileSync(
			join(records, "written-by-another.json"),
			typeof text === "string" ? text : text(tree),
		);

		expect(addedTreesRead(records)).toEqual([]);
	});

	it("where there is no folder of records at all", () => {
		expect(addedTreesRead(join(root, "never-made"))).toEqual([]);
	});
});

describe("a tree-add answer", () => {
	it("is as it was once the tree is written down", () => {
		const answer = answered(tree);

		expect(withAddedHeld(answer, ADDER, records)).toBe(answer);
		expect(addedTreesRead(records)).toEqual([
			{ path: tree, sessions: [ADDER] },
		]);
	});

	it("is as it was, and nothing is written, for a refusal, a session with no id and an answer that names no tree", () => {
		const refused: QuestResult = { ok: false, guidance: "No." };
		const treeless: QuestResult = { ok: true, message: "Tree ready." };

		expect(withAddedHeld(refused, ADDER, records)).toBe(refused);
		expect(withAddedHeld(answered(tree), undefined, records)).toEqual(
			answered(tree),
		);
		expect(withAddedHeld(treeless, ADDER, records)).toBe(treeless);
		expect(addedTreesRead(records)).toEqual([]);
	});

	it("says what a carry does with the tree, and a way to keep its work, where it couldn't be written down", () => {
		// A file where the records' folder would be made: nothing is
		// written below it, whoever asks.
		writeFileSync(records, "no folder");

		const said = withAddedHeld(answered(tree), ADDER, records);

		expect(said.ok && said.message).toMatch(
			/^Tree ready\.\n\nThis machine couldn't write down that this session added the tree \(.+\), so a carry of its hypha's sessions leaves the tree here\. Push what is committed in it before the last of them is carried\.$/,
		);
	});
});
