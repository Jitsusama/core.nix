/**
 * The person's own words, answered from away to an ask a session put
 * by the line its reply closed on, reach the session as a line of
 * theirs: handed over as their talk from the launcher is, which starts
 * the turn and ends what the session asked of them. Until this, such
 * an ask offered no answer anywhere but the session's own window, and
 * an answer written to it was said lost.
 */
import { describe, expect, it } from "vitest";
import {
	TO_APPROVAL,
	TO_APPROVAL_OVER,
} from "../../../extensions/mesh-workflow/peer/steer-unshown.ts";
import { HELD_TALK } from "../../../extensions/mesh-workflow/peer/steerer.ts";
import {
	EARLIER_ENTRY,
	OVER,
} from "../../../extensions/mesh-workflow/steer.ts";
import { ANSWER_TAKEN } from "../../../extensions/mesh-workflow/talks.ts";
import { withSession } from "../../../lib/core/session/index.ts";
import {
	PERSON_ANSWERED,
	PERSON_TALKED,
	talkedAt,
} from "../../../lib/internal/priority/typed.ts";
import { GONE } from "../../../lib/internal/session/took.ts";
import {
	createOwnWants,
	forgetWants,
	type GivenAnswer,
	sessionWants,
	type WantKind,
	wantId,
} from "../../../lib/internal/session/wants.ts";
import {
	isOthersSteerText,
	isPageLine,
} from "../../../lib/mesh/steer-whose.ts";
import {
	ANSWERED,
	ASK,
	answered,
	closingAsk,
	hearing,
	nothingTook,
	panelAsk,
	remembering,
	SESSION,
	SINCE,
	said,
	session,
	useOwnWords,
	WORDS,
} from "./support/own-words.ts";

useOwnWords();

describe("the person's own words, answered from away to an ask that offers no answer", () => {
	it("reach the session as a line of theirs, their words whole", () => {
		const want = closingAsk();
		const one = session();

		answered(one, want, { other: WORDS });

		expect(one.sent, "one message").toHaveLength(1);
		const text = one.sent[0]?.text ?? "";
		expect(text.endsWith(`\n\n${WORDS}`), text).toBe(true);
		expect(isOthersSteerText(text), "read as the person's own").toBe(false);
		// pi reads followUp only into a run, and begins a turn with words that meet none.
		expect(one.sent[0]?.how, "idle, they start its turn").toEqual({
			deliverAs: "followUp",
		});
		expect(one.told, "nothing said lost").toEqual([]);
	});

	// Their words answered from a page end what the session asked,
	// and are known for a page's by whatever reads who is behind it.
	it("reach it as a page's line where a page said them, and as no page's otherwise", () => {
		const pages = session();
		answered(pages, closingAsk(), { other: WORDS }, { page: true });
		withSession(SESSION, () => forgetWants());
		const launchers = session();
		answered(launchers, closingAsk(), { other: WORDS });

		const [page, launcher] = [pages, launchers].map(
			(one) => one.sent[0]?.text ?? "",
		);
		expect(page?.endsWith(`\n\n${WORDS}`), page).toBe(true);
		expect([page, launcher].map((text) => isPageLine(text ?? ""))).toEqual([
			true,
			false,
		]);
		expect(said(pages, PERSON_TALKED), "still their talk").toHaveLength(1);
	});

	it("are said on the bus as their talk, with when they answered, and as no pick", () => {
		const want = closingAsk();
		const one = session();

		answered(one, want, { other: WORDS });

		const talk = said(one, PERSON_TALKED);
		expect(talk, "said once").toHaveLength(1);
		expect(talkedAt(talk[0])?.toISOString(), "when they answered").toBe(
			ANSWERED,
		);
		expect(talk[0], "into no run").toMatchObject({ intoRun: false });
		expect(said(one, PERSON_ANSWERED), "no look was answered").toEqual([]);
		expect(one.talked, "their words lift their own pause").toEqual([
			[ANSWERED, "joel"],
		]);
	});

	it("go into a run under way as their talk does", () => {
		const want = closingAsk();
		const one = session(false);

		answered(one, want, { other: WORDS });

		expect(one.sent.map((sent) => sent.how)).toEqual([{ deliverAs: "steer" }]);
		expect(said(one, PERSON_TALKED)[0]).toMatchObject({ intoRun: true });
	});

	it("are said taken under the id the launcher keeps them by, as a pick is", () => {
		const want = closingAsk();

		const receipt = answered(session(), want, { other: WORDS });

		expect(receipt.map((line) => line.stage)).toEqual(["delivered", "replied"]);
		expect(receipt[1]?.text).toBe(ANSWER_TAKEN);
	});

	it("answer a run ended blocked the same way, and are theirs by the node's word for them", () => {
		const want = closingAsk("blocked");
		const one = session();

		answered(one, want, { other: WORDS }, { from: "person" });

		expect(one.sent).toHaveLength(1);
		expect(said(one, PERSON_TALKED)).toHaveLength(1);
	});
});

describe("an answer that is not the person's own words to such an ask", () => {
	const cases: [string, GivenAnswer, { from?: string; raised?: number }][] = [
		["a peer's words", { other: WORDS }, { from: "Z9Y8X7" }],
		["the machine's words", { other: WORDS }, { from: "machine" }],
		["a pick", { value: "yes" }, {}],
		["blank words", { other: "   " }, {}],
		["a pick naming an asking that gave way", { value: "yes" }, { raised: 7 }],
		[
			"a peer's words naming an asking that gave way",
			{ other: WORDS },
			{ from: "Z9Y8X7", raised: 7 },
		],
	];
	for (const [name, given, over] of cases) {
		it(`reaches nothing, is said lost and leaves the ask standing: ${name}`, () => {
			const heard = hearing();
			const want = closingAsk();
			const one = session();

			nothingTook(one, answered(one, want, given, over), name);

			expect(heard.at(-1), "the ask still stands").toMatchObject({
				said: "Needs you: which of the two goes first?",
			});
		});
	}
});

// A launcher gives their answer to the asking it showed, and the
// session may have asked again, or asked something else, before it
// arrives: until this such words reached nothing and were said lost.
describe("the person's own words, written to an asking that has given way", () => {
	const OTHER = "Needs you: which region should the new store open in first?";

	/** What `one` was handed, said of and logged for words to an asking that gave way. */
	function handedOn(
		one: ReturnType<typeof session>,
		receipt: ReturnType<typeof answered>,
	) {
		expect(one.sent, "handed over once").toHaveLength(1);
		const text = one.sent[0]?.text ?? "";
		expect(text.endsWith(`\n\n${WORDS}`), text).toBe(true);
		expect(isOthersSteerText(text), "read as the person's own").toBe(false);
		expect(one.told, "nothing said lost").toEqual([]);
		expect(receipt.map((line) => line.stage)).toEqual(["delivered", "replied"]);
		expect(receipt[1]?.text).toBe(ANSWER_TAKEN);
		const talk = said(one, PERSON_TALKED);
		expect(talk, "their talk, said once").toHaveLength(1);
		const frame = text.slice(0, text.length - WORDS.length);
		return { earlier: (talk[0] as { earlier?: unknown }).earlier, frame };
	}

	it("reach the session as their line where it asks something else now, named by the line they were shown, and lift no pause", () => {
		const one = session();
		const count = remembering(one);
		const want = closingAsk();
		const raised = count();
		closingAsk("question", OTHER);

		const receipt = answered(one, want, { other: WORDS }, { raised });

		const to = { asking: "other", kind: "question", was: ASK };
		const { earlier, frame } = handedOn(one, receipt);
		expect(earlier).toEqual(to);
		expect(one.talked, "a line that is leave for nothing").toEqual([]);
		expect(one.logged).toEqual([[EARLIER_ENTRY, { ...to, want, raised }]]);
		// Said under the frame their words come in, so no road hands the
		// session a yes to one question as if written to another.
		expect(frame).toContain(`written to an earlier ask of yours: "${ASK}"`);
		expect(frame).toContain(`What you ask them now is another ask: "${OTHER}"`);
		// A yes to what they were shown is no yes to what it became.
		expect(frame).toContain(
			"Take their line as their answer to the earlier ask only where nothing you have learned since they were shown it changes what it rested on; where something has, act on nothing, say so and ask them anew.",
		);
		expect(frame).toContain("leave for nothing you ask now");
		expect(frame).toContain("Tell them first, in one sentence");
		expect(frame, "asks no answer to what stands").not.toContain(
			"then do what is asked",
		);
	});

	it("reach the session as their line where the ask they wrote to was over by then, and lift no pause", () => {
		const one = session();
		// An ask answered already, which still shows as their words come.
		withSession(SESSION, () =>
			sessionWants().raise("question", ASK, SINCE, {
				choices: [],
				allowOther: true,
				take: () => GONE,
			}),
		);
		const want = wantId("question", SINCE.toISOString());

		const receipt = answered(one, want, { other: WORDS });

		const { earlier, frame } = handedOn(one, receipt);
		expect(earlier).toEqual(OVER);
		expect(one.talked, "a line that is leave for nothing").toEqual([]);
		expect(one.logged).toEqual([[EARLIER_ENTRY, { ...OVER, want }]]);
		expect(frame).toContain(
			"an ask of yours that was over by the time it came",
		);
		expect(frame).toContain("not as the answer to anything you ask now");
		expect(frame).toContain("Tell them first, in one sentence");
	});

	it("quote a line of the session's with no bracket that would close the frame early, nor a mark a reader may take to end the quotation", () => {
		const one = session();
		const count = remembering(one);
		const want = closingAsk(
			"question",
			'Needs you: merge [the first] "now\u201d?',
		);
		const raised = count();
		closingAsk("question", OTHER);

		const { frame } = handedOn(
			one,
			answered(one, want, { other: WORDS }, { raised }),
		);

		expect(frame).toContain(`"Needs you: merge [the first) 'now'?"`);
		expect(frame.split('"'), "two quotations, each closed once").toHaveLength(
			5,
		);
		expect(frame.indexOf("]"), "closed once, at its end").toBe(
			frame.trimEnd().length - 1,
		);
	});

	// A run started in a session they hold paused is ended at once: the
	// words would be spent on it while their talk read taken.
	it("are handed to a session they hold paused with no turn, to read once resumed, and lift no pause", () => {
		const one = session(true, true);
		const count = remembering(one);
		const want = closingAsk();
		const raised = count();
		closingAsk("question", OTHER);

		const receipt = answered(one, want, { other: WORDS }, { raised });

		expect(one.sent, "no turn started").toEqual([]);
		expect(one.held).toMatchObject([
			{ said: { customType: HELD_TALK }, how: { triggerTurn: false } },
		]);
		const content = (one.held[0]?.said as { content?: string })?.content ?? "";
		expect(content).toContain(`"${ASK}"`);
		expect(content.endsWith(`\n\n${WORDS}`), content).toBe(true);
		expect(one.talked, "the pause stands").toEqual([]);
		expect(said(one, PERSON_TALKED), "no turn of theirs").toEqual([]);
		expect(receipt[1]?.text).toBe(ANSWER_TAKEN);
		expect(one.logged).toHaveLength(1);
	});

	it("are handed on though the log that counts them can't be written", () => {
		const one = session(true, false, () => {
			throw new Error("the log is gone");
		});
		const count = remembering(one);
		const want = closingAsk();
		const raised = count();
		closingAsk("question", OTHER);

		const receipt = answered(one, want, { other: WORDS }, { raised });

		handedOn(one, receipt);
		expect(one.logged).toEqual([]);
	});

	it("reach the session as their line where it asks nothing now, and lift no pause", () => {
		const one = session();
		const count = remembering(one);
		const want = closingAsk();
		const raised = count();
		withSession(SESSION, () => sessionWants().end("question"));

		const receipt = answered(one, want, { other: WORDS }, { raised });

		const to = { asking: "none", kind: "question", was: ASK };
		const { earlier, frame } = handedOn(one, receipt);
		expect(earlier).toEqual(to);
		expect(one.talked, "a line that is leave for nothing").toEqual([]);
		expect(one.logged).toEqual([[EARLIER_ENTRY, { ...to, want, raised }]]);
		expect(frame).toContain(`written to an earlier ask of yours: "${ASK}"`);
		expect(frame).toContain("You ask them nothing now.");
		expect(frame).toContain(
			"only where nothing you have learned since they were shown it changes what it rested on; where something has, act on nothing, say so and ask them anew. It is leave for nothing else.",
		);
	});

	it("reach the session as an answer to the same ask where it was only said again", () => {
		const one = session();
		const count = remembering(one);
		const want = closingAsk();
		const raised = count();
		closingAsk();
		expect(count(), "said again under another count").not.toBe(raised);

		const receipt = answered(one, want, { other: WORDS }, { raised });

		const to = { asking: "again", kind: "question" };
		const { earlier, frame } = handedOn(one, receipt);
		expect(earlier).toEqual(to);
		expect(frame).toContain("then do what is asked.");
		expect(frame).toContain(
			"They wrote this to the ask you make now, as you said it earlier; you have said it again since.",
		);
		expect(one.talked, "as an answer taken lifts it").toEqual([
			[ANSWERED, "joel"],
		]);
		expect(one.logged).toEqual([[EARLIER_ENTRY, { ...to, want, raised }]]);
	});

	// What can't be shown the same is another: nothing here remembers
	// the asking the answer names.
	it.each([
		["an asking nothing here was shown under", "other", () => closingAsk()],
		["a want this session never said", "none", () => "question@gone"],
	])("reach the session unnamed where they name %s", (_what, asking, asks) => {
		const one = session();
		remembering(one);
		const want = asks();

		const receipt = answered(one, want, { other: WORDS }, { raised: 7 });

		const { earlier, frame } = handedOn(one, receipt);
		expect(earlier).toEqual({ asking, kind: "question" });
		expect(frame).toContain("whose words this session no longer holds");
		expect(frame).toContain("is leave for nothing");
		expect(frame, "no ask to take them as answering").not.toContain(
			"Take their line",
		);
	});

	it("say nothing of an earlier asking where the asking they name still stands", () => {
		const one = session();
		const count = remembering(one);
		const want = closingAsk();

		answered(one, want, { other: WORDS }, { raised: count() });

		expect(said(one, PERSON_TALKED)[0]).not.toHaveProperty("earlier");
		expect(one.logged).toEqual([]);
	});
});

describe("words answered to a want that is no closing-line ask", () => {
	it("go to a panel's own ask of no choices, which takes them as it did", () => {
		const took: GivenAnswer[] = [];
		withSession(SESSION, () =>
			sessionWants().raise("question", "Name the branch", SINCE, {
				choices: [],
				allowOther: true,
				take: (given) => {
					took.push(given);
				},
			}),
		);
		const one = session(false);

		const receipt = answered(one, wantId("question", SINCE.toISOString()), {
			other: "main",
		});

		expect(took, "the panel has them").toEqual([{ other: "main" }]);
		expect(one.sent, "no line beside the panel").toEqual([]);
		expect(said(one, PERSON_TALKED)).toEqual([]);
		expect(receipt.map((line) => line.stage)).toEqual(["delivered", "replied"]);
	});

	it("reach the session as a line written to another ask while a panel that says no ask stands over the closing-line ask", () => {
		const one = session(false);
		const count = remembering(one);
		const want = closingAsk();
		const raised = count();
		withSession(SESSION, () =>
			sessionWants().raise("question", "Three questions, in its window", SINCE),
		);

		answered(one, want, { other: WORDS }, { raised });

		expect(one.sent, "handed over once").toHaveLength(1);
		expect(said(one, PERSON_TALKED)[0]).toMatchObject({
			earlier: { asking: "other", kind: "question", was: ASK },
		});
		expect(one.talked, "a line that is leave for nothing").toEqual([]);
	});

	it("never answer a secret ask", () => {
		withSession(SESSION, () =>
			sessionWants().raise("secret-ask", "A secret for one command", SINCE),
		);
		const one = session();

		const receipt = answered(one, wantId("secret-ask", SINCE.toISOString()), {
			other: WORDS,
		});

		nothingTook(one, receipt, "a secret ask sent home");
	});

	// Until this such words went nowhere and his list said nothing waited
	// (DM2UB0's ruling 8d594a41, 17 December 2026): they approve nothing
	// and lower nothing, and the session is told what they were written to.
	it("answer no held call and no gate, and reach the session as a line written to an approval that still waits", () => {
		const gate: GivenAnswer[] = [];
		const wants: [string, WantKind, () => void][] = [
			[
				"calls held while away",
				"approval",
				() =>
					createOwnWants(sessionWants()).say(
						"approval",
						"2 calls held while you were away",
						SINCE,
						undefined,
						true,
					),
			],
			[
				"a gate that offers a yes",
				"approval",
				() => {
					sessionWants().raise("approval", "Push to main?", SINCE, {
						choices: [{ value: "yes", label: "Yes" }],
						allowOther: false,
						take: (given) => {
							gate.push(given);
						},
					});
				},
			],
		];
		for (const [name, kind, raise] of wants) {
			withSession(SESSION, () => forgetWants());
			withSession(SESSION, raise);
			const one = session();
			const want = wantId(kind, SINCE.toISOString());

			const receipt = answered(one, want, { other: WORDS });

			expect(one.sent, `${name}: handed over once`).toHaveLength(1);
			const text = one.sent[0]?.text ?? "";
			expect(text.endsWith(`\n\n${WORDS}`), text).toBe(true);
			expect(text, name).toContain("written to an approval");
			expect(text, name).toContain("still waits for their pick");
			expect(text, name).toContain("approve nothing");
			expect(said(one, PERSON_TALKED), name).toMatchObject([
				{ earlier: TO_APPROVAL },
			]);
			expect(one.talked, `${name}: lifts no pause`).toEqual([]);
			expect(one.logged, name).toEqual([
				[EARLIER_ENTRY, { ...TO_APPROVAL, want }],
			]);
			expect(
				receipt.map((line) => line.stage),
				name,
			).toEqual(["delivered", "replied"]);
			expect(
				withSession(SESSION, () => sessionWants().stands?.(kind)),
				`${name}: still stands`,
			).toBe(true);
		}
		expect(gate, "the gate took no words").toEqual([]);
	});

	// Where the session's wants are heard, as its bus has them heard,
	// the approval that waits is told from the one they wrote to by
	// when each began (DM2UB0's 8b662820, 17 December 2026): «still
	// waits» is never said of an approval their line was not written to.
	it("reach the session as a line written to an approval that still waits, where the one that stands is the one they wrote to", () => {
		panelAsk("approval", "Push to main?");
		const one = session();
		remembering(one);
		const want = wantId("approval", SINCE.toISOString());

		answered(one, want, { other: WORDS });

		const text = one.sent[0]?.text ?? "";
		expect(text).toContain("still waits for their pick");
		expect(one.logged).toEqual([[EARLIER_ENTRY, { ...TO_APPROVAL, want }]]);
	});

	it("reach the session as a line written to an approval that was over while another waits, each named by when it began", () => {
		panelAsk("approval", "Rebase onto main?");
		const one = session();
		remembering(one);
		const stands = wantId("approval", SINCE.toISOString());
		const want = wantId("approval", "2026-12-17T05:00:00.250Z");
		const to = { asking: "approval-other", over: want, stands };

		const receipt = answered(one, want, { other: WORDS }, { raised: 2 });

		expect(one.sent, "handed over once").toHaveLength(1);
		const text = one.sent[0]?.text ?? "";
		expect(text.endsWith(`\n\n${WORDS}`), text).toBe(true);
		expect(text).toContain(
			"an approval of yours, asked at 2026-12-17T05:00:00Z, that was over",
		);
		expect(text).toContain(
			`Another approval of yours, asked at ${SINCE.toISOString().replace(".000Z", "Z")}, waits for their pick`,
		);
		expect(text).toContain("approve nothing");
		expect(text).not.toContain("still waits");
		expect(said(one, PERSON_TALKED)).toMatchObject([{ earlier: to }]);
		expect(one.talked, "lifts no pause").toEqual([]);
		expect(one.logged).toEqual([[EARLIER_ENTRY, { ...to, want, raised: 2 }]]);
		expect(receipt.map((line) => line.stage)).toEqual(["delivered", "replied"]);
		expect(
			withSession(SESSION, () => sessionWants().stands?.("approval")),
			"the other approval still stands",
		).toBe(true);
	});

	it("reach the session as a line written to an approval that was over, where none stands by then", () => {
		const one = session();
		const want = wantId("approval", SINCE.toISOString());

		const receipt = answered(one, want, { other: WORDS }, { raised: 3 });

		expect(one.sent, "handed over once").toHaveLength(1);
		const text = one.sent[0]?.text ?? "";
		expect(text.endsWith(`\n\n${WORDS}`), text).toBe(true);
		expect(text).toContain("an approval of yours that was over");
		expect(text).toContain("approve nothing");
		expect(said(one, PERSON_TALKED)).toMatchObject([
			{ earlier: TO_APPROVAL_OVER },
		]);
		expect(one.talked, "lifts no pause").toEqual([]);
		expect(one.logged).toEqual([
			[EARLIER_ENTRY, { ...TO_APPROVAL_OVER, want, raised: 3 }],
		]);
		expect(receipt.map((line) => line.stage)).toEqual(["delivered", "replied"]);
	});
});
