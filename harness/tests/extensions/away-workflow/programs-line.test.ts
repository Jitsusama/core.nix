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
import { writtenToText } from "../../../extensions/away-workflow/written-to.ts";
import { RESUME_TEXT } from "../../../lib/compaction/resume.ts";
import { machineAwayPath } from "../../../lib/internal/away/machine.ts";
import { isAway, resetAway } from "../../../lib/internal/away/state.ts";
import { PERSON_TALKED } from "../../../lib/internal/priority/typed.ts";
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
/** The same ask in other words: it opens as the ask does and says more. */
const REWORDED = `${ASK} The head is ready either way.`;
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
		/** What the session was told beside a line of theirs, and how sent. */
		told: () =>
			pi.recorded.sentWith
				.filter((one) => one.message.customType === "away-written-to")
				.map((one) => [one.message.content, one.options?.deliverAs]),
		/** The log's entries on what became of an ask they wrote to. */
		logged: () =>
			pi.recorded.entries
				.filter((one) => one.customType === "away-ask-asked-again")
				.map((one) => one.data),
		/** The data of each log entry of the type `named`. */
		entries: (named: string) =>
			pi.recorded.entries
				.filter((one) => one.customType === named)
				.map((one) => one.data),
		/** A line read the way a typed line comes. */
		reads: (text: string) => fire("input", { text, source: "interactive" }),
		/** Their words from the launcher, written now, which end no absence. */
		talks: () =>
			pi.events.emit(PERSON_TALKED, { at: new Date().toISOString() }),
		/** The person says they are leaving. */
		async leaves() {
			const tool = pi.recorded.tools.find((one) => one.name === "away");
			if (!tool) throw new Error("away tool not registered");
			const params = { goal: "carry on with the plan" };
			await tool.execute("t1", params, undefined, undefined, ctx as never);
		},
		/** A run ends on `text`, having called each tool of `calls`. */
		async runEnds(text: string, calls: readonly string[] = []) {
			const called = calls.map((name) => ({ type: "toolCall", name }));
			await fire("agent_end", {
				messages: [
					{
						role: "assistant",
						stopReason: "stop",
						content: [...called, { type: "text", text }],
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

	it("is the one want still, from its first start, when the run those words began asks another question", async () => {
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
				heardAt: expect.any(String),
			},
		]);
	});

	// On 16 December 2026 a session told by a peer to say its line again
	// said only that the choice was still its person's, and the choice was
	// off their list for forty minutes. It is told with their line.
	it("is said to its session with the line they type, to be read in the turn that answers it", async () => {
		await session.fire("session_start");

		await session.reads("where are we at overall?");

		expect(session.told()).toEqual([[writtenToText(ASK), "nextTurn"]]);
	});

	it("is not said with the words its node starts it with, which no person wrote", async () => {
		await session.fire("session_start");

		await session.reads(CARRIED);

		expect(session.told()).toEqual([]);
	});

	it("says in its log that the reply to their line ended it unmarked, and when their line came", async () => {
		await session.fire("session_start");
		await session.reads("where are we at overall?");
		const wrote = readKept(SESSION)?.[0]?.writtenTo;

		await session.runEnds("Nine of ten are merged; the choice is still yours.");

		expect(session.logged()).toEqual([
			{
				asked: ASK,
				taken: { said: ASK, since: FIRST, at: wrote, by: "word" },
				over: expect.any(String),
				cause: "unmarked",
			},
		]);
	});
});

// On 18 December 2026 an ask its person had answered went back to
// waiting on them, in place and with no bell, as a compaction cut the
// run their answer began. The log now says when each mark came and
// each run that ended with no reply, so what their list showed from
// that second can be counted against it.
describe("the log of a question their line was written to", () => {
	it("says when their line came for it, once, and that the want said bore the mark", async () => {
		await session.fire("session_start");

		await session.reads("where are we at overall?");
		await session.reads("and the other one?");

		const at = readKept(SESSION)?.[0]?.writtenTo;
		expect(session.entries("away-ask-written-to")).toEqual([
			{ kind: "question", asked: ASK, since: FIRST, at },
		]);
		expect(session.entries("away-ask-written-unsaid")).toEqual([]);
	});

	it("says a run that ended with no words was no reply, and leaves the ask reading answered", async () => {
		await session.fire("session_start");
		await session.reads("where are we at overall?");
		const at = readKept(SESSION)?.[0]?.writtenTo;

		await session.runEnds("");

		expect(session.entries("away-ask-no-reply")).toEqual([
			{
				kind: "question",
				asked: ASK,
				since: FIRST,
				at,
				ended: expect.any(String),
				cause: "no words",
			},
		]);
		expect(readKept(SESSION)?.[0]?.writtenTo, "marked still").toBe(at);
		expect(session.known()).not.toContain("question ended");
		expect(session.logged(), "no ask was asked again").toEqual([]);
	});

	// The same day, 17:30:44Z, in a hosted conversation: a whole reply
	// to their line ended, a continuation asked as it settled never ran,
	// and the settling was read as wordless: the ask stood on.
	it("has a reply to their line settle the ask though the settling ends again with nothing said", async () => {
		await session.fire("session_start");
		await session.reads("merge it now");
		const at = readKept(SESSION)?.[0]?.writtenTo;
		await session.fire("agent_end", {
			messages: [
				{
					role: "assistant",
					stopReason: "stop",
					content: [{ type: "text", text: "Merged it, as you said." }],
				},
			],
		});

		await session.fire("agent_end", { messages: [] });
		await session.fire("agent_settled");

		expect(session.known().at(-1)).toBe("question ended");
		expect(session.entries("away-ask-no-reply"), "it was a reply").toEqual([]);
		expect(session.logged()).toMatchObject([
			{ taken: { at, by: "word" }, cause: "unmarked" },
		]);
	});

	// The same day, 18:40 to 18:55Z: a compaction stopped the reply to
	// their line and carried the run on, and the reply it then ended
	// on, with no ask in it, left the question on their list.
	it("has the reply of a run a compaction stopped and carried on answer their line: the ask ends as of it", async () => {
		await session.fire("session_start");
		await session.reads("merge it now");
		const at = readKept(SESSION)?.[0]?.writtenTo;
		await session.fire("agent_end", {
			messages: [
				{
					role: "assistant",
					stopReason: "aborted",
					content: [{ type: "text", text: "Merging it n" }],
				},
			],
		});
		await session.fire("agent_settled", { aborted: true });
		expect(readKept(SESSION)?.[0]?.writtenTo, "marked through the stop").toBe(
			at,
		);

		await session.fire("input", { text: RESUME_TEXT, source: "extension" });
		await session.runEnds("Merged it, as you said.");

		expect(session.known().at(-1)).toBe("question ended");
		expect(readKept(SESSION) ?? [], "no row is left").toEqual([]);
		expect(
			session.entries("away-ask-no-reply"),
			"the stop is logged as no reply",
		).toMatchObject([{ at, cause: "stopped" }]);
		expect(session.logged(), "over, naming their line's second").toEqual([
			{
				asked: ASK,
				taken: { said: ASK, since: FIRST, at, by: "word" },
				over: expect.any(String),
				cause: "unmarked",
			},
		]);
	});
});

// On 17 December 2026 a question rang, its person typed a line asking
// it back, and the reply ended on the same ask in other words: a second
// row rose and rang, and said nothing of being the ask they answered.
describe("the ask they wrote to, asked in other words by the reply to their line", () => {
	it("is over as of their line and asked again, once, in the new words, saying when it first stood, where the run only read", async () => {
		await session.fire("session_start");
		await session.reads("what do you want me to look at?");
		const wrote = readKept(SESSION)?.[0]?.writtenTo;

		await session.runEnds(`Only the merge.\n\nNeeds you: ${REWORDED}`, [
			"read",
		]);

		const kept = readKept(SESSION)?.[0];
		expect(kept).toMatchObject({ said: REWORDED, firstSince: FIRST });
		expect(kept).not.toHaveProperty("writtenTo");
		const again = kept?.since ?? "";
		expect(again > FIRST, "a want begun at the reply's end").toBe(true);
		// As it stood, marked by their line, ended, and the one asked again.
		expect(session.known()).toEqual([
			wantId("question", FIRST),
			wantId("question", FIRST),
			"question ended",
			wantId("question", again),
		]);
		const taken = { said: ASK, since: FIRST, at: wrote, by: "word" };
		expect(session.logged()).toEqual([
			{
				asked: ASK,
				taken,
				kept: expect.any(String),
				cause: "reply",
				reworded: true,
				askedAs: REWORDED,
			},
			{ asked: REWORDED, taken },
		]);
	});

	it("is over, and the ask a new one, where the run ran a command, though the ask sent back is said again by words alone", async () => {
		await session.fire("session_start");
		await session.reads("what do you want me to look at?");
		const reply = `Only the merge.\n\nNeeds you: ${REWORDED}`;

		await session.runEnds(reply, ["bash"]);
		await session.runEnds(reply);

		expect(session.known(), "the one they wrote to ended").toContain(
			"question ended",
		);
		expect(session.logged().at(0)).toMatchObject({ cause: "other ask" });
	});

	// The reply that asks is judged though another followed it before
	// the session settled: by what the whole settling may have changed.
	it.each([
		[
			"is the same ask asked again where the reply after it only read",
			"mesh_read",
		],
		["is another ask where the reply after it ran a command", "bash"],
	])("%s", async (_title, call) => {
		await session.fire("session_start");
		await session.reads("what do you want me to look at?");
		const text = `Only the merge.\n\nNeeds you: ${REWORDED}`;
		const asks = {
			role: "assistant",
			stopReason: "stop",
			timestamp: Date.now() + 1_000,
			durationMs: 0,
			content: [{ type: "text", text }],
		};
		await session.fire("agent_end", { messages: [asks] });

		await session.runEnds("Told the peer where its branch stands.", [call]);

		const quiet = call === "mesh_read";
		expect(session.logged().at(0)).toMatchObject(
			quiet ? { cause: "reply", reworded: true } : { cause: "other ask" },
		);
		expect(session.known(), "over as of their line either way").toContain(
			"question ended",
		);
	});
});

describe("a session its person is away from, at a desk", () => {
	it("stays away through the words its node starts it with", async () => {
		await session.fire("session_start");
		await session.leaves();

		await session.reads(CARRIED);

		expect(isAway(), "nobody typed them").toBe(true);
	});

	// Their absence judges the reply to their words, which settles the
	// question those words were written to as a reply read here does.
	it("ends the question they wrote to from the launcher where the reply asks it no more", async () => {
		await session.fire("session_start");
		await session.leaves();
		session.talks();
		expect(readKept(SESSION)?.[0]?.writtenTo, "marked").toBeDefined();
		expect(session.told(), "told with their words").toHaveLength(1);

		await session.runEnds("Merged it, as you said.");

		expect(session.known().at(-1)).toBe("question ended");
		expect(readKept(SESSION)).toEqual([]);
	});

	it("asks again the question they wrote to from the launcher where the reply ends on it", async () => {
		await session.fire("session_start");
		await session.leaves();
		session.talks();

		await session.runEnds(`Still ready.\n\nNeeds you: ${ASK}`);

		expect(session.known(), "the one they wrote to is over").toContain(
			"question ended",
		);
		const kept = readKept(SESSION);
		expect(kept).toEqual([
			{
				kind: "question",
				said: ASK,
				asked: `Still ready.\n\nNeeds you: ${ASK}`,
				since: expect.any(String),
				firstSince: FIRST,
			},
		]);
		expect(session.known().at(-1)).toBe(
			wantId("question", kept?.[0]?.since ?? ""),
		);
	});

	it("is back at a line the person types in it", async () => {
		await session.fire("session_start");
		await session.leaves();

		await session.reads("morning");

		expect(isAway(), "their own line").toBe(false);
	});
});
