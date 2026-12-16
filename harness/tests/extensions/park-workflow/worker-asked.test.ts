/**
 * Its person's own Park of a session on a worker machine whose
 * launcher says nothing of where a wake begins: it parks only where
 * the folder its node said its hold was begun in is the one its
 * conversation was made in and it runs in, and otherwise parks
 * nothing, asks its node nothing and says what they can do. On 16
 * December a session whose hold was begun in its worker's home, its
 * conversation made in a folder of its own, woke at pi's question of
 * whether to fork it and sat deaf for 32 minutes.
 */

import {
	mkdirSync,
	mkdtempSync,
	realpathSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus, type EventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	type Parkable,
	watch,
} from "../../../extensions/park-workflow/watch.ts";
import {
	PARK_AGAIN,
	parkAstray,
	WAKES_UNTOLD,
} from "../../../extensions/park-workflow/worker-asked.ts";
import {
	PARK_NOW_ASK,
	type ParkNowAsk,
	parkSwitch,
} from "../../../lib/internal/session/park.ts";
import type { keepOwnHold } from "../../../lib/mesh/own-hold.ts";
import { until } from "../../support/until.ts";

const SESSION = "01a1af3c-26bc-7b80-990f-37848859ff67";
/**
 * A worker machine whose launcher keeps a conversation across a start
 * and says no word of where one made again begins.
 */
const OLD_KIT = {
	MYCELIUM_WORKER_SOCKET: "/run/mycelium/work-worker.sock",
	PI_ROOM_KEEPS_SESSIONS: "1",
};

let root: string;
/** The folder the session runs in, where its conversation was made. */
let made: string;
/** The folder a start reads records from, the session's own in it. */
let reads: string;
let record: string;
let events: EventBus;
let exits: number[];
/** How often its node was asked to name and mark its hold. */
let kept: number;

beforeEach(() => {
	root = realpathSync(mkdtempSync(join(tmpdir(), "worker-asked-")));
	made = join(root, "scratch");
	reads = join(root, "sessions");
	mkdirSync(made);
	mkdirSync(reads);
	record = join(reads, "session.jsonl");
	writeFileSync(
		record,
		`${JSON.stringify({ type: "session", id: SESSION, cwd: made })}\n`,
	);
	events = createEventBus();
	exits = [];
	kept = 0;
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

const session = (): Parkable => ({
	hasUI: true,
	cwd: made,
	isIdle: () => true,
	hasPendingMessages: () => false,
	shutdown: () => {},
	ui: { getEditorText: () => "" },
	sessionManager: {
		getSessionId: () => SESSION,
		getSessionFile: () => record,
	} as unknown as Parkable["sessionManager"],
});

const keepOwn: typeof keepOwnHold = async () => {
	kept += 1;
	return "its hold here is marked parked and named";
};

/** The session watched, its node having said `heldIn` as it started. */
const watching = (
	heldIn: string | undefined,
	env: NodeJS.ProcessEnv = OLD_KIT,
) =>
	watch(session(), events, {
		env,
		args: [],
		switchPath: parkSwitch(root),
		folder: root,
		startReads: reads,
		now: () => 1_000,
		exitWith: (code) => exits.push(code),
		clock: false,
		say: () => {},
		keepOwn,
		heldIn: () => heldIn,
	});

/** Ask on the bus, as the mesh's pausing does, answering what came back. */
const ask = (check = false): ParkNowAsk => {
	const asked: ParkNowAsk = { session: SESSION, ...(check ? { check } : {}) };
	events.emit(PARK_NOW_ASK, asked);
	return asked;
};

describe("its person's Park of a worker machine's session, under a launcher that says no word", () => {
	it("parks one whose hold was begun in the folder its conversation was made in and it runs in", async () => {
		watching(made);

		expect(ask(true)).toEqual({ session: SESSION, check: true, ready: true });
		expect(ask()).toEqual({ session: SESSION, parked: true });
		await until("it to exit as parked", () => exits.length > 0);
		expect(kept, "its node named and marked its hold once").toBe(1);
	});

	it("parks nothing where its hold was begun in another folder, naming it and what they can do", () => {
		watching(root);
		const why = `it would wake in ${root}, not the folder its conversation was made in, and stop at a question nobody answers. It stays awake and nothing is lost. Park it again once it has moved to a newer cloud machine`;

		expect(ask().why).toBe(why);
		expect(ask(true), "a check, so no run is stopped for it").toEqual({
			session: SESSION,
			check: true,
			why,
		});
		expect(kept, "its node was asked nothing").toBe(0);
		expect(exits).toEqual([]);
	});

	it("parks nothing where its node said no folder its hold was begun in", () => {
		watching(undefined);

		expect(ask().why).toBe(
			"nothing says it would wake in the folder its conversation was made in, and one that wakes elsewhere stops at a question nobody answers. It stays awake and nothing is lost. Park it again once it has moved to a newer cloud machine",
		);
		expect(kept, "its node was asked nothing").toBe(0);
		expect(exits).toEqual([]);
	});

	it("parks one its launcher says begins where its conversation was made, whatever folder its hold was begun in", async () => {
		watching(root, { ...OLD_KIT, PI_ROOM_BEGINS_WHERE_HELD: "1" });

		expect(ask()).toEqual({ session: SESSION, parked: true });
		await until("it to exit as parked", () => exits.length > 0);
	});
});

describe("why a person's Park would lose a session", () => {
	it("is nothing off the proof a start made again is held to, and the folder where one is told", () => {
		const seat = { folder: made, record, reads };

		expect(parkAstray({ ...seat, heldIn: made }, {})).toBeUndefined();
		expect(parkAstray({ ...seat, heldIn: root }, {})).toContain(
			`it would wake in ${root}, not the folder`,
		);
		expect(
			parkAstray({ ...seat, folder: root, heldIn: made }, {}),
			"it runs in another folder than both",
		).toBe(`${WAKES_UNTOLD}. ${PARK_AGAIN}`);
	});

	it("is read from the file its machine's launcher lays, whatever it began with", () => {
		const apart = { folder: made, record, reads, heldIn: root };
		const says = join(root, "launcher-says");

		writeFileSync(says, "begins-where-held\n");
		expect(
			parkAstray(apart, {}, says),
			"the file says the word its beginning left unsaid",
		).toBeUndefined();

		writeFileSync(says, "");
		expect(
			parkAstray(apart, { PI_ROOM_BEGINS_WHERE_HELD: "1" }, says),
			"the file takes back the word it began with",
		).toContain(`it would wake in ${root}, not the folder`);
	});
});
