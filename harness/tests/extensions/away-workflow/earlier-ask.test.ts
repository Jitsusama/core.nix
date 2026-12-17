/**
 * An ask a reply ended on is judged though another reply followed it
 * before the session settled.
 *
 * A run can end more than once before it settles, and a message that
 * waited while a reply was written starts the next at once. On 16
 * December 2026 a session on a room ended a reply on a `Needs you:`
 * line at 23:12:09Z, a peer's message was in its log 35 ms later, and
 * its reply to that peer, 3.6 s on, ended unmarked. Only the last
 * text of a settling was judged, so nothing read the ask: no row rose
 * on its person's list for 3 h 20 min, until the session wrote the
 * line again, while the session took its ask to stand.
 *
 * A reply that ended `Blocked:` with its person not away was lost the
 * same way, and is kept the same way: as of when its own reply ended.
 *
 * An ask written while its person is away was read by nothing either:
 * the session was sent back in words that named no ask, and once the
 * sending back stopped it rested on an ask no list held, which did
 * not rise when they came back.
 */

import { rmSync } from "node:fs";
import {
	createEventBus,
	type ExtensionAPI,
} from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import awayWorkflow from "../../../extensions/away-workflow/index.ts";
import { SETTLE_FIRST_ENTRY } from "../../../extensions/away-workflow/settle-first.ts";
import type { Notice } from "../../../lib/internal/away/notify.ts";
import { resetAway } from "../../../lib/internal/away/state.ts";
import { isRecord } from "../../../lib/internal/record.ts";
import { keptWantsDir } from "../../../lib/internal/session/kept-wants.ts";
import { forgetNoPerson } from "../../../lib/internal/session/no-person.ts";
import {
	forgetWants,
	onWants,
	type WantEvent,
} from "../../../lib/internal/session/wants.ts";
import { announceJobHost, type Job } from "../../../lib/jobs/index.ts";

/** What would have reached the desktop. */
const desktop = vi.hoisted(() => [] as Notice[]);
vi.mock("../../../lib/internal/away/notify.ts", () => ({
	notify: async (notice: Notice) => {
		desktop.push(notice);
		return { id: desktop.length };
	},
	withdrawNotice: async () => true,
}));

/** No move waits for these sessions. */
vi.mock(
	"../../../extensions/away-workflow/held-back.ts",
	async (importOriginal) => ({
		...(await importOriginal<object>()),
		moveWaits: () => false,
		movedOn: () => false,
	}),
);

/**
 * The log entry's name, as the count of asks lost this way reads it
 * from each session's file: a name changed here breaks that count.
 */
const EARLIER_ASK_ENTRY = "away-ask-carried";

/** When the reply that asks ends. */
const T0 = Date.parse("2026-12-16T23:12:09.000Z");

const ASK = "Two ways on.\n\nNeeds you: say which of the two.";
const LINE = "say which of the two.";
const TO_PEER = "Told the peer where its branch stands.";
const BLOCKED = "The key is theirs alone.\n\nBlocked: the deploy key to turn.";
const BLOCK = "the deploy key to turn.";
const BLOCK_MARKED = "Blocked: the deploy key to turn.";

type Handler = (event: unknown, ctx: unknown) => unknown;

const disposers: (() => unknown)[] = [];

/** A reply as pi's messages hold one that ended by itself. */
const reply = (text: string, more: Record<string, unknown> = {}) => ({
	role: "assistant",
	stopReason: "stop",
	timestamp: Date.now(),
	durationMs: 0,
	content: [{ type: "text", text }],
	...more,
});

/**
 * A session at a desk, its wants, its log and what it was sent back
 * with; one nobody reads where `read` is false.
 */
function session(read = true) {
	const handlers = new Map<string, Handler[]>();
	const events = createEventBus();
	const entries: unknown[] = [];
	const sentBack: string[] = [];
	const told: string[] = [];
	let command: ((args: string, ctx: unknown) => unknown) | undefined;
	const busy = { now: false };
	const wants: WantEvent[] = [];
	let away: ((params: unknown) => Promise<unknown>) | undefined;
	disposers.push(onWants(events, (want) => wants.push(want)));
	disposers.push(
		announceJobHost(events, {
			running: () => [],
			start: (): Job => ({
				id: `j${sentBack.length + 1}`,
				signal: new AbortController().signal,
				finish: (outcome) => {
					sentBack.push(outcome.summary ?? "");
				},
				onDelivered: () => {},
				withdraw: () => false,
			}),
		}),
	);
	const ctx = {
		hasUI: read,
		cwd: "/work/live",
		isIdle: () => !busy.now,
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
	const pi = {
		events,
		on: (name: string, handler: Handler) => {
			handlers.set(name, [...(handlers.get(name) ?? []), handler]);
		},
		registerCommand: (_name: string, its: { handler: typeof command }) => {
			command = its.handler;
		},
		registerTool: (tool: {
			execute: (...args: unknown[]) => Promise<unknown>;
		}) => {
			away = (params) => tool.execute("t1", params, undefined, undefined, ctx);
		},
		sendMessage: (message: { content?: unknown }) => {
			told.push(String(message.content));
		},
		appendEntry: (customType: string, data: unknown) =>
			entries.push({ type: "custom", customType, data }),
	};
	awayWorkflow(pi as unknown as ExtensionAPI);
	const fire = async (name: string, event: unknown = {}) => {
		for (const handler of handlers.get(name) ?? []) await handler(event, ctx);
	};
	disposers.push(() => fire("session_shutdown"));
	/** A run ends on these replies, a message between each two, unsettled. */
	const ends = async (...replies: unknown[]) => {
		const messages = replies.flatMap((one) => [
			{ role: "user", content: [{ type: "text", text: "a peer wrote" }] },
			typeof one === "string" ? reply(one) : one,
		]);
		await fire("agent_end", { messages: messages.slice(1) });
	};
	return {
		fire,
		ends,
		sentBack,
		wants,
		/** The model says its person is leaving. */
		leaves: () => away?.({}),
		/** Their absence ends, by no line typed in this session. */
		isBack: () => command?.("off", ctx),
		/** What the session was told that started no run. */
		told,
		/** Whether a run of its is under way. */
		busy,
		/** Each kind and line said, ended ones as `null`. */
		said: () => wants.map((want) => [want.kind, want.said]),
		/** The question as it stands. */
		question: () => {
			const last = wants.filter((want) => want.kind === "question").at(-1);
			if (!last || last.said === null) throw new Error("no question stands");
			return last;
		},
		/** When the `Blocked:` that stands began. */
		blockedSince: () => {
			const last = wants.filter((want) => want.kind === "blocked").at(-1);
			if (!last || last.said === null) throw new Error("no block stands");
			return last.since;
		},
		/** What its log says of asks an earlier reply ended on. */
		carried: () =>
			entries.flatMap((entry) =>
				isRecord(entry) && entry.customType === EARLIER_ASK_ENTRY
					? [entry.data]
					: [],
			),
		/** How many asks its log says were sent back before they were said. */
		weighed: () =>
			entries.filter(
				(entry) => isRecord(entry) && entry.customType === SETTLE_FIRST_ENTRY,
			).length,
	};
}

/** A session started, its first reply ending at {@link T0}. */
async function started(read = true) {
	const pi = session(read);
	await pi.fire("session_start", { reason: "startup" });
	return pi;
}

/** `seconds` go by. */
const later = (seconds: number) =>
	vi.setSystemTime(Date.now() + seconds * 1000);

beforeEach(() => {
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
	// What becomes of the ask once it is judged is what most of these
	// read, so the send-back before it is off but where it is under test.
	vi.stubEnv("PI_SETTLE_FIRST", "off");
	vi.useFakeTimers({ toFake: ["Date"], now: T0 });
	desktop.splice(0);
	forgetWants();
	forgetNoPerson();
	rmSync(keptWantsDir(), { recursive: true, force: true });
	resetAway();
});

afterEach(async () => {
	for (const dispose of disposers.splice(0)) await dispose();
	vi.unstubAllEnvs();
	vi.useRealTimers();
	resetAway();
});

describe("an ask a reply ended on, with a reply to a peer after it", () => {
	it("is said from when its reply ended, where the next run ended before the session settled", async () => {
		const pi = await started();

		await pi.ends(ASK);
		later(3.6);
		await pi.ends(TO_PEER);
		later(0.1);
		await pi.fire("agent_settled", {});

		expect(pi.said()).toEqual([["question", LINE]]);
		expect(pi.question().since).toBe(new Date(T0).toISOString());
		expect(pi.question().asked).toBe(ASK);
	});

	it("is said where the peer's message was taken up in the run that asked", async () => {
		const pi = await started();

		later(3.7);
		await pi.ends(
			reply(ASK, { timestamp: T0 - 2_000, durationMs: 2_000 }),
			reply(TO_PEER, { timestamp: T0 + 100, durationMs: 3_500 }),
		);
		await pi.fire("agent_settled", {});

		expect(pi.said()).toEqual([["question", LINE]]);
		expect(pi.question().since).toBe(new Date(T0).toISOString());
	});

	it("says in the session's log that it was raised", async () => {
		const pi = await started();

		await pi.ends(ASK, TO_PEER);
		await pi.fire("agent_settled", {});

		expect(pi.carried()).toEqual([
			{ asked: LINE, endedAt: new Date(T0).toISOString(), did: "raised" },
		]);
	});

	it("stands through every reply to a peer after it", async () => {
		const pi = await started();

		await pi.ends(ASK, TO_PEER, "And told a second peer.");
		await pi.fire("agent_settled", {});
		await pi.ends("A third wrote; nothing changed.");
		await pi.fire("agent_settled", {});

		expect(pi.said()).toEqual([["question", LINE]]);
		expect(pi.carried()).toHaveLength(1);
	});

	it("is said once where it stood already, and its log says it stood", async () => {
		const pi = await started();
		await pi.ends(ASK);
		await pi.fire("agent_settled", {});

		later(60);
		await pi.ends(ASK, TO_PEER);
		await pi.fire("agent_settled", {});

		expect(pi.said()).toEqual([["question", LINE]]);
		expect(pi.question().since).toBe(new Date(T0).toISOString());
		expect(pi.carried()).toMatchObject([{ did: "stood" }]);
	});

	it("is not said where a reply after it took it back", async () => {
		const pi = await started();

		await pi.ends(ASK, "The peer settled it.\n\nNeeds you: nothing");
		await pi.fire("agent_settled", {});
		await pi.ends(ASK, "Needs you: nothing", TO_PEER);
		await pi.fire("agent_settled", {});

		expect(pi.said()).toEqual([]);
		expect(pi.carried()).toEqual([]);
	});

	it("gives way to the ask a reply after it ends on", async () => {
		const pi = await started();

		await pi.ends(ASK);
		later(5);
		await pi.ends("Needs you: may I merge it.", TO_PEER);
		await pi.fire("agent_settled", {});

		expect(pi.said()).toEqual([["question", "may I merge it."]]);
		expect(pi.question().since).toBe(new Date(T0 + 5_000).toISOString());
	});

	it("leaves a last reply that ends on a new ask to be judged as it was", async () => {
		const pi = await started();

		await pi.ends(ASK);
		later(5);
		await pi.ends("Needs you: may I merge it.");
		await pi.fire("agent_settled", {});

		expect(pi.said()).toEqual([["question", "may I merge it."]]);
		expect(pi.question().since).toBe(new Date(T0 + 5_000).toISOString());
		expect(pi.carried()).toEqual([]);
	});

	it("leaves a last reply that ends Done:, Waiting: or Blocked: its meaning", async () => {
		const done = await started();
		await done.ends(ASK, "Done: the peer took the first.");
		await done.fire("agent_settled", {});
		expect(done.said()).toEqual([]);
		expect(done.carried()).toEqual([]);

		forgetWants();
		const waiting = await started();
		await waiting.ends(ASK, "Waiting: the peer's merge.");
		await waiting.fire("agent_settled", {});
		expect(waiting.said()).toEqual([]);
		expect(waiting.carried()).toEqual([]);

		forgetWants();
		const blocked = await started();
		await blocked.ends(ASK, "Blocked: the deploy needs their go.");
		await blocked.fire("agent_settled", {});
		expect(blocked.said()).toEqual([["blocked", "the deploy needs their go."]]);
		expect(blocked.carried()).toEqual([]);
	});

	it("is left to the reply to a line of theirs written after it", async () => {
		const pi = await started();

		await pi.ends(ASK);
		later(2);
		await pi.fire("input", { text: "the first", source: "interactive" });
		await pi.ends("Took the first.");
		await pi.fire("agent_settled", {});

		expect(pi.said()).toEqual([]);
		expect(pi.carried()).toEqual([]);
	});

	it("is said though a line of theirs came before the reply that asked", async () => {
		const pi = await started();
		vi.setSystemTime(T0 - 30_000);
		await pi.fire("input", { text: "go on", source: "interactive" });
		vi.setSystemTime(T0);

		await pi.ends(ASK);
		later(3.6);
		await pi.ends(TO_PEER);
		await pi.fire("agent_settled", {});

		expect(pi.said()).toEqual([["question", LINE]]);
		expect(pi.question().since).toBe(new Date(T0).toISOString());
	});

	it("is said through the tools the reply to the peer called", async () => {
		const pi = await started();

		await pi.ends(
			ASK,
			{
				role: "assistant",
				stopReason: "toolUse",
				content: [{ type: "text", text: "Looking." }, { type: "toolCall" }],
			},
			TO_PEER,
		);
		await pi.fire("agent_settled", {});

		expect(pi.said()).toEqual([["question", LINE]]);
	});

	it("is not sent back where the run after it was stopped and pi's event does not say so", async () => {
		vi.stubEnv("PI_SETTLE_FIRST", undefined);
		const pi = await started();

		await pi.ends(ASK);
		await pi.ends(reply("Telling the pe", { stopReason: "aborted" }));
		await pi.fire("agent_settled", {});

		expect(pi.sentBack).toEqual([]);
		expect(pi.said()).toContainEqual(["question", LINE]);
	});

	it("is said, unweighed, where the run after it was stopped", async () => {
		vi.stubEnv("PI_SETTLE_FIRST", undefined);
		const pi = await started();

		await pi.ends(ASK);
		await pi.ends(reply("Telling the pe", { stopReason: "aborted" }));
		await pi.fire("agent_settled", { aborted: true });

		expect(pi.sentBack).toEqual([]);
		expect(pi.said()).toEqual([["question", LINE]]);
		expect(pi.carried()).toMatchObject([{ did: "raised" }]);
	});

	it("reads no ask in words a reply said before it called a tool", async () => {
		const pi = await started();

		await pi.ends(
			{
				role: "assistant",
				stopReason: "toolUse",
				content: [{ type: "text", text: ASK }, { type: "toolCall" }],
			},
			TO_PEER,
		);
		await pi.fire("agent_settled", {});

		expect(pi.said()).toEqual([]);
	});
});

describe("an earlier reply's ask that nothing says to its person yet", () => {
	beforeEach(() => {
		vi.stubEnv("PI_SETTLE_FIRST", undefined);
	});

	it("is sent back once to be weighed, saying which reply asked, and its log says so", async () => {
		const pi = await started();

		await pi.ends(ASK, TO_PEER);
		await pi.fire("agent_settled", {});

		expect(pi.sentBack).toHaveLength(1);
		expect(pi.sentBack[0]).toContain(
			`An earlier reply of yours asks the person: "${LINE}".`,
		);
		expect(pi.sentBack[0]).toContain("mesh_send to need");
		expect(pi.said(), "nothing reached them").toEqual([]);
		expect(pi.weighed()).toBe(1);
		expect(pi.carried()).toEqual([
			{ asked: LINE, endedAt: new Date(T0).toISOString(), did: "sent-back" },
		]);
	});

	it("reaches them as the run that answers writes it, and is not sent back twice", async () => {
		const pi = await started();
		await pi.ends(ASK, TO_PEER);
		await pi.fire("agent_settled", {});

		later(30);
		await pi.ends(ASK);
		await pi.fire("agent_settled", {});

		expect(pi.sentBack).toHaveLength(1);
		expect(pi.said()).toEqual([["question", LINE]]);
	});

	it("is said from when its reply ended where that reply answered the send-back", async () => {
		const pi = await started();
		vi.setSystemTime(T0 - 60_000);
		await pi.ends(ASK);
		await pi.fire("agent_settled", {});
		vi.setSystemTime(T0);

		await pi.ends(ASK);
		later(3.6);
		await pi.ends(TO_PEER);
		await pi.fire("agent_settled", {});

		expect(pi.sentBack, "weighed once, as a first ask is").toHaveLength(1);
		expect(pi.said()).toEqual([["question", LINE]]);
		expect(pi.question().since).toBe(new Date(T0).toISOString());
		expect(pi.carried()).toMatchObject([{ did: "raised" }]);
	});
});

describe("a `Blocked:` a reply ended on, with a reply to a peer after it", () => {
	it("is said from when its reply ended, where the next run ended before the session settled", async () => {
		const pi = await started();

		await pi.ends(BLOCKED);
		later(3.6);
		await pi.ends(TO_PEER);
		await pi.fire("agent_settled", {});

		expect(pi.said()).toEqual([["blocked", BLOCK]]);
		expect(pi.blockedSince()).toBe(new Date(T0).toISOString());
		expect(pi.carried()).toEqual([
			{
				asked: BLOCK_MARKED,
				endedAt: new Date(T0).toISOString(),
				did: "raised",
			},
		]);
	});

	it("is said where the peer's message was taken up in the run that said it", async () => {
		const pi = await started();

		await pi.ends(BLOCKED, TO_PEER);
		await pi.fire("agent_settled", {});

		expect(pi.said()).toEqual([["blocked", BLOCK]]);
	});

	it("is said once where it stood already, and its log says it stood", async () => {
		const pi = await started();
		await pi.ends(BLOCKED);
		await pi.fire("agent_settled", {});

		later(60);
		await pi.ends(BLOCKED, TO_PEER);
		await pi.fire("agent_settled", {});

		expect(pi.said()).toEqual([["blocked", BLOCK]]);
		expect(pi.carried()).toMatchObject([{ asked: BLOCK_MARKED, did: "stood" }]);
	});

	it("is over where a reply after it ended Done: or Waiting:", async () => {
		const done = await started();
		await done.ends(BLOCKED, "Done: a peer turned it.", TO_PEER);
		await done.fire("agent_settled", {});
		expect(done.said()).toEqual([]);
		expect(done.carried()).toEqual([]);

		forgetWants();
		const waiting = await started();
		await waiting.ends(BLOCKED, "Waiting: the peer's merge.");
		await waiting.fire("agent_settled", {});
		expect(waiting.said()).toEqual([]);
		expect(waiting.carried()).toEqual([]);
	});

	it("gives way to the `Blocked:` a reply after it ends on", async () => {
		const pi = await started();

		await pi.ends(BLOCKED, "Blocked: their word on the plan.", TO_PEER);
		await pi.fire("agent_settled", {});

		expect(pi.said()).toEqual([["blocked", "their word on the plan."]]);
	});

	it("is kept beside the ask the last reply ends on", async () => {
		const asks = await started();
		await asks.ends(BLOCKED, ASK);
		await asks.fire("agent_settled", {});
		expect(asks.said()).toEqual([
			["blocked", BLOCK],
			["question", LINE],
		]);
	});

	it("is kept through a last reply that needs nothing, which ends no block", async () => {
		const nothing = await started();
		await nothing.ends(BLOCKED, "The peer has it.\n\nNeeds you: nothing");
		await nothing.fire("agent_settled", {});
		expect(nothing.said()).toEqual([["blocked", BLOCK]]);
	});

	it("is said with the ask a reply before it ended on, each from its own reply's end", async () => {
		const pi = await started();

		await pi.ends(ASK);
		later(1);
		await pi.ends(BLOCKED);
		later(1);
		await pi.ends(TO_PEER);
		await pi.fire("agent_settled", {});

		expect(pi.said()).toEqual([
			["question", LINE],
			["blocked", BLOCK],
		]);
		expect(pi.question().since).toBe(new Date(T0).toISOString());
		expect(pi.blockedSince()).toBe(new Date(T0 + 1000).toISOString());
	});

	it("is over by a line of theirs written after it", async () => {
		const pi = await started();

		await pi.ends(BLOCKED);
		later(2);
		await pi.fire("input", { text: "turned", source: "interactive" });
		await pi.ends("Deployed.");
		await pi.fire("agent_settled", {});

		expect(pi.said()).toEqual([]);
		expect(pi.carried()).toEqual([]);
	});

	it("is said where the run after it was stopped", async () => {
		const pi = await started();

		await pi.ends(BLOCKED);
		await pi.ends(reply("Telling the pe", { stopReason: "aborted" }));
		await pi.fire("agent_settled", { aborted: true });

		expect(pi.said()).toEqual([["blocked", BLOCK]]);
	});

	it("is left to their absence, which sends the last reply back", async () => {
		const pi = await started();
		await pi.leaves();

		await pi.ends(BLOCKED, TO_PEER);
		await pi.fire("agent_settled", {});

		expect(pi.said()).toEqual([]);
		expect(pi.sentBack).toHaveLength(1);
		expect(pi.carried()).toEqual([]);
	});
});

describe("an earlier reply's ask while its person is away", () => {
	it("is judged by their absence as any reply is, and its log says so", async () => {
		const pi = await started();
		await pi.leaves();

		await pi.ends(ASK, TO_PEER);
		await pi.fire("agent_settled", {});

		expect(pi.said()).toEqual([]);
		expect(pi.sentBack).toHaveLength(1);
		expect(pi.sentBack[0]).toContain("`Blocked:` naming what needs the user");
		expect(pi.carried()).toEqual([
			{ asked: LINE, endedAt: new Date(T0).toISOString(), did: "away" },
		]);
	});
});

describe("an ask written while its person is away", () => {
	/** The session's next run ends on `text`, having called no tool. */
	const idles = async (pi: ReturnType<typeof session>, text = TO_PEER) => {
		later(5);
		await pi.ends(text);
		await pi.fire("agent_settled", {});
	};
	const RESTS = `This session rests with a question for the person: "${LINE}".`;
	const WEIGH = `An earlier reply of yours asks the person: "${LINE}". It has not reached them yet.`;
	/** A session whose person left, its first run ended on the ask. */
	const asked = async (read = true) => {
		const pi = await started(read);
		await pi.leaves();
		await pi.ends(ASK);
		await pi.fire("agent_settled", {});
		return pi;
	};

	it("is named in the send-back, which says it reached nobody, and in the log", async () => {
		const last = await asked();

		expect(last.sentBack[0]).toContain(
			`Your last reply asks the person: "${LINE}". It has reached nobody: they are away, and until they are back only a last line starting \`Blocked:\` lists what needs them.`,
		);
		expect(last.said()).toEqual([]);
		expect(last.carried()).toEqual([
			{ asked: LINE, endedAt: new Date(T0).toISOString(), did: "away" },
		]);
	});

	it("is listed from when its reply ended once the sending back stops, and the notice says so", async () => {
		const pi = await asked();

		await idles(pi);
		expect(pi.said(), "still sent back").toEqual([]);
		await idles(pi);

		expect(pi.sentBack).toHaveLength(2);
		expect(pi.said()).toEqual([["question", LINE]]);
		expect(pi.question().since).toBe(new Date(T0).toISOString());
		expect(pi.carried().at(-1)).toEqual({
			asked: LINE,
			endedAt: new Date(T0).toISOString(),
			did: "raised",
		});
		expect(pi.told.at(-1)).toMatch(RESTS);
		const resting = desktop.find((one) => one.title === "live is resting");
		expect(resting?.body?.slice(0, RESTS.length)).toBe(RESTS);
	});

	it("is listed once, however the session is woken after the sending back stopped", async () => {
		const pi = await started();
		await pi.leaves();
		await idles(pi);
		await idles(pi);
		await idles(pi);
		expect(pi.said(), "stopped with no ask").toEqual([]);

		await idles(pi, ASK);
		await idles(pi);

		expect(pi.sentBack).toHaveLength(2);
		expect(pi.said()).toEqual([["question", LINE]]);
	});

	it.each([
		["A peer answered it.\n\nNeeds you: nothing", []],
		["Blocked: say which of the two.", [["blocked", LINE]]],
	])("gives way to later replies that end %j", async (text, listed) => {
		const pi = await asked();

		await idles(pi, text);
		await idles(pi, text);

		expect(pi.said()).toEqual(listed);
		expect(pi.told.join()).not.toContain("rests with a question");
	});

	it("is sent back to be weighed as their absence ends with no run under way", async () => {
		vi.stubEnv("PI_SETTLE_FIRST", undefined);
		const pi = await asked();

		await pi.isBack();

		expect(pi.said(), "no row as they return").toEqual([]);
		expect(pi.sentBack.at(-1)).toContain(WEIGH);
		expect(pi.carried().at(-1)).toMatchObject({ did: "weighed-at-return" });

		await idles(pi, ASK);
		expect(pi.said()).toEqual([["question", LINE]]);
		expect(pi.carried().at(-1)).toMatchObject({ did: "asked-at-return" });
	});

	it("is listed as they return only where it cannot be sent back, and says so", async () => {
		const pi = await asked();
		await pi.isBack();

		expect(pi.said()).toEqual([["question", LINE]]);
		expect(pi.carried().at(-1)).toMatchObject({ did: "at-return" });
	});

	it("waits for a run sent back over it that works as their absence ends", async () => {
		vi.stubEnv("PI_SETTLE_FIRST", undefined);
		const pi = await asked();
		pi.busy.now = true;
		await pi.isBack();
		expect(pi.said(), "while it works").toEqual([]);

		pi.busy.now = false;
		await idles(pi);

		expect(pi.sentBack.at(-1)).toContain(WEIGH);
		expect(pi.carried().at(-1)).toMatchObject({ did: "weighed-at-return" });
	});

	it("is not listed where that run took it back", async () => {
		const pi = await asked();
		pi.busy.now = true;
		await pi.isBack();
		await idles(pi, "A peer answered it.\n\nNeeds you: nothing");

		expect(pi.said()).toEqual([]);
		expect(pi.sentBack).toHaveLength(1);
	});

	it("is told to a session nobody reads, which can list nothing", async () => {
		const pi = await asked(false);

		await idles(pi);
		await idles(pi);

		expect(pi.said()).toEqual([]);
		expect(pi.told).toContain(
			`Your ask "${LINE}" reached nobody: no person reads this session.`,
		);
		expect(pi.carried().at(-1)).toMatchObject({ asked: LINE, did: "told" });
	});
});
