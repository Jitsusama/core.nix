/**
 * What a change moved, kept beside how it stands: read from the files
 * its host lists, and asked of once more where a standing kept before
 * says nothing of it.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { keepProposed } from "../../../../lib/mesh/looks/own-changes.ts";
import {
	dueToAsk,
	keepStands,
	type OwnChange,
	ownChanges,
	standsFrom,
} from "../../../../lib/mesh/looks/own-landed.ts";

const QUEST = "QEST-20261201-ABC123";
const NOON = Date.parse("2026-12-08T12:00:00Z");
const MINUTE = 60_000;
const PULL = "https://github.com/acme/widgets/pull/1";

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "own-landed-moves-"));
});
afterEach(() => rmSync(dir, { recursive: true, force: true }));

/** The one change the quest proposed, as kept. */
function kept(): OwnChange {
	const [change] = ownChanges(dir, QUEST);
	if (change === undefined) throw new Error("the change is not kept");
	return change;
}

/** GitHub's answer of one pull request merged onto main, listing `paths`. */
const answer = (paths: readonly string[]) => ({
	data: {
		p0: {
			defaultBranchRef: { name: "main" },
			pullRequest: {
				state: "MERGED",
				baseRefName: "main",
				changedFiles: paths.length,
				files: { nodes: paths.map((path) => ({ path })) },
			},
		},
	},
});

describe("what a change found merged moved", () => {
	it("is read from the files its host lists: the harness's code, none of it, or both", () => {
		const moved = (paths: readonly string[]) => {
			const [stands] = standsFrom(1, answer(paths), NOON);
			return stands !== undefined && "state" in stands
				? stands.moves
				: undefined;
		};

		expect(
			[
				moved(["harness/lib/a.ts"]),
				moved(["flake.nix"]),
				moved(["harness/lib/a.ts", "flake.nix"]),
			],
			"what each answer's files say it moved",
		).toEqual(["code", "system", "both"]);
	});

	// A standing kept before files were asked of says nothing of what
	// the change moved, so nothing could say what it is held against.
	it("is asked of once more where one merged onto trunk says nothing of it", () => {
		keepProposed(dir, QUEST, [PULL]);
		const before = { state: "merged", readAt: NOON, onTrunk: true } as const;
		keepStands(kept(), before);
		const due = () =>
			dueToAsk([kept()], NOON + 61 * MINUTE).pulls.map((one) => one.url);
		const first = due();
		// An answer in flight as it merged never puts it back to open.
		keepStands(kept(), { state: "open", readAt: NOON + 62 * MINUTE });
		const late = kept().stands;
		keepStands(kept(), {
			...before,
			readAt: NOON + 63 * MINUTE,
			moves: "code",
		});

		expect(
			[first, late, kept().stands?.moves, due()],
			"what is due before, what a late open leaves, what the ask kept, what is due after",
		).toEqual([[PULL], before, "code", []]);
	});
});
