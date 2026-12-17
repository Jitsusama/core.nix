/**
 * The person's typed word on the hold a session's own end laid for
 * their say: which line of theirs is their yes to it, and which takes
 * nothing.
 *
 * A yes stands for the end of a session with their ask unfinished, so
 * none is guessed: it is awaited only from the end of a run whose
 * reply told them the hold stands, only as their first line after
 * that reply, and never from a line typed into a run under way.
 */

import { describe, expect, it } from "vitest";
import {
	holdTold,
	lineTyped,
	runEnded,
	type TypedSay,
} from "../../../lib/mesh/typed-say.ts";

/** When the row of the hold these cases speak of was laid. */
const SINCE = "2026-12-17T04:00:00.000Z";

/** A line that begins a run, as typed with none under way. */
const begins = (text: string) => ({ text, into: false });

/** A line typed into a run under way. */
const into = (text: string) => ({ text, into: true });

/** A session told its hold stands, whose run then ended on a reply. */
function toldAndReplied(): TypedSay {
	const state: TypedSay = {};
	holdTold(state, SINCE);
	runEnded(state, true);
	return state;
}

describe("a plain yes typed to a session whose hold stands", () => {
	it("takes the hold as their first line after the reply that told them of it", () => {
		expect(lineTyped(toldAndReplied(), begins("yes"), SINCE)).toBe("takes");
		expect(lineTyped(toldAndReplied(), begins("Ok, sure."), SINCE)).toBe(
			"takes",
		);
	});

	it("takes nothing where the harness's judge reads more than a yes in it", () => {
		const state = toldAndReplied();

		expect(
			lineTyped(state, begins("yes, but ship the page first"), SINCE),
		).toBe("no-yes");
	});

	it("takes nothing as their second line after that reply", () => {
		const state = toldAndReplied();
		expect(lineTyped(state, begins("what is left undone?"), SINCE)).toBe(
			"no-yes",
		);
		runEnded(state, true);

		expect(lineTyped(state, begins("ok"), SINCE)).toBe("not-awaited");
	});

	it("takes nothing where no reply told them the hold stands", () => {
		expect(lineTyped({}, begins("yes"), SINCE)).toBe("not-awaited");
	});

	it("takes nothing after a run they stopped, or that failed: it ended on no reply", () => {
		const state: TypedSay = {};
		holdTold(state, SINCE);
		runEnded(state, false);

		expect(lineTyped(state, begins("yep"), SINCE)).toBe("not-awaited");
	});

	it("takes nothing once another run has ended since the reply that told them", () => {
		const state = toldAndReplied();
		// A peer's message began a run, whose reply was about something else.
		runEnded(state, true);

		expect(lineTyped(state, begins("yes"), SINCE)).toBe("not-awaited");
	});

	it("takes nothing typed into the run that tells them, and spends nothing", () => {
		const state: TypedSay = {};
		holdTold(state, SINCE);

		expect(lineTyped(state, into("yes"), SINCE)).toBe("into-a-run");
		runEnded(state, true);

		expect(lineTyped(state, begins("yes"), SINCE)).toBe("takes");
	});

	it("takes nothing typed into a later run under way", () => {
		const state = toldAndReplied();

		expect(lineTyped(state, into("yes"), SINCE)).toBe("into-a-run");
	});

	it("takes nothing for a row laid anew since the reply that told them", () => {
		const state = toldAndReplied();

		expect(lineTyped(state, begins("yes"), "2026-12-17T05:00:00.000Z")).toBe(
			"not-awaited",
		);
	});

	it("is heard as no word on a hold where none stands", () => {
		const state = toldAndReplied();

		expect(lineTyped(state, begins("yes"), undefined)).toBeUndefined();
		// The hold it was awaited for is gone: none is awaited after it.
		expect(lineTyped(state, begins("yes"), SINCE)).toBe("not-awaited");
	});
});

describe("a line that tells a session to act", () => {
	it.each(["go ahead", "proceed", "do it", "go", "carry on", "continue"])(
		"is no yes on a row unconfirmed at their side: %s",
		(text) => {
			expect(lineTyped(toldAndReplied(), begins(text), SINCE, false)).toBe(
				"no-yes",
			);
		},
	);

	it.each(["yes", "Yep.", "ok, sure", "yes please"])(
		"leaves words of assent their yes there: %s",
		(text) => {
			expect(lineTyped(toldAndReplied(), begins(text), SINCE, false)).toBe(
				"takes",
			);
		},
	);

	it.each(["go ahead", "do it", "yes"])(
		"is their yes on a row confirmed at their side: %s",
		(text) => {
			expect(lineTyped(toldAndReplied(), begins(text), SINCE, true)).toBe(
				"takes",
			);
		},
	);
});

describe("a session told again that its hold stands", () => {
	it("awaits no yes after a run a line of theirs began, where it called its end no more", () => {
		const state = toldAndReplied();
		lineTyped(state, begins("what is left undone?"), SINCE);
		runEnded(state, true);

		expect(lineTyped(state, begins("ok"), SINCE)).toBe("not-awaited");
	});

	it("awaits their yes anew where that run called its end again", () => {
		const state = toldAndReplied();
		lineTyped(state, begins("what is left undone?"), SINCE);

		holdTold(state, SINCE);
		runEnded(state, true);

		expect(lineTyped(state, begins("ok"), SINCE)).toBe("takes");
	});

	it("awaits their yes anew from the end of a run no line of theirs is in", () => {
		const state = toldAndReplied();
		lineTyped(state, begins("hm"), SINCE);
		runEnded(state, true);

		holdTold(state, SINCE);
		runEnded(state, true);

		expect(lineTyped(state, begins("ok"), SINCE)).toBe("takes");
	});
});
