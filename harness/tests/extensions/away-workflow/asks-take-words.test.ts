/**
 * An ask a session puts by the line its reply closes on, and a run
 * ended blocked, say an ask of no choices that takes the person's own
 * words, so a launcher can offer them a place to write where they
 * are. What asks nothing of them, or waits for them to be back, says
 * none; and the ask takes no words itself, leaving them to whoever
 * knows who wrote them.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	type AskedAgain,
	keptWants,
} from "../../../extensions/away-workflow/kept-wants.ts";
import {
	type KeptWant,
	readKept,
	readTaken,
	writeKept,
} from "../../../lib/internal/session/kept-wants.ts";
import { LINE } from "../../../lib/internal/session/line-ask.ts";
import {
	createOwnWants,
	createWants,
	onWants,
	type WantEvent,
	wantId,
} from "../../../lib/internal/session/wants.ts";

const AT = new Date("2026-12-14T12:00:00.000Z");
const since = AT.toISOString();
/** What a want says of an ask that offers no choice and takes words. */
const WORDS_ALONE = {
	choices: [],
	allowOther: true,
	raised: expect.any(Number),
};

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "asks-take-words-"));
});
afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

/** A session's kept wants over wants of its own, and what its bus hears. */
function session() {
	const bus = createEventBus();
	const heard: WantEvent[] = [];
	onWants(bus, (want) => heard.push(want));
	const all = createWants(0);
	all.bind(bus);
	const logged: AskedAgain[] = [];
	const wants = keptWants(createOwnWants(all), {
		session: () => "sess-1",
		load: (name) => readKept(name, dir) ?? [],
		taken: (name) => readTaken(name, dir),
		save: (name, kept, taken) => writeKept(name, kept, dir, taken),
		askedAgain: (again) => logged.push(again),
	});
	/** The count the question says now, where it says one. */
	const count = () => {
		const now = heard.at(-1);
		return now && "ask" in now ? now.ask?.raised : undefined;
	};
	return { wants, heard, all, logged, count };
}

describe("an ask put by a reply's closing line", () => {
	it("says it takes the person's own words, and offers no choice", () => {
		const { wants, heard } = session();

		wants.say("question", "Needs you: which of the two?", AT);

		expect(heard.at(-1)).toMatchObject({ kind: "question", ask: WORDS_ALONE });
	});

	it("says so of a run ended blocked too", () => {
		const { wants, heard } = session();

		wants.say("blocked", "Blocked: it needs the token.", AT);

		expect(heard.at(-1)).toMatchObject({ kind: "blocked", ask: WORDS_ALONE });
	});

	it("says so again at the start after a park, of what it kept", () => {
		const standing: KeptWant[] = [
			{ kind: "question", said: "Needs you: deploy tonight?", since },
			{ kind: "blocked", said: "needs a token", since },
		];
		writeKept("sess-1", standing, dir);
		const { wants, heard } = session();

		wants.restore(() => false);

		expect(heard.map((want) => "ask" in want && want.ask)).toEqual([
			WORDS_ALONE,
			WORDS_ALONE,
		]);
	});

	it("keeps saying so as another question is said over it", () => {
		const { wants, heard } = session();

		wants.say("question", "Needs you: which of the two?", AT);
		wants.say("question", "Needs you: the first, or neither?", AT);

		expect(heard.at(-1)).toMatchObject({
			said: "Needs you: the first, or neither?",
			ask: WORDS_ALONE,
		});
	});
});

// A launcher knows an asking by its want and its count, and gives an
// answer to the one it showed: a question said in place of another
// under the same count took the answer written to the one before it.
describe("a question said over the one that stands, with no line of theirs between", () => {
	const FIRST =
		"Needs you: shall I merge the widgets change into main tonight?";
	const OTHER = "Needs you: which region should the new store open in first?";
	const LATER = new Date(AT.getTime() + 60_000);

	it("is a new asking of the same want where it is another ask: its count new, its start kept, never ended between", () => {
		const { wants, heard, count } = session();
		wants.say("question", FIRST, AT);
		const first = count();

		wants.say("question", OTHER, LATER);

		expect(heard.at(-1)).toMatchObject({ said: OTHER, since });
		expect(count(), "the count it says").not.toBe(first);
		expect(heard.filter((want) => want.said === null)).toEqual([]);
		expect(readKept("sess-1", dir)).toMatchObject([{ said: OTHER, since }]);
	});

	it("takes no words written to the asking before it, and takes those written to it", () => {
		const { wants, all, count } = session();
		wants.say("question", FIRST, AT);
		const first = count();
		wants.say("question", OTHER, LATER);
		const id = wantId("question", since);

		expect(all.answer?.(id, { other: "yes" }, first), "the first").toBe(false);
		expect(all.answer?.(id, { other: "yes" }), "naming neither").toBe(
			"unnamed",
		);
		expect(all.answer?.(id, { other: "north" }, count()), "the other").toBe(
			LINE,
		);
	});

	it.each([
		["reworded at its end", `${FIRST.slice(0, -1)}, or wait for the morning?`],
		["said with other parts under it", FIRST],
	])(
		"is the asking it was where it is the same ask %s: its count kept",
		(_how, again) => {
			const { wants, all, heard, logged, count } = session();
			wants.say("question", FIRST, AT);
			const first = count();

			wants.say("question", again, LATER, undefined, false, false, {
				parts: { holdsUp: "the release" },
			});
			const id = wantId("question", since);

			const parts = { holdsUp: "the release" };
			expect(heard.at(-1)).toMatchObject({ said: again, since, parts });
			expect(count(), "the count it says").toBe(first);
			expect(logged).toEqual([]);
			expect(all.answer?.(id, { other: "yes" }), "naming none").toBe(LINE);
		},
	);

	// No word of it reads as a word, so by its words it is no ask at all.
	it("is the asking it was where the very line is said again, though it holds no letter", () => {
		const { wants, logged, count } = session();
		wants.say("question", "???", AT);
		const first = count();

		wants.say("question", "???", LATER, "Which, then?\n\nNeeds you: ???");

		expect(count(), "the count it says").toBe(first);
		expect(logged).toEqual([]);
	});

	// Words written before the other question stood were written to
	// the first, whatever road they come by.
	it("stands from when the other question was asked, for whoever weighs when their words were written", () => {
		const { wants } = session();
		wants.say("question", FIRST, AT);
		expect(wants.raised("question"), "the first").toBe(AT.getTime());

		wants.say("question", OTHER, LATER);

		expect(wants.raised("question"), "the other").toBe(LATER.getTime());
	});

	it("says which ask is another before it is said, by the rule that raises it anew", () => {
		const { wants } = session();
		expect(wants.another(OTHER), "with none standing").toBe(false);
		wants.say("question", FIRST, AT);
		const reworded = `${FIRST.slice(0, -1)}, or wait?`;

		expect(wants.another(OTHER), "another ask").toBe(true);
		expect(wants.another(reworded), "reworded").toBe(false);
		expect(wants.another(FIRST), "the very line").toBe(false);
	});

	it("is no new asking over a question a look asks, which nothing says", () => {
		const { wants, logged } = session();
		const look = { kind: "page", target: "https://example.test/plan" };
		expect(wants.sayByLook(FIRST, FIRST, look, AT), "kept so").toBe(true);

		expect(wants.another(OTHER), "another ask").toBe(false);
		wants.say("question", OTHER, LATER);

		expect(logged).toEqual([]);
	});

	it("says in its log when the question that gave way first stood, where it had stood before", () => {
		const firstSince = new Date(AT.getTime() - 3_600_000).toISOString();
		const stood = { kind: "question" as const, said: FIRST, since, firstSince };
		writeKept("sess-1", [stood], dir);
		const { wants, logged } = session();
		wants.restore(() => false);

		wants.say("question", OTHER, LATER);

		expect(logged).toMatchObject([
			{ taken: { said: FIRST, since, firstSince } },
		]);
	});

	it("says in its log which question gave way to which, and when", () => {
		const { wants, logged } = session();
		wants.say("question", FIRST, AT);

		wants.say("question", OTHER, LATER);

		expect(logged).toEqual([
			{
				asked: OTHER,
				taken: { said: FIRST, since, at: LATER.toISOString() },
				changed: true,
			},
		]);
	});

	it("is no new asking over a reply that answered them, which asked nothing", () => {
		const { wants, logged } = session();
		wants.sayAnswered("Answered you: the build is green.", "All of it.");

		wants.say("question", OTHER, LATER);

		expect(logged).toEqual([]);
	});
});

describe("a want that asks the person nothing they can answer in words", () => {
	it("says no ask for calls held while they are away", () => {
		const { wants, heard } = session();

		wants.say("approval", "2 calls held while you were away", AT, "", true);

		expect(heard.at(-1)).not.toHaveProperty("ask");
	});

	it("says no ask for a reply that answered them, kept to be read", () => {
		const { wants, heard } = session();

		wants.sayAnswered("Answered you: the build is green.", "All of it.");

		expect(heard.at(-1)).toMatchObject({ answer: true });
		expect(heard.at(-1)).not.toHaveProperty("ask");
	});

	it("says no ask for an answer nobody read, said again at a start", () => {
		const answer: KeptWant = {
			kind: "question",
			said: "Answered you: green.",
			since,
			answered: true,
		};
		writeKept("sess-1", [answer], dir);
		const { wants, heard } = session();

		wants.restore(() => false);

		expect(heard.at(-1)).not.toHaveProperty("ask");
	});
});

describe("an answer from away to a closing-line ask", () => {
	it("is left to be handed on as a line where it is words, and taken by nothing else", () => {
		const { wants, all } = session();
		wants.say("question", "Needs you: which of the two?", AT);
		const id = wantId("question", since);

		expect(all.answer?.(id, { other: "the first" }), "words").toBe(LINE);
		expect(all.answer?.(id, { other: "  " }), "blank words").toBe(false);
		expect(all.answer?.(id, { value: "yes" }), "a pick").toBe(false);
		expect(all.stands?.("question"), "it ends by their line alone").toBe(true);
	});
});
