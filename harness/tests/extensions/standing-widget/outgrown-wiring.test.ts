/**
 * The signs that a session's work has outgrown it, driven through pi's
 * events: told after the answer to a `standing` call where a sign
 * holds, again only once the session has compacted since or gained a
 * sign, kept as a line of the machine's record and an entry of the
 * session's log, and each cell the session starts kept beside it.
 */

import {
	chmodSync,
	mkdtempSync,
	readdirSync,
	readFileSync,
	rmSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import standingWidget from "../../../extensions/standing-widget/index.ts";
import {
	OUTGROWN_ENTRY,
	OWN_COMPACTION_ENTRY,
	OWN_SPLIT_ENTRY,
	outgrownAtStanding,
	outgrownRecord,
	tellOutgrown,
} from "../../../extensions/standing-widget/outgrown.ts";
import type { ReadingPlaces } from "../../../extensions/standing-widget/reading.ts";
import {
	type OutgrownTold,
	onOutgrownTold,
} from "../../../lib/internal/session/outgrown-told.ts";
import {
	isOwnOnMeshAsk,
	OWN_ON_MESH_ASK,
} from "../../../lib/internal/session/own-on-mesh.ts";
import {
	type Entry,
	ROLLOVER_CARRY,
	rollOver,
} from "../../../lib/internal/session/rollover.ts";
import { keepProposed } from "../../../lib/mesh/looks/own-changes.ts";
import { keepStands, ownChanges } from "../../../lib/mesh/looks/own-landed.ts";
import { seedQuest, useQuestsRoot } from "../../core/quest/support/quests.ts";
import { plainTheme } from "../../lib/ui/fake-theme.ts";

type Handler = (event: unknown, ctx: unknown) => unknown;

const SESSION = "the-session";
/** The id the session's log carries on under once it has rolled over. */
const ROLLED = "the-session-rolled";
const QUEST = "QEST-20261216-ABC123";
const NOON = Date.parse("2026-12-16T12:00:00Z");
const HOUR = 60 * 60_000;
const HEADER =
	"[Automated message, no human input: signs, counted from this session's own record, that its work has outgrown one cell. It asks nothing and nobody wrote it.]";

const questState = useQuestsRoot();
let base: string;
let places: ReadingPlaces;
/** What the mesh answers of the session, or nothing where no mesh is loaded. */
let mesh: { cell: string; unanswered: string[]; waits: number } | undefined;
/** How many compactions a test's sessions have had between them. */
let compactions = 0;
/** How many ids a test has made for entries that came with none. */
let made = 0;
beforeEach(() => {
	compactions = 0;
	made = 0;
	base = mkdtempSync(join(tmpdir(), "outgrown-wiring-"));
	mesh = { cell: "YDS9X3", unanswered: [], waits: 0 };
	places = {
		readings: join(base, "readings"),
		ownChanges: join(base, "own-changes"),
		waiting: join(base, "waiting"),
		questOf: async () => QUEST,
		questsOf: async () => questState().questsRoot,
	};
	seedQuest(questState(), "Calm Water", { id: QUEST });
	listening.clear();
	vi.useFakeTimers({ toFake: ["Date"] });
	vi.setSystemTime(NOON);
});
afterEach(() => {
	vi.useRealTimers();
	rmSync(base, { recursive: true, force: true });
});

/** Every line the machine's record holds, oldest file first. */
function recorded(): Record<string, unknown>[] {
	let files: string[];
	try {
		files = readdirSync(outgrownRecord(places)).sort();
	} catch {
		// No folder yet: nothing was recorded.
		return [];
	}
	return files.flatMap((file) =>
		readFileSync(join(outgrownRecord(places), file), "utf8")
			.split("\n")
			.filter((line) => line !== "")
			.map((line) => JSON.parse(line)),
	);
}

/** Who hears each channel of the bus, let go before each test. */
const listening = new Map<string, ((data: unknown) => void)[]>();

/**
 * A bus on which the mesh answers what it holds of the session, and
 * whoever listens hears what is said.
 */
const bus = {
	emit: (channel: string, data: unknown) => {
		for (const hear of listening.get(channel) ?? []) hear(data);
		if (channel !== OWN_ON_MESH_ASK || !isOwnOnMeshAsk(data)) return;
		if (mesh === undefined) return;
		if (data.session !== SESSION && data.session !== ROLLED) return;
		data.cell = mesh.cell;
		data.unanswered = [...mesh.unanswered];
		data.waits = mesh.waits;
	},
	on: (channel: string, hear: (data: unknown) => void) => {
		listening.set(channel, [...(listening.get(channel) ?? []), hear]);
		return () => {};
	},
};

/**
 * A pi that keeps what an extension hands it, on a branch of `start`'s
 * entries, its log carrying the id `id`.
 */
function fakeSession(start: unknown[] = [], id = SESSION) {
	const handlers = new Map<string, Handler[]>();
	/** Who listens on pi's bus, by channel. */
	const listeners = new Map<string, ((data: unknown) => void)[]>();
	/** What the session's log was given, each stamped as pi stamps an entry. */
	const entries: { customType: string; data: unknown; timestamp: string }[] =
		[];
	const sent: unknown[] = [];
	const tools = new Map<string, { execute: (...args: unknown[]) => unknown }>();
	const pi = {
		events: {
			emit: (channel: string, data: unknown) => {
				bus.emit(channel, data);
				for (const heard of listeners.get(channel) ?? []) heard(data);
			},
			on: (channel: string, heard: (data: unknown) => void) => {
				listeners.set(channel, [...(listeners.get(channel) ?? []), heard]);
				return () => {};
			},
		},
		on: (event: string, handler: Handler) =>
			handlers.set(event, [...(handlers.get(event) ?? []), handler]),
		registerTool: (tool: { name: string; execute: () => unknown }) =>
			tools.set(tool.name, tool),
		appendEntry: (customType: string, data: unknown) =>
			entries.push({ customType, data, timestamp: new Date().toISOString() }),
		sendMessage: (message: unknown) => sent.push(message),
	} as unknown as ExtensionAPI;
	const ctx = {
		hasUI: false,
		mode: "rpc",
		sessionManager: {
			getBranch: () => [...start, ...logged()],
			getSessionId: () => id,
		},
		ui: {
			theme: plainTheme(),
			setWidget() {},
			onTerminalInput: () => () => {},
		},
	};
	/** What the session's log was given, as a branch holds it. */
	function logged() {
		return entries.map((entry) => ({ type: "custom", ...entry }));
	}
	/** Every handler of `event` in turn; the last answer that is one. */
	const fire = async (event: string, said: object): Promise<unknown> => {
		let answer: unknown;
		for (const handler of handlers.get(event) ?? []) {
			answer = (await handler({ type: event, ...said }, ctx)) ?? answer;
		}
		return answer;
	};
	return { pi, ctx, entries, logged, sent, tools, fire };
}

/** A session with the telling wired, and nothing else of the strip. */
function loaded(start: unknown[] = [], id = SESSION) {
	const session = fakeSession(start, id);
	tellOutgrown(session.pi, places);
	/** The session's newest compaction, as its log's own entry says it. */
	let last: { id: string; timestamp: string } | undefined;
	return {
		sent: session.sent,
		/** The session's log, for a session that starts again on it. */
		log: session.logged,
		/**
		 * The fresh log this one rolls over into now, as rollover-workflow
		 * makes it: what each extension asks carried, then the entries a
		 * rollover keeps of the session's branch, which ends in the
		 * compaction it rolls at.
		 */
		rolls: (): Entry[] => {
			if (last === undefined) throw new Error("no compaction to roll at");
			const keptFrom = `made-${++made}`;
			const held: { id?: string }[] = [
				{ type: "message", timestamp: last.timestamp },
				...(session.ctx.sessionManager.getBranch() as object[]),
				{ type: "message", id: keptFrom, timestamp: last.timestamp },
				{ type: "compaction", firstKeptEntryId: keptFrom, ...last },
			];
			const ids = held.map((entry) => entry.id ?? `made-${++made}`);
			const branch = held.map((entry, index) => ({
				...entry,
				id: ids[index],
				parentId: ids[index - 1] ?? null,
			})) as Entry[];
			// Asked once the branch is whole, as rollover-workflow asks.
			start.push(...branch.slice(-2));
			const carry = { carried: {} };
			session.pi.events.emit(ROLLOVER_CARRY, carry);
			const rolled = rollOver(branch, {
				parentSession: "/logs/the-session.jsonl",
				cwd: "/work",
				carried: carry.carried,
				id: ROLLED,
			});
			if (rolled === undefined) throw new Error("nothing rolled over");
			return [...rolled.entries];
		},
		/** What the session's log was given of `customType`, oldest first. */
		kept: (customType: string) =>
			session.entries
				.filter((entry) => entry.customType === customType)
				.map((entry) => entry.data),
		/** The session's log is compacted now. */
		compacts: () => {
			last = {
				id: `compaction-${++compactions}`,
				timestamp: new Date().toISOString(),
			};
			return session.fire("session_compact", {
				compactionEntry: { id: last.id },
			});
		},
		/** A `standing` call is answered; what was told after it, if anything. */
		stands: async (over: object = {}): Promise<string | undefined> => {
			const answer = (await session.fire("tool_result", {
				toolName: "standing",
				input: {},
				content: [{ type: "text", text: "The strip is set." }],
				isError: false,
				...over,
			})) as { content: { text: string }[] } | undefined;
			if (answer === undefined) return undefined;
			expect(answer.content[0]?.text).toBe("The strip is set.");
			return answer.content[1]?.text;
		},
		/** A `mesh_sprout` call is answered with `details`. */
		sprouts: (details: unknown, isError = false) =>
			session.fire("tool_result", {
				toolName: "mesh_sprout",
				input: {},
				content: [{ type: "text", text: "Sprouted." }],
				details,
				isError,
			}),
	};
}

/** `count` compactions of a session's log, an hour apart, the last at noon. */
async function compacted(
	session: ReturnType<typeof loaded>,
	count: number,
): Promise<void> {
	for (let left = count - 1; left >= 0; left--) {
		vi.setSystemTime(NOON - left * HOUR);
		await session.compacts();
	}
}

/** One more change of the quest's that reached trunk at `at`. */
function landed(number: number, at: number): void {
	const url = `https://github.com/acme/widgets/pull/${number}`;
	keepProposed(places.ownChanges, QUEST, [url]);
	const change = ownChanges(places.ownChanges, QUEST).find(
		(one) => one.url === url,
	);
	if (change === undefined) throw new Error(`${url} is not kept`);
	keepStands(change, {
		state: "merged",
		onTrunk: true,
		mergedAt: at,
		readAt: at,
	});
}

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
			"Cells this session started with mesh_sprout in the last day: 0.",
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

	it("is not told again at the next call, and is once it has compacted again", async () => {
		const session = loaded();
		await compacted(session, 3);
		const first = await session.stands();
		vi.setSystemTime(NOON + 60_000);
		const same = await session.stands();
		vi.setSystemTime(NOON + HOUR);
		await session.compacts();
		const again = await session.stands();

		expect([first !== undefined, same, again?.split("\n")[1]]).toEqual([
			true,
			undefined,
			"Compactions this session's log holds in the last day: 4. Landings this hypha's record holds in that day: 0.",
		]);
		expect(recorded().map((line) => line.at)).toEqual([
			"2026-12-16T12:00:00.000Z",
			"2026-12-16T13:00:00.000Z",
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
		mesh = { cell: "YDS9X3", unanswered: ["A1", "B2", "A1", "C3"], waits: 0 };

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
		mesh = { cell: "YDS9X3", unanswered: ["A1", "A1", "A1", "A1"], waits: 0 };

		expect([await session.stands(), recorded()]).toEqual([undefined, []]);
	});

	// An unreadable record is not a record of none: said as none, it
	// would be the one case that holds the summarizing sign.
	it("says landings it can't read as not known, and holds no sign by them", async () => {
		landed(1, NOON - HOUR);
		const [owner] = readdirSync(places.ownChanges);
		const kept = join(places.ownChanges, owner ?? "");
		const session = loaded();
		await compacted(session, 3);
		let calm: string | undefined;
		let told: string | undefined;
		// There, and not to be listed.
		chmodSync(kept, 0);
		try {
			calm = await session.stands();
			mesh = { cell: "YDS9X3", unanswered: ["A1", "B2", "C3"], waits: 0 };
			told = await session.stands();
		} finally {
			chmodSync(kept, 0o700);
		}

		expect([calm, told?.split("\n")[1], recorded()[0]?.landings]).toEqual([
			undefined,
			"Compactions this session's log holds in the last day: 3. Landings this hypha's record holds in that day: not known.",
			null,
		]);
	});

	it("is told again where a sign holds that did not when it was last told", async () => {
		const session = loaded();
		await compacted(session, 3);
		await session.stands();
		mesh = { cell: "YDS9X3", unanswered: ["A1", "B2", "C3"], waits: 0 };
		vi.setSystemTime(NOON + 60_000);

		await session.stands();

		expect(recorded().map((line) => line.signs)).toEqual([
			["summarizing"],
			["summarizing", "waited-on"],
		]);
	});

	it("is told once more than seven live quests lie under its own", async () => {
		for (let under = 0; under < 8; under++) {
			seedQuest(questState(), `Part ${under}`, {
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
		tellOutgrown(session.pi, places);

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
		tellOutgrown(session.pi, places);
		const stands = () =>
			session.fire("tool_result", {
				toolName: "standing",
				content: [],
				isError: false,
			});
		mesh = { cell: "YDS9X3", unanswered: ["A1", "B2", "C3"], waits: 0 };
		await stands();
		id = ROLLED;

		await stands();

		expect(recorded().map((line) => line.session)).toEqual([SESSION, ROLLED]);
	});

	it("is told nothing where no mesh names the address the session signs with", async () => {
		const session = loaded();
		await compacted(session, 3);
		mesh = undefined;

		expect([await session.stands(), recorded()]).toEqual([undefined, []]);
	});

	it("is told nothing where the machine's record can't keep its line, and the log is given none", async () => {
		// A file where the folder of the record's folder should be.
		places = {
			...places,
			readings: join(questState().questsRoot, QUEST, "README.md", "readings"),
		};
		const session = loaded();
		await compacted(session, 3);

		expect([await session.stands(), session.kept(OUTGROWN_ENTRY)]).toEqual([
			undefined,
			[],
		]);
	});

	it("leaves the call's answer as it was where the record can't be counted", async () => {
		places = {
			...places,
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
		places = { ...places, questOf: async () => undefined };
		const session = loaded();
		await compacted(session, 3);

		expect((await session.stands())?.split("\n").slice(1, 4)).toEqual([
			"Compactions this session's log holds in the last day: 3. This session extends no hypha, so no landing is counted.",
			"Cells with a question put here in two hours and unanswered: 0.",
			"Cells this session started with mesh_sprout in the last day: 0.",
		]);
	});
});

// A rollover carries on in a fresh log under a new id, with every
// entry of the session's own copied as it stood, naming the old one.
describe("a session whose log has rolled over", () => {
	/** A session told at noon that then started a cell, a minute later. */
	const toldAndSplit = async () => {
		const session = loaded();
		await compacted(session, 3);
		await session.stands();
		await session.sprouts({
			sprouted: { machine: "kestrel", held: "ab12cd34" },
		});
		vi.setSystemTime(NOON + 60_000);
		return session;
	};

	it("is not told again for the roll alone", async () => {
		const fresh = loaded((await toldAndSplit()).rolls(), ROLLED);

		expect([await fresh.stands(), recorded().length]).toEqual([undefined, 2]);
	});

	it("names the telling it read before the roll in a cell it starts after", async () => {
		const fresh = loaded((await toldAndSplit()).rolls(), ROLLED);

		await fresh.sprouts({ sprouted: { machine: "osprey", held: "ef56ab78" } });

		expect(recorded()[2]).toMatchObject({
			session: ROLLED,
			told_at: "2026-12-16T12:00:00.000Z",
		});
	});

	it("counts the cells it started and the compactions it had before the roll", async () => {
		const fresh = loaded((await toldAndSplit()).rolls(), ROLLED);
		vi.setSystemTime(NOON + HOUR);
		await fresh.compacts();

		const told = await fresh.stands();

		expect([told?.split("\n")[1], told?.split("\n")[4]]).toEqual([
			"Compactions this session's log holds in the last day: 4. Landings this hypha's record holds in that day: 0.",
			"Cells this session started with mesh_sprout in the last day: 1.",
		]);
	});

	// The entry kept beside a compaction is appended in a handler that
	// may run after the roll has read the branch, and the compaction
	// itself is left in the parent by the roll after: what the roll is
	// asked to carry holds it whichever came first.
	it("counts a compaction only the log itself held when it rolled, and still after it rolls again", async () => {
		const session = loaded([
			{
				type: "compaction",
				id: "unkept",
				timestamp: new Date(NOON - 2 * HOUR).toISOString(),
			},
		]);
		await compacted(session, 2);
		const once = loaded(session.rolls(), ROLLED);
		vi.setSystemTime(NOON + HOUR);
		await once.compacts();
		const twice = loaded(once.rolls(), ROLLED);

		await twice.stands();

		expect(recorded()[0]?.compactions).toBe(4);
	});

	it("is asked to carry nothing by a roll where its log holds nothing to count", () => {
		const session = fakeSession();
		tellOutgrown(session.pi, places);
		const carry = { carried: {} };

		session.pi.events.emit(ROLLOVER_CARRY, carry);

		expect(carry.carried).toEqual({});
	});

	// A fork's log holds its parent's entries too, and no word of the
	// roll that it carries on from that one.
	it("still takes a forked log's telling for another's", async () => {
		const fork = loaded((await toldAndSplit()).log(), "a-fork");
		mesh = undefined;

		expect(await fork.stands()).toBeUndefined();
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
		vi.setSystemTime(NOON + HOUR);
		await session.compacts();

		expect((await session.stands())?.split("\n")[4]).toBe(
			"Cells this session started with mesh_sprout in the last day: 1.",
		);
	});

	// What the session is told it started is what the record holds.
	it("is given no entry of the session's log where the machine's record can't keep its line", async () => {
		places = {
			...places,
			readings: join(questState().questsRoot, QUEST, "README.md", "readings"),
		};
		const session = loaded();

		await session.sprouts({
			sprouted: { machine: "kestrel", held: "ab12cd34" },
		});

		expect(session.kept(OWN_SPLIT_ENTRY)).toEqual([]);
	});

	// A node-placed start's answer is held to no shape before it gets
	// here, and a line is counts, names and times.
	it("keeps of where it began only what is shaped as a name", async () => {
		const session = loaded();

		await session.sprouts({
			started: { machine: "osprey\nkind: outgrown", held: "ef56ab78" },
		});

		expect(recorded()).toEqual([
			{
				kind: "split",
				session: SESSION,
				cell: "YDS9X3",
				at: "2026-12-16T12:00:00.000Z",
				told_at: null,
				held: "ef56ab78",
			},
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
			places,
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
		places = {
			...places,
			questOf: () =>
				new Promise((resolve) => {
					say = resolve;
				}),
		};

		const told = await outgrownAtStanding(
			places,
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
		places = {
			...places,
			questOf: () =>
				new Promise((_resolve, reject) => {
					fail = reject;
				}),
		};
		const unhandled: unknown[] = [];
		const heard = (why: unknown) => unhandled.push(why);
		process.on("unhandledRejection", heard);

		try {
			await outgrownAtStanding(places, bus, SESSION, logged, NOON, 5);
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
		standingWidget(session.pi, {}, undefined, places);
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
