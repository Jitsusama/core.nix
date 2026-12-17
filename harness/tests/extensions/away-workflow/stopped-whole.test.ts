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
 *
 * That session's log holds the reply, ended by itself, as the last
 * message of its run, with the compaction's entry next: pi adds no
 * message of its own for such a stop, which is the shape these cases
 * fire.
 */

import { rmSync } from "node:fs";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { QUIET_MS } from "../../../extensions/away-workflow/carry-on.ts";
import awayWorkflow from "../../../extensions/away-workflow/index.ts";
import {
	forgetLookEnder,
	forgetLookTeller,
	raiseLook,
} from "../../../extensions/mesh-workflow/look-want.ts";
import { machineAwayPath } from "../../../lib/internal/away/machine.ts";
import {
	isAway,
	resetAway,
	setProgressSource,
	stoppingFromOutside,
} from "../../../lib/internal/away/state.ts";
import { PERSON_TALKED } from "../../../lib/internal/priority/typed.ts";
import { keptWantsDir } from "../../../lib/internal/session/kept-wants.ts";
import {
	forgetWants,
	onWants,
	sessionWants,
	type WantEvent,
} from "../../../lib/internal/session/wants.ts";
import { announceJobHost, type RunningJob } from "../../../lib/jobs/index.ts";
import { fakePi } from "../../support/fake-pi.ts";
import { lookAt } from "../mesh-workflow/support/looks.ts";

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
const DONE = "All of it is in.\n\nDone: the pieces are merged.";
/** A plan with items still open, which a `Done:` is challenged over once. */
const OPEN_PLAN = { document: "PLAN-9", done: 1, total: 4, next: "Docs" };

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
	/**
	 * A reply the model finished, or one cut as `stopReason` says,
	 * after the tool calls `calls` counts.
	 */
	const reply = (text: string, stopReason = "stop", calls = 0) => ({
		role: "assistant",
		stopReason,
		content: [
			...Array.from({ length: calls }, () => ({
				type: "toolCall",
				name: "bash",
			})),
			{ type: "text", text },
		],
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
		/**
		 * A run whose last reply is `text`, ended as `stopReason` says
		 * after `calls` tool calls and with `after` taken up behind it,
		 * is settled by pi as stopped.
		 */
		async stopped(
			text: string,
			stopReason = "stop",
			after: unknown[] = [],
			calls = 0,
		) {
			const messages = [reply(text, stopReason, calls), ...after];
			await fire("agent_end", { messages });
			await fire("agent_settled", { aborted: true });
		},
		/** The run under way lays a look they can answer, at `page`. */
		lays: (page: string) =>
			raiseLook(
				lookAt(page, {
					at: new Date().toISOString(),
					choices: [
						{ value: "go", label: "Go Ahead" },
						{ value: "wait", label: "Not Yet" },
					],
				}),
				() => undefined,
				sessionWants(),
			),
		/** Their words from the launcher, written now, which end no absence. */
		talks: () =>
			pi.events.emit(PERSON_TALKED, { at: new Date().toISOString() }),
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
	vi.useRealTimers();
	setProgressSource(undefined);
	forgetLookTeller();
	forgetLookEnder();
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

	it("sends no bare wait back, as after any stop", async () => {
		session.running.push({ id: "j27", kind: "bash", label: "the eval tests" });

		await session.stopped("Waiting on j27.");

		expect(session.jobs, "nothing is sent back to a stopped run").toEqual([]);
	});

	it("waits out no quiet stretch to carry on with the plan", async () => {
		vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
		setProgressSource(() => OPEN_PLAN);

		await session.stopped(PLAIN, "stop", [], 1);
		vi.advanceTimersByTime(QUIET_MS);

		expect(session.jobs, "a stopped run carries on with nothing").toEqual([]);
		expect(session.did()).toEqual([{ did: "nothing" }]);
	});

	it("takes the question back where that reply ends the work", async () => {
		await session.ends(ASK);

		await session.stopped(DONE);

		expect(session.stands()).toEqual([]);
		expect(session.did()).toEqual([{ did: "took back" }]);
	});

	it("says once the ask an earlier reply of the settling closed on", async () => {
		await session.fire("agent_end", {
			messages: [
				{
					role: "assistant",
					stopReason: "stop",
					content: [{ type: "text", text: ASK }],
				},
			],
		});

		await session.stopped(PLAIN);

		expect(session.stands()).toEqual([["question", LINE]]);
		expect(session.did()).toEqual([{ did: "raised" }]);
	});

	// Read as stopped, the ask would be said to nobody: the worse wrong.
	it("raises the ask though a line was taken up after it and cut before any word", async () => {
		const line = {
			role: "user",
			content: [{ type: "text", text: "and then?" }],
		};

		await session.stopped(ASK, "stop", [line]);

		expect(session.stands()).toEqual([["question", LINE]]);
	});

	it("says nothing more where pi settles as stopped again with no run between", async () => {
		await session.stopped(ASK);

		await session.fire("agent_settled", { aborted: true });

		expect(session.stands()).toEqual([["question", LINE]]);
		expect(session.did()).toEqual([{ did: "raised" }]);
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

	it("judges nothing where the run's last reply holds no words", async () => {
		await session.ends(ASK);

		await session.stopped(" \n");

		expect(session.stands()).toEqual([["question", LINE]]);
		expect(session.did()).toEqual([]);
	});

	it("judges nothing where the run said nothing at all", async () => {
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
	/** What the log says of a run left where it would have been sent back. */
	const left = (did: string) => [{ did, away: true, unsent: true }];

	it("lists the ask that reply closed on, and sends the run back for nothing", async () => {
		await session.leaves();
		stoppingFromOutside();

		await session.stopped(ASK);

		expect(isAway(), "a compaction's stop is not their return").toBe(true);
		expect(session.stands()).toEqual([["question", LINE]]);
		expect(session.jobs, "the run is left where it ended").toEqual([]);
		expect(session.did()).toEqual(left("raised"));
	});

	it("says the Blocked: that reply closed on", async () => {
		await session.leaves();
		stoppingFromOutside();

		await session.stopped(BLOCKED);

		expect(session.stands()).toEqual([["blocked", "the deploy key to turn."]]);
		expect(session.jobs).toEqual([]);
		expect(session.did()).toEqual(left("said blocked"));
	});

	it("takes the question back where that reply says nothing is left for them", async () => {
		await session.ends(ASK);
		await session.leaves();
		stoppingFromOutside();

		await session.stopped(NOTHING);

		expect(session.stands()).toEqual([]);
		expect(session.logged("away-ask-taken-back")).toHaveLength(1);
		expect(session.did()).toEqual(left("took back"));
	});

	it("ends the question their words from the launcher were written to where that reply asks it no more", async () => {
		await session.ends(ASK);
		await session.leaves();
		session.talks();
		stoppingFromOutside();

		await session.stopped(PLAIN);

		expect(isAway(), "their words from the launcher end no absence").toBe(true);
		expect(session.stands()).toEqual([]);
		expect(session.did()).toEqual(left("took back"));
	});

	it("leaves a run that closed on no line where it ended, and says a send-back went unsent", async () => {
		await session.leaves();
		stoppingFromOutside();

		await session.stopped(PLAIN);

		expect(
			session.jobs,
			"sending it back waits for a stop told from their key",
		).toEqual([]);
		expect(session.did()).toEqual(left("nothing"));
	});

	it("says no send-back went unsent where the run would have rested", async () => {
		await session.leaves();
		stoppingFromOutside();

		await session.stopped(DONE);

		expect(session.did()).toEqual([{ did: "nothing", away: true }]);
	});

	it("spends no challenge on a Done: it never sent back", async () => {
		setProgressSource(() => OPEN_PLAN);
		await session.leaves();
		stoppingFromOutside();
		await session.stopped(DONE);
		expect(session.jobs, "left where it ended").toEqual([]);

		await session.ends(DONE);

		expect(session.jobs, "the next Done: is still challenged").toHaveLength(1);
		expect(session.jobs[0]).toContain("still has 3 open items");
	});

	it("takes their own stop for their return, and lists what that reply asked", async () => {
		await session.leaves();

		await session.stopped(ASK);

		expect(isAway(), "Escape is the person, here").toBe(false);
		expect(session.stands()).toEqual([["question", LINE]]);
		expect(session.did()).toEqual([{ did: "raised" }]);
	});

	// Read as stopped first, the mark came off as a stopped run's does
	// and the reply was judged as answering no marked question.
	it("settles by that reply the question their launcher words were written to, at their own stop", async () => {
		await session.ends(ASK);
		await session.leaves();
		session.talks();

		await session.stopped(PLAIN);

		expect(isAway(), "Escape is the person, here").toBe(false);
		expect(session.stands()).toEqual([]);
		expect(session.did()).toEqual([{ did: "took back" }]);
	});

	// Read as stopped first, the run's start was lost, so the look it
	// raised was not found and the one ask stood in two rows.
	it("keeps the ask that reply made through a look in the look's one row, at their own stop", async () => {
		await session.leaves();
		// A look is its run's by the clock, which the case moves itself.
		vi.useFakeTimers({ toFake: ["Date"], now: Date.now() + 1000 });
		session.lays("https://example.test/pull/7");
		vi.setSystemTime(Date.now() + 1000);

		await session.stopped(ASK);

		expect(isAway(), "Escape is the person, here").toBe(false);
		expect(session.stands().map(([kind]) => kind)).toEqual(["approval"]);
		expect(
			session.logged("away-ask-folded").map((one) => one.data),
			"the reply was judged, its ask kept under the look",
		).toEqual([
			{
				asked: LINE,
				look: { kind: "page", target: "https://example.test/pull/7" },
			},
		]);
	});

	// A room's run is stopped by its node and its peers too, so a stop
	// there says nothing of its person: they stay away, the run left.
	it("reads a room's unmarked stop as no return of theirs, and leaves the run where it ended", async () => {
		vi.stubEnv("MYCELIUM_WORKER_SOCKET", "/run/node/worker.sock");
		await session.leaves();

		await session.stopped(ASK);

		expect(isAway(), "a room's stop says nothing of them").toBe(true);
		expect(session.stands()).toEqual([["question", LINE]]);
		expect(session.jobs, "the run is left where it ended").toEqual([]);
		expect(session.did()).toEqual(left("raised"));
	});

	it("takes their own stop of a reply cut short for their return alone", async () => {
		await session.leaves();

		await session.stopped("Two ways on.\n\nNeeds you: say whi", "aborted");

		expect(isAway(), "Escape is the person, here").toBe(false);
		expect(session.stands()).toEqual([]);
		expect(session.did()).toEqual([]);
	});
});
