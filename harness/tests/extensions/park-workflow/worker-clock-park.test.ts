/**
 * The idle clock parking a session on a worker machine, through its
 * node, with no switch written: half an hour idle, two minutes where
 * the switch names it, never where the switch or PI_PARK says off, and
 * only where its node is a build that wakes a parked session for a
 * message, its wake is said to begin where its conversation was made
 * and no window is joined to it. On 16 December a session parked on one was woken by a
 * question to its address twice, in 20.2 s and 11.4 s, with what it
 * was told kept. Its person's own Park is room-park.test.ts's.
 */

import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus, type EventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	type Parkable,
	WAKE_BEGINS_UNTOLD,
	watch,
} from "../../../extensions/park-workflow/watch.ts";
import {
	NAMED_PARK_AFTER_MS,
	PARK_AFTER_MS,
	PARK_ASK,
	PARKED_EXIT,
	type ParkAsk,
	parkSwitch,
} from "../../../lib/internal/session/park.ts";
import type { keepOwnHold } from "../../../lib/mesh/own-hold.ts";
import { WINDOW_JOINED } from "../../../lib/mesh/own-joined.ts";
import { quietFor, until } from "../../support/until.ts";

const SESSION = "01a1af3c-26bc-7b80-990f-37848859ff67";
/**
 * A worker machine whose launcher keeps a conversation across a start
 * and begins one made again where the conversation was made.
 */
const WORKER = {
	MYCELIUM_WORKER_SOCKET: "/run/mycelium/work-worker.sock",
	PI_ROOM_KEEPS_SESSIONS: "1",
	PI_ROOM_BEGINS_WHERE_HELD: "1",
};
/** Why a node from before the wake wouldn't wake it for a message. */
const OLD_NODE = "its worker machine's node is a build from before 13 December";

let folder: string;
let events: EventBus;
let exits: number[];
let said: string[];
/** How often its node was asked to name and mark its hold. */
let kept: number;
/** What the node answers that ask: what stands, or why it refuses. */
let node: () => Promise<string | undefined>;
/** Why its node wouldn't wake it for a message, and each ask of that. */
let unwoken: string | undefined;
let wakesAsked: number;
/** What keeps it awake for a window joined to its hold, or nothing. */
let joined: string | undefined;

beforeEach(() => {
	folder = mkdtempSync(join(tmpdir(), "worker-clock-park-"));
	events = createEventBus();
	exits = [];
	said = [];
	kept = 0;
	node = async () => "its hold here is marked parked and named";
	unwoken = undefined;
	wakesAsked = 0;
	joined = undefined;
	writeFileSync(join(folder, "session.jsonl"), "");
});

afterEach(() => {
	rmSync(folder, { recursive: true, force: true });
});

const session = (): Parkable => ({
	hasUI: true,
	cwd: "/src/agentic-harness.pi",
	isIdle: () => true,
	hasPendingMessages: () => false,
	shutdown: () => {},
	ui: { getEditorText: () => "" },
	sessionManager: {
		getSessionId: () => SESSION,
		getSessionFile: () => join(folder, "session.jsonl"),
	} as unknown as Parkable["sessionManager"],
});

const keepOwn: typeof keepOwnHold = async () => {
	kept += 1;
	return node();
};

/** A session watched with a clock the case moves by hand. */
const clocked = (env: NodeJS.ProcessEnv = WORKER) => {
	const clock = { at: 1_000 };
	const watched = watch(session(), events, {
		env,
		args: [],
		switchPath: parkSwitch(folder),
		folder,
		startReads: folder,
		now: () => clock.at,
		exitWith: (code) => exits.push(code),
		clock: false,
		say: (line) => said.push(line),
		keepOwn,
		nodeWakes: () => {
			wakesAsked += 1;
			return unwoken;
		},
		joined: () => joined,
	});
	return { clock, watched };
};

describe("a worker machine's session, idle", () => {
	it.each([
		{ switched: "no switch written", line: undefined, afterMs: PARK_AFTER_MS },
		{ switched: "a switch that says on", line: "on", afterMs: PARK_AFTER_MS },
		{
			switched: "a switch that names it",
			line: SESSION,
			afterMs: NAMED_PARK_AFTER_MS,
		},
	])(
		"is parked by the clock with $switched, once idle that rule's wait",
		async ({ line, afterMs }) => {
			if (line !== undefined) writeFileSync(parkSwitch(folder), `${line}\n`);
			const { clock, watched } = clocked();

			clock.at += afterMs - 1;
			expect(watched.look(), "short of its wait").toBe("not idle long enough");
			expect(kept).toBe(0);

			clock.at += 1;
			expect(watched.look(), "once it is due").toBeUndefined();
			await until("it to exit as parked", () => exits.length > 0);
			expect(kept, "its node was asked once").toBe(1);
			expect(exits).toEqual([PARKED_EXIT]);
		},
	);

	it.each([
		{ how: "its switch says off", env: WORKER, line: "off\n" },
		{ how: "PI_PARK says off", env: { ...WORKER, PI_PARK: "off" }, line: "" },
	])("is never parked by the clock where $how", ({ env, line }) => {
		writeFileSync(parkSwitch(folder), line);
		const { clock, watched } = clocked(env);

		// A day idle, far past every rule's wait.
		clock.at += 86_400_000;
		expect(watched.look()).toBe("parking is off");
		expect(kept).toBe(0);
		expect(exits).toEqual([]);
	});

	it("is not parked on a node that wouldn't wake it for a message, which is asked again half an hour on", async () => {
		unwoken = OLD_NODE;
		const { clock, watched } = clocked();

		clock.at += PARK_AFTER_MS - 1;
		watched.look();
		expect(wakesAsked, "not asked before it is due").toBe(0);

		clock.at += 1;
		expect(watched.look()).toBe(OLD_NODE);
		clock.at += 60_000;
		expect(watched.look(), "a minute on").toBe(OLD_NODE);
		expect(wakesAsked, "its answer kept between looks").toBe(1);
		expect(kept).toBe(0);

		// Its node was updated meanwhile, as a worker machine's is in place.
		unwoken = undefined;
		clock.at += 30 * 60_000;
		expect(watched.look(), "asked again half an hour on").toBeUndefined();
		await until("it to exit as parked", () => exits.length > 0);
		expect(wakesAsked).toBe(2);
	});

	it("is not parked while a window is joined to its hold, and is once it has left", async () => {
		joined = WINDOW_JOINED;
		const { clock, watched } = clocked();
		clock.at += PARK_AFTER_MS;

		expect(watched.look()).toBe(WINDOW_JOINED);
		expect(kept).toBe(0);

		joined = undefined;
		clock.at += 60_000;
		expect(watched.look(), "at its next look").toBeUndefined();
		await until("it to exit as parked", () => exits.length > 0);
	});

	it("is not parked where nothing says its wake would begin where its conversation was made", () => {
		const { clock, watched } = clocked({
			...WORKER,
			PI_ROOM_BEGINS_WHERE_HELD: undefined,
		});
		clock.at += PARK_AFTER_MS;

		expect(watched.look()).toBe(WAKE_BEGINS_UNTOLD);
		expect(wakesAsked, "its node's build was not asked").toBe(0);
		expect(kept).toBe(0);
	});

	it("asks its node's build nothing while something else holds the park", () => {
		events.on(PARK_ASK, (data) => {
			(data as ParkAsk).refusals.push("peers wait on a hold it sent");
		});
		const { clock, watched } = clocked();
		clock.at += PARK_AFTER_MS;

		expect(watched.look()).toBe("peers wait on a hold it sent");
		expect(wakesAsked).toBe(0);
	});

	it("tells what else it asks that the park is the clock's on a worker machine", async () => {
		const asks: ParkAsk[] = [];
		events.on(PARK_ASK, (data) => {
			asks.push({ ...(data as ParkAsk) });
		});
		const { clock, watched } = clocked();
		clock.at += PARK_AFTER_MS;

		watched.look();
		await until("it to exit as parked", () => exits.length > 0);

		expect(asks.at(0)?.clockOnWorker).toBe(true);
	});

	it("asks its node once where its park is refused, not at every look", async () => {
		node = async () => {
			throw new Error("its node wouldn't name what a wake starts it with");
		};
		const { clock, watched } = clocked();
		clock.at += PARK_AFTER_MS;
		watched.look();
		await until("it to say why it goes on", () => said.length > 0);

		clock.at += 60_000;
		const why = watched.look();
		await quietFor(5, 4);

		expect(why).toContain(
			"its last park failed, so it tries again half an hour on: its node wouldn't name what a wake starts it with",
		);
		expect(kept, "its node was asked once").toBe(1);
		expect(said, "its window was told once").toHaveLength(1);
		expect(exits).toEqual([]);
	});
});
