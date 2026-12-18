/**
 * A session carried, or begun again, while it rests on an ask to its
 * person lands resting. On 18 December 2026 a session that rested on a
 * `Needs you:` line was carried to another machine: the words its node
 * started it with began a run, which said the ask again and was sent
 * back twice by the person's absence, so the ask's count moved and a
 * `Blocked:` rose beside the question, for one ask nobody had answered.
 */

import { rmSync } from "node:fs";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import awayWorkflow from "../../../../extensions/away-workflow/index.ts";
import {
	LANDED_RESTING_MESSAGE,
	LANDING_RUN_BEGINS_MS,
	SAID_AGAIN_ENTRY,
} from "../../../../extensions/away-workflow/lands-resting.ts";
import { machineAwayPath } from "../../../../lib/internal/away/machine.ts";
import { resetAway } from "../../../../lib/internal/away/state.ts";
import {
	carriedWants,
	type KeptWant,
	keptWantsDir,
	standingWants,
	writeKept,
} from "../../../../lib/internal/session/kept-wants.ts";
import {
	forgetWants,
	onWants,
	type WantEvent,
} from "../../../../lib/internal/session/wants.ts";
import { announceJobHost, type Job } from "../../../../lib/jobs/index.ts";
import { fakePi } from "../../../support/fake-pi.ts";

const SESSION = "0199aaaa-0000-7000-8000-00000000000b";
/** When its question first stood, on the machine it left. */
const FIRST = new Date(Date.now() - 27 * 60_000).toISOString();
const ASK = "merge it now, or hold it for the release?";
/** The reply that asked it, kept with it. */
const ASKED = `The head is ready.\n\nNeeds you: ${ASK}`;
const QUESTION: KeptWant = {
	kind: "question",
	said: ASK,
	asked: ASKED,
	since: FIRST,
};
const BLOCK = "the release needs their sign-in";
/** What a node starts a session it carried with (mycelium's `carry_on`). */
const CARRIED =
	"[Automated message, no human input: pi-carry carried this session " +
	"here from kestrel.] Carry on from where you left off: " +
	"your plan's next open item.";
/** What the launcher says to a session it opened again (`Sessions.qml`). */
const REOPENING =
	"Reopen Them All in the launcher reached this session, one it listed " +
	"to bring back, which says nothing of when or why it was listed";
/** What the launcher starts such a session with. */
const REOPENED =
	`[Automated message, no human input: ${REOPENING}.] Carry on from ` +
	"where you left off: your plan's next open item.";
/** The same laid as a steer for one that already runs, as a steer reads. */
const REOPENED_STEER =
	"[Automated message, no human input: said by this machine's mycelium " +
	`node, not the person's steer.]\n\n${REOPENING}. Carry on from where ` +
	"you left off: your plan's next open item.";
/** Another telling of the carry's program, of trees that stayed behind. */
const TREES_LEFT =
	"[Automated message, no human input: said by this machine's pi-carry, " +
	"not the person's steer.]\n\nThis session arrived on this machine " +
	"without some of the local branches 2 trees held on kestrel.";
/** What the carry's own program tells a session of its arrival, as a steer reads. */
const ARRIVED =
	"[Automated message, no human input: said by this machine's pi-carry, " +
	"not the person's steer.]\n\nThis session arrived here, and 1 older " +
	"log of it on this machine was left where it was: /logs/older.jsonl. " +
	"Carry on where you left off, and say so to the person where it " +
	"matters to what they do next.";

/** A want that stands, as its launcher hears it. */
type Stands = Extract<WantEvent, { readonly said: string }>;

/** The extension on the session, with what it says, lays and sends back. */
function activate() {
	const pi = fakePi();
	const entries: unknown[] = [];
	const at = { idle: true };
	const ctx = {
		hasUI: true,
		cwd: "/work/live",
		isIdle: () => at.idle,
		sessionManager: {
			getBranch: () => entries,
			getEntries: () => entries,
			getSessionId: () => SESSION,
		},
		ui: {
			setStatus: () => {},
			notify: () => {},
			theme: { fg: (_colour: string, text: string) => text },
		},
	};
	const wants: WantEvent[] = [];
	const unlisten = onWants(pi.events, (want) => wants.push(want));
	/** What each send-back said, as the job host was handed it. */
	const sentBack: string[] = [];
	const unhost = announceJobHost(pi.events, {
		running: () => [],
		start: (): Job => ({
			id: `j${sentBack.length + 1}`,
			signal: new AbortController().signal,
			finish: (outcome) => {
				sentBack.push(outcome.summary);
			},
			onDelivered: () => {},
			withdraw: () => false,
		}),
	});
	awayWorkflow(pi);
	const fire = async (name: string, event: unknown = {}) => {
		const answers: unknown[] = [];
		for (const handler of pi.recorded.handlers.get(name) ?? []) {
			answers.push(await handler(event, ctx));
		}
		return answers;
	};
	return {
		fire,
		at,
		sentBack,
		stop: async () => {
			await fire("session_shutdown");
			unlisten();
			unhost();
		},
		/** The question or the block as last said standing. */
		standing: (kind: "question" | "blocked") =>
			wants
				.filter((want): want is Stands => want.said !== null)
				.filter((want) => want.kind === kind)
				.at(-1),
		/** Every want said since the session was made, by kind. */
		said: (kind: string) => wants.filter((want) => want.kind === kind),
		/** The arrival lines laid to be read, and how each was sent. */
		laid: () =>
			pi.recorded.sentWith
				.filter((one) => one.message.customType === LANDED_RESTING_MESSAGE)
				.map((one) => [String(one.message.content), one.options?.deliverAs]),
		/** How often the log says an ask was said again at a landing. */
		saidAgain: () =>
			pi.recorded.entries.filter((one) => one.customType === SAID_AGAIN_ENTRY)
				.length,
		/** A line pi reads, and whether it began a run. */
		async reads(text: string, source = "interactive") {
			const answers = await fire("input", { text, source });
			const held = answers.some(
				(answer) =>
					typeof answer === "object" &&
					answer !== null &&
					"action" in answer &&
					answer.action === "handled",
			);
			return held ? "no run" : "a run";
		},
		/** The person says they are leaving. */
		async leaves() {
			const tool = pi.recorded.tools.find((one) => one.name === "away");
			if (!tool) throw new Error("away tool not registered");
			const params = { goal: "carry on with the plan" };
			await tool.execute("t1", params, undefined, undefined, ctx as never);
		},
		/** A run ends on `text`. */
		async runEnds(text: string) {
			await fire("agent_start");
			await fire("agent_end", {
				messages: [
					{
						role: "assistant",
						stopReason: "stop",
						content: [{ type: "text", text }],
					},
				],
			});
			await fire("agent_settled");
		},
	};
}

let session: ReturnType<typeof activate>;

/** Start a session here that was carried with `kept` standing. */
async function lands(kept: readonly KeptWant[]) {
	writeKept(SESSION, kept);
	session = activate();
	await session.fire("session_start", { reason: "startup" });
}

beforeEach(() => {
	// A session at a desk, away once its person says so.
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
	// An ask is said as its reply ends, with no send-back to weigh it first.
	vi.stubEnv("PI_SETTLE_FIRST", "off");
	forgetWants();
	rmSync(keptWantsDir(), { recursive: true, force: true });
	resetAway();
	rmSync(machineAwayPath(), { force: true });
});

afterEach(async () => {
	await session.stop();
	vi.useRealTimers();
	vi.unstubAllEnvs();
	resetAway();
	rmSync(machineAwayPath(), { force: true });
	rmSync(keptWantsDir(), { recursive: true, force: true });
});

describe("a session carried while it rests on an ask to its person", () => {
	it("begins no run on the words its node starts it with", async () => {
		await lands([QUESTION]);

		expect(await session.reads(CARRIED)).toBe("no run");
	});

	it("is laid those words to read with its next turn, beside the ask that stands", async () => {
		await lands([QUESTION]);

		await session.reads(CARRIED);

		expect(session.laid()).toEqual([
			[expect.stringContaining(CARRIED), "nextTurn"],
		]);
		expect(session.laid()[0]?.[0]).toContain(ASK);
	});

	it("says its ask once, as the question it was, and nothing beside it", async () => {
		await lands([QUESTION]);

		await session.reads(CARRIED);

		expect(session.said("question")).toHaveLength(1);
		expect(session.standing("question")).toMatchObject({ since: FIRST });
		expect(session.said("blocked")).toEqual([]);
		expect(session.sentBack).toEqual([]);
	});

	it("keeps its ask's kind, start and raising from the machine it left", async () => {
		vi.useFakeTimers({ toFake: ["Date"] });
		session = activate();
		await session.fire("session_start", { reason: "startup" });
		await session.runEnds(ASKED);
		const left = session.standing("question");
		const carried = carriedWants(standingWants(SESSION));
		await session.stop();
		// The machine it lands on makes its wants anew, minutes on.
		forgetWants();
		rmSync(keptWantsDir(), { recursive: true, force: true });
		vi.setSystemTime(Date.now() + 150_000);

		await lands(carried);
		await session.reads(CARRIED);

		const landed = session.standing("question");
		expect(left?.ask?.raised, "it was counted where it left").toBeTypeOf(
			"number",
		);
		expect([landed?.kind, landed?.since, landed?.ask?.raised]).toEqual([
			"question",
			left?.since,
			left?.ask?.raised,
		]);
		expect(session.said("blocked")).toEqual([]);
	});

	it("rests on a `Blocked:` it was carried with the same way", async () => {
		await lands([{ kind: "blocked", said: BLOCK, since: FIRST }]);

		expect(await session.reads(CARRIED)).toBe("no run");
		expect(session.laid()[0]?.[0]).toContain(BLOCK);
	});

	it("begins no run on what the carry's program tells it of its arrival", async () => {
		await lands([QUESTION]);

		expect(await session.reads(ARRIVED, "extension")).toBe("no run");
		expect(session.laid()).toEqual([
			[expect.stringContaining(ARRIVED), "nextTurn"],
		]);
	});

	it.each([
		["starts it with", REOPENED, "interactive"],
		["steers it with as it runs", REOPENED_STEER, "extension"],
	])(
		"begins no run on the words the launcher %s",
		async (_how, line, source) => {
			await lands([QUESTION]);

			expect(await session.reads(line, source)).toBe("no run");
		},
	);

	it("begins no run on any other telling of the carry's program", async () => {
		await lands([QUESTION]);

		expect(await session.reads(TREES_LEFT, "extension")).toBe("no run");
	});
});

describe("a session that lands as it did before", () => {
	it("begins its run where it rests on no ask", async () => {
		await lands([]);

		expect(await session.reads(CARRIED)).toBe("a run");
		expect(session.laid()).toEqual([]);
	});

	it("begins its run where what it kept is an answer to be read, which asks nothing", async () => {
		await lands([{ ...QUESTION, answered: true }]);

		expect(await session.reads(CARRIED)).toBe("a run");
	});

	it("begins a run on a line its person types, whatever it rests on", async () => {
		await lands([QUESTION]);

		expect(await session.reads("merge it now")).toBe("a run");
		expect(session.laid()).toEqual([]);
	});

	it("begins a run on any other line a program wrote", async () => {
		await lands([QUESTION]);
		const reports =
			"[Automated message, no human input: background work is reporting.]\n\n[j1] done";

		expect(await session.reads(reports, "extension")).toBe("a run");
	});

	it("takes the words into a run already under way", async () => {
		await lands([QUESTION]);
		session.at.idle = false;

		expect(await session.reads(CARRIED)).toBe("a run");
		expect(session.laid()).toEqual([]);
	});
});

describe("a run that begins at a landing all the same, its person away", () => {
	/** Land away with the question standing and a run under way. */
	async function landsWorking() {
		await lands([QUESTION]);
		await session.leaves();
		session.at.idle = false;
		await session.reads(CARRIED);
		session.at.idle = true;
	}

	it("is sent back by nothing where it ends on the ask that stands", async () => {
		await landsWorking();

		await session.runEnds(`Carried on.\n\nNeeds you: ${ASK}`);

		expect(session.sentBack).toEqual([]);
		expect(session.said("blocked")).toEqual([]);
		expect(session.said("question")).toHaveLength(1);
	});

	it("counts the ask said again in its log, once", async () => {
		await landsWorking();

		await session.runEnds(`Carried on.\n\nNeeds you: ${ASK}`);
		await session.runEnds(`Still so.\n\nNeeds you: ${ASK}`);

		expect(session.saidAgain()).toBe(1);
	});

	it("is sent back as any run is where it ends on no ask", async () => {
		await landsWorking();

		await session.runEnds("Carried on with the plan.");

		expect(session.sentBack).toHaveLength(1);
		expect(session.saidAgain()).toBe(0);
	});

	it("is sent back by nothing where what waited on it began the run as it landed", async () => {
		vi.useFakeTimers({ toFake: ["Date"] });
		await lands([QUESTION]);
		await session.leaves();
		await session.reads(CARRIED);
		vi.setSystemTime(Date.now() + 5_000);

		await session.runEnds(`Answered the peer.\n\nNeeds you: ${ASK}`);

		expect(session.sentBack).toEqual([]);
		expect(session.saidAgain()).toBe(1);
	});

	it("is judged as any run is where it began long after the landing", async () => {
		vi.useFakeTimers({ toFake: ["Date"] });
		await lands([QUESTION]);
		await session.leaves();
		await session.reads(CARRIED);
		vi.setSystemTime(Date.now() + LANDING_RUN_BEGINS_MS + 1);

		await session.runEnds(`A peer wrote.\n\nNeeds you: ${ASK}`);
		await session.runEnds(`Another did.\n\nNeeds you: ${ASK}`);

		expect(session.sentBack).not.toEqual([]);
		expect(session.saidAgain()).toBe(0);
	});

	it("rests on the `Blocked:` that stands, said again word for word", async () => {
		await lands([{ kind: "blocked", said: BLOCK, since: FIRST }]);
		await session.leaves();
		session.at.idle = false;
		await session.reads(CARRIED);
		session.at.idle = true;

		await session.runEnds(`Carried on.\n\nBlocked: ${BLOCK}`);

		expect(session.sentBack).toEqual([]);
		expect(session.saidAgain()).toBe(1);
		expect(session.standing("blocked")).toMatchObject({ since: FIRST });
		expect(session.said("blocked")).toHaveLength(1);
	});
});

describe("a run that begins at a landing with its person here", () => {
	it("counts the ask it says again and leaves it the ask it was", async () => {
		await lands([QUESTION]);
		session.at.idle = false;
		await session.reads(CARRIED);
		session.at.idle = true;
		const before = session.standing("question")?.ask?.raised;

		await session.runEnds(`Carried on.\n\nNeeds you: ${ASK}`);

		expect(session.saidAgain()).toBe(1);
		expect(session.standing("question")).toMatchObject({
			since: FIRST,
			ask: { raised: before },
		});
	});

	it("counts nothing where no arrival came while an ask stood", async () => {
		await lands([QUESTION]);

		await session.runEnds(`A peer wrote.\n\nNeeds you: ${ASK}`);

		expect(session.saidAgain()).toBe(0);
	});
});

// Such an ask is no ask to rest on: its person answered it, the run
// their line began was cut by the carry or the start, and only a
// reply settles it. Held, the arrival's line left it reading as
// answered with nothing ever said back.
describe("a session that lands with a line of its person's written to its ask, unsettled", () => {
	/** When their line came, on the machine it left. */
	const WROTE = new Date(Date.now() - 4 * 60_000).toISOString();
	const ANSWERED: KeptWant = { ...QUESTION, writtenTo: WROTE };

	it.each([
		["its node starts it with", CARRIED, "interactive"],
		["the launcher starts it with", REOPENED, "interactive"],
		["the carry's program tells it", ARRIVED, "extension"],
	])("begins its run on the words %s", async (_how, line, source) => {
		await lands([ANSWERED]);

		expect(await session.reads(line, source)).toBe("a run");
		expect(session.laid()).toEqual([]);
	});

	it("begins its run where the line was written to its `Blocked:`", async () => {
		await lands([
			{ kind: "blocked", said: BLOCK, since: FIRST, writtenTo: WROTE },
		]);

		expect(await session.reads(CARRIED)).toBe("a run");
	});

	it("still rests on a `Blocked:` no line was written to, beside a question one was", async () => {
		await lands([ANSWERED, { kind: "blocked", said: BLOCK, since: FIRST }]);

		expect(await session.reads(CARRIED)).toBe("no run");
		expect(session.laid()[0]?.[0]).toContain(BLOCK);
	});

	it("has that run's reply settle the ask, which ends", async () => {
		await lands([ANSWERED]);
		await session.reads(CARRIED);

		await session.runEnds("Merged it, as you said.");

		expect(session.said("question").at(-1)).toMatchObject({ said: null });
		expect(standingWants(SESSION)).toEqual([]);
	});

	it("has that run raise the ask anew, once, where it ends on the same ask", async () => {
		await lands([ANSWERED]);
		await session.reads(CARRIED);

		await session.runEnds(`Carried on.\n\nNeeds you: ${ASK}`);

		const anew = session.standing("question");
		expect(session.saidAgain(), "no ask said again at a landing").toBe(0);
		expect(anew).toMatchObject({ said: ASK, firstSince: FIRST });
		expect(anew?.since, "it began anew").not.toBe(FIRST);
		expect(anew, "nobody has written to it").not.toHaveProperty("writtenTo");
	});
});
