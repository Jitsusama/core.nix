/**
 * A run stopped once its last reply was whole is judged by that
 * reply.
 *
 * On 17 December 2026 a session's reply ended `Needs you: nothing` at
 * 17:48:27.134Z and a compaction was asked a millisecond later. pi
 * stops the run under way before it compacts and then settles it as
 * stopped, which was taken for its person's Escape: nothing judged
 * the reply, and the question it took back stood on their list for
 * 15 min 38 s, until they typed to ask what it wanted. A reply that
 * closed on an ask at such an instant would have raised no row.
 */

import { rmSync } from "node:fs";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import awayWorkflow from "../../../extensions/away-workflow/index.ts";
import { machineAwayPath } from "../../../lib/internal/away/machine.ts";
import {
	isAway,
	resetAway,
	stoppingFromOutside,
} from "../../../lib/internal/away/state.ts";
import { keptWantsDir } from "../../../lib/internal/session/kept-wants.ts";
import {
	forgetWants,
	onWants,
	type WantEvent,
} from "../../../lib/internal/session/wants.ts";
import { announceJobHost, type RunningJob } from "../../../lib/jobs/index.ts";
import { fakePi } from "../../support/fake-pi.ts";

/**
 * The log entry's name and its kinds, as the count of how often this
 * fires reads them from each session's file.
 */
const STOPPED_WHOLE_ENTRY = "away-stopped-whole";

const ASK = "Two ways on.\n\nNeeds you: say which of the two.";
const LINE = "say which of the two.";
const NOTHING = "The draft is open.\n\nNeeds you: nothing, it was approved.";
const BLOCKED = "The key is theirs alone.\n\nBlocked: the deploy key to turn.";
const PLAIN = "Told the peer where its branch stands.";

/** A session at a desk: what its wants say, its log, what it was sent back with. */
function desk() {
	const pi = fakePi();
	const wants: WantEvent[] = [];
	const jobs: string[] = [];
	const running: RunningJob[] = [];
	const offWants = onWants(pi.events, (want) => wants.push(want));
	const offJobs = announceJobHost(pi.events, {
		running: () => running,
		start: () => ({
			id: `j${jobs.length + 1}`,
			signal: new AbortController().signal,
			finish: (outcome) => void jobs.push(outcome.summary ?? ""),
			onDelivered: () => {},
			withdraw: () => false,
		}),
	});
	const log: unknown[] = [];
	const manager = {
		getBranch: () => log,
		getEntries: () => log,
		getSessionId: () => "0199bbbb-0000-7000-8000-00000000000b",
	};
	const ui = {
		setStatus() {},
		notify() {},
		theme: { fg: (_: string, s: string) => s },
	};
	const ctx = {
		hasUI: true,
		cwd: "/work",
		isIdle: () => true,
		sessionManager: manager,
		ui,
	};
	awayWorkflow(pi);
	const fire = async (name: string, event: unknown = {}) => {
		for (const handler of pi.recorded.handlers.get(name) ?? [])
			await handler(event, ctx);
	};
	/** A reply the model finished, or one cut as `stopReason` says. */
	const reply = (text: string, stopReason = "stop") => ({
		role: "assistant",
		stopReason,
		content: [{ type: "text", text }],
	});
	return {
		fire,
		jobs,
		running,
		off: () => [offWants(), offJobs()],
		/** A run ends on `text` and settles as any does. */
		async ends(text: string) {
			await fire("agent_end", { messages: [reply(text)] });
			await fire("agent_settled", {});
		},
		/** A run whose last message is `last` is settled by pi as stopped. */
		async stopped(text: string, stopReason = "stop") {
			await fire("agent_end", { messages: [reply(text, stopReason)] });
			await fire("agent_settled", { aborted: true });
		},
		/** Each want that stands, as its kind and its line. */
		stands() {
			const last = new Map<string, string | null>();
			for (const want of wants) last.set(want.kind, want.said);
			return [...last].filter(([, said]) => said !== null);
		},
		/** What the log says each judged stop did. */
		did: () =>
			pi.recorded.entries
				.filter((one) => one.customType === STOPPED_WHOLE_ENTRY)
				.map((one) => one.data),
		/** The log's entries named `name`. */
		logged: (name: string) =>
			pi.recorded.entries.filter((one) => one.customType === name),
		types: (text: string) => fire("input", { text, source: "interactive" }),
		async leaves() {
			const tool = pi.recorded.tools.find((one) => one.name === "away");
			if (!tool) throw new Error("away tool not registered");
			await tool.execute(
				"t1",
				{ goal: "carry on" },
				undefined,
				undefined,
				ctx as never,
			);
		},
	};
}

let session: ReturnType<typeof desk>;

beforeEach(async () => {
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
	vi.stubEnv("PI_SETTLE_FIRST", "off");
	forgetWants();
	resetAway();
	rmSync(keptWantsDir(), { recursive: true, force: true });
	rmSync(machineAwayPath(), { force: true });
	session = desk();
	await session.fire("session_start");
});

afterEach(async () => {
	await session.fire("session_shutdown");
	session.off();
	vi.unstubAllEnvs();
	resetAway();
	rmSync(machineAwayPath(), { force: true });
	rmSync(keptWantsDir(), { recursive: true, force: true });
});

describe("a run pi settles as stopped, its last reply whole, its person here", () => {
	it("raises the ask that reply closed on", async () => {
		await session.stopped(ASK);

		expect(session.stands()).toEqual([["question", LINE]]);
		expect(session.did()).toEqual([{ did: "raised" }]);
	});

	it("raises it unweighed, sending nothing back, where settling first is on", async () => {
		vi.stubEnv("PI_SETTLE_FIRST", undefined);

		await session.stopped(ASK);

		expect(session.jobs, "a stopped run is sent back for nothing").toEqual([]);
		expect(session.stands()).toEqual([["question", LINE]]);
	});

	it("takes the question back where that reply says nothing is left for them", async () => {
		await session.ends(ASK);

		await session.stopped(NOTHING);

		expect(session.stands()).toEqual([]);
		expect(session.logged("away-ask-taken-back")).toHaveLength(1);
		expect(session.did()).toEqual([{ did: "took back" }]);
	});

	it("says the Blocked: that reply closed on", async () => {
		await session.stopped(BLOCKED);

		expect(session.stands()).toEqual([["blocked", "the deploy key to turn."]]);
		expect(session.did()).toEqual([{ did: "said blocked" }]);
	});

	it("ends the question a line of theirs was written to where that reply asks it no more", async () => {
		await session.ends(ASK);
		await session.types("the first of the two");

		await session.stopped(PLAIN);

		expect(session.stands()).toEqual([]);
		expect(session.did()).toEqual([{ did: "took back" }]);
	});

	it("says it did nothing where that reply leaves what stands as it is", async () => {
		await session.ends(ASK);

		await session.stopped(PLAIN);

		expect(session.stands()).toEqual([["question", LINE]]);
		expect(session.did()).toEqual([{ did: "nothing" }]);
	});

	it("starts no wait to carry on, as after any stop", async () => {
		session.running.push({ id: "j27", kind: "bash", label: "the eval tests" });

		await session.stopped("Waiting on j27.");

		expect(session.jobs, "nothing is sent back to a stopped run").toEqual([]);
	});

	it.each([
		["cut short", "Two ways on.\n\nNeeds you: say whi", "aborted"],
		["ended to call a tool", ASK, "toolUse"],
		["failed", ASK, "error"],
	])(
		"judges nothing of a last reply that was %s",
		async (_how, text, reason) => {
			await session.stopped(text, reason);

			expect(session.stands()).toEqual([]);
			expect(session.did()).toEqual([]);
		},
	);

	it("judges nothing where the run said no words", async () => {
		await session.ends(ASK);

		await session.fire("agent_end", { messages: [] });
		await session.fire("agent_settled", { aborted: true });

		expect(session.stands()).toEqual([["question", LINE]]);
		expect(session.did()).toEqual([]);
	});
});

describe("a run that ends naming a job still running and that nothing is left for them", () => {
	it("takes the question back at once, though it is sent back to say where things stand", async () => {
		await session.ends(ASK);
		session.running.push({ id: "j27", kind: "bash", label: "the eval tests" });

		await session.ends("Waiting on j27.\n\nNeeds you: nothing");

		expect(session.jobs, "sent back for the job").toHaveLength(1);
		expect(session.stands()).toEqual([]);
	});
});

describe("a run stopped from outside its window, its last reply whole, its person away", () => {
	beforeEach(async () => {
		await session.leaves();
	});

	it("lists the ask that reply closed on, and sends the run back for nothing", async () => {
		stoppingFromOutside();

		await session.stopped(ASK);

		expect(isAway(), "a compaction's stop is not their return").toBe(true);
		expect(session.stands()).toEqual([["question", LINE]]);
		expect(session.jobs, "the run is left where it ended").toEqual([]);
		expect(session.did()).toEqual([{ did: "raised", away: true }]);
	});

	it("says the Blocked: that reply closed on", async () => {
		stoppingFromOutside();

		await session.stopped(BLOCKED);

		expect(session.stands()).toEqual([["blocked", "the deploy key to turn."]]);
		expect(session.jobs).toEqual([]);
		expect(session.did()).toEqual([{ did: "said blocked", away: true }]);
	});

	it("leaves a run that closed on no line where it ended", async () => {
		stoppingFromOutside();

		await session.stopped(PLAIN);

		expect(
			session.jobs,
			"sending it back waits for a stop told from their key",
		).toEqual([]);
		expect(session.did()).toEqual([{ did: "nothing", away: true }]);
	});

	it("takes their own stop for their return, as before", async () => {
		await session.stopped(ASK);

		expect(isAway(), "Escape is the person, here").toBe(false);
		expect(session.did()).toEqual([]);
	});
});
