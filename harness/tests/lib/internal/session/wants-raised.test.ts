/**
 * Which raising of its want an ask is: the count each ask says, and
 * that an answer naming one is taken only while the want says it. One
 * naming none is taken as now only by a want that has said one ask.
 */

import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
	answerWant,
	askFrom,
	createOwnWants,
	createWants,
	forgetWants,
	type GivenAnswer,
	onWants,
	type WantEvent,
	wantId,
} from "../../../../lib/internal/session/wants.ts";

const AT = new Date("2026-10-22T08:00:00.000Z");
const LATER = new Date("2026-10-22T08:05:00.000Z");

/** A bus with wants bound to it, and everything said on it. */
function bound() {
	const bus = createEventBus();
	const heard: WantEvent[] = [];
	onWants(bus, (want) => heard.push(want));
	// Counting from nothing, so a case can say a raising by its number.
	const wants = createWants(0);
	wants.bind(bus);
	return { bus, heard, wants };
}

afterEach(() => {
	vi.useRealTimers();
	forgetWants();
});

describe("the raising an ask says", () => {
	// An answer is read off one ask and sent a moment later: an ask raised
	// over it meanwhile, offering the same value, took it as its own.
	it("says which raising an ask is, and takes an answer naming one only while the want says it", () => {
		const { heard, wants } = bound();
		const send: GivenAnswer[] = [];
		const remove: GivenAnswer[] = [];
		const raisedNow = () => {
			const last = heard.at(-1);
			return last !== undefined && "ask" in last ? last.ask?.raised : undefined;
		};
		wants.raise("approval", "Send the draft?", AT, {
			choices: [{ value: "yes", label: "Yes" }],
			take: (given) => send.push(given),
		});
		const first = raisedNow();
		const lowerSecond = wants.raise("approval", "Remove the tree?", LATER, {
			choices: [{ value: "yes", label: "Yes" }],
			take: (given) => remove.push(given),
		});
		const second = raisedNow();
		const id = wantId("approval", AT.toISOString());
		const yes = { value: "yes" };

		expect(
			[typeof first, typeof second, first !== second],
			"each ask names a raising of its own",
		).toEqual(["number", "number", true]);
		expect(
			answerWant(id, yes, wants, first),
			"an answer to the ask beneath",
		).toBe(false);
		expect(answerWant(id, yes, wants, second), "one to the ask said").toBe(
			true,
		);
		lowerSecond();
		expect(raisedNow(), "the first is said again as itself").toBe(first);
		expect(answerWant(id, yes, wants, second), "one to the ask lowered").toBe(
			false,
		);
		expect(answerWant(id, yes, wants, first), "one to the ask now said").toBe(
			true,
		);
		expect({ send, remove }, "what each panel took").toEqual({
			send: [yes],
			remove: [yes],
		});
	});

	// Council 000065: a count kept by each want would give a third ask
	// the number of the second, once that was lowered.
	it("gives an ask raised once another was lowered a raising neither had", () => {
		const { heard, wants } = bound();
		const taken: GivenAnswer[] = [];
		const ask = () => ({
			choices: [{ value: "yes", label: "Yes" }],
			take: (given: GivenAnswer) => taken.push(given),
		});
		const raisedNow = () => {
			const last = heard.at(-1);
			return last !== undefined && "ask" in last ? last.ask?.raised : undefined;
		};
		const id = wantId("approval", AT.toISOString());
		wants.raise("approval", "Send the draft?", AT, ask());
		const first = raisedNow();
		const lowerSecond = wants.raise("approval", "Remove it?", LATER, ask());
		const second = raisedNow();
		lowerSecond();

		wants.raise("approval", "Push the branch?", LATER, ask());

		const third = raisedNow();
		expect(typeof third, "the third says a raising").toBe("number");
		expect([first, second], "one of its own").not.toContain(third);
		expect(
			answerWant(id, { value: "yes" }, wants, second),
			"an answer to the ask lowered",
		).toBe(false);
		expect(taken, "no panel took it").toEqual([]);
	});

	it("refuses an answer naming a raising of a want since ended and raised afresh", () => {
		const { heard, wants } = bound();
		const taken: GivenAnswer[] = [];
		const ask = () => ({
			choices: [{ value: "yes", label: "Yes" }],
			take: (given: GivenAnswer) => taken.push(given),
		});
		const id = wantId("approval", AT.toISOString());
		wants.raise("approval", "Send the draft?", AT, ask());
		const last = heard.at(-1);
		const first = last !== undefined && "ask" in last ? last.ask?.raised : 0;
		wants.end("approval");

		// The same kind at the same moment: the same id.
		wants.raise("approval", "Remove the tree?", AT, ask());

		expect(
			answerWant(id, { value: "yes" }, wants, first),
			"an answer to the want as it stood before it ended",
		).toBe(false);
		expect(taken, "the ask raised afresh took nothing").toEqual([]);
	});

	// Council 000065: a question kept through a park or a host's restart
	// is said again under its old id by wants made anew, whose count began
	// at one again, so an answer written before named an ask raised after.
	it("counts from when the wants were made, so wants made anew repeat no raising", () => {
		vi.useFakeTimers({ now: AT });
		const yes = { value: "yes" };
		const raisedBy = (wants: ReturnType<typeof createWants>) => {
			const bus = createEventBus();
			const heard: WantEvent[] = [];
			onWants(bus, (want) => heard.push(want));
			wants.bind(bus);
			const taken: GivenAnswer[] = [];
			wants.raise("question", "Keep the bar?", AT, {
				choices: [{ value: "yes", label: "Yes" }],
				take: (given) => taken.push(given),
			});
			const last = heard.at(-1);
			const raised =
				last !== undefined && "ask" in last ? last.ask?.raised : undefined;
			return { raised, taken };
		};
		const before = createWants();
		const first = raisedBy(before);
		vi.setSystemTime(LATER);

		const anew = createWants();
		const second = raisedBy(anew);

		expect(first.raised, "counted from its making").toBe(AT.getTime() + 1);
		expect(second.raised, "and from its own").toBe(LATER.getTime() + 1);
		expect(
			answerWant(wantId("question", AT.toISOString()), yes, anew, first.raised),
			"an answer written before the wants were made anew",
		).toBe(false);
		expect(second.taken, "the ask raised since took nothing").toEqual([]);
	});

	// Two raisings of one ask in the same words differ only by their
	// raising, and the want must still say which stands.
	it("says the raising beneath again where it differs from the one lowered by its raising alone", () => {
		const { heard, wants } = bound();
		const ask = {
			choices: [{ value: "yes", label: "Yes" }],
			take: () => {},
		};
		const raisedNow = () => {
			const last = heard.at(-1);
			return last !== undefined && "ask" in last ? last.ask?.raised : undefined;
		};
		wants.raise("approval", "Send the draft?", AT, ask);
		const first = raisedNow();
		const lowerSecond = wants.raise("approval", "Send the draft?", AT, ask);
		const said = heard.length;

		lowerSecond();

		expect(heard.length, "said again").toBe(said + 1);
		expect(raisedNow(), "as the raising beneath").toBe(first);
	});

	it("reads a raising from outside only where it is a count", () => {
		const read = (raised: unknown) => askFrom({ choices: [], raised });

		expect(read(3), "a count").toEqual({ choices: [], raised: 3 });
		for (const none of ["3", 0, -1, 1.5, null]) {
			expect(read(none), `no count: ${String(none)}`).toEqual({ choices: [] });
		}
	});
});

// An answer that names no raising went to whichever ask its want said
// as it arrived, so a yes the person gave one question could land on
// the next, whose words they had not read.
describe("an answer naming no raising", () => {
	const id = wantId("approval", AT.toISOString());
	const yes = { value: "yes" };
	const words = { other: "Go ahead, but not tonight." };

	/** Wants bound to a bus, and an ask that takes a yes or words. */
	function asking() {
		const { bus, heard, wants } = bound();
		const taken: [string, GivenAnswer][] = [];
		const ask = (name: string) => ({
			choices: [{ value: "yes", label: "Yes" }],
			allowOther: true,
			take: (given: GivenAnswer) => taken.push([name, given]),
		});
		return { bus, heard, wants, taken, ask };
	}

	it("is taken as now by a want that has said one ask", () => {
		const { wants, taken, ask } = asking();
		wants.raise("approval", "Send the draft?", AT, ask("send"));

		expect(answerWant(id, yes, wants), "a pick").toBe(true);
		expect(answerWant(id, words, wants), "their words").toBe(true);
		expect(taken).toEqual([
			["send", yes],
			["send", words],
		]);
	});

	it("is taken by no ask of a want that has said more than one, and says so", () => {
		const { heard, wants, taken, ask } = asking();
		wants.raise("approval", "Send the draft?", AT, ask("send"));
		const lowerSecond = wants.raise(
			"approval",
			"Remove the tree?",
			LATER,
			ask("remove"),
		);
		const said = heard.length;

		expect(answerWant(id, yes, wants), "a pick, over two asks").toBe("unnamed");
		expect(answerWant(id, words, wants), "their words").toBe("unnamed");
		lowerSecond();
		expect(
			answerWant(id, yes, wants),
			"a pick, once the first is said again: it may answer the second",
		).toBe("unnamed");
		expect(taken, "no ask took any of them").toEqual([]);
		expect(heard.length, "and the want said nothing anew for them").toBe(
			said + 1,
		);
		const last = heard.at(-1);
		const first = last !== undefined && "ask" in last ? last.ask?.raised : 0;
		expect(answerWant(id, yes, wants, first), "one naming the ask said").toBe(
			true,
		);
	});

	it("counts no raising the want never said, nor one ask said again in place", () => {
		const { wants, taken, ask } = asking();
		const own = createOwnWants(wants);
		const more = { ask: ask("send") };
		own.say("approval", "Send the draft?", AT, undefined, false, false, more);
		// Beneath the ask, so the want never says it.
		wants.raise(
			"approval",
			"Held: push the branch",
			LATER,
			ask("held"),
			"",
			true,
		);
		own.say(
			"approval",
			"Send the draft now?",
			LATER,
			undefined,
			false,
			false,
			more,
		);

		expect(answerWant(id, yes, wants), "naming none, of one ask").toBe(true);
		expect(taken).toEqual([["send", yes]]);
	});

	it("counts from the want's present id, begun anew by an ask over an answer nobody read", () => {
		const { wants, taken, ask } = asking();
		const read = "Answered you: the build is green.";
		wants.raise("question", read, AT, undefined, undefined, false, true);
		const lowerFirst = wants.raise("question", "Deploy?", AT, ask("deploy"));
		lowerFirst();
		wants.raise("question", "Roll back?", LATER, ask("back"));

		expect(
			answerWant(wantId("question", LATER.toISOString()), yes, wants),
			"the one ask said under the id it was begun anew at",
		).toBe(true);
		expect(taken).toEqual([["back", yes]]);
	});

	// A question taken back and asked again within the hour is said
	// from its old start, so under its old id: what the id said before
	// its want ended, the person may still be answering.
	it("counts what its id said before the want ended, where it is said again from its old start", () => {
		const { wants, taken, ask } = asking();
		const lowerFirst = wants.raise("approval", "Send it?", AT, ask("send"));
		const lowerSecond = wants.raise("approval", "Drop it?", AT, ask("drop"));
		lowerFirst();
		lowerSecond();
		wants.raise("approval", "Drop it?", AT, ask("again"));

		expect(answerWant(id, yes, wants)).toBe("unnamed");
		expect(taken).toEqual([]);
	});

	// Bound to no bus, a want says nothing: nobody read an ask raised
	// then, so nobody's answer can be one to it.
	it("counts no ask raised while bound to no bus, which nobody was shown", () => {
		const { bus, wants, taken, ask } = asking();
		wants.unbind(bus);
		wants.raise("approval", "Send it?", AT, ask("send"));
		wants.raise("approval", "Drop it?", AT, ask("drop"));
		wants.bind(bus);

		expect(answerWant(id, yes, wants), "the one ask a bus was said").toBe(true);
		expect(taken).toEqual([["drop", yes]]);
	});
});

// A new process counts anew from its clock, so an ask its session kept
// on disk and raised again was another ask to whatever knew it by its
// count: it rang a second time, and a put-off of it was undone.
describe("an ask kept through a start of its session", () => {
	const BEGUN = 1_800_000_000_000;
	const ask = { choices: [{ value: "yes", label: "Yes" }], take: () => {} };

	/** Wants made at `BEGUN`, and the count each raising of them is said under. */
	function made() {
		const wants = createWants(BEGUN);
		const raise = (
			raised: number | undefined,
			kind: "approval" | "question" = "approval",
		) => {
			const more = raised === undefined ? undefined : { raised };
			const lower = wants.raise(
				kind,
				"Close it?",
				AT,
				ask,
				"",
				false,
				false,
				more,
			);
			return { counted: wants.namedAs?.(lower)?.raised, lower };
		};
		return { wants, raise };
	}

	it("is said under the count it had, one from before these wants were made", () => {
		const bus = createEventBus();
		const heard: WantEvent[] = [];
		onWants(bus, (want) => heard.push(want));
		const { wants, raise } = made();
		wants.bind(bus);

		const { counted } = raise(BEGUN - 60_000);

		expect(counted).toBe(BEGUN - 60_000);
		expect(heard.at(-1)).toMatchObject({ ask: { raised: BEGUN - 60_000 } });
		expect(raise(undefined).counted, "the next counts on as it would").toBe(
			BEGUN + 1,
		);
	});

	it("is said under a count these wants gave it themselves, once that raising is lowered", () => {
		const { raise } = made();
		const first = raise(undefined);
		first.lower();

		expect(raise(first.counted).counted).toBe(BEGUN + 1);
		expect(raise(undefined).counted, "the count went back").toBe(BEGUN + 2);
	});

	it("counts anew where the count is one these wants have yet to reach, one a raising standing has, or none", () => {
		const { raise } = made();

		expect(raise(BEGUN + 5).counted, "one yet to be counted").toBe(BEGUN + 1);
		expect(raise(7).counted, "one from before").toBe(7);
		expect(raise(7).counted, "one a raising standing has").toBe(BEGUN + 2);
		expect(raise(7, "question").counted, "one another kind's has").toBe(
			BEGUN + 3,
		);
		expect(raise(0).counted, "no count").toBe(BEGUN + 4);
		expect(raise(1.5).counted, "no whole number").toBe(BEGUN + 5);
	});

	it("is named by its want's start and its count while it stands, and by nothing once lowered", () => {
		const { wants } = made();
		const first = wants.raise("approval", "Close it?", AT, ask);
		const second = wants.raise("approval", "Merge it?", LATER, ask);

		expect(
			wants.namedAs?.(second),
			"it stands under the first's start",
		).toEqual({ since: AT.toISOString(), raised: BEGUN + 2 });
		first();
		expect(wants.namedAs?.(first)).toBeUndefined();
		expect(wants.namedAs?.(second)?.since).toBe(AT.toISOString());
	});
});
