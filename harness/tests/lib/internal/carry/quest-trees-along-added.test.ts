/**
 * Which trees a hypha added go with its last session to leave: one
 * its own record of adding names, where every session that record
 * names has left; where it lies where no arrival puts one by its
 * name, at a place of its own in the work tool's trees.
 */

import {
	mkdirSync,
	realpathSync,
	renameSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { roomTreesLink } from "../../../../lib/internal/carry/arrival-place.ts";
import { nameFor } from "../../../../lib/internal/carry/handed-name.ts";
import { withinHome } from "../../../../lib/internal/carry/handover.ts";
import {
	type AlongPlaces,
	questTreesAlong,
} from "../../../../lib/internal/carry/quest-trees-along.ts";
import { holdAddedTree } from "../../../../lib/internal/quest/workspace/added-tree.ts";
import {
	alongMachine,
	holds,
	linkedTree,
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
function machine(): AlongPlaces & {
	readonly added: string;
	readonly handover: string;
} {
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

/** A tree as the built-in provider cuts one under `at`'s home: in the hidden folder of the checkout at `checkout`, linked to it. */
function hidden(at: AlongPlaces, name: string, checkout = "src/app"): string {
	return linkedTree(join(at.home, checkout, ".worktrees", name));
}

/** Why a tree stays that lies at `named` under home, on a machine that is no cloud room. */
const offRoom = (named: string): string =>
	`it lies at ${named}, where no machine puts a tree that arrives, and only a cloud machine's carry names such a tree at another place: push its branch, then add it again where this session arrives`;

/** Why a tree stays that lies at `named` under home, once a carry named it at `place`. */
const wentTo = (named: string, place: string): string =>
	`it lies at ${named}, and a carry before this one named it at ${place}, so it isn't taken again: push its branch from where it lies if it holds work since`;

/** The work tool's trees under `at`'s home, where every arrival takes a tree. */
const treesOf = (at: AlongPlaces): string => join(at.home, "state", "trees");

/** `at` as a cloud room that tells its carry of the work tool's trees. */
const roomOf = (at: AlongPlaces): AlongPlaces => ({
	...at,
	trees: treesOf(at),
	room: true,
});

/** Where a carry names `tree`, one of {@link QUEST}'s, in the work tool's trees of `at`. */
const placeOf = (at: AlongPlaces, tree: string): string =>
	join(treesOf(at), nameFor(realpathSync(tree), QUEST));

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

	it("goes from a checkout's hidden folder on a cloud room, named at a place of its own in the work tool's trees", async () => {
		const at = machine();
		const added = hidden(at, "added");
		lists(at, QUEST, [added]);
		recorded(at, "s-adder", QUEST);
		holdAddedTree(added, "s-adder", at.added);

		expect(await questTreesAlong(QUEST, "s-adder", [], roomOf(at))).toEqual({
			go: [added],
			left: [],
			placed: [{ folder: added, place: placeOf(at, added) }],
		});
	});

	// A carry's git runs outside every fence and starts what a tree's
	// settings name. Only a cloud room's is given each tree's own
	// settings put aside and kept out of a repository inside it.
	it("stays in a checkout's hidden folder on a machine that is no cloud room, whatever checkout it is linked to", async () => {
		const at = machine();
		const added = hidden(at, "added");
		lists(at, QUEST, [added]);
		recorded(at, "s-adder", QUEST);
		holdAddedTree(added, "s-adder", at.added);

		expect(
			await questTreesAlong(QUEST, "s-adder", [], {
				...at,
				trees: treesOf(at),
			}),
		).toEqual({
			go: [],
			left: [{ path: added, why: offRoom("~/src/app/.worktrees/added") }],
		});
	});

	// A done file names a place by where it lies under home, so one
	// outside home is named as it stands, which no arrival takes.
	it("stays where the work tool cuts its trees outside the home folder, since no place there can be named to another machine", async () => {
		const at = machine();
		const added = hidden(at, "added");
		lists(at, QUEST, [added]);
		recorded(at, "s-adder", QUEST);
		holdAddedTree(added, "s-adder", at.added);

		expect(
			await questTreesAlong(QUEST, "s-adder", [], {
				...roomOf(at),
				trees: folder(made, "lane"),
			}),
		).toEqual({
			go: [],
			left: [
				{
					path: added,
					why: `it lies at ~/src/app/.worktrees/added, where no machine puts a tree that arrives: one is taken by its name only at ~/${SHARED}, as a tree there or its src`,
				},
			],
		});
	});

	// The place is the same at every leaving, and the tree that arrived
	// there comes back as the session's own: a second tree named there
	// would be staged over it under one name.
	it("is not taken to a place the leaving session already holds a tree at, and the session is told it went before", async () => {
		const at = machine();
		const added = hidden(at, "added");
		lists(at, QUEST, [added]);
		recorded(at, "s-adder", QUEST);
		holdAddedTree(added, "s-adder", at.added);
		const place = placeOf(at, added);
		mkdirSync(place, { recursive: true });

		expect(
			await questTreesAlong(QUEST, "s-adder", [place], roomOf(at)),
		).toEqual({
			go: [],
			left: [
				{
					path: added,
					why: wentTo("~/src/app/.worktrees/added", withinHome(place, at.home)),
				},
			],
		});
	});

	it("is named at one place by each session of its hypha, so the second reads from the first's done file that it went, and is told so", async () => {
		const at = machine();
		const added = hidden(at, "added");
		lists(at, QUEST, [added]);
		recorded(at, "s-adder", QUEST, QUIT);
		recorded(at, "s-last", QUEST);
		holdAddedTree(added, "s-adder", at.added);
		writeFileSync(
			join(at.handover, "s-adder.done.json"),
			JSON.stringify({
				session: "s-adder",
				quest: QUEST,
				cwd: "~",
				trees: [
					{
						path: withinHome(placeOf(at, added), at.home),
						origin: "git@example.com:made/up.git",
						branch: "main",
						head: "a".repeat(40),
						needs: [],
					},
				],
			}),
		);

		expect(await questTreesAlong(QUEST, "s-last", [], roomOf(at))).toEqual({
			go: [],
			left: [
				{
					path: added,
					why: wentTo(
						"~/src/app/.worktrees/added",
						withinHome(placeOf(at, added), at.home),
					),
				},
			],
		});
	});

	it("names no place for one that lies where an arrival takes a tree by its name", async () => {
		const at = machine();
		const added = heavy(at, "added");
		lists(at, QUEST, [added]);
		recorded(at, "s-adder", QUEST);
		holdAddedTree(added, "s-adder", at.added);

		expect(
			await questTreesAlong(QUEST, "s-adder", [], {
				...at,
				trees: treesOf(at),
			}),
		).toEqual({ go: [join(added, "src")], left: [] });
	});

	it("stays in a checkout's hidden folder where its carry is told of no folder of the work tool's trees", async () => {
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

	// What the name rule lets leave is the one worktree `tree-add` cut
	// there: a folder holding a git folder of its own is none.
	it("stays with no record of its adding under its hypha's name where it is a repository of its own", async () => {
		const at = machine();
		const name = QUEST.toLowerCase();
		const planted = join(at.home, "src", "app", ".worktrees", name);
		mkdirSync(join(at.home, "src", "app", ".git"), { recursive: true });
		mkdirSync(join(planted, ".git"), { recursive: true });
		lists(at, QUEST, [planted]);
		recorded(at, "s-last", QUEST);

		expect(await questTreesAlong(QUEST, "s-last", [], roomOf(at))).toEqual({
			go: [],
			left: [{ path: planted, why: NO_RECORD }],
		});
	});

	// A `.git` file can be written to name any worktree's git folder;
	// only the checkout's own git folder says where that worktree is.
	it("stays with no record of its adding where the checkout's git folder names another folder as that worktree", async () => {
		const at = machine();
		const name = QUEST.toLowerCase();
		const real = hidden(at, "real");
		const posed = join(at.home, "src", "app", ".worktrees", name);
		mkdirSync(posed, { recursive: true });
		writeFileSync(
			join(posed, ".git"),
			`gitdir: ${join(real, "..", "..", ".git", "worktrees", "real")}\n`,
		);
		lists(at, QUEST, [posed]);
		recorded(at, "s-last", QUEST);

		expect(await questTreesAlong(QUEST, "s-last", [], roomOf(at))).toEqual({
			go: [],
			left: [{ path: posed, why: NO_RECORD }],
		});
	});

	// A checkout's git folder holds corners a command may write, its
	// logs among them: only its `worktrees` says where a worktree is.
	it("stays with no record of its adding where its git folder lies outside the checkout's worktrees, though it names the folder back", async () => {
		const at = machine();
		const name = QUEST.toLowerCase();
		const posed = join(at.home, "src", "app", ".worktrees", name);
		const planted = join(at.home, "src", "app", ".git", "logs", "x");
		mkdirSync(posed, { recursive: true });
		mkdirSync(planted, { recursive: true });
		writeFileSync(join(planted, "gitdir"), `${join(posed, ".git")}\n`);
		writeFileSync(join(posed, ".git"), `gitdir: ${planted}\n`);
		lists(at, QUEST, [posed]);
		recorded(at, "s-last", QUEST);

		expect(await questTreesAlong(QUEST, "s-last", [], roomOf(at))).toEqual({
			go: [],
			left: [{ path: posed, why: NO_RECORD }],
		});
	});

	// `tree-add` wrote no record before it wrote this one, and every
	// tree it had cut by then stands under its hypha's own name.
	it("goes placed with no record of its adding, from a checkout's hidden folder under its hypha's own name", async () => {
		const at = machine();
		const older = hidden(at, QUEST.toLowerCase());
		lists(at, QUEST, [older]);
		recorded(at, "s-last", QUEST);

		expect(await questTreesAlong(QUEST, "s-last", [], roomOf(at))).toEqual({
			go: [older],
			left: [],
			placed: [{ folder: older, place: placeOf(at, older) }],
		});
	});

	it("stays with no record of its adding under another hypha's name, which only a README says is this hypha's", async () => {
		const at = machine();
		const theirs = hidden(at, OTHER.toLowerCase());
		lists(at, QUEST, [theirs]);
		recorded(at, "s-last", QUEST);

		expect(
			await questTreesAlong(QUEST, "s-last", [], {
				...at,
				trees: treesOf(at),
			}),
		).toEqual({ go: [], left: [{ path: theirs, why: NO_RECORD }] });
	});

	it("stays with no record of its adding under its hypha's name outside a checkout's hidden folder", async () => {
		const at = machine();
		const loose = join(at.home, "src", QUEST.toLowerCase());
		mkdirSync(join(loose, ".git"), { recursive: true });
		lists(at, QUEST, [loose]);
		recorded(at, "s-last", QUEST);

		expect(
			await questTreesAlong(QUEST, "s-last", [], {
				...at,
				trees: treesOf(at),
			}),
		).toEqual({ go: [], left: [{ path: loose, why: NO_RECORD }] });
	});

	// The name is read of the folder the disk has, so a link by the
	// hypha's name sends nothing it leads to.
	it("stays with no record of its adding where a link under its hypha's name leads to another folder", async () => {
		const at = machine();
		const apart = join(at.home, "src", "apart");
		mkdirSync(join(apart, ".git"), { recursive: true });
		const link = join(at.home, "src", "app", ".worktrees", QUEST.toLowerCase());
		mkdirSync(join(link, ".."), { recursive: true });
		symlinkSync(apart, link);
		lists(at, QUEST, [link]);
		recorded(at, "s-last", QUEST);

		expect(
			await questTreesAlong(QUEST, "s-last", [], {
				...at,
				trees: treesOf(at),
			}),
		).toEqual({ go: [], left: [{ path: link, why: NO_RECORD }] });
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
