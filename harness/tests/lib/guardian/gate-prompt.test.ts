/**
 * A guard's gate put to its person where their session was bound with
 * no screen of pi's: said as an approval they answer from the window
 * that reads the session, each rise and each answer left as a guard's
 * report, and taken back unanswered as a panel is. What is checked is
 * what the session says on its bus, what the gate answers its guard
 * and what the guard's sink is handed; whatever draws the approval is
 * stood in for by the answer it would send.
 */

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { approvalUnder } from "../../../lib/guardian/apply.ts";
import { promptGate } from "../../../lib/guardian/gate-prompt.ts";
import {
	restoreSessionModes,
	setSessionMode,
} from "../../../lib/guardian/policy.ts";
import {
	type GuardReport,
	setGuardReportSink,
} from "../../../lib/guardian/report.ts";
import {
	resetUnanswered,
	TAKEN_BACK_AFTER_MS,
} from "../../../lib/guardian/unanswered.ts";
import {
	declareGuards,
	GUARDS,
} from "../../../lib/internal/guardian/guards.ts";
import type { WantEvent } from "../../../lib/internal/session/wants.ts";
import {
	answerStanding,
	bindNoScreen,
	forgetHeard,
	hearWants,
	screenlessCtx,
	standingWant,
} from "../../support/heard-wants.ts";

const BODY = "**Risky Command**\n\n```bash\ngit rebase main\n```";

/** The gate a guard names: itself, its title and what it shows. */
const GATE = {
	guard: GUARDS.history.name,
	title: "Risky Command",
	body: () => BODY,
};

/** The panel that gate would draw. */
const PANEL = {
	title: "Risky Command",
	content: () => ["git rebase main"],
	actions: [{ key: "r", label: "Reject" }],
};

let heard: WantEvent[] = [];
let reports: GuardReport[] = [];

beforeEach(() => {
	heard = hearWants();
	reports = [];
	setGuardReportSink((report) => reports.push(report));
});

afterEach(() => {
	vi.useRealTimers();
	forgetHeard();
	resetUnanswered();
	restoreSessionModes({});
	setGuardReportSink(undefined);
});

describe("a guard's gate in a session bound with no screen", () => {
	it("is said as an approval, and reports that it asked and that its person approved", async () => {
		bindNoScreen();
		const asked = promptGate(screenlessCtx(), GATE, PANEL);

		expect(standingWant(heard)).toMatchObject({
			kind: "approval",
			said: "Risky Command",
			asked: BODY,
		});
		expect(reports, "what was asked is in the transcript").toEqual([
			{ guard: "history", kind: "asked", title: "Risky Command", body: BODY },
		]);

		answerStanding(heard, { value: "approve" });

		await expect(asked).resolves.toEqual({ type: "action", key: "__enter__" });
		expect(reports.slice(1)).toEqual([
			{ guard: "history", kind: "approved", title: "Risky Command" },
		]);
	});

	it("reports that its person rejected it", async () => {
		bindNoScreen();
		const asked = promptGate(screenlessCtx(), GATE, PANEL);

		answerStanding(heard, { value: "r" });

		await expect(asked).resolves.toEqual({ type: "action", key: "r" });
		expect(reports.map((report) => report.kind)).toEqual(["asked", "rejected"]);
	});

	it("is taken back after ten minutes unanswered and refused, in words that say nobody answered", async () => {
		vi.useFakeTimers();
		declareGuards(GUARDS.history);
		setSessionMode(GUARDS.history.name, "block");
		bindNoScreen();
		const approval = approvalUnder(GATE.guard, GATE.title, GATE.body);
		if (approval.kind !== "ask") throw new Error("the gate does not ask");

		const asked = approval.asked((closer) =>
			promptGate(screenlessCtx(), GATE, { ...PANEL, closer }),
		);
		expect(standingWant(heard).kind, "it stands meanwhile").toBe("approval");
		await vi.advanceTimersByTimeAsync(TAKEN_BACK_AFTER_MS);

		await expect(asked, "refused, never let through").resolves.toEqual({
			takenBack: expect.stringContaining(
				"nobody answered its panel in ten minutes",
			),
		});
		expect(heard.at(-1), "the row leaves").toEqual({
			kind: "approval",
			said: null,
		});
		expect(reports.map((report) => report.kind)).toEqual([
			"asked",
			"unanswered",
		]);
	});
});

describe("a guard's gate with no interface in a session not bound so", () => {
	it("answers as cancelled, and neither says nor reports anything", async () => {
		await expect(promptGate(screenlessCtx(), GATE, PANEL)).resolves.toBeNull();

		expect(heard).toEqual([]);
		expect(reports).toEqual([]);
	});
});
