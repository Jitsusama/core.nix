/**
 * A session at rest with work owed is given a turn of its own: one
 * whose last run ended on a `Waiting:` line an hour or more ago, with
 * no background job of its own out, by the look that says a flow
 * reading and under its rest, grace and pace.
 */

import {
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	flowWatch,
	LOOK_EVERY_MS,
	START_GRACE_MS,
} from "../../../extensions/standing-widget/flow.ts";
import {
	restOf,
	type StillPlaces,
	stillAtRest,
} from "../../../extensions/standing-widget/still.ts";
import {
	isOwnFlowAsk,
	OWN_FLOW_ASK,
	type OwnFlowAsk,
} from "../../../lib/internal/session/own-flow-ask.ts";
import { PACE_MS } from "../../../lib/mesh/own-flow.ts";
import {
	MOST_WAKES_A_DAY,
	STILL_FROM_MS,
	stillKey,
	stillSaid,
} from "../../../lib/mesh/still.ts";
import {
	keepStrain,
	strainFile,
	strainTime,
} from "../../../lib/mesh/strain.ts";

const SESSION = "the-session";
const NOON = Date.parse("2026-12-16T12:00:00Z");
const MINUTE = 60_000;

let base: string;
let places: StillPlaces;
/** What the mesh answers of the session, or nothing with no mesh. */
let mesh: Partial<OwnFlowAsk> | undefined;
const state = { stop: false, jobs: 0 };

const bus = {
	emit(channel: string, data: unknown) {
		if (channel !== OWN_FLOW_ASK || !isOwnFlowAsk(data)) return;
		if (mesh !== undefined) Object.assign(data, mesh);
	},
};

beforeEach(() => {
	base = mkdtempSync(join(tmpdir(), "still-at-rest-"));
	mesh = { cell: "SKIFF1", web: ["HARBOR"] };
	Object.assign(state, { stop: false, jobs: 0 });
	places = {
		flow: join(base, "fallow"),
		mesh: join(base, "mesh"),
		stopStands: () => state.stop,
		jobs: () => state.jobs,
	};
});
afterEach(() => {
	rmSync(base, { recursive: true, force: true });
});

/** A message entry of a log, as pi keeps one. */
function entry(
	id: string,
	parentId: string | null,
	ago: number,
	role: string,
	text: string,
) {
	return {
		type: "message",
		id,
		parentId,
		timestamp: new Date(NOON - ago).toISOString(),
		message:
			role === "user"
				? { role, content: text }
				: { role, content: [{ type: "text", text }] },
	};
}

type Entry = ReturnType<typeof entry>;

/** A log's branch, read back from its last entry as pi's walk reads it. */
const logOf = (entries: readonly Entry[]) => ({
	getLeafId: () => entries.at(-1)?.id ?? null,
	getEntry: (id: string) => entries.find((one) => one.id === id),
});

/** A branch whose last run ended `ago` before noon saying `text`. */
const endedOn = (ago: number, text: string): Entry[] => [
	entry("u1", null, ago + MINUTE, "user", "carry on"),
	entry("a1", "u1", ago, "assistant", text),
];

const WAITING = "All sent.\n\nWaiting: the lay on cloud machines.";

/**
 * A look at a session whose messages are `entries`, its branch holding
 * `branch` where that is more than its messages.
 */
const look = (
	entries: readonly Entry[],
	now = NOON,
	branch: readonly unknown[] = entries,
) =>
	stillAtRest(places, bus, {
		session: SESSION,
		log: logOf(entries),
		entries: branch,
		now,
	});

/** A log given `turns` in a row, at rest `ago` since the last reply. */
function told(turns: number, ago: number): Entry[] {
	const turn = stillSaid({ minutes: 60, line: "the lay" });
	const entries = endedOn(10 * STILL_FROM_MS, WAITING);
	for (let at = 0; at < turns; at++) {
		const last = entries.at(-1)?.id ?? null;
		entries.push(entry(`t${at}`, last, ago + MINUTE, "user", turn));
		entries.push(entry(`r${at}`, `t${at}`, ago, "assistant", WAITING));
	}
	return entries;
}

/** A word of the mesh's put to `to`, as pi keeps its delivery. */
const word = (to: string) => ({
	type: "custom_message",
	customType: "mesh",
	details: { messages: [{ from: "OSPREY", to: [to] }] },
});

/** Every line of the record of strains for the day of `at`. */
function kept(at = NOON): Record<string, unknown>[] {
	let said: string;
	try {
		said = readFileSync(strainFile(places.mesh, at), "utf8");
	} catch {
		// No line kept yet.
		return [];
	}
	return said
		.split("\n")
		.slice(0, -1)
		.map((line) => JSON.parse(line));
}

describe("the rest a session's log says", () => {
	it("is its Waiting line and when it was said", () => {
		expect(restOf(logOf(endedOn(90 * MINUTE, WAITING)), NOON)).toEqual({
			line: "the lay on cloud machines.",
			since: NOON - 90 * MINUTE,
		});
	});

	it.each([
		["a Blocked line, which is its person's", "Blocked: your yes to merge."],
		["a Done line", "Done: it is on every machine."],
		["no line that says how it ended", "All sent."],
	])("is none on %s", (_what, text) => {
		expect(restOf(logOf(endedOn(90 * MINUTE, text)), NOON)).toBeUndefined();
	});

	it("is none while a run is under way, its last message a prompt", () => {
		const entries = [
			...endedOn(90 * MINUTE, WAITING),
			entry("u2", "a1", MINUTE, "user", "and now?"),
		];

		expect(restOf(logOf(entries), NOON)).toBeUndefined();
	});

	it("is none where the log can't be walked, and fails nothing", () => {
		const unread = {
			getLeafId: (): string => {
				throw new Error("no log here");
			},
			getEntry: () => undefined,
		};

		expect(restOf(unread, NOON)).toBeUndefined();
	});
});

describe("the turn a session at rest is owed", () => {
	it("is given an hour on a Waiting line, its stands line kept before it is asked", async () => {
		const owed = await look(endedOn(61 * MINUTE, WAITING));

		expect(owed?.said).toContain("rested 61 minutes");
		expect(owed?.said).toContain("«Waiting: the lay on cloud machines.»");
		expect(kept()).toMatchObject([
			{
				strain: stillKey("SKIFF1"),
				moved: "stands",
				rested: 61 * 60,
				why: "the lay on cloud machines.",
			},
		]);
	});

	it("is kept as taken by the cell itself once asked, or as lost with why", async () => {
		const first = await look(endedOn(61 * MINUTE, WAITING));
		await first?.given();
		const second = await look(endedOn(61 * MINUTE, WAITING), NOON + PACE_MS);
		await second?.lost("a run began as it was read");

		expect(kept()).toMatchObject([
			{ moved: "stands" },
			{ moved: "needed", took: "SKIFF1", why: "the lay on cloud machines." },
			{ moved: "stands" },
			{ moved: "unneeded", why: "a run began as it was read" },
		]);
	});

	it("is not owed short of the hour, and keeps no line", async () => {
		expect(await look(endedOn(59 * MINUTE, WAITING))).toBeUndefined();
		expect(kept()).toEqual([]);
	});

	it("is not owed while a background job of its own is out, which will wake it", async () => {
		state.jobs = 1;

		expect(await look(endedOn(3 * STILL_FROM_MS, WAITING))).toBeUndefined();
		expect(kept()).toEqual([]);
	});

	it("waits twice the rest after each turn given in a row, and is owed no fourth", async () => {
		/** The machine's pace is let go, so each look is judged on its rest alone. */
		const paced = () => rmSync(places.flow, { recursive: true, force: true });

		expect(
			await look(told(1, 119 * MINUTE)),
			"under two hours",
		).toBeUndefined();
		expect(await look(told(1, 121 * MINUTE)), "past two hours").toBeDefined();
		paced();
		expect(
			await look(told(2, 239 * MINUTE)),
			"under four hours",
		).toBeUndefined();
		expect(await look(told(2, 241 * MINUTE)), "past four hours").toBeDefined();
		paced();
		expect(
			await look(told(3, 20 * STILL_FROM_MS)),
			"a fourth in a row",
		).toBeUndefined();
	});

	it("counts its turns in a row through a group's news, and anew after a word put to the cell", async () => {
		const entries = told(3, 20 * STILL_FROM_MS);
		/** The branch with `one` written before the last turn and its reply. */
		const with_ = (one: unknown) => [
			...entries.slice(0, -2),
			one,
			...entries.slice(-2),
		];

		expect(
			await look(entries, NOON, with_(word("#repo/kelp"))),
			"a fourth in a row, a repository's news between",
		).toBeUndefined();
		expect(
			await look(entries, NOON, with_(word("@SKIFF1"))),
			"a second after a word put to the address it signs with",
		).toBeDefined();
	});

	it("is not owed once the record holds a day's turns for the cell, whatever its log says", async () => {
		for (let at = 1; at <= MOST_WAKES_A_DAY; at++) {
			await keepStrain(places.mesh, NOON, {
				at: strainTime(NOON - at * STILL_FROM_MS),
				strain: stillKey("SKIFF1"),
				moved: "stands",
			});
		}

		expect(await look(endedOn(61 * MINUTE, WAITING))).toBeUndefined();
		expect(kept()).toHaveLength(MOST_WAKES_A_DAY);
	});

	it("is not owed to a paused session, nor where no mesh names its cell", async () => {
		mesh = { cell: "SKIFF1", paused: true };
		expect(await look(endedOn(61 * MINUTE, WAITING))).toBeUndefined();
		mesh = undefined;
		expect(await look(endedOn(61 * MINUTE, WAITING))).toBeUndefined();
		expect(kept()).toEqual([]);
	});

	it("is held by a stop of the person's, kept once, and owed again once it is lifted", async () => {
		state.stop = true;
		expect(await look(endedOn(61 * MINUTE, WAITING))).toBeUndefined();
		expect(await look(endedOn(66 * MINUTE, WAITING))).toBeUndefined();
		expect(kept()).toMatchObject([
			{ moved: "unneeded", held: true, why: "a stop of the person's stands" },
		]);

		state.stop = false;

		expect(await look(endedOn(71 * MINUTE, WAITING))).toBeDefined();
	});

	it("is owed to one session of a machine inside a pace, and to the next after it", async () => {
		expect(await look(endedOn(61 * MINUTE, WAITING))).toBeDefined();
		mesh = { cell: "TERN01" };
		expect(
			await look(endedOn(61 * MINUTE, WAITING), NOON + PACE_MS - 1),
		).toBeUndefined();
		expect(
			await look(endedOn(61 * MINUTE, WAITING), NOON + PACE_MS),
		).toBeDefined();
	});

	it("is not owed, and fails the look, where the record of strains can't be read", async () => {
		mkdirSync(places.mesh, { recursive: true });
		writeFileSync(join(places.mesh, "strain"), "a file where the folder goes");

		await expect(look(endedOn(61 * MINUTE, WAITING))).rejects.toThrow();
	});
});

describe("a session's look at its rest", () => {
	type Handler = (event: unknown, ctx: unknown) => unknown;

	/** A session with the watch on, its last run ended `ago` before noon. */
	function watched(ago: number, over: Record<string, unknown> = {}) {
		const handlers = new Map<string, Handler>();
		const said: string[] = [];
		const pi = {
			events: { ...bus, on: () => () => {} },
			on: (event: string, handler: Handler) => handlers.set(event, handler),
			sendUserMessage: (text: string) => said.push(text),
		};
		const entries = endedOn(ago, WAITING);
		const ctx = {
			hasUI: true,
			isIdle: () => true,
			hasPendingMessages: () => false,
			ui: { getEditorText: () => "" },
			sessionManager: {
				getSessionId: () => SESSION,
				getBranch: () => entries,
				...logOf(entries),
			},
			...over,
		};
		const reading = {
			readings: join(base, "readings"),
			ownChanges: join(base, "own-changes"),
			waiting: join(base, "waiting"),
			questOf: async () => undefined,
			questsOf: async () => "",
		};
		flowWatch(
			pi as unknown as ExtensionAPI,
			reading,
			() => true,
			LOOK_EVERY_MS,
			places.flow,
			places,
		);
		return {
			said,
			start: () => handlers.get("session_start")?.({ reason: "startup" }, ctx),
		};
	}

	beforeEach(() => {
		vi.useFakeTimers();
		vi.setSystemTime(NOON);
	});
	afterEach(() => {
		vi.useRealTimers();
	});

	it("gives the turn as one of the session's own, once a look past the grace finds it owed", async () => {
		const session = watched(2 * STILL_FROM_MS);
		session.start();

		await vi.advanceTimersByTimeAsync(START_GRACE_MS);

		// The record is read and kept on the disk, which no clock here moves.
		await vi.waitFor(() =>
			expect(kept(Date.now()).map((line) => line.moved)).toEqual([
				"stands",
				"needed",
			]),
		);
		expect(session.said).toHaveLength(1);
		expect(session.said[0]).toContain("«Waiting: the lay on cloud machines.»");
	});

	it("gives none in the half hour after its pi began, though the rest is hours old", async () => {
		const session = watched(5 * STILL_FROM_MS);
		session.start();

		await vi.advanceTimersByTimeAsync(START_GRACE_MS - 1);

		expect(session.said).toEqual([]);
		expect(kept(Date.now())).toEqual([]);
	});

	it.each<[string, Record<string, unknown>]>([
		["in the middle of a run", { isIdle: () => false }],
		["with a message waiting", { hasPendingMessages: () => true }],
		["with words typed in it", { ui: { getEditorText: () => "wait" } }],
		["nobody can read", { hasUI: false }],
	])("gives none to a session %s", async (_what, over) => {
		const session = watched(2 * STILL_FROM_MS, over);
		session.start();

		await vi.advanceTimersByTimeAsync(START_GRACE_MS);

		expect(session.said).toEqual([]);
		expect(kept(Date.now())).toEqual([]);
	});

	it("keeps that no turn came of it where a run began as the record was kept", async () => {
		let idle = true;
		places = {
			...places,
			stopStands: () => {
				// The last thing read before the line is kept: a run begins here.
				idle = false;
				return false;
			},
		};
		const session = watched(2 * STILL_FROM_MS, { isIdle: () => idle });
		session.start();

		await vi.advanceTimersByTimeAsync(START_GRACE_MS);

		await vi.waitFor(() =>
			expect(kept(Date.now())).toMatchObject([
				{ moved: "stands" },
				{ moved: "unneeded", why: "a run began as it was read" },
			]),
		);
		expect(session.said).toEqual([]);
	});
});
