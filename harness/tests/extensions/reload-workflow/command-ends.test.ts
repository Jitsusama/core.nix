/**
 * A worker machine's session with another harness laid starts again as
 * its last command out ends, ahead of the turn that end would start:
 * the job workflow and the reload workflow loaded on one bus, as pi
 * loads them, with a node's worker socket stood in for. The end is
 * written in its log, and the session begun again on that log says it.
 */

import { EventEmitter } from "node:events";
import { mkdirSync, symlinkSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import jobWorkflow from "../../../extensions/job-workflow/index.ts";
import { CARRIED_ENTRY } from "../../../extensions/job-workflow/moved.ts";
import reloadWorkflow from "../../../extensions/reload-workflow/index.ts";
import { BEGINS_WHERE_HELD_ENV } from "../../../lib/internal/reload/begins-held.ts";
import { KEEPS_SESSIONS_ENV } from "../../../lib/internal/reload/laid.ts";
import { reloadSlot } from "../../../lib/internal/reload/slot.ts";
import { PARKED_EXIT } from "../../../lib/internal/session/park.ts";
import { takeBackExit } from "../../../lib/internal/session/parked-exit.ts";
import {
	quitAsker,
	takeBackQuit,
} from "../../../lib/internal/session/quit-asker.ts";
import { findJobHost, type Job } from "../../../lib/jobs/index.ts";
import { isOutboxMessage } from "../../../lib/jobs/report.ts";
import { until } from "../../support/until.ts";
import {
	node,
	dir as socketDir,
	useStandInNode,
} from "../../support/worker-node.ts";

// Which harness the node's link leads to and which this session runs
// are the test's to say: the checkout under test was laid by no node.
const harness = vi.hoisted(() => ({ link: "", runs: "" }));
vi.mock("../../../lib/internal/reload/laid.ts", async (original) => {
	const real =
		await original<typeof import("../../../lib/internal/reload/laid.ts")>();
	const elsewhere: typeof real.laidElsewhere = (_runs, link) =>
		real.laidElsewhere(harness.runs, link);
	return {
		...real,
		laidElsewhere: elsewhere,
		get LAID_HARNESS() {
			return harness.link;
		},
	};
});

type Hook = (event: unknown, ctx: unknown) => unknown;
interface Entry {
	readonly type: "custom";
	readonly customType: string;
	readonly data: unknown;
}

const SESSION = "01a24583-8364-767f-b626-0b2e14c90f77";
/** What a harness holds that a launcher starts a session on. */
const FENCE = [
	"sandbox-file-interceptor",
	"shell-workflow",
	"secret-scrub-interceptor",
];
/** A start asks git what this checkout is, which a busy machine slows. */
const SLOW = { timeout: 30_000 };
/** What the command out says as it ends. */
const ENDED = "`make gate` exited 0 after 41 minutes.";

let folder: string;
const agentDirWas = process.env.PI_CODING_AGENT_DIR;
const ttyWas = Object.getOwnPropertyDescriptor(process.stdout, "isTTY");

useStandInNode();

/** Lay the harness named `name` in the test's store, empty of all but its fence. */
function store(name: string): string {
	const root = join(folder, "store", name);
	for (const extension of FENCE) {
		const file = join(root, "extensions", extension, "index.ts");
		mkdirSync(dirname(file), { recursive: true });
		writeFileSync(file, "");
	}
	return root;
}

beforeEach(() => {
	// Beside the stand-in node's socket, in the folder made for each test.
	folder = join(socketDir, "pi");
	const agent = join(folder, "agent");
	// The log lies in pi's sessions folder, where a start made again reads it.
	mkdirSync(join(agent, "sessions"), { recursive: true });
	writeFileSync(join(agent, "sessions", "log.jsonl"), "{}\n");
	writeFileSync(join(agent, "settings.json"), "{}");
	process.env.PI_CODING_AGENT_DIR = agent;
	harness.link = join(folder, "node-harness");
	harness.runs = store("was");
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", join(socketDir, "worker.sock"));
	// Its launcher keeps a conversation across a start, begun where held.
	vi.stubEnv(KEEPS_SESSIONS_ENV, "1");
	vi.stubEnv(BEGINS_WHERE_HELD_ENV, "1");
	// No command of another pi's started it.
	vi.stubEnv("PI_BASH_CALL", undefined);
	Object.defineProperty(process.stdout, "isTTY", {
		value: true,
		configurable: true,
	});
	Object.assign(reloadSlot(), { request: undefined, presentAt: undefined });
});

afterEach(() => {
	vi.unstubAllEnvs();
	// What a session on its way out armed for this process's exit.
	takeBackExit();
	takeBackQuit(quitAsker() ?? "");
	if (ttyWas) Object.defineProperty(process.stdout, "isTTY", ttyWas);
	if (agentDirWas === undefined) delete process.env.PI_CODING_AGENT_DIR;
	else process.env.PI_CODING_AGENT_DIR = agentDirWas;
});

/** The node's link leads to another harness than the session runs. */
function layAnother(): void {
	symlinkSync(store("now"), harness.link);
}

/**
 * A node that takes each naming back, and names each start asked of
 * it where it `starts` them.
 */
const naming = (starts = true) =>
	node((asked) => {
		if (!("AgainOwn" in asked)) return ['{"Ok":{"Unnamed":{"held":"hold-3"}}}'];
		return [
			starts
				? '{"Ok":{"Named":{"held":"hold-3"}}}'
				: '{"Err":"the asker runs in no hold"}',
		];
	});

/**
 * What its node was asked, in order, but for its hold's folder, which
 * every start asks once.
 */
const asks = (heard: Awaited<ReturnType<typeof naming>>): unknown[] =>
	heard.connections
		.map((on) => Object.keys(on.said[0] ?? {})[0])
		.filter((kind) => kind !== "HeldOwn");

/**
 * One pi on `log` with both workflows loaded: what it sent to start a
 * turn, and each code its quit would exit with, where pi `quits`.
 */
function load(log: Entry[] = [], quits = true) {
	const armedBefore = new Set(process.listeners("exit"));
	const hooks = new Map<string, Hook[]>();
	const turns: string[] = [];
	const exits: unknown[] = [];
	const pi = {
		events: createEventBus(),
		on: (name: string, hook: Hook) =>
			hooks.set(name, [...(hooks.get(name) ?? []), hook]),
		registerCommand: () => undefined,
		registerTool: () => undefined,
		sendMessage: () => undefined,
		sendUserMessage: (text: string) => turns.push(text),
		appendEntry: (customType: string, data: unknown) =>
			log.push({ type: "custom", customType, data }),
	};
	const ctx = {
		cwd: folder,
		hasUI: true,
		isIdle: () => true,
		hasPendingMessages: () => false,
		sessionManager: {
			getBranch: () => log,
			getEntries: () => log,
			getSessionFile: () => join(folder, "agent", "sessions", "log.jsonl"),
			getSessionId: () => SESSION,
		},
		ui: {
			getEditorText: () => "",
			notify: () => undefined,
			onTerminalInput: () => () => undefined,
			setStatus: () => undefined,
			theme: { fg: (_colour: string, text: string) => text },
		},
		// pi's quit ends the process: here it reads the code armed for
		// that exit, by running what this pi added for it.
		shutdown: async () => {
			if (!quits) throw new Error("pi couldn't quit");
			for (const hook of process.listeners("exit"))
				if (!armedBefore.has(hook)) Reflect.apply(hook, process, [0]);
			exits.push(process.exitCode);
			process.exitCode = undefined;
		},
	};
	jobWorkflow(pi as unknown as ExtensionAPI, { signals: new EventEmitter() });
	reloadWorkflow(pi as unknown as ExtensionAPI);
	const fire = async (name: string, event: unknown = {}) => {
		for (const hook of hooks.get(name) ?? []) await hook(event, ctx);
	};
	/** A command handed to the background, which nothing carries. */
	const command = (label = "make gate"): Job => {
		const job = findJobHost(pi.events)?.start({ kind: "shell", label });
		if (job === undefined) throw new Error("no job host answered");
		return job;
	};
	/** The turn it started last runs: the session reads it, and settles. */
	const read = async () => {
		await fire("agent_start");
		await fire("message_end", {
			message: { role: "user", content: turns.at(-1) },
		});
		await fire("agent_settled");
	};
	return { log, turns, exits, fire, command, read };
}

/** The results `log` holds for its next start to say. */
const written = (log: readonly Entry[]): unknown[] =>
	log
		.filter((entry) => entry.customType === CARRIED_ENTRY)
		.flatMap((entry) => (entry.data as { results: unknown[] }).results);

/**
 * A session whose one command out ends once its node has laid another
 * harness, followed until it quits to start again or starts a turn.
 * Its node `starts` it again and pi `quits`, unless said otherwise.
 */
async function endsWithAnotherLaid({ starts = true, quits = true } = {}) {
	const asked = await naming(starts);
	const pi = load([], quits);
	await pi.fire("session_start", { reason: "startup" });
	const job = pi.command();
	layAnother();

	job.finish({ summary: ENDED });

	await until(
		"it to quit, or to start a turn on the harness it runs",
		() => pi.exits.length > 0 || pi.turns.length > 0,
	);
	return { ...pi, asked };
}

describe("a session whose last command out ends with another harness laid", () => {
	it(
		"starts again ahead of the turn, its end written in its log",
		SLOW,
		async () => {
			const pi = await endsWithAnotherLaid();
			await pi.fire("session_shutdown", { reason: "quit" });

			expect(pi.turns, "no turn begins on the harness it runs").toEqual([]);
			expect(pi.exits, "the code that has its node start it again").toEqual([
				PARKED_EXIT,
			]);
			expect(asks(pi.asked), "its node is asked to start it again").toEqual([
				"UnnameOwn",
				"AgainOwn",
			]);
			expect(written(pi.log)).toEqual([
				{ jobId: "j1", label: "make gate", text: ENDED },
			]);
		},
	);

	it(
		"says the end once, as it begins again on the harness laid",
		SLOW,
		async () => {
			const was = await endsWithAnotherLaid();
			await was.fire("session_shutdown", { reason: "quit" });
			// Begun again by its node, it runs the harness laid.
			harness.runs = store("now");

			const again = load(was.log);
			await again.fire("session_start", { reason: "startup" });

			expect(was.turns, "nothing was said before the start").toEqual([]);
			expect(
				again.turns.map((text) => text.includes(`[j1] make gate\n${ENDED}`)),
			).toEqual([true]);
			expect(again.turns.every(isOutboxMessage), "as a result is said").toBe(
				true,
			);
			await again.read();
			await again.fire("session_shutdown", { reason: "quit" });

			const later = load(was.log);
			await later.fire("session_start", { reason: "startup" });
			expect(later.turns, "a later start says it no more").toEqual([]);
		},
	);

	// Known wrong, pinned: only the last command's end is such a moment,
	// so two that overlap for good never give one.
	it(
		"says an end at once while another command is out, and goes at the last",
		SLOW,
		async () => {
			const asked = await naming();
			const pi = load();
			await pi.fire("session_start", { reason: "startup" });
			const [gate, build] = [pi.command(), pi.command("a build")];
			layAnother();

			gate.finish({ summary: ENDED });

			expect(pi.turns, "the first end starts its turn").toHaveLength(1);
			expect(asks(asked), "its node is asked nothing").toEqual([]);
			await pi.read();

			build.finish({ summary: "`a build` exited 0 after an hour." });

			await until("it to quit", () => pi.exits.length > 0);
			await pi.fire("session_shutdown", { reason: "quit" });
			expect(pi.turns, "the last end starts none").toHaveLength(1);
			expect(written(pi.log)).toEqual([
				expect.objectContaining({ jobId: "j2", label: "a build" }),
			]);
		},
	);

	// The outbox looks again a second on, which is when a result kept
	// back for a start that didn't come is said.
	it.each([
		["its node won't start it again", { starts: false }],
		["pi's quit doesn't hold", { quits: false }],
	])("says the end itself, once, where %s", SLOW, async (_what, stays) => {
		const pi = await endsWithAnotherLaid(stays);

		await until("the end to be said", () => pi.turns.length > 0);
		await pi.read();
		await pi.fire("session_shutdown", { reason: "quit" });

		expect(pi.turns.map(isOutboxMessage), "said here, once").toEqual([true]);
		expect(asks(pi.asked), "its node was asked").toContain("AgainOwn");
		expect(written(pi.log), "nothing is left for a start to say").toEqual([]);
	});
});
