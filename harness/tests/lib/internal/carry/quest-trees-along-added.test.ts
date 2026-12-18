/**
 * Which trees a hypha added go with its last session to leave: one
 * its own record of adding names, where every session that record
 * names has left and the tree lies where an arrival puts one by its
 * name.
 */

import { mkdirSync, renameSync, symlinkSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { roomTreesLink } from "../../../../lib/internal/carry/arrival-place.ts";
import {
	type AlongPlaces,
	questTreesAlong,
} from "../../../../lib/internal/carry/quest-trees-along.ts";
import { holdAddedTree } from "../../../../lib/internal/quest/workspace/added-tree.ts";
import {
	alongMachine,
	holds,
	lists,
	OTHER,
	QUEST,
	QUIT,
	recorded,
} from "./support/along.ts";
import { folder, removeAll } from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A machine's stores, and the folder its hyphae's added trees are written down in. */
function machine(): AlongPlaces & { readonly added: string } {
	return { ...alongMachine(made), added: folder(made, "added") };
}

/** The link a home reaches a room's shared trees by, as the suite's layout tells it. */
const ROOM_TREES_LINK = roomTreesLink() ?? [];

/** Where a room's sessions share their trees, as a home reaches it. */
const SHARED = ROOM_TREES_LINK.join("/");

/** A tree as a heavy provider cuts one under `at`'s home: a folder among the shared trees holding its checkout in src. */
function heavy(at: AlongPlaces, name: string): string {
	const path = join(at.home, ...ROOM_TREES_LINK, name);
	mkdirSync(join(path, "src", ".git"), { recursive: true });
	return path;
}

/** A tree as the built-in provider cuts one under `at`'s home: in the hidden folder of a checkout. */
function hidden(at: AlongPlaces, name: string): string {
	const path = join(at.home, "src", "app", ".worktrees", name);
	mkdirSync(join(path, ".git"), { recursive: true });
	return path;
}

const NO_RECORD =
	"no tree record of this machine names it, so only its hypha's README says it is the hypha's";

describe("a tree its hypha added", () => {
	it("goes with the session that added it, the hypha's last here, by the folder its checkout stands in", async () => {
		const at = machine();
		const added = heavy(at, "added");
		lists(at, QUEST, [added]);
		recorded(at, "s-adder", QUEST);
		holdAddedTree(added, "s-adder", at.added);

		expect(await questTreesAlong(QUEST, "s-adder", [], at)).toEqual({
			go: [join(added, "src")],
			left: [],
		});
	});

	it("goes with the hypha's last session once the one that added it quit", async () => {
		const at = machine();
		const added = heavy(at, "added");
		lists(at, QUEST, [added]);
		recorded(at, "s-adder", QUEST, QUIT);
		recorded(at, "s-last", QUEST);
		holdAddedTree(added, "s-adder", at.added);

		expect(await questTreesAlong(QUEST, "s-last", [], at)).toEqual({
			go: [join(added, "src")],
			left: [],
		});
	});

	it("stays while the session that added it, on another hypha since, is still here", async () => {
		const at = machine();
		const added = heavy(at, "added");
		lists(at, QUEST, [added]);
		recorded(at, "s-adder", OTHER);
		recorded(at, "s-last", QUEST);
		holdAddedTree(added, "s-adder", at.added);

		expect(await questTreesAlong(QUEST, "s-last", [], at)).toEqual({
			go: [],
			left: [
				{
					path: join(added, "src"),
					why: "session s-adder holds it and isn't known to have left this machine",
				},
			],
		});
	});

	it("stays where it lies in a checkout's hidden folder, which no arrival takes a tree in", async () => {
		const at = machine();
		const added = hidden(at, "added");
		lists(at, QUEST, [added]);
		recorded(at, "s-adder", QUEST);
		holdAddedTree(added, "s-adder", at.added);

		expect(await questTreesAlong(QUEST, "s-adder", [], at)).toEqual({
			go: [],
			left: [
				{
					path: added,
					why: `it lies at ~/src/app/.worktrees/added, where no machine puts a tree that arrives: one is taken by its name only at ~/${SHARED}, as a tree there or its src`,
				},
			],
		});
	});

	it("goes from wherever it lies once a record of the work tool's names it too", async () => {
		const at = machine();
		const added = hidden(at, "added");
		lists(at, QUEST, [added]);
		recorded(at, "s-adder", QUEST);
		holdAddedTree(added, "s-adder", at.added);
		holds(at, added, ["s-adder"]);

		expect(await questTreesAlong(QUEST, "s-adder", [], at)).toEqual({
			go: [added],
			left: [],
		});
	});

	it("stays, as one no record names, once a link stands where it was added", async () => {
		const at = machine();
		const added = heavy(at, "added");
		const another = heavy(at, "another");
		lists(at, QUEST, [added]);
		recorded(at, "s-adder", QUEST);
		holdAddedTree(added, "s-adder", at.added);
		renameSync(added, join(at.home, "moved-aside"));
		symlinkSync(another, added);

		expect(await questTreesAlong(QUEST, "s-adder", [], at)).toEqual({
			go: [],
			left: [{ path: join(added, "src"), why: NO_RECORD }],
		});
	});

	it("stays, as one no record names, where the records of added trees aren't read", async () => {
		const { added: unread, ...at } = machine();
		const added = heavy(at, "added");
		lists(at, QUEST, [added]);
		recorded(at, "s-adder", QUEST);
		holdAddedTree(added, "s-adder", unread);

		expect(await questTreesAlong(QUEST, "s-adder", [], at)).toEqual({
			go: [],
			left: [{ path: join(added, "src"), why: NO_RECORD }],
		});
	});

	it("is not taken by its record alone: one its hypha's README doesn't list is asked of by nobody", async () => {
		const at = machine();
		const added = heavy(at, "added");
		lists(at, QUEST, []);
		recorded(at, "s-adder", QUEST);
		holdAddedTree(added, "s-adder", at.added);

		expect(await questTreesAlong(QUEST, "s-adder", [], at)).toEqual({
			go: [],
			left: [],
		});
	});
});
