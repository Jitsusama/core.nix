import { describe, expect, it } from "vitest";
import {
	type StandingContextLedger,
	type StandingContextWording,
	standingContextAfterCompaction,
	standingContextTurn,
} from "../../../lib/prompt/index.ts";
import { sectionName } from "../../../lib/prompt/standing.ts";

const WORDING: StandingContextWording = {
	customType: "probe-context",
	inPrompt: (text) => `\n\n[Probe] ${text}`,
	changed: (text) =>
		`[Probe] Now: ${text ?? "nothing is loaded."} This supersedes the earlier probe context.`,
};

function turn(ledger: StandingContextLedger, current: string | null) {
	return standingContextTurn(WORDING, ledger, current);
}

describe("standingContextTurn", () => {
	it("puts the context in its prompt section on the first turn", () => {
		const first = turn({}, "Quest QEST-1 loaded.");
		expect(first.section).toBe("[Probe] Quest QEST-1 loaded.");
		expect(first.message).toBeUndefined();
	});

	it("keeps the section byte-identical when the state changes", () => {
		const first = turn({}, "Quest QEST-1 loaded.");
		const later = turn(first.ledger, "Quest QEST-1 loaded. Focused: PLAN-1.");
		expect(later.section).toBe(first.section);
	});

	it("says what changed once, in a hidden message worded by the caller", () => {
		const first = turn({}, "Quest QEST-1 loaded.");
		const current = "Quest QEST-1 loaded. Focused: PLAN-1.";
		const later = turn(first.ledger, current);
		expect(later.message).toEqual({
			customType: "probe-context",
			content: `[Probe] Now: ${current} This supersedes the earlier probe context.`,
			display: false,
		});
		expect(turn(later.ledger, current).message).toBeUndefined();
	});

	it("says so when the state is cleared, keeping the frozen text", () => {
		const first = turn({}, "Quest QEST-1 loaded.");
		const later = turn(first.ledger, null);
		expect(later.section).toBe(first.section);
		expect(later.message?.content).toContain("nothing is loaded.");
	});

	it("leaves the prompt alone and sends a message for state that arrives mid-session", () => {
		const first = turn({}, null);
		expect(first.section).toBeUndefined();
		const later = turn(first.ledger, "Quest QEST-1 loaded.");
		expect(later.section).toBeUndefined();
		expect(later.message?.content).toContain("Quest QEST-1 loaded.");
	});

	it("says the current state again after a compaction summarised the message away", () => {
		const first = turn({}, "Quest QEST-1 loaded.");
		const current = "Quest QEST-1 loaded. Focused: PLAN-1.";
		const told = turn(first.ledger, current);
		const after = turn(standingContextAfterCompaction(told.ledger), current);
		expect(after.section).toBe(first.section);
		expect(after.message?.content).toContain(current);
	});

	it("hands the caller the frozen text beside the state, to word a change against it", () => {
		// The frozen text is in the system prompt for good, so a change
		// worded as what differs from it reads whole however much of the
		// conversation a compaction took.
		const against: StandingContextWording = {
			...WORDING,
			changed: (text, frozen) => `${frozen} became ${text}`,
		};
		const first = standingContextTurn(against, {}, "one");
		const second = standingContextTurn(against, first.ledger, "two");
		const third = standingContextTurn(against, second.ledger, "three");
		expect([second.message?.content, third.message?.content]).toEqual([
			"one became two",
			"one became three",
		]);
		const late = standingContextTurn(against, turn({}, null).ledger, "one");
		expect(late.message?.content, "frozen on nothing").toBe("null became one");
	});

	it("keeps what was told, and says nothing, while the state isn't known", () => {
		// A source that can't be read now, as a file whose keeper is
		// starting, has not changed: saying it gone and then whole again
		// would pay for it twice.
		const first = turn({}, "Quest QEST-1 loaded.");
		const told = turn(first.ledger, "Quest QEST-2 loaded.");
		const unknown = standingContextTurn(WORDING, told.ledger, undefined);
		expect(unknown.message, "nothing is said").toBeUndefined();
		expect(unknown.section, "the section stands").toBe(first.section);
		expect(unknown.ledger, "what was told stands").toEqual(told.ledger);
		expect(
			turn(unknown.ledger, "Quest QEST-2 loaded.").message,
			"and the same state, known again, is not said twice",
		).toBeUndefined();
	});

	it("freezes on nothing where the state isn't known at the first turn", () => {
		const first = standingContextTurn(WORDING, {}, undefined);
		expect(first.section).toBeUndefined();
		expect(first.ledger).toEqual({ frozen: null, delivered: null });
		const later = turn(first.ledger, "Quest QEST-1 loaded.");
		expect(later.message?.content, "it is said once known").toContain(
			"Quest QEST-1 loaded.",
		);
	});

	it("sends nothing after a compaction when the state is still the frozen one", () => {
		const first = turn({}, "Quest QEST-1 loaded.");
		const after = turn(
			standingContextAfterCompaction(first.ledger),
			"Quest QEST-1 loaded.",
		);
		expect(after.message).toBeUndefined();
	});
});

describe("sectionName", () => {
	it("names a section in the characters pi allows", () => {
		expect(sectionName("quest-context")).toBe("quest-context");
		expect(sectionName("Slack Identity")).toBe("slack_identity");
		expect(sectionName("1st")).toBe("standing_1st");
	});
});
