/**
 * A tree a hypha added, written down in the work tool's records for
 * the session that added it: what the record says, what it leaves as
 * it was, and what reads it.
 */

import {
	mkdirSync,
	mkdtempSync,
	readdirSync,
	readFileSync,
	realpathSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { QuestResult } from "../../../../../lib/core/quest/verbs/shared.ts";
import {
	holdAddedTree,
	withAddedHeld,
} from "../../../../../lib/internal/quest/workspace/added-tree.ts";
import { brokerTrees } from "../../../../../lib/internal/sandbox/sandbox-trees.ts";
import {
	ADDED,
	isAgentCut,
	treesHeldBy,
} from "../../../../../lib/internal/work-records.ts";

const ADDER = "the-session-that-added-it";

let root: string;
let records: string;
let tree: string;

beforeEach(() => {
	root = realpathSync(mkdtempSync(join(tmpdir(), "added-tree-")));
	records = join(root, "records");
	tree = join(root, "trees", "w-added");
	mkdirSync(tree, { recursive: true });
});
afterEach(() => rmSync(root, { recursive: true, force: true }));

/** Where these cases write a tree down. */
const places = () => ({ records, home: root });

/** The records there are, each as it reads, by file name. */
const filed = (): Record<string, Record<string, unknown>> =>
	Object.fromEntries(
		readdirSync(records)
			.filter((name) => name.endsWith(".json"))
			.map((name) => [
				name,
				JSON.parse(readFileSync(join(records, name), "utf8")),
			]),
	);

/** A `tree-add` answer naming the tree. */
const answer: QuestResult = {
	ok: true,
	message: "Tree ready.",
	details: { tree: { path: "" } },
};

describe("a tree a hypha added is written down", () => {
	it("for the session that added it, as the hypha's own cut, naming no process", async () => {
		expect(await holdAddedTree(tree, ADDER, places())).toBeUndefined();

		const [record, ...more] = Object.values(filed());
		expect(more, "more records than the one").toEqual([]);
		expect(record).toMatchObject({
			path: tree,
			providerId: ADDED,
			sessions: [ADDER],
			identity: {
				shareable: false,
				key: expect.stringMatching(/^hypha-trees-w-added-[0-9a-f]{32}$/),
			},
		});
		expect(record?.owners, "the processes it names").toBeUndefined();
	});

	it("once, however often it is asked", async () => {
		await holdAddedTree(tree, ADDER, places());
		const before = filed();

		expect(await holdAddedTree(tree, ADDER, places())).toBeUndefined();

		expect(filed()).toEqual(before);
	});

	// As where a tree was given back and one cut at its place again.
	it("on the record that names its folder already, which gains the session", async () => {
		await holdAddedTree(tree, "an-earlier-session", places());
		const [name] = Object.keys(filed());

		expect(await holdAddedTree(tree, ADDER, places())).toBeUndefined();

		expect(Object.keys(filed())).toEqual([name]);
		expect(filed()[name ?? ""]?.sessions).toEqual([
			"an-earlier-session",
			ADDER,
		]);
	});

	it("or says what a carry then does, where the records can't be written", async () => {
		// A file where the records' folder would be.
		writeFileSync(records, "");

		const unheld = await holdAddedTree(tree, ADDER, places());

		expect(unheld).toMatch(
			/^A carry of this session leaves this tree here: the work tool's records couldn't be written to say the session holds it \(.+\)\. Push what is committed in it before the session is carried\.$/,
		);
	});
});

describe("what reads the record of a tree a hypha added", () => {
	// What a carry takes as the session's own, and a fence grants it.
	it("names the tree among those its session holds, and no other session's", async () => {
		await holdAddedTree(tree, ADDER, places());

		expect(treesHeldBy(ADDER, records)).toEqual([tree]);
		expect(treesHeldBy("another-session", records)).toEqual([]);
	});

	it("trusts the tree as one the harness cut", async () => {
		await holdAddedTree(tree, ADDER, places());

		expect(isAgentCut(join(tree, "src"), records), "a folder in it").toBe(true);
	});

	// A room's fence grants a lane its own trees folder alone, whatever
	// the records name it on.
	it("grants a fence on a room nothing outside the lane's own trees", async () => {
		const work = join(root, "work");
		await holdAddedTree(tree, ADDER, places());

		const lane = brokerTrees(ADDER, join(work, "lane", "trees"), records, work);

		expect(lane.held).toEqual([]);
	});
});

describe("a tree-add answer, its tree written down", () => {
	const named = (): QuestResult => ({
		...answer,
		details: { tree: { path: tree } },
	});

	it("is answered as it was once the records name the session", async () => {
		expect(await withAddedHeld(named(), ADDER, places())).toEqual(named());
		expect(treesHeldBy(ADDER, records)).toEqual([tree]);
	});

	it("says after it what a carry does, where the records can't be written", async () => {
		writeFileSync(records, "");

		const said = await withAddedHeld(named(), ADDER, places());

		expect(said.ok && said.message).toMatch(
			/^Tree ready\.\n\nA carry of this session leaves this tree here: /,
		);
	});

	it("is left as it was for a refusal, and for a session with no id", async () => {
		const refused: QuestResult = { ok: false, guidance: "Extend a hypha." };

		expect(await withAddedHeld(refused, ADDER, places())).toBe(refused);
		expect(await withAddedHeld(named(), undefined, places())).toEqual(named());
		expect(treesHeldBy(ADDER, records)).toEqual([]);
	});
});
