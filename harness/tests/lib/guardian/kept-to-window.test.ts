/**
 * A guard may keep its gate to its session's window: its row on the
 * person's list then offers no choice (lib/ui/panel/panel-said.ts).
 *
 * Four kinds of gate are kept so on 17 December, by the row desk's
 * terms (DM2UB0 8a7f24f4 and a25df92a, on WCJQSG's 92ff3674): a command
 * that reaches a production cloud project, a send to Slack, mail sent
 * or the calendar changed, and what the review tools post or do to a
 * change. Each is done in the person's name or
 * can't be put back, so until real picks have been read raw it takes
 * their yes only where they sit at the session. The mark is one line
 * of each guard's declaration, and taking it off opens that gate's
 * row.
 */

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { withCallSignal } from "../../../lib/core/exec/call-signal.ts";
import { approvalUnder } from "../../../lib/guardian/apply.ts";
import {
	declareGuard,
	type GuardDeclaration,
	setConfiguredModes,
} from "../../../lib/guardian/policy.ts";
import {
	type GuardReport,
	setGuardReportSink,
} from "../../../lib/guardian/report.ts";
import { resetUnanswered } from "../../../lib/guardian/unanswered.ts";
import { hearLines, resetAway } from "../../../lib/internal/away/state.ts";
import { GUARDS } from "../../../lib/internal/guardian/guards.ts";
import type { PromptCloser } from "../../../lib/ui/types.ts";

beforeEach(() => {
	vi.useFakeTimers();
	vi.setSystemTime(Date.UTC(2031, 2, 1));
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
	resetAway();
	resetUnanswered();
	hearLines();
	setGuardReportSink(() => {});
});

afterEach(() => {
	vi.useRealTimers();
	vi.unstubAllEnvs();
	setGuardReportSink(undefined);
	resetAway();
	resetUnanswered();
	setConfiguredModes({});
});

/** A guard of a case's own, declared with `more`. */
const made = (more: { atWindow?: boolean }): GuardDeclaration => ({
	name: `t-kept-${Object.keys(more).length}`,
	class: "approval",
	description: "",
	defaultMode: "block",
	...more,
});

/** The gate of `guard`, set to ask. */
function gateOf(guard: GuardDeclaration) {
	const { name } = guard;
	declareGuard(guard);
	setConfiguredModes({ [name]: "block" });
	const approval = approvalUnder(name, "Send");
	if (approval.kind !== "ask") throw new Error(`it ${approval.kind}, not ask`);
	return approval;
}

/** The closer the gate of `guard`, set to ask, hands its panel. */
async function closerOf(guard: GuardDeclaration): Promise<PromptCloser> {
	const approval = gateOf(guard);
	let handed: PromptCloser | undefined;
	await approval.asked(async (closer) => {
		handed = closer;
		return null;
	});
	if (!handed) throw new Error("no panel was shown");
	return handed;
}

describe("a guard that keeps its gate to its session's window", () => {
	it("hands its panel a closer that says so", async () => {
		expect(await closerOf(made({ atWindow: true }))).toMatchObject({
			atWindow: true,
		});
	});

	it("is no guard that doesn't say it", async () => {
		expect((await closerOf(made({}))).atWindow).toBeUndefined();
	});

	it("says so in the entry its gate leaves where its call was stopped unanswered", async () => {
		const reports: GuardReport[] = [];
		setGuardReportSink((report) => reports.push(report));
		const approval = gateOf(made({ atWindow: true }));
		const call = new AbortController();

		await withCallSignal(call.signal, () =>
			approval.asked((closer) => {
				closer.shown?.();
				call.abort();
				return Promise.resolve(null);
			}),
		);

		expect(reports).toHaveLength(1);
		expect(reports[0]).toMatchObject({
			kind: "unanswered",
			answered: { road: "stop", atWindow: true },
		});
	});

	it("leaves no such mark in the entry of a gate no guard keeps so", async () => {
		const reports: GuardReport[] = [];
		setGuardReportSink((report) => reports.push(report));
		const approval = gateOf(made({}));
		const call = new AbortController();

		await withCallSignal(call.signal, () =>
			approval.asked((closer) => {
				closer.shown?.();
				call.abort();
				return Promise.resolve(null);
			}),
		);

		expect(reports).toHaveLength(1);
		expect(reports[0]?.answered, "no mark").not.toHaveProperty("atWindow");
	});
});

describe("the guards of this package that keep their gate to the window", () => {
	it("are the production cloud guard, Slack's, the mail and calendar guard and the review tools' three, and no other", () => {
		const kept = Object.values(GUARDS)
			.filter((guard) => "atWindow" in guard && guard.atWindow)
			.map((guard) => guard.name)
			.sort();

		expect(kept).toEqual([
			"google",
			"production-cloud",
			"review-offer",
			"review-publish",
			"review-say",
			"slack",
		]);
	});

	it("each hand their gate's closer the mark, and the hold-ending and command guards hand none", async () => {
		const { productionCloud, slack, reviewSay, reviewPublish, reviewOffer } =
			GUARDS;
		const { google, meshEndHold, commit, history, pr, issue } = GUARDS;
		const kept = [
			productionCloud,
			slack,
			google,
			reviewSay,
			reviewPublish,
			reviewOffer,
		];
		const marked: string[] = [];

		for (const guard of [meshEndHold, commit, ...kept, history, pr, issue])
			if ((await closerOf(guard)).atWindow) marked.push(guard.name);

		expect(marked).toEqual(kept.map((guard) => guard.name));
	});
});
