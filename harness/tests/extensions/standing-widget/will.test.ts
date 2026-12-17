/**
 * The will a session keeps as it parks: the time its quiet will have
 * run the stretch its mission sets, named only where nothing holds it,
 * and carried out by the look of a session awake beside it.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	type FlowPlaces,
	LOOK_EVERY_MS,
} from "../../../extensions/standing-widget/flow.ts";
import {
	willAtPark,
	willWatch,
} from "../../../extensions/standing-widget/will.ts";
import { automatedText } from "../../../lib/internal/automated.ts";
import {
	isOwnFlowAsk,
	OWN_FLOW_ASK,
	type OwnFlowAsk,
} from "../../../lib/internal/session/own-flow-ask.ts";
import { PARK_ASK, PARKING } from "../../../lib/internal/session/park.ts";
import { FLOW_REASON, STRETCH_FIELD } from "../../../lib/mesh/own-flow.ts";
import {
	ITS_TIME,
	keepWill,
	type ParkDoor,
	willOf,
} from "../../../lib/mesh/own-wake.ts";
import {
	keepRemains,
	UNTAKEN_AFTER_MS,
	unansweredSaid,
} from "../../../lib/mesh/remains.ts";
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

const bus = {
	emit(channel: string, data: unknown) {
		if (channel !== OWN_FLOW_ASK || !isOwnFlowAsk(data)) return;
		if (mesh !== undefined) Object.assign(data, mesh);
	},
};

beforeEach(() => {
	base = mkdtempSync(join(tmpdir(), "will-at-park-"));
	mesh = { cell: "SKIFF1", web: ["HARBOR"] };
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

/** An entry of a session's own, written `hours` before noon. */
const wrote = (hours: number, text = "done") => ({
	type: "message",
	timestamp: new Date(NOON - hours * HOUR).toISOString(),
	message: { role: "assistant", content: [{ type: "text", text }] },
});

/** A flow reading the harness said to it `hours` before noon. */
const toldAt = (hours: number) => ({
	type: "message",
	timestamp: new Date(NOON - hours * HOUR).toISOString(),
	message: {
		role: "user",
		content: automatedText(FLOW_REASON, "Nothing flows."),
	},
});

/** The will the session would keep, parking at noon on `entries`. */
const parking = (
	entries: unknown[],
	over: { waitingOn?: boolean; quest?: string } = {},
) =>
	willAtPark(places, bus, {
		session: SESSION,
		entries,
		waitingOn: over.waitingOn ?? false,
		now: NOON,
		mission: {
			quest: "quest" in over ? over.quest : QUEST,
			quests: questState().questsRoot,
		},
	});

/** The time `hours` after noon, as a will says it. */
const hence = (hours: number) => new Date(NOON + hours * HOUR).toISOString();

describe("the will a session keeps as it parks", () => {
	it("names the time its quiet will have run its mission's stretch", () => {
		seedQuest(questState(), "Calm Water", { id: QUEST });

		expect(parking([wrote(2)])).toEqual({
			session: SESSION,
			cell: "SKIFF1",
			since: NOON - 2 * HOUR,
			wakes_at: hence(22),
		});
	});

	it("goes by the stretch its hypha states, doubled for each telling since", () => {
		seedQuest(questState(), "Calm Water", {
			id: QUEST,
			_extra: { [STRETCH_FIELD]: 3 },
		});

		expect(parking([wrote(2)])?.wakes_at).toBe(hence(1));
		expect(parking([wrote(4), toldAt(1)])?.wakes_at).toBe(hence(5));
	});

	it("names an hour's quiet where the cell its record names as asker has ended", () => {
		seedQuest(questState(), "Calm Water", {
			id: QUEST,
			_extra: { asker: "KESTRL" },
		});
		mesh = { ...mesh, askerEnded: true };

		expect(parking([wrote(0.5)])?.wakes_at).toBe(hence(0.5));
	});

	it.each<[string, () => { waitingOn?: boolean; quest?: string } | undefined]>([
		["its strip says what it waits on", () => ({ waitingOn: true })],
		[
			"a row of its hypha waits on the person",
			() => {
				addWaiting(places.waiting, {
					id: "sign-in",
					title: "Sign in to the ferry's portal",
					why: "only they hold the account",
					minutes: 1,
					window: null,
					quest: QUEST,
					ready: true,
					doneWhen: { by: "person" },
				});
				return undefined;
			},
		],
		[
			"a question put to it stands unanswered",
			() => {
				mesh = { ...mesh, questions: 1 };
				return undefined;
			},
		],
		[
			"it names a wait on the mesh",
			() => {
				mesh = { ...mesh, waits: 1 };
				return undefined;
			},
		],
		[
			"it is paused",
			() => {
				mesh = { ...mesh, paused: true };
				return undefined;
			},
		],
		[
			"no mesh names its cell",
			() => {
				mesh = undefined;
				return undefined;
			},
		],
		["it is on no hypha", () => ({ quest: undefined })],
	])("names no time where %s", (_why, arrange) => {
		seedQuest(questState(), "Calm Water", { id: QUEST });

		expect(parking([wrote(2)], arrange() ?? {})).toBeUndefined();
	});

	it("names no time for a mission that stands by design, or a log that holds no flow", () => {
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
		expect(parking([wrote(2)]), "stands").toBeUndefined();
		expect(parking([]), "no flow").toBeUndefined();
	});

	it("names two hours after it put its remains, while no answer came and it was not told", () => {
		seedQuest(questState(), "Calm Water", { id: QUEST });
		const put = new Date(NOON - HOUR).toISOString();
		const kept = {
			id: "m1",
			to: ["HARBOR"],
			at: put,
			by: "web" as const,
			said: "x",
		};
		keepRemains(places.flow, SESSION, kept);

		expect(parking([wrote(1)], { waitingOn: true })).toEqual({
			session: SESSION,
			cell: "SKIFF1",
			since: NOON - HOUR,
			wakes_at: new Date(NOON - HOUR + UNTAKEN_AFTER_MS).toISOString(),
		});
		const told = {
			type: "message",
			timestamp: new Date(NOON - HOUR / 2).toISOString(),
			message: { role: "user", content: unansweredSaid(kept) },
		};
		expect(
			parking([wrote(1), told], { waitingOn: true }),
			"told",
		).toBeUndefined();
	});
});

describe("a session's watch over its will", () => {
	type Handler = (event: unknown, ctx: unknown) => unknown;

	/**
	 * A session with the watch on, whose own last entry is two hours
	 * old, on a worker machine unless `byNode` says its node asks nothing.
	 */
	function watched(
		door: ParkDoor,
		over: Record<string, unknown> = {},
		byNode = true,
	) {
		const handlers = new Map<string, Handler>();
		const heard = new Map<string, (data: unknown) => void>();
		const pi = {
			events: {
				...bus,
				on: (channel: string, handler: (data: unknown) => void) => {
					heard.set(channel, handler);
					return () => {};
				},
			},
			on: (event: string, handler: Handler) => handlers.set(event, handler),
		};
		const ctx = {
			hasUI: true,
			sessionManager: {
				getSessionId: () => SESSION,
				getBranch: () => [wrote(2)],
			},
			...over,
		};
		willWatch(
			pi as unknown as ExtensionAPI,
			places,
			() => false,
			LOOK_EVERY_MS,
			places.flow,
			door,
			() => byNode,
		);
		return {
			start: () => handlers.get("session_start")?.({ reason: "startup" }, ctx),
			// Pi hands each event a context made afresh for it.
			runEnds: () => handlers.get("agent_end")?.({ messages: [] }, { ...ctx }),
			parks: (session = SESSION) =>
				heard.get(PARKING)?.({ session, addresses: [] }),
			asked: (over: Record<string, unknown> = {}) =>
				heard.get(PARK_ASK)?.({ session: SESSION, refusals: [], ...over }),
		};
	}

	const nobody: ParkDoor = { parked: () => undefined, wake: () => false };

	beforeEach(() => {
		vi.useFakeTimers();
		vi.setSystemTime(NOON);
		seedQuest(questState(), "Calm Water", { id: QUEST });
	});
	afterEach(() => {
		vi.useRealTimers();
	});

	it("keeps the will as the session parks, and lets it go once it starts", async () => {
		const session = watched(nobody);
		session.start();
		await vi.advanceTimersByTimeAsync(0);

		session.parks();

		expect(willOf(places.flow, SESSION)?.wakes_at).toBe(hence(22));
		session.start();
		expect(
			willOf(places.flow, SESSION),
			"awake, it names no time",
		).toBeUndefined();
	});

	// On a worker machine the node is asked to mark the hold before the
	// park is said, and takes the time with that ask: a will kept only
	// as the park is said would reach it one park late.
	it("keeps the will as the session is asked whether it may park, before its node is", async () => {
		const session = watched(nobody);
		session.start();
		await vi.advanceTimersByTimeAsync(0);

		session.asked();

		expect(willOf(places.flow, SESSION)?.wakes_at).toBe(hence(22));
	});

	// Off a worker machine nothing takes the time before the park is
	// said, and a session due to park that something holds is asked
	// every minute: on 17 December the session at the launcher's top,
	// held there for good, read 3,380 hyphae a minute to name a time
	// nobody took.
	it("names no time at an ask where no node takes it, only as the park is said", async () => {
		const session = watched(nobody, {}, false);
		session.start();
		await vi.advanceTimersByTimeAsync(0);

		session.asked();
		expect(willOf(places.flow, SESSION), "at the ask").toBeUndefined();

		session.parks();
		expect(willOf(places.flow, SESSION)?.wakes_at).toBe(hence(22));
	});

	// A refused ask parks nothing, so its node is never asked.
	it("names no time at an ask already refused", async () => {
		const session = watched(nobody);
		session.start();
		await vi.advanceTimersByTimeAsync(0);

		session.asked({ refusals: ["it stands at the launcher's top"] });

		expect(willOf(places.flow, SESSION)).toBeUndefined();
	});

	// A cell a sprout starts is on no hypha as it starts and takes one
	// up in its first run: unlearnt, it would park naming no time and
	// rest until a word woke it.
	it("names a time for a session that took up its hypha after it started", async () => {
		let quest: string | undefined;
		places = { ...places, questOf: async () => quest };
		const session = watched(nobody);
		session.start();
		await vi.advanceTimersByTimeAsync(0);
		session.parks();
		expect(willOf(places.flow, SESSION), "on no hypha yet").toBeUndefined();

		quest = QUEST;
		session.runEnds();
		await vi.advanceTimersByTimeAsync(0);
		session.parks();

		expect(willOf(places.flow, SESSION)?.wakes_at).toBe(hence(22));
	});

	it.each([
		["a start made again", { restart: true }],
		["a run that goes on", { goesOn: true }],
		["a check that parks nothing", { check: true }],
		["another session", { session: "another-session" }],
	])("keeps none as %s is asked of", async (_what, over) => {
		const session = watched(nobody);
		session.start();
		await vi.advanceTimersByTimeAsync(0);

		session.asked(over);

		expect(willOf(places.flow, SESSION)).toBeUndefined();
	});

	it("lets go a will kept at an earlier ask once it would name no time", async () => {
		let flows = true;
		const session = watched(nobody, {
			sessionManager: {
				getSessionId: () => SESSION,
				getBranch: () => (flows ? [wrote(2)] : []),
			},
		});
		session.start();
		await vi.advanceTimersByTimeAsync(0);
		session.asked();
		expect(willOf(places.flow, SESSION), "kept at the first ask").toBeDefined();

		flows = false;
		session.asked();
		expect(willOf(places.flow, SESSION), "none at the next").toBeUndefined();

		flows = true;
		session.asked();
		flows = false;
		session.parks();
		expect(willOf(places.flow, SESSION), "nor as it parks").toBeUndefined();
	});

	it("keeps no will as another session parks, or for one nobody can read", async () => {
		const session = watched(nobody);
		session.start();
		await vi.advanceTimersByTimeAsync(0);
		session.parks("another-session");
		expect(willOf(places.flow, "another-session")).toBeUndefined();

		const unread = watched(nobody, { hasUI: false });
		unread.start();
		await vi.advanceTimersByTimeAsync(0);
		unread.parks();
		expect(willOf(places.flow, SESSION)).toBeUndefined();
	});

	it("has its look wake a session parked beside it whose time has come", async () => {
		const asked: [string, string][] = [];
		const beside = "a-session-beside";
		keepWill(places.flow, {
			session: beside,
			cell: "TERN22",
			since: NOON - 25 * HOUR,
			wakes_at: hence(-1),
		});
		const session = watched({
			parked: (one) =>
				one === beside
					? { parkedAt: hence(-20), wake: "/run/wake" }
					: undefined,
			wake: (one, why) => {
				asked.push([one, why]);
				return true;
			},
		});
		session.start();

		await vi.advanceTimersByTimeAsync(LOOK_EVERY_MS);

		expect(asked).toEqual([[beside, ITS_TIME]]);
	});
});
