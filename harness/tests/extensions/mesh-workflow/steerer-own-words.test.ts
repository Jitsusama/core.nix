/**
 * The person's own words, answered from away to an ask a session put
 * by the line its reply closed on, reach the session as a line of
 * theirs: handed over as their talk from the launcher is, which starts
 * the turn and ends what the session asked of them. Until this, such
 * an ask offered no answer anywhere but the session's own window, and
 * an answer written to it was said lost.
 */
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { heardWant } from "../../../extensions/mesh-workflow/peer/bus.ts";
import type { MeshState } from "../../../extensions/mesh-workflow/peer/mesh.ts";
import {
	createSteerer,
	HELD_TALK,
} from "../../../extensions/mesh-workflow/peer/steerer.ts";
import {
	ANSWER_GONE,
	ANSWER_NOT_TAKEN,
	ANSWER_TAKEN,
	ANSWER_UNNAMED,
	ANSWER_UNNAMED_WHY,
	EARLIER_ENTRY,
	OVER,
	UNNAMED_ENTRY,
} from "../../../extensions/mesh-workflow/steer.ts";
import { withSession } from "../../../lib/core/session/index.ts";
import {
	PERSON_ANSWERED,
	PERSON_TALKED,
	talkedAt,
} from "../../../lib/internal/priority/typed.ts";
import { LINE_ASK } from "../../../lib/internal/session/line-ask.ts";
import { GONE } from "../../../lib/internal/session/took.ts";
import {
	createOwnWants,
	forgetWants,
	type GivenAnswer,
	onWants,
	sessionWants,
	type WantEvent,
	type WantKind,
	wantId,
} from "../../../lib/internal/session/wants.ts";
import { inboxOf } from "../../../lib/mesh/steer.ts";
import {
	isOthersSteerText,
	isPageLine,
} from "../../../lib/mesh/steer-whose.ts";
import { talkFile } from "../../../lib/mesh/talk.ts";

const ADDRESS = "A1B2C3";
const SESSION = "s-own-words";
/** When the ask began to stand, by which its want is known. */
const SINCE = new Date("2026-12-14T12:00:00.000Z");
/** When the person answered, as the node that relayed it says. */
const ANSWERED = "2026-12-14T12:04:10.000Z";
const WORDS = "Yes, go with your choice: merge the first, hold the second.";
/** The id the launcher keeps his answer under, and waits to hear of. */
const TALK = "said-7-own";

let roots: string[] = [];
afterEach(() => {
	vi.useRealTimers();
	withSession(SESSION, () => forgetWants());
	for (const root of roots) rmSync(root, { recursive: true, force: true });
	roots = [];
});

/** What the session's wants say from here on, on a bus of its own. */
function hearing(): WantEvent[] {
	const bus = createEventBus();
	const heard: WantEvent[] = [];
	onWants(bus, (want) => heard.push(want));
	withSession(SESSION, () => sessionWants().bind(bus));
	return heard;
}

const ASK = "Needs you: which of the two goes first?";

/** The session asks by its reply's closing line, as its own wants say it. */
function closingAsk(kind: WantKind = "question", line = ASK): string {
	withSession(SESSION, () =>
		createOwnWants(sessionWants()).say(
			kind,
			line,
			SINCE,
			undefined,
			false,
			false,
			{ ask: LINE_ASK },
		),
	);
	return wantId(kind, SINCE.toISOString());
}

/** The session, idle or in a run, and what reached it; `log` writes its log, where that fails. */
function session(idle = true, paused = false, log = () => {}) {
	const sent: { text: string; how: unknown }[] = [];
	const held: { said: unknown; how: unknown }[] = [];
	const emitted: [string, unknown][] = [];
	const told: string[] = [];
	const talked: unknown[][] = [];
	const logged: [string, unknown][] = [];
	const state = {
		peer: {
			addresses: [ADDRESS],
			session: SESSION,
			want: () => undefined,
			settle: () => undefined,
		},
		paths: {},
		wanting: new Map(),
		pausing: { talked: (...said: unknown[]) => talked.push(said), paused },
		ctx: {
			isIdle: () => idle,
			sessionManager: { getSessionId: () => SESSION },
			hasUI: true,
			ui: { notify: (text: string) => told.push(text) },
		},
		pi: {
			on: () => undefined,
			events: {
				on: () => () => undefined,
				emit: (name: string, heard: unknown) => emitted.push([name, heard]),
			},
			sendUserMessage: (text: string, how: unknown) => sent.push({ text, how }),
			sendMessage: (said: unknown, how: unknown) => held.push({ said, how }),
			appendEntry: (type: string, data: unknown) => {
				log();
				logged.push([type, data]);
			},
		},
	};
	// Only what words answered to an ask reach of a peer's whole state.
	const m = state as unknown as MeshState;
	return { m, sent, held, emitted, told, talked, logged };
}

/**
 * Have `one` remember what the session's wants say from here on, as
 * its bus has it do, answering the count each asking was said under.
 */
function remembering(one: ReturnType<typeof session>): () => number {
	const bus = createEventBus();
	let count = 0;
	onWants(bus, (want) => {
		heardWant(one.m, want);
		if ("ask" in want) count = want.ask?.raised ?? count;
	});
	withSession(SESSION, () => sessionWants().bind(bus));
	return () => count;
}

/**
 * Hand the session an answer to the want `want` names, as its inbox
 * does, answering what the talk kept under its id says of it since.
 */
function answered(
	one: ReturnType<typeof session>,
	want: string,
	given: GivenAnswer,
	over: { from?: string; raised?: number; page?: true } = {},
): { stage: string; text?: string; why?: string }[] {
	const root = mkdtempSync(join(tmpdir(), "steerer-own-words-"));
	roots.push(root);
	const inbox = inboxOf(root, ADDRESS);
	createSteerer(one.m).answerFromAway(
		{
			text: "",
			act: "answer",
			from: over.from ?? "joel",
			want,
			given,
			...(over.raised === undefined ? {} : { raised: over.raised }),
			...(over.page === undefined ? {} : { page: over.page }),
			at: ANSWERED,
			file: "f",
			id: TALK,
		},
		inbox,
	);
	return readFileSync(talkFile(inbox, TALK), "utf8")
		.trim()
		.split("\n")
		.map((line) => JSON.parse(line));
}

/** What the bus heard said under `name`. */
function said(one: ReturnType<typeof session>, name: string): unknown[] {
	return one.emitted.filter(([heard]) => heard === name).map(([, it]) => it);
}

/** That nothing reached the session, and the answer is said lost. */
function nothingTook(
	one: ReturnType<typeof session>,
	receipt: ReturnType<typeof answered>,
	why: string,
): void {
	expect(one.sent, `${why}: nothing handed over`).toEqual([]);
	expect(said(one, PERSON_TALKED), `${why}: no talk of theirs`).toEqual([]);
	expect(one.told, why).toEqual([ANSWER_GONE]);
	expect(receipt, `${why}: said failed, with why`).toMatchObject([
		{ stage: "failed", why: ANSWER_NOT_TAKEN },
	]);
}

describe("the person's own words, answered from away to an ask that offers no answer", () => {
	it("reach the session as a line of theirs, their words whole", () => {
		const want = closingAsk();
		const one = session();

		answered(one, want, { other: WORDS });

		expect(one.sent, "one message").toHaveLength(1);
		const text = one.sent[0]?.text ?? "";
		expect(text.endsWith(`\n\n${WORDS}`), text).toBe(true);
		expect(isOthersSteerText(text), "read as the person's own").toBe(false);
		expect(one.sent[0]?.how, "idle, they start its turn").toBeUndefined();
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

	it("quote a line of the session's with no bracket that would close the frame early, nor a mark that would end the quotation", () => {
		const one = session();
		const count = remembering(one);
		const want = closingAsk("question", 'Needs you: merge [the first] "now"?');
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

// An answer that names no asking went to whichever ask its want said
// as it arrived: their words to one question marked and ended the
// next, and a pick was taken by a gate they had not read.
describe("an answer naming no asking, to a want that has said more than one ask", () => {
	const OTHER = "Needs you: which region should the new store open in first?";
	const GATE = wantId("approval", SINCE.toISOString());
	/** Let `minutes` go by on the clock these cases read. */
	const pass = (minutes: number) =>
		vi.setSystemTime(Date.now() + minutes * 60_000);

	beforeEach(() => {
		vi.useFakeTimers({ toFake: ["Date"] });
	});

	/** Two gates, the second raised over the first, and what each took. */
	function gates(allowOther = false): GivenAnswer[] {
		const took: GivenAnswer[] = [];
		for (const said of ["Push to main?", "Delete the branch?"]) {
			withSession(SESSION, () =>
				sessionWants().raise("approval", said, SINCE, {
					choices: [{ value: "yes", label: "Yes" }],
					allowOther,
					take: (given) => {
						took.push(given);
					},
				}),
			);
		}
		return took;
	}

	it("hands their words on as their line, marked as answering no asking they can be shown to have read", () => {
		const one = session();
		remembering(one);
		const want = closingAsk();
		closingAsk("question", OTHER);
		pass(2);

		const receipt = answered(one, want, { other: WORDS });

		expect(one.sent, "handed over once").toHaveLength(1);
		const text = one.sent[0]?.text ?? "";
		expect(text.endsWith(`\n\n${WORDS}`), "as typed").toBe(true);
		expect(isOthersSteerText(text), "read as the person's own").toBe(false);
		const frame = text.slice(0, text.length - WORDS.length);
		expect(frame).toContain("in a line that names no ask of yours");
		expect(frame).toContain("nothing shows which of them they read");
		expect(frame).toContain(`What you ask them now: "${OTHER}"`);
		expect(frame).toContain(
			"Where you can't tell, act on nothing, say so and ask them anew.",
		);
		expect(frame).toContain("Tell them first, in one sentence");
		expect(frame, "asks no answer to what stands").not.toContain(
			"then do what is asked",
		);
		const to = { asking: "unshown", kind: "question" };
		expect(said(one, PERSON_TALKED)).toMatchObject([{ earlier: to }]);
		expect(one.talked, "a line that lifts no pause").toEqual([]);
		expect(one.logged).toEqual([[EARLIER_ENTRY, { ...to, want }]]);
		expect(one.told, "nothing said lost").toEqual([]);
		expect(receipt.map((line) => line.stage)).toEqual(["delivered", "replied"]);
	});

	// An ask said in the minute before their line can't be shown read
	// (VV0WMB, 17 December 2026): a line that would answer the ask
	// before it alike is held to neither, and the ask made anew for it
	// is held to that no more, so a bare yes is turned back once.
	it("has the session hold a line that answers both asks alike to neither, once, where the ask that stands was said within the minute", () => {
		const one = session();
		remembering(one);
		const want = closingAsk();
		pass(5);
		closingAsk("question", OTHER);

		answered(one, want, { other: WORDS });
		closingAsk("question", "Needs you: the merge, or the region?");
		answered(one, want, { other: WORDS });

		const [held, plain] = one.sent.map((sent) => sent.text);
		expect(held).toContain(
			`You said it less than a minute before their line came, so nothing shows they read it, and the ask before it was: "${ASK}".`,
		);
		expect(held).toContain(
			"Where their words would answer both alike, as a bare yes would, you can't tell: act on nothing, tell them in one line which two asks they could mean and ask them anew, once.",
		);
		expect(plain, "the ask made anew").not.toContain("less than a minute");
		const to = { asking: "unshown", kind: "question" };
		expect(said(one, PERSON_TALKED)).toMatchObject([
			{ earlier: to },
			{ earlier: to },
		]);
		expect(one.logged).toEqual([
			[EARLIER_ENTRY, { ...to, asking: "unshown-in-the-minute", want }],
			[EARLIER_ENTRY, { ...to, want }],
		]);
	});

	it("hands their words to a session they hold paused with no turn", () => {
		const one = session(true, true);
		remembering(one);
		const want = closingAsk();
		closingAsk("question", OTHER);

		const receipt = answered(one, want, { other: WORDS });

		expect(one.sent, "no turn started").toEqual([]);
		expect(one.held).toMatchObject([
			{ said: { customType: HELD_TALK }, how: { triggerTurn: false } },
		]);
		const content = (one.held[0]?.said as { content?: string })?.content ?? "";
		expect(content).toContain("in a line that names no ask of yours");
		expect(content.endsWith(`\n\n${WORDS}`), content).toBe(true);
		expect(receipt[1]?.text).toBe(ANSWER_TAKEN);
		expect(one.talked, "the pause stands").toEqual([]);
	});

	// A want can say no ask, with a line over the asks it has said: a
	// pick then came for a question it no longer asks, and their words
	// are theirs to the session all the same.
	it("says a pick came for no ask where the want says none now, and hands their words on as asking nothing", () => {
		const one = session();
		remembering(one);
		const want = closingAsk();
		closingAsk("question", OTHER);
		withSession(SESSION, () =>
			sessionWants().raise("question", "Three questions, in its window", SINCE),
		);

		const receipt = answered(one, want, { value: "yes" });
		answered(one, want, { other: WORDS });

		expect(one.told, "the pick: gone, not waiting").toEqual([ANSWER_GONE]);
		expect(receipt).toMatchObject([{ stage: "failed" }]);
		expect(one.sent, "their words, handed over once").toHaveLength(1);
		expect(one.sent[0]?.text).toContain(
			"You ask them nothing that takes an answer now.",
		);
	});

	it("gives a pick to no ask, says why on its talk and leaves the want as it was", () => {
		const heard = hearing();
		const took = gates();
		const stood = heard.length;
		const one = session();

		const receipt = answered(one, GATE, { value: "yes" });

		expect(took, "neither gate took it").toEqual([]);
		expect(one.sent, "nothing handed over").toEqual([]);
		expect(one.told).toEqual([ANSWER_UNNAMED]);
		expect(receipt).toMatchObject([
			{ stage: "failed", why: ANSWER_UNNAMED_WHY },
		]);
		expect(ANSWER_UNNAMED_WHY, "why, in words its giver can show").toMatch(
			/^it named none of the asks .*: it still waits, as it now reads$/,
		);
		expect(one.logged).toEqual([[UNNAMED_ENTRY, { want: GATE, gave: "pick" }]]);
		expect(heard.length, "nothing said anew, so nothing rings").toBe(stood);
	});

	it("hands their words on from a gate that takes words too, and gives the gate none of them", () => {
		const one = session();
		remembering(one);
		const took = gates(true);

		answered(one, GATE, { other: WORDS });

		expect(took, "neither gate took them").toEqual([]);
		expect(one.sent, "handed over once").toHaveLength(1);
		expect(said(one, PERSON_TALKED)).toMatchObject([
			{ earlier: { asking: "unshown", kind: "approval" } },
		]);
	});

	it("gives blank words to nothing, as a pick", () => {
		hearing();
		const took = gates(true);
		const one = session();

		const receipt = answered(one, GATE, { other: "  " });

		expect(took).toEqual([]);
		expect(one.sent).toEqual([]);
		expect(one.told).toEqual([ANSWER_UNNAMED]);
		expect(receipt).toMatchObject([{ stage: "failed" }]);
		expect(one.logged).toEqual([
			[UNNAMED_ENTRY, { want: GATE, gave: "words" }],
		]);
	});

	it("takes a pick that names the asking the want says, as before", () => {
		const took = gates();
		const one = session();
		const count = remembering(one);

		const receipt = answered(one, GATE, { value: "yes" }, { raised: count() });

		expect(took).toEqual([{ value: "yes" }]);
		expect(receipt.map((line) => line.stage)).toEqual(["delivered", "replied"]);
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

	it("never answer a held call, a gate or a secret ask", () => {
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
			[
				"a secret ask sent home",
				"secret-ask",
				() => {
					sessionWants().raise("secret-ask", "A secret for one command", SINCE);
				},
			],
		];
		for (const [name, kind, raise] of wants) {
			withSession(SESSION, () => forgetWants());
			withSession(SESSION, raise);
			const one = session();

			const receipt = answered(one, wantId(kind, SINCE.toISOString()), {
				other: WORDS,
			});

			nothingTook(one, receipt, name);
		}
		expect(gate, "the gate took no words").toEqual([]);
	});
});
