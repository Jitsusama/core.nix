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
 * carry than this machine's own done file is of, as where its
 * arrival there was refused, one no record names the session on, one
 * another process holds, one whose done file or patch was written
 * since the arrival read them, and one the session runs in.
 */

import {
	copyFileSync,
	mkdirSync,
	readFileSync,
	renameSync,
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
	standingOf,
} from "../../../../lib/internal/carry/arrived-by.ts";
import {
	givenBackHere,
	letGoGiven,
	noteArrival,
} from "../../../../lib/internal/carry/given-back.ts";
import { doneFileOf } from "../../../../lib/internal/carry/handover.ts";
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
	own,
	recordedHere,
	runsHere,
} from "./support/giving-back.ts";
import { commit, exec, lies } from "./support/machines.ts";
import { SESSION } from "./support/settling.ts";

afterEach(clearGivenBack);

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
	it("carries on one released of another carry than this machine's own done file is of", async () => {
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
			from: at.others,
			home: at.home,
			took: [
				{ at: at.kept, named: KEPT },
				{ at: at.given, named: GIVEN },
			],
			own: at.from,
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
			// Carried again, this machine's done file is another: the
			// arrival's word is of the one before it, so it is said anew.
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

describe("a done file or a patch written since the arrival read it", () => {
	// Both lie where a fenced command of the hypha writes: one that
	// wrote the patch anew to match a tree could have its work since let go.
	it("lets nothing go where this machine's own done file was written again, the same bytes", async () => {
		const at = await left();
		cameBack(at);
		const file = doneFileOf(at.from, SESSION);
		writeFileSync(file, readFileSync(file));

		const again = await carried(at);

		expect(named(again)).toEqual(BOTH);
		expect(lies(at.given)).toBe("there");
	});

	it("lets nothing go where another file was put in its place under its name", async () => {
		const at = await left();
		const file = doneFileOf(at.from, SESSION);
		// Made before the arrival, as a command that waits for it would.
		copyFileSync(file, `${file}.other`);
		cameBack(at);
		renameSync(`${file}.other`, file);

		const again = await carried(at);

		expect(named(again)).toEqual(BOTH);
	});

	it("lets no tree go whose patch was written again", async () => {
		const at = await left((given) =>
			writeFileSync(join(given, "draft.txt"), "never added\n"),
		);
		cameBack(at);
		const patch = own(at).trees.find(({ path }) => path === GIVEN)?.patch;
		expect(patch, "the given tree went with a patch").toBeDefined();
		const file = join(at.from, patch ?? "");
		writeFileSync(file, readFileSync(file));

		const again = await carried(at);

		expect(named(again)).toEqual(BOTH);
		expect(lies(at.given)).toBe("there");
	});

	it("lets nothing go by an arrival's word of another folder than the carry writes into", async () => {
		const at = await left();
		const elsewhere = join(at.from, "..", "skiff");
		mkdirSync(elsewhere);
		copyFileSync(doneFileOf(at.from, SESSION), doneFileOf(elsewhere, SESSION));
		noteArrival({
			handover: cameBy(at),
			from: at.others,
			home: at.home,
			took: [],
			own: elsewhere,
		});

		const again = await carried(at);

		expect(named(again)).toEqual(BOTH);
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
	it("keeps the carry it came by, the trees it took and those given back, with how the files stood", async () => {
		const at = await left((given) =>
			writeFileSync(join(given, "draft.txt"), "never added\n"),
		);
		const mine = own(at);
		const patch = mine.trees.find(({ path }) => path === GIVEN)?.patch ?? "";

		cameBack(at);

		expect(arrivedBy(SESSION)).toEqual({
			carry: after(mine, 60_000),
			took: [{ at: at.kept, named: KEPT }],
			givenBack: {
				file: doneFileOf(at.from, SESSION),
				done: standingOf(doneFileOf(at.from, SESSION)),
				carry: mine.at,
				trees: [{ path: GIVEN, patch: standingOf(join(at.from, patch)) }],
			},
		});
	});

	it("keeps no tree given back where this machine wrote no done file of the session, or one that says no time", async () => {
		const at = await left();
		const file = doneFileOf(at.from, SESSION);
		const { at: _at, ...untimed } = own(at);
		const by = cameBy(at);
		for (const write of [
			() => writeFileSync(file, JSON.stringify(untimed)),
			() => rmSync(file),
		]) {
			write();

			noteArrival({
				handover: by,
				from: at.others,
				home: at.home,
				took: [],
				own: at.from,
			});

			expect(arrivedBy(SESSION)).toEqual({ carry: by.at, took: [] });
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

	it("names the tree as the carry was given it and as this machine's done file names it", async () => {
		const at = await left();
		cameBack(at);

		expect(givenBackHere(asked(at))).toEqual([{ tree: at.given, path: GIVEN }]);
	});

	it("names none that holds the checkout the session was started in, or any folder it stands in", async () => {
		const at = await left();
		cameBack(at);

		for (const stands of [[at.given], [join(at.given, "src", "lib")]]) {
			expect(givenBackHere({ ...asked(at), stands }), stands[0]).toEqual([]);
		}
		expect(
			givenBackHere({ ...asked(at), stands: [at.home, at.kept] }),
			"one that stands beside it",
		).toHaveLength(1);
	});

	it("names none the carry isn't given", async () => {
		const at = await left();
		cameBack(at);

		expect(givenBackHere({ ...asked(at), trees: [at.kept] })).toEqual([]);
	});

	it("names none for the trees a hypha's own carry takes", async () => {
		const at = await left();
		cameBack(at);
		renameSync(
			join(arrivedDir(), `${SESSION}.json`),
			join(arrivedDir(), `${HYPHA}.json`),
		);
		expect(arrivedBy(HYPHA)?.givenBack, "an arrival's word lies there").toEqual(
			expect.objectContaining({ trees: [{ path: GIVEN }] }),
		);

		expect(givenBackHere({ ...asked(at), session: HYPHA })).toEqual([]);
	});

	it("settles only the tree given back, by the name this machine's done file gives it", async () => {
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
			givenBackHere(asked(at)),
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
				givenBackHere(asked(at)),
			);

			expect([...back.gone], JSON.stringify(said)).toEqual([]);
			expect(back.lines).toEqual(said);
		}
	});

	// A tree let go is gone from the disk: handed to the carry again,
	// it was told as one that stays here.
	it("keeps a tree let go out of the carry where the settle of a later one throws", async () => {
		const at = await left();
		const given = [
			{ tree: at.given, path: GIVEN },
			{ tree: at.kept, path: KEPT },
		];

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

	it("asks of no tree the records don't name the session on, and of none where they can't be read", async () => {
		const at = await left();
		const given = [{ tree: at.given, path: GIVEN }];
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
