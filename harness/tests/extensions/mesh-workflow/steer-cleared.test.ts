/**
 * A clearing as its steer says it, given to the ask it names.
 *
 * The person clears an ask held in an open panel from their list: an
 * `answer` steer that names the want and its raising and says
 * `cleared` in place of a choice or words. It is taken only where this
 * machine's node vouched it was given at a window of their own, and
 * where it is not, the window and their list say what became of a
 * clearing, never of a pick. A steer that says none of the three is no
 * answer at all, as one a node from before the word let through with
 * the key dropped would be.
 */

import { describe, expect, it } from "vitest";
import {
	ANSWER_CLEARING_UNREAD,
	ANSWER_CLEARING_UNVOUCHED,
	CLEARING_UNREAD,
	CLEARING_UNVOUCHED,
} from "../../../extensions/mesh-workflow/peer/steer-cleared.ts";
import {
	ANSWER_OVER,
	answerSteered,
	HELD_OVER,
} from "../../../extensions/mesh-workflow/steer.ts";
import {
	ANSWER_ASKED_ANEW,
	APPROVAL_ASKED_ANEW,
	APPROVAL_UNVOUCHED,
} from "../../../lib/guardian/approval-vouch.ts";
import { GONE } from "../../../lib/internal/session/took.ts";
import {
	sessionWants,
	type WantEvent,
	wantId,
} from "../../../lib/internal/session/wants.ts";
import { type Steer, steerFrom } from "../../../lib/mesh/steer.ts";
import { approvalSaid } from "../../../lib/ui/panel/panel-said.ts";
import type {
	PromptCloser,
	SinglePromptConfig,
} from "../../../lib/ui/types.ts";
import { hearNoScreen, standingWant } from "../../support/heard-wants.ts";

const AT = new Date("2026-12-18T06:00:00.000Z");

/** What the node lays on a steer it proved he asked at a window of his own. */
const WINDOW = { at: AT.getTime(), typed: false, surface: "launcher" };

/** A guard's gate: a panel of one action, Reject. */
const GATE: SinglePromptConfig = {
	title: "Risky Command",
	content: () => ["git rebase main"],
	actions: [{ key: "r", label: "Reject" }],
};

/** Say a guard's gate with no screen, closed by a closer that takes a clearing. */
function gateSaid() {
	const { heard, ctx } = hearNoScreen();
	const closing = new AbortController();
	const closer: PromptCloser = {
		signal: closing.signal,
		verdict: "cleared",
		cleared: () => {
			closing.abort();
			return true;
		},
	};
	return { heard, asked: approvalSaid(ctx, { ...GATE, closer }) };
}

/** His clearing of the want standing among `heard`, with `more` as its node left it. */
function clearing(
	heard: readonly WantEvent[],
	more: Partial<Steer> = {},
): Steer {
	const want = standingWant(heard);
	return {
		text: "",
		act: "answer",
		want: wantId(want.kind, want.since),
		given: { cleared: true },
		...(want.ask?.raised === undefined ? {} : { raised: want.ask.raised }),
		file: "f",
		...more,
	};
}

/** Give `steer` to the session: whether it was taken, and what was told. */
function given(steer: Steer) {
	const told: (string | undefined)[][] = [];
	const took = answerSteered(steer, undefined, (text, onTheirList) =>
		told.push([text, onTheirList]),
	);
	return { took, told };
}

describe("a clearing as a steer's file says it", () => {
	const want = "approval@2026-12-18T06:00:00.000Z";
	const file = (more: Record<string, unknown>) =>
		steerFrom(JSON.stringify({ act: "answer", want, raised: 2, ...more }), "f");

	it("is read as an answer that gives a clearing, naming its want and its raising", () => {
		expect(file({ cleared: true })).toMatchObject({
			act: "answer",
			want,
			raised: 2,
			given: { cleared: true },
		});
	});

	it("is no steer where it says neither a choice, words nor a clearing as true", () => {
		expect(file({}), "a key a node dropped").toBeUndefined();
		expect(file({ cleared: false })).toBeUndefined();
	});

	it("is no steer where it says a clearing beside a choice or words, so it is read as neither", () => {
		expect(file({ cleared: true, value: "approve" })).toBeUndefined();
		expect(file({ cleared: true, other: "Go ahead" })).toBeUndefined();
	});
});

describe("a clearing given to a gate said as an approval", () => {
	it("is taken where the node vouched he gave it at his own window, and the gate answers as cancelled", async () => {
		const { heard, asked } = gateSaid();

		const { took, told } = given(clearing(heard, { asked: WINDOW }));

		expect(took, "taken").toBe(true);
		expect(told).toEqual([]);
		await expect(asked, "no yes").resolves.toBeNull();
	});

	it("is left untaken where it is read by its file's name, in words that say a clearing and that it still waits", async () => {
		const { heard, asked } = gateSaid();

		const { took, told } = given(clearing(heard));

		expect(took, "taken").toBe(false);
		expect(told).toEqual([[CLEARING_UNVOUCHED, ANSWER_CLEARING_UNVOUCHED]]);
		expect(CLEARING_UNVOUCHED, "not a pick's words").not.toBe(
			APPROVAL_UNVOUCHED,
		);
		// Still standing, so the same clearing vouched is taken.
		expect(given(clearing(heard, { asked: WINDOW })).took, "then").toBe(true);
		await asked;
	});

	it("is given to no ask where a peer signed it, and is told as a peer's pick is: the approval still waits", async () => {
		const { heard, asked } = gateSaid();
		const steer = clearing(heard, { asked: WINDOW, from: "cell" });

		expect(given(steer)).toEqual({
			took: false,
			told: [[APPROVAL_ASKED_ANEW, ANSWER_ASKED_ANEW]],
		});

		given(clearing(heard, { asked: WINDOW }));
		await asked;
	});
});

describe("a clearing given to an ask whose panel was coming down already", () => {
	it("is left untaken, said as come for something that was over by then", () => {
		const { heard } = hearNoScreen();
		sessionWants().raise("question", "Which scope?", AT, {
			choices: [{ value: "keep", label: "Keep" }],
			take: () => undefined,
			clear: () => GONE,
		});

		const { took, told } = given(clearing(heard, { asked: WINDOW }));

		expect(took, "taken").toBe(false);
		expect(told).toEqual([[HELD_OVER, ANSWER_OVER]]);
	});
});

describe("a clearing given to an ask that names nothing to clear it", () => {
	it("is left untaken, in words that say it takes none and still waits for an answer", () => {
		const { heard } = hearNoScreen();
		const taken: unknown[] = [];
		sessionWants().raise("question", "Which scope?", AT, {
			choices: [{ value: "keep", label: "Keep" }],
			take: (answer) => {
				taken.push(answer);
			},
		});

		const { took, told } = given(clearing(heard, { asked: WINDOW }));

		expect(took, "taken").toBe(false);
		expect(told).toEqual([[CLEARING_UNREAD, ANSWER_CLEARING_UNREAD]]);
		expect(taken, "its take was handed nothing").toEqual([]);
		expect(standingWant(heard).said, "it stands").toBe("Which scope?");
	});

	it("is left untaken in the same words by a want that says no ask at all", () => {
		const { heard } = hearNoScreen();
		sessionWants().raise("question", "Three questions", AT);

		const { took, told } = given(clearing(heard, { asked: WINDOW }));

		expect(took, "taken").toBe(false);
		expect(told).toEqual([[CLEARING_UNREAD, ANSWER_CLEARING_UNREAD]]);
		expect(standingWant(heard).said, "it stands").toBe("Three questions");
	});

	it("is left untaken in the same words where the wants that hold its ask can't read a clearing and throw", () => {
		const { heard } = hearNoScreen();
		sessionWants().raise("question", "Which scope?", AT, {
			choices: [{ value: "keep", label: "Keep" }],
			take: () => undefined,
			clear: () => {
				throw new TypeError("reading 'trim' of undefined");
			},
		});

		const { took, told } = given(clearing(heard, { asked: WINDOW }));

		expect(took, "taken").toBe(false);
		expect(told).toEqual([[CLEARING_UNREAD, ANSWER_CLEARING_UNREAD]]);
	});
});
