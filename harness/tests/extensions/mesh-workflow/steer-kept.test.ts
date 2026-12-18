/**
 * What a session reads of an answer of the person's that was kept
 * before it reached it: the second it was given, the second it
 * reached the session and how long between, under their own frame;
 * and to the letter what it read before where nothing was kept.
 */
import { rmSync } from "node:fs";
import {
	createEventBus,
	type ExtensionAPI,
	type ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it, onTestFinished, vi } from "vitest";
import { keptPickTold } from "../../../extensions/mesh-workflow/peer/steer-kept-told.ts";
import {
	answerSteered,
	steerText,
} from "../../../extensions/mesh-workflow/steer.ts";
import { withSession } from "../../../lib/core/session/index.ts";
import { heldRowsThrough } from "../../../lib/guardian/held-through.ts";
import { keptRowsDir } from "../../../lib/guardian/kept-rows.ts";
import { forgetWanted, noteWanted } from "../../../lib/guardian/wanted.ts";
import { isAutomatedText } from "../../../lib/internal/automated.ts";
import { isPersonText } from "../../../lib/internal/session/driven.ts";
import { LINE_ASK } from "../../../lib/internal/session/line-ask.ts";
import {
	ownLineOf,
	theirWordsIn,
} from "../../../lib/internal/session/own-lines.ts";
import {
	forgetWants,
	sessionWants,
	wantId,
} from "../../../lib/internal/session/wants.ts";
import { isPersonsTalk, type Steer } from "../../../lib/mesh/steer.ts";
import {
	isOthersSteerText,
	isPageLine,
	isProgramsLineAsPerson,
} from "../../../lib/mesh/steer-whose.ts";
import { framedWords } from "../../../scripts/ask-session.ts";
import { hearWants, standingWant } from "../../support/heard-wants.ts";

const GIVEN = "2026-11-12T06:57:56.000Z";
const SINCE = "2026-11-12T06:40:02.000Z";
const AGAIN = "2026-11-12T06:58:40.000Z";
/** When the steer reached its session: 97 seconds after it was given. */
const REACHED = Date.parse("2026-11-12T06:59:33.400Z");

const WORDS = "yes, merge it";

/** Their answer in words to the ask begun at SINCE, as handed on. */
const answer: Steer = {
	text: WORDS,
	from: "joel",
	want: `question@${SINCE}`,
	file: "f",
};

/** That answer, kept from GIVEN, for the ask its row showed at SINCE. */
const kept: Steer = { ...answer, kept: { given: GIVEN, since: SINCE } };

const idle = { busy: false, reached: REACHED };

const KEPT =
	", having given this answer at 2026-11-12T06:57:56Z, 1 minute 37 seconds before it reached you at 2026-11-12T06:59:33Z, to the ask you have made since 2026-11-12T06:40:02Z, so it is their word of that second and no line typed now, to weigh as any yes of that age";

describe("the frame over an answer kept before it reached its session", () => {
	it("says when it was given, when it came and how long between", () => {
		expect(steerText(kept, idle)).toBe(
			`[Joel is asking from outside this window${KEPT}: answer first, in a line or two, then do what is asked.]\n\n${WORDS}`,
		);
	});

	it("says the ask was said again where it began at another second", () => {
		const moved = { ...kept, want: `question@${AGAIN}` };
		expect(steerText(moved, idle)).toContain(
			", to the ask you made since 2026-11-12T06:40:02Z and have said again since their word, in the same words, at 2026-11-12T06:58:40Z, so it is still their answer, their word of that second and no line typed now, to weigh as any yes of that age: answer first",
		);
	});

	it("names no ask where the steer names none, or no since of one", () => {
		const talk: Steer = {
			text: WORDS,
			from: "person",
			kept: { given: GIVEN },
			file: "f",
		};
		expect(steerText(talk, idle)).toBe(
			`[The person is asking from outside this window, having written this at 2026-11-12T06:57:56Z, 1 minute 37 seconds before it reached you at 2026-11-12T06:59:33Z, so it is their word of that second and no line typed now, to weigh as any word of that age: answer first, in a line or two, then do what is asked.]\n\n${WORDS}`,
		);
		const unnamed = { ...answer, kept: { given: GIVEN } };
		expect(steerText(unnamed, idle)).toContain(
			"having given this answer at 2026-11-12T06:57:56Z, 1 minute 37 seconds before it reached you at 2026-11-12T06:59:33Z, so it is",
		);
	});

	it("says how long in the two largest parts of it", () => {
		const keptFor = (ms: number) =>
			steerText(kept, { busy: false, reached: Date.parse(GIVEN) + ms });
		const second = 1000;
		const hour = 3600 * second;
		expect(keptFor(11 * second)).toContain(", 11 seconds before it reached");
		expect(keptFor(60 * second)).toContain(", 1 minute before it reached");
		expect(keptFor(hour + second)).toContain(", 1 hour before it reached");
		expect(keptFor(3 * hour + 12 * 60 * second + 59 * second)).toContain(
			", 3 hours 12 minutes before it reached",
		);
		expect(keptFor(49 * hour)).toContain(", 2 days 1 hour before it reached");
	});

	it("reads to the letter as before where nothing was kept", () => {
		const plain =
			"[Joel is asking from outside this window: answer first, in a line or two, then do what is asked.]\n\nyes, merge it";
		expect(steerText(answer, idle), "a steer that names no second").toBe(plain);
		const at = (reached: number) => steerText(kept, { busy: false, reached });
		expect(at(Date.parse(GIVEN) + 10_000), "handed within ten seconds").toBe(
			plain,
		);
		expect(at(Date.parse(GIVEN) - 5000), "given by a clock ahead").toBe(plain);
		expect(steerText(kept, { busy: false }), "years on, by the clock").not.toBe(
			plain,
		);
	});

	it("goes after what the frame says of a page and of a run under way", () => {
		const said = steerText({ ...kept, page: true }, { ...idle, busy: true });
		expect(said).toContain(
			`in their name, which waits on a line of theirs from the launcher or this window while this session works${KEPT}: answer first, in a line or two, then do what is asked, or carry on if nothing is.]`,
		);
	});

	it("goes before what the frame says of an asking that gave way", () => {
		const said = steerText(kept, idle, {
			to: { asking: "other", kind: "question", was: "Merge it?" },
			asks: "Ship it?",
		});
		expect(said).toContain(
			`[Joel is asking from outside this window${KEPT}, in a line written to an earlier ask of yours: "Merge it?".`,
		);
	});

	it("says nothing of it over words that are not the person's", () => {
		const others: Steer[] = [
			{ ...kept, from: "machine" },
			{ ...kept, from: "ABC123" },
			{ ...kept, unvouched: "no node vouched for it" },
		];
		for (const one of others) {
			expect(steerText(one, idle), one.from).not.toContain("having given");
		}
	});
});

describe("whose a kept answer's line is", () => {
	const lines = [
		steerText(kept, idle),
		steerText({ ...kept, want: `question@${AGAIN}` }, idle),
		steerText(kept, { ...idle, busy: true }),
	];

	it("is the person's to everything that reads who wrote a line", () => {
		expect(isPersonsTalk(kept), "their talk, as the steer says it").toBe(true);
		for (const line of lines) {
			expect(isOthersSteerText(line), "nobody else's steer").toBe(false);
			expect(isProgramsLineAsPerson(line), "no program's line").toBe(false);
			expect(isPageLine(line), "no page's line").toBe(false);
			expect(isAutomatedText(line), "no automated turn").toBe(false);
			expect(isPersonText(line), "a person's text").toBe(true);
			expect(ownLineOf(line, []), "a line from outside the window").toEqual({
				how: "outside",
				words: line,
			});
			expect(theirWordsIn(line), "their words alone").toBe(WORDS);
			expect(framedWords(line), "as the ask sensor reads it back").toBe(WORDS);
		}
	});

	it("is a page's where a page said it, and a program's under its header", () => {
		const pages = steerText({ ...kept, page: true }, idle);
		expect(isPageLine(pages), "a page's line still reads as one").toBe(true);
		const programs = steerText(
			{ ...kept, text: "[Automated message, no human input: a sweep.] hi" },
			idle,
		);
		expect(isProgramsLineAsPerson(programs), "a program's line").toBe(true);
		expect(isOthersSteerText(programs), "and so not the person's").toBe(true);
	});
});

describe("a kept answer its want is given", () => {
	afterEach(() => forgetWants());

	it("is still their answer where its ask began at another second", () => {
		const at = new Date(AGAIN);
		const want = `question@${at.toISOString()}`;
		const lines: [string, unknown][] = [];
		const lower = withSession("s1", () =>
			sessionWants().raise("question", "Merge it?", at, LINE_ASK),
		);
		const told: string[] = [];
		const taken = answerSteered(
			{ ...kept, text: "", act: "answer", want, given: { other: WORDS } },
			"s1",
			(text) => told.push(text),
			(words, to) => lines.push([words, to]),
		);
		lower();
		expect(taken, "an answer of theirs is refused for no moved since").toBe(
			true,
		);
		expect(told, "and nothing says it was lost").toEqual([]);
		expect(lines, "handed on as written to the ask that stands").toEqual([
			[WORDS, undefined],
		]);
	});
});

describe("a kept pick a want took", () => {
	/** What `keptPickTold` hands a session, for `steer` reaching it at REACHED. */
	const told = (steer: Steer, taken = true) => {
		const sent: [{ content: string }, object | undefined][] = [];
		const pi = {
			sendMessage: (message: { content: string }, how?: object) => {
				sent.push([message, how]);
			},
		};
		keptPickTold({ pi }, steer, taken, REACHED);
		return sent;
	};
	const pick: Steer = {
		...kept,
		text: "",
		act: "answer",
		given: { value: "yes" },
	};

	it("tells the session when it was given, starting no turn", () => {
		const [[message, how] = [], ...more] = told(pick);
		expect(more, "said once").toEqual([]);
		expect(how, "it begins no turn of its own").toEqual({ triggerTurn: false });
		expect(message?.content).toBe(
			"[Automated message, no human input: said by the harness of an answer of the person's it handed on, not typed by them now.] What this session asked the person was answered just now by an answer they gave at 2026-11-12T06:57:56Z, 1 minute 37 seconds before it reached this session at 2026-11-12T06:59:33Z, to the ask it has made since 2026-11-12T06:40:02Z. It is their word of that second, for what the ask showed them then: weigh what it lets through as any yes of that age, and stop where what it acts on has moved since.",
		);
		expect(isPersonText(message?.content ?? ""), "no line of theirs").toBe(
			false,
		);
	});

	it("says nothing of one not taken, not kept or handed at once", () => {
		expect(told(pick, false), "taken by nothing").toEqual([]);
		expect(told({ ...pick, kept: undefined }), "no second named").toEqual([]);
		const early = { ...pick, kept: { given: "2026-11-12T06:59:30.000Z" } };
		expect(told(early), "handed within ten seconds").toEqual([]);
	});

	it("says nothing a second time where the take's own line said it", () => {
		vi.useFakeTimers({ toFake: ["Date"], now: REACHED });
		const ctx = {
			ui: { notify: () => {} },
			sessionManager: { getSessionId: () => "s1" },
		} as unknown as ExtensionContext;
		onTestFinished(() => {
			vi.useRealTimers();
			forgetWanted(ctx);
			rmSync(keptRowsDir(), { recursive: true, force: true });
		});
		const heard = hearWants();
		const sent: string[] = [];
		const pi = {
			events: createEventBus(),
			sendMessage: (message: { content: string }) => {
				sent.push(message.content);
			},
		} as unknown as ExtensionAPI;
		// A row held for their word, in a session whose load tells a pick.
		heldRowsThrough(pi)(ctx);
		noteWanted(ctx, "merge:a#1", "merging a#1", Date.parse(SINCE), {
			yes: "Merge a#1",
			typed: false,
		});
		const row = standingWant(heard);
		const yes = row.ask?.choices.find((one) => one.label === "Merge a#1");
		const steer: Steer = {
			...pick,
			want: wantId(row.kind, row.since),
			given: { value: yes?.value ?? "" },
			...(row.ask?.raised === undefined ? {} : { raised: row.ask.raised }),
		};

		const taken = answerSteered(steer, "s1", () => {});
		keptPickTold({ pi, ctx }, steer, taken, REACHED);

		expect(taken, "the row took their yes").toBe(true);
		expect(sent, "told once, in the line that starts the act").toEqual([
			'The person answered the row "Held for your word: merging a#1" with "Merge a#1": that is their word for merging a#1 and for nothing else, so do it now, by the same call as before. What this session asked the person was answered just now by an answer they gave at 2026-11-12T06:57:56Z, 1 minute 37 seconds before it reached this session at 2026-11-12T06:59:33Z, to the ask it has made since 2026-11-12T06:40:02Z. It is their word of that second, for what the ask showed them then: weigh what it lets through as any yes of that age, and stop where what it acts on has moved since.',
		]);
	});
});
