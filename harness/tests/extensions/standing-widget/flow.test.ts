/**
 * A session's flow reading at rest: said once to a session quiet past
 * the stretch its mission sets with nothing holding it, as a turn the
 * harness starts, kept as one line of the machine's record, and never
 * to two sessions of a machine inside one pace.
 */

import { mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	type FlowPlaces,
	flowAtRest,
	flowWatch,
	LOOK_EVERY_MS,
	START_GRACE_MS,
} from "../../../extensions/standing-widget/flow.ts";
import { automatedText } from "../../../lib/internal/automated.ts";
import {
	isOwnFlowAsk,
	OWN_FLOW_ASK,
	type OwnFlowAsk,
} from "../../../lib/internal/session/own-flow-ask.ts";
import { PARK_ASK, type ParkAsk } from "../../../lib/internal/session/park.ts";
import { writeWhole } from "../../../lib/internal/write-whole.ts";
import {
	FLOW_REASON,
	PACE_MS,
	STRETCH_FIELD,
} from "../../../lib/mesh/own-flow.ts";
import { keepWill, wakeDue, willOf } from "../../../lib/mesh/own-wake.ts";
import {
	keepRemains,
	UNANSWERED_REASON,
	unansweredSaid,
} from "../../../lib/mesh/remains.ts";
import { addWaiting, waitingFile } from "../../../lib/mesh/waiting.ts";
import { seedQuest, useQuestsRoot } from "../../core/quest/support/quests.ts";

const SESSION = "the-session";
const QUEST = "QEST-20261215-ABC123";
const NOON = Date.parse("2026-12-16T12:00:00Z");
const HOUR = 60 * 60_000;

const questState = useQuestsRoot();
let base: string;
let places: FlowPlaces;
/** What the mesh answers of the session's flow, or nothing with no mesh. */
let mesh: Partial<OwnFlowAsk> | undefined;
/** The asker each ask named. */
let askers: (string | undefined)[];
/** The remains each ask named. */
let remains: unknown[];

const bus = {
	emit(channel: string, data: unknown) {
		if (channel !== OWN_FLOW_ASK || !isOwnFlowAsk(data)) return;
		askers.push(data.asker);
		if (data.remains !== undefined) remains.push(data.remains);
		if (mesh !== undefined) Object.assign(data, mesh);
	},
};

beforeEach(() => {
	base = mkdtempSync(join(tmpdir(), "flow-at-rest-"));
	mesh = { cell: "SKIFF1", web: ["HARBOR"] };
	askers = [];
	remains = [];
	places = {
		flow: join(base, "fallow"),
		readings: join(base, "readings"),
		ownChanges: join(base, "own-changes"),
		waiting: join(base, "waiting"),
		questOf: async () => QUEST,
		questsOf: async () => questState().questsRoot,
	};
});
afterEach(() => {
	rmSync(base, { recursive: true, force: true });
});

/** A branch whose newest entry was written `hours` before noon. */
const quietFor = (hours: number) => [
	{
		type: "message",
		timestamp: new Date(NOON - hours * HOUR).toISOString(),
		message: { role: "assistant", content: [{ type: "text", text: "done" }] },
	},
];

const look = (hours: number, waitingOn = false, now = NOON) =>
	flowAtRest(places, bus, {
		session: SESSION,
		entries: quietFor(hours),
		waitingOn,
		now,
	});

/** Every line the machine's fallow record holds. */
function recorded(): unknown[] {
	let files: string[];
	try {
		files = readdirSync(places.flow).filter((name) => name.endsWith(".jsonl"));
	} catch {
		// No folder yet: nothing was recorded.
		return [];
	}
	return files.flatMap((file) =>
		readFileSync(join(places.flow, file), "utf8")
			.split("\n")
			.filter((line) => line !== "")
			.map((line) => JSON.parse(line)),
	);
}

describe("a session's flow reading, at rest", () => {
	it("is said though a word put to a group at large came in since, and held by one put to its own address", async () => {
		seedQuest(questState(), "Calm Water", { id: QUEST });
		const heardBy = (to: string) =>
			flowAtRest(places, bus, {
				session: SESSION,
				entries: [
					...quietFor(26),
					{
						type: "custom_message",
						customType: "mesh",
						timestamp: new Date(NOON - HOUR / 2).toISOString(),
						details: {
							messages: [
								{ from: "HARBOR", to: [to], intent: "fyi", text: "x" },
							],
						},
					},
				],
				waitingOn: false,
				now: NOON,
			});

		const held = await heardBy("@ABC123");
		const told = await heardBy("#repo/harness");

		expect(held, "a word put to its hypha's address is flow").toBeUndefined();
		expect(told?.said).toContain("for 26 hours");
	});

	it("is said to a session quiet past a day with nothing holding it", async () => {
		seedQuest(questState(), "Calm Water", { id: QUEST });

		const told = await look(26);

		expect(told?.said).toContain(FLOW_REASON);
		expect(told?.said).toContain("for 26 hours");
		expect(told?.said).toContain("Cells live on its mission: HARBOR.");
		expect(recorded()).toEqual([
			{
				kind: "fallow",
				session: SESSION,
				cell: "SKIFF1",
				at: "2026-12-16T12:00:00.000Z",
				quiet_hours: 26,
				stretch_hours: 24,
				told: 0,
				web: 1,
				open: 0,
			},
		]);
	});

	it("is not said short of the stretch, and keeps no line", async () => {
		seedQuest(questState(), "Calm Water", { id: QUEST });

		expect(await look(23)).toBeUndefined();
		expect(recorded()).toEqual([]);
	});

	it("goes by the stretch the quest states", async () => {
		seedQuest(questState(), "Calm Water", {
			id: QUEST,
			_extra: { [STRETCH_FIELD]: 2 },
		});

		expect((await look(3))?.line).toMatchObject({ stretch_hours: 2 });
	});

	it.each<[string, Record<string, unknown> | undefined]>([
		["whose quest can't be read", undefined],
		[
			"whose README says its mission stands but states it not whole",
			{ purpose: "Keep the harbour's lights.", standing: "keeper" },
		],
	])("is never said to a cell %s", async (_what, extra) => {
		if (extra !== undefined) {
			seedQuest(questState(), "Calm Water", { id: QUEST, _extra: extra });
		}

		expect(await look(900)).toBeUndefined();
		expect(askers, "the mesh is asked nothing").toEqual([]);
	});

	it("weighs the doubled stretch before it counts the record or asks the mesh", async () => {
		seedQuest(questState(), "Calm Water", { id: QUEST });
		const toldOnce = [
			{
				type: "message",
				timestamp: new Date(NOON - 30 * HOUR).toISOString(),
				message: {
					role: "user",
					content: automatedText(FLOW_REASON, "Nothing has been written."),
				},
			},
		];

		const told = await flowAtRest(places, bus, {
			session: SESSION,
			entries: toldOnce,
			waitingOn: false,
			now: NOON,
		});

		expect(told).toBeUndefined();
		expect(askers, "the mesh is asked nothing").toEqual([]);
	});

	it("is never said to a cell whose mission stands by design", async () => {
		seedQuest(questState(), "Calm Water", {
			id: QUEST,
			_extra: {
				purpose: "Keep the harbour's lights.",
				standing: "keeper",
				"mission-by": "cell",
				"mission-at": "2026-12-01T00:00:00.000Z",
				"mission-changes": 0,
			},
		});

		expect(await look(900)).toBeUndefined();
	});

	it("names the cell its record gives as asker to the mesh", async () => {
		seedQuest(questState(), "Calm Water", {
			id: QUEST,
			_extra: { asker: "KESTRL" },
		});

		await look(26);

		expect(askers).toEqual(["KESTRL"]);
	});

	it("names the cell its node says started it, where its record names no cell", async () => {
		seedQuest(questState(), "Calm Water", { id: QUEST });
		places = { ...places, starter: async () => "OSPREY" };

		await look(26);

		expect(askers).toEqual(["OSPREY"]);
	});

	it.each<[string, () => void, boolean]>([
		[
			"a wait it names",
			() => {
				mesh = { ...mesh, waits: 1 };
			},
			false,
		],
		[
			"a question put to it",
			() => {
				mesh = { ...mesh, questions: 1 };
			},
			false,
		],
		[
			"a question of its own",
			() => {
				mesh = { ...mesh, asked: 1 };
			},
			false,
		],
		[
			"a row waiting on the person",
			() =>
				addWaiting(places.waiting, {
					id: "sign-in",
					title: "Sign in to the ferry's portal",
					why: "only they hold the account",
					minutes: 1,
					window: null,
					quest: QUEST,
					ready: true,
					doneWhen: { by: "person" },
				}),
			false,
		],
		[
			"rows that are there and can't be read",
			() => writeWhole(waitingFile(places.waiting, QUEST), "{ torn"),
			false,
		],
		["what its strip says it waits on", () => {}, true],
	])("is not said to a session held by %s", async (_what, hold, waitingOn) => {
		seedQuest(questState(), "Calm Water", { id: QUEST });
		hold();

		expect(await look(26, waitingOn)).toBeUndefined();
		expect(recorded()).toEqual([]);
	});

	it("is not said to a paused session, nor where no mesh names its cell", async () => {
		seedQuest(questState(), "Calm Water", { id: QUEST });
		mesh = { ...mesh, paused: true };
		expect(await look(26)).toBeUndefined();
		mesh = undefined;
		expect(await look(26)).toBeUndefined();
	});

	it("is never said to a session on no quest, which is on no mission", async () => {
		places = { ...places, questOf: async () => undefined };
		mesh = { cell: "SKIFF1", web: [] };

		expect(await look(900)).toBeUndefined();
		expect(recorded()).toEqual([]);
	});

	it("is said to one session of a machine inside a pace, and to the next after it", async () => {
		seedQuest(questState(), "Calm Water", { id: QUEST });

		expect(await look(26)).toBeDefined();
		expect(await look(26)).toBeUndefined();
		expect(await look(26, false, NOON + PACE_MS)).toBeDefined();
		expect(recorded()).toHaveLength(2);
	});
});

describe("a sign from a session's web", () => {
	const ABOVE = "QEST-20261021-5GV2AH";

	it("has it told after an hour's quiet where the hypha above it is sealed", async () => {
		seedQuest(questState(), "Harbour", { id: ABOVE, status: "concluded" });
		seedQuest(questState(), "Calm Water", { id: QUEST, parent: ABOVE });

		const told = await look(2);

		expect(told?.said).toContain(
			"The hypha above its own, 5GV2AH, is sealed: the work it branched from has ended.",
		);
		expect(told?.line).toMatchObject({
			quiet_hours: 2,
			stretch_hours: 1,
			signs: ["moved-on"],
		});
	});

	it("has it told after an hour's quiet where the cell its record names as asker has ended", async () => {
		seedQuest(questState(), "Calm Water", {
			id: QUEST,
			_extra: { asker: "KESTRL" },
		});
		mesh = { ...mesh, askerEnded: true };

		const told = await look(2);

		expect(told?.said).toContain(
			"The cell its record names as asker, KESTRL, has ended.",
		);
		expect(told?.line).toMatchObject({ signs: ["asker-ended"] });
	});

	it("says a twin on its own hypha, which cuts no stretch", async () => {
		seedQuest(questState(), "Calm Water", { id: QUEST });
		mesh = { ...mesh, twins: ["OSPREY"] };

		const soon = await look(2);
		const told = await look(26);

		expect(soon).toBeUndefined();
		expect(told?.said).toContain(
			"Another cell is live on its own hypha: OSPREY.",
		);
		expect(told?.line).toMatchObject({ stretch_hours: 24, signs: ["twin"] });
	});

	it("is still held by what holds the session, and says nothing inside the hour", async () => {
		seedQuest(questState(), "Harbour", { id: ABOVE, status: "retired" });
		seedQuest(questState(), "Calm Water", { id: QUEST, parent: ABOVE });

		const inside = await look(0.5);
		mesh = { ...mesh, waits: 1 };
		const held = await look(2);

		expect([inside, held]).toEqual([undefined, undefined]);
		expect(recorded()).toEqual([]);
	});

	it("asks the mesh nothing short of its stretch where its record names no cell as asker", async () => {
		seedQuest(questState(), "Calm Water", { id: QUEST });

		expect(await look(2)).toBeUndefined();
		expect(askers, "the mesh is asked nothing").toEqual([]);
	});
});

describe("remains a session put that went unanswered", () => {
	const PUT = NOON - 2 * HOUR - 60_000;
	const KEPT = {
		id: "1797400000000-abcd1234",
		to: ["HARBOR", "KESTRL"],
		at: new Date(PUT).toISOString(),
		by: "web" as const,
		said: "REMAINS OF A CELL ENDING UNFINISHED. SKIFF1 means to end.",
	};

	it("are said to it once two hours have passed, whatever its stretch, and kept as a line", async () => {
		seedQuest(questState(), "Calm Water", { id: QUEST });
		keepRemains(places.flow, SESSION, KEPT);

		const told = await look(2);

		expect(told?.said).toContain(UNANSWERED_REASON);
		expect(told?.said).toContain("HARBOR, KESTRL");
		expect(recorded()).toEqual([
			{
				kind: "unanswered",
				session: SESSION,
				cell: "SKIFF1",
				at: "2026-12-16T12:00:00.000Z",
				remains: KEPT.id,
			},
		]);
	});

	it("are said to it though its strip says what it waits on, since it waits on their answer", async () => {
		seedQuest(questState(), "Calm Water", { id: QUEST });
		keepRemains(places.flow, SESSION, KEPT);

		const told = await look(2, true);

		expect(told?.said).toContain(UNANSWERED_REASON);
	});

	it("are not said where the mesh holds an answer from a cell they were put to", async () => {
		seedQuest(questState(), "Calm Water", { id: QUEST });
		keepRemains(places.flow, SESSION, KEPT);
		mesh = { ...mesh, taken: "HARBOR" };

		expect(await look(2)).toBeUndefined();
		expect(remains, "the mesh was asked of these remains").toEqual([
			{ id: KEPT.id, to: KEPT.to },
		]);
		expect(recorded()).toEqual([]);
	});

	it("are not said again once it was told, nor before two hours, nor of a need", async () => {
		seedQuest(questState(), "Calm Water", { id: QUEST });
		keepRemains(places.flow, SESSION, KEPT);
		const told = {
			type: "message",
			timestamp: new Date(NOON - HOUR).toISOString(),
			message: { role: "user", content: unansweredSaid(KEPT) },
		};

		const again = await flowAtRest(places, bus, {
			session: SESSION,
			entries: [told],
			waitingOn: false,
			now: NOON,
		});
		keepRemains(places.flow, SESSION, {
			...KEPT,
			at: new Date(NOON - 2 * HOUR + 60_000).toISOString(),
		});
		const early = await look(1);
		keepRemains(places.flow, SESSION, { ...KEPT, by: "need" });
		const ofANeed = await look(2);

		expect([again, early, ofANeed]).toEqual([undefined, undefined, undefined]);
		expect(recorded()).toEqual([]);
	});
});

describe("a session's look at its flow", () => {
	type Handler = (event: unknown, ctx: unknown) => unknown;

	/** A session with the watch on, quiet `hours` at noon. */
	function watched(hours: number, over: Record<string, unknown> = {}) {
		const handlers = new Map<string, Handler>();
		const heard = new Map<string, (data: unknown) => void>();
		const said: string[] = [];
		const pi = {
			events: {
				...bus,
				on: (channel: string, handler: (data: unknown) => void) => {
					heard.set(channel, handler);
					return () => {};
				},
			},
			on: (event: string, handler: Handler) => handlers.set(event, handler),
			sendUserMessage: (text: string) => said.push(text),
		};
		const ctx = {
			hasUI: true,
			isIdle: () => true,
			hasPendingMessages: () => false,
			ui: { getEditorText: () => "" },
			sessionManager: {
				getSessionId: () => SESSION,
				getBranch: () => quietFor(hours),
			},
			...over,
		};
		let strip = false;
		flowWatch(
			pi as unknown as ExtensionAPI,
			places,
			() => strip,
			LOOK_EVERY_MS,
			places.flow,
		);
		return {
			said,
			start: () => handlers.get("session_start")?.({ reason: "startup" }, ctx),
			shutdown: () => handlers.get("session_shutdown")?.({}, ctx),
			/** Why its park is refused, asked as its idle clock asks. */
			parkRefused: (over: Partial<ParkAsk> = {}): string[] => {
				const ask = { session: SESSION, refusals: [], ...over };
				heard.get(PARK_ASK)?.(ask);
				return ask.refusals;
			},
			waitsInStrip: () => {
				strip = true;
			},
		};
	}

	beforeEach(() => {
		vi.useFakeTimers();
		vi.setSystemTime(NOON);
		seedQuest(questState(), "Calm Water", { id: QUEST });
	});
	afterEach(() => {
		vi.useRealTimers();
	});

	/** To the first look past the half hour after its pi began. */
	const PAST_GRACE = START_GRACE_MS;

	it("says the reading as a turn of the session's own, once a look finds it starving", async () => {
		const session = watched(26);
		session.start();

		await vi.advanceTimersByTimeAsync(PAST_GRACE);

		expect(session.said).toHaveLength(1);
		expect(session.said[0]).toContain(FLOW_REASON);
	});

	it("says nothing in the half hour after its pi began, as a window just reopened", async () => {
		const session = watched(26);
		session.start();

		await vi.advanceTimersByTimeAsync(START_GRACE_MS - 1);

		expect(session.said).toEqual([]);
		expect(recorded()).toEqual([]);
	});

	it("says it at the first look where its pi began by starting itself again, which nobody reopened", async () => {
		const again = {
			type: "custom",
			customType: "reload-restarting",
			data: { at: new Date(NOON - 60_000).toISOString() },
		};
		const session = watched(26, {
			sessionManager: {
				getSessionId: () => SESSION,
				getBranch: () => [...quietFor(26), again],
			},
		});
		session.start();

		await vi.advanceTimersByTimeAsync(LOOK_EVERY_MS);

		expect(session.said).toHaveLength(1);
	});

	/** Have a look beside it wake the session at the time it named. */
	function wokenAtItsTime(): void {
		keepWill(places.flow, {
			session: SESSION,
			cell: "SKIFF1",
			since: NOON - 26 * HOUR,
			wakes_at: new Date(NOON - HOUR).toISOString(),
		});
		const parkedAt = new Date(NOON - 20 * HOUR).toISOString();
		const line = wakeDue(places.flow, NOON, {
			parked: () => ({ parkedAt, wake: "/run/wake" }),
			wake: () => true,
		});
		expect(line?.session, "woken").toBe(SESSION);
	}

	it("says it at the first look where its pi was woken at the time it named", async () => {
		wokenAtItsTime();
		const session = watched(26);
		session.start();

		await vi.advanceTimersByTimeAsync(LOOK_EVERY_MS);

		expect(session.said).toHaveLength(1);
		expect(recorded().map((line) => (line as { kind: string }).kind)).toEqual([
			"wake",
			"fallow",
		]);
	});

	it("says at its first look how late its wake comes where a boot passed over its time", async () => {
		// The boot ended its park, so no look woke it at its time: its
		// first start after, as restore's, is that wake.
		const due = new Date(NOON - HOUR).toISOString();
		keepWill(places.flow, {
			session: SESSION,
			cell: "SKIFF1",
			since: NOON - 26 * HOUR,
			wakes_at: due,
			boot: "a-boot-before-this-one",
		});
		const session = watched(26);
		session.start();

		await vi.advanceTimersByTimeAsync(LOOK_EVERY_MS);

		expect(session.said).toHaveLength(1);
		expect(session.said[0]).toContain(FLOW_REASON);
		expect(session.said[0]).toContain(
			`This reading was due at ${due}, the time this session named as it parked, and comes 1 hour late: the machine stopped before then`,
		);
		expect(willOf(places.flow, SESSION), "made once").toBeUndefined();
	});

	/** What a woken session's log gains as the mesh has it read the news that waited. */
	const newsRead = (minutes: number) => {
		const timestamp = new Date(NOON + minutes * 60_000).toISOString();
		const news = { from: "HARBOR", to: ["#repo/ferries"], text: "landed" };
		return [
			{
				type: "custom_message",
				customType: "mesh",
				timestamp,
				details: { messages: [news] },
			},
			{ type: "custom_message", customType: "mesh", timestamp },
			{
				type: "message",
				timestamp,
				message: { role: "assistant", content: [{ type: "text", text: "." }] },
			},
		];
	};

	it("says it though the wake had it read the news that waited, which is no flow", async () => {
		wokenAtItsTime();
		const session = watched(26, {
			sessionManager: {
				getSessionId: () => SESSION,
				getBranch: () => [...quietFor(26), ...newsRead(1)],
			},
		});
		session.start();

		await vi.advanceTimersByTimeAsync(LOOK_EVERY_MS);

		expect(session.said).toHaveLength(1);
	});

	it("says nothing where a line was written to it since the wake", async () => {
		wokenAtItsTime();
		const line = {
			type: "message",
			timestamp: new Date(NOON + 60_000).toISOString(),
			message: { role: "user", content: "carry on with the quay" },
		};
		const session = watched(26, {
			sessionManager: {
				getSessionId: () => SESSION,
				getBranch: () => [...quietFor(26), ...newsRead(1), line],
			},
		});
		session.start();

		await vi.advanceTimersByTimeAsync(LOOK_EVERY_MS);

		expect(session.said).toEqual([]);
	});

	it("is not parked again before that look has read its flow", async () => {
		wokenAtItsTime();
		const session = watched(26);
		session.start();

		expect(session.parkRefused()).toEqual([
			"it was woken at the time it named and has not read its flow yet",
		]);
		expect(session.parkRefused({ restart: true }), "a restart").toEqual([]);
		expect(session.parkRefused({ session: "another" }), "another's").toEqual(
			[],
		);
		await vi.advanceTimersByTimeAsync(LOOK_EVERY_MS);

		expect(session.parkRefused(), "once it looked").toEqual([]);
	});

	it("is parked as ever where nothing woke it at a time it named", () => {
		const session = watched(26);
		session.start();

		expect(session.parkRefused()).toEqual([]);
	});

	it.each<[string, Record<string, unknown>]>([
		["in the middle of a run", { isIdle: () => false }],
		["with a message waiting", { hasPendingMessages: () => true }],
		["with words typed in it", { ui: { getEditorText: () => "wait" } }],
		["nobody can read", { hasUI: false }],
	])("says nothing to a session %s", async (_what, over) => {
		const session = watched(26, over);
		session.start();

		await vi.advanceTimersByTimeAsync(PAST_GRACE);

		expect(session.said).toEqual([]);
		expect(recorded()).toEqual([]);
	});

	it("says nothing to a session whose strip says what it waits on", async () => {
		const session = watched(26);
		session.start();
		session.waitsInStrip();

		await vi.advanceTimersByTimeAsync(PAST_GRACE);

		expect(session.said).toEqual([]);
	});

	it("looks no more once the session has shut down", async () => {
		const session = watched(26);
		session.start();
		session.shutdown();

		await vi.advanceTimersByTimeAsync(PAST_GRACE * 2);

		expect(session.said).toEqual([]);
	});
});
