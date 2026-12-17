/**
 * An answer from away that names a look, on a machine where the look
 * also stands as a want (look-want.ts): the look's record takes the
 * answer, and its want must go with it, with the session's looks said
 * at once and not at the clock's next tick. Until 12 December the want
 * stood on, a row he could answer twice.
 */
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it } from "vitest";
import { raiseLook } from "../../../extensions/mesh-workflow/look-want.ts";
import type { MeshState } from "../../../extensions/mesh-workflow/peer/mesh.ts";
import { createSteerer } from "../../../extensions/mesh-workflow/peer/steerer.ts";
import { OVER } from "../../../extensions/mesh-workflow/steer.ts";
import { type Host, installHost } from "../../../lib/core/session/host.ts";
import { withSession } from "../../../lib/core/session/index.ts";
import {
	PERSON_ANSWERED,
	PERSON_TALKED,
} from "../../../lib/internal/priority/typed.ts";
import { HELD_ASKS_DUE } from "../../../lib/internal/session/held-asks.ts";
import { GONE } from "../../../lib/internal/session/took.ts";
import {
	forgetWants,
	type GivenAnswer,
	onWants,
	SEEN,
	sessionWants,
	type WantEvent,
	wantId,
} from "../../../lib/internal/session/wants.ts";
import {
	clearLook,
	type Look,
	looksIn,
	type Pointing,
	pointAt,
} from "../../../lib/mesh/looks/looks.ts";
import { onLookLeft, raisedOn } from "../../../lib/mesh/looks/raised.ts";
import { inboxOf } from "../../../lib/mesh/steer.ts";

const ADDRESS = "A1B2C3";
const SESSION = "s-look-tie";

let roots: string[] = [];
afterEach(() => {
	withSession(SESSION, () => forgetWants());
	for (const root of roots) rmSync(root, { recursive: true, force: true });
	roots = [];
});

/** A folder of this case's own, gone when it ends. */
function folder(): string {
	const made = mkdtempSync(join(tmpdir(), "steerer-look-tie-"));
	roots.push(made);
	return made;
}

const page: Pointing = {
	kind: "page",
	target: "https://example.test/tie",
	title: "The tie",
	why: "The list is live.",
	ask: "Nothing, just to see.",
};
const asking: Pointing = {
	...page,
	ask: "Keep it?",
	choices: ["Keep It", "Roll It Back"],
};

/** An idle session whose looks lie in `looks`, and what reached it. */
function sessionHolding(looks: string) {
	const sent: string[] = [];
	const said: string[][] = [];
	const emitted: string[] = [];
	const talked: unknown[] = [];
	const state = {
		peer: {
			addresses: [ADDRESS],
			session: SESSION,
			setLooks: (held: readonly Look[]) => {
				said.push(held.map((look) => `${look.title}: ${look.state}`));
			},
		},
		paths: { looks },
		wanting: new Map(),
		pausing: {
			act: () => undefined,
			talked: () => undefined,
			ahead: () => undefined,
			paused: false,
		},
		ordering: { order: () => undefined },
		moving: { cancel: () => undefined },
		talks: { opened: () => undefined, turned: () => undefined },
		ctx: {
			isIdle: () => true,
			hasUI: false,
			sessionManager: { getSessionId: () => SESSION },
		},
		pi: {
			sendUserMessage: (text: string) => sent.push(text),
			on: () => undefined,
			events: {
				emit: (name: string, heard?: unknown) => {
					// Asked before every answer to an approval, a look's among
					// them (held-asks.test.ts): these cases count what is said
					// of the answer.
					if (name !== HELD_ASKS_DUE) emitted.push(name);
					if (name === PERSON_TALKED) talked.push(heard);
				},
				on: () => () => undefined,
			},
		},
		steering: undefined,
		steerRoot: undefined,
	};
	// The steerer is wired against the whole peer state; these are the
	// parts an answer to a look reaches.
	const m = state as unknown as MeshState;
	return { m, sent, said, emitted, talked };
}

/**
 * Raise `look` as the session's want, answering what its wants then
 * say; `tell` hears what its session is told of a pick.
 */
function raisedAsWant(
	look: Look,
	tell: (text: string) => void = () => undefined,
): WantEvent[] {
	const bus = createEventBus();
	const heard: WantEvent[] = [];
	onWants(bus, (want) => heard.push(want));
	withSession(SESSION, () => {
		sessionWants().bind(bus);
		raiseLook(look, tell);
	});
	return heard;
}

/** Each look whose want the session is told was lowered, and how. */
function lowerings(): string[] {
	const told: string[] = [];
	withSession(SESSION, () =>
		onLookLeft(sessionWants(), (look, answered) => {
			told.push(`${look?.target}: ${answered ? "answered" : "left"}`);
		}),
	);
	return told;
}

/** Hand the session his answer to `look` from away, as its inbox does. */
function answered(
	one: ReturnType<typeof sessionHolding>,
	look: Look,
	given: GivenAnswer,
	raised = look.raised,
	from = "joel",
): void {
	createSteerer(one.m).answerFromAway(
		{
			text: "",
			act: "answer",
			from,
			look: look.id,
			given,
			...(raised === undefined ? {} : { raised }),
			file: "f",
			id: "a1",
		},
		inboxOf(folder(), ADDRESS),
	);
}

describe("an answer from away that names a look also said as a want", () => {
	it("lowers the look's want and says the session's looks at once", () => {
		const looks = folder();
		const look = pointAt(looks, asking, { session: SESSION });
		const heard = raisedAsWant(look);
		const one = sessionHolding(looks);
		expect(heard.at(-1)).toMatchObject({ said: "Look: The tie" });

		answered(one, look, { value: "Keep It" });

		expect(looksIn(looks).map((held) => held.how)).toEqual([
			"answered: Keep It",
		]);
		expect(one.sent, "the agent hears the pick once").toHaveLength(1);
		expect(heard.at(-1), "the want of a look he answered").toEqual({
			kind: "approval",
			said: null,
		});
		expect(one.said.at(-1)).toEqual(["The tie: resolved"]);
	});

	it("tells what asked of the look's want that he answered it", () => {
		const looks = folder();
		const look = pointAt(looks, asking, { session: SESSION });
		raisedAsWant(look);
		const told = lowerings();

		answered(sessionHolding(looks), look, { value: "Keep It" });

		expect(told).toEqual([`${asking.target}: answered`]);
	});

	it("tells a look a peer answered as left: no word of his ended it", () => {
		const looks = folder();
		const look = pointAt(looks, asking, { session: SESSION });
		raisedAsWant(look);
		const told = lowerings();

		answered(
			sessionHolding(looks),
			look,
			{ value: "Keep It" },
			look.raised,
			"P9R1KI",
		);

		expect(told).toEqual([`${asking.target}: left`]);
	});

	it("tells a look that ended beside the one he answered as left", () => {
		const looks = folder();
		const look = pointAt(looks, asking, { session: SESSION });
		const other = pointAt(
			looks,
			{ ...asking, target: "https://example.test/other", title: "Other" },
			{ session: SESSION },
		);
		raisedAsWant(look);
		withSession(SESSION, () => raiseLook(other, () => undefined));
		const told = lowerings();
		clearLook(looks, other.id);

		answered(sessionHolding(looks), look, { value: "Keep It" });

		expect([...told].sort()).toEqual([
			"https://example.test/other: left",
			`${asking.target}: answered`,
		]);
	});

	it("tells a look gone before an answer that nothing took as left", () => {
		const looks = folder();
		const look = pointAt(looks, asking, { session: SESSION });
		raisedAsWant(look);
		const told = lowerings();
		clearLook(looks, look.id);

		answered(sessionHolding(looks), look, { value: "Keep It" }, 7);

		expect(told).toEqual([`${asking.target}: left`]);
	});

	it("takes a look he saw off his list then, its want with it", () => {
		const looks = folder();
		const look = pointAt(looks, page, { session: SESSION });
		const heard = raisedAsWant(look);
		const one = sessionHolding(looks);

		answered(one, look, { value: SEEN });

		expect(looksIn(looks).map((held) => held.how)).toEqual(["seen"]);
		expect(heard.at(-1), "the want of a look he saw").toEqual({
			kind: "approval",
			said: null,
		});
		expect(one.said.at(-1)).toEqual(["The tie: resolved"]);
	});

	it("lowers the want of a look gone before an answer that nothing took", () => {
		const looks = folder();
		const look = pointAt(looks, asking, { session: SESSION });
		const heard = raisedAsWant(look);
		const one = sessionHolding(looks);
		clearLook(looks, look.id);

		answered(one, look, { value: "Keep It" }, 7);

		expect(one.sent, "an answer to another showing").toEqual([]);
		expect(heard.at(-1), "the want of a look already gone").toEqual({
			kind: "approval",
			said: null,
		});
		expect(one.said.at(-1)).toEqual(["The tie: cleared"]);
	});

	// A shared host runs many sessions, and an answer is taken off a
	// watcher that stands in none of them.
	it("lowers the want in the session's own state where a host runs it", () => {
		const looks = folder();
		const look = pointAt(looks, asking, { session: SESSION });
		const uninstall = installHost({ kind: "pi-durable" } as unknown as Host);

		try {
			const heard = raisedAsWant(look);
			answered(sessionHolding(looks), look, { value: "Keep It" });

			expect(heard.at(-1), "the want of a look he answered").toEqual({
				kind: "approval",
				said: null,
			});
		} finally {
			withSession(SESSION, () => forgetWants());
			uninstall();
		}
	});

	// A parked question folds into a terminal look's place and raises no
	// want: the record's ending is then not the ending of the first look.
	it("leaves the want of a look whose record ended as another showing", () => {
		const looks = folder();
		const look = pointAt(looks, asking, { session: SESSION });
		const heard = raisedAsWant(look);
		const one = sessionHolding(looks);
		const again = pointAt(
			looks,
			{ ...asking, title: "Pointed at again" },
			{ session: SESSION },
		);
		clearLook(looks, again.id);

		answered(one, look, { value: "Keep It" }, 7);

		expect(again.id, "one record, shown twice").toBe(look.id);
		expect(again.raised, "another showing").not.toBe(look.raised);
		expect(heard.at(-1), "the want of the first showing").toMatchObject({
			said: "Look: The tie",
		});
	});

	it("leaves the want of a look whose answer nothing took", () => {
		const looks = folder();
		const look = pointAt(looks, asking, { session: SESSION });
		const heard = raisedAsWant(look);
		const one = sessionHolding(looks);

		answered(one, look, { value: "Keep It" }, 7);

		expect(looksIn(looks).map((held) => held.state)).toEqual(["waiting"]);
		expect(heard.at(-1)).toMatchObject({ said: "Look: The tie" });
	});
});

describe("an answer from away that names the want a session's bus last said", () => {
	/**
	 * Hand the session an answer to the want `heard` last said standing:
	 * his, or one `from` signed, `named` for the ask it says or for none.
	 */
	function answeredWant(
		one: ReturnType<typeof sessionHolding>,
		heard: readonly WantEvent[],
		given: GivenAnswer,
		from = "joel",
		named = true,
	): void {
		const standing = [...heard].reverse().find((want) => "since" in want);
		const shown = standing && "since" in standing ? standing : undefined;
		createSteerer(one.m).answerFromAway(
			{
				text: "",
				act: "answer",
				from,
				want: wantId("approval", shown?.since ?? ""),
				raised: named ? shown?.ask?.raised : undefined,
				given,
				at: "2026-12-14T16:01:47.000Z",
				file: "f",
				id: "a1",
			},
			inboxOf(folder(), ADDRESS),
		);
	}

	it("says a pick on a look's want as the person's answer to the session", () => {
		const looks = folder();
		const heard = raisedAsWant(pointAt(looks, asking, { session: SESSION }));
		const one = sessionHolding(looks);

		answeredWant(one, heard, { value: "Keep It" });

		expect(heard.at(-1), "the look's want took it").toEqual({
			kind: "approval",
			said: null,
		});
		expect(one.emitted).toEqual([PERSON_ANSWERED]);
	});

	// No inbox hands a session an answer a cell or the machine signed
	// to an approval (lib/mesh/steer.ts reads none), so these hold the
	// steerer's own guard, should one ever come: by the want's own id a
	// look told its session that the person had picked, whoever signed.
	it.each(["P9R1KI", "machine"])(
		"gives a look's want no pick that %s signed",
		(from) => {
			const looks = folder();
			const told: string[] = [];
			const heard = raisedAsWant(
				pointAt(looks, asking, { session: SESSION }),
				(text) => told.push(text),
			);
			const left = lowerings();
			const one = sessionHolding(looks);

			answeredWant(one, heard, { value: "Keep It" }, from);

			expect(told, "its session was told the person picked").toEqual([]);
			expect(left, "the look was lowered as answered").toEqual([]);
			expect(heard.at(-1), "the look still waits for the person").toMatchObject(
				{
					said: "Look: The tie",
				},
			);
			expect(one.emitted).toEqual([]);
		},
	);

	it("tells the session of a pick of the person's own as theirs", () => {
		const looks = folder();
		const told: string[] = [];
		const heard = raisedAsWant(
			pointAt(looks, asking, { session: SESSION }),
			(text) => told.push(text),
		);
		const left = lowerings();

		answeredWant(sessionHolding(looks), heard, { value: "Keep It" }, "person");

		expect(told).toEqual([
			`The person picked "Keep It" on the look "The tie" (${asking.target}).`,
		]);
		expect(left).toEqual([`${asking.target}: answered`]);
	});

	/** Raise a gate's approval over what the session's wants say. */
	function gateRaised(): { took: GivenAnswer[]; lower: () => void } {
		const took: GivenAnswer[] = [];
		const lower = withSession(SESSION, () =>
			sessionWants().raise("approval", "Run the deploy?", new Date(), {
				choices: [{ value: "yes", label: "Yes" }],
				take: (given) => took.push(given),
			}),
		);
		return { took, lower };
	}

	// A gate's approval is taken inside a run and tells the session
	// nothing of its person, so it answers no question a reply asked:
	// not though a look of the session's stands beneath it.
	it("says nothing of a pick that a gate's approval took over a look", () => {
		const looks = folder();
		const heard = raisedAsWant(pointAt(looks, asking, { session: SESSION }));
		const gate = gateRaised();
		const one = sessionHolding(looks);

		answeredWant(one, heard, { value: "yes" });

		expect(gate.took, "the gate took it").toEqual([{ value: "yes" }]);
		expect(one.emitted).toEqual([]);
	});

	it("gives a gate's approval no yes that a cell signed", () => {
		const looks = folder();
		const heard = raisedAsWant(pointAt(looks, asking, { session: SESSION }));
		const gate = gateRaised();

		answeredWant(sessionHolding(looks), heard, { value: "yes" }, "P9R1KI");

		expect(gate.took, "the gate took a cell's yes").toEqual([]);
	});

	it("says a pick on the look's want once the gate over it is lowered", () => {
		const looks = folder();
		const heard = raisedAsWant(pointAt(looks, asking, { session: SESSION }));
		gateRaised().lower();
		const one = sessionHolding(looks);

		answeredWant(one, heard, { value: "Keep It" });

		expect(one.emitted).toEqual([PERSON_ANSWERED]);
	});

	// Their words that name no ask, to a want that has said the look and
	// a gate, go on as their line: no look took them, so they answer
	// nothing the session asked, though the look is what the want says.
	it("says no answer of words that named no ask, handed on while a look is said again", () => {
		const looks = folder();
		const heard = raisedAsWant(pointAt(looks, asking, { session: SESSION }));
		gateRaised().lower();
		const one = sessionHolding(looks);

		answeredWant(one, heard, { other: "keep it for now" }, "joel", false);

		expect(one.sent, "handed on as their line").toHaveLength(1);
		expect(one.emitted).toEqual([PERSON_TALKED]);
	});

	/**
	 * Raise, as the session's approval, a look that takes the person's
	 * words and whose ask was over by the time any came, answering what
	 * its wants then say. A look's own want takes whatever it offers
	 * (look-want.ts), so this one is raised by hand and kept among the
	 * session's looks as that one is.
	 */
	function lookOver(): WantEvent[] {
		const bus = createEventBus();
		const heard: WantEvent[] = [];
		onWants(bus, (want) => heard.push(want));
		withSession(SESSION, () => {
			const wants = sessionWants();
			wants.bind(bus);
			const { kind, target, title } = asking;
			const lower = wants.raise("approval", `Look: ${title}`, new Date(), {
				choices: [],
				allowOther: true,
				look: { kind, target, title },
				take: () => GONE,
			});
			raisedOn(wants).push({ kind, target, lower });
		});
		return heard;
	}

	// Their words to an ask that was over go on as their line, said
	// written to it, and that holds where the want they named says a
	// look: a yes is only ever to the thing asked, so words written to
	// an ask that was over end nothing the session asks now.
	// A pick the look took is said as their answer (the first case here).
	it("says no answer of words to a look's ask that was over, handed on as written to it", () => {
		const heard = lookOver();
		const one = sessionHolding(folder());

		answeredWant(one, heard, { other: "keep it for now" });

		expect(heard.at(-1), "the look is what the want says").toMatchObject({
			said: "Look: The tie",
		});
		expect(one.sent, "handed on as their line").toHaveLength(1);
		expect(one.talked, "their talk, to an ask that was over").toMatchObject([
			{ earlier: OVER },
		]);
		expect(one.emitted, "and no answer to what is asked now").toEqual([
			PERSON_TALKED,
		]);
	});

	// A panel's question is a want of another kind, taken inside a
	// run as a gate's approval is.
	it("says nothing of an answer a panel's question took beside a look", () => {
		const looks = folder();
		raisedAsWant(pointAt(looks, asking, { session: SESSION }));
		const asked = new Date("2026-12-14T16:00:00.000Z");
		const took: GivenAnswer[] = [];
		withSession(SESSION, () =>
			sessionWants().raise("question", "Which title?", asked, {
				choices: [],
				allowOther: true,
				take: (given) => took.push(given),
			}),
		);
		const one = sessionHolding(looks);

		createSteerer(one.m).answerFromAway(
			{
				text: "",
				act: "answer",
				from: "joel",
				want: wantId("question", asked.toISOString()),
				given: { other: "the short one" },
				at: "2026-12-14T16:01:47.000Z",
				file: "f",
				id: "a1",
			},
			inboxOf(folder(), ADDRESS),
		);

		expect(took, "the panel took it").toEqual([{ other: "the short one" }]);
		expect(one.emitted).toEqual([]);
	});
});
