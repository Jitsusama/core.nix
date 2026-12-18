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
 * on as before: one that holds work since, one released of another
 * carry than the one this machine wrote down, as where its arrival
 * there was refused, one no record names the session on, one
 * another process holds, one a done file or a patch was written
 * anew to match, and one the session runs in.
 */

import {
	copyFileSync,
	mkdirSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { systemFacts } from "../../../../lib/core/process/index.ts";
import { createTreeMemory } from "../../../../lib/core/work/memory.ts";
import {
	arrivedBy,
	arrivedDir,
} from "../../../../lib/internal/carry/arrived-by.ts";
import { patchChanges } from "../../../../lib/internal/carry/changes.ts";
import {
	givenBackHere,
	letGoGiven,
	noteArrival,
} from "../../../../lib/internal/carry/given-back.ts";
import { doneFileOf } from "../../../../lib/internal/carry/handover.ts";
import {
	leftBy,
	leftDir,
	noteLeft,
} from "../../../../lib/internal/carry/left-by.ts";
import {
	releasedBy,
	releasedDir,
} from "../../../../lib/internal/carry/released.ts";
import { treeRecordDir } from "../../../../lib/internal/work-records.ts";
import { git } from "../../../support/git-fixture.ts";
import {
	after,
	BOTH,
	cameBack,
	cameBy,
	carried,
	clearGivenBack,
	GIVEN,
	type Here,
	HYPHA,
	holds,
	KEPT,
	left,
	named,
	notedHere,
	own,
	recordedHere,
	runsHere,
} from "./support/giving-back.ts";
import { commit, exec, folder, lies, removeAll } from "./support/machines.ts";
import { SESSION } from "./support/settling.ts";

/** The folders a case made beside its machines. */
const made: string[] = [];
afterEach(() => {
	clearGivenBack();
	removeAll(made);
});

describe("a carry from a machine the session came back to", () => {
	it("lets go a tree it released where it came from, carries it no further, and says so", async () => {
		const at = await left();
		cameBack(at);

		const again = await carried(at);

		expect(named(again), "the trees its done file names").toEqual([KEPT]);
		expect(lies(at.given), "the copy its first carry left").toBe("gone");
		expect(lies(at.kept), "the tree it still holds").toBe("there");
		expect(
			createTreeMemory(treeRecordDir())
				.recall()
				.map(({ path }) => path),
			"the trees this machine's records name",
		).toEqual([at.kept]);
		expect(again.released, "what the carry answers of it").toEqual([
			{ kind: "tree", path: GIVEN, did: "let go" },
			{ kind: "settled", session: SESSION, let: 1 },
		]);
		expect(recordedHere(), "this machine's record of its settles").toEqual([
			expect.objectContaining({
				hypha: HYPHA,
				session: SESSION,
				kind: "tree",
				path: GIVEN,
				did: "let go",
			}),
			expect.objectContaining({ kind: "settled", let: 1 }),
		]);
		const steps = (
			again.handover.timed as { handover: { steps: { step: string }[] } }
		).handover.steps.map(({ step }) => step);
		expect(steps[0], "timed as a step of its own, the first").toBe("released");
		expect(steps.filter((step) => step === "tree")).toHaveLength(1);
	});

	// The session runs here as it is carried on, which keeps every tree
	// of a settle its node asks: this one it gave back.
	it("lets one go though a pi here runs the session, as one must to be carried on", async () => {
		const at = await left();
		cameBack(at);
		runsHere();

		const again = await carried(at);

		expect(named(again)).toEqual([KEPT]);
		expect(lies(at.given)).toBe("gone");
	});

	it("lets one go with the uncommitted change its carry took", async () => {
		const at = await left((given) =>
			writeFileSync(join(given, "draft.txt"), "never added\n"),
		);
		cameBack(at);

		const again = await carried(at);

		expect(named(again)).toEqual([KEPT]);
		expect(lies(at.given)).toBe("gone");
	});

	it("carries on one that holds a commit since its carry, and answers why it was kept", async () => {
		const at = await left();
		await commit(at.given, "since.txt", "made since\n");
		cameBack(at);

		const again = await carried(at);

		expect(named(again)).toEqual(BOTH);
		expect(lies(at.given)).toBe("there");
		expect(again.released).toEqual([
			expect.objectContaining({ kind: "tree", path: GIVEN, did: "kept" }),
			expect.objectContaining({ kind: "failed" }),
		]);
		expect(recordedHere()).toHaveLength(2);
	});

	it("carries on one that holds a change since its carry", async () => {
		const at = await left();
		writeFileSync(join(at.given, "since.txt"), "written since\n");
		cameBack(at);

		const again = await carried(at);

		expect(named(again)).toEqual(BOTH);
		expect(lies(at.given)).toBe("there");
	});

	// The tree released there was then never the copy sent from here:
	// its arrival there was refused, and an older one stood at its place.
	it("carries on one released of another carry than the one this machine wrote down", async () => {
		const at = await left();
		const earlier = after(own(at), -3_600_000);
		cameBack(at, { released: [{ path: GIVEN, carry: earlier }] });

		const again = await carried(at);

		expect(named(again)).toEqual(BOTH);
		expect(lies(at.given)).toBe("there");
		expect(again.released, "no tree was asked of").toBeUndefined();
	});

	it("carries on one the arrival took again, whatever is said of a release", async () => {
		const at = await left();
		noteArrival({
			handover: cameBy(at, { trees: own(at).trees }),
			home: at.home,
			took: [
				{ at: at.kept, named: KEPT },
				{ at: at.given, named: GIVEN },
			],
		});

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
		cameBack(at, {
			released: [{ path: "~/trees/app-since", carry: String(own(at).at) }],
		});

		const again = await carried(at, [at.kept, at.given, since]);

		expect(named(again)).toEqual([GIVEN, "~/trees/app-since", KEPT]);
		expect(lies(since)).toBe("there");
		expect(arrivedBy(SESSION)?.givenBack, "what the arrival kept").toBe(
			undefined,
		);
	});

	it("carries on the tree the session runs in, and one it runs in a folder of", async () => {
		const at = await left();
		mkdirSync(join(at.given, "docs"));
		cameBack(at);

		for (const cwd of [at.given, join(at.given, "docs")]) {
			const again = await carried(at, [at.kept, at.given], cwd);

			expect(named(again), cwd).toEqual(BOTH);
			// Carried again, this machine's word is of another carry: the
			// arrival's is of the one before it, so it is said anew.
			cameBack(at);
		}
		expect(lies(at.given)).toBe("there");
	});

	it("carries every tree where the done file it came by says no release, or says them as an older harness did", async () => {
		const at = await left();
		for (const released of [undefined, GIVEN, [GIVEN], [7, "trees"]]) {
			cameBack(at, { released });

			const again = await carried(at);

			expect(named(again), JSON.stringify(released)).toEqual(BOTH);
		}
		expect(lies(at.given)).toBe("there");
	});

	it("carries every tree where it came back by no arrival", async () => {
		const at = await left();
		// A done file lies there all the same, which nothing reads.
		mkdirSync(at.others, { recursive: true });
		writeFileSync(doneFileOf(at.others, SESSION), JSON.stringify(cameBy(at)));

		const again = await carried(at);

		expect(named(again)).toEqual(BOTH);
		expect(lies(at.given)).toBe("there");
	});

	it("carries every tree where the arrival's done file was another session's or another hypha's", async () => {
		const at = await left();
		for (const over of [{ session: "s-2" }, { quest: "QEST-20261218-B" }]) {
			cameBack(at, over);

			const again = await carried(at);

			expect(named(again), JSON.stringify(over)).toEqual(BOTH);
		}
		expect(lies(at.given)).toBe("there");
	});
});

describe("a done file or a patch written anew in the handover", () => {
	// Both lie where a fenced command of the hypha writes, for as long
	// as the session is away and after. Written anew to match a tree,
	// they had the tree read as standing as it was left.
	/** Rewrites this machine's done file so it says the given tree stood at its head now. */
	const forgedAtHeadNow = async (at: Here) => {
		const head = (await git(at.given, "rev-parse", "HEAD")).trim();
		const mine = own(at);
		const trees = mine.trees.map((tree) =>
			tree.path === GIVEN ? { ...tree, head } : tree,
		);
		writeFileSync(
			doneFileOf(at.from, SESSION),
			JSON.stringify({ ...mine, trees }),
		);
	};

	it("carries on a tree with a commit since, though the done file was written anew to name it while the session was away", async () => {
		const at = await left();
		await commit(at.given, "since.txt", "made since\n");
		await forgedAtHeadNow(at);
		cameBack(at);

		const again = await carried(at);

		expect(named(again)).toEqual(BOTH);
		expect(lies(at.given)).toBe("there");
		expect(again.released?.[0]).toMatchObject({ path: GIVEN, did: "kept" });
	});

	it("carries on such a tree though the done file was written anew once the session was back", async () => {
		const at = await left();
		cameBack(at);
		await commit(at.given, "since.txt", "made since\n");
		await forgedAtHeadNow(at);

		const again = await carried(at);

		expect(named(again)).toEqual(BOTH);
		expect(lies(at.given)).toBe("there");
	});

	it("carries on a tree with a change since, though its patch was written anew to be that change", async () => {
		const at = await left((given) =>
			writeFileSync(join(given, "draft.txt"), "never added\n"),
		);
		cameBack(at);
		writeFileSync(join(at.given, "draft.txt"), "written since\n");
		const patch = own(at).trees.find(({ path }) => path === GIVEN)?.patch;
		expect(patch, "the given tree went with a patch").toBeDefined();
		const now = folder(made, "now");
		await patchChanges(exec, at.given, now, "now");
		writeFileSync(
			join(at.from, patch ?? ""),
			readFileSync(join(now, "now.patch")),
		);

		const again = await carried(at);

		expect(named(again)).toEqual(BOTH);
		expect(lies(at.given)).toBe("there");
		expect(again.released?.[0]).toMatchObject({
			did: "kept",
			why: "Its uncommitted changes differ from the ones carried.",
		});
	});

	it("lets a tree go by this machine's own word though its done file and patch are gone from the handover", async () => {
		const at = await left((given) =>
			writeFileSync(join(given, "draft.txt"), "never added\n"),
		);
		cameBack(at);
		rmSync(at.from, { recursive: true });

		const again = await carried(at);

		expect(named(again)).toEqual([KEPT]);
		expect(lies(at.given)).toBe("gone");
	});
});

describe("a carry this machine wrote down otherwise, or not at all", () => {
	it("lets nothing go where no word of the carry stands by the leaving, and writes why in its record", async () => {
		const at = await left();
		cameBack(at);
		rmSync(leftDir(), { recursive: true });

		const again = await carried(at);

		expect(named(again)).toEqual(BOTH);
		expect(again.released, "no tree was asked of").toBeUndefined();
		expect(recordedHere()).toEqual([
			expect.objectContaining({
				session: SESSION,
				kind: "failed",
				why: expect.stringContaining("holds no word of its own"),
			}),
		]);
	});

	it("lets nothing go where the word is of another carry by then, or of another hypha", async () => {
		const at = await left();
		const noted = notedHere();
		for (const other of [
			{ ...noted, carry: after(own(at), 1) },
			{ ...noted, quest: "QEST-20261218-B" },
		]) {
			cameBack(at);
			noteLeft(SESSION, other);

			const again = await carried(at);

			expect(named(again), JSON.stringify(other)).toEqual(BOTH);
			expect(recordedHere().at(-1)?.why).toContain("of another carry");
			noteLeft(SESSION, noted);
		}
		expect(lies(at.given)).toBe("there");
	});

	// As a harness from before this left it: nothing it carried is let go.
	it("is told of no tree given back where this machine wrote down no carry of the session", async () => {
		const at = await left();
		rmSync(leftDir(), { recursive: true });

		cameBack(at);

		expect(arrivedBy(SESSION)).toEqual({
			carry: cameBy(at).at,
			took: [{ at: at.kept, named: KEPT }],
		});
	});

	it("writes down each carry over the one before, with the sum of each tree's patch", async () => {
		const at = await left((given) =>
			writeFileSync(join(given, "draft.txt"), "never added\n"),
		);
		const mine = own(at);

		expect(notedHere()).toEqual({
			carry: mine.at,
			quest: HYPHA,
			trees: mine.trees.map((tree) =>
				tree.patch === undefined
					? { tree }
					: { tree, changes: expect.stringMatching(/^[0-9a-f]{64}$/) },
			),
		});
		expect(
			notedHere().trees.filter((one) => one.changes !== undefined),
			"the given tree went with a patch",
		).toHaveLength(1);

		const again = await carried(at, [at.kept]);

		expect(leftBy(SESSION)).toEqual({
			carry: again.handover.at,
			quest: HYPHA,
			trees: [{ tree: again.handover.trees[0] }],
		});
	});
});

describe("who else holds a tree the session gave back", () => {
	/** The process `pid`, as a record names a holder that runs. */
	const running = async (pid: number) => {
		const startedAt = await systemFacts.startedAt(pid);
		if (startedAt === undefined) throw new Error(`${pid} can't be read`);
		return { pid, startedAt };
	};
	const us = () => running(process.pid);

	it("is not the carrying process, whose row its record holds", async () => {
		const at = await left();
		rmSync(treeRecordDir(), { recursive: true, force: true });
		holds(at.kept);
		holds(at.given, [await us()]);
		cameBack(at);

		const again = await carried(at);

		expect(named(again)).toEqual([KEPT]);
		expect(lies(at.given)).toBe("gone");
	});

	it("is another process that runs, whose row keeps the tree and has it carried on", async () => {
		const at = await left();
		rmSync(treeRecordDir(), { recursive: true, force: true });
		holds(at.kept);
		// The process that started this one runs for as long as it does.
		holds(at.given, [await us(), await running(process.ppid)]);
		cameBack(at);

		const again = await carried(at);

		expect(named(again)).toEqual(BOTH);
		expect(lies(at.given)).toBe("there");
		expect(again.released?.[0]).toMatchObject({
			kind: "tree",
			path: GIVEN,
			did: "kept",
			why: expect.stringContaining("1 live session holds it"),
		});
	});

	it("is not a process that has gone", async () => {
		const at = await left();
		rmSync(treeRecordDir(), { recursive: true, force: true });
		holds(at.kept);
		holds(at.given, [{ pid: 2 ** 22 - 3, startedAt: 1 }]);
		cameBack(at);

		const again = await carried(at);

		expect(named(again)).toEqual([KEPT]);
	});
});

describe("what an arrival writes down for the next carry from here", () => {
	it("keeps the carry it came by, the trees it took and those given back of the carry this machine wrote down", async () => {
		const at = await left();
		const mine = own(at);

		cameBack(at);

		expect(arrivedBy(SESSION)).toEqual({
			carry: after(mine, 60_000),
			took: [{ at: at.kept, named: KEPT }],
			givenBack: { carry: mine.at, trees: [GIVEN] },
		});
	});

	// The done file in the handover says what it likes: only this
	// machine's own word names the carry a release is held to.
	it("keeps those given back though this machine's done file in the handover says another time, or is gone", async () => {
		const at = await left();
		const mine = own(at);
		const by = cameBy(at);
		const file = doneFileOf(at.from, SESSION);
		for (const write of [
			() => writeFileSync(file, JSON.stringify({ ...mine, at: by.at })),
			() => rmSync(file),
		]) {
			write();

			noteArrival({ handover: by, home: at.home, took: [] });

			expect(arrivedBy(SESSION)?.givenBack).toEqual({
				carry: mine.at,
				trees: [GIVEN],
			});
		}
	});

	it("takes away what the arrival before it wrote where its done file says no time", async () => {
		const at = await left();
		cameBack(at);

		cameBack(at, { at: undefined });

		expect(arrivedBy(SESSION)).toBeUndefined();
	});

	it("takes away the releases noted of the session, which its last done file from here said", async () => {
		const at = await left();
		mkdirSync(releasedDir(), { recursive: true });
		writeFileSync(
			join(releasedDir(), `${SESSION}.json`),
			JSON.stringify([{ at: "/gone", path: "~/far", carry: "a-carry" }]),
		);
		expect(releasedBy(SESSION), "noted before it arrives").toHaveLength(1);

		cameBack(at);

		expect(releasedBy(SESSION)).toEqual([]);
	});

	it("writes nothing for the trees a hypha's own carry brought", async () => {
		const at = await left();

		cameBack(at, { session: HYPHA });

		expect(arrivedBy(HYPHA)).toBeUndefined();
		expect(arrivedBy(SESSION)).toBeUndefined();
	});
});

describe("asking which trees a session gave back, and letting them go", () => {
	/** What is asked of a carry of both trees from `at`. */
	const asked = (at: Here) => ({
		exec,
		home: at.home,
		into: at.from,
		quest: HYPHA,
		session: SESSION,
		trees: [at.kept, at.given],
	});
	const GONE = { kind: "tree", path: GIVEN, did: "gone" } as const;

	/** The trees a carry of both from `at` may let go, which there must be. */
	const givenAt = (at: Here) => {
		const given = givenBackHere(asked(at));
		if (given === undefined) throw new Error("no tree was given back");
		return given;
	};
	/** `trees` as given back, with this machine's word of its last carry. */
	const givenOf = (trees: { tree: string; path: string }[]) => ({
		trees,
		noted: notedHere(),
	});

	it("names the tree as the carry was given it and as the carry that left it named it, with that carry's word", async () => {
		const at = await left();
		cameBack(at);

		expect(givenBackHere(asked(at))).toEqual({
			trees: [{ tree: at.given, path: GIVEN }],
			noted: notedHere(),
		});
	});

	it("names none that holds the checkout the session was started in, or any folder it stands in", async () => {
		const at = await left();
		cameBack(at);

		for (const stands of [[at.given], [join(at.given, "src", "lib")]]) {
			expect(
				givenBackHere({ ...asked(at), stands }),
				stands[0],
			).toBeUndefined();
		}
		expect(
			givenBackHere({ ...asked(at), stands: [at.home, at.kept] })?.trees,
			"one that stands beside it",
		).toHaveLength(1);
	});

	// Let go, its folder would take the inner tree with it, which the
	// session holds still and the carry would then find gone.
	it("names none that holds another tree the carry still takes", async () => {
		const at = await left();
		cameBack(at);
		const inner = join(at.given, "sub", "inner");

		expect(
			givenBackHere({ ...asked(at), trees: [at.kept, at.given, inner] }),
		).toBeUndefined();
	});

	it("names none the carry isn't given", async () => {
		const at = await left();
		cameBack(at);

		expect(givenBackHere({ ...asked(at), trees: [at.kept] })).toBeUndefined();
	});

	it("names none for the trees a hypha's own carry takes", async () => {
		const at = await left();
		cameBack(at);
		copyFileSync(
			join(arrivedDir(), `${SESSION}.json`),
			join(arrivedDir(), `${HYPHA}.json`),
		);
		expect(arrivedBy(HYPHA)?.givenBack, "an arrival's word lies there").toEqual(
			expect.objectContaining({ trees: [GIVEN] }),
		);

		expect(givenBackHere({ ...asked(at), session: HYPHA })).toBeUndefined();
	});

	it("settles only the tree given back, by the name the carry that left it gave it", async () => {
		const at = await left();
		cameBack(at);
		const settled: string[] = [];

		const back = await letGoGiven(
			{
				...asked(at),
				settles: async (tree) => {
					settled.push(tree);
					return [GONE];
				},
			},
			givenAt(at),
		);

		expect(settled).toEqual([GIVEN]);
		expect([...back.gone]).toEqual([at.given]);
		expect(back.lines).toEqual([GONE]);
	});

	it("carries on a tree its settle kept, and one it said nothing of", async () => {
		const at = await left();
		cameBack(at);
		const lines = [
			[{ kind: "tree", path: GIVEN, did: "kept", why: "It holds work." }],
			[{ kind: "failed", why: "Nothing was carried." }],
			// Another tree's line lets this one go nowhere.
			[{ kind: "tree", path: KEPT, did: "let go" }],
		] as const;

		for (const said of lines) {
			const back = await letGoGiven(
				{ ...asked(at), settles: async () => said },
				givenAt(at),
			);

			expect([...back.gone], JSON.stringify(said)).toEqual([]);
			expect(back.lines).toEqual(said);
		}
	});

	// A tree let go is gone from the disk: handed to the carry again,
	// it was told as one that stays here.
	it("keeps a tree let go out of the carry where the settle of a later one throws", async () => {
		const at = await left();
		const given = givenOf([
			{ tree: at.given, path: GIVEN },
			{ tree: at.kept, path: KEPT },
		]);

		const back = await letGoGiven(
			{
				...asked(at),
				settles: async (tree) => {
					if (tree === KEPT) throw new Error("no git here");
					return [GONE];
				},
			},
			given,
		);

		expect([...back.gone]).toEqual([at.given]);
		expect(back.lines).toEqual([GONE]);
	});

	it("asks of no tree the records don't name the session on, saying so, and of none where they can't be read", async () => {
		const at = await left();
		const given = givenOf([{ tree: at.given, path: GIVEN }]);
		const settles = async () => {
			throw new Error("asked of a tree the session doesn't hold");
		};

		const unheld = await letGoGiven(
			{ ...asked(at), settles, held: async () => [at.kept] },
			given,
		);
		const unread = await letGoGiven(
			{
				...asked(at),
				settles,
				held: async () => {
					throw new Error("the records' folder can't be looked at");
				},
			},
			given,
		);

		expect([...unheld.gone, ...unread.gone]).toEqual([]);
		expect(unheld.lines).toEqual([
			{
				kind: "tree",
				path: GIVEN,
				did: "kept",
				why: "The work tool's records here don't name the session on it, so it is carried on.",
			},
		]);
		expect(unread.lines).toEqual([]);
		expect(lies(at.given)).toBe("there");
	});
});

describe("what a carry says of the trees its session released here", () => {
	it("says in its done file each release noted here whose folder it doesn't hand on", async () => {
		const at = await left();
		mkdirSync(releasedDir(), { recursive: true });
		const noted = [
			{
				at: join(at.home, "trees", "app-gone"),
				path: "~/far/gone",
				carry: "c-1",
			},
			// Cut again at the place it was released from: it goes.
			{ at: at.kept, path: "~/far/topic", carry: "c-1" },
		];
		writeFileSync(
			join(releasedDir(), `${SESSION}.json`),
			JSON.stringify(noted),
		);

		const again = await carried(at);

		const said = [{ path: "~/far/gone", carry: "c-1" }];
		expect(again.handover.released).toEqual(said);
		expect(own(at).released, "as the done file reads").toEqual(said);
	});

	it("says nothing of a release where it released none", async () => {
		const at = await left();

		expect("released" in own(at), "a word of trees released").toBe(false);
	});
});
