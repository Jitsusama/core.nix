/**
 * A room's seat whose node freezes it at a park, as pi loads the park
 * workflow: it quits nothing, and at the thaw takes up by the start
 * every wake runs, which finds the marker its park left. Where its
 * node won't freeze it, it quits to park as it did before.
 */

import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { FREEZE_FELL } from "../../../extensions/park-workflow/freeze.ts";
import parkWorkflow from "../../../extensions/park-workflow/index.ts";
import {
	isFreezing,
	SESSION_FREEZING,
	SESSION_THAWED,
} from "../../../lib/internal/session/freeze.ts";
import {
	PARK_NOW_ASK,
	PARKED_EXIT,
	readParked,
	SESSION_WOKEN,
	WAKE_ENV,
} from "../../../lib/internal/session/park.ts";
import { CALL_VARIABLE } from "../../../lib/internal/shell/reap.ts";
import type { Freeze } from "../../../lib/mesh/own-freeze.ts";
import { fakePi } from "../../support/fake-pi.ts";
import { until } from "../../support/until.ts";

const SESSION = "01a1af3c-26bc-7b80-990f-37848859ff67";
const PARK_WOKE = "park-woke";

let folder: string;
/** Each code the watch armed pi's exit with. */
let exits: number[];
/** How many times pi was asked to shut down. */
let shutdowns: number;
/** What the node answers an ask to freeze. */
let answer: Freeze;
/** What stood as the node was asked to freeze. */
let asked: { marked: boolean; frozen: unknown[] }[];

beforeEach(() => {
	folder = mkdtempSync(join(tmpdir(), "room-freeze-"));
	exits = [];
	shutdowns = 0;
	asked = [];
	answer = { kind: "thawed", frozenMs: 9_000 };
	writeFileSync(join(folder, "session.jsonl"), "");
	// A room whose launcher keeps a seat's conversation across a start
	// and begins a wake where the conversation was made.
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", join(folder, "no-node.sock"));
	vi.stubEnv("PI_ROOM_KEEPS_SESSIONS", "1");
	vi.stubEnv("PI_ROOM_BEGINS_WHERE_HELD", "1");
	vi.stubEnv(WAKE_ENV, "");
	// A seat, not a pi some seat's command started.
	vi.stubEnv(CALL_VARIABLE, "");
	vi.stubEnv("XDG_STATE_HOME", join(folder, "state"));
});

afterEach(() => {
	vi.unstubAllEnvs();
	rmSync(folder, { recursive: true, force: true });
});

/** The workflow loaded on a room's seat and its session started. */
const seat = async () => {
	const pi = fakePi();
	const frozen: unknown[] = [];
	pi.events.on(SESSION_FREEZING, (data) => frozen.push(data));
	parkWorkflow(pi, {
		watch: {
			keepOwn: async () => "its hold here is marked parked and named",
			exitWith: (code) => exits.push(code),
			startReads: folder,
		},
		freeze: {
			ask: async () => {
				asked.push({
					marked: readParked(SESSION) !== undefined,
					frozen: [...frozen],
				});
				return answer;
			},
			laidElsewhere: () => undefined,
			redraw: () => undefined,
		},
	});
	const ctx = {
		hasUI: true,
		cwd: folder,
		isIdle: () => true,
		hasPendingMessages: () => false,
		shutdown: () => {
			shutdowns += 1;
		},
		ui: { getEditorText: () => "", notify: () => undefined },
		sessionManager: {
			getSessionId: () => SESSION,
			getSessionFile: () => join(folder, "session.jsonl"),
		},
	};
	for (const handler of pi.recorded.handlers.get("session_start") ?? []) {
		await handler({}, ctx);
	}
	return pi;
};

const emitted = (pi: ReturnType<typeof fakePi>, channel: string) =>
	pi.recorded.emitted.filter(([said]) => said === channel);

describe("a room's seat its node freezes at a park", () => {
	it("asks to be frozen once its park is said and marked, and quits nothing", async () => {
		const pi = await seat();

		pi.events.emit(PARK_NOW_ASK, { session: SESSION });
		await until("its node is asked to freeze it", () => asked.length === 1);

		expect(asked[0]?.marked, "its marker stood before the ask").toBe(true);
		expect(asked[0]?.frozen.every(isFreezing), "the bus was told first").toBe(
			true,
		);
		expect(asked[0]?.frozen).toHaveLength(1);
		expect(exits).toEqual([]);
		expect(shutdowns).toBe(0);
	});

	it("takes up at the thaw as a start after a park does: the marker read and cleared, the wake said", async () => {
		const pi = await seat();

		pi.events.emit(PARK_NOW_ASK, { session: SESSION });
		await until(
			"it says it woke",
			() => emitted(pi, SESSION_WOKEN).length === 1,
		);

		expect(readParked(SESSION), "parked no more").toBeUndefined();
		expect(emitted(pi, SESSION_THAWED)).toHaveLength(1);
		const woke = pi.recorded.sent.filter(
			(message) => message.customType === PARK_WOKE,
		);
		expect(woke).toHaveLength(1);
		expect(woke[0]?.content).toMatch(
			/^This session was parked as it was asked to and rested under a minute before it ran again just now, thawed where it stood\./,
		);
		expect(woke[0]?.details).toMatchObject({ thawed: true });
		expect(exits).toEqual([]);
		expect(shutdowns).toBe(0);
	});

	it("may park and freeze again after a thaw", async () => {
		const pi = await seat();
		pi.events.emit(PARK_NOW_ASK, { session: SESSION });
		await until("it thaws", () => emitted(pi, SESSION_WOKEN).length === 1);

		pi.events.emit(PARK_NOW_ASK, { session: SESSION });
		await until(
			"it thaws again",
			() => emitted(pi, SESSION_WOKEN).length === 2,
		);

		expect(asked).toHaveLength(2);
		expect(shutdowns).toBe(0);
	});

	it("quits to park as before where its node won't freeze it, its log saying why", async () => {
		answer = {
			kind: "refused",
			why: "kestrel freezes no parked program, so park instead",
			older: false,
		};
		const pi = await seat();

		pi.events.emit(PARK_NOW_ASK, { session: SESSION });
		await until("it quits", () => shutdowns === 1);

		expect(exits).toEqual([PARKED_EXIT]);
		expect(readParked(SESSION), "still parked").toBeDefined();
		expect(emitted(pi, SESSION_WOKEN)).toEqual([]);
		expect(
			pi.recorded.entries
				.filter((entry) => entry.customType === FREEZE_FELL)
				.map((entry) => entry.data),
		).toEqual([
			{
				fall: "refused",
				why: "kestrel freezes no parked program, so park instead",
				at: expect.any(String),
			},
		]);
	});
});
