/**
 * A guard may keep its gate to its session's window: its row on the
 * person's list then offers no choice (lib/ui/panel/panel-said.ts).
 *
 * Three kinds of gate are kept so on 17 December, by the row desk's
 * term (DM2UB0 8a7f24f4, on WCJQSG's 92ff3674): a command that reaches
 * a production cloud project, a send to Slack, and what the review
 * tools post or do to a change. Each is done in the person's name or
 * can't be put back, so until real picks have been read raw it takes
 * their yes only where they sit at the session. The mark is one line
 * of each guard's declaration, and taking it off opens that gate's
 * row.
 */

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { approvalUnder } from "../../../lib/guardian/apply.ts";
import { declareGuard } from "../../../lib/guardian/policy.ts";
import { setGuardReportSink } from "../../../lib/guardian/report.ts";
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
});

/** The closer the gate of a guard declared with `more` hands its panel. */
async function closerOf(more: { atWindow?: boolean }): Promise<PromptCloser> {
	const name = `t-kept-${Object.keys(more).length}`;
	declareGuard({
		name,
		class: "approval",
		description: "",
		defaultMode: "block",
		...more,
	});
	const approval = approvalUnder(name, "Send");
	if (approval.kind !== "ask") throw new Error(`it ${approval.kind}, not ask`);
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
		expect((await closerOf({ atWindow: true })).atWindow).toBe(true);
	});

	it("is no guard that doesn't say it", async () => {
		expect((await closerOf({})).atWindow).toBeUndefined();
	});
});

describe("the guards of this package that keep their gate to the window", () => {
	it("are the production cloud guard, Slack's and the review tools' three, and no other", () => {
		const kept = Object.values(GUARDS)
			.filter((guard) => "atWindow" in guard && guard.atWindow)
			.map((guard) => guard.name)
			.sort();

		expect(kept).toEqual([
			"production-cloud",
			"review-offer",
			"review-publish",
			"review-say",
			"slack",
		]);
	});
});
