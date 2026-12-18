/**
 * The mark of a panel left unanswered, through the ends of its
 * session's runs as away mode judges them.
 *
 * On 18 December a session's panel went unanswered and its mark
 * stood on the person's list; an hour on its reply closed on
 * `Needs you: nothing`, and the mark stood on, a row with nothing to
 * do for it. So a run that settles asking nothing of the person
 * brings the mark down, and one that asks keeps it, read here on the
 * session's bus with the whole extension loaded: the mark is weighed
 * after the run's own ask is said or taken back.
 */

import { rmSync } from "node:fs";
import {
	createEventBus,
	type ExtensionAPI,
} from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import awayWorkflow from "../../../../extensions/away-workflow/index.ts";
import { approvalUnder } from "../../../../lib/guardian/apply.ts";
import { setGuardReportSink } from "../../../../lib/guardian/report.ts";
import {
	resetUnanswered,
	TAKEN_BACK_AFTER_MS,
} from "../../../../lib/guardian/unanswered.ts";
import { machineAwayPath } from "../../../../lib/internal/away/machine.ts";
import type { Notice } from "../../../../lib/internal/away/notify.ts";
import { hold, resetAway } from "../../../../lib/internal/away/state.ts";
import { keptWantsDir } from "../../../../lib/internal/session/kept-wants.ts";
import { forgetNoPerson } from "../../../../lib/internal/session/no-person.ts";
import {
	forgetWants,
	onWants,
	type WantEvent,
} from "../../../../lib/internal/session/wants.ts";
import { declareApproval } from "../../../lib/guardian/declared-approval.ts";

const GUARD = "t-mark-rests";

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

/** What ends each session a case started. */
const disposers: (() => unknown)[] = [];

/** Away mode loaded for a session at a terminal, and what its bus says it wants. */
function activate() {
	const handlers = new Map<string, Handler[]>();
	const events = createEventBus();
	const entries: unknown[] = [];
	const wants: WantEvent[] = [];
	disposers.push(onWants(events, (want) => wants.push(want)));
	let tool: { execute: (...args: unknown[]) => Promise<unknown> } | undefined;
	const pi = {
		events,
		on: (name: string, handler: Handler) => {
			handlers.set(name, [...(handlers.get(name) ?? []), handler]);
		},
		registerCommand: () => {},
		registerTool: (definition: typeof tool) => {
			tool = definition;
		},
		sendMessage: () => {},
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
	awayWorkflow(pi as unknown as ExtensionAPI);
	const fire = async (name: string, event: unknown = {}) => {
		for (const handler of handlers.get(name) ?? []) await handler(event, ctx);
	};
	disposers.push(() => fire("session_shutdown"));
	/** A run that ends with these replies, one after another. */
	const runEnds = async (...texts: string[]) => {
		await fire("agent_start");
		await fire("agent_end", {
			messages: texts.map((text) => ({
				role: "assistant",
				stopReason: "stop",
				content: [{ type: "toolCall" }, { type: "text", text }],
			})),
		});
		await fire("agent_settled", {});
	};
	/** The person leaving, by the model's call. */
	const goAway = () =>
		tool?.execute("t1", { goal: "finish it" }, undefined, undefined, ctx);
	return { fire, runEnds, goAway, wants };
}

/** A guard's panel raised and left for its ten minutes. */
async function leftUnanswered(): Promise<void> {
	const approval = approvalUnder(GUARD, "Send", () => "hi");
	if (approval.kind !== "ask") throw new Error(`it ${approval.kind}, not ask`);
	const asked = approval.asked((closer) => {
		closer.shown?.();
		return new Promise<null>((resolve) => {
			closer.signal.addEventListener("abort", () => resolve(null));
		});
	});
	await vi.advanceTimersByTimeAsync(TAKEN_BACK_AFTER_MS);
	await asked;
}

/** The mark as the bus says it standing, or nothing where it last said the approval ended. */
const markOn = (wants: readonly WantEvent[]) => {
	const last = wants.filter((want) => want.kind === "approval").at(-1);
	return last !== undefined && last.said !== null && "unanswered" in last
		? last
		: undefined;
};

/** Cases run, each a day on: the window's last key outlives a case. */
let cases = 0;

beforeEach(() => {
	vi.useFakeTimers();
	cases += 1;
	vi.setSystemTime(Date.UTC(2031, 8, cases));
	// A room's sessions start away; this one is at a desk.
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
	// What stands once an ask is said is what these read.
	vi.stubEnv("PI_SETTLE_FIRST", "off");
	vi.stubEnv("PI_CARRY_ON", "off");
	setGuardReportSink(() => {});
	declareApproval(GUARD);
	forgetWants();
	forgetNoPerson();
	rmSync(keptWantsDir(), { recursive: true, force: true });
	rmSync(machineAwayPath(), { force: true });
	resetAway();
});

afterEach(async () => {
	for (const dispose of disposers.splice(0)) await dispose();
	vi.useRealTimers();
	vi.unstubAllEnvs();
	setGuardReportSink(undefined);
	resetUnanswered();
	resetAway();
	rmSync(machineAwayPath(), { force: true });
});

describe("the mark of a panel left unanswered, as a run of its session settles", () => {
	it("comes down where the reply says nothing is needed of the person", async () => {
		const pi = activate();
		await pi.fire("session_start");
		await leftUnanswered();
		expect(markOn(pi.wants), "once the panel was taken back").toBeDefined();

		await pi.runEnds("A peer sent the rest.\n\nNeeds you: nothing");

		expect(pi.wants.at(-1)).toEqual({ kind: "approval", said: null });
	});

	it("comes down where the reply ends unmarked and nothing of theirs stands", async () => {
		const pi = activate();
		await pi.fire("session_start");
		await leftUnanswered();

		await pi.runEnds("Carried on with the rest.");

		expect(markOn(pi.wants)).toBeUndefined();
	});

	// The line is left to the approval's row while one stands
	// (go-asked.ts), so no want says it yet: the reply's own words
	// keep the mark.
	it("stays where the reply closes on a line that asks them", async () => {
		const pi = activate();
		await pi.fire("session_start");
		await leftUnanswered();
		const said = pi.wants.length;

		await pi.runEnds("Two ways on.\n\nNeeds you: which of the two?");

		expect(markOn(pi.wants), "the mark").toBeDefined();
		expect(pi.wants.slice(said), "nothing left or rose").toEqual([]);
	});

	it("stays through a reply that ends unmarked while their ask stands, and comes down once a reply takes the ask back", async () => {
		const pi = activate();
		await pi.fire("session_start");
		await pi.runEnds("Two ways on.\n\nNeeds you: which of the two?");
		await leftUnanswered();

		await pi.runEnds("Answered a peer meanwhile.");
		const through = markOn(pi.wants);
		await pi.runEnds("A peer chose.\n\nNeeds you: nothing");

		expect(through, "while the ask stood").toBeDefined();
		expect(pi.wants.slice(-2)).toEqual([
			{ kind: "question", said: null },
			{ kind: "approval", said: null },
		]);
	});

	it("stays where the run rests blocked with them away", async () => {
		const pi = activate();
		await pi.fire("session_start");
		await leftUnanswered();
		await pi.goAway();

		await pi.runEnds("Blocked: their login is needed to go on.");

		expect(markOn(pi.wants)).toBeDefined();
	});

	it("stays where a call is held for their return", async () => {
		const pi = activate();
		await pi.fire("session_start");
		await leftUnanswered();
		await pi.goAway();
		hold({ guard: GUARD, title: "Send" });

		await pi.runEnds("Done: the rest is sent.");

		expect(markOn(pi.wants), "the mark").toBeDefined();
	});

	// A reply to a peer after the one that asked takes no ask back.
	it("stays where an earlier reply of the settling asked them and its last answers a peer", async () => {
		const pi = activate();
		await pi.fire("session_start");
		await leftUnanswered();

		await pi.runEnds(
			"Two ways on.\n\nNeeds you: which of the two?",
			"Told the peer.",
		);

		expect(markOn(pi.wants), "the mark").toBeDefined();
	});
});
