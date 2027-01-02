/**
 * Questions still waiting on an answer: asked again of the peer that
 * owes one, and said to be stuck to the peer that asked.
 */
import { describe, expect, it } from "vitest";
import type { Message } from "../../../lib/mesh/message.ts";
import {
	AGAIN_TEXT_CHARS,
	AGAIN_WHOLE_CHARS,
	ASK_AGAIN_MS,
	createAwaiting,
	createOwing,
	gapAfter,
	LONGEST_GAP_MS,
	MOST_ASKED_AGAIN,
	MOST_TAKEN_BACK,
	OWED_FOR_MS,
	owesAnswer,
	STUCK_AGAIN_MS,
	shortAgain,
} from "../../../lib/mesh/owed.ts";

const HOUR = 60 * 60 * 1000;

/** How many of `looks`, one each ASK_AGAIN_MS, hand the question again. */
function askings(
	owing: ReturnType<typeof createOwing>,
	looks: number,
	after: () => void = () => {},
): number {
	let times = 0;
	for (let one = 1; one <= looks; one++) {
		times += owing.due(asked + one * ASK_AGAIN_MS).length;
		after();
	}
	return times;
}

const asked = Date.parse("2026-10-25T23:37:00.000Z");

function question(over: Partial<Message> = {}): Message {
	return {
		v: 1,
		id: "1-20KSI7-1-aaaa",
		at: new Date(asked).toISOString(),
		from: "20KSI7",
		to: ["@P9R1KI"],
		text: "is kestrel ready again?",
		intent: "question",
		pid: 1,
		...over,
	};
}

describe("whether a message owes its sender an answer", () => {
	it("does as a question a peer put", () => {
		expect(owesAnswer(question()), "a peer's question").toBe(true);
	});

	it("doesn't as anything but a question", () => {
		expect(owesAnswer(question({ intent: "fyi" })), "an fyi").toBe(false);
	});

	it("doesn't as one that crossed from another realm, where no answer reaches", () => {
		expect(owesAnswer(question({ fromRealm: "personal" })), "crossed").toBe(
			false,
		);
	});

	it("doesn't as one its machine's node vouched for as its own, which no cell answers", () => {
		expect(
			owesAnswer(question({ from: "mycelium@osprey", saidByNode: true })),
			"the node's own question is owed an answer",
		).toBe(false);
	});

	// HBZALA, 16 December: a name is only what its sender wrote, so one
	// shaped as a node's says nothing of who asked.
	it.each(["mycelium@osprey", "MYCELIUM@room_7", "machine"])(
		"does as one merely signed %s, a node's name any sender can write",
		(from) => {
			expect(owesAnswer(question({ from })), from).toBe(true);
		},
	);

	it("does as one signed node@osprey, which signs a carry the node chose and no question of its own", () => {
		expect(owesAnswer(question({ from: "node@osprey" })), "node@").toBe(true);
	});
});

describe("answers owed", () => {
	it("asks again once the question has waited, and no sooner", () => {
		const owing = createOwing();
		owing.owe(question(), asked);

		expect(owing.due(asked + ASK_AGAIN_MS - 1)).toEqual([]);
		expect(owing.due(asked + ASK_AGAIN_MS)).toEqual([
			{ message: question(), handed: 1 },
		]);
		expect(owing.due(asked + ASK_AGAIN_MS + 1)).toEqual([]);
	});

	it("stops asking once answered", () => {
		const owing = createOwing();
		owing.owe(question(), asked);
		owing.paid(question().id);
		expect(owing.due(asked + ASK_AGAIN_MS)).toEqual([]);
	});

	it("owes nothing for a question handed over again after its answer", () => {
		// A question that waited through a stalled run rides into a later
		// turn too, after the peer has answered it.
		const owing = createOwing();
		owing.owe(question(), asked);
		owing.paid(question().id, asked + 1000);
		owing.owe(question(), asked + 2000);

		expect(owing.due(asked + 2000 + ASK_AGAIN_MS)).toEqual([]);
	});

	it("asks again at the first pace twice, then ever slower, to at most two hours apart", () => {
		const owing = createOwing();
		owing.owe(question(), asked);
		const at: number[] = [];
		for (let now = asked; now <= asked + 12 * HOUR; now += ASK_AGAIN_MS) {
			if (owing.due(now).length > 0) at.push((now - asked) / 60_000);
		}
		expect(at.slice(0, 7), "minutes after asking").toEqual([
			5, 10, 20, 40, 80, 160, 280,
		]);
		expect(at[7], "two hours on from the last").toBe(400);
		expect(gapAfter(100), "the slowest pace").toBe(LONGEST_GAP_MS);
	});

	// On 1 January 2027 a session sat on nine questions from 06:09 to
	// 15:39; each was let go at the hour, asked only twice.
	it("still asks a question nine hours on that nobody has answered", () => {
		const owing = createOwing();
		const letGo: string[] = [];
		owing.owe(question(), asked);
		let last = 0;
		for (let now = asked; now <= asked + 9 * HOUR; now += ASK_AGAIN_MS) {
			if (owing.due(now, undefined, (m) => letGo.push(m.id)).length > 0)
				last = now;
		}
		expect(letGo, "still owed").toEqual([]);
		expect(
			asked + 9 * HOUR - last,
			"asked within the last two hours",
		).toBeLessThanOrEqual(LONGEST_GAP_MS);
	});

	it("owes a question no more once it is a day old", () => {
		const late = createOwing();
		late.owe(question(), asked + OWED_FOR_MS);
		expect(late.due(asked + OWED_FOR_MS + ASK_AGAIN_MS)).toEqual([]);
	});

	it("owes nothing for a question its asker withdrew, even handed over again", () => {
		const owing = createOwing();
		owing.owe(question(), asked);
		owing.withdrawn(question().id, asked + 1000);
		owing.owe(question(), asked + 2000);

		expect(owing.due(asked + 2000 + ASK_AGAIN_MS)).toEqual([]);
	});

	it("keeps a question held back owed, uncounted, to hand once let go", () => {
		const owing = createOwing();
		owing.owe(question(), asked);
		const held = Array.from(
			{ length: MOST_ASKED_AGAIN + 1 },
			(_, one) =>
				owing.due(asked + (one + 1) * ASK_AGAIN_MS, () => true).length,
		);
		expect(held, "held back").toEqual([0, 0, 0]);
		expect(owing.due(asked + 5 * ASK_AGAIN_MS), "let go").toEqual([
			{ message: question(), handed: 1 },
		]);
	});

	it("owes a question held back no longer than the hour, saying it let it go", () => {
		const owing = createOwing();
		const letGo: string[] = [];
		owing.owe(question(), asked);
		expect(
			owing.due(
				asked + OWED_FOR_MS + 1,
				() => true,
				(message) => letGo.push(message.id),
			),
			"held",
		).toEqual([]);
		expect(letGo, "let go at the first look past the hour").toEqual([
			question().id,
		]);
		owing.due(asked + OWED_FOR_MS + 2, undefined, (message) =>
			letGo.push(message.id),
		);
		expect(letGo, "no longer owed, so let go once").toEqual([question().id]);
	});

	it("lets a question go only once it is a day old, saying so once", () => {
		const owing = createOwing();
		const letGo: number[] = [];
		owing.owe(question(), asked);
		const looks = OWED_FOR_MS / ASK_AGAIN_MS + 2;
		for (let one = 1; one <= looks; one++) {
			const now = asked + one * ASK_AGAIN_MS;
			owing.due(now, undefined, () => letGo.push(now - asked));
		}
		expect(letGo, "let go once, past the day").toEqual([
			OWED_FOR_MS + ASK_AGAIN_MS,
		]);
	});

	it("doesn't count an asking whose answer was refused", () => {
		const owing = createOwing();
		owing.owe(question(), asked);
		for (let one = 1; one <= MOST_ASKED_AGAIN; one++) {
			owing.due(asked + one * ASK_AGAIN_MS);
			owing.refused(question().id);
		}
		expect(
			owing.due(asked + (MOST_ASKED_AGAIN + 1) * ASK_AGAIN_MS),
			"still asked",
		).toEqual([{ message: question(), handed: 1 }]);
	});

	it("takes back an asking once, however many answers to it are refused", () => {
		const owing = createOwing();
		owing.owe(question(), asked);
		owing.due(asked + ASK_AGAIN_MS);
		owing.due(asked + 2 * ASK_AGAIN_MS);
		owing.refused(question().id);
		owing.refused(question().id);
		const times = Array.from(
			{ length: MOST_ASKED_AGAIN + 1 },
			(_, one) => owing.due(asked + (one + 3) * ASK_AGAIN_MS).length,
		);
		// One taken back leaves a single asking at the first pace before
		// it slows; two would have left two.
		expect(times, "asked once at the first pace").toEqual([1, 0, 1]);
	});

	it("takes back only so many askings, its asker coming and going", () => {
		const looks = HOUR / ASK_AGAIN_MS;
		const steady = createOwing();
		steady.owe(question(), asked);
		const owing = createOwing();
		owing.owe(question(), asked);
		const times = askings(owing, looks, () => owing.refused(question().id));
		expect(
			times,
			"asked as often as one never refused, and once more for each taken back",
		).toBe(askings(steady, looks) + MOST_TAKEN_BACK);
	});

	it("says whether it held a question back at its last look", () => {
		const owing = createOwing();
		const said: boolean[] = [];
		const gone = [true, true, false, true];
		owing.owe(question(), asked);
		gone.forEach((held, one) => {
			owing.due(asked + (one + 1) * ASK_AGAIN_MS, (_message, heldLastLook) => {
				said.push(heldLastLook);
				return held;
			});
		});
		expect(said, "held before each look").toEqual([false, true, true, false]);
	});

	it("says whether a question it lets go was ever held back", () => {
		const owing = createOwing();
		const never = question({ id: "2-20KSI7-1-bbbb" });
		const letGo: [string, boolean][] = [];
		const say = (message: { id: string }, onceHeld: boolean) =>
			letGo.push([message.id, onceHeld]);
		owing.owe(question(), asked);
		owing.owe(never, asked);
		owing.due(
			asked + ASK_AGAIN_MS,
			(message) => message.id === question().id,
			say,
		);
		for (let one = 2; one <= OWED_FOR_MS / ASK_AGAIN_MS + 1; one++)
			owing.due(asked + one * ASK_AGAIN_MS, undefined, say);
		expect(letGo, "each let go once, the held one said held").toEqual([
			[question().id, true],
			[never.id, false],
		]);
	});

	it("forgets a question's holds once it is answered", () => {
		const owing = createOwing();
		const letGo: boolean[] = [];
		owing.owe(question(), asked);
		owing.due(asked + ASK_AGAIN_MS, () => true);
		owing.paid(question().id, asked + ASK_AGAIN_MS);
		// Looks inside the hour and past it: one still owed would be let go
		// at its last asking, said once held.
		const looks = Math.floor(OWED_FOR_MS / ASK_AGAIN_MS) + 1;
		for (let one = 2; one <= looks; one++)
			owing.due(asked + one * ASK_AGAIN_MS, undefined, (_message, onceHeld) =>
				letGo.push(onceHeld),
			);
		expect(letGo, "nothing left to let go").toEqual([]);
		// Handed over again once its answer is forgotten, it is let go with
		// no hold of the last time (round 000014 on #2803, F1).
		const again = asked + (looks + 2) * ASK_AGAIN_MS;
		owing.due(again);
		owing.owe(question(), again);
		owing.due(again + ASK_AGAIN_MS, undefined, (_message, onceHeld) =>
			letGo.push(onceHeld),
		);
		expect(letGo, "let go once, never held this time").toEqual([false]);
	});

	it("takes back nothing from a question not yet asked again", () => {
		const looks = HOUR / ASK_AGAIN_MS;
		const steady = createOwing();
		steady.owe(question(), asked);
		const owing = createOwing();
		owing.owe(question(), asked);
		owing.refused(question().id);
		expect(askings(owing, looks), "asked as one never refused").toBe(
			askings(steady, looks),
		);
	});

	it("counts from when it was last handed over", () => {
		const owing = createOwing();
		owing.owe(question(), asked);
		owing.owe(question(), asked + 60_000);
		expect(owing.due(asked + ASK_AGAIN_MS)).toEqual([]);
		expect(owing.due(asked + 60_000 + ASK_AGAIN_MS)).toHaveLength(1);
	});
});

describe("answers awaited", () => {
	it("says a question is stuck, once, with whoever has not answered", () => {
		const awaiting = createAwaiting();
		const both = question({ from: "P9R1KI", to: ["@Y2YBTS", "@85PKB2"] });
		awaiting.asked(both, ["P9R1KI", "WCJQSG"], asked);
		awaiting.answered(both.id, () => ["85PKB2", "EB40158D"]);

		expect(awaiting.stuck(asked + ASK_AGAIN_MS - 1)).toEqual([]);
		expect(awaiting.stuck(asked + ASK_AGAIN_MS)).toEqual([
			{ message: both, waitingOn: ["Y2YBTS"] },
		]);
		expect(awaiting.stuck(asked + 2 * ASK_AGAIN_MS)).toEqual([]);
	});

	// Told once only, an asker lost sight of a question that stayed
	// stuck for hours (1 January 2027).
	it("says a question is still stuck each hour it stays so", () => {
		const awaiting = createAwaiting();
		const one = question({ from: "P9R1KI", to: ["@Y2YBTS"] });
		awaiting.asked(one, ["P9R1KI"], asked);
		const first = asked + ASK_AGAIN_MS;
		expect(awaiting.stuck(first)).toHaveLength(1);
		expect(awaiting.stuck(first + STUCK_AGAIN_MS - 1)).toEqual([]);
		expect(awaiting.stuck(first + STUCK_AGAIN_MS)).toEqual([
			{ message: one, waitingOn: ["Y2YBTS"] },
		]);
		awaiting.answered(one.id, () => ["Y2YBTS"]);
		expect(awaiting.stuck(first + 2 * STUCK_AGAIN_MS)).toEqual([]);
	});

	it("awaits nothing once every address has answered, or none was named", () => {
		const awaiting = createAwaiting();
		const one = question();
		awaiting.asked(one, ["20KSI7"], asked);
		awaiting.answered(one.id, () => ["WCJQSG", "P9R1KI"]);
		awaiting.asked(question({ id: "2", to: ["#quest/wcjqsg"] }), [], asked);
		awaiting.asked(question({ id: "3", to: ["@20KSI7"] }), ["20KSI7"], asked);
		awaiting.asked(
			question({ id: "4", intent: "fyi", to: ["@P9R1KI"] }),
			[],
			asked,
		);
		expect(awaiting.stuck(asked + ASK_AGAIN_MS)).toEqual([]);
	});

	// On 24 November a withdrawn need was still said to be stuck, and put
	// to the cell it had been sent to in error.
	it("awaits nothing for a question this peer withdrew", () => {
		const awaiting = createAwaiting();
		const one = question({ from: "FZ9MFJ", to: ["@ZYT5ZL"] });
		const other = question({ id: "2", from: "FZ9MFJ", to: ["@SS241B"] });
		awaiting.asked(one, ["FZ9MFJ"], asked);
		awaiting.asked(other, ["FZ9MFJ"], asked);
		awaiting.asked(
			question({
				id: "3",
				from: "FZ9MFJ",
				to: ["@ZYT5ZL"],
				intent: "fyi",
				supersedes: one.id,
			}),
			["FZ9MFJ"],
			asked + 1000,
		);

		expect(awaiting.stuck(asked + ASK_AGAIN_MS)).toEqual([
			{ message: other, waitingOn: ["SS241B"] },
		]);
	});

	// What a session says of itself stands while it holds, so the
	// questions out are read as often as asked and none is used up.
	it("names the questions out past their time, as often as asked, oldest first", () => {
		const awaiting = createAwaiting();
		const one = question({ from: "FZ9MFJ", to: ["@ZYT5ZL", "@SS241B"] });
		const later = question({ id: "2", from: "FZ9MFJ", to: ["@SS241B"] });
		awaiting.asked(later, ["FZ9MFJ"], asked + 1000);
		awaiting.asked(one, ["FZ9MFJ"], asked);
		expect(awaiting.silent(asked + ASK_AGAIN_MS - 1)).toEqual([]);
		awaiting.stuck(asked + ASK_AGAIN_MS + 1000);

		const silent = awaiting.silent(asked + ASK_AGAIN_MS + 1000);

		expect(silent).toEqual([
			{ message: one, waitingOn: ["ZYT5ZL", "SS241B"], sent: asked },
			{ message: later, waitingOn: ["SS241B"], sent: asked + 1000 },
		]);
		expect(awaiting.silent(asked + ASK_AGAIN_MS + 1000)).toEqual(silent);
	});

	it("names a question out no more once it is answered, withdrawn or a day old", () => {
		const awaiting = createAwaiting();
		const one = question({ from: "FZ9MFJ", to: ["@ZYT5ZL"] });
		const other = question({ id: "2", from: "FZ9MFJ", to: ["@SS241B"] });
		const third = question({ id: "3", from: "FZ9MFJ", to: ["@P9R1KI"] });
		for (const each of [one, other, third]) {
			awaiting.asked(each, ["FZ9MFJ"], asked);
		}
		awaiting.stuck(asked + ASK_AGAIN_MS);

		awaiting.answered(one.id, () => ["ZYT5ZL"]);
		awaiting.asked(
			question({ id: "4", intent: "fyi", supersedes: other.id }),
			["FZ9MFJ"],
			asked + ASK_AGAIN_MS,
		);

		expect(
			awaiting.silent(asked + ASK_AGAIN_MS).map(({ message }) => message),
		).toEqual([third]);
		expect(awaiting.silent(asked + OWED_FOR_MS)).toEqual([]);
	});

	it("looks up who answered only for a question it awaits", () => {
		// Every peer sees every answer, and looking one up reads every presence.
		const awaiting = createAwaiting();
		let lookups = 0;
		const from = () => {
			lookups += 1;
			return ["P9R1KI"];
		};
		awaiting.answered("someone else's question", from);
		expect(lookups, "looked up an answer to another peer").toBe(0);

		awaiting.asked(question(), ["20KSI7"], asked);
		awaiting.answered(question().id, from);
		expect(lookups, "didn't look up an answer it awaited").toBe(1);
	});
});

describe("a question's words, handed again", () => {
	/** Words of five letters and a space, `count` of them. */
	const words = (count: number) => "abcde ".repeat(count);

	/** What stands before the cut's own line, that line, and what follows. */
	const parts = (text: string) => {
		const cut =
			/^([\s\S]*)\n(\[\d+ characters cut here\.[^\n]*\])\n([\s\S]*)$/.exec(
				text,
			);
		return { head: cut?.[1] ?? "", line: cut?.[2] ?? "", tail: cut?.[3] ?? "" };
	};

	it("are the same message, up to where a cut would save less than its line costs", () => {
		const whole = question({ text: "a".repeat(AGAIN_WHOLE_CHARS) });

		expect(shortAgain(whole)).toBe(whole);
	});

	it("are shorter than they were, from the first length that is cut", () => {
		const long = question({ text: "a".repeat(AGAIN_WHOLE_CHARS + 1) });

		expect(shortAgain(long).text.length).toBeLessThan(long.text.length);
	});

	it("keep their opening and their end, where the question often is", () => {
		const long = question({ text: `OPENING ${words(300)}THE-END?` });

		const { head, tail } = parts(shortAgain(long).text);

		expect(head.startsWith("OPENING abcde"), head.slice(0, 20)).toBe(true);
		expect(long.text.startsWith(head), "its opening as it was").toBe(true);
		expect(tail.endsWith("abcde THE-END?"), tail.slice(-20)).toBe(true);
		expect(long.text.endsWith(tail), "its end as it was").toBe(true);
	});

	it("keep no more of their own words than the limit, and nearly that", () => {
		const long = question({ text: words(300) });

		const { head, tail } = parts(shortAgain(long).text);

		expect(head.length + tail.length).toBeLessThanOrEqual(AGAIN_TEXT_CHARS);
		expect(head.length + tail.length).toBeGreaterThan(AGAIN_TEXT_CHARS - 20);
	});

	it("say between the two how much was cut and how the whole is read", () => {
		const long = question({ text: words(300) });

		const { head, line, tail } = parts(shortAgain(long).text);

		expect(line).toBe(
			`[${long.text.length - head.length - tail.length} characters cut here. You were handed the whole of this when it was first put: session_recall with this message's id as its query finds it.]`,
		);
	});

	it("are cut between words rather than inside one", () => {
		const long = question({ text: words(300) });

		const { head, tail } = parts(shortAgain(long).text);

		expect(head.endsWith("abcde"), head.slice(-12)).toBe(true);
		expect(tail.startsWith("abcde"), tail.slice(0, 12)).toBe(true);
	});

	it("are cut at a line's end as at a word's", () => {
		const long = question({ text: "abcde\n".repeat(300) });

		const { head, tail } = parts(shortAgain(long).text);

		expect(head.endsWith("abcde\nabcde"), head.slice(-16)).toBe(true);
		expect(tail.startsWith("abcde\nabcde"), tail.slice(0, 16)).toBe(true);
	});

	it("are cut at the limit itself, where no word ends near it", () => {
		const long = question({ text: "a".repeat(1000) });

		const { head, tail } = parts(shortAgain(long).text);

		expect(head.length + tail.length).toBe(AGAIN_TEXT_CHARS);
	});

	it("are cut at the limit itself, where a word ends only far from it", () => {
		const long = question({ text: `abcde ${"a".repeat(1000)} abcde` });

		const { head, tail } = parts(shortAgain(long).text);

		expect(head.length + tail.length).toBe(AGAIN_TEXT_CHARS);
	});

	it.each([
		["before the cut", `${"a".repeat(239)}${"\u{1F600}".repeat(300)}a`],
		["after it", `${"a".repeat(240)}${"\u{1F600}".repeat(300)}`],
	])("never leave half a character %s", (_where, text) => {
		const again = shortAgain(question({ text })).text;

		// A half alone: a high one no low one follows, or a low one no
		// high one leads.
		expect(again).not.toMatch(
			/[\uD800-\uDBFF](?![\uDC00-\uDFFF])|(?<![\uD800-\uDBFF])[\uDC00-\uDFFF]/,
		);
	});

	it("keep everything else of the message", () => {
		const long = question({ text: words(300), re: "an-earlier-one" });

		expect({ ...shortAgain(long), text: "" }).toEqual({ ...long, text: "" });
	});
});
