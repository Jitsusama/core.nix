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
import { afterEach, describe, expect, it } from "vitest";
import type { MeshState } from "../../../extensions/mesh-workflow/peer/mesh.ts";
import { createSteerer } from "../../../extensions/mesh-workflow/peer/steerer.ts";
import {
	ANSWER_GONE,
	ANSWER_NOT_TAKEN,
	ANSWER_TAKEN,
} from "../../../extensions/mesh-workflow/steer.ts";
import { withSession } from "../../../lib/core/session/index.ts";
import {
	PERSON_ANSWERED,
	PERSON_TALKED,
	talkedAt,
} from "../../../lib/internal/priority/typed.ts";
import { LINE_ASK } from "../../../lib/internal/session/line-ask.ts";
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

/** The session asks by its reply's closing line, as its own wants say it. */
function closingAsk(kind: WantKind = "question"): string {
	withSession(SESSION, () =>
		createOwnWants(sessionWants()).say(
			kind,
			"Needs you: which of the two goes first?",
			SINCE,
			undefined,
			false,
			false,
			{ ask: LINE_ASK },
		),
	);
	return wantId(kind, SINCE.toISOString());
}

/** The session, idle or in a run, and what reached it. */
function session(idle = true) {
	const sent: { text: string; how: unknown }[] = [];
	const emitted: [string, unknown][] = [];
	const told: string[] = [];
	const talked: unknown[][] = [];
	const state = {
		peer: { addresses: [ADDRESS], session: SESSION },
		paths: {},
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
		[
			"words naming a raising the want doesn't say",
			{ other: WORDS },
			{ raised: 7 },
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

	it("reaches nothing where the session says no such ask, or says another", () => {
		const one = session();
		nothingTook(one, answered(one, "question@gone", { other: WORDS }), "none");

		closingAsk();
		const other = session();
		const gone = wantId("question", "2026-12-14T09:00:00.000Z");
		nothingTook(other, answered(other, gone, { other: WORDS }), "another");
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

	it("reach nothing while a panel that says no ask stands over the closing-line ask", () => {
		const heard = hearing();
		const want = closingAsk();
		withSession(SESSION, () =>
			sessionWants().raise("question", "Three questions, in its window", SINCE),
		);
		const one = session(false);

		expect(heard.at(-1), "the panel's line, and no ask").not.toHaveProperty(
			"ask",
		);
		nothingTook(one, answered(one, want, { other: WORDS }), "a panel over it");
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
