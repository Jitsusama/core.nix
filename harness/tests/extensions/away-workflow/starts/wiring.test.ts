/**
 * The away workflow, loaded whole, in a session its node says was
 * started as a rehearsal: the one line that has it learn the word as
 * it starts, before anything of it is said, the notice a blocked
 * run raises on the person's desktop, which a rehearsal's never does,
 * and that the first of it to hear a typed line is what lifts the
 * word.
 */

import { rmSync } from "node:fs";
import { join } from "node:path";
import {
	createEventBus,
	type ExtensionAPI,
} from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import awayWorkflow from "../../../../extensions/away-workflow/index.ts";
import { machineAwayPath } from "../../../../lib/internal/away/machine.ts";
import type { Notice } from "../../../../lib/internal/away/notify.ts";
import { resetAway } from "../../../../lib/internal/away/state.ts";
import { forgetNoPerson } from "../../../../lib/internal/session/no-person.ts";
import {
	forgetRehearsal,
	learnRehearsal,
	REHEARSAL_ENTRY,
	REHEARSAL_LIFTED_ENTRY,
	rehearsalHere,
} from "../../../../lib/internal/session/rehearsal.ts";
import { forgetWants } from "../../../../lib/internal/session/wants.ts";
import { announceJobHost, type Job } from "../../../../lib/jobs/index.ts";
import { dir, node, useStandInNode } from "../../../support/worker-node.ts";

/** What would have reached the desktop. */
const desktop = vi.hoisted(() => [] as Notice[]);
vi.mock("../../../../lib/internal/away/notify.ts", () => ({
	notify: async (notice: Notice) => {
		desktop.push(notice);
		return { id: desktop.length };
	},
	withdrawNotice: async () => true,
}));

type Handler = (event: unknown, ctx: unknown) => unknown;

interface Tool {
	execute: (
		id: string,
		params: unknown,
		signal: undefined,
		onUpdate: undefined,
		ctx: unknown,
	) => Promise<unknown>;
}

const disposers: (() => unknown)[] = [];

/** The away workflow loaded into a pi that keeps its log and fires its events. */
function activate() {
	const handlers = new Map<string, Handler[]>();
	const events = createEventBus();
	const entries: { type: string; customType: string; data: unknown }[] = [];
	let tool: Tool | undefined;
	const idle: Job = {
		id: "j1",
		signal: new AbortController().signal,
		finish: () => {},
		onDelivered: () => {},
		withdraw: () => true,
	};
	disposers.push(
		announceJobHost(events, { running: () => [], start: () => idle }),
	);
	const pi = {
		events,
		on: (name: string, handler: Handler) => {
			handlers.set(name, [...(handlers.get(name) ?? []), handler]);
		},
		registerCommand: () => undefined,
		registerTool: (definition: Tool) => {
			tool = definition;
		},
		sendMessage: () => undefined,
		appendEntry: (customType: string, data: unknown) =>
			entries.push({ type: "custom", customType, data }),
	};
	const ctx = {
		hasUI: true,
		cwd: "/work/live",
		isIdle: () => true,
		sessionManager: {
			getBranch: () => entries,
			getEntries: () => entries,
			getSessionId: () => "live",
		},
		ui: {
			setStatus: () => {},
			notify: () => {},
			theme: { fg: (_colour: string, text: string) => text },
		},
	};
	// The fake implements only what the workflow calls.
	awayWorkflow(pi as unknown as ExtensionAPI);
	const fire = async (name: string, event: unknown = {}) => {
		for (const handler of handlers.get(name) ?? []) await handler(event, ctx);
	};
	/** Fire the first of the workflow's handlers of `name`, and no other. */
	const fireFirst = (name: string, event: unknown) =>
		handlers.get(name)?.[0]?.(event, ctx);
	disposers.push(() => fire("session_shutdown"));
	/** The person leaving, as the away tool takes it. */
	const goAway = () => tool?.execute("t1", {}, undefined, undefined, ctx);
	/** A run that ends with this reply. */
	const runEnds = async (text: string) => {
		await fire("agent_end", {
			messages: [
				{
					role: "assistant",
					stopReason: "stop",
					content: [{ type: "toolCall" }, { type: "text", text }],
				},
			],
		});
		await fire("agent_settled", {});
	};
	/**
	 * A run ended blocked, and the run it is sent back for once ended
	 * so too: the second is the one that rests and reaches the person.
	 */
	const blockedRuns = async () => {
		await runEnds("Built it.\n\nBlocked: needs your npm one-time password.");
		await runEnds("Blocked: needs your npm one-time password.");
	};
	return { fire, fireFirst, entries, goAway, blockedRuns };
}

beforeEach(() => {
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
	vi.stubEnv("PI_SETTLE_FIRST", "off");
	desktop.splice(0);
	forgetWants();
	forgetNoPerson();
	forgetRehearsal();
	resetAway();
	rmSync(machineAwayPath(), { force: true });
});

afterEach(async () => {
	for (const dispose of disposers.splice(0)) await dispose();
	vi.unstubAllEnvs();
	forgetRehearsal();
	resetAway();
	rmSync(machineAwayPath(), { force: true });
});

describe("a session's start, as the away workflow runs it", () => {
	useStandInNode();

	/** A node that says `start` of this session's start. */
	const nodeSaying = async (start: object) => {
		vi.stubEnv("MYCELIUM_WORKER_SOCKET", join(dir, "worker.sock"));
		await node((asked) => [
			JSON.stringify(
				"StartedOwn" in asked
					? { Ok: { StartedOwn: { held: "hold-7", ...start } } }
					: { Ok: { HereMark: null } },
			),
		]);
	};
	/** The entries of `log` that say its session is a rehearsal. */
	const saidIn = (log: readonly { customType: string; data: unknown }[]) =>
		log
			.filter((entry) => entry.customType === REHEARSAL_ENTRY)
			.map(({ customType, data }) => ({ customType, data }));

	// The one line that turns it on: a start waits for its node's word
	// of whether it is a rehearsal, and its log says so before any ask.
	it("has learnt by its end that its node says it is a rehearsal, and its log says so", async () => {
		await nodeSaying({ rehearsal: true });
		const room = activate();

		await room.fire("session_start");

		expect(rehearsalHere(), "learnt from the node as it started").toBe(true);
		expect(saidIn(room.entries)).toEqual([
			{ customType: REHEARSAL_ENTRY, data: { rehearsal: true } },
		]);
	});

	it("is a start like any other where its node says nothing of one", async () => {
		await nodeSaying({});
		const room = activate();

		await room.fire("session_start");

		expect(rehearsalHere(), "no word, no rehearsal").toBe(false);
		expect(saidIn(room.entries)).toEqual([]);
	});

	// Nothing of the workflow reads the session as a rehearsal while it
	// handles the line that ended one: the lift hears the line first.
	it("lifts the word in the first of its handlers to hear a typed line", async () => {
		await nodeSaying({ rehearsal: true });
		const room = activate();
		await room.fire("session_start");

		await room.fireFirst("input", {
			type: "input",
			source: "interactive",
			text: "this one is mine",
		});

		expect(rehearsalHere(), "before any other handler has run").toBe(false);
		expect(room.entries.at(-1)).toMatchObject({
			customType: REHEARSAL_LIFTED_ENTRY,
			data: { lifted: true },
		});
	});

	// A start with no person is that and nothing more.
	it("says nothing of a rehearsal where its node says it has no person too", async () => {
		await nodeSaying({ rehearsal: true, unattended: true });
		const room = activate();

		await room.fire("session_start");

		expect(rehearsalHere(), "no person wins").toBe(false);
		expect(saidIn(room.entries)).toEqual([]);
	});
});

describe("a run ended blocked while the person is away", () => {
	// The control: any other session's blocked run reaches the desktop.
	it("raises a notice on their desktop from a session that is no rehearsal", async () => {
		const pi = activate();
		await pi.fire("session_start");
		await pi.goAway();

		await pi.blockedRuns();

		expect(desktop.map((notice) => notice.body)).toEqual([
			"needs your npm one-time password.",
		]);
	});

	it("raises none from a rehearsal", async () => {
		await learnRehearsal(
			{ MYCELIUM_WORKER_SOCKET: "/run/mycelium/worker.sock" },
			async () => true,
		);
		const pi = activate();
		await pi.fire("session_start");
		await pi.goAway();

		await pi.blockedRuns();

		expect(desktop).toEqual([]);
	});
});
