/**
 * Taking back the snapshots another provider cut, as World's are, from
 * the live sessions that pinned them and left them unasked for a day.
 * Until 5 December only a session's end let one go, and one session on
 * a Mac held 2,100 of them with the disk 96% full.
 */

import { existsSync, rmSync, utimesSync } from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type {
	HeldTree,
	TreeProvider,
} from "../../../../lib/core/work/broker.ts";
import { TreeGoing } from "../../../../lib/core/work/memory.ts";
import {
	type SweepDeps,
	sweepEndedTrees,
} from "../../../../lib/core/work/sweep.ts";
import {
	disposeAll,
	ENDED,
	elsewhere,
	exec,
	listedByKey,
	machineWithUs,
	RUNNING,
	setUp,
	US_STARTED,
} from "../support/sweep-live.ts";

afterEach(() => {
	disposeAll();
});

type Setup = Awaited<ReturnType<typeof setUp>>;

/** The commit the snapshots here say they were cut at. */
const COMMIT = "a".repeat(40);
/** The key of a snapshot named `name`, as a provider files one. */
const keyOf = (name: string): string => `snapshot-world-${name}-${COMMIT}`;
const HOUR_MS = 60 * 60 * 1000;
const DAY_MS = 24 * HOUR_MS;

/** The record file of the tree filed under `key`. */
const recordOf = (setup: Setup, key: string): string =>
	join(dirname(setup.lockPath), "cut", `${key}.json`);

/** Date the record under `key` as last asked for `ago` back. */
function askedAgo(setup: Setup, key: string, ago: number): void {
	const then = new Date(Date.now() - ago);
	utimesSync(recordOf(setup, key), then, then);
}

/**
 * A snapshot another provider cut that a session still running holds,
 * last asked for `ago` back, two days by default. Its folder is put ten
 * days back, so its record alone dates its last use.
 */
function heldSnapshot(setup: Setup, name: string, ago = 2 * DAY_MS): string {
	const key = keyOf(name);
	const path = setup.elsewhereTree(key, { shareable: true, owners: [RUNNING] });
	const held = setup.memory.recall().find((one) => one.path === path);
	if (held === undefined) throw new Error("no record of the snapshot");
	setup.memory.remember({ ...held, sessions: ["its-session"] });
	const long = new Date(Date.now() - 10 * DAY_MS);
	for (const one of [join(path, "src", "file"), join(path, "src"), path]) {
		utimesSync(one, long, long);
	}
	askedAgo(setup, key, ago);
	return path;
}

/** How a record comes to name no owner. */
const NAMING_NOBODY = [
	["an empty list of owners", { owners: [] }],
	// As records were written before the broker stamped who cut a tree.
	["no owners at all", { owners: undefined }],
	// A record is a file anybody may edit: neither is a holder.
	["owners that are no list", { owners: {} }],
	["a list holding no owner", { owners: [{ pid: "4002" }] }],
] as const;

/**
 * A snapshot as {@link heldSnapshot} makes one, its record changed to
 * name no owner as `how` says: one nothing can ever read as ended,
 * which stood for good in neither list of any sweep.
 */
function unownedSnapshot(
	setup: Setup,
	name: string,
	how: (typeof NAMING_NOBODY)[number][1],
	ago = 2 * DAY_MS,
): string {
	const path = heldSnapshot(setup, name, ago);
	const held = setup.memory.recall().find((one) => one.path === path);
	if (held === undefined) throw new Error("no record of the snapshot");
	// Written as a file's text says it, which no type of ours holds to.
	setup.memory.remember(JSON.parse(JSON.stringify({ ...held, ...how })));
	askedAgo(setup, keyOf(name), ago);
	return path;
}

/**
 * A sweep of `setup` with `provider` loaded, or none where it is null,
 * and whatever else it is told.
 */
const sweep = (
	setup: Setup,
	provider: TreeProvider | null = elsewhere(undefined),
	more: Partial<SweepDeps> = {},
) =>
	sweepEndedTrees({
		exec,
		memory: setup.memory,
		claims: [],
		lockPath: setup.lockPath,
		facts: machineWithUs,
		busyAmong: async () => new Set(),
		providers: () => (provider === null ? [] : [provider]),
		...more,
	});

/**
 * A provider whose release of the tree at `stuck` fails saying the tree
 * stands and of any other removes it, with the paths it was asked to
 * release, in order.
 */
function standing(stuck: string): { provider: TreeProvider; asked: string[] } {
	const asked: string[] = [];
	const provider = elsewhere(undefined, async (held) => {
		asked.push(held.path);
		if (held.path === stuck) {
			throw Object.assign(new Error("it stands"), { treeStands: true });
		}
		rmSync(held.path, { recursive: true, force: true });
	});
	return { provider, asked };
}

describe("a provider's snapshot a live session holds", () => {
	it("goes through its provider once nobody has asked for it in a day, saying whose it was", async () => {
		const setup = await setUp();
		const path = heldSnapshot(setup, "old");

		const outcome = await sweep(setup);

		expect(outcome.taken).toEqual([
			{
				path,
				sessions: ["its-session"],
				commit: COMMIT,
				why: "unasked for 48 h while its session stayed open",
			},
		]);
		expect(existsSync(path), "its folder is gone").toBe(false);
		expect(setup.memory.recall(), "its record is gone").toEqual([]);
	});

	it("goes an hour past the day, and stays an hour short of it", async () => {
		const setup = await setUp();
		const past = heldSnapshot(setup, "past", DAY_MS + HOUR_MS);
		const short = heldSnapshot(setup, "short", DAY_MS - HOUR_MS);

		const outcome = await sweep(setup);

		expect(outcome.taken.map((one) => one.path)).toEqual([past]);
		expect(outcome.idleUnjudged, "the phase ran whole").toBeUndefined();
		expect(existsSync(short), "the one asked for within the day stands").toBe(
			true,
		);
	});

	it("stays while a reader sent to it by path, or its folder changing, dates a use within the day", async () => {
		const setup = await setUp();
		const read = heldSnapshot(setup, "read");
		const record = setup.memory.recall().find((one) => one.path === read);
		if (record === undefined) throw new Error("no record of the snapshot");
		setup.memory.remember({ ...record, usedAt: Date.now() - HOUR_MS });
		askedAgo(setup, keyOf("read"), 2 * DAY_MS);
		const changed = heldSnapshot(setup, "changed");
		const now = new Date();
		utimesSync(changed, now, now);

		const outcome = await sweep(setup);

		expect(outcome.taken).toEqual([]);
		expect(outcome.idleUnjudged, "the phase ran whole").toBeUndefined();
		expect(existsSync(read) && existsSync(changed), "both stand").toBe(true);
	});

	// Its session lives, so nothing tells its provider that it ended,
	// at its judging or as it is taken, in a run that would say so of
	// an ended tree: one that paces its removals, whose node's whole
	// word says the snapshot's record free.
	it("is judged and taken by its provider told nothing of its sessions having ended", async () => {
		const setup = await setUp();
		const path = heldSnapshot(setup, "held");
		const told: (boolean | undefined)[] = [];
		const provider: TreeProvider = {
			...elsewhere(undefined),
			whyKept: async (_, options) => {
				told.push(options?.ended);
				return undefined;
			},
			release: async (held, options) => {
				told.push(options?.ended);
				rmSync(held.path, { recursive: true, force: true });
			},
		};

		const outcome = await sweep(setup, provider, {
			betweenIdleTakes: async () => {},
			nodeStands: async () => ({
				stands: new Map([["its-session", "ended" as const]]),
				whole: [
					[
						{
							claim: "a-record.json",
							tree: path,
							is: "free",
							sessions: new Map([
								[
									"its-session",
									{ is: "ended", by: ["own", "seen", "leaving"] },
								],
							]),
						},
					],
				],
			}),
		});

		expect(outcome.taken, "it went").toHaveLength(1);
		expect(told, "at its judging and at its release").toEqual([
			undefined,
			undefined,
		]);
	});

	it("stays when its provider keeps it, saying why, and is passed over unasked while nothing uses it", async () => {
		const setup = await setUp();
		const path = heldSnapshot(setup, "kept");
		let asked = 0;
		const keeping: TreeProvider = {
			...elsewhere(undefined),
			whyKept: async () => {
				asked += 1;
				return "it holds uncommitted changes";
			},
		};

		const first = await sweep(setup, keeping);
		const second = await sweep(setup, keeping);

		expect(first.taken).toEqual([]);
		expect(first.kept).toContainEqual({
			path,
			why: "it holds uncommitted changes",
		});
		expect(second.idleProvidedStood, "passed over the second time").toBe(1);
		expect(asked, "its provider was asked once").toBe(1);
		expect(existsSync(path), "it stands").toBe(true);
	});

	it("stays when its provider can't judge it, saying so, and is asked again next run", async () => {
		const setup = await setUp();
		const path = heldSnapshot(setup, "unjudged");
		let asked = 0;
		const failing: TreeProvider = {
			...elsewhere(undefined),
			whyKept: async () => {
				asked += 1;
				throw new Error("git timed out");
			},
		};

		const first = await sweep(setup, failing);
		await sweep(setup, failing);

		expect(first.kept).toContainEqual({
			path,
			why: "its provider couldn't judge it: git timed out",
		});
		expect(asked, "asked each run").toBe(2);
		expect(existsSync(path), "it stands").toBe(true);
	});

	it("stays when its provider says its keep only waits its turn, is asked again next run, and goes once judged spent", async () => {
		const setup = await setUp();
		const path = heldSnapshot(setup, "waiting");
		const waits = "it waits its turn to be read";
		const said: (string | undefined)[] = [waits, waits, undefined];
		let asked = 0;
		const pacing: TreeProvider = {
			...elsewhere(undefined),
			whyKept: async () => {
				asked += 1;
				return said[asked - 1];
			},
			waitsItsTurn: (why) => why === waits,
		};

		const first = await sweep(setup, pacing);
		const second = await sweep(setup, pacing);
		const third = await sweep(setup, pacing);

		expect(first.kept).toContainEqual({ path, why: waits });
		expect(second.kept, "said again, not passed over").toContainEqual({
			path,
			why: waits,
		});
		expect(second.idleProvidedStood, "none passed over").toBe(undefined);
		expect(asked, "asked each run").toBe(3);
		expect(third.taken.map((one) => one.path)).toEqual([path]);
	});

	it("is passed over unasked for a keep its provider says is no wait for a turn", async () => {
		const setup = await setUp();
		heldSnapshot(setup, "kept");
		let asked = 0;
		const keeping: TreeProvider = {
			...elsewhere(undefined),
			whyKept: async () => {
				asked += 1;
				return "it holds uncommitted changes";
			},
			waitsItsTurn: () => false,
		};

		await sweep(setup, keeping);
		const second = await sweep(setup, keeping);

		expect(second.idleProvidedStood, "passed over the second time").toBe(1);
		expect(asked, "its provider was asked once").toBe(1);
	});

	it("stays when its provider can't say what it keeps, or isn't loaded", async () => {
		const { whyKept: _, ...silent } = elsewhere(undefined);
		for (const [how, provider] of Object.entries({
			"it can't say": silent,
			"it isn't loaded": null,
		})) {
			const setup = await setUp();
			const path = heldSnapshot(setup, "kept");

			const outcome = await sweep(setup, provider);

			expect(outcome.taken, how).toEqual([]);
			expect(outcome.idleUnjudged, how).toBeUndefined();
			expect(existsSync(path), how).toBe(true);
		}
	});

	it("stays while a process works in it, or a quest claims it", async () => {
		const busy = await setUp();
		const worked = heldSnapshot(busy, "worked");
		const claimed = await setUp();
		const wanted = heldSnapshot(claimed, "wanted");

		const first = await sweep(busy, elsewhere(undefined), {
			busyAmong: async () => new Set([worked]),
		});
		const second = await sweep(claimed, elsewhere(undefined), {
			claims: [wanted],
		});

		expect(first.taken, "taken from under a process").toEqual([]);
		expect(second.taken, "taken from a quest").toEqual([]);
		expect(
			[first.idleUnjudged, second.idleUnjudged],
			"each phase ran whole",
		).toEqual([undefined, undefined]);
		expect(existsSync(worked) && existsSync(wanted), "both stand").toBe(true);
	});

	it.each(NAMING_NOBODY)(
		"goes once nobody has asked for it in a day though its record names nobody, by %s, saying so",
		async (_how, how) => {
			const setup = await setUp();
			const path = unownedSnapshot(setup, "nobodys", how);
			const told: (boolean | undefined)[] = [];
			const provider: TreeProvider = {
				...elsewhere(undefined),
				whyKept: async (_, options) => {
					told.push(options?.ended);
					return undefined;
				},
			};

			const outcome = await sweep(setup, provider);

			expect(outcome.taken).toEqual([
				{
					path,
					sessions: ["its-session"],
					commit: COMMIT,
					why: "unasked for 48 h, its record naming no holder",
				},
			]);
			expect(told, "its provider, told nothing ended").toEqual([undefined]);
			expect(existsSync(path), "its folder is gone").toBe(false);
			expect(setup.memory.recall(), "its record is gone").toEqual([]);
		},
	);

	it.each(NAMING_NOBODY)(
		"stays, its record naming nobody by %s, for a use within the day, a claim, a process in it, and its provider's word, silence or absence",
		async (_how, how) => {
			const kept = async (
				ago: number,
				provider: TreeProvider | null,
				more: (path: string) => Partial<SweepDeps> = () => ({}),
			) => {
				const setup = await setUp();
				const path = unownedSnapshot(setup, "nobodys", how, ago);
				const outcome = await sweep(setup, provider, more(path));
				return {
					taken: outcome.taken.length,
					kept: outcome.kept.map((one) => one.why),
					unjudged: outcome.idleUnjudged,
					stands: existsSync(path),
					records: setup.memory.recall().length,
				};
			};
			const free = elsewhere(undefined);
			const silent = { taken: 0, kept: [], stands: true, records: 1 };

			expect(
				await kept(DAY_MS - HOUR_MS, free),
				"asked for within the day",
			).toEqual(silent);
			expect(
				await kept(2 * DAY_MS, free, (path) => ({ claims: [path] })),
				"a hypha's claim",
			).toEqual(silent);
			expect(
				await kept(2 * DAY_MS, free, (path) => ({
					busyAmong: async () => new Set([path]),
				})),
				"a process working in it",
			).toEqual(silent);
			expect(
				await kept(2 * DAY_MS, elsewhere("it holds uncommitted changes")),
				"its provider keeping it",
			).toEqual({ ...silent, kept: ["it holds uncommitted changes"] });
			const { whyKept: _, ...mute } = free;
			expect(
				await kept(2 * DAY_MS, mute),
				"a provider that can't say what it keeps",
			).toEqual(silent);
			// What alone keeps a tree a carry filed, which no broker loads.
			expect(
				await kept(2 * DAY_MS, null),
				"a provider that isn't loaded",
			).toEqual(silent);
		},
	);

	// The memory clears no mark to a record naming nobody, which the
	// ended rules could never read as spent: it names whoever tried,
	// this process here, so they judge the tree once that has ended.
	// It rests as any snapshot whose release left it standing does.
	it.each(NAMING_NOBODY)(
		"is kept, its record naming nobody by %s, when its provider fails saying the tree stands, and names whoever tried, going once that has ended and its rest is over",
		async (_how, how) => {
			const setup = await setUp();
			const path = unownedSnapshot(setup, "stuck", how, 3 * DAY_MS);

			const outcome = await sweep(
				setup,
				elsewhere(undefined, async () => {
					throw Object.assign(new Error("it stands"), { treeStands: true });
				}),
			);

			expect(outcome.taken).toEqual([]);
			expect(outcome.kept).toContainEqual({
				path,
				why: "its release left it standing: it stands",
			});
			const [after] = setup.memory.recall();
			expect(
				{
					marked: after?.going !== undefined,
					sessions: after?.sessions,
					owners: after?.owners,
					stands: existsSync(path),
				},
				"its record once the mark is cleared",
			).toEqual({
				marked: false,
				sessions: ["its-session"],
				owners: [
					expect.objectContaining({
						pid: process.pid,
						startedAt: US_STARTED,
					}),
				],
				stands: true,
			});

			// Later runs, in a process of this number started since: the
			// one that tried reads as ended.
			const since = {
				facts: {
					alive: machineWithUs.alive,
					startedAt: async (pid: number) =>
						pid === process.pid ? US_STARTED + 1 : undefined,
				},
			};
			const resting = await sweep(setup, elsewhere(undefined), since);

			expect(resting.taken, "taken while it rests").toEqual([]);
			expect(resting.kept).toContainEqual({
				path,
				why: "it rests a day at most, since at an earlier run its release left it standing: it stands",
			});

			// Its rest is over once a session has asked for it since.
			askedAgo(setup, keyOf("stuck"), 2 * DAY_MS);
			const later = await sweep(setup, elsewhere(undefined), since);

			// Said as a tree with a holder is: its record names one now.
			expect(later.taken).toEqual([
				expect.objectContaining({
					path,
					why: "unasked for 48 h while its session stayed open",
				}),
			]);
			expect(setup.memory.recall(), "its record is gone").toEqual([]);
		},
	);

	// Which record of a folder a listing gives last is the disk's to say,
	// and the line is read off one of them.
	it.each([
		["before", "a-twin"],
		["after", "z-twin"],
	])(
		"says whose it was where a twin listed %s it names nobody",
		async (_where, twin) => {
			const setup = await setUp();
			const path = heldSnapshot(setup, "named");
			const [first] = setup.memory.recall();
			if (first === undefined) throw new Error("no record of the snapshot");
			const { sessions: _, ...unheld } = first;
			setup.memory.remember({
				...unheld,
				identity: { key: keyOf(twin), shareable: true },
				owners: [],
			});
			askedAgo(setup, keyOf(twin), 2 * DAY_MS);
			listedByKey(setup);

			const outcome = await sweep(setup);

			expect(outcome.taken).toEqual([
				{
					path,
					sessions: ["its-session"],
					commit: COMMIT,
					why: "unasked for 48 h while its session stayed open",
				},
			]);
			expect(setup.memory.recall(), "both records are gone").toEqual([]);
		},
	);

	it("stays for a process that comes to work in it after the sweep chose it", async () => {
		const setup = await setUp();
		const path = heldSnapshot(setup, "entered");
		let readings = 0;

		const outcome = await sweep(setup, elsewhere(undefined), {
			// Nobody at the choosing; somebody by the look before the mark.
			busyAmong: async () => {
				readings += 1;
				return readings === 1 ? new Set<string>() : new Set([path]);
			},
		});

		expect(outcome.taken).toEqual([]);
		expect(outcome.kept).toContainEqual({
			path,
			why: "a process works in it",
		});
		expect(
			setup.memory.recall()[0]?.going,
			"its record carries no mark",
		).toBeUndefined();
	});

	it("stays when it isn't a snapshot pinned at a commit, which can't be cut again as it was", async () => {
		const setup = await setUp();
		const path = setup.elsewhereTree("worktree-world-a-branch", {
			owners: [RUNNING],
		});
		const long = new Date(Date.now() - 10 * DAY_MS);
		utimesSync(path, long, long);
		askedAgo(setup, "worktree-world-a-branch", 2 * DAY_MS);

		const outcome = await sweep(setup);

		expect(outcome.taken).toEqual([]);
		expect(outcome.idleUnjudged, "the phase ran whole").toBeUndefined();
		expect(existsSync(path), "it stands").toBe(true);
	});

	it("stays for a session that asks for it while the sweep judges it", async () => {
		const setup = await setUp();
		const path = heldSnapshot(setup, "wanted-again");
		const provider: TreeProvider = {
			...elsewhere(undefined),
			whyKept: async (held: HeldTree) => {
				// Asked for as its provider says it may go.
				await setup.memory.rememberHeldByUs(held, machineWithUs);
				return undefined;
			},
		};

		const outcome = await sweep(setup, provider);

		expect(outcome.taken).toEqual([]);
		expect(outcome.kept.map((one) => one.path)).toEqual([path]);
		expect(existsSync(path), "it stands").toBe(true);
		expect(
			setup.memory.recall()[0]?.going,
			"its record carries no mark",
		).toBeUndefined();
	});

	// World files one tree under two keys, and each record dates its own
	// asks.
	it.each<readonly [string, object]>([
		["whose session ended", { owners: [ENDED] }],
		...NAMING_NOBODY.map(
			([how, owners]) => [`naming nobody by ${how}`, owners] as const,
		),
	])(
		"is dated by every record of its folder, so one a twin %s was asked for within the day stays unmarked",
		async (_whose, owners) => {
			const setup = await setUp();
			const path = heldSnapshot(setup, "twinned");
			const [first] = setup.memory.recall();
			if (first === undefined) throw new Error("no record of the snapshot");
			// Only its twin's ask is recent. Written as a file's text says it,
			// which no type of ours holds to.
			const twin = { ...first, ...owners };
			setup.memory.remember({
				...JSON.parse(JSON.stringify(twin)),
				identity: { key: "its-twin", shareable: true },
			});
			let asked = 0;
			const counting: TreeProvider = {
				...elsewhere(undefined),
				whyKept: async () => {
					asked += 1;
					return undefined;
				},
			};

			const recent = await sweep(setup, counting);
			askedAgo(setup, "its-twin", 3 * DAY_MS);
			const old = await sweep(setup, counting);

			expect(recent.taken, "taken while its twin was asked for").toEqual([]);
			expect(recent.kept, "no attempt was made on it").toEqual([]);
			expect(asked, "its provider was asked only once both were old").toBe(1);
			expect(old.taken.map((one) => one.path)).toEqual([path]);
			expect(setup.memory.recall(), "both records are gone").toEqual([]);
		},
	);

	it("is refused when its provider fails to remove it, its record left saying a removal stopped, and the run takes no more", async () => {
		const setup = await setUp();
		const older = heldSnapshot(setup, "stuck", 3 * DAY_MS);
		const newer = heldSnapshot(setup, "behind");

		const outcome = await sweep(
			setup,
			elsewhere(undefined, async () => {
				throw new Error("its removal failed");
			}),
		);

		expect(outcome.taken).toEqual([]);
		expect(outcome.refused.map((one) => one.path)).toEqual([older]);
		expect(existsSync(older) && existsSync(newer), "both stand").toBe(true);
		const records = new Map(
			setup.memory.recall().map((one) => [one.path, one]),
		);
		// Stopped: marked, with no sweep's lock to say it is still going, so
		// whoever asks for it next finishes the removal and cuts it afresh.
		expect(records.get(older)?.going, "a stopped removal's mark").toEqual(
			expect.not.objectContaining({ lock: expect.anything() }),
		);
		expect(
			records.get(older)?.going,
			"the first is marked",
		).not.toBeUndefined();
		expect(records.get(newer)?.going, "the one behind it").toBeUndefined();
	});

	it("is kept, its record naming its session again, when its provider fails saying the tree stands, and the run goes on to the one behind it", async () => {
		// Until this the run took no more: the one left standing is the
		// oldest, so it was tried first at every run and ended each run's
		// takes again, for good.
		const setup = await setUp();
		const older = heldSnapshot(setup, "stuck", 3 * DAY_MS);
		const newer = heldSnapshot(setup, "behind");
		const before = setup.memory.recall().filter((one) => one.path === older);
		const { provider, asked } = standing(older);

		const outcome = await sweep(setup, provider);

		expect(outcome.refused).toEqual([]);
		expect(outcome.kept).toContainEqual({
			path: older,
			why: "its release left it standing: it stands",
		});
		expect(asked, "the releases asked, oldest first").toEqual([older, newer]);
		expect(outcome.taken.map((one) => one.path)).toEqual([newer]);
		expect(
			setup.memory.recall(),
			"its record, as before the mark, and the other's gone",
		).toEqual(before);
	});

	it("rests once its release left it standing, later runs saying so and asking no release of it", async () => {
		const setup = await setUp();
		const older = heldSnapshot(setup, "stuck", 3 * DAY_MS);
		const { provider, asked } = standing(older);

		await sweep(setup, provider);
		const second = await sweep(setup, provider);

		expect(asked, "one release across both runs").toEqual([older]);
		expect(second.kept).toContainEqual({
			path: older,
			why: "it rests a day at most, since at an earlier run its release left it standing: it stands",
		});
		expect(second.idleProvidedStood, "passed over the second time").toBe(1);
	});

	it("is tried again, its rest over, once a session has asked for it since and left it a day", async () => {
		const setup = await setUp();
		const older = heldSnapshot(setup, "stuck", 3 * DAY_MS);
		const { provider, asked } = standing(older);
		await sweep(setup, provider);
		askedAgo(setup, keyOf("stuck"), 2 * DAY_MS);

		await sweep(setup, provider);

		expect(asked, "a release at each run").toEqual([older, older]);
	});

	it("refuses its own session while it is being removed, as any other", async () => {
		const setup = await setUp();
		const path = heldSnapshot(setup, "going");
		let refusal: unknown;
		const provider = elsewhere(undefined, async (held) => {
			// Its holder lists its trees as the removal runs.
			refusal = await setup.memory
				.rememberHeldByUs(held, machineWithUs)
				.catch((error: unknown) => error);
		});

		const outcome = await sweep(setup, provider);

		expect(refusal, "the holder's ask").toBeInstanceOf(TreeGoing);
		expect(outcome.taken.map((one) => one.path)).toEqual([path]);
	});

	it("takes no more than its share a run, least recently asked for first, and says how many it left", async () => {
		const setup = await setUp();
		heldSnapshot(setup, "a", 3 * DAY_MS);
		heldSnapshot(setup, "b", 2 * DAY_MS);
		// Made last and asked for longest ago, so the order made can't
		// stand in for the order asked.
		const oldest = heldSnapshot(setup, "c", 5 * DAY_MS);

		const outcome = await sweep(setup, elsewhere(undefined), { idleTakes: 1 });

		expect(outcome.taken.map((one) => one.path)).toEqual([oldest]);
		expect(outcome.idleProvidedLeft).toBe(2);
	});
});
