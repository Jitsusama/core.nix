/**
 * A session's queue times the runs of the projects its machine's
 * config tells, and the package names none: the words are read as the
 * session starts and again at each command, with the heavy builders
 * and checkouts the same read tells, so a project told since counts at
 * its next run.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import {
	keepQueue,
	type Machine,
} from "../../../extensions/priority-workflow/index.ts";
import type {
	Place,
	ToldWorkplace,
} from "../../../lib/internal/priority/told-workplace.ts";
import { queuedCommand } from "../../../lib/internal/priority/turn.ts";
import { ROOMY } from "../../lib/internal/priority/queue-folder.ts";

type Handler = (event: unknown, ctx: unknown) => Promise<void>;

/** The folder getconf names. */
const named = vi.hoisted(() => ({ dir: undefined as string | undefined }));

vi.mock("../../../lib/internal/priority/folder.ts", async (original) => ({
	...(await original<
		typeof import("../../../lib/internal/priority/folder.ts")
	>()),
	machineQueueDir: () => named.dir,
}));

/** What each asking whether a command sends its whole run was handed. */
const sends = vi.hoisted(() => ({ far: [] as unknown[] }));

vi.mock("../../../lib/internal/priority/send.ts", async (original) => {
	const send =
		await original<typeof import("../../../lib/internal/priority/send.ts")>();
	return {
		...send,
		sendsWholeRun: (...asked: Parameters<typeof send.sendsWholeRun>) => {
			sends.far.push(asked[5]);
			return send.sendsWholeRun(...asked);
		},
	};
});

let root: string;
let tideline: string;
let handlers: Map<string, Handler>;
/** What the machine's config tells now, and how often it was asked. */
let config: { place: Place; read: number };
/** How often the machine's room was read. */
let rooms: number;

const machine: Machine = {
	processes: { isRunning: () => true, cgroupOf: () => undefined },
	room: async () => {
		rooms += 1;
		return ROOMY;
	},
	cgroupFor: () => undefined,
	rules: () => ({ buildsWaitForVmChecks: true }),
};

const fire = (name: string, event: object = {}) =>
	handlers.get(name)?.(
		{ type: name, ...event },
		{ cwd: tideline, sessionManager: { getSessionId: () => "session-a" } },
	);

const runs = (command: string) =>
	fire("tool_call", {
		toolName: "bash",
		toolCallId: "call-1",
		input: { command },
	});

/** Whether the session's queue gives `command`, run in the project, a turn. */
const queued = (command: string) =>
	queuedCommand(command, tideline) !== command;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "queue-timed-projects-"));
	tideline = join(root, "tideline");
	vi.stubEnv("XDG_STATE_HOME", join(root, "state"));
	vi.useFakeTimers();
	named.dir = join(root, "jobs");
	handlers = new Map();
	config = { place: {}, read: 0 };
	rooms = 0;
	sends.far = [];
	const told: ToldWorkplace = async () => {
		config.read += 1;
		return config.place;
	};
	const pi = {
		on: (name: string, handler: Handler) => handlers.set(name, handler),
	} as unknown as ExtensionAPI;
	keepQueue(pi, machine, told);
});

afterEach(async () => {
	await fire("session_shutdown");
	vi.useRealTimers();
	vi.unstubAllEnvs();
	rmSync(root, { recursive: true, force: true });
});

it("times the runs of a project the config tells as the session starts, and of none told none", async () => {
	await fire("session_start", { reason: "startup" });
	const toldNone = [
		queued("npm test"),
		queued("node tools/timed.mjs a -- true"),
	];
	await fire("session_shutdown");

	config.place = { timedProjects: ["tideline"] };
	await fire("session_start", { reason: "startup" });

	expect({
		toldNone,
		told: [queued("npm test"), queued("node tools/timed.mjs a -- true")],
	}).toEqual({ toldNone: [false, false], told: [true, true] });
});

it("reads the config again at each command, so a project told since counts at the next", async () => {
	await fire("session_start", { reason: "startup" });
	const atStart = config.read;

	config.place = { timedProjects: ["tideline"] };
	await runs("ls tools && pnpm test");
	const afterOthers = { read: config.read, queued: queued("npm test") };
	await runs("npm test");

	expect({
		atStart,
		afterOthers,
		afterItsOwn: { read: config.read, queued: queued("npm test") },
	}).toEqual({
		atStart: 1,
		afterOthers: { read: 2, queued: true },
		afterItsOwn: { read: 3, queued: true },
	});
});

// A list kept past a config that tells none would time a project its
// person took out (council 000029, F14).
it("times none again once the config tells none", async () => {
	config.place = { timedProjects: ["tideline"] };
	await fire("session_start", { reason: "startup" });
	const told = queued("npm test");

	config.place = {};
	await runs("npm test");

	expect({ told, toldNoneSince: queued("npm test") }).toEqual({
		told: true,
		toldNoneSince: false,
	});
});

// A session whose queue folder isn't named yet finds it on a later
// tick, and holds the words by then; a config that can't be read is
// said as it starts (council 000029, F33).
it("reads the config as the session starts though no queue folder is named yet", async () => {
	named.dir = undefined;

	await fire("session_start", { reason: "startup" });

	expect(config.read).toBe(1);
});

// Heavy work has the room read before its turn is asked, and a timed
// run is heavy only by the words (council 000029, F4).
it("reads the machine's room for a timed project's run, by the words the config tells", async () => {
	await fire("session_start", { reason: "startup" });
	const before = rooms;
	await runs("npm test");
	const toldNone = rooms - before;

	config.place = { timedProjects: ["tideline"] };
	await runs("npm test");

	expect({ toldNone, told: rooms - before - toldNone }).toEqual({
		toldNone: 0,
		told: 1,
	});
});

// A timed run is never sent, so what asks whether a command sends
// its whole run is handed the words too (council 000029, F4).
it("hands the words to what asks whether a command sends its whole run", async () => {
	config.place = { timedProjects: ["tideline"] };
	await fire("session_start", { reason: "startup" });

	queuedCommand("npm test", tideline);

	expect(sends.far).toEqual([{ told: { timedProjects: ["tideline"] } }]);
});

// The same read tells the heavy builders and checkouts, and the
// session's queue is handed both: a list dropped between the read and
// the queue would give neither its turn, with nothing said.
it("gives a turn to the builder and the checkout the config tells, at the next command", async () => {
	vi.stubEnv("HOME", root);
	const build = "forge make //a:b";
	const walk = "git push origin x";
	await fire("session_start", { reason: "startup" });
	await runs("ls");
	const toldNone = [queued(build), queued(walk)];

	config.place = {
		heavyBuilders: [{ program: "forge", builds: ["make"] }],
		heavyCheckouts: [{ home: "tideline" }],
	};
	await runs("ls");

	expect({ toldNone, told: [queued(build), queued(walk)] }).toEqual({
		toldNone: [false, false],
		told: [true, true],
	});
});
