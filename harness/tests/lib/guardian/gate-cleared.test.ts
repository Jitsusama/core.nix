/**
 * A guard's gate the person clears from away, giving no yes and no no.
 *
 * A clearing never grants: the gate's panel comes down, its row leaves
 * the person's list and the guarded call is refused, in words that say
 * the person cleared it and send the session on by another road. It is
 * taken only where this machine's node vouched it was given at a
 * window of the person's own, as a pick of the gate's is, and a gate
 * whose asker names nothing to clear it by takes none. One drawn on
 * pi's screen is checked beside its row (gate-row-on-screen.test.ts).
 * Whatever draws the gate is stood in for by what it would send.
 */

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { approvalUnder } from "../../../lib/guardian/apply.ts";
import { promptGate } from "../../../lib/guardian/gate-prompt.ts";
import {
	type GuardReport,
	setGuardReportSink,
} from "../../../lib/guardian/report.ts";
import {
	resetUnanswered,
	standingAsks,
} from "../../../lib/guardian/unanswered.ts";
import { resetAway } from "../../../lib/internal/away/state.ts";
import { UNREAD, UNVOUCHED } from "../../../lib/internal/session/took.ts";
import {
	answerStanding,
	hearNoScreen,
	standingWant,
} from "../../support/heard-wants.ts";
import { declareApproval } from "./declared-approval.ts";

const GUARD = "t-cleared";
const TITLE = "Send message to #ops";
const CLEARED = { cleared: true } as const;

/** The panel the gate would draw: Enter lets the call run, r stops it. */
const PANEL = {
	title: TITLE,
	content: () => ["hi"],
	actions: [{ key: "r", label: "Reject" }],
};

let reports: GuardReport[];

beforeEach(() => {
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
	reports = [];
	setGuardReportSink((report) => reports.push(report));
	declareApproval(GUARD);
});

afterEach(() => {
	vi.unstubAllEnvs();
	setGuardReportSink(undefined);
	resetUnanswered();
	resetAway();
});

/** Ask under `guard` in a session bound with no screen: its wants, and what asking came to. */
function asked(guard = GUARD) {
	const { heard, ctx } = hearNoScreen();
	const approval = approvalUnder(guard, TITLE, () => "hi");
	if (approval.kind !== "ask") throw new Error(`it ${approval.kind}, not ask`);
	const gate = { guard, title: TITLE, body: () => "hi" };
	const answer = approval.asked((closer) =>
		promptGate(ctx, gate, { ...PANEL, closer }),
	);
	return { heard, answer };
}

describe("a guard's gate the person clears from away", () => {
	it("says on its row that its panel takes a clearing", async () => {
		const { heard, answer } = asked();

		expect(standingWant(heard).ask).toMatchObject({ clears: true });

		answerStanding(heard, { value: "r" });
		await answer;
	});

	it("refuses the guarded call, saying the person cleared it and how to go on", async () => {
		const { heard, answer } = asked();

		expect(answerStanding(heard, CLEARED), "taken").toBe(true);

		const came = (await answer) as { takenBack?: string; answer?: unknown };
		expect(came.answer, "no answer, so nothing runs").toBeUndefined();
		expect(came.takenBack).toContain(`Not done (${TITLE})`);
		expect(came.takenBack).toContain(
			"cleared by the person: no yes and no no, which grants nothing, so the call is refused",
		);
		expect(came.takenBack).toContain("do not try another way round the gate");
		expect(came.takenBack).toContain(
			"Make the call again only if what it asks changes.",
		);
		expect(heard.at(-1)?.said, "its row is lowered").toBeNull();
		expect(standingAsks()).toEqual([]);
	});

	it("reports the gate unanswered, cleared by the person, by no road that says they answered it", async () => {
		const { heard, answer } = asked();

		answerStanding(heard, CLEARED);
		await answer;

		expect(reports.map((report) => report.kind)).toEqual([
			"asked",
			"unanswered",
		]);
		expect(reports.at(-1)).toMatchObject({
			guard: GUARD,
			title: `${TITLE}, cleared by the person`,
			answered: { road: "closer" },
		});
	});

	it.each([
		["a terminal the node proved a login for", { asked: {} }],
		["a page", { asked: { surface: "launcher" }, page: true as const }],
		["nobody the node vouched for", {}],
	])(
		"takes no clearing given by %s: the gate stands, and a pick at their window answers it",
		async (_who, giver) => {
			const { heard, answer } = asked();

			expect(answerStanding(heard, CLEARED, giver)).toBe(UNVOUCHED);
			expect(standingWant(heard).ask?.choices, "it stands").toHaveLength(2);
			expect(reports.map((report) => report.kind)).toEqual(["asked"]);

			answerStanding(heard, { value: "r" });
			expect(await answer).toEqual({ answer: { type: "action", key: "r" } });
		},
	);
});

describe("a gate that names nothing to clear it by", () => {
	it("takes no clearing, says none on its row and stands for a pick", async () => {
		const { heard, ctx } = hearNoScreen();
		const gate = { guard: GUARD, title: TITLE };
		const answer = promptGate(ctx, gate, PANEL);

		expect(standingWant(heard).ask?.clears, "its row").toBeUndefined();
		expect(answerStanding(heard, CLEARED)).toBe(UNREAD);

		answerStanding(heard, { value: "r" });
		expect(await answer).toEqual({ type: "action", key: "r" });
	});
});
