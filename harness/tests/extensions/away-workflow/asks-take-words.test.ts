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
import { keptWants } from "../../../extensions/away-workflow/kept-wants.ts";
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
	const wants = keptWants(createOwnWants(all), {
		session: () => "sess-1",
		load: (name) => readKept(name, dir) ?? [],
		taken: (name) => readTaken(name, dir),
		save: (name, kept, taken) => writeKept(name, kept, dir, taken),
	});
	return { wants, heard, all };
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

	it("keeps saying so as its words change in place", () => {
		const { wants, heard } = session();

		wants.say("question", "Needs you: which of the two?", AT);
		wants.say("question", "Needs you: the first, or neither?", AT);

		expect(heard.at(-1)).toMatchObject({
			said: "Needs you: the first, or neither?",
			ask: WORDS_ALONE,
		});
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
