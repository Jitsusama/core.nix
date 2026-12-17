/**
 * A guard's gate on pi's screen, left unanswered, says a row its
 * person can answer from their list.
 *
 * Until 17 December such a row said the panel's title alone and no
 * choices, so a press on it was taken by nothing (XL4N3E 49dce3a1).
 * A gate its asker takes back in time (lib/guardian/unanswered.ts),
 * which names only the keys its panel takes, now says its row with
 * going ahead and each of its actions as choices and its panel whole,
 * and a pick there comes down as that key on the panel would. A pick
 * runs or stops a guarded call, so it is taken only where this
 * machine's node vouched it was given at a window of the person's own,
 * and only where the row showed all the panel does: one whose body is
 * past what a want carries, or holds what a want would not say as
 * written, offers no choices and says to answer in its session's
 * window.
 *
 * The panel itself is stood in for: what is checked is what the
 * session says while the prompt waits, and what the prompt answers.
 */

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { approvalUnder } from "../../../../lib/guardian/apply.ts";
import {
	type GuardDeclaration,
	setConfiguredModes,
} from "../../../../lib/guardian/policy.ts";
import {
	type GuardReport,
	setGuardReportSink,
} from "../../../../lib/guardian/report.ts";
import {
	declareGuards,
	GUARDS,
} from "../../../../lib/internal/guardian/guards.ts";
import { PANEL_BODY_CHARS } from "../../../../lib/internal/session/said-panel.ts";
import { GONE, UNVOUCHED } from "../../../../lib/internal/session/took.ts";
import {
	WANT_AFTER_MS,
	type WantEvent,
} from "../../../../lib/internal/session/wants.ts";
import { promptSingle } from "../../../../lib/ui/panel.ts";
import type { AnsweredElsewhere } from "../../../../lib/ui/prompt/prompt-single.ts";
import type {
	PromptCloser,
	SinglePromptConfig,
} from "../../../../lib/ui/types.ts";
import {
	answerStanding,
	forgetHeard,
	hearWants,
	screenlessCtx,
	standingWant,
} from "../../../support/heard-wants.ts";

const { panel, shown } = vi.hoisted(() => {
	const panel = {
		resolve: (_: unknown) => {},
		verdict: (): string | undefined => undefined,
	};
	// Comes down as the real panel does once answered from elsewhere.
	const shown = (_ctx: unknown, _config: unknown, away?: AnsweredElsewhere) =>
		new Promise((resolve) => {
			panel.resolve = resolve;
			panel.verdict = () => away?.verdict();
			away?.signal.addEventListener("abort", () => resolve(null));
		});
	return { panel, shown };
});
vi.mock("../../../../lib/ui/prompt/prompt-single.ts", () => ({
	showSinglePrompt: shown,
	elsewhereVerdict: () => "Picked, from outside this window",
	ENTER_ACTION: "__enter__",
}));

/** A session pi draws. */
const ctx = { ...screenlessCtx(), hasUI: true };

const BODY = [" Send Message", "", " To: #widgets", "", " The build is green."];

/** What takes a gate back in time, as its asker hands one. */
function closer(): PromptCloser {
	return { signal: new AbortController().signal, verdict: "taken back" };
}

/** A guard's gate: no options, the keys its panel takes, and a closer. */
function gate(more: Partial<SinglePromptConfig> = {}): SinglePromptConfig {
	return {
		title: "Send a message",
		content: () => BODY,
		actions: [{ key: "r", label: "Reject" }],
		closer: closer(),
		...more,
	};
}

let heard: WantEvent[] = [];

/** Ask `config` and wait past a glance, so its row is said. */
function asked(config: SinglePromptConfig) {
	const answer = promptSingle(ctx, config);
	vi.advanceTimersByTime(WANT_AFTER_MS);
	return answer;
}

beforeEach(() => {
	vi.useFakeTimers();
	heard = hearWants();
});

afterEach(() => {
	vi.useRealTimers();
	forgetHeard();
});

describe("a guard's gate on pi's screen, left unanswered", () => {
	it("says its row with going ahead and each of its actions as choices, its panel whole and in words", async () => {
		const answer = asked(gate());

		const want = standingWant(heard);
		expect([want.kind, want.said]).toEqual(["approval", "Send a message"]);
		expect(want.ask?.choices).toEqual([
			{ value: "approve", label: "Approve" },
			{ value: "r", label: "Reject" },
		]);
		expect(want.panel).toEqual({
			title: "Send a message",
			body: BODY.map((line) => line.trimEnd()),
		});
		expect(want.asked).toBe(BODY.join("\n"));
		panel.resolve(null);
		await answer;
	});

	it("takes going ahead picked at a window of the person's own as Enter on its panel, and its record says where", async () => {
		const answer = asked(gate());

		expect(answerStanding(heard, { value: "approve" }), "taken").toBe(true);

		expect(await answer).toEqual({ type: "action", key: "__enter__" });
		expect(panel.verdict()).toBe("Picked, from outside this window");
		expect(heard.at(-1)?.said, "its row is lowered").toBeNull();
	});

	it("writes its one entry saying it was approved from their list", async () => {
		const entries: GuardReport[] = [];
		setGuardReportSink((report) => entries.push(report));
		const gated = { gate: "writes", kind: "tool", name: "send_message" };
		const answer = asked(gate({ gated }));

		answerStanding(heard, { value: "approve" });
		await answer;
		setGuardReportSink(undefined);

		expect(entries).toMatchObject([
			{ guard: "writes", kind: "approved", answered: { road: "list" } },
		]);
	});

	it("takes one of its own actions picked there as that action's key", async () => {
		const answer = asked(gate());

		expect(answerStanding(heard, { value: "r" }), "taken").toBe(true);

		expect(await answer).toEqual({ type: "action", key: "r" });
	});

	it.each([
		["a terminal the node proved a login for", { asked: {} }],
		["a page", { asked: { surface: "launcher" }, page: true as const }],
		["nobody the node vouched for", {}],
	])(
		"takes no pick given by %s, and stands for a key or a pick at their window",
		async (_who, giver) => {
			const answer = asked(gate());
			const pick = { value: "approve" };

			expect(answerStanding(heard, pick, giver)).toBe(UNVOUCHED);
			expect(standingWant(heard).ask?.choices).toHaveLength(2);

			expect(answerStanding(heard, pick), "vouched, taken").toBe(true);
			expect(await answer).toEqual({ type: "action", key: "__enter__" });
		},
	);

	it("takes no value it didn't name and no words, and a key on its panel answers it still", async () => {
		const answer = asked(gate());

		expect(answerStanding(heard, { value: "x" }), "a value").toBe(false);
		expect(answerStanding(heard, { other: "go on" }), "words").toBe(false);

		panel.resolve({ type: "action", key: "r" });
		expect(await answer).toEqual({ type: "action", key: "r" });
	});

	it("reads a second pick, given before its caller heard the first, as come for one that is over", async () => {
		const answer = asked(gate());
		const want = standingWant(heard);
		answerStanding(heard, { value: "r" });

		expect(answerStanding([want], { value: "approve" })).toBe(GONE);
		expect(await answer).toEqual({ type: "action", key: "r" });
	});
});

describe("a gate whose row can't show all its panel does", () => {
	const elsewhere = expect.stringContaining(
		"answer it in its session's window",
	);

	it("offers no choices where its body is past what a want carries, and says where to answer", async () => {
		const line = "w".repeat(999);
		const long = Array.from(
			{ length: PANEL_BODY_CHARS / 1000 + 1 },
			() => line,
		);
		const answer = asked(gate({ content: () => long }));

		const want = standingWant(heard);
		expect(want.ask, "no choices").toBeUndefined();
		expect(want.panel, "no panel said in part").toBeUndefined();
		expect(want.asked).toEqual(elsewhere);
		panel.resolve(null);
		await answer;
	});

	it("offers none where its body holds what a want says only scrubbed", async () => {
		const secret = ` token: ghp_${"a1B2".repeat(9)}`;
		const answer = asked(gate({ content: () => [...BODY, secret] }));

		const want = standingWant(heard);
		expect(want.ask, "no choices").toBeUndefined();
		expect(want.asked).toEqual(elsewhere);
		expect(JSON.stringify(want), "nor the secret").not.toContain("ghp_");
		panel.resolve(null);
		await answer;
	});
});

describe("a gate whose panel can't be laid away from its screen", () => {
	it("offers no choices, says where to answer, and asks on its panel all the same", async () => {
		const answer = asked(
			gate({
				content: () => {
					throw new Error("no screen to lay it on");
				},
			}),
		);

		const want = standingWant(heard);
		expect(want.ask, "no choices").toBeUndefined();
		expect(want.asked).toContain("answer it in its session's window");
		panel.resolve({ type: "action", key: "__enter__" });
		expect(await answer).toEqual({ type: "action", key: "__enter__" });
	});
});

describe("a gate its guard keeps to its session's window", () => {
	/** A gate whose asker's guard is answered at its window alone. */
	const kept = () => gate({ closer: { ...closer(), atWindow: true } });

	it("offers no choices and says none of its panel, only where to answer", async () => {
		const answer = asked(kept());

		const want = standingWant(heard);
		expect(want.ask, "no choices").toBeUndefined();
		expect(want.panel, "no panel").toBeUndefined();
		expect(want.asked).toBe(
			"This approval is answered in its session's window alone, so it offers no choice here: answer it in its session's window.",
		);
		expect(JSON.stringify(want), "none of its body").not.toContain("#widgets");
		panel.resolve(null);
		await answer;
	});

	it("takes no pick, vouched or not, and a key on its panel answers it still", async () => {
		const answer = asked(kept());

		for (const value of ["approve", "r"])
			expect(answerStanding(heard, { value }), value).toBe(false);

		panel.resolve({ type: "action", key: "__enter__" });
		expect(await answer).toEqual({ type: "action", key: "__enter__" });
	});

	/** Whether the row of a gate `guard` asks, set to ask, offers choices. */
	async function offersChoices(guard: GuardDeclaration): Promise<boolean> {
		declareGuards(guard);
		setConfiguredModes({ [guard.name]: "block" });
		const approval = approvalUnder(guard.name, "Send a message");
		if (approval.kind !== "ask") throw new Error(`it ${approval.kind}`);
		const answer = approval.asked((closer) => {
			const prompt = promptSingle(ctx, gate({ closer }));
			vi.advanceTimersByTime(WANT_AFTER_MS);
			return prompt;
		});
		await vi.advanceTimersByTimeAsync(0);
		const offered = standingWant(heard).ask !== undefined;
		panel.resolve(null);
		await answer;
		setConfiguredModes({});
		return offered;
	}

	it("is one asked under the production cloud guard, Slack's or a review tool's, by their own declarations", async () => {
		for (const guard of [
			GUARDS.productionCloud,
			GUARDS.slack,
			GUARDS.reviewSay,
			GUARDS.reviewPublish,
			GUARDS.reviewOffer,
		])
			expect(await offersChoices(guard), guard.name).toBe(false);
	});

	it("is none asked under the mail and calendar guard, the hold-ending guard or a command guard", async () => {
		for (const guard of [
			GUARDS.google,
			GUARDS.meshEndHold,
			GUARDS.commit,
			GUARDS.history,
			GUARDS.pr,
			GUARDS.issue,
		])
			expect(await offersChoices(guard), guard.name).toBe(true);
	});

	it("never lays its panel to be said, so one that can't be laid costs nothing", async () => {
		let laid = 0;
		const answer = asked({
			...kept(),
			content: () => {
				laid += 1;
				return BODY;
			},
		});

		expect(standingWant(heard).ask).toBeUndefined();
		expect(laid, "times its body was laid for a row").toBe(0);
		panel.resolve(null);
		await answer;
	});
});

describe("a prompt that is no guard's gate", () => {
	it("says its row by its title alone where its asker gave nothing to take it back, as before", async () => {
		const { closer: _none, ...plain } = gate();
		const answer = asked(plain);

		const want = standingWant(heard);
		expect(want.ask).toBeUndefined();
		expect(want.panel).toBeUndefined();
		expect(want.asked).toBeUndefined();
		panel.resolve(null);
		await answer;
	});

	it("says no choices of this making where it lists options, as before", async () => {
		const answer = asked(
			gate({ options: [{ value: "keep", label: "Keep it" }] }),
		);

		expect(standingWant(heard).ask).toBeUndefined();
		panel.resolve(null);
		await answer;
	});

	it("says no choices of this making where it is a question, as before", async () => {
		const answer = asked(gate({ want: { kind: "question" } }));

		expect(standingWant(heard).ask).toBeUndefined();
		panel.resolve(null);
		await answer;
	});
});
