/**
 * An answer to an approval in a session whose pi draws nothing.
 *
 * Such a session says its approval to whatever reads its node, and a
 * yes to it lets a guarded call run. A steer's file says whom it
 * claims and never who wrote it, so there the answer is taken only
 * where this machine's node vouched that the person gave it at a
 * window of their own: not by the file's name, as an older or
 * unreached node leaves it read, and not on a page's vouch. It is
 * left untaken with its ask standing, and its why goes to his list.
 * A session pi draws, and a question's answer, read as they did.
 */

import { afterEach, describe, expect, it } from "vitest";
import {
	ANSWER_UNVOUCHED,
	APPROVAL_UNVOUCHED,
} from "../../../extensions/mesh-workflow/approval-vouch.ts";
import { answerSteered } from "../../../extensions/mesh-workflow/steer.ts";
import { withSession } from "../../../lib/core/session/index.ts";
import {
	boundWithNoScreen,
	forgetNoScreen,
} from "../../../lib/internal/session/no-screen.ts";
import {
	forgetWants,
	type GivenAnswer,
	sessionWants,
	wantId,
	type WantKind,
} from "../../../lib/internal/session/wants.ts";
import type { Steer } from "../../../lib/mesh/steer.ts";

const SESSION = "s1";
const AT = new Date("2026-12-17T06:00:00.000Z");

/** What the node lays on a steer it proved he asked at his own window. */
const VOUCH = { at: AT.getTime(), typed: false };

/** Raise an ask of `kind` in the session, keeping each answer it takes. */
function asks(kind: WantKind): GivenAnswer[] {
	const taken: GivenAnswer[] = [];
	withSession(SESSION, () =>
		sessionWants().raise(kind, "Risky Command", AT, {
			choices: [{ value: "approve", label: "Approve" }],
			take: (given) => {
				taken.push(given);
			},
		}),
	);
	return taken;
}

/** His pick of Approve for the ask of `kind`, with `more` as its node left it. */
function pick(kind: WantKind, more: Partial<Steer> = {}): Steer {
	return {
		text: "",
		act: "answer",
		want: wantId(kind, AT.toISOString()),
		given: { value: "approve" },
		file: "f",
		...more,
	};
}

/** Give `steer` to the session, with what its window and his list were told. */
function given(steer: Steer) {
	const told: (string | undefined)[][] = [];
	const took = answerSteered(steer, SESSION, (text, onTheirList) =>
		told.push([text, onTheirList]),
	);
	return { took, told };
}

afterEach(() =>
	withSession(SESSION, () => {
		forgetWants();
		forgetNoScreen();
	}),
);

describe("an answer to an approval in a session bound with no screen", () => {
	it("is taken where the node vouched he gave it at his own window", () => {
		withSession(SESSION, () => boundWithNoScreen());
		const taken = asks("approval");

		const { took, told } = given(pick("approval", { asked: VOUCH }));

		expect(took, "taken").toBe(true);
		expect(taken).toEqual([{ value: "approve" }]);
		expect(told).toEqual([]);
	});

	it("is left untaken where it is read by its file's name, and his list says why", () => {
		withSession(SESSION, () => boundWithNoScreen());
		const taken = asks("approval");

		const { took, told } = given(pick("approval"));

		expect(took, "taken").toBe(false);
		expect(taken, "the ask was given nothing").toEqual([]);
		expect(told).toEqual([[APPROVAL_UNVOUCHED, ANSWER_UNVOUCHED]]);
		expect(ANSWER_UNVOUCHED).toMatch(/nothing took the answer.*still waits/u);
		// Still standing, so the same pick vouched is taken.
		expect(given(pick("approval", { asked: VOUCH })).took, "then").toBe(true);
	});

	it("is left untaken on a page's vouch, which proves no key of his", () => {
		withSession(SESSION, () => boundWithNoScreen());
		const taken = asks("approval");

		const { took, told } = given(
			pick("approval", { asked: { ...VOUCH, surface: "page" }, page: true }),
		);

		expect(took, "taken").toBe(false);
		expect(taken).toEqual([]);
		expect(told).toEqual([[APPROVAL_UNVOUCHED, ANSWER_UNVOUCHED]]);
	});

	it("leaves a question's answer read by its name, as before", () => {
		withSession(SESSION, () => boundWithNoScreen());
		const taken = asks("question");

		expect(given(pick("question")).took, "taken").toBe(true);
		expect(taken).toEqual([{ value: "approve" }]);
	});
});

describe("an answer to an approval in a session pi draws", () => {
	it("is taken by its file's name, as before", () => {
		const taken = asks("approval");

		expect(given(pick("approval")).took, "taken").toBe(true);
		expect(taken).toEqual([{ value: "approve" }]);
	});
});
