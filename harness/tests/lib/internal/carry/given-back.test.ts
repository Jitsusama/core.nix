/**
 * A carry from a machine a session came back to, of trees it released
 * on the machine it came back from, through real git.
 *
 * On 18 December a session cut twenty trees on one machine, was
 * carried to another and back, released sixteen, and was carried to
 * the other again with four. Its next carry from there brought all
 * twenty back: the sixteen copies its first carry left there stood
 * still, its own by that machine's records, and went along. The
 * cases here keep that such a copy is let go where it stands as the
 * carry left it and goes no further, and each way a tree is carried
 * on as before: one that holds work since, one the session brought
 * again, one no record names it on, a word older than the carry that
 * left it, and one the session runs in.
 */

import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { createTreeMemory } from "../../../../lib/core/work/memory.ts";
import {
	type CarriedAway,
	carryAway,
} from "../../../../lib/internal/carry/carry-away.ts";
import { withoutGivenBack } from "../../../../lib/internal/carry/given-back.ts";
import {
	doneFileOf,
	type Handover,
	readHandover,
} from "../../../../lib/internal/carry/handover.ts";
import { runsAgain } from "../../../../lib/internal/carry/quest-here.ts";
import {
	noteReleased,
	releasedDir,
} from "../../../../lib/internal/carry/released.ts";
import { sessionRegistryDir } from "../../../../lib/internal/quest/sessions/loaded.ts";
import { currentProcessIdentity } from "../../../../lib/internal/quest/sessions/process-liveness.ts";
import { treeRecordDir } from "../../../../lib/internal/work-records.ts";
import { git } from "../../../support/git-fixture.ts";
import { commit, exec, folder, lies, removeAll } from "./support/machines.ts";
import { SESSION, worktreeIn } from "./support/settling.ts";

const made: string[] = [];
afterEach(() => {
	removeAll(made);
	rmSync(treeRecordDir(), { recursive: true, force: true });
	rmSync(releasedDir(), { recursive: true, force: true });
	rmSync(sessionRegistryDir(), { recursive: true, force: true });
});

const HYPHA = "QEST-20261218-A";

/** The tree the session gave back, as a done file names it. */
const GIVEN = "~/trees/app-given";

/** One machine's places: its home, the hypha's handover, and two trees. */
interface Here {
	readonly home: string;
	/** This machine's handover folder for the hypha. */
	readonly from: string;
	/** The other machine's, where the done file the session came back by lies. */
	readonly others: string;
	/** The tree the session still holds. */
	readonly kept: string;
	/** The tree it released where it came back from. */
	readonly given: string;
}

/** Carries `trees` of the session away from `at`, which runs in `cwd`. */
function carried(
	at: Here,
	trees: readonly string[] = [at.kept, at.given],
	cwd: string = at.home,
): Promise<CarriedAway> {
	return carryAway({
		exec,
		into: at.from,
		home: at.home,
		quest: HYPHA,
		session: { id: SESSION, cwd },
		trees,
	});
}

/** Has this machine's records name the session on the tree at `path`. */
function holds(path: string): void {
	createTreeMemory(treeRecordDir()).remember({
		identity: { key: `held-${path.split("/").at(-1)}`, shareable: false },
		path,
		providerId: "git",
		sessions: [SESSION],
	});
}

/**
 * A machine the session was carried from with two trees, both of
 * which its records still name it on: what its first carry left.
 */
async function left(): Promise<Here> {
	const home = folder(made, "home");
	const kept = await worktreeIn(made, home);
	const given = join(home, "trees", "app-given");
	await git(
		join(home, "src", "app"),
		"worktree",
		"add",
		"-q",
		"-b",
		"given",
		given,
	);
	const handover = join(folder(made, "scratch"), HYPHA, "handover");
	const at: Here = {
		home,
		from: join(handover, "kestrel"),
		others: join(handover, "osprey"),
		kept,
		given,
	};
	await carried(at);
	holds(kept);
	holds(given);
	return at;
}

/** Has the session's record here name a process this machine runs: this one. */
function runsHere(): void {
	const own = currentProcessIdentity();
	if (own === undefined) throw new Error("this process can't be read");
	mkdirSync(sessionRegistryDir(), { recursive: true });
	writeFileSync(
		join(sessionRegistryDir(), `${SESSION}.json`),
		JSON.stringify({
			sessionId: SESSION,
			instanceId: "i-1",
			cwd: "/home/w",
			quest: HYPHA,
			openedAt: "2026-12-18T00:00:00.000Z",
			process: own,
		}),
	);
	expect(
		runsAgain(sessionRegistryDir(), SESSION),
		"a pi here runs the session, so this case tests something",
	).toBe(true);
}

/** The done file this machine's carry of the session wrote. */
function own(at: Here): Handover {
	const done = readHandover(doneFileOf(at.from, SESSION));
	if (done === undefined) throw new Error("the carry wrote no done file");
	return done;
}

/** A time `ms` after the one `done` says it was written. */
const after = (done: Handover, ms: number): string =>
	new Date(Date.parse(String(done.at)) + ms).toISOString();

/**
 * Has the session come back by a done file of the other machine's,
 * written a minute after this machine's own, that brought the tree it
 * kept and says it released the other; `over` laid over what it says.
 */
function cameBack(at: Here, over: Partial<Handover> = {}): void {
	const mine = own(at);
	mkdirSync(at.others, { recursive: true });
	// Under the session's name whatever it says, as a done file lies.
	writeFileSync(
		doneFileOf(at.others, SESSION),
		JSON.stringify({
			...mine,
			trees: mine.trees.filter(({ path }) => path !== GIVEN),
			released: [GIVEN],
			at: after(mine, 60_000),
			...over,
		}),
	);
}

/** The trees `carry`'s done file names. */
const named = (carry: CarriedAway): string[] =>
	carry.handover.trees.map(({ path }) => path).sort();

const BOTH = [GIVEN, "~/trees/app-topic"];

describe("a carry from a machine the session came back to", () => {
	it("lets go a tree it released where it came from, and carries it no further", async () => {
		const at = await left();
		cameBack(at);

		const again = await carried(at);

		expect(named(again), "the trees its done file names").toEqual([
			"~/trees/app-topic",
		]);
		expect(lies(at.given), "the copy its first carry left").toBe("gone");
		expect(lies(at.kept), "the tree it still holds").toBe("there");
		expect(
			createTreeMemory(treeRecordDir())
				.recall()
				.map(({ path }) => path),
			"the trees this machine's records name",
		).toEqual([at.kept]);
	});

	// The session runs here as it is carried on, which keeps every tree
	// of a settle its node asks: this one it gave back.
	it("lets one go though a pi here runs the session, as one must to be carried on", async () => {
		const at = await left();
		cameBack(at);
		runsHere();

		const again = await carried(at);

		expect(named(again)).toEqual(["~/trees/app-topic"]);
		expect(lies(at.given)).toBe("gone");
	});

	it("carries on one that holds a commit since its carry", async () => {
		const at = await left();
		await commit(at.given, "since.txt", "made since\n");
		cameBack(at);

		const again = await carried(at);

		expect(named(again)).toEqual(BOTH);
		expect(lies(at.given)).toBe("there");
	});

	it("carries on one that holds a change since its carry", async () => {
		const at = await left();
		writeFileSync(join(at.given, "since.txt"), "written since\n");
		cameBack(at);

		const again = await carried(at);

		expect(named(again)).toEqual(BOTH);
		expect(lies(at.given)).toBe("there");
	});

	it("carries on one the session brought again, whatever is said of a release", async () => {
		const at = await left();
		cameBack(at, { trees: own(at).trees });

		const again = await carried(at);

		expect(named(again)).toEqual(BOTH);
		expect(lies(at.given)).toBe("there");
	});

	it("carries on one no record of this machine names the session on", async () => {
		const at = await left();
		rmSync(treeRecordDir(), { recursive: true, force: true });
		holds(at.kept);
		cameBack(at);

		const again = await carried(at);

		expect(named(again)).toEqual(BOTH);
		expect(lies(at.given)).toBe("there");
	});

	it("carries on one this machine's own carry never left", async () => {
		const at = await left();
		const since = join(at.home, "trees", "app-since");
		await git(
			join(at.home, "src", "app"),
			"worktree",
			"add",
			"-q",
			"-b",
			"since",
			since,
		);
		holds(since);
		cameBack(at, { released: ["~/trees/app-since"] });

		const again = await carried(at, [at.kept, at.given, since]);

		expect(named(again)).toEqual([
			"~/trees/app-given",
			"~/trees/app-since",
			"~/trees/app-topic",
		]);
		expect(lies(since)).toBe("there");
	});

	it("acts on no word written before the session last left here", async () => {
		const at = await left();
		cameBack(at, { at: after(own(at), -60_000) });

		const again = await carried(at);

		expect(named(again)).toEqual(BOTH);
		expect(lies(at.given)).toBe("there");
	});

	it("acts on no word that says no time it was written", async () => {
		const at = await left();
		cameBack(at, { at: undefined });

		const again = await carried(at);

		expect(named(again)).toEqual(BOTH);
		expect(lies(at.given)).toBe("there");
	});

	it("carries on the tree the session runs in", async () => {
		const at = await left();
		cameBack(at);

		const again = await carried(at, [at.kept, at.given], at.given);

		expect(named(again)).toEqual(BOTH);
		expect(lies(at.given)).toBe("there");
	});

	it("carries every tree where the done file it came by says no release", async () => {
		const at = await left();
		for (const released of [undefined, "~/trees/app-given", [7, "trees"]]) {
			cameBack(at, { released });

			const again = await carried(at);

			expect(named(again), JSON.stringify(released)).toEqual(BOTH);
		}
		expect(lies(at.given)).toBe("there");
	});

	it("carries every tree where it came back by no done file", async () => {
		const at = await left();

		const again = await carried(at);

		expect(named(again)).toEqual(BOTH);
		expect(lies(at.given)).toBe("there");
	});

	it("reads a done file of another session's or another hypha's as none", async () => {
		const at = await left();
		for (const over of [{ session: "s-2" }, { quest: "QEST-20261218-B" }]) {
			cameBack(at, over);

			const again = await carried(at);

			expect(named(again), JSON.stringify(over)).toEqual(BOTH);
		}
		expect(lies(at.given)).toBe("there");
	});
});

describe("asking which trees a session gave back", () => {
	/** What is asked of a carry of both trees from `at`. */
	const asked = (at: Here) => ({
		exec,
		home: at.home,
		into: at.from,
		quest: HYPHA,
		session: SESSION,
		trees: [at.kept, at.given],
	});

	it("carries on a tree whose settle fails", async () => {
		const at = await left();
		cameBack(at);

		const trees = await withoutGivenBack({
			...asked(at),
			settles: async () => {
				throw new Error("no git here");
			},
		});

		expect(trees).toEqual([at.kept, at.given]);
	});

	it("carries on a tree its settle kept, and one it said nothing of", async () => {
		const at = await left();
		cameBack(at);
		const lines = [
			[{ kind: "tree", path: GIVEN, did: "kept", why: "It holds work." }],
			[{ kind: "failed", why: "Nothing was carried." }],
			// Another tree's line lets this one go nowhere.
			[{ kind: "tree", path: "~/trees/app-topic", did: "let go" }],
		] as const;

		for (const said of lines) {
			const trees = await withoutGivenBack({
				...asked(at),
				settles: async () => said,
			});

			expect(trees, JSON.stringify(said)).toEqual([at.kept, at.given]);
		}
	});

	it("settles only the tree given back, by its folder here", async () => {
		const at = await left();
		cameBack(at);
		const settled: string[] = [];

		const trees = await withoutGivenBack({
			...asked(at),
			settles: async (tree) => {
				settled.push(tree);
				return [{ kind: "tree", path: GIVEN, did: "gone" }];
			},
		});

		expect(settled).toEqual([at.given]);
		expect(trees).toEqual([at.kept]);
	});

	it("asks nothing of the trees a hypha's own carry takes", async () => {
		const at = await left();
		cameBack(at);

		const trees = await withoutGivenBack({
			...asked(at),
			session: HYPHA,
			settles: async () => {
				throw new Error("asked of a tree no session released");
			},
		});

		expect(trees).toEqual([at.kept, at.given]);
	});

	it("carries on where the records can't be read", async () => {
		const at = await left();
		cameBack(at);

		const trees = await withoutGivenBack({
			...asked(at),
			held: async () => {
				throw new Error("the records' folder can't be looked at");
			},
		});

		expect(trees).toEqual([at.kept, at.given]);
		expect(lies(at.given)).toBe("there");
	});
});

describe("what a carry says of the trees its session released here", () => {
	it("says in its done file each it released and doesn't hold as it leaves", async () => {
		const at = await left();
		const gone = join(at.home, "trees", "app-gone");
		noteReleased(SESSION, gone, at.home);
		// Released, then taken up again: it goes, so it is no tree given back.
		noteReleased(SESSION, at.kept, at.home);

		const again = await carried(at);

		expect(again.handover.released).toEqual(["~/trees/app-gone"]);
		expect(own(at).released, "as the done file reads").toEqual([
			"~/trees/app-gone",
		]);
	});

	it("says nothing of a release where it released none", async () => {
		const at = await left();

		expect("released" in own(at), "a word of trees released").toBe(false);
	});
});
