/**
 * What a hypha's last session is told, as it leaves, of a tree its
 * hypha still lists where a carry before this one named it at a
 * place of its own: that it went before while it stands there, and
 * nothing once it is gone from there, as a settle leaves it.
 */

import { mkdirSync, realpathSync, rmSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { nameFor } from "../../../../lib/internal/carry/handed-name.ts";
import { withinHome } from "../../../../lib/internal/carry/handover.ts";
import {
	type AlongPlaces,
	questTreesAlong,
} from "../../../../lib/internal/carry/quest-trees-along.ts";
import {
	alongMachine,
	linkedTree,
	lists,
	QUEST,
	recorded,
} from "./support/along.ts";
import { removeAll } from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A cloud room whose carry is told of the work tool's trees under its home. */
function room(): AlongPlaces {
	const at = alongMachine(made);
	return { ...at, trees: join(at.home, "state", "trees"), room: true };
}

/**
 * The hypha's own tree in `at`, cut in a checkout's hidden folder
 * under the hypha's id and listed by its README, and the place a
 * carry names it at, where its last session, come back, holds a tree.
 */
function cutAndCameBack(at: AlongPlaces): { tree: string; place: string } {
	const tree = linkedTree(
		join(at.home, "src", "app", ".worktrees", QUEST.toLowerCase()),
	);
	lists(at, QUEST, [tree]);
	recorded(at, "s-last", QUEST);
	const place = join(at.trees ?? "", nameFor(realpathSync(tree), QUEST));
	mkdirSync(place, { recursive: true });
	return { tree, place };
}

describe("a tree its hypha lists that a carry before named at a place of its own", () => {
	it("is said to have gone before while it stands where it was cut", async () => {
		const at = room();
		const { tree, place } = cutAndCameBack(at);

		const along = await questTreesAlong(QUEST, "s-last", [place], at);

		expect(along, "it stays, and its session is told").toEqual({
			go: [],
			left: [
				{
					path: tree,
					why: `it lies at ~/src/app/.worktrees/${QUEST.toLowerCase()}, and a carry before this one named it at ${withinHome(place, at.home)}, so it isn't taken again: push its branch from where it lies if it holds work since`,
				},
			],
		});
	});

	it("is said nothing of once it is gone from where it was cut", async () => {
		const at = room();
		const { tree, place } = cutAndCameBack(at);
		rmSync(tree, { recursive: true });

		const along = await questTreesAlong(QUEST, "s-last", [place], at);

		expect(along, "nothing lies there to push or to take").toEqual({
			go: [],
			left: [],
		});
	});
});
