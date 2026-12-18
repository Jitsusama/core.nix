/**
 * The sweep's pass over the folders a start made sessions under a
 * room's trees: every one listed with its sessions, what stands in it
 * and its bytes; an ended session's taken after its capture, moved
 * aside whole first; a living session's left and said to it once; one
 * whose session can't be told left as not known; none by age. And an
 * ended session's folder that holds more than a capture keeps: set
 * aside whole with its note, listed there, taken only once its quiet
 * days have passed, its days begun again where something stands in
 * it, and none of it while the pass stands down.
 */

import {
	mkdirSync,
	readdirSync,
	readFileSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { basename, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Standing } from "../../../../lib/core/work/node-stands.ts";
import {
	type AsideKeeping,
	asideGoes,
	asideKept,
	GOES_MARK,
	noteAt,
	noteRead,
	QUIET_FOR_MS,
} from "../../../../lib/internal/room/lane-aside.ts";
import type { AsideWork } from "../../../../lib/internal/room/lane-aside-work.ts";
import { laneGoes } from "../../../../lib/internal/room/lane-goes.ts";
import type { LaneJudged } from "../../../../lib/internal/room/lanes-listed.ts";
import {
	asideSettled,
	type LanesPassAsk,
	lanesLine,
	lanesPass,
} from "../../../../lib/internal/room/lanes-pass.ts";
import { exec, folder, lies, removeAll } from "../carry/support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const ENDED = "01a24551-25de-7528-af05-ab00eba482f1";
const LIVING = "01a25d87-c885-7bb6-b577-9c3e92a86aed";
const UNTOLD = "01a265b6-a8a4-7ac8-b5f3-63cfed0e2a44";
const HYPHA = "QEST-20261205-ABC123";

/** A room with a session folder of each kind, and a hypha's record. */
function room() {
	const root = folder(made, "room");
	const trees = join(root, "trees");
	const lane = (name: string) => {
		mkdirSync(join(trees, name), { recursive: true });
		writeFileSync(join(trees, name, "notes.md"), `only in ${name}\n`);
		return join(trees, name);
	};
	const ended = lane("abc123-1205082752-3b885b54");
	const living = lane("abc123-1210011829-92a86aed");
	const unknown = lane("abc123-1211152639-ed0e2a44");
	const nobodys = lane("abc123-1204223130-b3f878c9");
	const other = lane("abc123-gate16");
	const record = join(folder(made, "quests"), HYPHA);
	mkdirSync(record);
	writeFileSync(join(record, "README.md"), "# A hypha\n");
	const state = folder(made, "state");
	const aside = join(trees, ".pi-work", ".lanes-ended");
	return {
		trees,
		ended,
		living,
		unknown,
		nobodys,
		other,
		record,
		state,
		aside,
	};
}
type Room = ReturnType<typeof room>;

/** A pass over the room as its records stand, with what it said to sessions. */
function pass(at: Room, over: Partial<LanesPassAsk> = {}) {
	const said: { address: string; text: string }[] = [];
	const journey: string[] = [];
	const node = new Map<string, Standing>([
		[ENDED, "ended"],
		[LIVING, "runs"],
		[UNTOLD, "unknown"],
	]);
	const ask: LanesPassAsk = {
		trees: at.trees,
		listAt: join(at.state, "sweep-lanes.txt"),
		toldAt: join(at.state, "sweep-lanes-told.json"),
		machine: "kestrel",
		sessions: async () =>
			new Map([
				[at.ended, [{ id: ENDED, harness: { hyphae: [] } }]],
				[at.living, [{ id: LIVING, harness: { hyphae: [] } }]],
				[at.unknown, [{ id: UNTOLD, harness: { hyphae: [] } }]],
			]),
		node: async (ids) => new Map([...node].filter(([id]) => ids.includes(id))),
		busy: async () => new Set<string>(),
		standsIn: async () => undefined,
		measured: async () => ({ bytes: 4096, more: false }),
		take: (lane: LaneJudged) =>
			laneGoes({
				exec,
				folder: lane.folder,
				session: lane.sessions[0]?.id ?? "",
				trees: at.trees,
				aside: at.aside,
				made: () => true,
				record: at.record,
				ended: "the machine's sweep found its session ended",
				machine: "kestrel",
				standsIn: async () => undefined,
				held: () => [],
				journal: (_record, line) => {
					journey.push(line);
					return true;
				},
				staysUnsaid: true,
			}),
		say: async (address, text) => {
			said.push({ address, text });
			return undefined;
		},
		standsDown: async () => undefined,
		...over,
	};
	return { ask, said, journey };
}

/** The list a pass wrote, a folder's name against the rest of its line. */
function listed(at: Room): Map<string, string[]> {
	const text = readFileSync(join(at.state, "sweep-lanes.txt"), "utf8");
	return new Map(
		text
			.split("\n")
			.filter((line) => line.startsWith("/"))
			.map((line) => line.split("\t"))
			.map(([path, ...rest]) => [basename(path ?? ""), rest]),
	);
}

describe("the sweep's pass over the session folders under a room's trees", () => {
	it("lists every folder of a session's shape with its sessions, what stands in it and its bytes, and no folder of another shape", async () => {
		const at = room();
		const { ask } = pass(at, { take: async () => ({ kind: "none" }) });

		const passed = await lanesPass(ask);

		const list = listed(at);
		expect([...list.keys()].sort()).toEqual(
			[at.ended, at.living, at.unknown, at.nobodys]
				.map((p) => basename(p))
				.sort(),
		);
		expect(list.get(basename(at.ended))?.slice(0, 4)).toEqual([
			"ended",
			"4096 bytes",
			`sessions: ${ENDED} ended (the node says it ended here)`,
			"stands in it: nobody",
		]);
		expect(list.get(basename(at.living))?.slice(0, 4)).toEqual([
			"lives",
			"4096 bytes",
			`sessions: ${LIVING} lives (the node says it runs)`,
			"stands in it: a living session",
		]);
		expect(list.get(basename(at.unknown))?.[0]).toBe("not known");
		expect(list.get(basename(at.nobodys))?.slice(0, 3)).toEqual([
			"not known",
			"4096 bytes",
			"sessions: none told",
		]);
		expect(passed).toMatchObject({ listed: 4, ended: 1, lives: 1, unknown: 2 });
		expect(lanesLine(passed)).toContain(
			`session folders: 4 listed in ${ask.listAt}: 1 of ended sessions`,
		);
	});

	it("takes an ended session's folder nobody stands in, moved aside whole and captured in its hypha's record first", async () => {
		const at = room();
		const { ask, journey } = pass(at);

		const passed = await lanesPass(ask);

		const capture = join(at.record, "attachments", "lanes", basename(at.ended));
		expect(lies(at.ended)).toBe("gone");
		expect(readFileSync(join(capture, "0001.txt"), "utf8")).toBe(
			`only in ${basename(at.ended)}\n`,
		);
		expect(journey[0]).toContain("moved aside whole to");
		expect(listed(at).get(basename(at.ended))?.at(-1)).toBe(
			`taken: what was only in it is kept at ${capture}`,
		);
		expect(passed).toMatchObject({
			ended: 1,
			taken: 1,
			takenBytes: 4096,
			kept: 0,
		});
	});

	it("names no ended session's folder at a second pass", async () => {
		const at = room();
		const { ask } = pass(at);
		await lanesPass(ask);

		const second = await lanesPass(ask);

		expect(second).toMatchObject({ listed: 3, ended: 0, taken: 0 });
		expect([...listed(at).values()].map((rest) => rest[0])).not.toContain(
			"ended",
		);
	});

	it("leaves a living session's folder and says so to that session by address, once", async () => {
		const at = room();
		const { ask, said } = pass(at);

		const first = await lanesPass(ask);
		const second = await lanesPass(ask);

		expect(lies(at.living)).toBe("there");
		expect(said).toHaveLength(1);
		expect(said[0]?.address).toBe("92A86AED");
		expect(said[0]?.text).toMatch(
			new RegExp(
				`^kestrel: the folder ${at.living} is left where it stands, holding 4096 bytes, since session ${LIVING} began in it and the node says it runs\\.`,
			),
		);
		expect(said[0]?.text).toMatch(/This is said once\.$/);
		expect([first.told, second.told]).toEqual([1, 0]);
	});

	it("tells one living session of a folder several began in: the one it is named for", async () => {
		const at = room();
		const older = "01a24551-0000-7000-8000-000000000001";
		const { ask, said } = pass(at, {
			sessions: async () =>
				new Map([
					[
						at.living,
						[older, LIVING].map((id) => ({ id, harness: { hyphae: [] } })),
					],
				]),
			node: async () =>
				new Map<string, Standing>([
					[older, "parked"],
					[LIVING, "runs"],
				]),
		});

		await lanesPass(ask);
		await lanesPass(ask);

		expect(said.map((one) => one.address)).toEqual(["92A86AED"]);
	});

	it("says it at the next pass to a living session its line didn't reach", async () => {
		const at = room();
		const failing = pass(at, { say: async () => "the node refused the line" });
		await lanesPass(failing.ask);
		const { ask, said } = pass(at);

		const passed = await lanesPass(ask);

		expect(said).toHaveLength(1);
		expect(passed.told).toBe(1);
	});

	it("leaves a folder whose session can't be told, however old it is", async () => {
		const at = room();
		const long = new Date("2020-01-01T00:00:00Z");
		for (const path of [at.unknown, at.nobodys]) utimesSync(path, long, long);
		const { ask, said } = pass(at);

		await lanesPass(ask);

		expect(lies(at.unknown)).toBe("there");
		expect(lies(at.nobodys)).toBe("there");
		expect(said.map((one) => one.address)).toEqual(["92A86AED"]);
	});

	it.each([
		[
			"a process stands in it",
			(at: Room): Partial<LanesPassAsk> => ({
				busy: async () => new Set([at.ended]),
			}),
			"a process, or a session on the mesh",
		],
		[
			"a session's record holds it",
			(): Partial<LanesPassAsk> => ({
				standsIn: async () => "session X is held for its restore",
			}),
			"session X is held for its restore",
		],
		[
			"its processes couldn't be read",
			(): Partial<LanesPassAsk> => ({ busy: async () => undefined }),
			"not read",
		],
	])(
		"leaves an ended session's folder where %s, and lists what stands",
		async (_why, over, stands) => {
			const at = room();
			const { ask } = pass(at, over(at));

			const passed = await lanesPass(ask);

			expect(lies(at.ended)).toBe("there");
			expect(listed(at).get(basename(at.ended))?.[3]).toBe(
				`stands in it: ${stands}`,
			);
			expect(passed).toMatchObject({ ended: 1, stood: 1, taken: 0 });
		},
	);

	it("takes nothing, counts no bytes, and lists every folder as not known, where the node couldn't be asked", async () => {
		const at = room();
		const { ask, said } = pass(at, {
			node: async () => "the node's reader failed (exit 1)",
			measured: async () => {
				throw new Error("no folder is sized where nothing can be taken");
			},
		});

		const passed = await lanesPass(ask);

		expect(lies(at.ended)).toBe("there");
		expect(said).toEqual([]);
		expect(passed).toMatchObject({ listed: 4, ended: 0, unknown: 4 });
		expect(listed(at).get(basename(at.ended))?.[1]).toBe("bytes not counted");
		expect(listed(at).get(basename(at.ended))?.at(-1)).toBe(
			"the node's reader failed (exit 1)",
		);
	});

	it("takes none while it stands down, and says why in its line", async () => {
		const at = room();
		const { ask } = pass(at, {
			standsDown: async () => "the person is on a call",
		});

		const passed = await lanesPass(ask);

		expect(lies(at.ended)).toBe("there");
		expect(lanesLine(passed)).toContain(
			"took no more: the person is on a call",
		);
	});

	it("says in its list why an ended session's folder stays where its capture can't be kept", async () => {
		const at = room();
		const { ask } = pass(at, {
			take: async () => ({
				kind: "stays",
				why: "its capture couldn't be kept",
				said: false,
			}),
		});

		const passed = await lanesPass(ask);

		expect(listed(at).get(basename(at.ended))?.at(-1)).toBe(
			"kept: its capture couldn't be kept",
		);
		expect(passed).toMatchObject({ taken: 0, kept: 1 });
		expect(lanesLine(passed)).toContain(
			"1 kept by their take, holding 4096 bytes, the first since its capture couldn't be kept",
		);
	});

	it("says the bytes of the folders a take left as over what was counted, where one wasn't counted whole", async () => {
		const at = room();
		const { ask } = pass(at, {
			measured: async () => ({ bytes: 4096, more: true }),
			take: async () => ({ kind: "stays", why: "it is too much", said: false }),
		});

		expect(lanesLine(await lanesPass(ask))).toContain(
			"1 kept by their take, holding over 4096 bytes, the first since it is too much",
		);
	});

	it("goes on past a folder its take left to the next, which the most a pass takes doesn't count", async () => {
		const at = room();
		const both = pass(at);
		const { ask } = pass(at, {
			most: 1,
			sessions: async () =>
				new Map([
					[at.nobodys, [{ id: UNTOLD, harness: { hyphae: [] } }]],
					[at.ended, [{ id: ENDED, harness: { hyphae: [] } }]],
				]),
			node: async (ids) => new Map(ids.map((id) => [id, "ended"])),
			take: async (lane) =>
				lane.folder === at.nobodys
					? { kind: "stays", why: "it is too much", said: false }
					: both.ask.take(lane),
		});

		const passed = await lanesPass(ask);

		expect(passed).toMatchObject({ ended: 2, taken: 1, kept: 1 });
		expect(lies(at.ended)).toBe("gone");
		expect(lanesLine(passed)).not.toContain("took no more");
	});

	it("takes no more than the most a pass takes, and says a pass after it goes on", async () => {
		const at = room();
		const { ask } = pass(at, {
			most: 1,
			sessions: async () =>
				new Map([
					[at.nobodys, [{ id: UNTOLD, harness: { hyphae: [] } }]],
					[at.ended, [{ id: ENDED, harness: { hyphae: [] } }]],
				]),
			node: async (ids) => new Map(ids.map((id) => [id, "ended"])),
		});

		const passed = await lanesPass(ask);

		expect(passed).toMatchObject({ ended: 2, taken: 1, kept: 0 });
		expect(lies(at.ended)).toBe("there");
		expect(lanesLine(passed)).toContain(
			"took no more: a pass takes 1 at most, and a pass after this one goes on",
		);
	});

	it("lists every folder as not known, saying why in its line, where the node's answer leaves out a session", async () => {
		const at = room();
		const { ask } = pass(at, {
			node: async () => new Map<string, Standing>([[ENDED, "ended"]]),
		});

		const passed = await lanesPass(ask);

		expect(lies(at.ended)).toBe("there");
		expect(passed).toMatchObject({ ended: 0, unknown: 4 });
		expect(lanesLine(passed)).toMatch(
			/4 not known, every one since the node's answer says nothing of session 01a2\S+, which it was asked of$/,
		);
	});

	it("goes on keeping who was told of a folder through a pass that couldn't read whether its session lives", async () => {
		const at = room();
		const { ask, said } = pass(at);
		await lanesPass(ask);

		await lanesPass({ ...ask, node: async () => "the node's reader failed" });
		const third = await lanesPass(ask);

		expect(said).toHaveLength(1);
		expect(third.told).toBe(0);
	});

	it("takes nothing where its list can't be written, and says so", async () => {
		const at = room();
		mkdirSync(join(at.state, "sweep-lanes.txt"));
		const { ask } = pass(at);

		const passed = await lanesPass(ask);

		expect(lies(at.ended)).toBe("there");
		expect(passed.taken).toBe(0);
		expect(lanesLine(passed)).toMatch(
			/took no more: its list couldn't be written to \S+sweep-lanes\.txt \(/,
		);
		expect(
			lanesLine(passed).match(/its list couldn't be written/g),
		).toHaveLength(1);
	});

	it("says its list couldn't be written though no folder was there to take", async () => {
		const at = room();
		mkdirSync(join(at.state, "sweep-lanes.txt"));
		const { ask } = pass(at, { busy: async () => new Set([at.ended]) });

		const passed = await lanesPass(ask);

		expect(lanesLine(passed)).toContain(
			" not known; its list couldn't be written to ",
		);
		expect(lanesLine(passed)).not.toContain("took no more");
	});

	it("starts no take once it has run past the minutes it takes in", async () => {
		const at = room();
		let clock = 0;
		const { ask } = pass(at, {
			withinMs: 60_000,
			now: () => {
				clock += 61_000;
				return clock;
			},
		});

		const passed = await lanesPass(ask);

		expect(lies(at.ended)).toBe("there");
		expect(lanesLine(passed)).toContain(
			"took no more: this pass ran past the minutes it takes in",
		);
	});

	it("reads a look at who stands in a folder that failed as somebody, not nobody", async () => {
		const at = room();
		const { ask } = pass(at, {
			standsIn: async () => {
				throw new Error("the records wouldn't open");
			},
		});

		const passed = await lanesPass(ask);

		expect(lies(at.ended)).toBe("there");
		expect(passed).toMatchObject({ ended: 1, taken: 0, stood: 1 });
		expect(listed(at).get(basename(at.ended))).toContain(
			"stands in it: not read",
		);
	});
});

describe("an ended session's folder that holds more than a capture keeps, at the sweep's pass", () => {
	const MOVED = Date.parse("2026-12-18T12:00:00Z");

	/**
	 * A pass at `now` whose capture keeps no file, so the ended folder
	 * is one it refuses, with a place for such; `work` is what keeping
	 * the git work of a folder set aside answers, none to keep unless said.
	 */
	function passOver(
		at: Room,
		now: number,
		over: Partial<LanesPassAsk> = {},
		work: AsideWork | string = { files: 1, bytes: 4096, repositories: 0 },
	) {
		const place = join(at.trees, ".pi-work", ".lanes-aside");
		const journey: string[] = [];
		const journal = (_record: string, line: string) => {
			journey.push(line);
			return true;
		};
		const asked: string[] = [];
		const keeping: AsideKeeping = {
			place,
			work: async (folder) => {
				asked.push(folder);
				return work;
			},
			journal,
			now: () => now,
		};
		const { ask } = pass(at, {
			now: () => now,
			take: (lane) =>
				laneGoes({
					exec,
					folder: lane.folder,
					session: lane.sessions[0]?.id ?? "",
					trees: at.trees,
					aside: at.aside,
					made: () => true,
					record: at.record,
					ended: "the machine's sweep found its session ended",
					machine: "kestrel",
					standsIn: async () => undefined,
					held: () => [],
					journal,
					staysUnsaid: true,
					now: () => new Date(now),
					bounds: { files: 0 },
					overAside: {
						place,
						goes: "once seven quiet days have passed",
						back: (name) => `A living session asks for ${name}.`,
						...(lane.bytes === undefined ? {} : { bytes: lane.bytes }),
					},
				}),
			asides: {
				place,
				keeps: (row) => asideKept(keeping, row),
				goes: (row) =>
					asideGoes(
						{
							...keeping,
							standsIn: async () => undefined,
							remove: (from, name) => removeAll([join(from, name)]),
						},
						row,
					),
			},
			...over,
		});
		const set = join(place, basename(at.ended));
		return { ask, place, set, journey, asked };
	}

	/** A pass a day over the room for `days` days after `from`, each finding nothing standing in what is set aside. */
	async function passedDaily(
		at: ReturnType<typeof room>,
		from: number,
		days: number,
	) {
		for (let day = 1; day <= days; day += 1) {
			await lanesPass(passOver(at, from + (day * QUIET_FOR_MS) / 7).ask);
		}
	}

	it("is set aside whole with its note, and listed so, in place of staying at every pass", async () => {
		const at = room();
		const { ask, place, set } = passOver(at, MOVED);

		const passed = await lanesPass(ask);

		const note = noteAt(place, basename(at.ended));
		expect(lies(at.ended)).toBe("gone");
		expect(readFileSync(join(set, "notes.md"), "utf8")).toBe(
			`only in ${basename(at.ended)}\n`,
		);
		expect(noteRead(note)).toMatchObject({ stood: at.ended, session: ENDED });
		expect(listed(at).get(basename(at.ended))?.at(-1)).toMatch(
			new RegExp(
				`^set aside whole at ${set}, its note at ${note}: more than 0 files lie in it`,
			),
		);
		expect(passed).toMatchObject({
			ended: 1,
			taken: 0,
			asided: 1,
			asidedBytes: 4096,
			kept: 0,
			asideStood: 0,
		});
		expect(lanesLine(passed)).toContain(
			"1 set aside whole with a note, holding 4096 bytes; 0 kept by their take;",
		);
	});

	it("is listed among the folders set aside at the passes after, and stays until seven days have passed", async () => {
		const at = room();
		await lanesPass(passOver(at, MOVED).ask);
		await passedDaily(at, MOVED, 6);
		const { ask, set } = passOver(at, MOVED + QUIET_FOR_MS - 1);

		const passed = await lanesPass(ask);

		expect(lies(set)).toBe("there");
		expect(passed).toMatchObject({ ended: 0, asideStood: 1, asideGone: 0 });
		const text = readFileSync(ask.listAt, "utf8");
		expect(text).toContain(
			[
				set,
				"set aside",
				"4096 bytes",
				`whose: session ${ENDED}'s, stood at ${at.ended}, moved 2026-12-18T12:00:00.000Z since more than 0 files lie in it`,
			].join("\t"),
		);
		expect(text).toContain("quiet 6 of the 7 days it goes after");
	});

	it("goes whole once seven quiet days have passed, said in its hypha's Journey and counted with its bytes", async () => {
		const at = room();
		await lanesPass(passOver(at, MOVED).ask);
		await passedDaily(at, MOVED, 6);
		const { ask, place, set, journey } = passOver(at, MOVED + QUIET_FOR_MS);

		const passed = await lanesPass(ask);

		expect(lies(set)).toBe("gone");
		expect(lies(noteAt(place, basename(at.ended)))).toBe("gone");
		expect(journey.at(-1)).toContain("is taken whole now");
		expect(passed).toMatchObject({
			asideStood: 1,
			asideGone: 1,
			asideGoneBytes: 4096,
		});
		expect(lanesLine(passed)).toContain(
			"1 set aside before this pass (0 with git work kept whole now, in 0 bytes; 0 whose git work couldn't be kept; 1 gone now after their quiet days, holding 4096 bytes)",
		);
		expect(readFileSync(ask.listAt, "utf8")).toContain("\tgone: quiet 7 of");
	});

	it("has its git work kept whole at the first pass that finds it with none kept, said in its note, the list and the pass's line, and at no pass after until it goes", async () => {
		const at = room();
		await lanesPass(passOver(at, MOVED).ask);
		const keep = {
			at: join(at.trees, ".pi-work", ".lanes-kept", "a-keep"),
			held: 1,
			bytes: 512,
			noneBefore: "2027-01-17T13:00:00.000Z",
		};
		const work = { files: 1, bytes: 4096, repositories: 2, keep };
		const first = passOver(at, MOVED + 3_600_000, {}, work);
		const next = passOver(at, MOVED + 7_200_000, {}, work);

		const passed = await lanesPass(first.ask);
		const said = readFileSync(first.ask.listAt, "utf8");
		const after = await lanesPass(next.ask);

		expect(passed).toMatchObject({
			asideStood: 1,
			asideKept: 1,
			asideKeptBytes: 512,
			asideUnkept: 0,
			asideGone: 0,
		});
		expect(noteRead(noteAt(first.place, basename(at.ended)))?.kept).toEqual({
			on: "2026-12-18T13:00:00.000Z",
			repositories: 2,
			...keep,
		});
		expect(first.journey.at(-1)).toContain(`is kept whole at ${keep.at}`);
		expect(said).toContain(
			`\tthe work 1 of its 2 repositories held that no remote has is kept at ${keep.at}, 512 bytes\tits git work is kept whole at ${keep.at}, 512 bytes\n`,
		);
		expect(lanesLine(passed)).toContain(
			"1 set aside before this pass (1 with git work kept whole now, in 512 bytes; 0 whose git work couldn't be kept; 0 gone now",
		);
		expect([first.asked, next.asked]).toEqual([[first.set], []]);
		expect(after).toMatchObject({ asideKept: 0, asideUnkept: 0 });
	});

	it("stays aside, said with why and its bytes at each pass, where its git work can't be kept, its quiet days passed or not", async () => {
		const at = room();
		await lanesPass(passOver(at, MOVED).ask);
		const why = "the repository at clone couldn't be asked for a stash";
		for (let day = 1; day < 7; day += 1) {
			await lanesPass(
				passOver(at, MOVED + (day * QUIET_FOR_MS) / 7, {}, why).ask,
			);
		}
		const { ask, set } = passOver(at, MOVED + QUIET_FOR_MS, {}, why);

		const passed = await lanesPass(ask);

		expect(lies(set)).toBe("there");
		expect(passed).toMatchObject({
			asideUnkept: 1,
			asideKept: 0,
			asideGone: 0,
		});
		expect(readFileSync(ask.listAt, "utf8")).toContain(
			`\tquiet 7 of the 7 days it goes after, since 2026-12-18T12:00:00.000Z\tits git work is not kept yet\tkept aside: its git work isn't kept: ${why}; it holds 4096 bytes\n`,
		);
		expect(lanesLine(passed)).toContain(
			"0 with git work kept whole now, in 0 bytes; 1 whose git work couldn't be kept; 0 gone now",
		);
	});

	it("stays, however old its note, at the first pass after its machine stood stopped: only days a pass counted make it due", async () => {
		const at = room();
		await lanesPass(passOver(at, MOVED).ask);
		const { ask, set } = passOver(at, MOVED + 2 * QUIET_FOR_MS);

		const passed = await lanesPass(ask);

		expect(lies(set)).toBe("there");
		expect(passed).toMatchObject({ asideStood: 1, asideGone: 0 });
		expect(readFileSync(ask.listAt, "utf8")).toContain(
			"quiet 1 of the 7 days it goes after",
		);
	});

	it("stays, its quiet days begun again, where a process stands in it as they pass", async () => {
		const at = room();
		await lanesPass(passOver(at, MOVED).ask);
		const due = MOVED + QUIET_FOR_MS;
		const stood = passOver(at, due);

		await lanesPass({ ...stood.ask, busy: async () => new Set([stood.set]) });
		await passedDaily(at, due, 6);
		const before = await lanesPass(passOver(at, due + QUIET_FOR_MS - 1).ask);
		const after = await lanesPass(passOver(at, due + QUIET_FOR_MS).ask);

		expect([before.asideGone, after.asideGone]).toEqual([0, 1]);
		expect(lies(stood.set)).toBe("gone");
	});

	it("clears a note and a removal's mark whose folder went whole as a pass was cut short", async () => {
		const at = room();
		await lanesPass(passOver(at, MOVED).ask);
		const { ask, place, set } = passOver(at, MOVED + 1);
		removeAll([set]);
		writeFileSync(`${set}${GOES_MARK}`, "going\n");

		await lanesPass(ask);

		expect(readdirSync(place).filter((name) => name.startsWith("abc"))).toEqual(
			[],
		);
	});

	it("stays where the pass couldn't read which processes stand where", async () => {
		const at = room();
		await lanesPass(passOver(at, MOVED).ask);
		const { ask, set } = passOver(at, MOVED + QUIET_FOR_MS, {
			busy: async () => undefined,
		});

		const passed = await lanesPass(ask);

		expect(lies(set)).toBe("there");
		expect(passed.asideGone).toBe(0);
	});

	it("neither sets one aside nor takes one set aside while it stands down", async () => {
		const at = room();
		const down = { standsDown: async () => "the person is on a call" };

		const first = await lanesPass(passOver(at, MOVED, down).ask);
		await lanesPass(passOver(at, MOVED).ask);
		const later = passOver(at, MOVED + QUIET_FOR_MS, down);
		const second = await lanesPass(later.ask);

		expect(first).toMatchObject({ asided: 0, ended: 1 });
		expect(second).toMatchObject({ asideStood: 1, asideGone: 0 });
		expect(later.asked).toEqual([]);
		expect(lies(later.set)).toBe("there");
	});

	it("leaves a folder in that place that no note names, however old, and lists it so", async () => {
		const at = room();
		const { ask, place } = passOver(at, MOVED + 400 * QUIET_FOR_MS, {
			take: async () => ({ kind: "none" }),
		});
		const unnoted = join(place, "abc123-1207060905-9d93446a");
		mkdirSync(unnoted, { recursive: true });
		const long = new Date("2020-01-01T00:00:00Z");
		utimesSync(unnoted, long, long);

		const passed = await lanesPass(ask);

		expect(lies(unnoted)).toBe("there");
		expect(passed).toMatchObject({ asideStood: 1, asideGone: 0 });
		expect(readFileSync(ask.listAt, "utf8")).toContain(
			"so it never goes by its days",
		);
	});
});

describe("what a pass cut short left where folders are moved aside", () => {
	it("finishes the removal of a folder marked as going", () => {
		const at = room();
		const name = basename(at.ended);
		mkdirSync(join(at.aside, name), { recursive: true });
		writeFileSync(join(at.aside, name, "left.md"), "half removed\n");
		writeFileSync(join(at.aside, `${name}${GOES_MARK}`), "captured\n");

		const lines = asideSettled(at.aside, at.trees);

		expect(readdirSync(at.aside)).toEqual([]);
		expect(lines).toEqual([
			`session folders: finished the removal of ${join(at.aside, name)}, which a pass before this one captured and was cut short in`,
		]);
	});

	it("puts back whole a folder moved aside that no line said goes", () => {
		const at = room();
		const name = "abc123-1207060905-9d93446a";
		mkdirSync(join(at.aside, name), { recursive: true });
		writeFileSync(join(at.aside, name, "notes.md"), "not captured\n");

		const lines = asideSettled(at.aside, at.trees);

		expect(readFileSync(join(at.trees, name, "notes.md"), "utf8")).toBe(
			"not captured\n",
		);
		expect(readdirSync(at.aside)).not.toContain(name);
		expect(lines[0]).toContain(`put ${join(at.trees, name)} back`);
	});

	it("says nothing where nothing was ever moved aside", () => {
		const at = room();

		expect(asideSettled(at.aside, at.trees)).toEqual([]);
	});
});
