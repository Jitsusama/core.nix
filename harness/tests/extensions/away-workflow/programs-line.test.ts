/**
 * A line a program wrote ends nothing its session asked of the person,
 * though pi reads it the way a typed line comes. On 15 December 2026
 * a session carried to another machine with a question standing was
 * started there with its node's own words, which ended the question;
 * its next reply asked it as one begun then, and its person was rung
 * a second time for the one ask.
 */

import { rmSync } from "node:fs";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import awayWorkflow from "../../../extensions/away-workflow/index.ts";
import { machineAwayPath } from "../../../lib/internal/away/machine.ts";
import { isAway, resetAway } from "../../../lib/internal/away/state.ts";
import {
	keptWantsDir,
	readKept,
	writeKept,
} from "../../../lib/internal/session/kept-wants.ts";
import {
	forgetWants,
	onWants,
	type WantEvent,
	wantId,
} from "../../../lib/internal/session/wants.ts";
import { fakePi } from "../../support/fake-pi.ts";

const SESSION = "0199aaaa-0000-7000-8000-00000000000a";
/** When its question first stood, on the machine it left. */
const FIRST = new Date(Date.now() - 27 * 60_000).toISOString();
const ASK = "merge it now, or hold it for the release?";
/** The reply that asked it, kept with it: its mark is what tells it asks. */
const ASKED = `The head is ready.\n\nNeeds you: ${ASK}`;
/**
 * What a node starts a session it carried with, letter for letter as
 * mycelium's carry says it (`carry_on`), the machine's name apart.
 */
const CARRIED =
	"[Automated message, no human input: pi-carry carried this session " +
	"here from another-machine.] Carry on from where you left off: " +
	"your plan's next open item.";

/** The extension on the session, with each want it says and ends. */
function activate() {
	const pi = fakePi();
	const entries: unknown[] = [];
	const ctx = {
		hasUI: true,
		cwd: "/work/live",
		isIdle: () => true,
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
	awayWorkflow(pi);
	const fire = async (name: string, event: unknown = {}) => {
		for (const handler of pi.recorded.handlers.get(name) ?? []) {
			await handler(event, ctx);
		}
	};
	return {
		fire,
		unlisten,
		/** Each want as its launcher knows it, or its kind once ended. */
		known: () =>
			wants.map((want) =>
				want.said === null
					? `${want.kind} ended`
					: wantId(want.kind, want.since),
			),
		/** A line read the way a typed line comes. */
		reads: (text: string) => fire("input", { text, source: "interactive" }),
		/** The person says they are leaving. */
		async leaves() {
			const tool = pi.recorded.tools.find((one) => one.name === "away");
			if (!tool) throw new Error("away tool not registered");
			const params = { goal: "carry on with the plan" };
			await tool.execute("t1", params, undefined, undefined, ctx as never);
		},
		/** A run ends on `text`. */
		async runEnds(text: string) {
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

beforeEach(() => {
	// A session on a worker machine follows the mark of its person's
	// own machine; this one is at a desk, and away once they say so.
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
	forgetWants();
	rmSync(keptWantsDir(), { recursive: true, force: true });
	resetAway();
	rmSync(machineAwayPath(), { force: true });
	// As an arrival keeps it, before the session's log is placed.
	writeKept(SESSION, [
		{ kind: "question", said: ASK, asked: ASKED, since: FIRST },
	]);
	session = activate();
});

afterEach(async () => {
	await session.fire("session_shutdown");
	session.unlisten();
	vi.unstubAllEnvs();
	resetAway();
	rmSync(machineAwayPath(), { force: true });
	rmSync(keptWantsDir(), { recursive: true, force: true });
});

describe("a question a session was carried with", () => {
	it("stands from when it first did through the words its node starts it with", async () => {
		await session.fire("session_start");

		await session.reads(CARRIED);

		expect(session.known()).toEqual([wantId("question", FIRST)]);
		expect(readKept(SESSION)).toEqual([
			{ kind: "question", said: ASK, asked: ASKED, since: FIRST },
		]);
	});

	it("is the one ask still when the run those words began asks it in other words", async () => {
		await session.fire("session_start");
		await session.reads(CARRIED);

		await session.runEnds(
			"Carried on: the head is still ready.\n\nNeeds you: merge now, or wait?",
		);

		expect(
			new Set(session.known()),
			"one want, known by its first start",
		).toEqual(new Set([wantId("question", FIRST)]));
		expect(readKept(SESSION)).toMatchObject([
			{ kind: "question", said: "merge now, or wait?", since: FIRST },
		]);
	});

	it("is written to by a line the person types, though it opens as a turn of the harness's once did", async () => {
		await session.fire("session_start");

		await session.reads("Verification found nothing wrong: merge it now");

		expect(session.known(), "said again, the want it was").toEqual([
			wantId("question", FIRST),
			wantId("question", FIRST),
		]);
		expect(readKept(SESSION)).toEqual([
			{
				kind: "question",
				said: ASK,
				asked: ASKED,
				since: FIRST,
				writtenTo: expect.any(String),
			},
		]);
	});
});

describe("a session its person is away from, at a desk", () => {
	it("stays away through the words its node starts it with", async () => {
		await session.fire("session_start");
		await session.leaves();

		await session.reads(CARRIED);

		expect(isAway(), "nobody typed them").toBe(true);
	});

	it("is back at a line the person types in it", async () => {
		await session.fire("session_start");
		await session.leaves();

		await session.reads("morning");

		expect(isAway(), "their own line").toBe(false);
	});
});
