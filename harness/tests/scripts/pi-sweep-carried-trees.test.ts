/**
 * What the sweeper's pass over the trees a carry brought is asked by.
 * What the pass does is told in `tests/core/work/carried-swept.test.ts`.
 */

import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { freesNothingFor } from "../../extensions/work-integration/node-word-frees.ts";
import {
	carriedTreesAsked,
	carriedTreesRun,
} from "../../scripts/pi-sweep-carried-trees.ts";

describe("the sweeper's pass over the trees a carry brought", () => {
	it("is asked for alone, to take or only to list, and not by a plain sweep", () => {
		expect(carriedTreesAsked(["--carried-trees"])).toEqual({
			listOnly: false,
		});
		expect(carriedTreesAsked(["--carried-trees=list"])).toEqual({
			listOnly: true,
		});
		expect(
			carriedTreesAsked(["--carried-trees=lst"]),
			"a mistyped ask to list lists, and takes nothing",
		).toEqual({ listOnly: true });
		expect(carriedTreesAsked([])).toBeUndefined();
		expect(carriedTreesAsked(["--hypha-trees"])).toBeUndefined();
	});

	it("only lists, saying the hold first, while the file that holds the machine's whole sweep stands, and stands down for one laid under it", async () => {
		const state = mkdtempSync(join(tmpdir(), "carried-held-"));
		const hold = join(state, "sweep-list-only");
		const told: string[] = [];
		const asked: { listOnly: boolean; down: (string | undefined)[] }[] = [];
		const run = () =>
			carriedTreesRun({
				env: {},
				listOnly: false,
				tell: (line) => told.push(line),
				between: async () => undefined,
				questsRoot: async () => "/hyphae",
				state,
				pass: async (asking) => {
					const before = await asking.standsDownFor?.();
					writeFileSync(hold, "sixteen days off\n");
					const after = await asking.standsDownFor?.();
					asked.push({ listOnly: asking.listOnly, down: [before, after] });
				},
			});

		try {
			expect(await run(), "a pass the hold is laid under").toBe(0);
			expect(await run(), "a pass begun under the hold").toBe(0);
		} finally {
			rmSync(state, { recursive: true, force: true });
		}

		const laid = `the hold laid at ${hold}`;
		expect(asked).toEqual([
			{ listOnly: false, down: [undefined, laid] },
			{ listOnly: true, down: [laid, laid] },
		]);
		expect(told).toEqual([
			`carried trees: this machine's sweep is held to listing, so this pass takes nothing, while ${hold} stands, which says: sixteen days off; a pass once that file is removed takes as before.`,
		]);
	});

	it("hands both words the tree sweep's check of how a node's word is asked, without which neither lets a tree go", async () => {
		const env = { XDG_RUNTIME_DIR: "/run/of-a-case" };
		const asked: unknown[] = [];

		const exit = await carriedTreesRun({
			env,
			listOnly: true,
			tell: () => undefined,
			between: async () => undefined,
			questsRoot: async () => "/hyphae",
			pass: async (asking) => {
				await asking.node(["sess-1"]);
				await asking.hyphae([]);
			},
			says: async (sight, sessions) => {
				asked.push({ node: sight, sessions });
				return new Map();
			},
			hyphae: async (asking, trees) => {
				asked.push({ hyphae: asking, trees });
				return { none: "a case reads none", once: "never" };
			},
		});

		expect(exit).toBe(0);
		expect(asked).toEqual([
			{ node: { env, frees: freesNothingFor }, sessions: ["sess-1"] },
			{
				hyphae: { questsRoot: "/hyphae", env, frees: freesNothingFor },
				trees: [],
			},
		]);
	});
});
