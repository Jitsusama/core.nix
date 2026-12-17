/**
 * An ask an absence kept is taken up again by a start of its session.
 *
 * The absence keeps the ask a reply ended on in memory alone, and a
 * lay of the harness restarts every host while the person is away:
 * the session that started again held no ask, was sent back in words
 * that named none, and rested on an ask no list held.
 */

import {
	createEventBus,
	type ExtensionAPI,
	type ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	forgottenAsk,
	takeUpAtStart,
} from "../../../extensions/away-workflow/forgotten-ask.ts";
import type { AbsentJudge } from "../../../extensions/away-workflow/here.ts";
import awayWorkflow from "../../../extensions/away-workflow/index.ts";
import {
	NOTHING_RUN,
	type RunSummary,
} from "../../../extensions/away-workflow/keep-going.ts";
import type { CarriedAsk } from "../../../extensions/away-workflow/settle-first.ts";
import { resetAway, restore } from "../../../lib/internal/away/state.ts";
import { forgetWants, onWants } from "../../../lib/internal/session/wants.ts";

/** Nothing reaches a desktop from here. */
vi.mock("../../../lib/internal/away/notify.ts", () => ({
	notify: async () => ({ id: 1 }),
	withdrawNotice: async () => true,
}));

const T0 = Date.parse("2026-12-17T02:10:00.000Z");
const AT = new Date(T0).toISOString();
const ASK = "Two ways on.\n\nNeeds you: say which of the two.";
const LINE = "say which of the two.";
const KEPT = { lastText: ASK, endedAt: T0 };

/** A reply as a session's log holds one that ended by itself. */
const reply = (text: string, at = T0) => ({
	type: "message",
	message: {
		role: "assistant",
		stopReason: "stop",
		timestamp: at,
		durationMs: 0,
		content: [{ type: "text", text }],
	},
});
const custom = (customType: string, data: unknown) => ({
	type: "custom",
	customType,
	data,
});
/** What the log says was done with the ask. */
const carried = (did: string, asked = LINE, endedAt = AT) =>
	custom("away-ask-carried", { asked, endedAt, did });
/** The absence as the log says it stood: begun at `since`, or over. */
const absence = (since?: string) =>
	custom("away-state", { held: [], decided: [], ...(since ? { since } : {}) });
/** A log in which an absence's send-back named the ask, and what came after. */
const log = (...after: unknown[]) => [
	absence(AT),
	reply(ASK),
	carried("away"),
	...after,
];

describe("the ask a session's log says an absence kept", () => {
	it("is its reply, as of when that reply ended", () => {
		expect(forgottenAsk(log())).toEqual(KEPT);
	});

	it("is kept through replies that neither ended nor replaced it", () => {
		const after = [reply("Told the peer.", T0 + 5_000), absence(AT)];

		expect(forgottenAsk(log(...after))).toEqual(KEPT);
	});

	it("is its line alone where the log no longer holds its reply", () => {
		expect(forgottenAsk([carried("away")])).toEqual({
			lastText: `Needs you: ${LINE}`,
			endedAt: T0,
		});
	});

	it.each([
		"raised",
		"stood",
		"told",
		"sent-back",
		"weighed-at-return",
		"at-return",
	])("is none once the log says it was %s", (did) => {
		expect(forgottenAsk(log(carried(did)))).toBeUndefined();
	});

	it.each([
		"Done: the goal is met.",
		"Waiting: on the merge of the pull.",
		"Blocked: say which of the two.",
		"A peer answered it.\n\nNeeds you: nothing",
		"Needs you: say when.",
	])("is none once a later reply ended %j", (text) => {
		expect(forgottenAsk(log(reply(text, T0 + 5_000)))).toBeUndefined();
	});

	it("is none once it was taken back, or the session saw its person return", () => {
		const taken = custom("away-ask-taken-back", { said: LINE });

		expect(forgottenAsk(log(taken))).toBeUndefined();
		expect(forgottenAsk(log(absence()))).toBeUndefined();
	});

	it("is the newest the log names, and none where it names none", () => {
		const other = "Needs you: say when.";
		const later = new Date(T0 + 9_000).toISOString();
		const newer = [
			carried("raised"),
			reply(other, T0 + 9_000),
			carried("away", "say when.", later),
		];

		expect(forgottenAsk(log(...newer))).toEqual({
			lastText: other,
			endedAt: T0 + 9_000,
		});
		expect(forgottenAsk([absence(AT), reply(ASK)])).toBeUndefined();
	});
});

describe("a session that starts on a log whose absence kept an ask", () => {
	/** A session somebody reads, on `entries`, and what its start did. */
	const desk = (entries: () => readonly unknown[]) => {
		const listed: unknown[] = [];
		const logged: CarriedAsk[] = [];
		const told: string[] = [];
		let restored = 0;
		const here = {
			restore: () => {
				restored += 1;
			},
			earlier: (ran: RunSummary) =>
				ran.earlierAsk && { ...ran.earlierAsk, asked: LINE, stood: false },
			earlierBlocked: () => undefined,
			settled: (_ctx: unknown, text: string, at?: number) => {
				listed.push([text, at]);
			},
		};
		const ctx = {
			hasUI: true,
			isIdle: () => true,
			sessionManager: { getBranch: entries },
		} as unknown as ExtensionContext;
		const by: AbsentJudge = {
			log: (entry) => {
				logged.push(entry);
			},
			tell: (text) => {
				told.push(text);
			},
			answered: () => {},
		};
		const run = takeUpAtStart(here, ctx, NOTHING_RUN, by);
		return { run, listed, logged, told, restored: () => restored };
	};

	beforeEach(() => resetAway());
	afterEach(() => resetAway());

	it("lists it from when its reply ended while its person is away, and tells the session", () => {
		restore({ since: AT, held: [], decided: [] });

		const start = desk(() => log());

		expect(start.listed).toEqual([[ASK, T0]]);
		expect(start.logged).toEqual([{ asked: LINE, endedAt: AT, did: "raised" }]);
		expect(start.told).toEqual([
			`This session rests with a question for the person: "${LINE}".`,
		]);
		expect(start.run).toBe(NOTHING_RUN);
		expect(start.restored()).toBe(1);
	});

	it("lists nothing where they are back, and keeps it for the next run to be judged with", () => {
		const start = desk(() => log());

		expect(start.listed).toEqual([]);
		expect(start.told).toEqual([]);
		expect(start.run.earlierAsk).toEqual({ ...KEPT, absent: true });
	});

	it("takes up what stands and no ask where the log kept none, or can't be read", () => {
		restore({ since: AT, held: [], decided: [] });
		const none = desk(() => log(carried("raised")));
		const unread = desk(() => {
			throw new Error("no history");
		});

		for (const start of [none, unread]) {
			expect(start.listed).toEqual([]);
			expect(start.run).toBe(NOTHING_RUN);
			expect(start.restored()).toBe(1);
		}
	});

	it("is read by the session's own start, which lists it and says so in the log", async () => {
		vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
		forgetWants();
		const entries: unknown[] = log();
		const events = createEventBus();
		const said: unknown[] = [];
		const unbind = onWants(events, (want) => said.push([want.kind, want.said]));
		type Handler = (event: unknown, ctx: unknown) => unknown;
		const handlers = new Map<string, Handler>();
		const pi = {
			events,
			on: (name: string, handler: Handler) => {
				handlers.set(name, handler);
			},
			registerCommand: () => {},
			registerTool: () => {},
			sendMessage: () => {},
			appendEntry: (customType: string, data: unknown) =>
				entries.push(custom(customType, data)),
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
			ui: { setStatus: () => {}, notify: () => {}, theme: { fg: () => "" } },
		};
		awayWorkflow(pi as unknown as ExtensionAPI);

		await handlers.get("session_start")?.({ reason: "startup" }, ctx);
		await handlers.get("session_shutdown")?.({ reason: "quit" }, ctx);
		unbind();
		vi.unstubAllEnvs();

		expect(said).toContainEqual(["question", LINE]);
		expect(entries).toContainEqual(carried("raised"));
	});
});
