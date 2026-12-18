import { describe, expect, it } from "vitest";
import {
	type Absence,
	afterRun,
	combine,
	earlierAskOf,
	earlierBlockedOf,
	freshMemory,
	MAX_IDLE_RUNS,
	MAX_NUDGES,
	NOTHING_RUN,
	type RunSummary,
	restsQuiet,
	summarize,
} from "../../../extensions/away-workflow/keep-going.ts";

const ABSENCE: Absence = {
	since: "2026-10-12T22:00:00.000Z",
	goal: "work through the remaining subquests",
	held: 0,
};

function ran(lastText: string, toolCalls = 1): RunSummary {
	return { lastText, toolCalls, aborted: false };
}

describe("after a run, while the person is away", () => {
	it("sends a run that did not say Done or Blocked back, with the goal", () => {
		const verdict = afterRun(
			ran("Summary of progress so far."),
			ABSENCE,
			freshMemory(),
		);

		expect(verdict.kind).toBe("nudge");
		const text = verdict.kind === "nudge" ? verdict.text : "";
		expect(text).toContain("work through the remaining subquests");
		expect(text).toContain("`Done:`");
		expect(text).toContain("`Blocked:`");
	});

	it("sends back a question, since nobody is there to answer it", () => {
		expect(
			afterRun(ran("Want me to open the PR?"), ABSENCE, freshMemory()).kind,
		).toBe("nudge");
	});

	it("names the plan's progress and what is held", () => {
		const verdict = afterRun(
			ran("ok"),
			{
				...ABSENCE,
				held: 2,
				progress: {
					document: "PLAN-1",
					done: 4,
					total: 10,
					next: "Write docs",
				},
			},
			freshMemory(),
		);

		const text = verdict.kind === "nudge" ? verdict.text : "";
		expect(text).toContain("PLAN-1: 4 of 10 items done. Next: Write docs");
		expect(text).toContain("2 calls are held");
	});

	it("lets a blocked run rest", () => {
		expect(
			afterRun(ran("Blocked: needs your login"), ABSENCE, freshMemory()),
		).toEqual({
			kind: "rest",
			why: "blocked",
		});
	});

	it("lets a run waiting on a peer rest while something will wake it", () => {
		const absence = { ...ABSENCE, wakers: ["a question awaiting an answer"] };

		expect(
			afterRun(ran("Waiting: 1OGSE7's round on #12"), absence, freshMemory()),
		).toEqual({ kind: "rest", why: "waiting" });
	});

	// Blocked: said again rests, since it reaches the person; Waiting:
	// reaches nobody, so resting on it with no waker would be unseen.
	it("sends a waiting run with nothing to wake it back each time, saying its own label", () => {
		const memory = freshMemory();
		const absence = { ...ABSENCE, wakers: [] };

		const first = afterRun(ran("Waiting: #12 merging"), absence, memory);
		const again = afterRun(ran("Waiting: #12 merging"), absence, memory);

		const text = first.kind === "nudge" ? first.text : "";
		expect(text).toContain("You ended with Waiting:");
		expect(text).toContain("a Waiting: line does not end the run");
		expect(text, "nothing to ask the user").not.toContain("mesh_wait");
		expect(again).toMatchObject({ kind: "nudge" });
	});

	it("lets a blocked run rest while something it started will wake it", () => {
		const absence = { ...ABSENCE, wakers: ["1 background job"] };

		expect(
			afterRun(ran("Blocked: waiting on #12 merging"), absence, freshMemory()),
		).toEqual({ kind: "rest", why: "blocked" });
	});

	it("sends a blocked run with nothing to wake it back once, naming the ways", () => {
		const memory = freshMemory();
		const absence = { ...ABSENCE, wakers: [] };

		const first = afterRun(
			ran("Blocked: waiting on #12 merging"),
			absence,
			memory,
		);
		const again = afterRun(
			ran("Blocked: waiting on #12 merging"),
			absence,
			memory,
		);

		expect(first).toMatchObject({ kind: "nudge" });
		const text = first.kind === "nudge" ? first.text : "";
		expect(text).toContain("nothing is set to wake this session");
		expect(text).toContain("background: true");
		expect(text).toContain("mesh_wait");
		expect(again).toEqual({ kind: "rest", why: "blocked" });
	});

	it("sends a new Blocked line with nothing to wake it back again", () => {
		const memory = freshMemory();
		const absence = { ...ABSENCE, wakers: [] };

		afterRun(ran("Blocked: waiting on #12 merging"), absence, memory);
		const other = afterRun(
			ran("Blocked: waiting on the 06:00 measure"),
			absence,
			memory,
		);

		expect(other).toMatchObject({ kind: "nudge" });
	});

	it("lets a done run rest when nothing says otherwise", () => {
		expect(afterRun(ran("Done: merged"), ABSENCE, freshMemory())).toEqual({
			kind: "rest",
			why: "done",
		});
	});

	it("sends a premature Done back once, then takes the model's word", () => {
		const memory = freshMemory();
		const absence = {
			...ABSENCE,
			progress: { document: "PLAN-1", done: 8, total: 10 },
		};

		const first = afterRun(ran("Done: finished"), absence, memory);
		const second = afterRun(
			ran("Done: the last two are out of scope"),
			absence,
			memory,
		);

		expect(first.kind === "nudge" && first.text).toContain(
			"still has 2 open items",
		);
		expect(second).toEqual({ kind: "rest", why: "done" });
	});

	it("stops after idle runs in a row, says so, and stays quiet", () => {
		const memory = freshMemory();
		const verdicts = Array.from({ length: MAX_IDLE_RUNS + 1 }, () =>
			afterRun(ran("thinking about it", 0), ABSENCE, memory),
		);

		expect(verdicts.slice(0, MAX_IDLE_RUNS - 1).map((v) => v.kind)).toEqual(
			new Array(MAX_IDLE_RUNS - 1).fill("nudge"),
		);
		const warned = verdicts[MAX_IDLE_RUNS - 2];
		expect(warned?.kind === "nudge" && warned.text).toContain("one more");
		expect(verdicts[MAX_IDLE_RUNS - 1]?.kind).toBe("stop");
		expect(verdicts[MAX_IDLE_RUNS]?.kind).toBe("quiet");
	});

	it("still lets a Blocked ask rest once stopped, so it reaches the person", () => {
		const memory = freshMemory();
		const absence = { ...ABSENCE, wakers: [] };
		const idle = (text: string) => ran(text, 0);
		for (let i = 0; i < MAX_IDLE_RUNS; i++)
			afterRun(idle("Waiting: #12 merging"), absence, memory);

		expect(afterRun(idle("Waiting: #12 merging"), absence, memory)).toEqual({
			kind: "quiet",
		});
		expect(afterRun(idle("Blocked: your OTP"), absence, memory)).toEqual({
			kind: "rest",
			why: "blocked",
		});
	});

	it("lets a Blocked ask said again rest with a Waiting run between them", () => {
		const memory = freshMemory();
		const absence = { ...ABSENCE, wakers: [] };
		afterRun(ran("Blocked: your OTP"), absence, memory);
		afterRun(ran("Waiting: #12 merging"), absence, memory);

		expect(afterRun(ran("Blocked: your OTP"), absence, memory)).toEqual({
			kind: "rest",
			why: "blocked",
		});
	});

	it("does not count a run that used tools as idle", () => {
		const memory = freshMemory();
		for (let i = 0; i < MAX_IDLE_RUNS * 2; i++) {
			expect(afterRun(ran("still going", i % 2), ABSENCE, memory).kind).toBe(
				"nudge",
			);
		}
	});

	it("stops after the most nudges one absence allows, however busy", () => {
		const memory = freshMemory();
		for (let i = 0; i < MAX_NUDGES; i++) afterRun(ran("busy"), ABSENCE, memory);

		expect(afterRun(ran("busy"), ABSENCE, memory).kind).toBe("stop");
	});

	it("starts every absence with fresh bounds", () => {
		const memory = freshMemory();
		for (let i = 0; i < MAX_IDLE_RUNS; i++)
			afterRun(ran("", 0), ABSENCE, memory);

		expect(
			afterRun(ran("", 0), { ...ABSENCE, since: "later" }, memory).kind,
		).toBe("nudge");
	});
});

describe("reading a run from pi's messages", () => {
	it("takes the last assistant text, every tool call, those that may change something, and whether it was stopped", () => {
		const run = summarize([
			{ role: "assistant", content: [{ type: "toolCall", name: "read" }] },
			{ role: "toolResult", content: [] },
			{
				role: "assistant",
				content: [
					{ type: "thinking", thinking: "hmm" },
					{ type: "text", text: "last" },
					{ type: "toolCall", name: "bash" },
				],
				stopReason: "aborted",
			},
		]);

		expect(run).toEqual({
			lastText: "last",
			toolCalls: 2,
			changes: 1,
			aborted: true,
		});
	});

	it.each([
		["read", 0],
		["review_see", 0],
		["mesh_read", 0],
		["standing", 0],
		["bash", 1],
		["edit", 1],
		["mesh_send", 1],
		["a_tool_nobody_listed", 1],
	])("counts a call to %s as %i that may change something", (name, changes) => {
		const content = [{ type: "toolCall", name }];

		expect(summarize([{ role: "assistant", content }]).changes).toBe(changes);
	});

	it("counts a call with no name as one that may change something", () => {
		const content = [{ type: "toolCall" }];

		expect(summarize([{ role: "assistant", content }]).changes).toBe(1);
	});

	it("reads a run that made no call as having changed nothing, and one nobody counted as unknown", () => {
		expect(summarize([]).changes, "no call made").toBe(0);
		expect(NOTHING_RUN.changes, "nothing run").toBe(0);
		const uncounted = { lastText: "b", toolCalls: 1, aborted: false };

		expect(
			combine(NOTHING_RUN, uncounted).changes,
			"a part nobody counted",
		).toBeUndefined();
		expect(
			combine({ ...uncounted, changes: 2 }, { ...uncounted, changes: 1 })
				.changes,
			"two parts counted",
		).toBe(3);
	});

	it("adds up a run that ended more than once before it settled", () => {
		expect(
			combine(
				{ lastText: "a", toolCalls: 2, aborted: false },
				{ lastText: "b", toolCalls: 1, aborted: false },
			),
		).toEqual({ lastText: "b", toolCalls: 3, aborted: false });
	});
});

// On 18 December 2026 a reply answered its person's line and ended;
// a continuation asked as the session settled never ran, the settling
// was read as one that said nothing, and the ask they had answered
// went back to waiting on them.
describe("a run's end in which nothing was said, after a reply that ended with words", () => {
	const reply = (text: string, more: Record<string, unknown> = {}) => ({
		role: "assistant",
		stopReason: "stop",
		content: [{ type: "text", text }],
		...more,
	});
	const REPLY = "Merged it, as you said.";
	const first = summarize([reply(REPLY, { timestamp: 1_000 })], 2_000);

	it("leaves that reply the run's last where the end held no message at all", () => {
		expect(summarize([], 9_000, first)).toEqual(first);
	});

	it("leaves it so where the end held a reply of no words, or one that failed", () => {
		expect(summarize([reply("")], 9_000, first)).toMatchObject({
			lastText: REPLY,
			repliedAt: 1_000,
		});
		expect(
			summarize([reply(" \n", { stopReason: "error" })], 9_000, first),
		).toMatchObject({ lastText: REPLY, repliedAt: 1_000 });
	});

	it("adds what was done since to what the run did", () => {
		const called = {
			role: "assistant",
			stopReason: "toolUse",
			content: [{ type: "toolCall", name: "bash" }],
		};

		expect(summarize([called, reply("")], 9_000, first)).toMatchObject({
			lastText: REPLY,
			toolCalls: 1,
			changes: 1,
		});
	});

	it("gives way to a later end that was stopped, which is the run's own end", () => {
		const stopped = summarize(
			[reply("", { stopReason: "aborted" })],
			9_000,
			first,
		);

		expect(stopped).toMatchObject({ lastText: "", aborted: true });
		expect(stopped.repliedAt, "no reply ended it").toBeUndefined();
	});

	it("stands for no words said before a tool call, which ended no reply", () => {
		const before = summarize([
			reply("Let me look.", { stopReason: "toolUse" }),
		]);

		expect(summarize([reply("")], 9_000, before).lastText).toBe("");
	});
});

// A message that waited while a reply was written starts the next
// before the session settles, and only the last text was judged.
describe("an ask a reply ended on, with a reply after it in the same settling", () => {
	const ASK = "Two ways on.\n\nNeeds you: say which of the two.";
	const said = (text: string, more: Record<string, unknown> = {}) => ({
		role: "assistant",
		stopReason: "stop",
		content: [{ type: "text", text }],
		...more,
	});

	it("is kept beside the last text, with when its reply ended", () => {
		const run = summarize(
			[
				said(ASK, { timestamp: 1_000, durationMs: 500 }),
				{ role: "user", content: [{ type: "text", text: "a peer wrote" }] },
				said("Told the peer.", { timestamp: 2_000, durationMs: 300 }),
			],
			9_000,
		);

		expect(run).toEqual({
			lastText: "Told the peer.",
			toolCalls: 0,
			changes: 0,
			aborted: false,
			repliedAt: 2_300,
			earlierAsk: { lastText: ASK, endedAt: 1_500 },
			askCleared: true,
		});
		expect(earlierAskOf(run)).toEqual({ lastText: ASK, endedAt: 1_500 });
	});

	it("is kept across runs that ended before the session settled", () => {
		const first = summarize([said(ASK)], 1_000);
		const both = summarize([said("Told the peer.")], 4_600, first);

		expect(both.earlierAsk).toEqual({ lastText: ASK, endedAt: 1_000 });
		expect(both.lastText).toBe("Told the peer.");
		// An end with nothing said leaves the reply before it the last.
		expect(summarize([], 5_000, both)).toMatchObject({
			lastText: "Told the peer.",
			earlierAsk: { lastText: ASK, endedAt: 1_000 },
		});
	});

	it("is kept through the tools the reply after it called", () => {
		const run = summarize(
			[
				said(ASK, { timestamp: 1_000, durationMs: 500 }),
				{ role: "user", content: [{ type: "text", text: "a peer wrote" }] },
				{
					role: "assistant",
					stopReason: "toolUse",
					content: [{ type: "text", text: "Looking." }, { type: "toolCall" }],
				},
				{ role: "toolResult", content: [] },
				said("Told the peer."),
			],
			9_000,
		);

		expect(run.toolCalls).toBe(1);
		expect(earlierAskOf(run)).toEqual({ lastText: ASK, endedAt: 1_500 });
	});

	it("is not brought back by runs added up after a reply took it back", () => {
		const asked = summarize([said(ASK), said("Waiting on j27.")], 1_000);
		const answer = summarize(
			[said("j27 is at the tests.\n\nNeeds you: nothing"), said("Told.")],
			2_000,
		);

		expect(asked.earlierAsk).toBeDefined();
		expect(combine(asked, answer).earlierAsk).toBeUndefined();
		expect(
			combine(asked, summarize([said("Told.")], 2_000)).earlierAsk,
		).toEqual({ lastText: ASK, endedAt: 1_000 });
	});

	it("gives way to a newer ask, and to a reply that says nothing is left", () => {
		const newer = "Needs you: may I merge it.";
		const asks = (...texts: string[]) =>
			summarize(
				texts.map((text, at) => said(text, { timestamp: at })),
				9_000,
			).earlierAsk;

		expect(asks(ASK, newer, "Told.")).toEqual({ lastText: newer, endedAt: 1 });
		expect(asks(ASK, "Needs you: nothing", "Told.")).toBeUndefined();
		expect(asks(ASK, "Done: it is merged.", "Told.")).toBeUndefined();
		expect(asks(ASK, "Waiting: the merge.", "Told.")).toBeUndefined();
		expect(asks(ASK, "Blocked: their go.", "Told.")).toMatchObject({
			lastText: ASK,
		});
	});

	it("is not still to be judged where the last reply governs", () => {
		const judged = (last: string) =>
			earlierAskOf(summarize([said(ASK), said(last)], 1_000));

		expect(judged("Told the peer.")).toBeDefined();
		// A reply of no words leaves the ask the run's last, which governs.
		expect(judged("")).toBeUndefined();
		expect(summarize([said(ASK), said("")], 1_000).lastText).toBe(ASK);
		expect(judged("Needs you: may I merge it.")).toBeUndefined();
		expect(judged("Needs you: nothing")).toBeUndefined();
		expect(judged("Done: it is merged.")).toBeUndefined();
		expect(judged("Waiting: the merge.")).toBeUndefined();
		expect(judged("Blocked: their go.")).toBeUndefined();
	});

	it("is read in no words said before a tool call, nor in a reply cut short", () => {
		const cut = (stopReason: string) =>
			summarize([said(ASK, { stopReason }), said("Told the peer.")], 1_000);

		expect(cut("toolUse").earlierAsk).toBeUndefined();
		expect(cut("error").earlierAsk).toBeUndefined();
		expect(cut("aborted").earlierAsk).toBeUndefined();
	});

	const BLOCKED = "Blocked: the deploy key to turn.";

	it("has a `Blocked:` beside it, kept until a reply ends Done:, Waiting: or on another", () => {
		const kept = (...after: string[]) =>
			earlierBlockedOf(
				summarize(
					[
						said(BLOCKED, { timestamp: 1_000, durationMs: 500 }),
						...after.map((one) => said(one)),
					],
					9_000,
				),
			);
		const block = { lastText: BLOCKED, endedAt: 1_500 };

		expect(kept("Told the peer.")).toEqual(block);
		expect(kept(ASK)).toEqual(block);
		expect(kept(ASK, "Told the peer.")).toEqual(block);
		expect(kept("Needs you: nothing")).toEqual(block);
		expect(kept("Done: a peer turned it.")).toBeUndefined();
		expect(kept("Done: a peer turned it.", "Told.")).toBeUndefined();
		expect(kept("Waiting: the merge.", "Told.")).toBeUndefined();
		expect(kept("Blocked: their word.")).toBeUndefined();
		expect(kept("Blocked: their word.", "Told.")).toEqual({
			lastText: "Blocked: their word.",
			endedAt: 9_000,
		});
	});

	it("brings no `Blocked:` back in runs added up after a reply ended it", () => {
		const blocked = summarize([said(BLOCKED), said("Waiting on j27.")], 1_000);
		const answer = summarize(
			[said("Done: j27 turned it."), said("Told.")],
			2_000,
		);

		expect(blocked.earlierBlocked).toBeDefined();
		expect(combine(blocked, answer).earlierBlocked).toBeUndefined();
		expect(
			combine(blocked, summarize([said("Told.")], 2_000)).earlierBlocked,
		).toEqual({ lastText: BLOCKED, endedAt: 1_000 });
	});
});

// An absence lists no `Needs you:` line, and its send-back named none.
describe("an ask a reply ended on while the person is away", () => {
	const ASK = "Two ways on.\n\nNeeds you: say which of the two.";
	const KEPT = { lastText: ASK, endedAt: 1_000 };
	const asks = (toolCalls = 1): RunSummary => ({
		...ran(ASK, toolCalls),
		repliedAt: 1_000,
	});
	const NAMED =
		'asks the person: "say which of the two.". It has reached nobody';
	const RESTS =
		'This session rests with a question for the person: "say which of the two.". Away mode stopped';
	/** The verdict once `memory`'s session is sent back no more. */
	const stopped = (memory: ReturnType<typeof freshMemory>) => {
		let verdict = afterRun(ran("ok", 0), ABSENCE, memory);
		while (verdict.kind === "nudge")
			verdict = afterRun(ran("ok", 0), ABSENCE, memory);
		return verdict;
	};

	it("is named in its send-back and handed on with it, once", () => {
		const memory = freshMemory();

		const first = afterRun(asks(), ABSENCE, memory);
		const next = afterRun(ran("Told the peer."), ABSENCE, memory);

		expect(first).toMatchObject({ kind: "nudge", ask: KEPT });
		expect(first.kind === "nudge" && first.text).toContain(
			`Your last reply ${NAMED}`,
		);
		expect(next.kind === "nudge" && next.text).toContain(
			`An earlier reply of yours ${NAMED}`,
		);
		expect(next).not.toHaveProperty("ask");
	});

	it("is named where a reply to a peer followed it before the run settled", () => {
		const run = { ...ran("Told the peer."), earlierAsk: KEPT };

		const verdict = afterRun(run, ABSENCE, freshMemory());

		expect(verdict).toMatchObject({ kind: "nudge", ask: KEPT });
		expect(verdict.kind === "nudge" && verdict.text).toContain(
			`An earlier reply of yours ${NAMED}`,
		);
	});

	it("is handed on once the session is sent back no more, and opens the note", () => {
		const memory = freshMemory();
		afterRun(asks(), ABSENCE, memory);

		const verdict = stopped(memory);

		expect(verdict).toMatchObject({ kind: "stop", ask: KEPT });
		expect(verdict.kind === "stop" && verdict.note).toContain(RESTS);
		expect(afterRun(ran("ok"), ABSENCE, memory)).toEqual({ kind: "quiet" });
	});

	it("is handed on by the run that makes it after the sending back stopped", () => {
		const memory = freshMemory();
		expect(stopped(memory)).not.toHaveProperty("ask");

		expect(afterRun(asks(), ABSENCE, memory)).toEqual({
			kind: "quiet",
			ask: KEPT,
		});
		expect(afterRun(ran("ok"), ABSENCE, memory)).toEqual({ kind: "quiet" });
	});

	it.each([
		"Done: the goal is met.",
		"Waiting: on the merge of the pull.",
		"Blocked: say which of the two.",
		"A peer answered it.\n\nNeeds you: nothing",
	])("is kept no longer once a reply ends %j", (text) => {
		const memory = freshMemory();
		afterRun(asks(), ABSENCE, memory);

		afterRun(ran(text), ABSENCE, memory);

		expect(restsQuiet(memory)).toEqual({ kind: "quiet" });
		expect(stopped(memory)).not.toHaveProperty("ask");
	});

	it("is kept no longer once a reply before a run's last took it back", () => {
		const memory = freshMemory();
		afterRun(asks(), ABSENCE, memory);

		afterRun({ ...ran("Told."), askCleared: true }, ABSENCE, memory);

		expect(restsQuiet(memory)).toEqual({ kind: "quiet" });
	});

	it("gives way to the ask of a later reply", () => {
		const memory = freshMemory();
		afterRun(asks(), ABSENCE, memory);
		const other = "Needs you: say when.";

		afterRun({ ...ran(other), repliedAt: 5_000 }, ABSENCE, memory);

		expect(restsQuiet(memory)).toEqual({
			kind: "quiet",
			ask: { lastText: other, endedAt: 5_000 },
		});
	});

	it("is handed on as the absence ends, and only once", () => {
		const memory = freshMemory();
		afterRun(asks(), ABSENCE, memory);

		expect(restsQuiet(memory)).toEqual({ kind: "quiet", ask: KEPT });
		expect(restsQuiet(memory)).toEqual({ kind: "quiet" });
	});

	it("is not carried into the next absence", () => {
		const memory = freshMemory();
		afterRun(asks(), ABSENCE, memory);

		afterRun(ran("ok"), { ...ABSENCE, since: "later" }, memory);

		expect(restsQuiet(memory)).toEqual({ kind: "quiet" });
	});
});
