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
	PACE_MS,
	takeTurn,
} from "../../../extensions/standing-widget/flow.ts";
import {
	isOwnFlowAsk,
	OWN_FLOW_ASK,
	type OwnFlowAsk,
} from "../../../lib/internal/session/own-flow-ask.ts";
import { FLOW_REASON, STRETCH_FIELD } from "../../../lib/mesh/own-flow.ts";
import { addWaiting } from "../../../lib/mesh/waiting.ts";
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

const bus = {
	emit(channel: string, data: unknown) {
		if (channel !== OWN_FLOW_ASK || !isOwnFlowAsk(data)) return;
		askers.push(data.asker);
		if (mesh !== undefined) Object.assign(data, mesh);
	},
};

beforeEach(() => {
	base = mkdtempSync(join(tmpdir(), "flow-at-rest-"));
	mesh = { cell: "SKIFF1", web: ["HARBOR"] };
	askers = [];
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

		expect((await look(3))?.line.stretch_hours).toBe(2);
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
					id: "a",
					title: "Press the button",
					why: "only a hand can",
					minutes: 1,
					window: null,
					quest: QUEST,
					ready: true,
					doneWhen: { by: "person" },
				}),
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

	it("is said to a session on no quest, by a day's stretch", async () => {
		places = { ...places, questOf: async () => undefined };
		mesh = { cell: "SKIFF1", web: [] };

		const told = await look(25);

		expect(told?.said).toContain("No cell is live on its mission.");
	});

	it("is said to one session of a machine inside a pace, and to the next after it", async () => {
		seedQuest(questState(), "Calm Water", { id: QUEST });

		expect(await look(26)).toBeDefined();
		expect(await look(26)).toBeUndefined();
		expect(await look(26, false, NOON + PACE_MS)).toBeDefined();
		expect(recorded()).toHaveLength(2);
	});
});

describe("a session's look at its flow", () => {
	type Handler = (event: unknown, ctx: unknown) => unknown;

	/** A session with the watch on, quiet `hours` at noon. */
	function watched(hours: number, over: Record<string, unknown> = {}) {
		const handlers = new Map<string, Handler>();
		const said: string[] = [];
		const pi = {
			events: { ...bus, on: () => () => {} },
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

	it("says the reading as a turn of the session's own, once a look finds it starving", async () => {
		const session = watched(26);
		session.start();

		await vi.advanceTimersByTimeAsync(LOOK_EVERY_MS);

		expect(session.said).toHaveLength(1);
		expect(session.said[0]).toContain(FLOW_REASON);
	});

	it.each<[string, Record<string, unknown>]>([
		["in the middle of a run", { isIdle: () => false }],
		["with a message waiting", { hasPendingMessages: () => true }],
		["with words typed in it", { ui: { getEditorText: () => "wait" } }],
		["nobody can read", { hasUI: false }],
	])("says nothing to a session %s", async (_what, over) => {
		const session = watched(26, over);
		session.start();

		await vi.advanceTimersByTimeAsync(LOOK_EVERY_MS);

		expect(session.said).toEqual([]);
		expect(recorded()).toEqual([]);
	});

	it("says nothing to a session whose strip says what it waits on", async () => {
		const session = watched(26);
		session.start();
		session.waitsInStrip();

		await vi.advanceTimersByTimeAsync(LOOK_EVERY_MS);

		expect(session.said).toEqual([]);
	});

	it("looks no more once the session has shut down", async () => {
		const session = watched(26);
		session.start();
		session.shutdown();

		await vi.advanceTimersByTimeAsync(LOOK_EVERY_MS * 3);

		expect(session.said).toEqual([]);
	});
});

describe("a machine's pace of tellings", () => {
	it("gives one turn a pace, and clears the turns before it", () => {
		const dir = join(base, "pace");

		expect(takeTurn(dir, NOON), "the first to ask has the turn").toBe(true);
		expect(takeTurn(dir, NOON + 1), "none inside the pace has one").toBe(false);
		expect(takeTurn(dir, NOON + PACE_MS), "the next pace gives one").toBe(true);
		expect(readdirSync(dir)).toHaveLength(1);
	});

	it("gives no turn where the folder can't be written", () => {
		expect(
			takeTurn("/dev/null/nowhere", NOON),
			"a folder that can't be made gives no turn",
		).toBe(false);
	});
});
