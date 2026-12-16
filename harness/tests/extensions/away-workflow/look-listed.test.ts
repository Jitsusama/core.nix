/**
 * One ask is one row, on a machine whose launcher reads the look list
 * too. There a look is raised as no want, so nothing told the run's
 * end of it: on 16 December 2026 a session laid a look with two
 * choices, ended on a line asking the same choice, and its person's
 * list held two rows, counted as two, for the one thing asked.
 */

import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	choiceOnlyInQuestion,
	type Folded,
} from "../../../extensions/away-workflow/folded.ts";
import { hereWants } from "../../../extensions/away-workflow/here.ts";
import { keptWants } from "../../../extensions/away-workflow/kept-wants.ts";
import { lowerLook } from "../../../extensions/mesh-workflow/look-want.ts";
import { withSession } from "../../../lib/core/session/index.ts";
import type { KeptWant } from "../../../lib/internal/session/kept-wants.ts";
import {
	createOwnWants,
	forgetWants,
	onWants,
	sessionWants,
} from "../../../lib/internal/session/wants.ts";
import type { Look } from "../../../lib/mesh/looks/looks.ts";
import {
	askingBeside,
	countsLooksBeside,
	listAsking,
	listStanding,
	looksAsking,
} from "../../../lib/mesh/looks/raised.ts";
import { lookAt } from "../mesh-workflow/support/looks.ts";

const BEGAN = Date.parse("2026-12-16T14:03:00.000Z");
const PAGE = "https://example.test/switch";
const LINE = "enforce the switch now, or not yet?";
const ASK = `Needs you: ${LINE}`;
const WHOLE = `${ASK}\nLed to it: the dry run passed.\nHolds up: the next update.\nI'd choose: enforce it, since both machines passed.`;
const choices = ["Enforce It", "Not Yet"].map((label) => ({
	value: label,
	label,
}));

/** A record of a look with two choices at `target`, as first laid. */
const asks = (over: Partial<Look> = {}, target = PAGE): Look =>
	lookAt(target, { id: "the-switch", raised: 1, choices, ...over });

/** What the rig below hands a case. */
interface Rig {
	/** Each question said to the launcher, by its line, or `ended`. */
	readonly rows: string[];
	/** Each entry written to the log of a fold, or of a question beside looks. */
	readonly logged: Folded[];
	/** What the session's file keeps. */
	kept(): readonly KeptWant[];
	/** A run lays `look` on the list their launcher reads, `seconds` in. */
	lays(look: Look, seconds: number): void;
	/** A run ends on `text`, `seconds` in. */
	ends(text: string, seconds: number): void;
	/**
	 * The look at the page leaves their list: by their pick, which the
	 * session hears and lowers it for, or unanswered, which the next
	 * reading of the list finds.
	 */
	leaves(answered: boolean): void;
	/** The list is read again, holding `looks` of the session's. */
	reads(looks: readonly Look[]): void;
	/** The things its looks that ask are at, as its wants keep them. */
	asking(): string[];
	/** The session starts again in a new process, its list holding `looks`. */
	starts(looks: readonly Look[]): void;
	/** Another session of the hypha has `count` looks that ask on the list. */
	beside(count: number): void;
}

/** A session on a machine whose launcher reads the look list. */
function onListMachine(name: string, body: (rig: Rig) => void): void {
	withSession(`look-listed-${name}`, () => {
		forgetWants();
		const bus = createEventBus();
		const rows: string[] = [];
		const logged: Folded[] = [];
		onWants(bus, (want) => {
			if (want.kind === "question") rows.push(want.said ?? "ended");
		});
		let file: readonly KeptWant[] = [];
		const load = () => {
			const wants = sessionWants();
			wants.bind(bus);
			const kept = keptWants(createOwnWants(wants), {
				session: () => name,
				load: () => file,
				taken: () => undefined,
				save: (_session, standing) => {
					file = [...standing];
				},
				folded: (fold) => logged.push(fold),
			});
			return { wants, here: hereWants(kept) };
		};
		let at = load();
		const ctx = { sessionManager: { getSessionId: () => name } };
		const clock = (seconds: number) => {
			vi.setSystemTime(BEGAN + seconds * 1000);
			return BEGAN + seconds * 1000;
		};
		try {
			body({
				rows,
				logged,
				kept: () => file,
				lays: (look, seconds) => listAsking(at.wants, look, clock(seconds)),
				ends: (text, seconds) =>
					at.here.settled(ctx as never, text, clock(seconds)),
				leaves: (answered) =>
					answered
						? lowerLook("page", PAGE, at.wants, 1, true)
						: listStanding(at.wants, [asks({ state: "expired" })]),
				reads: (looks) => listStanding(at.wants, looks),
				asking: () => looksAsking(at.wants).map((one) => one.look.target),
				starts: (looks) => {
					at.wants.unbind(bus);
					forgetWants();
					at = load();
					listStanding(at.wants, looks);
					at.here.restore();
				},
				beside: (count) => countsLooksBeside(at.wants, () => count),
			});
		} finally {
			at.wants.end("question");
			at.wants.unbind(bus);
			forgetWants();
		}
	});
}

beforeEach(() => {
	vi.useFakeTimers({ toFake: ["Date"], now: BEGAN });
});

afterEach(() => {
	vi.useRealTimers();
});

describe("a run that lays a look on a list their launcher reads and ends asking", () => {
	it("says the one ask once: the look's row, and no question beside it", () => {
		onListMachine("once", ({ rows, kept, lays, ends }) => {
			lays(asks(), 38);

			ends(WHOLE, 67);

			expect(rows, "no question is said").toEqual([]);
			expect(kept()).toEqual([
				expect.objectContaining({
					kind: "question",
					said: LINE,
					look: { kind: "page", target: PAGE },
				}),
			]);
		});
	});

	it("ends the question with their pick on the look", () => {
		onListMachine("picked", ({ rows, kept, lays, ends, leaves }) => {
			lays(asks(), 38);
			ends(WHOLE, 67);

			leaves(true);

			expect(rows, "never a row of its own").toEqual([]);
			expect(kept()).toEqual([]);
		});
	});

	it("says the question by itself once the look leaves unanswered, from when it stood", () => {
		onListMachine("left", ({ rows, kept, lays, ends, leaves }) => {
			lays(asks(), 38);
			ends(WHOLE, 67);

			leaves(false);

			expect(rows).toEqual([LINE]);
			expect(kept()[0]?.since).toBe(new Date(BEGAN + 67_000).toISOString());
		});
	});

	it("says the question as before where the look asks nothing back", () => {
		onListMachine("to-read", ({ rows, lays, ends }) => {
			lays(asks({ choices: [] }), 38);

			ends(WHOLE, 67);

			expect(rows).toEqual([LINE]);
		});
	});

	// The list keeps a look laid again under another spelling of its
	// thing in the first one's record, so the first asks no more.
	it("lets go of the look laid again under another spelling of its thing", () => {
		onListMachine("respelled", ({ asking, lays }) => {
			lays(asks(), 38);

			lays(asks({ raised: 2 }, `${PAGE}/`), 50);

			expect(asking()).toEqual([`${PAGE}/`]);
		});
	});

	it("keeps the question folded where the look is laid again while the session rests", () => {
		onListMachine("relaid", ({ rows, asking, lays, ends }) => {
			lays(asks(), 38);
			ends(WHOLE, 67);

			lays(asks({ raised: 2, title: "The switch, again" }), 90);

			expect(rows, "the new look is its row").toEqual([]);
			expect(asking()).toEqual([PAGE]);
		});
	});

	// A parked question folds into a look's place, and another session
	// of the hypha may point at the same thing: either is another ask
	// in the same record, which nothing here was told of.
	it("says the question once its look's record is pointed at again by another road", () => {
		onListMachine("repointed", ({ rows, lays, ends, reads }) => {
			lays(asks(), 38);
			ends(WHOLE, 67);

			reads([asks({ raised: 2, session: "s2" })]);

			expect(rows).toEqual([LINE]);
		});
	});

	it("says the question once its look's record is gone from the list altogether", () => {
		onListMachine("gone", ({ rows, asking, lays, ends, reads }) => {
			lays(asks(), 38);
			ends(WHOLE, 67);

			reads([]);

			expect(rows).toEqual([LINE]);
			expect(asking()).toEqual([]);
		});
	});

	it("says nothing at a reading that finds its look standing as it was laid", () => {
		onListMachine("read", ({ rows, asking, lays, ends, reads }) => {
			lays(asks(), 38);
			ends(WHOLE, 67);

			reads([asks({ state: "opened" })]);
			reads([asks({ state: "opened" })]);

			expect(rows).toEqual([]);
			expect(asking()).toEqual([PAGE]);
		});
	});

	it("keeps the question unsaid through a start that finds the look on the list still", () => {
		onListMachine("start", ({ rows, lays, ends, starts }) => {
			lays(asks(), 38);
			ends(WHOLE, 67);
			rows.length = 0;

			starts([asks()]);

			expect(rows, "the look is its row still").toEqual([]);
		});
	});

	it("says the question at a start that finds the look gone from the list", () => {
		onListMachine("start-gone", ({ rows, lays, ends, starts }) => {
			lays(asks(), 38);
			ends(WHOLE, 67);
			rows.length = 0;

			starts([asks({ state: "expired" })]);

			expect(rows).toEqual([LINE]);
		});
	});
});

describe("what the log says of a question and the looks beside it", () => {
	it("says each fold, and that only the question named a choice where the look's words name none", () => {
		onListMachine("fold-log", ({ logged, lays, ends }) => {
			lays(asks(), 38);

			ends(WHOLE, 67);
			ends(`A peer wrote.\n\n${WHOLE}`, 120);

			expect(logged, "once, however many runs end on the line").toEqual([
				{
					asked: LINE,
					look: { kind: "page", target: PAGE },
					choiceNamedOnlyInQuestion: true,
				},
			]);
		});
	});

	it("says a fold with no such mark where the look's own words name a choice", () => {
		onListMachine("fold-named", ({ logged, lays, ends }) => {
			lays(asks({ matters: "I'd pick Enforce It: both machines passed." }), 38);

			ends(WHOLE, 67);

			expect(logged).toEqual([
				{ asked: LINE, look: { kind: "page", target: PAGE } },
			]);
		});
	});

	// Two rows that nothing folds: the session asked twice, at two
	// times, or two sessions of one hypha each asked. Counted, to
	// learn how often their list holds them.
	it("says a question said beside a look laid in an earlier run, or by another session of its hypha", () => {
		onListMachine("beside", ({ rows, logged, lays, ends, beside }) => {
			lays(asks({}, "https://example.test/other"), 10);
			ends("The look says it all.", 20);
			beside(2);

			ends(WHOLE, 67);

			expect(rows).toEqual([LINE]);
			expect(logged).toEqual([{ asked: LINE, beside: { own: 1, others: 2 } }]);
		});
	});

	it("says such a question once, though a later run says it again with other words under it", () => {
		onListMachine("beside-once", ({ logged, lays, ends }) => {
			lays(asks({}, "https://example.test/other"), 10);
			ends("The look says it all.", 20);

			ends(WHOLE, 67);
			ends(`${ASK}\nLed to it: a second dry run passed too.`, 120);

			expect(logged).toEqual([{ asked: LINE, beside: { own: 1, others: 0 } }]);
		});
	});

	it("says nothing of a question no look stands beside", () => {
		onListMachine("alone", ({ logged, ends }) => {
			ends(WHOLE, 67);

			expect(logged).toEqual([]);
		});
	});
});

describe("which looks stand beside a session's own", () => {
	const mine = asks({ session: "s1", quest: "Q1" });
	const theirs = asks({ session: "s2", quest: "Q1", id: "theirs" });

	it("are those that ask, stand, and another session of its hypha laid", () => {
		const listed = [
			mine,
			theirs,
			asks({ session: "s2", quest: "Q2", id: "another hypha's" }),
			asks({ session: "s2", quest: "Q1", id: "gone", state: "cleared" }),
			asks({ session: "s2", quest: "Q1", id: "to read", choices: [] }),
		];

		expect(askingBeside(listed, "s1", "Q1")).toEqual([theirs]);
		expect(askingBeside(listed, "s1", undefined), "on no hypha").toEqual([]);
	});
});

describe("whether only the question named the choice its session would take", () => {
	it("is so where the reply says one and the look's words name none of its choices", () => {
		expect(choiceOnlyInQuestion(WHOLE, asks()), "named only there").toBe(true);
	});

	it("is not so where the reply names none, or the look names one", () => {
		expect(choiceOnlyInQuestion(ASK, asks()), "no choice said").toBe(false);
		expect(
			choiceOnlyInQuestion(WHOLE, asks({ why: "Not Yet is safer today." })),
			"the look names one",
		).toBe(false);
	});

	it("reads a choice's label as words of its own, never as letters inside another", () => {
		const short = asks({
			choices: ["Go", "No"].map((label) => ({ value: label, label })),
			matters: "Nothing is going wrong; another check is good to have.",
		});

		expect(choiceOnlyInQuestion(WHOLE, short), "no label is a word").toBe(true);
		expect(
			choiceOnlyInQuestion(WHOLE, { ...short, matters: "I'd go: it passed." }),
			"a label as a word, in any case",
		).toBe(false);
	});
});
