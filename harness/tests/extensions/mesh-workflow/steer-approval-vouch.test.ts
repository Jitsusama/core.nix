/**
 * An answer to an approval in a session whose pi draws nothing.
 *
 * Such a session says a guard's gate as an approval to whatever reads
 * its node, and a yes to it lets a guarded call run. A steer's file
 * says whom it claims and never who wrote it, so the gate itself takes
 * a pick only where this machine's node vouched that the person gave
 * it at a window of their own: not by the file's name, as an older or
 * unreached node leaves it read, not on his bare login and not on a
 * page's vouch. It is left untaken with its ask standing, and its why
 * goes to his list. The rule is the gate's own raising's: a row held
 * for his word, a question's answer and a session pi draws read as
 * they did.
 *
 * His words run no call, so they reach the session as a line of his
 * whatever vouched them and whatever became of the approval, a row
 * held for his word among them: said written to an approval that
 * still waits where the session asks one, and to one that was over
 * where it asks none, as in a session opened anew from its log, which
 * knows nothing of what it asked before. They answer nothing, so what
 * stands goes on standing for his pick. And a pick that named a
 * raising since given way says what is known of it: that the session
 * asks an approval now which still waits, or that nothing here waits
 * for it.
 */

import { describe, expect, it } from "vitest";
import {
	TO_APPROVAL,
	TO_APPROVAL_OVER,
} from "../../../extensions/mesh-workflow/peer/steer-unshown.ts";
import {
	ANSWER_GONE,
	answerSteered,
} from "../../../extensions/mesh-workflow/steer.ts";
import {
	ANSWER_ASKED_ANEW,
	ANSWER_UNVOUCHED,
	APPROVAL_ASKED_ANEW,
	APPROVAL_UNVOUCHED,
} from "../../../lib/guardian/approval-vouch.ts";
import {
	type GivenAnswer,
	sessionWants,
	type WantEvent,
	type WantKind,
	wantId,
} from "../../../lib/internal/session/wants.ts";
import { FROM_PERSON } from "../../../lib/mesh/address.ts";
import type { Steer } from "../../../lib/mesh/steer.ts";
import { approvalSaid } from "../../../lib/ui/panel/panel-said.ts";
import type { SinglePromptConfig } from "../../../lib/ui/types.ts";
import {
	hearNoScreen,
	hearWants,
	screenlessCtx,
	standingWant,
} from "../../support/heard-wants.ts";

const AT = new Date("2026-12-17T06:00:00.000Z");

/** What the node lays on a steer it proved his own login asked, at no window. */
const LOGIN = { at: AT.getTime(), typed: false };

/** What it lays on one it proved he asked at a window of his own. */
const WINDOW = { ...LOGIN, surface: "launcher" };

/** A guard's gate: a panel of one action, Reject. */
const GATE: SinglePromptConfig = {
	title: "Risky Command",
	content: () => ["git rebase main"],
	actions: [{ key: "r", label: "Reject" }],
};

/** Say a guard's gate in the case's session, bound with no screen. */
function gateSaid(more: Partial<SinglePromptConfig> = {}) {
	const { heard, ctx } = hearNoScreen();
	return { heard, asked: approvalSaid(ctx, { ...GATE, ...more }) };
}

/** Raise a plain ask of `kind` in the session, keeping each answer it takes. */
function asks(kind: WantKind): GivenAnswer[] {
	const taken: GivenAnswer[] = [];
	sessionWants().raise(kind, "Held for your word", AT, {
		choices: [{ value: "approve", label: "Approve" }],
		take: (given) => {
			taken.push(given);
		},
	});
	return taken;
}

/** His pick of Approve for the want standing among `heard`, with `more` as its node left it. */
function pick(heard: readonly WantEvent[], more: Partial<Steer> = {}): Steer {
	const want = standingWant(heard);
	return {
		text: "",
		act: "answer",
		want: wantId(want.kind, want.since),
		given: { value: "approve" },
		...(want.ask?.raised === undefined ? {} : { raised: want.ask.raised }),
		file: "f",
		...more,
	};
}

/** Give `steer` to the session: what took it, what was told, his lines handed on and what each was written to. */
function given(steer: Steer) {
	const told: (string | undefined)[][] = [];
	const lines: string[] = [];
	const written: unknown[] = [];
	const took = answerSteered(
		steer,
		undefined,
		(text, onTheirList) => told.push([text, onTheirList]),
		(words, to) => {
			lines.push(words);
			written.push(to);
		},
	);
	return { took, told, lines, written };
}

/** His own words, as a steer's answer gives them. */
const WORDS = {
	from: FROM_PERSON,
	given: { other: "Hold on, mend the tests first." },
};

describe("an answer to a gate said as an approval with no screen", () => {
	it("is taken where the node vouched he gave it at his own window", async () => {
		const { heard, asked } = gateSaid();

		const { took, told } = given(pick(heard, { asked: WINDOW }));

		expect(took, "taken").toBe(true);
		expect(told).toEqual([]);
		await expect(asked).resolves.toEqual({ type: "action", key: "__enter__" });
	});

	it("is left untaken where it is read by its file's name, and his list says why", async () => {
		const { heard, asked } = gateSaid();

		const { took, told } = given(pick(heard));

		expect(took, "taken").toBe(false);
		expect(told).toEqual([[APPROVAL_UNVOUCHED, ANSWER_UNVOUCHED]]);
		expect(ANSWER_UNVOUCHED).toMatch(/nothing took the answer.*still waits/u);
		// Still standing, so the same pick vouched is taken.
		expect(given(pick(heard, { asked: WINDOW })).took, "then").toBe(true);
		await asked;
	});

	// A gate pi draws is turned away in the same words (panel-said.ts).
	it("says of a pick so left where it is given: at such a window, or by a key where pi draws the session", () => {
		expect(APPROVAL_UNVOUCHED).toMatch(/did not vouch.*still waits/u);
		expect(ANSWER_UNVOUCHED).toMatch(
			/a pick at such a window or, where pi draws its session, a key in its session's window$/u,
		);
	});

	it("is left untaken on his login's vouch alone, which names no window", () => {
		const { heard } = gateSaid();

		const { took, told } = given(pick(heard, { asked: LOGIN }));

		expect(took, "taken").toBe(false);
		expect(told).toEqual([[APPROVAL_UNVOUCHED, ANSWER_UNVOUCHED]]);
	});

	it("is left untaken on a page's vouch, which proves no key of his", () => {
		const { heard } = gateSaid();

		const { took, told } = given(
			pick(heard, { asked: { ...LOGIN, surface: "page" }, page: true }),
		);

		expect(took, "taken").toBe(false);
		expect(told).toEqual([[APPROVAL_UNVOUCHED, ANSWER_UNVOUCHED]]);
	});

	it("hands his words to the session as a line, vouched or not, and still stands", () => {
		const { heard } = gateSaid();
		const want = standingWant(heard);

		const byName = given(pick(heard, WORDS));
		const vouched = given(pick(heard, { ...WORDS, asked: WINDOW }));

		expect(byName.lines, "read by name").toEqual([WORDS.given.other]);
		expect(vouched.lines, "vouched").toEqual([WORDS.given.other]);
		expect(byName.written, "to an approval that waits").toEqual([TO_APPROVAL]);
		expect([byName.took, vouched.took], "each taken").toEqual([true, true]);
		expect([...byName.told, ...vouched.told], "nothing turned back").toEqual(
			[],
		);
		expect(standingWant(heard), "words answer no approval").toBe(want);
	});

	it("hands his words to the session as a line once the approval is over", async () => {
		const back = new AbortController();
		const closer = { signal: back.signal, verdict: "taken back" };
		const { heard, asked } = gateSaid({ closer });
		const late = pick(heard, {
			from: FROM_PERSON,
			given: { other: "Never mind, I pushed it myself." },
		});
		back.abort();
		await asked;

		const { took, told, lines, written } = given(late);

		expect(lines).toEqual(["Never mind, I pushed it myself."]);
		expect(written).toEqual([TO_APPROVAL_OVER]);
		expect(took, "taken").toBe(true);
		expect(told, "nothing turned back").toEqual([]);
	});

	it("hands on his words that name no raising, and still stands", () => {
		const { heard } = gateSaid();
		const want = standingWant(heard);
		const { raised: _raised, ...unnamed } = pick(heard, WORDS);

		const { took, told, lines, written } = given(unnamed);

		expect(lines).toEqual([WORDS.given.other]);
		expect(written).toEqual([TO_APPROVAL]);
		expect(took, "taken").toBe(true);
		expect(told, "nothing turned back").toEqual([]);
		expect(standingWant(heard), "words answer no approval").toBe(want);
	});

	it("takes nothing of words a cell signed", () => {
		const { heard } = gateSaid();

		const { took, told, lines } = given(
			pick(heard, { ...WORDS, from: "A1B2C3", asked: WINDOW }),
		);

		expect(lines, "no line of his").toEqual([]);
		expect(took, "taken").toBe(false);
		expect(told).toEqual([[ANSWER_GONE, undefined]]);
	});
});

// A session opened anew from its log asks nothing it asked before, and
// keeps no word of it: his list may still show the approval, and what
// he writes to it must reach the session (DM2UB0's a897a3c6).
describe("his words to an approval its session knows nothing of", () => {
	/** His words to raising 2 of an approval said before this session's wants began. */
	const EARLIER: Steer = {
		text: "",
		act: "answer",
		want: wantId("approval", "2026-12-17T05:00:00.000Z"),
		raised: 2,
		file: "f",
		...WORDS,
	};

	it("reach it as a line written to an approval that was over, where it asks none", () => {
		hearNoScreen();

		const { took, told, lines, written } = given(EARLIER);

		expect(lines).toEqual([WORDS.given.other]);
		expect(written).toEqual([TO_APPROVAL_OVER]);
		expect(took, "taken").toBe(true);
		expect(told, "nothing turned back").toEqual([]);
	});

	it("reach it as a line written to an approval, where it asks one now, which stands", () => {
		const { heard } = gateSaid();
		const want = standingWant(heard);

		const { took, lines, written } = given(EARLIER);

		expect(lines).toEqual([WORDS.given.other]);
		expect(written).toEqual([TO_APPROVAL]);
		expect(took, "taken").toBe(true);
		expect(standingWant(heard), "words answer no approval").toBe(want);
	});

	it("reach a session pi draws the same way", () => {
		hearWants();

		const { took, lines, written } = given(EARLIER);

		expect(lines).toEqual([WORDS.given.other]);
		expect(written).toEqual([TO_APPROVAL_OVER]);
		expect(took, "taken").toBe(true);
	});

	it("are taken by nothing where they are a pick", () => {
		hearNoScreen();

		const { took, told, lines } = given({
			...EARLIER,
			given: { value: "approve" },
			asked: WINDOW,
		});

		expect(lines).toEqual([]);
		expect(took, "taken").toBe(false);
		expect(told).toEqual([[ANSWER_GONE, undefined]]);
	});
});

describe("his words to a row held for his word", () => {
	it("reach the session as a line written to an approval, and the row stands untaken", () => {
		const heard = hearWants();
		const taken = asks("approval");
		const want = standingWant(heard);

		const { took, told, lines, written } = given(pick(heard, WORDS));

		expect(lines).toEqual([WORDS.given.other]);
		expect(written).toEqual([TO_APPROVAL]);
		expect(took, "taken").toBe(true);
		expect(told, "nothing turned back").toEqual([]);
		expect(taken, "the row took no words").toEqual([]);
		expect(standingWant(heard), "the row stands").toBe(want);
	});

	it("reach it as a line written to an approval that was over, once the row is gone", () => {
		const heard = hearWants();
		asks("approval");
		const late = pick(heard, WORDS);
		sessionWants().end("approval");

		const { took, lines, written } = given(late);

		expect(lines).toEqual([WORDS.given.other]);
		expect(written).toEqual([TO_APPROVAL_OVER]);
		expect(took, "taken").toBe(true);
	});
});

describe("a pick that named a raising since given way", () => {
	it("says the approval was asked anew and still waits, of a pick that named the raising before", async () => {
		const back = new AbortController();
		const closer = { signal: back.signal, verdict: "taken back" };
		const first = gateSaid({ closer });
		const stale = pick(first.heard, { asked: WINDOW });
		back.abort();
		await first.asked;
		// Asked again by the same session, whose wants count on: a session
		// heard afresh could say the same count in the same millisecond.
		void approvalSaid(screenlessCtx(), GATE);

		const { took, told } = given(stale);

		expect(took, "taken").toBe(false);
		expect(told).toEqual([[APPROVAL_ASKED_ANEW, ANSWER_ASKED_ANEW]]);
		expect(ANSWER_ASKED_ANEW).toMatch(/still waits/u);
	});

	it("says nothing waits for it, of a pick whose approval is over with none asked since", async () => {
		const back = new AbortController();
		const closer = { signal: back.signal, verdict: "taken back" };
		const { heard, asked } = gateSaid({ closer });
		const stale = pick(heard, { asked: WINDOW });
		back.abort();
		await asked;

		const { took, told } = given(stale);

		expect(took, "taken").toBe(false);
		expect(told).toEqual([[ANSWER_GONE, undefined]]);
	});
});

describe("an answer the gate's rule leaves as it was", () => {
	it("is taken by its file's name for a row held for his word, with no screen too", () => {
		const { heard } = hearNoScreen();
		const taken = asks("approval");

		expect(given(pick(heard)).took, "taken").toBe(true);
		expect(taken).toEqual([{ value: "approve" }]);
	});

	it("is taken by its file's name for a question with no screen", () => {
		const { heard } = hearNoScreen();
		const taken = asks("question");

		expect(given(pick(heard)).took, "taken").toBe(true);
		expect(taken).toEqual([{ value: "approve" }]);
	});

	it("is taken by its file's name in a session pi draws", () => {
		const heard = hearWants();
		const taken = asks("approval");

		expect(given(pick(heard)).took, "taken").toBe(true);
		expect(taken).toEqual([{ value: "approve" }]);
	});
});
