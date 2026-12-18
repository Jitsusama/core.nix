/**
 * An ask an absence kept is taken up again by a start of its session.
 *
 * The absence keeps the ask a reply ended on in memory alone, and a
 * lay of the harness restarts every host while the person is away:
 * the session that started again held no ask, was sent back in words
 * that named none, and rested on an ask no list held. With its
 * person back at the start it is sent back once to weigh the ask,
 * as a return's is, and waits on no next run that may not come.
 */

import { rmSync } from "node:fs";
import {
	createEventBus,
	type ExtensionAPI,
	type ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { AbsentJudge } from "../../../extensions/away-workflow/earlier-ask.ts";
import {
	forgottenAsk,
	keptBeforeStart,
	takeUpAtStart,
} from "../../../extensions/away-workflow/forgotten-ask.ts";
import awayWorkflow from "../../../extensions/away-workflow/index.ts";
import {
	NOTHING_RUN,
	type RunSummary,
} from "../../../extensions/away-workflow/keep-going.ts";
import {
	type CarriedAsk,
	freshSettleFirst,
	settleFirstText,
} from "../../../extensions/away-workflow/settle-first.ts";
import {
	machineAwayPath,
	publishMachineWord,
} from "../../../lib/internal/away/machine.ts";
import { resetAway, restore } from "../../../lib/internal/away/state.ts";
import { forgetWants, onWants } from "../../../lib/internal/session/wants.ts";

/** Nothing reaches a desktop from here. */
vi.mock("../../../lib/internal/away/notify.ts", () => ({
	notify: async () => ({ id: 1 }),
	withdrawNotice: async () => true,
}));

/** Whether a move waits for the session, as its presence would say. */
const move = vi.hoisted(() => ({ waits: false }));
vi.mock(
	"../../../extensions/away-workflow/held-back.ts",
	async (importOriginal) => ({
		...(await importOriginal<object>()),
		moveWaits: () => move.waits,
	}),
);

const T0 = Date.parse("2026-12-17T02:10:00.000Z");
const AT = new Date(T0).toISOString();
const ASK = "Two ways on.\n\nNeeds you: say which of the two.";
const LINE = "say which of the two.";
const KEPT = { lastText: ASK, endedAt: T0 };
/** What a session is sent back with to weigh an earlier reply's ask. */
const WEIGH = settleFirstText(LINE, true);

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
	/**
	 * A session somebody reads, on `entries`, and what its start did:
	 * at rest unless a run is under way, with no question standing
	 * unless one `stands`.
	 */
	const desk = (
		entries: () => readonly unknown[],
		{ idle = true, stands = false } = {},
	) => {
		const listed: unknown[] = [];
		const logged: CarriedAsk[] = [];
		const told: string[] = [];
		const weighed: unknown[] = [];
		const memory = freshSettleFirst();
		let restored = 0;
		const here = {
			restore: () => {
				restored += 1;
			},
			asksAnew: () => (stands ? undefined : LINE),
			earlier: (ran: RunSummary) =>
				ran.earlierAsk && { ...ran.earlierAsk, asked: LINE, stood: false },
			earlierBlocked: () => undefined,
			// A judged ask is handed whole, with what its settling may
			// have changed; these cases read its words alone.
			settled: (_ctx: unknown, ran: { lastText: string }, at?: number) => {
				listed.push([ran.lastText, at]);
			},
		};
		const ctx = {
			hasUI: true,
			isIdle: () => idle,
			sessionManager: { getBranch: entries, getSessionId: () => "live" },
		} as unknown as ExtensionContext;
		const by: AbsentJudge = {
			log: (entry) => {
				logged.push(entry);
			},
			tell: (text) => {
				told.push(text);
			},
			answered: () => {},
			weigh: (text, asked) => {
				weighed.push([text, asked]);
			},
		};
		const kept = keptBeforeStart(ctx);
		const run = takeUpAtStart(here, ctx, NOTHING_RUN, by, memory, kept);
		const did = { listed, logged, told, weighed, memory };
		return { run, ...did, restored: () => restored };
	};

	beforeEach(() => resetAway());
	afterEach(() => {
		resetAway();
		move.waits = false;
		rmSync(machineAwayPath(), { force: true });
		vi.unstubAllEnvs();
	});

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

	it("is sent back once to weigh it where they are back, and lists nothing", () => {
		const start = desk(() => log());

		expect(start.weighed).toEqual([[WEIGH, LINE]]);
		expect(WEIGH).toContain(
			`An earlier reply of yours asks the person: "${LINE}". It has not reached them yet.`,
		);
		expect(start.logged).toEqual([
			{ asked: LINE, endedAt: AT, did: "weighed-at-return" },
		]);
		expect(start.listed).toEqual([]);
		expect(start.told).toEqual([]);
		expect(start.run).toBe(NOTHING_RUN);
		// The run that answers is sent back no more: its ask reaches them.
		expect(start.memory).toEqual({ sentBack: true });
	});

	it("rides a run under way as they are back, to be judged as it settles", () => {
		const start = desk(() => log(), { idle: false });

		expect(start.weighed).toEqual([]);
		expect(start.logged).toEqual([]);
		expect(start.listed).toEqual([]);
		expect(start.run.earlierAsk).toEqual({ ...KEPT, absent: true });
	});

	it.each<[string, () => { stands?: boolean }]>([
		[
			"settling first is off",
			() => {
				vi.stubEnv("PI_SETTLE_FIRST", "off");
				return {};
			},
		],
		[
			"a move waits for the session",
			() => {
				move.waits = true;
				return {};
			},
		],
		["a question of the session's stands", () => ({ stands: true })],
	])(
		"is listed as they are back where it can't be sent back: %s",
		(_why, set) => {
			const start = desk(() => log(), set());

			expect(start.weighed).toEqual([]);
			expect(start.listed).toEqual([[ASK, T0]]);
			expect(start.logged).toEqual([
				{ asked: LINE, endedAt: AT, did: "at-return" },
			]);
			expect(start.memory).toEqual({ sentBack: false });
		},
	);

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

	/**
	 * A session of the extension itself on a log whose absence kept the
	 * ask, on a machine its person sits at: what it lists, sends and
	 * writes down as `events` reach it, ending as it shuts down. Each
	 * is a session of its own, so none takes up what another listed.
	 */
	let sessions = 0;
	const live = async (
		events: readonly (readonly [name: string, event: unknown])[],
	): Promise<{ said: unknown[]; sent: unknown[]; entries: unknown[] }> => {
		vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
		forgetWants();
		sessions += 1;
		const session = `live-${sessions}`;
		const entries: unknown[] = log();
		const bus = createEventBus();
		const said: unknown[] = [];
		const sent: unknown[] = [];
		const unbind = onWants(bus, (want) => said.push([want.kind, want.said]));
		type Handler = (event: unknown, ctx: unknown) => unknown;
		// Every one registered, in order, as pi tells them.
		const handlers = new Map<string, Handler[]>();
		const pi = {
			events: bus,
			on: (name: string, handler: Handler) => {
				handlers.set(name, [...(handlers.get(name) ?? []), handler]);
			},
			registerCommand: () => {},
			registerTool: () => {},
			sendMessage: (message: unknown, how: unknown) => {
				sent.push([message, how]);
			},
			appendEntry: (customType: string, data: unknown) =>
				entries.push(custom(customType, data)),
		};
		const ctx = {
			hasUI: true,
			cwd: `/work/${session}`,
			isIdle: () => true,
			sessionManager: {
				getBranch: () => entries,
				getEntries: () => entries,
				getSessionId: () => session,
			},
			ui: { setStatus: () => {}, notify: () => {}, theme: { fg: () => "" } },
		};
		awayWorkflow(pi as unknown as ExtensionAPI);

		const ends = ["session_shutdown", { reason: "quit" }] as const;
		for (const [name, event] of [...events, ends])
			for (const handler of handlers.get(name) ?? []) await handler(event, ctx);
		unbind();
		return { said, sent, entries };
	};
	const STARTS = ["session_start", { reason: "startup" }] as const;
	/** The message a start sends its session back with, starting a run. */
	const WEIGHS = [
		{ customType: "away-weigh-kept", content: WEIGH, display: true },
		{ triggerTurn: true },
	];

	it("is read by the session's own start, which lists it and says so in the log", async () => {
		const { said, sent, entries } = await live([STARTS]);

		expect(said).toContainEqual(["question", LINE]);
		expect(entries).toContainEqual(carried("raised"));
		expect(sent).not.toContainEqual(WEIGHS);
	});

	it("is sent back by a start that hears the machine say they are back, and lists nothing", async () => {
		publishMachineWord(undefined, new Date(T0 + 60_000));

		const { said, sent, entries } = await live([STARTS]);

		expect(sent).toContainEqual(WEIGHS);
		expect(said).toEqual([]);
		expect(entries).toContainEqual(carried("weighed-at-return"));
		expect(entries).toContainEqual(
			custom("away-settle-first", { asked: LINE }),
		);
		// Read once that start heard of their return, the log says it over.
		expect(forgottenAsk(entries)).toBeUndefined();
	});

	it("reaches them once the run that answers a start's send-back still asks", async () => {
		publishMachineWord(undefined, new Date(T0 + 60_000));
		const answer = { messages: [reply(ASK, T0 + 90_000).message] };

		const { said, entries } = await live([
			STARTS,
			["agent_end", answer],
			["agent_settled", {}],
		]);

		expect(said).toEqual([["question", LINE]]);
		expect(entries).toContainEqual(
			carried("asked-at-return", LINE, new Date(T0 + 90_000).toISOString()),
		);
	});
});
