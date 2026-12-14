/**
 * An answer of the person's own from away, to a look or to a want of
 * the session's, is their word to it as a typed line is: the steerer
 * says so on the bus, with when it was given, so what the session had
 * asked of them is no longer said as waiting while the turn their
 * answer started runs. On 14 December a session's question stood in
 * its presence for fourteen minutes after its person picked on the
 * look the question pointed at, and every reader of presences listed
 * it as needing them.
 */
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it } from "vitest";
import { raiseLook } from "../../../extensions/mesh-workflow/look-want.ts";
import type { MeshState } from "../../../extensions/mesh-workflow/peer/mesh.ts";
import { createSteerer } from "../../../extensions/mesh-workflow/peer/steerer.ts";
import { withSession } from "../../../lib/core/session/index.ts";
import {
	PERSON_ANSWERED,
	talkedAt,
} from "../../../lib/internal/priority/typed.ts";
import {
	forgetWants,
	type GivenAnswer,
	SEEN,
	sessionWants,
} from "../../../lib/internal/session/wants.ts";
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
	withSession(SESSION, () => forgetWants());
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
		pausing: {
			act: () => undefined,
			talked: () => undefined,
			ahead: () => undefined,
			paused: false,
		},
		ordering: { order: () => undefined },
		moving: { cancel: () => undefined },
		talks: { opened: () => undefined, turned: () => undefined },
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
		steering: undefined,
		steerRoot: undefined,
	};
	// The steerer is wired against the whole peer state; these are the
	// parts an answer from away reaches.
	const m = state as unknown as MeshState;
	return { m, emitted };
}

/** Raise `look` as the session's want too, as a machine with a launcher does. */
function raisedAsWant(look: Look): void {
	withSession(SESSION, () => {
		sessionWants().bind(createEventBus());
		raiseLook(look, () => undefined);
	});
}

/** Hand the session his answer to `look` from away, as its inbox does. */
function answered(
	one: ReturnType<typeof sessionHolding>,
	look: Look,
	given: GivenAnswer,
): void {
	createSteerer(one.m).answerFromAway(
		{
			text: "",
			act: "answer",
			from: "joel",
			look: look.id,
			given,
			...(look.raised === undefined ? {} : { raised: look.raised }),
			at: PICKED,
			file: "f",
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
		raisedAsWant(look);
		const one = sessionHolding(looks);

		answered(one, look, { value: "Go Ahead" });

		const said = saidAnswered(one);
		expect(said, "said once").toHaveLength(1);
		expect(talkedAt(said[0])?.toISOString(), "when they picked").toBe(PICKED);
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
		raisedAsWant(look);
		const one = sessionHolding(looks);

		answered(one, look, { other: "go, but leave the title" });

		expect(saidAnswered(one)).toHaveLength(1);
	});

	// Opening a page is no answer to what a reply asked of them.
	it("is not said for a look they only opened", () => {
		const looks = folder();
		const look = pointAt(looks, reading, { session: SESSION });
		raisedAsWant(look);
		const one = sessionHolding(looks);

		answered(one, look, { value: SEEN });

		expect(saidAnswered(one)).toEqual([]);
	});

	it("is not said for an answer that nothing took", () => {
		const looks = folder();
		const look = pointAt(looks, asking, { session: SESSION });
		withdrawLook(looks, { session: SESSION }, look.kind, look.target);
		const one = sessionHolding(looks);

		answered(one, look, { value: "Go Ahead" });
		answered(one, look, { value: "Not Yet" });

		expect(
			saidAnswered(one),
			"the first is told to the agent, the second taken by nothing",
		).toHaveLength(1);
	});
});
