/**
 * While its person is away, a session's `Blocked:` stands through a
 * run no line of theirs began.
 *
 * On 18 December 2026 a session stood `Blocked:` on its person from
 * 12:42:22Z, the person away. A peer's question began a run there at
 * 13:21:02Z, whose last reply ended 13:26:00Z on `Waiting:`, and the
 * block left their list 4.6 s later. It closed on `Blocked:` again at
 * 13:40:35Z: for 14 minutes a want of theirs was off their list with
 * no word of theirs, since an absence makes every run end on one of
 * three words and a run that only answers a peer reaches for
 * `Waiting:`.
 */

import { rmSync } from "node:fs";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	BLOCK_STOOD_ENTRY,
	saysBlockOver,
} from "../../../../extensions/away-workflow/block-stands.ts";
import awayWorkflow from "../../../../extensions/away-workflow/index.ts";
import {
	type Absence,
	afterRun,
	freshMemory,
	MAX_IDLE_RUNS,
} from "../../../../extensions/away-workflow/keep-going.ts";
import { AWAY_TOOL } from "../../../../extensions/away-workflow/tool-words.ts";
import { machineAwayPath } from "../../../../lib/internal/away/machine.ts";
import { isAway, resetAway } from "../../../../lib/internal/away/state.ts";
import { PERSON_TALKED } from "../../../../lib/internal/priority/typed.ts";
import { keptWantsDir } from "../../../../lib/internal/session/kept-wants.ts";
import {
	forgetWants,
	onWants,
	type WantEvent,
} from "../../../../lib/internal/session/wants.ts";
import { announceJobHost } from "../../../../lib/jobs/index.ts";
import { fakePi } from "../../../support/fake-pi.ts";

const LINE = "the deploy key to turn.";
const BLOCKED = `The key is theirs alone.\n\nBlocked: ${LINE}`;
const TO_PEER = "Told the peer where its branch stands.";
const WAITING = `${TO_PEER}\n\nWaiting: on the peer's answer to my question.`;
const DONE = `${TO_PEER}\n\nDone: the peer has what it asked for.`;
const ASK = `${TO_PEER}\n\nNeeds you: say which of the two.`;
const OVER_WAITING =
	"The peer turned the key.\n\nWaiting: no longer blocked, the peer turned the key; on its merge.";
const OVER_DONE =
	"The peer turned the key.\n\nDone: no longer blocked, the peer turned the key and the deploy is out.";

/** What a handler said beside a run's start, where it said anything. */
function saidBy(answer: unknown): string[] {
	if (typeof answer !== "object" || answer === null) return [];
	if (!("message" in answer)) return [];
	const { message } = answer;
	if (typeof message !== "object" || message === null) return [];
	const content = "content" in message ? message.content : undefined;
	return typeof content === "string" ? [content] : [];
}

/** A session at a desk: what its wants say, its log, what it was sent back with. */
function desk() {
	const pi = fakePi();
	const wants: WantEvent[] = [];
	const jobs: string[] = [];
	const offWants = onWants(pi.events, (want) => wants.push(want));
	const offJobs = announceJobHost(pi.events, {
		running: () => [],
		start: () => ({
			id: `j${jobs.length + 1}`,
			signal: new AbortController().signal,
			finish: (outcome) => void jobs.push(outcome.summary ?? ""),
			onDelivered: () => {},
			withdraw: () => false,
		}),
	});
	// One under way holds a message, so what changes is said beside a run.
	const log: unknown[] = [{ type: "message", id: "m1" }];
	const ctx = {
		hasUI: true,
		cwd: "/work",
		isIdle: () => true,
		sessionManager: {
			getBranch: () => log,
			getEntries: () => log,
			getSessionId: () => "0199cccc-0000-7000-8000-00000000000c",
		},
		ui: {
			setStatus() {},
			notify() {},
			theme: { fg: (_: string, s: string) => s },
		},
	};
	awayWorkflow(pi);
	const fire = async (name: string, event: unknown = {}) => {
		const answers: unknown[] = [];
		for (const handler of pi.recorded.handlers.get(name) ?? [])
			answers.push(await handler(event, ctx));
		return answers;
	};
	// Each after a tool call, so no run counts as idle.
	const reply = (text: string) => ({
		role: "assistant",
		stopReason: "stop",
		content: [
			{ type: "toolCall", name: "bash" },
			{ type: "text", text },
		],
	});
	/** A run begins and ends on `text`, settling as any does. */
	const ends = async (text: string) => {
		await fire("agent_start");
		await fire("agent_end", { messages: [reply(text)] });
		await fire("agent_settled", {});
	};
	return {
		fire,
		ends,
		/** A run is about to start: what the session is told beside it. */
		async told() {
			const event = {
				messageType: "user",
				systemPromptOptions: { sections: {} },
			};
			return (await fire("before_agent_start", event)).flatMap(saidBy);
		},
		off: () => [offWants(), offJobs()],
		/** How many times the session was sent back to work. */
		sentBack: () => jobs.length,
		/** What it was last sent back with. */
		lastSentBack: () => jobs.at(-1) ?? "",
		/** Their words from the launcher, written now, which end no absence. */
		talks: () =>
			pi.events.emit(PERSON_TALKED, { at: new Date().toISOString() }),
		/** Each want that stands, as its kind and its line. */
		stands() {
			const last = new Map<string, string | null>();
			for (const want of wants) last.set(want.kind, want.said);
			return [...last].filter(([, said]) => said !== null);
		},
		/** How often the block was said or ended. */
		blockEvents: () => wants.filter((want) => want.kind === "blocked").length,
		/** What the log says of each run a block stood through. */
		stood: () =>
			pi.recorded.entries
				.filter((one) => one.customType === BLOCK_STOOD_ENTRY)
				.map((one) => one.data),
		/**
		 * The person leaves, and the session comes to rest blocked: once
		 * sent back for having nothing to wake it, it says its line again.
		 */
		async restsBlocked() {
			const tool = pi.recorded.tools.find((one) => one.name === "away");
			if (!tool) throw new Error("away tool not registered");
			await tool.execute(
				"t1",
				{ goal: "carry on" },
				undefined,
				undefined,
				ctx as never,
			);
			await ends(BLOCKED);
			await ends(BLOCKED);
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
	await session.restsBlocked();
});

afterEach(async () => {
	await session.fire("session_shutdown");
	session.off();
	vi.unstubAllEnvs();
	resetAway();
	rmSync(machineAwayPath(), { force: true });
	rmSync(keptWantsDir(), { recursive: true, force: true });
});

describe("a run a peer's message began, their person away and a block standing", () => {
	it("rests blocked on their list before the peer writes", () => {
		expect(isAway(), "their person is away").toBe(true);
		expect(session.stands()).toEqual([["blocked", LINE]]);
		expect(session.sentBack(), "once, for nothing to wake it").toBe(1);
	});

	// The case counted on 18 December 2026.
	it("leaves the block on their list where its reply ends Waiting: with no word of the block", async () => {
		const before = session.blockEvents();

		await session.ends(WAITING);

		expect(session.stands()).toEqual([["blocked", LINE]]);
		expect(session.blockEvents(), "neither ended nor said anew").toBe(before);
		expect(session.sentBack(), "it rests on the block that stands").toBe(1);
	});

	it("leaves it where the reply ends Done: with no word of the block", async () => {
		await session.ends(DONE);

		expect(session.stands()).toEqual([["blocked", LINE]]);
		expect(session.sentBack()).toBe(1);
	});

	it("lets the reply end unmarked, the block standing, and sends nothing back", async () => {
		await session.ends(TO_PEER);
		await session.ends(TO_PEER);
		await session.ends(TO_PEER);

		expect(session.stands()).toEqual([["blocked", LINE]]);
		expect(session.sentBack(), "no run is sent back for ending so").toBe(1);
	});

	it("takes the block down where a Waiting: line says it is blocked no longer", async () => {
		await session.ends(OVER_WAITING);

		expect(session.stands()).toEqual([]);
	});

	it("takes it down where a Done: line says so", async () => {
		await session.ends(OVER_DONE);

		expect(session.stands()).toEqual([]);
	});

	it("sends back a reply that asks them something, as before, the block standing", async () => {
		await session.ends(ASK);

		expect(session.stands()).toEqual([["blocked", LINE]]);
		expect(session.sentBack()).toBe(2);
		expect(session.lastSentBack()).toContain("say which of the two.");
		expect(session.lastSentBack(), "told what stands").toContain(LINE);
	});

	it("says in the log each run the block stood through, and how that run ended", async () => {
		await session.ends(TO_PEER);
		await session.ends(WAITING);
		await session.ends(OVER_WAITING);

		expect(session.stood()).toEqual([
			{ block: LINE, ended: "unmarked" },
			{ block: LINE, ended: "waiting" },
		]);
	});
});

describe("a run their own words began, their person away and a block standing", () => {
	it("takes the block down where its reply ends Waiting:, as before", async () => {
		session.talks();

		await session.ends(WAITING);

		expect(isAway(), "their words from the launcher end no absence").toBe(true);
		expect(session.stands()).toEqual([]);
		expect(session.stood()).toEqual([]);
	});

	it("is sent back where its reply ends unmarked, as before", async () => {
		session.talks();

		await session.ends(TO_PEER);

		expect(session.sentBack()).toBe(2);
	});
});

describe("what a session is told as a run starts, their person away and a block standing", () => {
	it("is its block's line and how a reply to a peer is held to it, once", async () => {
		const first = await session.told();
		const second = await session.told();

		expect(first).toHaveLength(1);
		expect(first[0]).toContain("The user is away");
		expect(first[0]).toContain(`stands on the person's list: "${LINE}"`);
		expect(first[0]).toContain("may end unmarked");
		expect(first[0]).toContain("only where that line says `no longer blocked`");
		expect(first[0]).toContain("A reply to a line of theirs ends on one of");
		expect(second, "said once while it stands").toEqual([]);
	});

	it("is that they are away alone once the block is over", async () => {
		await session.told();
		await session.ends(OVER_DONE);

		const after = await session.told();

		expect(after).toHaveLength(1);
		expect(after[0]).toContain("The user is away");
		expect(after[0]).not.toContain(LINE);
	});
});

describe("the words that take a standing block down", () => {
	it.each([
		"Waiting: no longer blocked, the peer turned the key; on its merge.",
		"Done: the peer turned the key, so this is no longer blocked.",
		"**Done:** No longer blocked: the deploy is out.",
	])("are read on a Done: or Waiting: last line: %j", (last) => {
		const over = saysBlockOver(`Answered the peer.\n\n${last}`);

		expect(over, "read as the block's end").toBe(true);
	});

	it.each([
		["a Waiting: line that says nothing of it", WAITING],
		["a Done: line that says nothing of it", DONE],
		["the words above the last line", `No longer blocked.\n\n${WAITING}`],
		["the words on no ending", "The work is no longer blocked."],
		["a Blocked: line", "Blocked: no longer blocked on the key, on the go."],
		[
			"a line that says it is still blocked",
			"Waiting: on the peer; still blocked.",
		],
	])("are not read in %s", (_what, text) => {
		expect(saysBlockOver(text), "read as the block's end").toBe(false);
	});

	it("are taught by the away tool in one line, as the reader takes them", () => {
		const taught = AWAY_TOOL.promptGuidelines.filter((one) =>
			one.includes("no longer blocked"),
		);
		const literal = /`(no longer blocked)`/.exec(taught[0] ?? "")?.[1] ?? "";

		expect(taught).toHaveLength(1);
		expect(taught[0]).toMatch(/^While away, a `Blocked:` of yours stands /);
		expect(taught[0]).toContain("may end unmarked");
		expect(taught[0]).toContain("is not sent back");
		expect(
			saysBlockOver(`Waiting: ${literal}, a peer settled it.`),
			"the taught words, read as the block's end",
		).toBe(true);
		expect(AWAY_TOOL.description).toContain(
			"but for a reply to a peer or to background work while a `Blocked:` of yours stands",
		);
	});
});

describe("the verdict on a run that settles while a block stands, no line of theirs having begun it", () => {
	const ABSENCE: Absence = {
		since: "2026-10-12T22:00:00.000Z",
		held: 0,
		wakers: [],
		block: LINE,
	};
	const ran = (lastText: string, toolCalls = 1) => ({
		lastText,
		toolCalls,
		aborted: false,
	});
	const RESTS = { kind: "rest", why: "block stands" };

	it.each([
		["unmarked", TO_PEER],
		["Waiting: with nothing set to wake it", WAITING],
		["Done:", DONE],
		[
			"Needs you: nothing",
			`${TO_PEER}\n\nNeeds you: nothing, the peer has it.`,
		],
	])("rests on the block where its reply ends %s", (_how, text) => {
		expect(afterRun(ran(text), ABSENCE, freshMemory())).toEqual(RESTS);
	});

	it("counts no such run as idle, however many say nothing new", () => {
		const memory = freshMemory();

		for (let run = 0; run <= MAX_IDLE_RUNS; run += 1)
			expect(afterRun(ran(TO_PEER, 0), ABSENCE, memory)).toEqual(RESTS);
		expect(memory).toMatchObject({ idleRuns: 0, nudges: 0, stopped: false });
	});

	it("sends back a reply that asks, naming the ask and the block that stands", () => {
		const verdict = afterRun(ran(ASK), ABSENCE, freshMemory());

		const text = verdict.kind === "nudge" ? verdict.text : "";
		expect(text).toContain("say which of the two.");
		expect(text).toContain(`stands on the person's list: "${LINE}"`);
	});

	it("judges a reply that says the block is over as any run is, and says no block stands", () => {
		const verdict = afterRun(ran(OVER_WAITING), ABSENCE, freshMemory());

		const text = verdict.kind === "nudge" ? verdict.text : "";
		expect(text).toContain(
			"You ended with Waiting:, but nothing is set to wake",
		);
		expect(text).not.toContain("stands on the person's list");
	});

	it("judges a reply that ends on a Blocked: line of its own as any run is", () => {
		const other = "Blocked: the go for the second deploy.";

		const verdict = afterRun(ran(other), ABSENCE, freshMemory());

		expect(verdict.kind, "sent back once, with nothing to wake it").toBe(
			"nudge",
		);
	});

	it("sends an unmarked run back where no block stands", () => {
		const { block: _none, ...absence } = ABSENCE;

		expect(afterRun(ran(TO_PEER), absence, freshMemory()).kind).toBe("nudge");
	});
});
