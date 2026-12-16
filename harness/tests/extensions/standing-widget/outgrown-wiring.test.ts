/**
 * The signs that a session's work has outgrown it, driven through pi's
 * events: told after the answer to a `standing` call where a sign
 * holds, again only once the session has compacted three times since
 * or gained a sign, kept as a line of the machine's record and an entry of the
 * session's log, and each cell the session starts kept beside it.
 */

import { chmodSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it, vi } from "vitest";
import standingWidget from "../../../extensions/standing-widget/index.ts";
import {
	OUTGROWN_ENTRY,
	OWN_COMPACTION_ENTRY,
	OWN_SPLIT_ENTRY,
	outgrownAtStanding,
	tellOutgrown,
} from "../../../extensions/standing-widget/outgrown.ts";
import {
	type OutgrownTold,
	onOutgrownTold,
} from "../../../lib/internal/session/outgrown-told.ts";
import { seedQuest } from "../../core/quest/support/quests.ts";
import {
	bus,
	compacted,
	compactedAgain,
	fakeSession,
	HEADER,
	HOUR,
	landed,
	loaded,
	NOON,
	QUEST,
	ROLLED,
	recorded,
	SESSION,
	useOutgrownWorld,
	world,
} from "./outgrown-session.ts";

useOutgrownWorld();

describe("a session whose work has outgrown it, at a standing call", () => {
	it("is told nothing while no sign holds", async () => {
		const session = loaded();
		await compacted(session, 2);

		expect([
			await session.stands(),
			recorded(),
			session.kept(OUTGROWN_ENTRY),
		]).toEqual([undefined, [], []]);
	});

	it("is told its counts after the call's answer once it has compacted three times in a day", async () => {
		const session = loaded();
		await compacted(session, 3);

		const told = await session.stands();

		expect(told?.split("\n")).toEqual([
			HEADER,
			"Compactions this session's log holds in the last day: 3. Landings this hypha's record holds in that day: 0.",
			"Cells with a question put here in two hours and unanswered: 0.",
			"This hypha's unchecked plan items: 0. Live hyphae under it: 0.",
			"Cells this session started in the last day: 0.",
			"A cell starts a cell itself for a piece of work with an outcome of its own, asking nobody, its maker recorded; the only bound is the node's own start limit. mesh_sprout starts one from its words.",
		]);
	});

	it("keeps the telling as one line of the machine's record and as an entry of the session's log, the same line", async () => {
		const session = loaded();
		await compacted(session, 3);

		await session.stands();

		const line = {
			kind: "outgrown",
			session: SESSION,
			cell: "YDS9X3",
			at: "2026-12-16T12:00:00.000Z",
			compactions: 3,
			landings: 0,
			unanswered: 0,
			plan_unchecked: 0,
			live_under: 0,
			started: 0,
			signs: ["summarizing"],
		};
		expect(recorded()).toEqual([line]);
		expect(session.kept(OUTGROWN_ENTRY)).toEqual([line]);
	});

	// The machine's record stays where the session was told. Its presence
	// crosses every link, so the mesh keeps the telling's time there for
	// the harness of a cell the session starts.
	it("says each telling on the bus once, with its time and its signs and no count", async () => {
		const heard: OutgrownTold[] = [];
		onOutgrownTold(bus, (told) => heard.push(told));
		const session = loaded();
		await compacted(session, 3);

		await session.stands();
		vi.setSystemTime(NOON + 60_000);
		await session.stands();

		expect(heard).toEqual([
			{
				session: SESSION,
				toldAt: "2026-12-16T12:00:00.000Z",
				signs: ["summarizing"],
			},
		]);
	});

	it("says nothing on the bus while no sign holds", async () => {
		const heard: OutgrownTold[] = [];
		onOutgrownTold(bus, (told) => heard.push(told));
		const session = loaded();
		await compacted(session, 2);

		await session.stands();

		expect(heard).toEqual([]);
	});

	// A session that compacts every twenty minutes was told each time:
	// one on 16 December 2026 twice in 132 seconds.
	it("is not told again at the next call, nor for a compaction or two more, and is once it has compacted three times since", async () => {
		const session = loaded();
		await compacted(session, 3);
		const first = await session.stands();
		vi.setSystemTime(NOON + 60_000);
		const same = await session.stands();
		const after: (string | undefined)[] = [];
		// Twice round, since the three are counted from the last telling
		// and not from the first.
		for (const hours of [1, 2, 3, 4, 5, 6]) {
			vi.setSystemTime(NOON + hours * HOUR);
			await session.compacts();
			after.push((await session.stands())?.split("\n")[1]);
		}

		expect([first !== undefined, same, ...after]).toEqual([
			true,
			undefined,
			undefined,
			undefined,
			"Compactions this session's log holds in the last day: 6. Landings this hypha's record holds in that day: 0.",
			undefined,
			undefined,
			"Compactions this session's log holds in the last day: 9. Landings this hypha's record holds in that day: 0.",
		]);
		expect(recorded().map((line) => line.at)).toEqual([
			"2026-12-16T12:00:00.000Z",
			"2026-12-16T15:00:00.000Z",
			"2026-12-16T18:00:00.000Z",
		]);
	});

	it("counts no compaction older than a day", async () => {
		const session = loaded();
		await compacted(session, 3);
		vi.setSystemTime(NOON + 22 * HOUR + 1);

		expect(await session.stands()).toBeUndefined();
	});

	it("is told nothing while it lands as often as it compacts", async () => {
		const session = loaded();
		await compacted(session, 3);
		for (const number of [1, 2, 3]) landed(number, NOON - HOUR);

		expect(await session.stands()).toBeUndefined();
	});

	it("counts a landing only within the day", async () => {
		const session = loaded();
		await compacted(session, 3);
		for (const number of [1, 2, 3]) landed(number, NOON - 25 * HOUR);

		expect((await session.stands())?.split("\n")[1]).toContain(
			"Landings this hypha's record holds in that day: 0.",
		);
	});

	it("is told once three cells' questions put to it wait unanswered", async () => {
		const session = loaded();
		world.mesh = {
			cell: "YDS9X3",
			unanswered: ["A1", "B2", "A1", "C3"],
			waits: 0,
		};

		const told = await session.stands();

		expect(told?.split("\n")[2]).toBe(
			"Cells with a question put here in two hours and unanswered: 3.",
		);
		expect(recorded()[0]?.signs).toEqual(["waited-on"]);
	});

	// The block is the harness's own and says nobody wrote it, so how
	// many messages one peer chose to send is not what brings it about.
	it("is told nothing for one cell's questions, however many it put", async () => {
		const session = loaded();
		world.mesh = {
			cell: "YDS9X3",
			unanswered: ["A1", "A1", "A1", "A1"],
			waits: 0,
		};

		expect([await session.stands(), recorded()]).toEqual([undefined, []]);
	});

	// An unreadable record is not a record of none: said as none, it
	// would be the one case that holds the summarizing sign.
	// Root lists a folder whatever its mode says.
	it.skipIf(process.getuid?.() === 0)(
		"says landings it can't read as not known, and holds no sign by them",
		async () => {
			landed(1, NOON - HOUR);
			const [owner] = readdirSync(world.places.ownChanges);
			const kept = join(world.places.ownChanges, owner ?? "");
			const session = loaded();
			await compacted(session, 3);
			let calm: string | undefined;
			let told: string | undefined;
			// There, and not to be listed.
			chmodSync(kept, 0);
			try {
				calm = await session.stands();
				world.mesh = {
					cell: "YDS9X3",
					unanswered: ["A1", "B2", "C3"],
					waits: 0,
				};
				told = await session.stands();
			} finally {
				chmodSync(kept, 0o700);
			}

			expect([calm, told?.split("\n")[1], recorded()[0]?.landings]).toEqual([
				undefined,
				"Compactions this session's log holds in the last day: 3. Landings this hypha's record holds in that day: not known.",
				null,
			]);
		},
	);

	it("is told again where a sign holds that did not when it was last told", async () => {
		const session = loaded();
		await compacted(session, 3);
		await session.stands();
		world.mesh = { cell: "YDS9X3", unanswered: ["A1", "B2", "C3"], waits: 0 };
		vi.setSystemTime(NOON + 60_000);

		await session.stands();

		expect(recorded().map((line) => line.signs)).toEqual([
			["summarizing"],
			["summarizing", "waited-on"],
		]);
	});

	it("is told once more than seven live quests lie under its own", async () => {
		for (let under = 0; under < 8; under++) {
			seedQuest(world.questState(), `Part ${under}`, {
				id: `QEST-20261216-PART0${under}`,
				parent: QUEST,
			});
		}

		const told = await loaded().stands();

		expect(told?.split("\n")[3]).toBe(
			"This hypha's unchecked plan items: 0. Live hyphae under it: 8.",
		);
	});

	it("counts the compactions the log itself holds with the ones kept beside them, each once", async () => {
		const at = (hours: number) => new Date(NOON - hours * HOUR).toISOString();
		const session = loaded([
			{ type: "compaction", id: "c-1", timestamp: at(3) },
			{
				type: "custom",
				customType: OWN_COMPACTION_ENTRY,
				data: { id: "c-1" },
				timestamp: at(3),
			},
			{
				type: "custom",
				customType: OWN_COMPACTION_ENTRY,
				data: { id: "c-0" },
				timestamp: at(5),
			},
			{ type: "compaction", id: "c-2", timestamp: at(1) },
		]);

		await session.stands();

		expect(recorded()[0]?.compactions).toBe(3);
	});

	// A time of its own in the entry would differ between a hosted
	// session's log and a plain one's, which are held to be the same.
	it("keeps each compaction in the session's log as it happens, by its id alone", async () => {
		const session = loaded();

		await session.compacts();

		expect(session.kept(OWN_COMPACTION_ENTRY)).toEqual([
			{ id: "compaction-1" },
		]);
	});

	it("reads what it was told before from the session's own log, as a session started again does", async () => {
		const before = loaded();
		await compacted(before, 3);
		await before.stands();
		vi.setSystemTime(NOON + 60_000);

		expect([await loaded(before.log()).stands(), recorded().length]).toEqual([
			undefined,
			1,
		]);
	});

	it("keeps no compaction an event names none of, and fails nothing", async () => {
		const session = fakeSession();
		tellOutgrown(session.pi, world.places);

		await session.fire("session_compact", {});

		expect(session.entries).toEqual([]);
	});

	it("takes no telling of another session's, which a forked log holds, for its own", async () => {
		const other = loaded();
		await compacted(other, 3);
		await other.stands();
		const fork = loaded(
			other.log().map((entry) =>
				entry.customType === OUTGROWN_ENTRY
					? {
							...entry,
							data: { ...(entry.data as object), session: "another-session" },
						}
					: entry,
			),
		);
		vi.setSystemTime(NOON + 60_000);

		expect(await fork.stands()).toContain(HEADER);
	});

	// One loaded extension can go on to another session, as the reading
	// beside it allows for at each session's start.
	it("takes no telling it gave another session since it was loaded for its own", async () => {
		let id = SESSION;
		const session = fakeSession();
		session.ctx.sessionManager.getSessionId = () => id;
		tellOutgrown(session.pi, world.places);
		const stands = () =>
			session.fire("tool_result", {
				toolName: "standing",
				content: [],
				isError: false,
			});
		world.mesh = { cell: "YDS9X3", unanswered: ["A1", "B2", "C3"], waits: 0 };
		await stands();
		id = ROLLED;

		await stands();

		expect(recorded().map((line) => line.session)).toEqual([SESSION, ROLLED]);
	});

	it("is told nothing where no mesh names the address the session signs with", async () => {
		const session = loaded();
		await compacted(session, 3);
		world.mesh = undefined;

		expect([await session.stands(), recorded()]).toEqual([undefined, []]);
	});

	it("is told nothing where the machine's record can't keep its line, and the log is given none", async () => {
		// A file where the folder of the record's folder should be.
		world.places = {
			...world.places,
			readings: join(
				world.questState().questsRoot,
				QUEST,
				"README.md",
				"readings",
			),
		};
		const session = loaded();
		await compacted(session, 3);

		expect([await session.stands(), session.kept(OUTGROWN_ENTRY)]).toEqual([
			undefined,
			[],
		]);
	});

	it("leaves the call's answer as it was where the record can't be counted", async () => {
		world.places = {
			...world.places,
			questsOf: () => Promise.reject(new Error("no config")),
		};
		const session = loaded();
		await compacted(session, 3);

		expect([await session.stands(), recorded()]).toEqual([undefined, []]);
	});

	it.each([
		["a call that failed", { isError: true }],
		["a call a script made", { parentToolCallId: "call-1" }],
		["another tool's answer", { toolName: "read" }],
	])("is told nothing after %s", async (_what, over) => {
		const session = loaded();
		await compacted(session, 3);

		expect([await session.stands(over), recorded()]).toEqual([undefined, []]);
	});

	it("starts no turn and sends no message: it only rides the tool's answer", async () => {
		const session = loaded();
		await compacted(session, 3);

		await session.stands();

		expect(session.sent).toEqual([]);
	});

	it("counts a session on no quest, claiming no plan and no landing for it", async () => {
		world.places = { ...world.places, questOf: async () => undefined };
		const session = loaded();
		await compacted(session, 3);

		expect((await session.stands())?.split("\n").slice(1, 4)).toEqual([
			"Compactions this session's log holds in the last day: 3. This session extends no hypha, so no landing is counted.",
			"Cells with a question put here in two hours and unanswered: 0.",
			"Cells this session started in the last day: 0.",
		]);
	});
});

describe("a cell a session starts", () => {
	it("is kept as a line naming the telling it came after, and as an entry of the session's log", async () => {
		const session = loaded();
		await compacted(session, 3);
		await session.stands();
		vi.setSystemTime(NOON + 90_000);

		await session.sprouts({
			sprouted: { machine: "kestrel", held: "ab12cd34" },
		});

		const line = {
			kind: "split",
			session: SESSION,
			cell: "YDS9X3",
			at: "2026-12-16T12:01:30.000Z",
			told_at: "2026-12-16T12:00:00.000Z",
			machine: "kestrel",
			held: "ab12cd34",
		};
		expect(recorded()[1]).toEqual(line);
		expect(session.kept(OWN_SPLIT_ENTRY)).toEqual([line]);
	});

	it("is kept where its node placed it, too", async () => {
		const session = loaded();

		await session.sprouts({
			started: {
				machine: "osprey",
				held: "ef56ab78",
				folder: "/src",
				attach: [],
			},
		});

		expect(recorded()).toEqual([
			{
				kind: "split",
				session: SESSION,
				cell: "YDS9X3",
				at: "2026-12-16T12:00:00.000Z",
				told_at: null,
				machine: "osprey",
				held: "ef56ab78",
			},
		]);
	});

	it.each([
		["nothing began", {}, false],
		["the start may yet land", { mayLand: true }, false],
		["the call failed", { sprouted: { machine: "kestrel", held: "a" } }, true],
	])("is not kept where %s", async (_what, details, isError) => {
		const session = loaded();

		await session.sprouts(details, isError);

		expect([recorded(), session.kept(OWN_SPLIT_ENTRY)]).toEqual([[], []]);
	});

	it("is counted in what the session is told next", async () => {
		const session = loaded();
		await compacted(session, 3);
		await session.stands();
		await session.sprouts({
			sprouted: { machine: "kestrel", held: "ab12cd34" },
		});
		await compactedAgain(session, NOON + HOUR);

		expect((await session.stands())?.split("\n")[4]).toBe(
			"Cells this session started in the last day: 1.",
		);
	});

	// On his laptop a piece of a hypha's own goes by a spawn: on 16
	// December 2026 a session there spawned twice after it was told,
	// and the record said it had started nothing.
	it("is kept where a spawn started it, saying so, and counted with the ones it sprouted", async () => {
		const session = loaded();
		await compacted(session, 3);
		await session.stands();
		await session.sprouts({
			sprouted: { machine: "kestrel", held: "ab12cd34" },
		});
		vi.setSystemTime(NOON + 90_000);

		await session.spawns(
			{ action: "spawn" },
			{ ok: true, how: "host", host: "background", sessionId: "a-session" },
		);

		const line = {
			kind: "split",
			session: SESSION,
			cell: "YDS9X3",
			at: "2026-12-16T12:01:30.000Z",
			told_at: "2026-12-16T12:00:00.000Z",
			held: "a-session",
			by: "spawn",
		};
		expect([recorded()[2], session.kept(OWN_SPLIT_ENTRY)[1]]).toEqual([
			line,
			line,
		]);
		await compactedAgain(session, NOON + HOUR);
		expect((await session.stands())?.split("\n")[4]).toBe(
			"Cells this session started in the last day: 2.",
		);
	});

	it("is not kept where a spawn only reached a session that runs", async () => {
		const session = loaded();

		await session.spawns(
			{ action: "spawn" },
			{ ok: true, how: "hosted", sessionId: "a-session" },
		);

		expect([recorded(), session.kept(OWN_SPLIT_ENTRY)]).toEqual([[], []]);
	});

	// As a sprout's: the start is kept, and of where it began only
	// what is shaped as a name.
	it("keeps of a spawn's start only what is shaped as a name", async () => {
		const session = loaded();
		const held = { ok: true, how: "held", machine: "kestrel", held: "ab12" };

		await session.spawns({ action: "spawn" }, held);
		await session.spawns({ action: "spawn" }, { ...held, held: "a\nb" });
		await session.spawns({ action: "spawn" }, { ...held, machine: "k\nb" });

		const split = {
			kind: "split",
			session: SESSION,
			cell: "YDS9X3",
			at: "2026-12-16T12:00:00.000Z",
			told_at: null,
			by: "spawn",
		};
		expect(recorded()).toEqual([
			{ ...split, machine: "kestrel", held: "ab12" },
			{ ...split, machine: "kestrel" },
			{ ...split, held: "ab12" },
		]);
	});

	// What the session is told it started is what the record holds.
	it("is given no entry of the session's log where the machine's record can't keep its line", async () => {
		world.places = {
			...world.places,
			readings: join(
				world.questState().questsRoot,
				QUEST,
				"README.md",
				"readings",
			),
		};
		const session = loaded();

		await session.sprouts({
			sprouted: { machine: "kestrel", held: "ab12cd34" },
		});

		expect(session.kept(OWN_SPLIT_ENTRY)).toEqual([]);
	});

	// A start asked again under its name is answered again, and the
	// record keeps each answer: the session is told of one cell.
	it("is counted once where its start was answered twice", async () => {
		const session = loaded();
		await compacted(session, 3);
		const began = { sprouted: { machine: "kestrel", held: "ab12cd34" } };
		await session.sprouts(began);
		await session.sprouts(began);

		const told = await session.stands();

		expect([told?.split("\n")[4], recorded().length]).toEqual([
			"Cells this session started in the last day: 1.",
			3,
		]);
	});

	// A node-placed start's answer is held to no shape before it gets
	// here, and a line is counts, names and times.
	it("keeps of where it began only what is shaped as a name", async () => {
		const session = loaded();

		await session.sprouts({
			started: { machine: "osprey\nkind: outgrown", held: "ef56ab78" },
		});
		await session.sprouts({
			started: { machine: "osprey", held: "ef56ab78\nkind: outgrown" },
		});

		const split = {
			kind: "split",
			session: SESSION,
			cell: "YDS9X3",
			at: "2026-12-16T12:00:00.000Z",
			told_at: null,
		};
		expect(recorded()).toEqual([
			{ ...split, held: "ef56ab78" },
			{ ...split, machine: "osprey" },
		]);
	});
});

describe("a telling that is slow to count", () => {
	const logged = {
		sessions: [SESSION],
		compactions: new Map([1, 2, 3].map((n) => [`c-${n}`, NOON - n * HOUR])),
		told: undefined,
		starts: [],
	};

	/** Every step waiting its turn has had it. */
	const settled = () => new Promise((resolve) => setImmediate(resolve));

	it("is told in time where nothing holds it", async () => {
		const told = await outgrownAtStanding(
			world.places,
			bus,
			SESSION,
			logged,
			NOON,
			5,
		);

		expect([told?.said.startsWith(HEADER), recorded()]).toEqual([
			true,
			[told?.line],
		]);
	});

	it("is not waited on past its time, and is neither told nor kept once it is counted after", async () => {
		let say: (quest: string) => void = () => {};
		world.places = {
			...world.places,
			questOf: () =>
				new Promise((resolve) => {
					say = resolve;
				}),
		};

		const told = await outgrownAtStanding(
			world.places,
			bus,
			SESSION,
			logged,
			NOON,
			5,
		);
		say(QUEST);
		await settled();

		expect([told, recorded()]).toEqual([undefined, []]);
	});

	it("throws nothing where its count fails after the call went on", async () => {
		let fail: (why: Error) => void = () => {};
		world.places = {
			...world.places,
			questOf: () =>
				new Promise((_resolve, reject) => {
					fail = reject;
				}),
		};
		const unhandled: unknown[] = [];
		const heard = (why: unknown) => unhandled.push(why);
		process.on("unhandledRejection", heard);

		try {
			await outgrownAtStanding(world.places, bus, SESSION, logged, NOON, 5);
			fail(new Error("no config"));
			await settled();
		} finally {
			process.off("unhandledRejection", heard);
		}

		expect(unhandled).toEqual([]);
	});
});

describe("the standing strip's extension", () => {
	it("tells a session the signs after its own tool's answer", async () => {
		const session = fakeSession();
		standingWidget(session.pi, {}, undefined, world.places);
		for (const id of ["a", "b", "c"]) {
			await session.fire("session_compact", { compactionEntry: { id } });
		}
		const answer = (await session.tools
			.get("standing")
			?.execute(
				"call-1",
				{ now: "Reading the gate's log" },
				undefined,
				undefined,
				session.ctx,
			)) as {
			content: unknown[];
		};

		const told = (await session.fire("tool_result", {
			toolName: "standing",
			input: {},
			content: answer.content,
			isError: false,
		})) as { content: { text: string }[] };

		expect(told.content).toHaveLength(2);
		expect(told.content[1]?.text).toContain(HEADER);
	});
});
