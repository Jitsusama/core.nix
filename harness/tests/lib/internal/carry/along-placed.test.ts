/**
 * A hypha's tree that lies where no arrival takes one by its name, as
 * one `tree-add` cut in a checkout's hidden folder: where its carry
 * names it, how its done file and its session's folder are named
 * there, what the session is told, and which trees a session says no
 * refusal of from afar.
 */

import {
	mkdirSync,
	readFileSync,
	realpathSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	type AlongPlaced,
	alongPlace,
	carryPlaces,
	saidOfPlaced,
} from "../../../../lib/internal/carry/along-placed.ts";
import { roomTreesLink } from "../../../../lib/internal/carry/arrival-place.ts";
import { arrive } from "../../../../lib/internal/carry/arrive.ts";
import { carryAway } from "../../../../lib/internal/carry/carry-away.ts";
import { nameFor } from "../../../../lib/internal/carry/handed-name.ts";
import { readHandover } from "../../../../lib/internal/carry/handover.ts";
import { tellOfMoved } from "../../../../lib/internal/carry/quest-trees-along.ts";
import {
	handedAs,
	ranIn,
} from "../../../../lib/internal/carry/start-placed.ts";
import { holdAddedTree } from "../../../../lib/internal/quest/workspace/added-tree.ts";
import { git } from "../../../support/git-fixture.ts";
import { linkedTree } from "./support/along.ts";
import {
	bareOrigin,
	cloneAhead,
	cloneAt,
	exec,
	folder,
	removeAll,
} from "./support/machines.ts";

const QUEST = "QEST-20261210-PLACED";

const made: string[] = [];
afterEach(() => removeAll(made));

const placed: AlongPlaced = {
	folder: "/home/kestrel/src/app/.worktrees/added",
	place: "/home/kestrel/state/trees/added-0123",
};
const start = {
	folder: "/home/kestrel/src/app",
	place: "/home/kestrel/state/trees/app-4567",
};
const tree = {
	path: "~/src/app/.worktrees/added",
	origin: "o",
	branch: "b",
	head: "h",
	needs: [],
};

describe("the place a carry names a hypha's tree at", () => {
	it("lies directly in the work tool's trees, under the tree's own name and a mark of its folder and its hypha", () => {
		expect(alongPlace(placed.folder, QUEST, "/home/kestrel/state/trees")).toBe(
			join("/home/kestrel/state/trees", nameFor(placed.folder, QUEST)),
		);
	});

	it("differs for another hypha's tree of the same folder name", () => {
		expect(alongPlace(placed.folder, QUEST, "/t")).not.toBe(
			alongPlace(placed.folder, "QEST-20261210-OTHERP", "/t"),
		);
	});
});

describe("how a done file names a hypha's tree carried to a place of its own", () => {
	// The tree it left stands on its branch, in a checkout an arrival
	// back there finds: unmarked, it would be refused for that branch.
	it("names it at its place, to be made apart from a checkout that holds its branch", () => {
		expect(handedAs(tree, placed.folder, "/home/kestrel", [placed])).toEqual({
			...tree,
			path: "~/state/trees/added-0123",
			own: true,
		});
	});

	it("names the checkout the session was started in as its own beside it", () => {
		const both = [start, placed];

		expect(handedAs(tree, start.folder, "/home/kestrel", both)).toEqual({
			...tree,
			path: "~/state/trees/app-4567",
			own: true,
		});
		expect(
			handedAs(tree, "/home/kestrel/src/other", "/home/kestrel", both),
			"a tree named where it stands",
		).toBe(tree);
	});

	it("names the session's folder within that place, where it ran in the tree or beneath it", () => {
		expect(ranIn(`${placed.folder}/docs`, "/home/kestrel", [], [placed])).toBe(
			"~/state/trees/added-0123/docs",
		);
	});

	// The tree lies inside the checkout: the folder is the tree's first.
	it("names a folder in the tree by the tree's place, though the checkout it lies in is carried too", () => {
		expect(ranIn(placed.folder, "/home/kestrel", [], [start, placed])).toBe(
			"~/state/trees/added-0123",
		);
		expect(
			ranIn(`${start.folder}/docs`, "/home/kestrel", [], [start, placed]),
			"a folder of the checkout's own",
		).toBe("~/state/trees/app-4567/docs");
	});
});

describe("a carry of a hypha's tree named at a place of its own", () => {
	it("writes a done file naming the tree and the session's folder there, its files under that place's name", async () => {
		const home = folder(made, "home");
		const added = await cloneAhead(
			await bareOrigin(made),
			join(home, "src", "app", ".worktrees", "added"),
			"added",
		);
		const file = join(folder(made, "sessions"), "2026-12-10_s-1.jsonl");
		writeFileSync(file, '{"type":"session","id":"s-1"}\n');
		const place = join(home, "state", "trees", "added-0123");

		const carried = await carryAway({
			exec,
			into: join(folder(made, "scratch"), QUEST, "handover", "kestrel"),
			home,
			quest: QUEST,
			session: { id: "s-1", cwd: added, file },
			trees: [added],
			optional: [added],
			placed: [{ folder: added, place }],
		});

		const done = readHandover(carried.file);
		expect(done?.cwd).toBe("~/state/trees/added-0123");
		expect(done?.trees.map((one) => [one.path, one.own])).toEqual([
			["~/state/trees/added-0123", true],
		]);
		expect(done?.trees[0]?.bundle).toBe(`${nameFor(place, "s-1")}.bundle`);
	});
});

describe("a hypha's tree carried from a checkout's hidden folder, where it arrives", () => {
	const trees = join(".local", "state", "pi", "work", "trees");

	/**
	 * A tree on `topic-added` holding a commit no remote has and a
	 * change, carried from a checkout's hidden folder and named at a
	 * place of its own: its origin, the handover it lies in and its head.
	 */
	async function carriedPlaced() {
		const origin = await bareOrigin(made);
		const leaving = folder(made, "leaving");
		const added = await cloneAhead(
			origin,
			join(leaving, "src", "app", ".worktrees", "added"),
			"added",
		);
		const head = await git(added, "rev-parse", "HEAD");
		writeFileSync(join(added, "README.md"), "changed, never committed\n");
		const from = join(folder(made, "scratch"), QUEST, "handover", "kestrel");
		await carryAway({
			exec,
			into: from,
			home: leaving,
			quest: QUEST,
			session: { id: "s-1", cwd: leaving },
			trees: [added],
			optional: [added],
			placed: [{ folder: added, place: join(leaving, trees, "added-0123") }],
		});
		return { origin, from, head };
	}

	/** Arrives in `home` with what lies in `from`; whether it arrived whole. */
	const arriveIn = (home: string, from: string) =>
		arrive({
			exec,
			from,
			session: "s-1",
			home,
			scratch: join(from, "..", ".."),
			sessions: folder(made, "store"),
			clock: { now: () => 0, sleep: async () => {} },
			say: () => {},
			timed: () => {},
			takeNotes: async (_quest, notes) => notes.length,
			trees: join(home, trees),
		});

	it("stands at its place in that machine's work tool's trees, on its branch, with its commit and its change", async () => {
		const { from, head } = await carriedPlaced();
		const home = folder(made, "arriving");

		const whole = await arriveIn(home, from);

		const arrived = join(home, trees, "added-0123");
		expect(whole, "the arrival is whole").toBe(true);
		expect(await git(arrived, "rev-parse", "HEAD")).toBe(head);
		expect(await git(arrived, "branch", "--show-current")).toBe("topic-added");
		expect(readFileSync(join(arrived, "README.md"), "utf8")).toBe(
			"changed, never committed\n",
		);
	});

	// A carry back lands beside the tree it left, which still stands on
	// its branch in a checkout the arrival finds.
	it("is made apart from a checkout there that has its branch checked out, which keeps it", async () => {
		const { origin, from, head } = await carriedPlaced();
		const home = folder(made, "arriving");
		const checkout = await cloneAt(origin, join(home, "src", "origin"));
		await git(checkout, "checkout", "-q", "-b", "topic-added");

		const whole = await arriveIn(home, from);

		const arrived = join(home, trees, "added-0123");
		expect(whole, "the arrival is whole").toBe(true);
		expect(await git(arrived, "rev-parse", "HEAD")).toBe(head);
		expect(
			await git(checkout, "branch", "--show-current"),
			"the checkout's branch",
		).toBe("topic-added");
	});
});

describe("what a session is told of its hypha's trees carried to another place", () => {
	it("is nothing where none was", () => {
		expect(saidOfPlaced([], "/home/kestrel")).toBeUndefined();
	});

	it("names each tree where it stood and where it is carried to, as each lies under home", () => {
		expect(saidOfPlaced([placed], "/home/kestrel")).toBe(
			[
				"Its carry names these trees of this session's hypha at another place than each stood at on the machine it left, since no machine puts a tree that arrives where they stood:",
				"- ~/src/app/.worktrees/added to ~/state/trees/added-0123",
				"Work on each at its new place. One that isn't there stayed where it stood, its carry having had no way to take it, and what each left on that machine stays there as it was.",
			].join("\n"),
		);
	});

	// Told before its log is carried, and counted as told: a carry that
	// then doesn't go says that nothing above it moved.
	it("is told the session as a note of its own, and answers that it was", async () => {
		const told: string[] = [];
		const note = (text: string) => void told.push(text);

		const was = await tellOfMoved({ placed: [placed] }, "/home/kestrel", note);

		expect(was, "told").toBe(true);
		expect(told).toHaveLength(1);
		expect(told[0]).toContain("a carry moved its hypha's trees");
		expect(told[0]).toContain(
			"- ~/src/app/.worktrees/added to ~/state/trees/added-0123",
		);
		expect(
			await tellOfMoved({}, "/home/kestrel", note),
			"with none placed and no checkout it was started in",
		).toBe(false);
	});

	// A folder's name is a file's words, and the note is read as the
	// machine's: it may start no line of its own.
	it("writes a path's breaks as codes, so none starts a line of its own", () => {
		const said = saidOfPlaced(
			[{ ...placed, folder: "/home/kestrel/src/odd\n- /etc to ~/x" }],
			"/home/kestrel",
		);

		expect(said?.split("\n")[1]).toBe(
			"- ~/src/odd\\x0a- /etc to ~/x to ~/state/trees/added-0123",
		);
	});
});

describe("the trees of a hypha a carry names at a place of its own, as a session says of rooms", () => {
	/** A home, the records of trees hyphae added there, and a tree in a checkout's hidden folder. */
	function home() {
		const at = folder(made, "home");
		const hidden = linkedTree(join(at, "src", "app", ".worktrees", "added"));
		return {
			from: {
				home: at,
				trees: join(at, "state", "trees"),
				added: folder(made, "added"),
				room: true,
			},
			hidden,
		};
	}

	it("are those only their hypha's record of adding names, lying where no arrival takes one by its name", () => {
		const { from, hidden } = home();
		holdAddedTree(hidden, "s-adder", from.added);

		expect(carryPlaces([hidden], from, [], QUEST)).toEqual([hidden]);
	});

	it("leaves out one no record of adding names, which a carry leaves where it stands", () => {
		const { from, hidden } = home();

		expect(carryPlaces([hidden], from, [], QUEST)).toEqual([]);
	});

	it("takes in one no record of adding names that stands in a checkout's hidden folder under its hypha's own name", () => {
		const { from } = home();
		const older = linkedTree(
			join(from.home, "src", "app", ".worktrees", QUEST.toLowerCase()),
		);

		expect(carryPlaces([older], from, [], QUEST)).toEqual([older]);
		expect(
			carryPlaces([older], from, [], "QEST-20261210-OTHERP"),
			"as another hypha's",
		).toEqual([]);
	});

	it("are none on a machine that is no cloud room, whose carry's git a tree's own settings would steer", () => {
		const { from, hidden } = home();
		holdAddedTree(hidden, "s-adder", from.added);

		expect(carryPlaces([hidden], { ...from, room: false }, [], QUEST)).toEqual(
			[],
		);
	});

	it("are none where the work tool cuts its trees outside the home folder, or its carry is told of no such folder", () => {
		const { from, hidden } = home();
		holdAddedTree(hidden, "s-adder", from.added);
		const { trees: _unsaid, ...untold } = from;

		expect(
			carryPlaces(
				[hidden],
				{ ...from, trees: folder(made, "lane") },
				[],
				QUEST,
			),
			"trees outside home",
		).toEqual([]);
		expect(carryPlaces([hidden], untold, [], QUEST), "no folder told").toEqual(
			[],
		);
	});

	it("leaves out one under its hypha's own name that is a repository of its own, which is no worktree `tree-add` cut", () => {
		const { from } = home();
		const own = join(
			from.home,
			"src",
			"app",
			".worktrees",
			QUEST.toLowerCase(),
		);
		mkdirSync(join(own, ".git"), { recursive: true });

		expect(carryPlaces([own], from, [], QUEST)).toEqual([]);
	});

	it("leaves out one a record of the work tool's names too, which a carry names where it stands", () => {
		const { from, hidden } = home();
		holdAddedTree(hidden, "s-adder", from.added);

		expect(carryPlaces([hidden], from, [realpathSync(hidden)], QUEST)).toEqual(
			[],
		);
	});

	// A machine keeps thousands of records and each look walks the
	// disk, at every judging of a presence: only one whose last name
	// is the tree's is followed to its folder, as a carry follows them.
	it("follows a record of the work tool's to its folder only where its last name is the tree's", () => {
		const { from, hidden } = home();
		holdAddedTree(hidden, "s-adder", from.added);
		const link = join(from.home, "src", "another-name");
		symlinkSync(hidden, link);

		expect(carryPlaces([hidden], from, [link], QUEST)).toEqual([hidden]);
	});

	it("leaves out one in the trees a room's sessions share, which a room takes by its name", () => {
		const { from } = home();
		const link = roomTreesLink() ?? [];
		const shared = join(from.home, ...link, "app", "src");
		mkdirSync(join(shared, ".git"), { recursive: true });
		holdAddedTree(shared, "s-adder", from.added);

		expect(carryPlaces([shared], from, [], QUEST)).toEqual([]);
	});
});
