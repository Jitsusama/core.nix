/**
 * What the sweeper's pass over hyphae's trees is asked by, what its
 * runner hands it, and which providers of a hypha's trees it loads
 * from the modules the machine names.
 */

import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { EndedTreesAsking } from "../../extensions/quest-workflow/sessions/trees/ended-trees-swept.ts";
import { freesNothingFor } from "../../extensions/work-integration/node-word-frees.ts";
import { loadHyphaTreeProviders } from "../../extensions/work-integration/sweep-provider-modules.ts";
import {
	clearTreeProviders,
	listTreeProviders,
} from "../../lib/core/tree/index.ts";
import {
	hyphaTreesAsked,
	hyphaTreesRun,
} from "../../scripts/pi-sweep-hypha-trees.ts";

let root: string;
let told: string[];

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "sweep-hypha-trees-"));
	told = [];
	clearTreeProviders();
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
	clearTreeProviders();
});

/** A module at a path of its own that says `source`. */
function moduleSaying(name: string, source: string): string {
	const path = join(root, `${name}.mjs`);
	writeFileSync(path, source);
	return path;
}

/** The ids of the providers of hyphae's trees loaded, in order. */
const loaded = () =>
	listTreeProviders()
		.map((one) => one.id)
		.sort();

const load = (modules: string | undefined) =>
	loadHyphaTreeProviders(modules, 5000, (line) => told.push(line));

/** A module giving one provider of hyphae's trees under `id`. */
const giving = (id: string) =>
	`export default () => [];
export const hyphaTreeProviders = () => [{
	id: ${JSON.stringify(id)}, priority: 50, appliesTo: () => false,
	create: async () => ({ path: "", providerId: ${JSON.stringify(id)} }),
	release: async () => {},
}];
`;

describe("the sweeper's pass over hyphae's trees", () => {
	it("is asked for alone, to take or only to list, and not by a plain sweep", () => {
		expect(hyphaTreesAsked(["--hypha-trees"])).toEqual({ listOnly: false });
		expect(hyphaTreesAsked(["--hypha-trees=list"])).toEqual({
			listOnly: true,
		});
		expect(
			hyphaTreesAsked(["--hypha-trees=lst"]),
			"a mistyped ask to list lists, and takes nothing",
		).toEqual({ listOnly: true });
		expect(hyphaTreesAsked([])).toBeUndefined();
		expect(hyphaTreesAsked(["--session-folders"])).toBeUndefined();
	});

	it("hands the pass the tree sweep's check of how a node's word is asked, without which it takes nothing", async () => {
		const askings: EndedTreesAsking[] = [];
		const env = { XDG_RUNTIME_DIR: root };

		const exit = await hyphaTreesRun({
			env,
			listOnly: true,
			loadWithinMs: 5000,
			tell: (line) => told.push(line),
			between: async () => undefined,
			questsRoot: async () => join(root, "quests"),
			pass: async (asking) => {
				askings.push(asking);
			},
		});

		expect(exit).toBe(0);
		expect(askings).toHaveLength(1);
		expect(askings[0]?.frees).toBe(freesNothingFor);
		expect(askings[0]).toMatchObject({
			env,
			listOnly: true,
			questsRoot: join(root, "quests"),
		});
	});

	it("loads the harness's own provider where no module is named", async () => {
		await load(undefined);

		expect(loaded()).toEqual(["git-worktree"]);
		expect(told).toEqual([]);
	});

	it("loads the providers of hyphae's trees a module gives beside its own", async () => {
		await load(moduleSaying("kestrel", giving("kestrel-tree")));

		expect(loaded()).toEqual(["git-worktree", "kestrel-tree"]);
		expect(told).toEqual([]);
	});

	it("takes a module that gives none as no fault", async () => {
		await load(moduleSaying("plain", "export default () => [];\n"));

		expect(loaded()).toEqual(["git-worktree"]);
		expect(told).toEqual([]);
	});

	it("passes over a module whose export gives what is no provider, saying so, and loads the rest", async () => {
		const odd = moduleSaying(
			"odd",
			"export const hyphaTreeProviders = () => [{ id: 'half' }];\n",
		);
		const whole = moduleSaying("osprey", giving("osprey-tree"));

		await load(`${odd}:${whole}`);

		expect(loaded()).toEqual(["git-worktree", "osprey-tree"]);
		expect(told).toEqual([
			`passed over the hypha tree providers of ${odd}: its hyphaTreeProviders export gave something that is no provider of a hypha's trees; the trees they cut stay until a run loads them`,
		]);
	});

	it("loads no module named by a path that isn't absolute", async () => {
		await load("relative/providers.mjs");

		expect(loaded()).toEqual(["git-worktree"]);
		expect(told).toEqual([
			"passed over the hypha tree providers of relative/providers.mjs: it isn't an absolute path; the trees they cut stay until a run loads them",
		]);
	});
});
