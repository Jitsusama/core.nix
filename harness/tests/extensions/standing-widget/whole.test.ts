/**
 * What the strip says by itself of the whole of a session's hypha: how
 * far its landings came against the person's machines, and what its
 * record holds open, each said only where it is known.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { LandingPlaces } from "../../../extensions/standing-widget/reading.ts";
import {
	openSaid,
	reachSaid,
	WHOLE_EVERY_MS,
	wholeFor,
	wholeWatch,
} from "../../../extensions/standing-widget/whole.ts";
import type { BuiltFrom } from "../../../lib/mesh/built-from.ts";
import { keepProposed } from "../../../lib/mesh/looks/own-changes.ts";
import { keepStands, ownChanges } from "../../../lib/mesh/looks/own-landed.ts";
import { keepOfCommit } from "../../../lib/mesh/looks/trunk-held.ts";
import { addWaiting } from "../../../lib/mesh/waiting.ts";
import {
	seedDocument,
	seedQuest,
	useQuestsRoot,
} from "../../core/quest/support/quests.ts";

const QUEST = "QEST-20261217-WHOLE1";
const PLAN = "PLAN-20261217-WHOLE1";
const NOON = Date.parse("2026-12-18T12:00:00Z");
const HOUR = 60 * 60_000;
const WIDGETS = "github.com/acme/widgets";
const OSPREY = "2".repeat(40);

const questState = useQuestsRoot();
let base: string;
/** The quest the session is on, as the workflow's record would say. */
let on: string | undefined;
/** The builds the node says the person's machines run. */
let built: BuiltFrom[];

beforeEach(() => {
	base = mkdtempSync(join(tmpdir(), "strip-whole-"));
	on = QUEST;
	built = [];
});
afterEach(() => rmSync(base, { recursive: true, force: true }));

/** Where the whole is read from, a host that answers nothing behind it. */
const places = (): LandingPlaces => ({
	readings: join(base, "readings"),
	ownChanges: join(base, "own-changes"),
	waiting: join(base, "waiting"),
	trunkHeld: join(base, "trunk-held"),
	built: async () => built,
	gh: async () => "",
	questOf: async () => on,
	questsOf: async () => questState().questsRoot,
});

/** The hypha's one change, merged to trunk an hour before noon. */
function mergedAnHourAgo(): void {
	const url = "https://github.com/acme/widgets/pull/7";
	keepProposed(places().ownChanges, QUEST, [url]);
	const [change] = ownChanges(places().ownChanges, QUEST);
	if (change === undefined) throw new Error("the change was not kept");
	const mergedAt = NOON - HOUR;
	keepStands(change, {
		state: "merged",
		onTrunk: true,
		mergedAt,
		readAt: NOON,
	});
}

/** Osprey runs the build `commit`, which holds the trunk as it was `ago` before noon. */
function ospreyBuilt(ago: number, commit = OSPREY): void {
	keepOfCommit(places().trunkHeld, commit, WIDGETS, NOON - ago, NOON);
	built = [{ machine: "osprey", commit, since: NOON }];
}

describe("how far a hypha's landings came, in the count's words", () => {
	it("says how many are not on a machine of the person's yet, before all else", () => {
		expect(reachSaid({ reached: 3, mergedOnly: 2, unknown: 1 })).toBe(
			"2 not on your machines yet",
		);
	});

	it("says those on trunk are on them once every one is", () => {
		expect(reachSaid({ reached: 1, mergedOnly: 0, unknown: 0 })).toBe(
			"on your machines",
		);
		expect(reachSaid({ reached: 4, mergedOnly: 0, unknown: 0 })).toBe(
			"all on your machines",
		);
	});

	it("says only how many are known there while another is not known", () => {
		expect(reachSaid({ reached: 2, mergedOnly: 0, unknown: 1 })).toBe(
			"2 on your machines",
		);
	});

	it("says nothing of landings no build can be held against", () => {
		expect(reachSaid({ reached: 0, mergedOnly: 0, unknown: 3 })).toBe(
			undefined,
		);
	});
});

describe("what a hypha's record holds open, in the Open row's words", () => {
	const none = { planUnchecked: 0, liveChildren: 0, changes: 0, waiting: 0 };

	it("names the plan's items left, the hyphae under it and what waits on the person", () => {
		expect(
			openSaid({ planUnchecked: 3, liveChildren: 2, changes: 4, waiting: 1 }),
		).toBe("3 plan items, 2 hyphae under it, 1 waiting on you");
	});

	it("says one of a kind in the singular", () => {
		expect(openSaid({ ...none, planUnchecked: 1, liveChildren: 1 })).toBe(
			"1 plan item, 1 hypha under it",
		);
	});

	it("leaves its open changes to the count, and says nothing where only they are open", () => {
		expect(openSaid({ ...none, changes: 2 })).toBe(undefined);
	});

	it("leaves out a kind that could not be read", () => {
		expect(openSaid({ ...none, planUnchecked: undefined, waiting: 2 })).toBe(
			"2 waiting on you",
		);
	});
});

describe("the whole of the hypha a session is on", () => {
	it("is nothing for a session on no hypha", async () => {
		on = undefined;

		expect(await wholeFor("the-session", places(), NOON)).toBe(undefined);
	});

	it("says nothing of a hypha with nothing open and no landing", async () => {
		seedQuest(questState(), "Still Pond", { id: QUEST });

		expect(await wholeFor("the-session", places(), NOON)).toEqual({});
	});

	it("says what its plan, the hyphae under it and the person's list hold open", async () => {
		const dir = seedQuest(questState(), "Still Pond", {
			id: QUEST,
			primaryPlanId: PLAN,
		});
		seedDocument(dir, { id: PLAN }, "\n- [x] dig\n- [ ] line\n- [ ] fill\n");
		seedQuest(questState(), "The Inlet", {
			id: "QEST-20261217-INLET2",
			parent: QUEST,
		});
		addWaiting(places().waiting, {
			quest: QUEST,
			id: "tap",
			title: "Open the tap",
			why: "the valve takes a key",
			doneWhen: { by: "person" },
			ready: true,
			window: null,
			minutes: 2,
		});

		expect(await wholeFor("the-session", places(), NOON)).toEqual({
			open: "2 plan items, 1 hypha under it, 1 waiting on you",
		});
	});

	it("says a landing is not on his machines while the build furthest behind is older than it", async () => {
		seedQuest(questState(), "Still Pond", { id: QUEST });
		mergedAnHourAgo();
		ospreyBuilt(2 * HOUR);

		expect(await wholeFor("the-session", places(), NOON)).toEqual({
			reach: "1 not on your machines yet",
		});
	});

	it("says it is on his machines once that build holds the merge", async () => {
		seedQuest(questState(), "Still Pond", { id: QUEST });
		mergedAnHourAgo();
		ospreyBuilt(HOUR / 2);

		expect(await wholeFor("the-session", places(), NOON)).toEqual({
			reach: "on your machines",
		});
	});

	it("leaves how far it came unsaid where the node says no build", async () => {
		seedQuest(questState(), "Still Pond", { id: QUEST });
		mergedAnHourAgo();

		expect(await wholeFor("the-session", places(), NOON)).toEqual({});
	});
});

describe("a session's read of the whole, on its own clock", () => {
	type Handler = (event: unknown, ctx: ExtensionContext) => unknown;

	beforeEach(() => {
		vi.useFakeTimers({ toFake: ["setInterval", "clearInterval", "Date"] });
		vi.setSystemTime(NOON);
	});
	afterEach(() => vi.useRealTimers());

	/** A watched session, what it was told moved and its events to fire. */
	function watched() {
		const handlers = new Map<string, Handler>();
		const pi = {
			on: (event: string, handler: Handler) => handlers.set(event, handler),
		};
		let moves = 0;
		const whole = wholeWatch(pi as never, places(), () => {
			moves += 1;
		});
		const ctx = {
			hasUI: true,
			sessionManager: { getSessionId: () => "the-session" },
		} as unknown as ExtensionContext;
		const read = () => new Promise((done) => setImmediate(done));
		return {
			whole,
			moves: () => moves,
			fire: async (event: string) => {
				handlers.get(event)?.({}, ctx);
				await read();
			},
			pass: async (ms: number) => {
				vi.advanceTimersByTime(ms);
				await read();
			},
		};
	}

	it("reads as the session starts, and again only when its clock comes round", async () => {
		seedQuest(questState(), "Still Pond", { id: QUEST });
		mergedAnHourAgo();
		ospreyBuilt(2 * HOUR);
		const session = watched();

		await session.fire("session_start");
		expect(session.whole()).toEqual({ reach: "1 not on your machines yet" });
		expect(session.moves()).toBe(1);

		ospreyBuilt(HOUR / 2, "3".repeat(40));
		await session.pass(WHOLE_EVERY_MS - 1);
		expect(session.moves()).toBe(1);
		await session.pass(1);
		expect(session.whole()).toEqual({ reach: "on your machines" });
		expect(session.moves()).toBe(2);
	});

	it("says nothing moved where a read says what the last one did", async () => {
		seedQuest(questState(), "Still Pond", { id: QUEST });
		mergedAnHourAgo();
		ospreyBuilt(2 * HOUR);
		const session = watched();
		await session.fire("session_start");

		await session.pass(3 * WHOLE_EVERY_MS);

		expect(session.moves()).toBe(1);
	});

	it("reads no more once the session shuts down", async () => {
		seedQuest(questState(), "Still Pond", { id: QUEST });
		const session = watched();
		await session.fire("session_start");
		await session.fire("session_shutdown");
		mergedAnHourAgo();
		ospreyBuilt(2 * HOUR);

		await session.pass(2 * WHOLE_EVERY_MS);

		expect(session.whole()).toEqual({});
	});
});
