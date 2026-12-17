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

	it("says a reply before the last asked it, where one did", () => {
		const text = beforeAsking(
			"may I merge it.",
			freshSettleFirst(),
			undefined,
			true,
		);

		expect(text).toContain(
			'A reply before your last asks the person: "may I merge it.". It has not reached them yet.',
		);
		expect(text).toContain("If it is theirs, end again on the `Needs you:`");
	});

	it("cuts a long line short", () => {
		const text = settleFirstText("x".repeat(900));

		expect(text).toContain(`"${"x".repeat(400)}…"`);
	});
});
