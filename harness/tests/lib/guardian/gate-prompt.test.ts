/**
 * A guard's gate put to its person where their session was bound with
 * no screen of pi's: said as an approval they answer from the window
 * that reads the session, each rise and each answer left as a guard's
 * report. What is checked is what the session says on its bus, what
 * the gate answers its guard and what the guard's sink is handed;
 * whatever draws the approval is stood in for by the answer it would
 * send. That one nobody answers is taken back and refused is checked
 * at a guard that asks so, the commit's.
 */

import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { promptGate } from "../../../lib/guardian/gate-prompt.ts";
import {
	type GuardReport,
	setGuardReportSink,
} from "../../../lib/guardian/report.ts";
import { GUARDS } from "../../../lib/internal/guardian/guards.ts";
import {
	answerStanding,
	hearNoScreen,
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

let reports: GuardReport[] = [];

beforeEach(() => {
	reports = [];
	setGuardReportSink((report) => reports.push(report));
});

afterEach(() => setGuardReportSink(undefined));

describe("a guard's gate in a session bound with no screen", () => {
	it("is said as an approval, and reports that it asked and that its person approved", async () => {
		const { heard, ctx } = hearNoScreen();
		const asked = promptGate(ctx, GATE, PANEL);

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
		const { heard, ctx } = hearNoScreen();
		const asked = promptGate(ctx, GATE, PANEL);

		answerStanding(heard, { value: "r" });

		await expect(asked).resolves.toEqual({ type: "action", key: "r" });
		expect(reports.map((report) => report.kind)).toEqual(["asked", "rejected"]);
	});
});

describe("a guard's gate with no interface in a session not bound so", () => {
	it("answers as cancelled, and neither says nor reports anything", async () => {
		const heard = hearWants();

		await expect(promptGate(screenlessCtx(), GATE, PANEL)).resolves.toBeNull();

		expect(heard).toEqual([]);
		expect(reports).toEqual([]);
	});
});
