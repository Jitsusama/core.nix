/**
 * A pick for a guard's gate that the gate turned back for want of the
 * node's window vouch is counted in its session's log.
 *
 * Such a pick left no entry of its own: the log said that a node
 * vouched an answer, or that none did, of every answer alike, and
 * that the gate turned this one back was written only beside its
 * inbox and on the screen. So nobody reading a session's log could
 * count the picks a gate turned back, nor tell one given at the
 * person's own terminal from one a page gave or one no node spoke
 * for. The entry names the want and what the node proved of the
 * answer, never what was picked.
 */
import { describe, expect, it } from "vitest";
import { UNVOUCHED_PICK_ENTRY } from "../../../extensions/mesh-workflow/peer/steer-counts.ts";
import { ANSWER_UNVOUCHED } from "../../../lib/guardian/approval-vouch.ts";
import { UNVOUCHED } from "../../../lib/internal/session/took.ts";
import {
	type GivenAnswer,
	wantId,
} from "../../../lib/internal/session/wants.ts";
import {
	answered,
	panelAsk,
	SINCE,
	session,
	useOwnWords,
} from "./support/own-words.ts";

useOwnWords();

const GATE = wantId("approval", SINCE.toISOString());

/** His pick of going ahead. */
const YES: GivenAnswer = { value: "approve" };

/** What the node lays on a steer it proved his own login asked, at no window. */
const LOGIN = { at: SINCE.getTime(), typed: false };

/** A gate said as an approval, which takes a pick as `became` says. */
function gate(became?: typeof UNVOUCHED): void {
	panelAsk("approval", "Risky Command", {
		choices: [{ value: "approve", label: "Approve" }],
		take: () => became,
	});
}

describe("a pick a guard's gate turned back for want of the node's window vouch", () => {
	it("is counted by its want, as one his login gave at no window", () => {
		gate(UNVOUCHED);
		const one = session();

		const receipt = answered(one, GATE, YES, { asked: LOGIN });

		expect(receipt).toMatchObject([{ stage: "failed", why: ANSWER_UNVOUCHED }]);
		expect(one.logged).toEqual([
			[UNVOUCHED_PICK_ENTRY, { want: GATE, proved: "login" }],
		]);
	});

	it("is counted as a page's where a page gave it, with the surface the node proved", () => {
		gate(UNVOUCHED);
		const one = session();

		answered(one, GATE, YES, {
			page: true,
			asked: { ...LOGIN, surface: "page" },
		});

		expect(one.logged).toEqual([
			[UNVOUCHED_PICK_ENTRY, { want: GATE, proved: "page", surface: "page" }],
		]);
	});

	it("is counted as proved by nothing where no node spoke for it", () => {
		gate(UNVOUCHED);
		const one = session();

		answered(one, GATE, YES);

		expect(one.logged).toEqual([
			[UNVOUCHED_PICK_ENTRY, { want: GATE, proved: "nothing" }],
		]);
	});

	it("never says what was picked", () => {
		gate(UNVOUCHED);
		const one = session();

		answered(one, GATE, YES, { asked: LOGIN });

		expect(JSON.stringify(one.logged)).not.toContain("approve");
	});

	it("costs the answer's talk nothing where the log can't be written", () => {
		gate(UNVOUCHED);
		const one = session(true, false, () => {
			throw new Error("the session ended");
		});

		const receipt = answered(one, GATE, YES, { asked: LOGIN });

		expect(receipt).toMatchObject([{ stage: "failed", why: ANSWER_UNVOUCHED }]);
	});
});

describe("a pick a guard's gate took", () => {
	it("is counted as no pick turned back", () => {
		gate();
		const one = session();

		answered(one, GATE, YES, { asked: { ...LOGIN, surface: "launcher" } });

		expect(one.logged).toEqual([]);
	});
});
