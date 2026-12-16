/**
 * The person's own words, answered from away to an ask a session put
 * by the line its reply closed on, reach the session as a line of
 * theirs: handed over as their talk from the launcher is, which starts
 * the turn and ends what the session asked of them. Until this, such
 * an ask offered no answer anywhere but the session's own window, and
 * an answer written to it was said lost.
 */
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { MeshState } from "../../../extensions/mesh-workflow/peer/mesh.ts";
import { createSteerer } from "../../../extensions/mesh-workflow/peer/steerer.ts";
import { ANSWER_GONE } from "../../../extensions/mesh-workflow/steer.ts";
import {
	PERSON_ANSWERED,
	PERSON_TALKED,
	talkedAt,
} from "../../../lib/internal/priority/typed.ts";
import type { GivenAnswer } from "../../../lib/internal/session/wants.ts";
import { inboxOf } from "../../../lib/mesh/steer.ts";
import { isOthersSteerText } from "../../../lib/mesh/steer-whose.ts";
import type { Want } from "../../../lib/mesh/want.ts";
import { sayingItTakesWords } from "../../../lib/mesh/words-want.ts";

const ADDRESS = "A1B2C3";
const SESSION = "s-own-words";
/** When the ask began to stand, by which its want is known. */
const SINCE = "2026-12-16T12:00:00.000Z";
/** When the person answered, as the node that relayed it says. */
const ANSWERED = "2026-12-16T12:04:10.000Z";
const WORDS = "Yes, go with your choice: merge the first, hold the second.";

let roots: string[] = [];
afterEach(() => {
	for (const root of roots) rmSync(root, { recursive: true, force: true });
	roots = [];
});

/** The ask a session's closing line put, as its presence says it. */
const closing: Want = sayingItTakesWords({
	id: `question@${SINCE}`,
	kind: "question",
	since: SINCE,
	said: "Needs you: which of the two goes first?",
});

/** A session saying `wants`, idle or in a run, and what reached it. */
function sessionSaying(wants: readonly Want[], idle = true) {
	const sent: { text: string; how: unknown }[] = [];
	const emitted: [string, unknown][] = [];
	const told: string[] = [];
	const talked: unknown[][] = [];
	const state = {
		peer: { addresses: [ADDRESS], session: SESSION },
		paths: {},
		wanting: new Map(wants.map((one) => [one.kind, one])),
		pausing: { talked: (...said: unknown[]) => talked.push(said) },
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
		},
	};
	// Only what words answered to an ask reach of a peer's whole state.
	return { m: state as unknown as MeshState, sent, emitted, told, talked };
}

/** Hand the session an answer to the want `id` names, as its inbox does. */
function answered(
	one: ReturnType<typeof sessionSaying>,
	given: GivenAnswer,
	over: { from?: string; want?: string; raised?: number } = {},
): void {
	const root = mkdtempSync(join(tmpdir(), "steerer-own-words-"));
	roots.push(root);
	createSteerer(one.m).answerFromAway(
		{
			text: "",
			act: "answer",
			from: over.from ?? "joel",
			want: over.want ?? closing.id,
			given,
			...(over.raised === undefined ? {} : { raised: over.raised }),
			at: ANSWERED,
			file: "f",
			id: "a1",
		},
		inboxOf(root, ADDRESS),
	);
}

/** What the bus heard said under `name`. */
function said(one: ReturnType<typeof sessionSaying>, name: string): unknown[] {
	return one.emitted.filter(([heard]) => heard === name).map(([, it]) => it);
}

describe("the person's own words, answered from away to an ask that offers no answer", () => {
	it("reach the session as a line of theirs, their words whole", () => {
		const one = sessionSaying([closing]);

		answered(one, { other: WORDS });

		expect(one.sent, "one message").toHaveLength(1);
		const text = one.sent[0]?.text ?? "";
		expect(text.endsWith(`\n\n${WORDS}`), text).toBe(true);
		expect(isOthersSteerText(text), "read as the person's own").toBe(false);
		expect(one.sent[0]?.how, "idle, they start its turn").toBeUndefined();
		expect(one.told, "nothing said lost").toEqual([]);
	});

	it("are said on the bus as their talk, with when they answered, and as no pick", () => {
		const one = sessionSaying([closing]);

		answered(one, { other: WORDS });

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
		const one = sessionSaying([closing], false);

		answered(one, { other: WORDS });

		expect(one.sent.map((sent) => sent.how)).toEqual([{ deliverAs: "steer" }]);
		expect(said(one, PERSON_TALKED)[0]).toMatchObject({ intoRun: true });
	});

	it("are taken whichever raising the answer names, since a start numbers them anew", () => {
		const one = sessionSaying([closing]);

		answered(one, { other: WORDS }, { raised: 7 });

		expect(one.sent).toHaveLength(1);
	});
});

describe("an answer that is not the person's own words to such an ask", () => {
	const cases: [string, GivenAnswer, { from?: string; want?: string }][] = [
		["a peer's words", { other: WORDS }, { from: "Z9Y8X7" }],
		["the machine's words", { other: WORDS }, { from: "machine" }],
		["a pick", { value: "yes" }, {}],
		["blank words", { other: "   " }, {}],
		[
			"words for an ask no longer said",
			{ other: WORDS },
			{ want: "question@2026-12-16T09:00:00.000Z" },
		],
	];
	for (const [name, given, over] of cases) {
		it(`reaches nothing and is said lost: ${name}`, () => {
			const one = sessionSaying([closing]);

			answered(one, given, over);

			expect(one.sent, "nothing handed over").toEqual([]);
			expect(said(one, PERSON_TALKED), "no talk of theirs").toEqual([]);
			expect(one.told).toEqual([ANSWER_GONE]);
		});
	}

	it("never answers a held call, a gate or a secret ask, whose want takes no words this way", () => {
		const others: Want[] = [
			{
				id: `approval@${SINCE}`,
				kind: "approval",
				since: SINCE,
				said: "2 calls held while you were away",
				held: true,
			},
			{
				id: `approval@${SINCE}`,
				kind: "approval",
				since: SINCE,
				said: "Push to main?",
				ask: {
					choices: [{ value: "yes", label: "Yes" }],
					allowOther: true,
				},
			},
			{
				id: `secret-ask@${SINCE}`,
				kind: "secret-ask",
				since: SINCE,
				said: "A secret for one command",
			},
		];
		for (const other of others.map(sayingItTakesWords)) {
			const one = sessionSaying([other]);

			answered(one, { other: WORDS }, { want: other.id });

			expect(one.sent, other.said).toEqual([]);
			expect(said(one, PERSON_TALKED), other.said).toEqual([]);
		}
	});

	it("reaches nothing where the session says no such ask", () => {
		const one = sessionSaying([]);

		answered(one, { other: WORDS });

		expect(one.sent).toEqual([]);
		expect(one.told).toEqual([ANSWER_GONE]);
	});
});
