/**
 * A folder no record speaks for, at the sweep's pass: said first, in
 * a line of its own, by the pass that finds nothing written in it
 * for seven days, nothing standing in it and the node answering; set
 * aside whole with its note by a pass on a later day, where every
 * pass between found it so; said anew after any pass that didn't;
 * and kept where it stands by every reading that fails, by a session
 * any record or the node speaks for, and by a pass that stands down.
 */

import {
	mkdirSync,
	readdirSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { basename, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Standing } from "../../../../lib/core/work/node-stands.ts";
import { noteAt, noteRead } from "../../../../lib/internal/room/lane-aside.ts";
import { knownRead } from "../../../../lib/internal/room/lane-unrecorded.ts";
import {
	type LanesPassAsk,
	lanesLine,
	lanesPass,
	type SessionNamed,
} from "../../../../lib/internal/room/lanes-pass.ts";
import { wouldLines } from "../../../../lib/internal/room/lanes-pass-unrecorded.ts";
import { lies, removeAll } from "../carry/support/machines.ts";
import {
	came,
	LIVING,
	listed,
	pass,
	passOver,
	type Room,
	roomIn,
	UNTOLD,
	type unrecording,
} from "./support/pass.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A room of this file's own, removed after its test. */
const room = () => roomIn(made);

const NOW = Date.parse("2026-12-18T12:00:00Z");
const QUARTER_HOUR = 15 * 60 * 1000;
const DAY = 24 * 60 * 60 * 1000;

/** What the first pass to find a folder due says of why it isn't set aside now. */
const FIRST =
	"this pass is the first to find it so and only says it, and a pass on a later day (UTC) sets it aside where every pass until then still reads it so";

/** A pass over the room, and the one a day after it. */
async function twice(
	at: Room,
	over: Parameters<typeof unrecording>[2] = {},
	ask: Partial<LanesPassAsk> = {},
) {
	const first = await lanesPass(passOver(at, NOW, over, ask).ask);
	const second = await lanesPass(passOver(at, NOW + DAY, over, ask).ask);
	return { first, second };
}

describe("a folder no record speaks for, at the sweep's pass", () => {
	it("is only said, by the first pass that finds it so, with its path, its bytes and why, and nothing is moved", async () => {
		const at = room();
		const { ask, journey } = passOver(at, NOW);

		const passed = await lanesPass(ask);

		expect(lies(at.nobodys)).toBe("there");
		expect(lies(at.unknown)).toBe("there");
		expect(journey).toEqual([]);
		expect(passed).toMatchObject({
			unknown: 2,
			unrecorded: 2,
			unrecordedAsided: 0,
			unrecordedKept: 0,
		});
		expect(wouldLines(passed)).toEqual([
			`session folders: would set aside ${at.nobodys}, holding 4096 bytes: no record on this machine speaks for it (no record on this machine names a session that began in it), nothing was written in it since 2026-12-10T12:00:00.000Z, over 7 days, and nothing stands in it; ${FIRST}`,
			`session folders: would set aside ${at.unknown}, holding 4096 bytes: no record on this machine speaks for it (whether session ${UNTOLD} ended can't be told: the node says nothing of it, and no hypha's record here names it), nothing was written in it since 2026-12-10T12:00:00.000Z, over 7 days, and nothing stands in it; ${FIRST}`,
		]);
		expect(came(at, at.nobodys)).toMatch(/^would be set aside: no record /);
		expect(lanesLine(passed)).toContain(
			"2 not known (2 that no record speaks for: 0 set aside whole with a note now, holding 0 bytes; 2 that would be set aside, each said in a line of its own; 0 kept where they stand)",
		);
	});

	it("is said again, and not set aside, by a pass on the day it was first said", async () => {
		const at = room();
		await lanesPass(passOver(at, NOW).ask);

		const passed = await lanesPass(passOver(at, NOW + QUARTER_HOUR).ask);

		expect(lies(at.nobodys)).toBe("there");
		expect(passed).toMatchObject({ unrecordedAsided: 0, unrecordedKept: 0 });
		expect(passed.would.map((one) => one.notNow)).toEqual([
			"a pass first said so on 2026-12-18T12:00:00.000Z, and a folder is set aside on a later day (UTC) than the one it was first said on",
			"a pass first said so on 2026-12-18T12:00:00.000Z, and a folder is set aside on a later day (UTC) than the one it was first said on",
		]);
	});

	it("is set aside by the first pass of the day after it was said, however few hours lie between", async () => {
		const at = room();
		const lateSaid = Date.parse("2026-12-18T23:50:00Z");
		await lanesPass(passOver(at, lateSaid).ask);

		const passed = await lanesPass(passOver(at, lateSaid + QUARTER_HOUR).ask);

		expect(passed).toMatchObject({ unrecordedAsided: 2 });
		expect(lies(at.nobodys)).toBe("gone");
	});

	it("is set aside whole with its note by a pass on a day after the one that said so, and listed from then on among the folders set aside", async () => {
		const at = room();
		await lanesPass(passOver(at, NOW).ask);
		const { ask, journey, unrecorded } = passOver(at, NOW + DAY);
		const asides = {
			place: unrecorded.place,
			goes: async () => ({ went: false, came: "kept aside: not asked here" }),
		};

		const passed = await lanesPass({ ...ask, asides });

		const set = join(unrecorded.place, basename(at.nobodys));
		expect(lies(at.nobodys)).toBe("gone");
		expect(readFileSync(join(set, "notes.md"), "utf8")).toBe(
			`only in ${basename(at.nobodys)}\n`,
		);
		expect(noteRead(noteAt(unrecorded.place, basename(at.nobodys)))).toEqual({
			stood: at.nobodys,
			machine: "kestrel",
			session: "",
			whose: "no record on this machine names a session that began in it",
			record: at.record,
			why: expect.stringContaining("nothing was written in it since"),
			movedAt: "2026-12-19T12:00:00.000Z",
			quietSince: "2026-12-19T12:00:00.000Z",
			bytes: 4096,
			back: `A living session asks for ${basename(at.nobodys)}.`,
			unrecorded: true,
		});
		expect(
			noteRead(noteAt(unrecorded.place, basename(at.unknown))),
		).toMatchObject({ session: UNTOLD, unrecorded: true });
		expect(journey).toHaveLength(2);
		expect(journey[0]).toContain(
			`The folder ${at.nobodys} on kestrel is moved aside whole to ${set}`,
		);
		expect(journey[0]).toContain("It goes whole once seven quiet days");
		expect(came(at, at.nobodys)).toMatch(
			new RegExp(`^set aside whole at ${set}, its note at \\S+: no record `),
		);
		expect(passed).toMatchObject({
			unrecorded: 2,
			unrecordedAsided: 2,
			unrecordedAsidedBytes: 8192,
			would: [],
		});
		const after = await lanesPass({
			...passOver(at, NOW + DAY + QUARTER_HOUR).ask,
			asides,
		});
		expect(after).toMatchObject({ unknown: 0, unrecorded: 0, asideStood: 2 });
		expect(readFileSync(ask.listAt, "utf8")).toContain(
			`${set}\tset aside\t4096 bytes\twhose: no session's that a record names, stood at ${at.nobodys}`,
		);
	});

	it("is set aside where this machine keeps no record of a hypha to say so in, said in the list alone", async () => {
		const at = room();

		const { second } = await twice(at, { record: () => undefined });

		expect(second).toMatchObject({ unrecordedAsided: 2 });
		expect(lies(at.nobodys)).toBe("gone");
		expect(came(at, at.nobodys)).toMatch(
			/; no hypha's Journey on this machine says so$/,
		);
	});

	it.each([
		["the node says runs", { node: "runs" }],
		["the node says is parked", { node: "parked" }],
		["the node says was carried to another machine", { node: "carried" }],
		["whose own record here was never closed", { record: "open" }],
		["whose own record here says it is parked", { record: "parked" }],
		["a hypha that is not sealed names", { hypha: false }],
	] as const)(
		"is never the folder of a session %s, however long unwritten",
		async (_, of: {
			node?: Standing;
			record?: "open" | "parked";
			hypha?: boolean;
		}) => {
			const at = room();
			const named: SessionNamed = {
				id: UNTOLD,
				harness: {
					hyphae:
						of.hypha === undefined
							? []
							: [{ id: "QEST-20261205-ABC123", sealed: of.hypha }],
					...(of.record === undefined ? {} : { record: of.record }),
				},
			};
			const ask: Partial<LanesPassAsk> = {
				sessions: async () => new Map([[at.unknown, [named]]]),
				node: async () => new Map([[UNTOLD, of.node ?? "unknown"]]),
			};

			const { first, second } = await twice(at, {}, ask);

			expect(lies(at.unknown)).toBe("there");
			expect(first.would.map((one) => one.folder)).not.toContain(at.unknown);
			expect(second.would.map((one) => one.folder)).not.toContain(at.unknown);
			expect(came(at, at.unknown)).not.toMatch(/set aside/);
		},
	);

	it("is never a living session's folder though another session of it is one no record speaks for", async () => {
		const at = room();
		const ask: Partial<LanesPassAsk> = {
			sessions: async () =>
				new Map([
					[
						at.unknown,
						[
							{ id: UNTOLD, harness: { hyphae: [] } },
							{ id: LIVING, harness: { hyphae: [] } },
						],
					],
				]),
		};

		const { first, second } = await twice(at, {}, ask);

		expect(lies(at.unknown)).toBe("there");
		expect(listed(at).get(basename(at.unknown))?.[0]).toBe("lives");
		expect(first.would.map((one) => one.folder)).not.toContain(at.unknown);
		expect(second.unrecordedAsided).toBe(3);
	});

	it("is kept where something was written in it inside seven days", async () => {
		const at = room();
		const sixDays = 6 * 24 * 60 * 60 * 1000;
		const over = {
			newest: async () => ({ at: NOW - sixDays, whole: false }),
		};

		const { first, second } = await twice(at, over);

		expect(lies(at.nobodys)).toBe("there");
		expect(first).toMatchObject({ would: [], unrecordedKept: 2 });
		expect(second).toMatchObject({ would: [], unrecordedAsided: 0 });
		expect(came(at, at.nobodys)).toBe(
			"kept: something was written in it on 2026-12-12T12:00:00.000Z, as a pass before this one read, and it is set aside only once nothing was written in it for over 7 days",
		);
		expect(lanesLine(second)).toContain(
			"2 kept where they stand, the first since something was written in it on",
		);
	});

	it("is not walked again, once a pass found a write inside the seven days, until they have passed", async () => {
		const at = room();
		const day = 24 * 60 * 60 * 1000;
		const written = NOW - 6 * day;
		const over = { newest: async () => ({ at: written, whole: false }) };
		await lanesPass(passOver(at, NOW, over).ask);
		const soon = passOver(at, written + 7 * day);
		const later = passOver(at, written + 7 * day + 1);

		await lanesPass(soon.ask);
		const passed = await lanesPass(later.ask);

		expect(soon.walked).toEqual([]);
		expect(later.walked).toEqual([at.nobodys, at.unknown]);
		expect(passed.would).toHaveLength(2);
	});

	it("is kept on a pass whose node didn't say how its sessions stand", async () => {
		const at = room();
		const ask: Partial<LanesPassAsk> = {
			node: async () => "no node's socket stands on this machine",
		};

		const { first, second } = await twice(at, {}, ask);

		expect(lies(at.nobodys)).toBe("there");
		expect(lies(at.unknown)).toBe("there");
		expect(first).toMatchObject({ unrecorded: 0, would: [] });
		expect(second).toMatchObject({ unrecorded: 0, unrecordedAsided: 0 });
	});

	it("is kept on a pass that names no session to ask the node of and whose node doesn't answer", async () => {
		const at = room();
		const ask: Partial<LanesPassAsk> = { sessions: async () => new Map() };
		const over = {
			nodeAnswers: async () => "no node's socket stands on this machine",
		};
		const asked: (readonly string[])[] = [];
		const node: LanesPassAsk["node"] = async (ids) => {
			asked.push(ids);
			return new Map();
		};

		const { first, second } = await twice(at, over, { ...ask, node });

		expect(asked).toEqual([]);
		expect(lies(at.nobodys)).toBe("there");
		expect(first).toMatchObject({ unrecorded: 4, would: [] });
		expect(second).toMatchObject({ unrecordedAsided: 0, unrecordedKept: 4 });
		expect(came(at, at.nobodys)).toBe(
			"kept: the node wasn't read this pass (no node's socket stands on this machine)",
		);
	});

	it("is said anew, and not set aside, by the pass after one whose node didn't answer", async () => {
		const at = room();
		const sessions: LanesPassAsk["sessions"] = async () => new Map();
		await lanesPass(passOver(at, NOW, {}, { sessions }).ask);
		const silent = { nodeAnswers: async () => "the node didn't answer" };
		await lanesPass(passOver(at, NOW + DAY, silent, { sessions }).ask);

		const passed = await lanesPass(
			passOver(at, NOW + DAY + QUARTER_HOUR, {}, { sessions }).ask,
		);

		expect(lies(at.nobodys)).toBe("there");
		expect(passed).toMatchObject({ unrecordedAsided: 0 });
		expect(passed.would.map((one) => one.notNow)).toEqual([
			FIRST,
			FIRST,
			FIRST,
			FIRST,
		]);
	});

	it.each([
		[
			// The write keeps it unread for seven days, so the pass after is past them.
			"read something written in it",
			{ newest: async () => ({ at: NOW + DAY - 1000, whole: false }) },
			{},
			NOW + 9 * DAY,
		],
		[
			"found something standing in it",
			{ standsIn: async () => "a mount" },
			{},
			NOW + DAY + QUARTER_HOUR,
		],
		[
			"couldn't read the records whole",
			{},
			{ sessions: async () => "a session's record couldn't be read" },
			NOW + DAY + QUARTER_HOUR,
		],
	] as const)(
		"is said anew, and not set aside, by the pass after one that %s",
		async (_, over, ask, next) => {
			const at = room();
			await lanesPass(passOver(at, NOW).ask);
			await lanesPass(passOver(at, NOW + DAY, over, ask).ask);

			const passed = await lanesPass(passOver(at, next).ask);

			expect(lies(at.nobodys)).toBe("there");
			expect(passed).toMatchObject({ unrecordedAsided: 0 });
			expect(passed.would.map((one) => one.notNow)).toEqual([FIRST, FIRST]);
		},
	);

	const UNREAD: readonly (readonly [
		string,
		Parameters<typeof unrecording>[2],
		Partial<LanesPassAsk>,
		string,
	])[] = [
		[
			"its newest write wasn't read",
			{ newest: async () => ({ unread: "its newest write couldn't be read" }) },
			{},
			"kept: its newest write couldn't be read",
		],
		[
			"the walk for its newest write threw",
			{
				newest: async () => {
					throw new Error("EACCES: a folder in it");
				},
			},
			{},
			"kept: its newest write couldn't be read (EACCES: a folder in it)",
		],
		[
			"who stands in it wasn't read",
			{},
			{ busy: async () => undefined },
			"kept: who stands in it wasn't read",
		],
		[
			"the reading of who stands in it threw",
			{},
			{
				busy: async () => {
					throw new Error("EMFILE");
				},
			},
			"kept: who stands in it wasn't read",
		],
		[
			"the machine couldn't say, read strictly, who stands in it",
			{
				standsIn: async () => {
					throw new Error("a roster wouldn't read");
				},
			},
			{},
			"kept: this machine couldn't say who stands in it (a roster wouldn't read)",
		],
		[
			"the records of who holds which tree weren't read",
			{
				held: () => {
					throw new Error("the tree records couldn't be read");
				},
			},
			{},
			"kept: who holds a tree in it wasn't read (the tree records couldn't be read)",
		],
		[
			"the node wasn't read of the sessions that may be its own",
			{
				nodeSpeaks: async () => {
					throw new Error("the node didn't say which sessions it knows");
				},
			},
			{},
			"kept: the node wasn't read of the sessions that may be its own (the node didn't say which sessions it knows)",
		],
		[
			"whether a record speaks for a session under it wasn't read",
			{
				spokenUnder: () => {
					throw new Error("this pass read no session's record whole");
				},
			},
			{},
			"kept: whether a record speaks for a session that began under it wasn't read (this pass read no session's record whole)",
		],
	];

	it.each(UNREAD)("is kept where %s", async (_, over, ask, says) => {
		const at = room();

		const { first, second } = await twice(at, over, ask);

		expect(lies(at.nobodys)).toBe("there");
		expect(lies(at.unknown)).toBe("there");
		expect(first.would).toEqual([]);
		expect(second).toMatchObject({ would: [], unrecordedAsided: 0 });
		expect(came(at, at.nobodys)).toBe(says);
	});

	it("is kept while a process, or a session on the mesh, stands in it or holds a file of it open", async () => {
		const at = room();
		const ask: Partial<LanesPassAsk> = {
			busy: async () => new Set([at.nobodys]),
		};

		await twice(at, {}, ask);

		expect(lies(at.nobodys)).toBe("there");
		expect(lies(at.unknown)).toBe("gone");
		expect(came(at, at.nobodys)).toBe(
			"kept: a process, or a session on the mesh, stands in it",
		);
	});

	it("is kept where the machine's records, read strictly, say something stands in it", async () => {
		const at = room();
		const over = {
			standsIn: async (folder: string) =>
				folder === at.nobodys
					? "a session's record names a folder in it"
					: undefined,
		};

		await twice(at, over);

		expect(lies(at.nobodys)).toBe("there");
		expect(lies(at.unknown)).toBe("gone");
		expect(came(at, at.nobodys)).toBe(
			"kept: a session's record names a folder in it",
		);
	});

	it("is kept while the work tool's record names a session holding a tree in it", async () => {
		const at = room();
		const tree = join(at.nobodys, "work", "trees", "one");
		const over = { held: async () => [{ path: tree, sessions: [LIVING] }] };

		await twice(at, over);

		expect(lies(at.nobodys)).toBe("there");
		expect(lies(at.unknown)).toBe("gone");
		expect(came(at, at.nobodys)).toContain(
			`kept: the work tool's record says session ${LIVING} holds the tree at ${tree}, which lies in it`,
		);
	});

	it("is kept while a record speaks for a session that began in a folder under it", async () => {
		const at = room();
		const speaks = `session ${LIVING}, which began in ${at.nobodys}/src under it, has a record here that was never closed`;
		const over = {
			spokenUnder: (folder: string) =>
				folder === at.nobodys ? speaks : undefined,
		};

		await twice(at, over);

		expect(lies(at.nobodys)).toBe("there");
		expect(lies(at.unknown)).toBe("gone");
		expect(came(at, at.nobodys)).toBe(`kept: ${speaks}`);
	});

	it("is said again, and never set aside, by a pass that stands down, which keeps what it read and nothing as said", async () => {
		const at = room();
		const down: Partial<LanesPassAsk> = {
			standsDown: async () => "it was asked only to list",
		};

		const { first, second } = await twice(at, {}, down);
		const known = knownRead(passOver(at, NOW).unrecorded.knownAt);
		const third = await lanesPass(passOver(at, NOW + 2 * DAY).ask);

		expect(first.would).toHaveLength(2);
		expect(second.would[0]?.notNow).toBe(
			"this pass sets none aside (it was asked only to list)",
		);
		expect(known.get(at.nobodys)).toEqual({
			newest: "2026-12-11T12:00:00.000Z",
		});
		expect(third).toMatchObject({ unrecordedAsided: 0 });
		expect(third.would[0]?.notNow).toBe(FIRST);
		expect(lies(at.nobodys)).toBe("there");
	});

	it("stays said through a pass that stands down, so the pass after sets it aside", async () => {
		const at = room();
		await lanesPass(passOver(at, NOW).ask);
		const down = { standsDown: async () => "the person is on a call" };
		await lanesPass(passOver(at, NOW + DAY, {}, down).ask);
		expect(lies(at.nobodys)).toBe("there");

		const passed = await lanesPass(passOver(at, NOW + DAY + QUARTER_HOUR).ask);

		expect(passed).toMatchObject({ unrecordedAsided: 2 });
		expect(lies(at.nobodys)).toBe("gone");
	});

	it("is not walked twice in a day past its time, by a pass that stands down either", async () => {
		const at = room();
		const down = { standsDown: async () => "the person is on a call" };
		const slow = {
			newest: async () => ({
				unread: "it ran past its time",
				slow: true as const,
			}),
		};
		await lanesPass(passOver(at, NOW, slow, down).ask);
		const again = passOver(at, NOW + QUARTER_HOUR, {}, down);

		const passed = await lanesPass(again.ask);

		expect(again.walked).toEqual([]);
		expect(passed).toMatchObject({ would: [], unrecordedKept: 2 });
		expect(came(at, at.nobodys)).toBe(
			"kept: a pass walked it past its time today already, and it is walked once a day",
		);
	});

	it("is not read by a pass that has run past the minutes it takes in, and is said anew by the pass after", async () => {
		const at = room();
		await lanesPass(passOver(at, NOW).ask);
		const late = passOver(at, NOW + DAY);
		let asked = 0;
		const ask: LanesPassAsk = {
			...late.ask,
			withinMs: 60_000,
			// The pass's own readings take it past its minutes before any walk.
			now: () => {
				asked += 1;
				return NOW + DAY + (asked === 1 ? 0 : 61_000);
			},
		};

		const passed = await lanesPass(ask);
		const after = await lanesPass(passOver(at, NOW + DAY + QUARTER_HOUR).ask);

		expect(late.walked).toEqual([]);
		expect(passed).toMatchObject({ would: [], unrecordedKept: 2 });
		expect(lanesLine(passed)).toContain(
			"the first since this pass ran past the minutes it takes in before it read this one, and a pass after this one reads it",
		);
		expect(after).toMatchObject({ unrecordedAsided: 0 });
		expect(after.would.map((one) => one.notNow)).toEqual([FIRST, FIRST]);
	});

	it("is kept where the node, asked of the folder itself, speaks for a session of it", async () => {
		const at = room();
		const speaks = `the node says session ${LIVING}, whose id ends as its name does, is parked`;
		const over = {
			nodeSpeaks: async (folder: string) =>
				folder === at.nobodys ? speaks : undefined,
		};

		await twice(at, over);

		expect(lies(at.nobodys)).toBe("there");
		expect(lies(at.unknown)).toBe("gone");
		expect(came(at, at.nobodys)).toBe(`kept: ${speaks}`);
	});

	it("is said anew where the file of what a pass said doesn't read", async () => {
		const at = room();
		const first = passOver(at, NOW);
		await lanesPass(first.ask);
		writeFileSync(first.unrecorded.knownAt, "{ half a file");

		const passed = await lanesPass(passOver(at, NOW + DAY).ask);

		expect(passed).toMatchObject({ unrecordedAsided: 0 });
		expect(passed.would.map((one) => one.notNow)).toEqual([FIRST, FIRST]);
		expect(lies(at.nobodys)).toBe("there");
	});

	it("is said anew at each pass, and never set aside, where what a pass said can't be kept", async () => {
		const at = room();
		const apart = join(at.state, "apart");
		const over = { knownAt: join(apart, "known.json") };
		mkdirSync(apart);
		// Nothing can be staged beside the file, so no write of it lands.
		writeFileSync(join(apart, ".writing"), "no folder to stage a write in\n");

		const { second } = await twice(at, over);

		expect(second).toMatchObject({ unrecordedAsided: 0 });
		expect(second.would.map((one) => one.notNow)).toEqual([FIRST, FIRST]);
		expect(lanesLine(second)).toMatch(
			/couldn't be kept in \S+known\.json \(.+\), so a pass after this one says each anew before any is set aside\)/,
		);
		expect(lies(at.nobodys)).toBe("there");
	});

	it("is neither said nor set aside where the pass's list can't be written", async () => {
		const at = room();
		const first = passOver(at, NOW);
		await lanesPass(first.ask);
		rmSync(first.ask.listAt);
		mkdirSync(first.ask.listAt);

		const passed = await lanesPass(passOver(at, NOW + DAY).ask);
		rmSync(first.ask.listAt, { recursive: true });
		const after = await lanesPass(passOver(at, NOW + DAY + QUARTER_HOUR).ask);

		expect(passed).toMatchObject({ would: [], unrecordedAsided: 0 });
		expect(after).toMatchObject({ unrecordedAsided: 0 });
		expect(after.would.map((one) => one.notNow)).toEqual([FIRST, FIRST]);
		expect(lies(at.nobodys)).toBe("there");
	});

	it("goes a few a pass, the rest said with why not now", async () => {
		const at = room();
		await lanesPass(passOver(at, NOW).ask);

		const passed = await lanesPass(
			passOver(at, NOW + DAY, {}, { most: 1 }).ask,
		);

		expect(passed).toMatchObject({ unrecordedAsided: 1 });
		expect(lies(at.nobodys)).toBe("gone");
		expect(lies(at.unknown)).toBe("there");
		expect(passed.would.map((one) => [one.folder, one.notNow])).toEqual([
			[at.unknown, "a pass takes 1 at most, and a pass after this one goes on"],
		]);
	});

	it("is put back where it stood where its hypha's Journey doesn't take the line", async () => {
		const at = room();

		const { second } = await twice(at, { journal: () => false });

		expect(lies(at.nobodys)).toBe("there");
		expect(
			readdirSync(join(at.trees, ".pi-work", ".lanes-aside")).filter(
				(name) => name !== ".writing",
			),
		).toEqual([]);
		expect(second).toMatchObject({ unrecordedAsided: 0, unrecordedKept: 2 });
		expect(came(at, at.nobodys)).toBe(
			"kept: its hypha's Journey didn't take the line that it is moved aside",
		);
	});

	it("reads none where a pass is given no such reading", async () => {
		const at = room();
		const { ask } = pass(at, { take: async () => ({ kind: "none" }) });

		const passed = await lanesPass(ask);

		expect(passed).toMatchObject({ unrecorded: 2, would: [] });
		expect(lies(at.nobodys)).toBe("there");
		expect(lanesLine(passed)).toContain(
			"0 that would be set aside, each said in a line of its own; 0 kept where they stand)",
		);
	});
});
