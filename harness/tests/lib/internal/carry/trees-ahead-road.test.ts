/**
 * The road a session's trees go by beside a pass ahead, through
 * real git (lib/internal/carry/trees-ahead-road.ts): what a pass
 * names on the machine the session runs on is what the machine it
 * is sent to cuts.
 */

import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	type TreesAheadAt,
	treesCutBeside,
} from "../../../../lib/internal/carry/trees-ahead-asked.ts";
import {
	type NamingAt,
	treesNamedFor,
} from "../../../../lib/internal/carry/trees-ahead-road.ts";
import { git } from "../../../support/git-fixture.ts";
import { QUEST, SESSION } from "./support/arriving.ts";
import { roomy, standingAhead } from "./support/cut-ahead.ts";
import {
	bareOrigin,
	cloneAt,
	exec,
	folder,
	removeAll,
	worktreesOf,
} from "./support/machines.ts";
import { TREES } from "./support/room.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const WHOSE = { quest: QUEST, session: SESSION };

/**
 * Kestrel, where a session holds `count` worktrees of an origin,
 * and osprey, which holds a checkout of it: how its trees are named
 * on the one and where they are cut on the other.
 */
async function twoMachines(count: number) {
	const origin = await bareOrigin(made);
	const leaving = folder(made, "leaving");
	const checkout = await cloneAt(origin, join(leaving, "src", "origin"));
	const { trees } = await worktreesOf(checkout, join(leaving, TREES), count);
	const naming: NamingAt = {
		exec,
		home: leaving,
		trees: join(leaving, TREES),
		taken: async () => trees,
	};
	const home = folder(made, "arriving");
	const there = await cloneAt(origin, join(home, "src", "origin"));
	const landing: TreesAheadAt = {
		exec,
		home,
		trees: join(home, TREES),
		workspaces: folder(made, "scratch"),
		records: folder(made, "state"),
		machine: "osprey",
		now: Date.now(),
		disk: roomy,
	};
	const main = await git(there, "rev-parse", "origin/main");
	return { naming, home, landing, main };
}

describe("a session's trees, by the road a pass ahead calls", () => {
	it("are cut where the pass is laid as the machine they stand on named them, each at the commit its branch stands on", async () => {
		const { naming, home, landing, main } = await twoMachines(2);

		const trees = await treesNamedFor(WHOSE, naming);
		const said = await treesCutBeside(
			{ ...WHOSE, from: "kestrel", trees },
			landing,
		);

		expect(said).toMatchObject({ cut: 2, stands: 0, left: 0 });
		for (const name of ["app-0", "app-1"]) {
			expect(await standingAhead(home, name)).toEqual({
				branch: "none",
				head: main,
				changed: "",
			});
		}
	}, 60_000);

	it("are taken away again where the next pass names none", async () => {
		const { naming, landing } = await twoMachines(1);
		const trees = await treesNamedFor(WHOSE, naming);
		await treesCutBeside({ ...WHOSE, from: "kestrel", trees }, landing);

		const said = await treesCutBeside({ ...WHOSE, from: "kestrel" }, landing);

		expect(said).toMatchObject({ cut: 0, taken: 1, kept: 0 });
	}, 60_000);

	it("are named as none where the session holds none a landing could cut, or they can't be read", async () => {
		const { naming } = await twoMachines(0);

		expect(await treesNamedFor(WHOSE, naming)).toBeUndefined();
		expect(
			await treesNamedFor(WHOSE, {
				...naming,
				taken: () => Promise.reject(new Error("the records are being read")),
			}),
		).toBeUndefined();
	}, 60_000);

	it("are not cut on the machine their session runs on", async () => {
		const { landing } = await twoMachines(0);

		await expect(
			treesCutBeside({ ...WHOSE, from: "osprey" }, landing),
		).rejects.toThrow(
			`${SESSION} runs on osprey, this machine, where its trees stand already`,
		);
	}, 60_000);
});
