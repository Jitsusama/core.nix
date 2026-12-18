/**
 * What `pi-carry` leaves of a quest where it can't see: a session
 * whose pi is counted in a pid namespace the carry wasn't asked from,
 * as another cloud room's is, with the trees it holds.
 */

import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { readHandover } from "../../../../lib/internal/carry/handover.ts";
import { UNSEEN_WHY } from "../../../../lib/internal/carry/rest.ts";
import { git } from "../../../support/git-fixture.ts";
import { commit, removeAll } from "./support/machines.ts";
import {
	carryResting as carry,
	QUEST,
	questHere,
	restingHome,
} from "./support/resting.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** Work at `tree` that nothing else has. */
async function worked(tree: string): Promise<void> {
	await git(tree, "checkout", "-q", "-b", "work");
	await commit(tree, "work.txt", "its work\n");
}

describe("carrying what a hypha's steered sessions left, beside a pi it can't see", () => {
	it("leaves a session whose pi can't be asked after, and the trees it holds, where they are", async () => {
		const { home, trees, into } = await restingHome(made, "kept", "listed");
		await worked(trees.kept ?? "");

		const { whole, said } = await carry(
			home,
			into,
			questHere({
				unseen: ["s-unseen"],
				sessions: new Set(["s-unseen"]),
				held: [{ path: trees.kept ?? "", sessions: ["s-unseen"] }],
				trees: [trees.listed ?? "", trees.kept ?? ""],
			}),
		);

		expect(whole, "a hypha with a session left here is not whole").toBe(false);
		expect(said).toEqual([
			{
				kind: "tree",
				under: "s-unseen",
				path: trees.kept,
				did: "refused",
				why: "its session s-unseen stays here, since whether its pi runs can't be told from the pid namespace asked from; the failed line says what ends that",
			},
			{ kind: "tree", under: QUEST, path: trees.listed, did: "carried" },
			{ kind: "done", files: [join(into, `${QUEST}.done.json`)] },
			{
				kind: "failed",
				why: `one thing was refused, so the carry isn't whole: session s-unseen stays here: ${UNSEEN_WHY}`,
			},
		]);
		expect(
			readHandover(join(into, `${QUEST}.done.json`))?.trees.map(
				(tree) => tree.path,
			),
		).toEqual(["~/src/listed"]);
		expect(
			existsSync(join(into, "s-unseen.done.json")),
			"no done file is written for a session that stays",
		).toBe(false);
	});

	it("leaves nothing of one that carried itself", async () => {
		const { home, trees, into } = await restingHome(made, "listed");
		mkdirSync(into, { recursive: true });
		writeFileSync(
			join(into, "s-unseen.done.json"),
			JSON.stringify({
				session: "s-unseen",
				quest: QUEST,
				cwd: "~/src/listed",
				trees: [],
			}),
		);

		const { whole, said } = await carry(
			home,
			into,
			questHere({
				unseen: ["s-unseen"],
				sessions: new Set(["s-unseen"]),
				trees: [trees.listed ?? ""],
			}),
		);

		expect(said.map((line) => line.kind)).toEqual(["tree", "done"]);
		expect(whole, "a session that went holds nothing back").toBe(true);
	});
});
