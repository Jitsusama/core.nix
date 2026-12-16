/**
 * A session that parks names, in its marker, the boot it parks in, by
 * the machine's token for it, so no reader has to judge the park by a
 * clock: in the marker it writes as it parks, and in the one it writes
 * again once it has looked to its windows.
 */

import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus, type EventBus } from "@earendil-works/pi-coding-agent";
import {
	afterAll,
	afterEach,
	beforeAll,
	beforeEach,
	describe,
	expect,
	it,
	vi,
} from "vitest";
import type { Parkable } from "../../../extensions/park-workflow/watch.ts";
import {
	PARK_NOW_ASK,
	PARKED_EXIT,
	type ParkNowAsk,
	parkSwitch,
} from "../../../lib/internal/session/park.ts";
import type { Desk } from "../../../lib/internal/session/park-desktop.ts";
import { parkedPath } from "../../../lib/internal/session/park-marker.ts";

/**
 * The boot the machine says it runs, in the token's place: no machine's
 * own, so a marker naming none fails here wherever the cases run, a
 * machine that offers no token included.
 */
const BOOT = "0f1e2d3c-4b5a-4697-8887-766554433221";

const TOKEN_MODULE = "../../../lib/internal/boot-token.ts";

/** Parking's watch, loaded anew over a machine that says {@link BOOT}. */
let watch: typeof import("../../../extensions/park-workflow/watch.ts").watch;

beforeAll(async () => {
	// The suite's setup has loaded the token's module already, so what
	// reads it is loaded again over the stand-in.
	vi.resetModules();
	vi.doMock(TOKEN_MODULE, async (original) => ({
		...(await original<typeof import("../../../lib/internal/boot-token.ts")>()),
		currentBootToken: () => BOOT,
	}));
	({ watch } = await import("../../../extensions/park-workflow/watch.ts"));
});

afterAll(() => {
	vi.doUnmock(TOKEN_MODULE);
	vi.resetModules();
});

const SESSION = "01a1af3c-26bc-7b80-990f-37848859ff67";
/** The process the holder's record says it runs. */
const HELD_PID = 4242;
const SOCKET = "unix:/run/user/1000/pi-sessions/kitty.sock";

let folder: string;
let events: EventBus;
let exits: number[];

beforeEach(() => {
	folder = mkdtempSync(join(tmpdir(), "park-names-its-boot-"));
	events = createEventBus();
	exits = [];
	writeFileSync(parkSwitch(folder), "on\n");
	writeFileSync(join(folder, "held.json"), JSON.stringify({ pid: HELD_PID }));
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

/** Watch the session for its holder, and park it now, as its person asks. */
const parkNow = (env: NodeJS.ProcessEnv = {}, desk?: Desk): void => {
	watch(session(), events, {
		env: {
			MYCELIUM_WAKE: join(folder, "held.wake"),
			MYCELIUM_AGAIN: join(folder, "held.again"),
			...env,
		},
		args: [],
		pid: HELD_PID,
		switchPath: parkSwitch(folder),
		folder,
		now: () => 1000,
		exitWith: (code) => exits.push(code),
		clock: false,
		...(desk === undefined ? {} : { desk }),
	});
	const asked: ParkNowAsk = { session: SESSION };
	events.emit(PARK_NOW_ASK, asked);
};

/** What the session's marker says, as it lies on disk. */
const marker = (): Record<string, unknown> =>
	JSON.parse(readFileSync(parkedPath(SESSION, folder), "utf8"));

describe("a session that parks", () => {
	it("names in its marker the boot it parks in", () => {
		parkNow();

		expect(exits).toEqual([PARKED_EXIT]);
		expect(marker().boot).toBe(BOOT);
	});

	it("names it still in the marker written once its windows were looked to", () => {
		writeFileSync(
			join(folder, "held.json"),
			JSON.stringify({
				pid: HELD_PID,
				windows: [
					{
						terminal: "kitty",
						id: "33",
						within: SOCKET,
						app_id: "pi-session.1",
					},
				],
			}),
		);
		// A desktop that shows its window on the workspace in sight.
		const run = (program: string, args: readonly string[]) => {
			const call = [program, ...args].join(" ");
			if (call === "niri msg --json windows") {
				return JSON.stringify([
					{ id: 7, app_id: "pi-session.1", workspace_id: 1, is_focused: false },
				]);
			}
			if (call === "niri msg --json focused-window") return "null";
			if (call === "niri msg --json workspaces") {
				return JSON.stringify([
					{ id: 1, is_active: true, is_focused: true, output: "eDP-1" },
				]);
			}
			if (program === "qs") return "kept";
			if (call.startsWith(`kitten @ --to ${SOCKET} ls --match id:`)) {
				return JSON.stringify([
					{ wm_class: "pi-session.1", tabs: [{ windows: [{ id: 33 }] }] },
				]);
			}
			return "";
		};

		parkNow(
			{ NIRI_SOCKET: "/run/niri.sock" },
			{ run, memory: join(folder, "screen.json") },
		);

		expect(marker()).toMatchObject({
			windows: { closed: [], open: "its window is on a workspace in sight" },
		});
		expect(marker().boot).toBe(BOOT);
	});
});
