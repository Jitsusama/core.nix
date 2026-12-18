/**
 * Reading a send-back away mode held back for a move, and whether a move
 * waits or has been made, with presence and the move note stood in for.
 *
 * And a send-back held back for a start the session asked for with the
 * reload tool, away mode driven through the events pi emits: wiring.test.ts
 * holds a move's cases, and is long as it is.
 */

import { rmSync } from "node:fs";
import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	HELD_BACK_ENTRY,
	HELD_LOOK_MS,
	heldBackIn,
	movedOn,
	moveWaits,
} from "../../../extensions/away-workflow/held-back.ts";
import awayWorkflow from "../../../extensions/away-workflow/index.ts";
import {
	hereMarkPath,
	machineAwayPath,
} from "../../../lib/internal/away/machine.ts";
import { resetAway } from "../../../lib/internal/away/state.ts";
import { reloadSlot } from "../../../lib/internal/reload/slot.ts";
import { keptWantsDir } from "../../../lib/internal/session/kept-wants.ts";
import { forgetWants } from "../../../lib/internal/session/wants.ts";
import { announceJobHost, type Job } from "../../../lib/jobs/index.ts";
import { type CalledTool, fakePi } from "../../support/fake-pi.ts";

// Nothing a case raises reaches a desktop.
vi.mock("../../../lib/internal/away/notify.ts", () => ({
	notify: async () => ({ id: 1 }),
	withdrawNotice: async () => true,
}));

const held = (text: string) => ({
	type: "custom",
	customType: HELD_BACK_ENTRY,
	data: { text },
});

describe("a send-back held back in a log", () => {
	it("is read when it is the log's last word", () => {
		const branch = [
			{ type: "message", message: { role: "assistant" } },
			held("keep working"),
		];

		expect(heldBackIn(branch)).toBe("keep working");
	});

	it("is read past entries that say nothing in the conversation", () => {
		const branch = [
			held("keep working"),
			{ type: "custom", customType: "jobs-carried", data: {} },
		];

		expect(heldBackIn(branch)).toBe("keep working");
	});

	it("is spent once a message follows it", () => {
		const branch = [
			held("keep working"),
			{ type: "message", message: { role: "user" } },
		];

		expect(heldBackIn(branch)).toBeUndefined();
	});

	it("is spent once a delivered note follows it", () => {
		const branch = [
			held("keep working"),
			{ type: "custom_message", customType: "away-sent-on" },
		];

		expect(heldBackIn(branch)).toBeUndefined();
	});

	it("is nothing in a log that never held one", () => {
		expect(
			heldBackIn([{ type: "message", message: { role: "assistant" } }]),
		).toBeUndefined();
	});

	it("is nothing when its entry is malformed", () => {
		expect(
			heldBackIn([{ type: "custom", customType: HELD_BACK_ENTRY, data: {} }]),
		).toBeUndefined();
	});
});

describe("a move", () => {
	it("waits while the session's presence says one does", () => {
		expect(
			moveWaits("s1", () => ({ to: "pi", since: "now" })),
			"a move in its presence waits",
		).toBe(true);
		expect(
			moveWaits("s1", () => undefined),
			"none in it waits",
		).toBe(false);
	});

	it("has been made once its note is written", () => {
		expect(
			movedOn("s1", () => ({ to: "pi" })),
			"a note written",
		).toBe(true);
		expect(
			movedOn("s1", () => undefined),
			"no note",
		).toBe(false);
	});
});

/** Whether a start the session asked for waits, as its seat would say. */
const start = { waits: false };
const disposers: (() => unknown)[] = [];

/**
 * A session of away mode's, with a job host on its bus standing in for
 * the job workflow, on the log `log` where it is opened on one.
 */
function session(log: readonly unknown[] = []) {
	const pi = fakePi();
	/** What each job away mode started was finished with. */
	const jobs: (string | undefined)[] = [];
	disposers.push(
		announceJobHost(pi.events, {
			running: () => [],
			start: (): Job => {
				const at = jobs.push(undefined) - 1;
				return {
					id: `j${at + 1}`,
					signal: new AbortController().signal,
					finish: (outcome) => {
						jobs[at] = outcome.summary;
					},
					onDelivered: () => {},
					withdraw: () => false,
				};
			},
		}),
	);
	const branch = () => [
		...log,
		...pi.recorded.entries.map((entry) => ({ type: "custom", ...entry })),
	];
	const ctx = {
		hasUI: true,
		cwd: "/work/live",
		isIdle: () => true,
		sessionManager: {
			getBranch: branch,
			getEntries: branch,
			getSessionId: () => "live",
		},
		ui: {
			setStatus: () => {},
			notify: () => {},
			theme: { fg: (_colour: string, text: string) => text },
		},
	} as unknown as ExtensionContext;
	awayWorkflow(pi);
	const fire = async (name: string, event: unknown = {}) => {
		for (const handler of pi.recorded.handlers.get(name) ?? [])
			await handler(event, ctx);
	};
	disposers.push(() => fire("session_shutdown"));
	return {
		fire,
		jobs,
		branch,
		/** The send-backs its log holds back. */
		held: () =>
			pi.recorded.entries.filter(
				(entry) => entry.customType === HELD_BACK_ENTRY,
			),
		/** What it sent on as it opened, with how each was sent. */
		sentOn: () =>
			pi.recorded.sentWith.filter(
				({ message }) => message.customType === "away-sent-on",
			),
		/** The person says, through the model, that they are leaving. */
		goAway: async (goal: string) => {
			const [tool] = pi.recorded.tools as unknown as CalledTool[];
			await tool?.execute("t1", { goal }, undefined, undefined, ctx);
		},
		/** A run that ends with this reply, after one tool call. */
		runEnds: async (text: string) => {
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
		},
	};
}

// A session whose person was away asked to be started again on its
// tree, and each send-back began the next run as the last settled, so
// the start found a run under way and a job out every time it was
// tried (3Y8S66, counted 18 December 2026).
describe("while a start the session asked for waits", () => {
	beforeEach(() => {
		// A room's sessions start away; these sessions are at a desk.
		vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
		vi.stubEnv("PI_SETTLE_FIRST", "off");
		vi.useFakeTimers({ toFake: ["setInterval", "clearInterval"] });
		start.waits = false;
		reloadSlot().startAsked = () => start.waits;
		forgetWants();
		rmSync(keptWantsDir(), { recursive: true, force: true });
		resetAway();
		rmSync(machineAwayPath(), { force: true });
		rmSync(hereMarkPath(), { force: true });
	});

	afterEach(async () => {
		for (const dispose of disposers.splice(0)) await dispose();
		reloadSlot().startAsked = undefined;
		vi.useRealTimers();
		vi.unstubAllEnvs();
		resetAway();
		rmSync(machineAwayPath(), { force: true });
	});

	/** A session away with a goal, as its run that asked for a start ends. */
	const asked = async () => {
		const pi = session();
		await pi.fire("session_start");
		await pi.goAway("try the new mark");
		start.waits = true;
		await pi.runEnds("The start is queued.");
		return pi;
	};

	it("writes the send-back into the log rather than start a run", async () => {
		const pi = await asked();

		expect(pi.jobs, "no job is started").toEqual([]);
		expect(pi.held()).toEqual([
			{
				customType: HELD_BACK_ENTRY,
				data: { text: expect.stringContaining("try the new mark") },
			},
		]);
	});

	it("sends it back itself once the start is called off or refused", async () => {
		const pi = await asked();

		vi.advanceTimersByTime(HELD_LOOK_MS);
		expect(pi.jobs, "not while the start waits").toEqual([]);
		start.waits = false;
		vi.advanceTimersByTime(HELD_LOOK_MS);

		expect(pi.jobs).toEqual([expect.stringContaining("try the new mark")]);
		vi.advanceTimersByTime(HELD_LOOK_MS * 2);
		expect(pi.jobs, "once").toHaveLength(1);
	});

	it("is sent on once by the pi the start makes, the person still away", async () => {
		const first = await asked();
		// The seat writes that it starts again, then its pi ends.
		const left = [
			...first.branch(),
			{ type: "custom", customType: "reload-restarting", data: {} },
		];
		await first.fire("session_shutdown");
		resetAway();

		const next = session(left);
		await next.fire("session_start", { reason: "startup" });

		expect(first.jobs, "the pi that asked started no job").toEqual([]);
		expect(next.sentOn()).toEqual([
			{
				message: {
					customType: "away-sent-on",
					content: expect.stringContaining("try the new mark"),
					display: true,
				},
				options: { triggerTurn: true },
			},
		]);

		// Said, it is in the log, and a pi opened on that log says nothing.
		const said = [
			...left,
			{ type: "custom_message", customType: "away-sent-on" },
		];
		await next.fire("session_shutdown");
		resetAway();
		const later = session(said);
		await later.fire("session_start", { reason: "startup" });
		expect(later.sentOn()).toEqual([]);
	});

	it("starts a run as before where no start waits", async () => {
		const pi = session();
		await pi.fire("session_start");
		await pi.goAway("try the new mark");

		await pi.runEnds("Here's where things stand.");

		expect(pi.held()).toEqual([]);
		expect(pi.jobs).toEqual([expect.stringContaining("try the new mark")]);
	});

	it("holds nothing back with the person here", async () => {
		const pi = session();
		await pi.fire("session_start");
		start.waits = true;

		await pi.runEnds("The start is queued.");
		vi.advanceTimersByTime(HELD_LOOK_MS * 2);

		expect(pi.held()).toEqual([]);
		expect(pi.jobs).toEqual([]);
	});
});
