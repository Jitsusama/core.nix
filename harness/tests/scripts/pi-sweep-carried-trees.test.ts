/**
 * What the sweeper's pass over the trees a carry brought is asked by.
 * What the pass does is told in `tests/core/work/carried-swept.test.ts`.
 */

import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { freesNothingFor } from "../../extensions/work-integration/node-word-frees.ts";
import { ASIDE_CHECKOUTS } from "../../lib/core/work/kept-work/aside-refs.ts";
import { stateDir } from "../../lib/internal/paths.ts";
import {
	carriedTreesAsked,
	carriedTreesRun,
} from "../../scripts/pi-sweep-carried-trees.ts";
import { scratchFolder } from "../support/firings-scratch.ts";

const scratch = scratchFolder("carried-run-");

afterEach(() => {
	vi.unstubAllEnvs();
});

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

	it("notes a checkout the pass says holds a tree's kept work where the sweep's taking of kept work reads it", async () => {
		const checkout = "/checkouts/of-a-case/that-holds-kept-work";

		const exit = await carriedTreesRun({
			env: {},
			listOnly: false,
			tell: () => undefined,
			between: async () => undefined,
			questsRoot: async () => "/hyphae",
			pass: async (asking) => {
				asking.asides?.(checkout);
			},
		});

		expect(exit).toBe(0);
		const notes = join(stateDir("work"), ASIDE_CHECKOUTS);
		expect(
			readdirSync(notes)
				.filter((name) => name.endsWith(".json"))
				.map((name) => JSON.parse(readFileSync(join(notes, name), "utf8"))),
		).toContainEqual({ checkout });
	});

	it("lets the pass hear a note that can't be written, since it puts nothing aside in a checkout it couldn't note", async () => {
		// A plain file where the machine's state would lie: no folder
		// of notes can be made under it.
		const noFolder = join(scratch(), "state");
		writeFileSync(noFolder, "");
		vi.stubEnv("XDG_STATE_HOME", noFolder);
		let heard: unknown;

		await carriedTreesRun({
			env: {},
			listOnly: false,
			tell: () => undefined,
			between: async () => undefined,
			questsRoot: async () => "/hyphae",
			pass: async (asking) => {
				try {
					asking.asides?.("/checkouts/of-a-case/that-can't-be-noted");
				} catch (error) {
					heard = error;
				}
			},
		});

		expect(heard).toBeInstanceOf(Error);
	});
});
