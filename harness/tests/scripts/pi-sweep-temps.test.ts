/**
 * What the sweeper's pass over sealed hyphae's temporary folders is
 * asked by, what its runner hands it, and what the runner reads of
 * every hypha's record for it.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { NodeSight } from "../../extensions/quest-workflow/sessions/lanes-node.ts";
import { freesNothingFor } from "../../extensions/work-integration/node-word-frees.ts";
import { everyRealmsDir } from "../../lib/internal/paths.ts";
import type { TempsSweptAsking } from "../../lib/internal/quest/workspace/temps-swept.ts";
import {
	hyphaeRead,
	tempsAsked,
	tempsRun,
} from "../../scripts/pi-sweep-temps.ts";

const DONE = "QEST-20261201-AAAAAA";
const LIVE = "QEST-20261201-BBBBBB";
const TORN = "QEST-20261201-CCCCCC";

let root: string;
let told: string[];

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "sweep-temps-"));
	told = [];
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

/** A hypha's record of this status under `store`. */
function hypha(store: string, id: string, status: string): void {
	const dir = join(store, id);
	mkdirSync(dir, { recursive: true });
	writeFileSync(
		join(dir, "README.md"),
		[
			"---",
			`id: ${id}`,
			"kind: quest",
			"parent: null",
			`status: ${status}`,
			"priority: active",
			"rank: 1",
			"started: 2026-12-01",
			"updated: 2026-12-01",
			"aliases: []",
			"sessions: []",
			"---",
			"",
			"# A Hypha",
			"",
		].join("\n"),
	);
}

describe("the sweeper's pass over sealed hyphae's temporary folders", () => {
	it("is asked for alone, to take or only to list, and not by a plain sweep", () => {
		expect(tempsAsked(["--temp-folders"])).toEqual({ listOnly: false });
		expect(tempsAsked(["--temp-folders=list"])).toEqual({ listOnly: true });
		expect(
			tempsAsked(["--temp-folders=lst"]),
			"a mistyped ask to list lists, and takes nothing",
		).toEqual({ listOnly: true });
		expect(
			tempsAsked(["--temp-folders", "list"]),
			"a word that is no flag after it lists, and takes nothing",
		).toEqual({ listOnly: true });
		expect(tempsAsked(["--temp-folders", "--other"])).toEqual({
			listOnly: false,
		});
		expect(tempsAsked([])).toBeUndefined();
		expect(tempsAsked(["--hypha-trees"])).toBeUndefined();
	});

	it("hands the pass the folder, the hyphae's records and whether only to list", async () => {
		const store = join(root, "hyphae");
		hypha(store, DONE, "concluded");
		const askings: TempsSweptAsking[] = [];

		const exit = await tempsRun(true, (line) => told.push(line), {
			env: { XDG_RUNTIME_DIR: root },
			questsRoot: async () => store,
			temps: join(root, "temps"),
			pass: async (asking) => {
				askings.push(asking);
			},
		});

		expect(exit).toBe(0);
		expect(askings).toHaveLength(1);
		expect(askings[0]).toMatchObject({
			temps: join(root, "temps"),
			listOnly: true,
		});
		const read = await askings[0]?.hyphae();
		expect(read instanceof Map && read.get(DONE)).toEqual({
			status: "concluded",
			records: store,
			trees: [],
		});
	});

	it("asks the node with the tree sweep's check of how its word is asked, without which no word lets a folder go", async () => {
		const askings: TempsSweptAsking[] = [];
		const sights: NodeSight[] = [];
		const env = { XDG_RUNTIME_DIR: root };

		await tempsRun(true, (line) => told.push(line), {
			env,
			questsRoot: async () => join(root, "hyphae"),
			temps: join(root, "temps"),
			pass: async (asking) => {
				askings.push(asking);
			},
			says: async (sight, ids) => {
				sights.push(sight);
				return `asked of ${ids.length}`;
			},
		});
		const word = await askings[0]?.nodeSays(["a", "b"]);

		expect(word).toBe("asked of 2");
		expect(sights[0]?.frees).toBe(freesNothingFor);
		expect(sights[0]?.env).toBe(env);
	});

	it("only lists, saying the hold first, while the file that holds the machine's whole sweep stands, and stands down for one laid under it", async () => {
		const hold = join(root, "sweep-list-only");
		const asked: { listOnly: boolean; down: (string | undefined)[] }[] = [];
		const run = () =>
			tempsRun(false, (line) => told.push(line), {
				env: {},
				questsRoot: async () => join(root, "hyphae"),
				temps: join(root, "temps"),
				state: root,
				pass: async (asking) => {
					const before = await asking.standsDownFor?.();
					writeFileSync(hold, "sixteen days off\n");
					const after = await asking.standsDownFor?.();
					asked.push({ listOnly: asking.listOnly, down: [before, after] });
				},
			});

		expect(await run(), "a pass the hold is laid under").toBe(0);
		expect(await run(), "a pass begun under the hold").toBe(0);

		const laid = `the hold laid at ${hold}`;
		expect(asked).toEqual([
			{ listOnly: false, down: [undefined, laid] },
			{ listOnly: true, down: [laid, laid] },
		]);
		expect(told).toEqual([
			`temporary folders: this machine's sweep is held to listing, so this pass takes nothing, while ${hold} stands, which says: sixteen days off; a pass once that file is removed takes as before.`,
		]);
	});

	it("says a pass that failed took nothing more, and exits 1", async () => {
		const exit = await tempsRun(false, (line) => told.push(line), {
			questsRoot: async () => join(root, "hyphae"),
			temps: join(root, "temps"),
			pass: async () => {
				throw new Error("the disk went");
			},
		});

		expect(exit).toBe(1);
		expect(told).toEqual([
			"temporary folders: this machine's pass failed and took nothing more (the disk went); a pass after this one judges them afresh.",
		]);
	});
});

describe("what the sweeper reads of every hypha's record", () => {
	it("says each hypha's status and the store its record lies in", () => {
		const store = join(root, "hyphae");
		hypha(store, DONE, "concluded");
		hypha(store, LIVE, "active");

		const read = hyphaeRead(store);

		expect(read instanceof Map && [...read].sort()).toEqual([
			[DONE, { status: "concluded", records: store, trees: [] }],
			[LIVE, { status: "active", records: store, trees: [] }],
		]);
	});

	it("says a hypha is under way where any store's copy says so, and names its trees whichever machine they say", () => {
		const store = join(root, "hyphae");
		hypha(store, DONE, "concluded");
		const [realm = ""] = everyRealmsDir("data", "quest-workflow");
		const other = join(realm, "quests");
		mkdirSync(join(other, DONE), { recursive: true });
		writeFileSync(
			join(other, DONE, "README.md"),
			`---\nid: ${DONE}\nkind: quest\nstatus: active\npriority: active\n` +
				"rank: 1\nstarted: 2026-07-31\nupdated: 2026-07-31\n" +
				"trees:\n  - path: /trees/moved\n    providerId: git-worktree\n" +
				"    repoRoot: /trees/moved\n    origin: scaffolded\n    host: osprey\n" +
				"---\n\n# A Hypha\n\n## Summary\n\nOne with a tree.\n",
		);

		try {
			const read = hyphaeRead(store);

			expect(read instanceof Map ? read.get(DONE) : read).toEqual({
				status: "active",
				records: other,
				trees: ["/trees/moved"],
			});
		} finally {
			rmSync(join(other, DONE), { recursive: true, force: true });
		}
	});

	it("says why where the store isn't there, so no hypha reads as one with no record", () => {
		const read = hyphaeRead(join(root, "never-made"));

		expect("unread" in read && read.unread).toMatch(/never-made/);
	});

	it("says why where one hypha's record can't be read, since it may be the sealed one undone", () => {
		const store = join(root, "torn");
		hypha(store, DONE, "concluded");
		mkdirSync(join(store, TORN));
		writeFileSync(join(store, TORN, "README.md"), "no front matter here\n");

		const read = hyphaeRead(store);

		expect("unread" in read, "it says why and no hypha").toBe(true);
	});
});
