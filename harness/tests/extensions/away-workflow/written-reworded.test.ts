/**
 * A question its person wrote a line to, asked again in other words
 * by the reply to that line. On 17 December 2026 a session's question
 * rang, its person typed a line asking it back, and its reply ended
 * on the same ask reworded: a second row rose and rang for nothing.
 * So the same ask in other words, after a run that changed nothing,
 * was kept as the question it was, in place and with no bell, as one
 * said again on its very line was. A run that changed something, or
 * another ask, is a new ask and rings once: a new choice left unrung
 * costs more than a bell for nothing (VV0WMB's ruling, 17 December
 * 2026).
 *
 * From 18 December 2026 their line reads as their answer from the
 * second it comes, so an ask kept in place came back as waiting on
 * them with nothing said. Each is now asked again: over as of their
 * line and raised anew, once, saying when it first stood, and its
 * log says it was the same ask in other words.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Ran } from "../../../extensions/away-workflow/here.ts";
import { readKept } from "../../../lib/internal/session/kept-wants.ts";
import { askingIn } from "./support/asking.ts";

const ASK =
	"Needs you: whether I override the review bot's check in your name on the conductor and program layers, so the four layers merge as soon as the checks are green.";
const REWORDED =
	"Needs you: whether I override the review bot's check in your name on the conductor and program layers. If yes, the four layers merge as soon as the checks are green.";
/** The ask narrowed by what their line said: its opening and most of its words kept. */
const NARROWED =
	"Needs you: whether I override the review bot's check in your name on the conductor and program layers, or on the conductor layer alone as you said.";
const OTHER = "Needs you: which region should the new store open in first?";
/** The line of an ask, as a session's wants keep it. */
const lineOf = (ask: string) => ask.slice("Needs you: ".length);
/** A reply to their line that ends on `ask`. */
const reply = (ask: string) => `You asked what I meant; here it is.\n\n${ask}`;
/** A run that ended on `ask` having made `changes` calls that change something. */
const ran = (ask: string, changes: number | undefined): Ran => ({
	lastText: reply(ask),
	aborted: false,
	...(changes === undefined ? {} : { changes }),
});

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "written-reworded-"));
	vi.useFakeTimers({ now: Date.parse("2026-12-17T09:00:00.000Z") });
});
afterEach(() => {
	vi.useRealTimers();
	rmSync(dir, { recursive: true, force: true });
});

/** A session whose question `ASK` stands and has a line of theirs written to it. */
function writtenTo() {
	const session = askingIn(dir, "sess-reworded");
	session.ends(ASK);
	const first = session.question();
	session.here.wrote(Date.now() + 1_000);
	// The run their line began takes a minute.
	vi.advanceTimersByTime(60_000);
	return { ...session, first };
}

describe("the same ask in other words, after a line of theirs and a run that changed nothing", () => {
	it("is the question asked again: over as of their line, raised anew saying when it first stood, its words the new ones", () => {
		const { ends, ended, question, marked, first, wants } = writtenTo();

		ends(ran(REWORDED, 0));

		expect(ended("question"), "the one they wrote to ended").toBe(true);
		expect(marked(), "the mark went with it").toBe(false);
		expect(question()?.since, "begun as the reply ended").toBe(
			new Date().toISOString(),
		);
		expect(question()?.firstSince, "it says it asks again").toBe(first?.since);
		expect(question()?.ask?.raised, "under a count of its own").not.toBe(
			first?.ask?.raised,
		);
		expect(wants.standing("question")?.said).toBe(lineOf(REWORDED));
	});

	it("is kept so in its file, with the parts the reply says under its mark", () => {
		const { ends, first } = writtenTo();
		const run = ran(`${REWORDED}\nHolds up: the four layers.`, 0);

		ends(run);

		const kept = readKept("sess-reworded", dir);
		expect(kept).toEqual([
			expect.objectContaining({
				said: lineOf(REWORDED),
				since: new Date().toISOString(),
				firstSince: first?.since,
				parts: { holdsUp: "the four layers." },
			}),
		]);
		expect(kept?.[0], "the mark is off").not.toHaveProperty("writtenTo");
	});

	// What the ruling takes as its cost: the ask their line narrowed
	// opens as the ask did, and is said to ask again. Its log line,
	// with both lines whole, is how such a one is found.
	it("asks again an ask their line narrowed too, and its log line says both lines", () => {
		const { ends, question, first, logged } = writtenTo();

		ends(ran(NARROWED, 0));

		expect(question()?.firstSince).toBe(first?.since);
		expect(logged[0]).toMatchObject({
			reworded: true,
			asked: lineOf(ASK),
			askedAs: lineOf(NARROWED),
		});
	});

	it("writes to its log that the reply asked it again, reworded, with the line it stood on and the line it is asked on", () => {
		const { ends, logged } = writtenTo();

		ends(ran(REWORDED, 0));

		expect(logged, "and then the ask raised anew").toHaveLength(2);
		expect(logged[1]).toMatchObject({
			asked: lineOf(REWORDED),
			taken: { said: lineOf(ASK), by: "word" },
		});
		expect(logged[0]).toMatchObject({
			asked: lineOf(ASK),
			askedAs: lineOf(REWORDED),
			reworded: true,
			cause: "reply",
		});
		expect(logged[0]?.kept, "asked again").toEqual(expect.any(String));
		expect(logged[0]?.over, "not over").toBeUndefined();
	});

	it("is no first ask to be sent back and weighed", () => {
		const { here } = writtenTo();

		expect(here.asksAnew(ran(REWORDED, 0))).toBeUndefined();
	});
});

describe("the same ask in other words, after a line of theirs and a run that may have changed something", () => {
	it.each([
		["made a call that changes something", 1],
		["is not known to have changed nothing", undefined],
	])("is a new ask, which rings, where the run %s", (_how, changes) => {
		const { ends, ended, logged, here } = writtenTo();
		const run = ran(REWORDED, changes);

		expect(here.asksAnew(run), "a first ask").toBe(lineOf(REWORDED));
		ends(run);

		expect(ended("question"), "the one they wrote to ended").toBe(true);
		expect(logged.at(0)).toMatchObject({ cause: "other ask" });
		expect(logged.at(0)?.over, "over, not kept").toEqual(expect.any(String));
	});

	it("is a new ask though the reply that says it changed nothing, where a run before it since their line did", () => {
		const { ends, ended, here } = writtenTo();
		// Sent back to be weighed, the ask is said again by a run of words alone.
		here.asksAnew(ran(REWORDED, 2));

		ends(ran(REWORDED, 0));

		expect(ended("question"), "the one they wrote to ended").toBe(true);
	});

	it("is a new ask though a second line of theirs came since, while the first still marked it", () => {
		const { ends, ended, here } = writtenTo();
		here.ran(ran(REWORDED, 1));
		here.wrote(Date.now() + 2_000);

		ends(ran(REWORDED, 0));

		expect(ended("question"), "the one they wrote to ended").toBe(true);
	});

	it("is a new ask in a session loaded anew with the mark on, which knows of no run before", () => {
		writtenTo();
		const loaded = askingIn(dir, "sess-reworded");
		loaded.here.restore();
		loaded.wants.written(new Date());
		expect(loaded.marked(), "the question is marked").toBe(true);

		loaded.ends(ran(REWORDED, 0));

		expect(loaded.ended("question"), "the one they wrote to ended").toBe(true);
	});

	it("is the same ask again once a later line of theirs starts a run that changes nothing", () => {
		const { ends, logged, here, marked } = writtenTo();
		ends(ran(ASK, 3));
		here.wrote(Date.now() + 2_000);
		expect(marked(), "their second line marks it").toBe(true);
		vi.advanceTimersByTime(60_000);

		ends(ran(REWORDED, 0));

		expect(logged.at(-2)).toMatchObject({ cause: "reply", reworded: true });
		expect(marked(), "the mark went with the one they wrote to").toBe(false);
	});
});

describe("a reply to their line that ends on another ask, or on the very line", () => {
	it("is a new ask however little the run did, where it asks something else", () => {
		const { ends, ended, logged } = writtenTo();

		ends(ran(OTHER, 0));

		expect(ended("question"), "the one they wrote to ended").toBe(true);
		expect(logged.at(0)).toMatchObject({ cause: "other ask" });
	});

	it("asks the ask again on its very line whatever the run did, and says nothing of rewording", () => {
		const { ends, question, first, logged } = writtenTo();

		ends(ran(ASK, 4));

		expect(question()?.firstSince).toBe(first?.since);
		expect(logged).toHaveLength(2);
		expect(logged[0]).toMatchObject({ cause: "reply" });
		expect(logged[0]).not.toHaveProperty("reworded");
	});
});
