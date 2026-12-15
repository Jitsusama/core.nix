/**
 * An answer of the person's own from away to a look of the session's,
 * named by its id or by the want that says it, is their word to it as
 * a typed line is: the steerer says so on the bus, with when it was
 * given, so what the session had asked of them is no longer said as
 * waiting while the turn their answer started runs. On 14 December a
 * session's question stood in its presence for fourteen minutes after
 * its person picked on the look the question pointed at, and every
 * reader of presences listed it as needing them.
 */
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { MeshState } from "../../../extensions/mesh-workflow/peer/mesh.ts";
import { createSteerer } from "../../../extensions/mesh-workflow/peer/steerer.ts";
import {
	inOwnWords,
	PERSON_ANSWERED,
	talkedAt,
} from "../../../lib/internal/priority/typed.ts";
import { type GivenAnswer, SEEN } from "../../../lib/internal/session/wants.ts";
import {
	type Look,
	type Pointing,
	pointAt,
	withdrawLook,
} from "../../../lib/mesh/looks/looks.ts";
import { inboxOf } from "../../../lib/mesh/steer.ts";

const ADDRESS = "A1B2C3";
const SESSION = "s-answered";
/** When the person picked, as the node that relayed it says. */
const PICKED = "2026-12-14T16:01:47.000Z";

let roots: string[] = [];
afterEach(() => {
	for (const root of roots) rmSync(root, { recursive: true, force: true });
	roots = [];
});

/** A folder of this case's own, gone when it ends. */
function folder(): string {
	const made = mkdtempSync(join(tmpdir(), "steerer-answered-"));
	roots.push(made);
	return made;
}

const asking: Pointing = {
	kind: "page",
	target: "https://example.test/plan",
	title: "The plan",
	why: "The plan is drafted.",
	ask: "Go ahead with it?",
	choices: ["Go Ahead", "Not Yet"],
};
const reading: Pointing = {
	kind: "page",
	target: "https://example.test/plan",
	title: "The plan",
	why: "The plan is drafted.",
	ask: "Nothing, just to see.",
};

/** An idle session whose looks lie in `looks`, and what its bus heard. */
function sessionHolding(looks: string) {
	const emitted: [string, unknown][] = [];
	const state = {
		peer: {
			addresses: [ADDRESS],
			session: SESSION,
			setLooks: () => undefined,
		},
		paths: { looks },
		ctx: { isIdle: () => true, hasUI: false },
		pi: {
			sendUserMessage: () => undefined,
			on: () => undefined,
			events: {
				emit: (name: string, said: unknown) => {
					emitted.push([name, said]);
				},
				on: () => () => undefined,
			},
		},
	};
	// The steerer is wired against the whole peer state; these are the
	// parts an answer from away reaches.
	const m = state as unknown as MeshState;
	return { m, emitted };
}

/** Hand the session his answer to `look` from away, as its inbox does. */
function answered(
	one: ReturnType<typeof sessionHolding>,
	look: Look,
	given: GivenAnswer,
	over: { from?: string; file?: string } = {},
): void {
	createSteerer(one.m).answerFromAway(
		{
			text: "",
			act: "answer",
			from: over.from ?? "joel",
			look: look.id,
			given,
			...(look.raised === undefined ? {} : { raised: look.raised }),
			// The launcher writes no time: its file's name says when.
			...(over.file === undefined ? { at: PICKED } : {}),
			file: over.file ?? "f",
			id: "a1",
		},
		inboxOf(folder(), ADDRESS),
	);
}

/** What the bus heard said of an answer of the person's. */
function saidAnswered(one: ReturnType<typeof sessionHolding>): unknown[] {
	return one.emitted
		.filter(([name]) => name === PERSON_ANSWERED)
		.map(([, said]) => said);
}

describe("an answer of the person's own from away", () => {
	it("is said on the bus as their word, with when they gave it, for a pick on a look", () => {
		const looks = folder();
		const look = pointAt(looks, asking, { session: SESSION });
		const one = sessionHolding(looks);

		answered(one, look, { value: "Go Ahead" });

		const said = saidAnswered(one);
		expect(said, "said once").toHaveLength(1);
		expect(talkedAt(said[0])?.toISOString(), "when they picked").toBe(PICKED);
		expect(said.map(inOwnWords), "a pick is no line of theirs").toEqual([
			false,
		]);
	});

	it("is dated by the name of its file where it says no time", () => {
		const looks = folder();
		const look = pointAt(looks, asking, { session: SESSION });
		const one = sessionHolding(looks);

		answered(
			one,
			look,
			{ value: "Go Ahead" },
			{ file: `${Date.parse(PICKED)}-ab12.json` },
		);

		expect(
			saidAnswered(one).map((said) => talkedAt(said)?.toISOString()),
		).toEqual([PICKED]);
	});

	// No inbox hands a session an answer signed by a cell
	// (lib/mesh/steer.ts reads an answer from the person and the
	// machine alone), so this holds the steerer's own guard, should
	// one ever come: it is told to the session as any answer is, and
	// is no word of its person's.
	it("is not said for an answer somebody else wrote", () => {
		const looks = folder();
		const look = pointAt(looks, asking, { session: SESSION });
		const one = sessionHolding(looks);

		answered(one, look, { value: "Go Ahead" }, { from: "P9R1KI" });

		expect(saidAnswered(one)).toEqual([]);
	});

	it("is said for words of their own on a look that takes them", () => {
		const looks = folder();
		// Said in the second form, the only one that keeps that a look
		// takes their words.
		const look = pointAt(
			looks,
			{
				...asking,
				happened: "The plan is drafted.",
				matters: "Nothing starts until you say.",
				act: "Read the Plan",
				follows: ["I start on it.", "It waits."],
				words: true,
			},
			{ session: SESSION },
		);
		const one = sessionHolding(looks);

		answered(one, look, { other: "go, but leave the title" });

		expect(saidAnswered(one).map(inOwnWords)).toEqual([true]);
	});

	// Opening a page is no answer to what a reply asked of them.
	it("is not said for a look they only opened", () => {
		const looks = folder();
		const look = pointAt(looks, reading, { session: SESSION });
		const one = sessionHolding(looks);

		answered(one, look, { value: SEEN });

		expect(saidAnswered(one)).toEqual([]);
	});

	// A pick that comes for a look the session took back is told to it,
	// since nothing else will act on it, and answers nothing the session
	// asks now; a second such pick is taken by nothing.
	it("is not said for a pick on a look the session took back", () => {
		const looks = folder();
		const look = pointAt(looks, asking, { session: SESSION });
		withdrawLook(looks, { session: SESSION }, look.kind, look.target);
		const one = sessionHolding(looks);

		answered(one, look, { value: "Go Ahead" });
		answered(one, look, { value: "Not Yet" });

		expect(saidAnswered(one)).toEqual([]);
	});
});
