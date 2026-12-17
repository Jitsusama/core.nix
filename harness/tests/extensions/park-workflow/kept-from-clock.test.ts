/**
 * A watched session the idle clock leaves awake though the switch
 * parks every other: one the switch keeps awake by name, still parked
 * at its person's ask.
 */

import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	type Parkable,
	watch,
} from "../../../extensions/park-workflow/watch.ts";
import { KEPT_AWAKE } from "../../../lib/internal/session/idle-wait.ts";
import {
	PARK_AFTER_MS,
	PARKED_EXIT,
	parkSwitch,
} from "../../../lib/internal/session/park.ts";

const SESSION = "01a1af3c-26bc-7b80-990f-37848859ff67";
const HELD_PID = 4242;

let folder: string;
let clock: number;
let exits: number[];

beforeEach(() => {
	folder = mkdtempSync(join(tmpdir(), "kept-from-clock-"));
	clock = 0;
	exits = [];
	writeFileSync(join(folder, "held.json"), JSON.stringify({ pid: HELD_PID }));
	writeFileSync(join(folder, "session.jsonl"), "");
});
afterEach(() => rmSync(folder, { recursive: true, force: true }));

const watching = () =>
	watch(
		{
			hasUI: true,
			cwd: "/src/skiff",
			isIdle: () => true,
			hasPendingMessages: () => false,
			shutdown: () => undefined,
			ui: { getEditorText: () => "" },
			sessionManager: {
				getSessionId: () => SESSION,
				getSessionFile: () => join(folder, "session.jsonl"),
			} as unknown as Parkable["sessionManager"],
		},
		createEventBus(),
		{
			env: {
				MYCELIUM_WAKE: join(folder, "held.wake"),
				MYCELIUM_AGAIN: join(folder, "held.again"),
			},
			args: [],
			platform: "linux",
			pid: HELD_PID,
			switchPath: parkSwitch(folder),
			folder,
			now: () => clock,
			exitWith: (code) => exits.push(code),
			clock: false,
		},
	);

describe("a session the idle clock leaves awake", () => {
	it("is one the switch keeps awake by name, however long it rests", () => {
		writeFileSync(parkSwitch(folder), `on\nawake ${SESSION}\n`);
		const watched = watching();
		clock += 48 * PARK_AFTER_MS;
		expect(watched.look()).toBe(KEPT_AWAKE);
		expect(exits, "it ended nothing").toEqual([]);
	});

	it("parks once the line that kept it is gone from the switch", () => {
		writeFileSync(parkSwitch(folder), `on\nawake ${SESSION}\n`);
		const watched = watching();
		clock += PARK_AFTER_MS;
		expect(watched.look(), "kept awake").toBe(KEPT_AWAKE);
		writeFileSync(parkSwitch(folder), "on\n");
		expect(watched.look(), "the line gone").toBeUndefined();
		expect(exits, "parked, it ended pi for its holder").toEqual([PARKED_EXIT]);
	});

	it("parks at its person's own ask all the same", () => {
		writeFileSync(parkSwitch(folder), `on\nawake ${SESSION}\n`);
		const watched = watching();
		expect(watched.parkNow(), "their own Park").toBeUndefined();
		expect(exits).toEqual([PARKED_EXIT]);
	});
});
