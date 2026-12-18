import { describe, expect, it } from "vitest";
import {
	kindOfDecision,
	saysNotHisToAnswer,
	whatHeDid,
	whyTakenBack,
} from "../../scripts/ask-words.ts";

describe("whatHeDid", () => {
	it("reads a plain answer as answered", () => {
		expect(whatHeDid("yes, go with the second one")).toBe("answered");
	});

	it("reads a line that sends the ask back as the session's to settle", () => {
		for (const line of [
			"why are you asking me, figure it out",
			"2 - why do you need me for this, can't you figure out the best plan",
			"do that and you need no permission",
			"you should not be presenting me with this",
			"stop waiting on me for this",
			"figure this out and take it off my list",
		]) {
			expect(whatHeDid(line), line).toBe("yours-to-settle");
		}
	});

	it("reads a line that asks what was asked as not understood", () => {
		for (const line of [
			"explain what you are waiting on me for please",
			"what are you asking me for?",
			"i am so confused about this",
			"not enough context for me to answer",
			"help me understand what this is",
		]) {
			expect(whatHeDid(line), line).toBe("not-understood");
		}
	});

	it("reads a part sent back over a part not understood", () => {
		expect(whatHeDid("1 - explain more. 2 - why are you asking me")).toBe(
			"yours-to-settle",
		);
	});

	it("reads a yes and nothing more as a bare yes", () => {
		for (const line of ["yes", "go ahead", "Sure, do it.", "post it", "1"]) {
			expect(whatHeDid(line), line).toBe("bare-yes");
		}
		expect(whatHeDid("yes, but keep the old name")).toBe("answered");
	});

	it("leaves a request for help as it is", () => {
		expect(whatHeDid("help me figure this out")).toBe("answered");
	});
});

describe("whyTakenBack", () => {
	it("reads an ask carried to be asked again elsewhere as carried", () => {
		expect(
			whyTakenBack(
				"Needs you: nothing, carried to another machine and asked again there",
			),
		).toBe("carried");
	});

	it("reads an ask he answered in another place as answered", () => {
		for (const line of [
			"Needs you: nothing, the write was approved and the draft is open.",
			"Needs you: nothing, you picked the second on the row.",
			"Needs you: nothing, your yes came through the gate.",
		]) {
			expect(whyTakenBack(line), line).toBe("answered");
		}
	});

	it("leaves an ask ended any other way as taken back", () => {
		for (const line of [
			"Needs you: nothing",
			"Needs you: nothing, a peer answered it.",
			"Needs you: nothing, I carried on without it and the tests pass.",
			"Needs you: nothing, the look row carries the question.",
		]) {
			expect(whyTakenBack(line), line).toBe("taken-back");
		}
	});
});

describe("saysNotHisToAnswer", () => {
	it("holds for a line that says he should not have been asked", () => {
		expect(
			saysNotHisToAnswer("why are you asking me?"),
			"a line asking why he is asked says it is not his to answer",
		).toBe(true);
	});

	it("does not hold for an instruction that only reads so after an ask", () => {
		expect(
			saysNotHisToAnswer("dig into the code and figure this out"),
			"an instruction alone does not say he should not have been asked",
		).toBe(false);
	});
});

describe("kindOfDecision", () => {
	it("reads what is his by a rule before a plain go", () => {
		expect(kindOfDecision("your go to deploy it to production")).toBe(
			"production",
		);
		expect(kindOfDecision("say yes to the $40 a month plan")).toBe("spending");
		expect(kindOfDecision("say post it to send the reply in your name")).toBe(
			"his-name",
		);
		expect(kindOfDecision("may I delete the old branches")).toBe("no-undo");
		expect(kindOfDecision("sign in to the registry once")).toBe("access");
		expect(kindOfDecision("tell me how the page looks to you")).toBe("taste");
	});

	it("reads a go, a choice and the rest", () => {
		expect(kindOfDecision("shall I carry on with the second part")).toBe(
			"go-ahead",
		);
		expect(kindOfDecision("which of the two homes it gets")).toBe("choice");
		expect(kindOfDecision("one thing on the cloud session")).toBe("other");
	});
});
