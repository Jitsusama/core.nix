/**
 * An ask is sent back once, before it reaches its person, to settle
 * what was the session's own.
 *
 * Joel, 14 December: "i have no clue, why are you asking me, figure
 * it out." From 9 to 16 December his own machine's sessions put 172
 * asks to him; 18 they took back themselves before he said a word.
 */

import { describe, expect, it } from "vitest";
import {
	beforeAsking,
	freshSettleFirst,
	settleFirstText,
} from "../../../extensions/away-workflow/settle-first.ts";

describe("an ask nothing says to its person yet", () => {
	it("is sent back with its line, what is theirs alone and where to look first", () => {
		const text = beforeAsking("may I merge it.", freshSettleFirst());

		expect(text).toContain('"may I merge it."');
		expect(text).toContain("It has not reached them yet.");
		expect(text).toContain(
			"a release to production, spending, anything in their name, a step nothing undoes, and taste",
		);
		expect(text).toContain("put what you can't find to the network");
	});

	it("says how an ask that is theirs reaches them", () => {
		expect(settleFirstText("may I deploy.")).toContain(
			"If it is theirs, end again on the `Needs you:` line",
		);
	});

	it("never sends back the run that answers, whatever it ends on", () => {
		const memory = freshSettleFirst();
		beforeAsking("may I merge it.", memory);

		expect(beforeAsking("it is a release: may I deploy.", memory)).toBe(
			undefined,
		);
		expect(memory).toEqual({ sentBack: false });
	});

	it("sends back the ask after that one", () => {
		const memory = freshSettleFirst();
		beforeAsking("may I merge it.", memory);
		beforeAsking(undefined, memory);

		expect(beforeAsking("which of the two.", memory)).toBeDefined();
	});

	it("leaves a run that asks nothing new alone", () => {
		const memory = freshSettleFirst();

		expect(beforeAsking(undefined, memory)).toBe(undefined);
		expect(memory).toEqual({ sentBack: false });
	});

	it("says an earlier reply asked it, where one did", () => {
		const text = beforeAsking(
			"may I merge it.",
			freshSettleFirst(),
			undefined,
			true,
		);

		expect(text).toContain(
			'An earlier reply of yours asks the person: "may I merge it.". It has not reached them yet.',
		);
		expect(text).toContain("If it is theirs, end again on the `Needs you:`");
	});

	it("cuts a long line short", () => {
		const text = settleFirstText("x".repeat(900));

		expect(text).toContain(`"${"x".repeat(400)}…"`);
	});

	it("says nothing of an approval where none of the session's stands", () => {
		expect(settleFirstText("may I merge it.")).not.toContain("approval");
	});
});

// One guarded call stood as an approval on his list, and the reply
// after it asked only that he let that call through: a second row
// and a second bell for one act (VV0WMB's ruling, 17 December).
describe("an ask said while an approval of the session's stands on their list", () => {
	const PUSH = {
		what: "Push to trunk",
		since: Date.parse("2026-12-17T21:10:02Z"),
	};

	it("is sent back saying the approval stands and since when", () => {
		const text = settleFirstText("let the push through.", false, [PUSH]);

		expect(text).toContain(
			'An approval of yours already stands on their list, since 2026-12-17T21:10:02Z: "Push to trunk".',
		);
		expect(text).toContain('asks the person: "let the push through."');
	});

	it("says a line that asks only that call is no second ask, and how the reply ends", () => {
		const text = settleFirstText("let the push through.", false, [PUSH]);

		expect(text).toContain(
			"If your line asks only that they let that call through, it is not a second ask: end your reply unmarked, and say in it that you wait on that approval.",
		);
	});

	it("leaves a line that asks something else to be said again, as one the session is unsure of is", () => {
		const text = settleFirstText("which of the two rooms.", false, [PUSH]);

		expect(text).toContain(
			"If it asks something else, it is weighed as any ask is, below: said again, it is listed and rings. Where you are unsure whether it is new, say it again.",
		);
		expect(text).toContain("If it is theirs, end again on the `Needs you:`");
	});

	it("names each that stands, and one whose start nothing says by no time", () => {
		const text = settleFirstText("let them through.", true, [
			PUSH,
			{ what: "Delete the branch" },
		]);

		expect(text).toContain(
			'2 approvals of yours already stand on their list: "Push to trunk", since 2026-12-17T21:10:02Z; "Delete the branch".',
		);
		expect(text).toContain("let one of those calls through");
	});
});
