/**
 * The sweep's pass over the folders a start made sessions under a
 * room's trees: every one listed with its sessions, what stands in it
 * and its bytes; an ended session's taken after its capture, moved
 * aside whole first; a living session's left and said to it once; one
 * whose session can't be told left as not known; none by age. And
 * what a pass cut short left where folders are moved aside. The
 * folders set aside whole are in `lanes-pass-aside.test.ts`.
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
import { GOES_MARK } from "../../../../lib/internal/room/lane-aside.ts";
import {
	asideSettled,
	type LanesPassAsk,
	lanesLine,
	lanesPass,
} from "../../../../lib/internal/room/lanes-pass.ts";
import { lies, removeAll } from "../carry/support/machines.ts";
import {
	ENDED,
	LIVING,
	listed,
	pass,
	type Room,
	roomIn,
	UNTOLD,
} from "./support/pass.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A room of this file's own, removed after its test. */
const room = () => roomIn(made);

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
			" kept where they stand); its list couldn't be written to ",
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
