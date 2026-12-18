/**
 * A line the person writes to a session that rests blocked ends no
 * block: it stands, marked as written to, and the reply to that
 * line settles it.
 *
 * Their line used to end a `Blocked:` at once. A run that was then
 * stopped, that ended with no words, or that ended with its process
 * put nothing back: their answer was spent, the session had taken
 * nothing of it, and the ask was gone from their list. Then such a
 * run took the mark off in place, and so did a reply that rested on
 * the same line: the block they had answered read as waiting on them
 * again with nothing said. So only a reply settles the mark, and one
 * that rests on the same line again ends the block as of their line
 * and raises it anew, once, saying when it first stood.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { readKept } from "../../../../lib/internal/session/kept-wants.ts";
import { forgetWants } from "../../../../lib/internal/session/wants.ts";
import { wantFrom } from "../../../../lib/mesh/want.ts";
import { askingIn } from "../support/asking.ts";

const T0 = Date.parse("2026-03-02T10:00:00.000Z");
const MINUTE = 60_000;
const SESSION = "sess-blocked";

const BLOCK = "Blocked: on the key only you hold.";
const WHOLE = `The deploy is staged on both machines.\n\n${BLOCK}`;
const ASK = "Needs you: enforce the switch now, or not yet?";

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "written-to-block-"));
	vi.useFakeTimers({ now: T0 });
});
afterEach(() => {
	vi.useRealTimers();
	rmSync(dir, { recursive: true, force: true });
	forgetWants();
});

/** A session that rests blocked, as its wants say the block. */
function blocked() {
	const rig = askingIn(dir, SESSION);
	const of = (kind: string) => rig.said.filter((want) => want.kind === kind);
	return {
		...rig,
		/** The block as its wants last said it. */
		block: () => of("blocked").at(-1),
		/** How often the block was said. */
		blocks: () => of("blocked").length,
		/** `minutes` go by. */
		later: (minutes: number) => vi.advanceTimersByTime(minutes * MINUTE),
		/** Their line arrives, written now. */
		writes: () => rig.here.wrote(Date.now()),
		/** The run their line started is stopped. */
		stops: () => rig.here.passed(),
		/** A run their absence judges ends on `text`. */
		awayEnds: (text: string) =>
			rig.here.passed(undefined, { aborted: false, lastText: text }),
		/** What the session's file holds of the block. */
		onDisk: () =>
			readKept(SESSION, dir)?.find((kept) => kept.kind === "blocked"),
	};
}

describe("a line of theirs to a session that rests blocked", () => {
	it("marks the block as written to, and leaves it the want it was", () => {
		const { block, ended, later, ends, writes, onDisk } = blocked();
		ends(WHOLE);
		const before = block();
		later(7);

		const wrote = writes();

		const came = new Date(T0 + 7 * MINUTE).toISOString();
		expect(wrote, "the kinds their words were written to").toContain("blocked");
		expect(ended("blocked"), "their line closes no block").toBe(false);
		expect(block()).toEqual({ ...before, writtenTo: came });
		expect(onDisk()?.writtenTo, "kept, so a reload knows it").toBe(came);
	});

	it("crosses in the session's presence with its mark, on a block as on a question", () => {
		const since = new Date(T0).toISOString();
		const came = new Date(T0 + MINUTE).toISOString();
		const want = { kind: "blocked", said: BLOCK, since, writtenTo: came };

		expect(wantFrom(want)?.writtenTo).toBe(came);
		expect(
			wantFrom({ ...want, kind: "approval" }),
			"no other kind stands through a line",
		).not.toHaveProperty("writtenTo");
	});

	it("marks nothing for words written before the block stood", () => {
		const { block, blocks, here, later, ends } = blocked();
		later(5);
		ends(WHOLE);
		const before = block();

		const wrote = here.wrote(Date.now() - MINUTE);

		expect(wrote).not.toContain("blocked");
		expect(blocks()).toBe(1);
		expect(block()).toEqual(before);
	});

	it("marks a question that stands beside it too, each the want it was", () => {
		const { block, question, ended, later, ends, writes } = blocked();
		ends(ASK);
		ends(WHOLE);
		later(2);

		writes();

		expect(
			ended("blocked") || ended("question"),
			"their line closes neither",
		).toBe(false);
		expect(block()).toHaveProperty("writtenTo");
		expect(question()).toHaveProperty("writtenTo");
	});
});

describe("a line written to a block whose run takes nothing of it", () => {
	it("leaves the block marked when that run is stopped, and its log says the run had no reply", () => {
		const rig = blocked();
		const { block, blocks, ended, logged, unreplied, later, ends, writes } =
			rig;
		const { stops, onDisk } = rig;
		ends(WHOLE);
		later(3);
		writes();
		const marked = block();
		later(1);

		stops();

		expect(ended("blocked"), "never off their list").toBe(false);
		expect(blocks(), "and nothing said of it").toBe(2);
		expect(block()).toEqual(marked);
		expect(onDisk()?.writtenTo).toBe(new Date(T0 + 3 * MINUTE).toISOString());
		expect(logged, "no ask was asked again").toEqual([]);
		expect(unreplied).toEqual([
			{
				kind: "blocked",
				asked: "on the key only you hold.",
				since: new Date(T0).toISOString(),
				at: new Date(T0 + 3 * MINUTE).toISOString(),
				ended: new Date(T0 + 4 * MINUTE).toISOString(),
				cause: "stopped",
			},
		]);
	});

	it("leaves the block marked when that run ends with no words", () => {
		const { block, ended, later, ends, writes } = blocked();
		ends(WHOLE);
		later(3);
		writes();
		const marked = block();

		ends("");

		expect(ended("blocked"), "a run with no words ends no block").toBe(false);
		expect(block()).toEqual(marked);
	});

	it("leaves the block marked when that run ends with its process", () => {
		const first = blocked();
		first.ends(WHOLE);
		first.later(3);
		first.writes();
		const marked = first.block();

		// A new process, its wants read from the session's file.
		const again = blocked();
		again.here.restore();

		expect(again.block()).toEqual(marked);
		expect(again.onDisk()).toHaveProperty("writtenTo");
		expect(again.unreplied.map((one) => one.cause)).toEqual(["start"]);
	});

	it("leaves a question beside it marked too", () => {
		const { block, question, ended, later, ends, writes, stops } = blocked();
		ends(ASK);
		ends(WHOLE);
		later(2);
		writes();
		const marked = { block: block(), question: question() };

		stops();

		expect(
			ended("blocked") || ended("question"),
			"a stopped run ends neither",
		).toBe(false);
		expect({ block: block(), question: question() }).toEqual(marked);
	});
});

describe("the reply to a line written to a block", () => {
	it("ends it as of their line and raises it anew, once, where it ends on that very line", () => {
		const { block, blocks, logged, later, ends, writes, onDisk } = blocked();
		ends(WHOLE);
		const before = block();
		later(3);
		writes();
		later(2);

		ends(`I tried the old key, which is refused.\n\n${BLOCK}`);
		ends(`A peer wrote.\n\n${BLOCK}`);

		const again = new Date(T0 + 5 * MINUTE).toISOString();
		const first = new Date(T0).toISOString();
		expect(blocks(), "said, marked, ended and said anew, once").toBe(4);
		expect(block()).toMatchObject({
			said: before?.said,
			since: again,
			firstSince: first,
		});
		expect(
			block(),
			"the mark went with the one they wrote to",
		).not.toHaveProperty("writtenTo");
		expect(onDisk(), "kept so through a start").toMatchObject({
			since: again,
			firstSince: first,
		});
		expect(logged).toEqual([
			{
				asked: "on the key only you hold.",
				taken: {
					said: "on the key only you hold.",
					since: first,
					at: new Date(T0 + 3 * MINUTE).toISOString(),
					by: "word",
				},
				kept: again,
				cause: "reply",
				kind: "blocked",
			},
		]);
	});

	it("ends it as of their line where it rests on another, which rises anew", () => {
		const { block, said, later, ends, writes } = blocked();
		ends(WHOLE);
		const before = block();
		later(3);
		writes();
		later(2);

		ends("Blocked: on the second key, which only you hold too.");

		const blocks = said.filter((want) => want.kind === "blocked");
		expect(
			blocks.map((want) => want.said),
			"the one they wrote to ended, then the new one said",
		).toEqual([
			before?.said,
			before?.said,
			null,
			"on the second key, which only you hold too.",
		]);
		expect(block()).toHaveProperty(
			"since",
			new Date(T0 + 5 * MINUTE).toISOString(),
		);
	});

	it.each([
		["here", true],
		["by their absence", false],
	])(
		"raises it anew, and ends a question marked beside it, as of their line, judged %s",
		(_how, judged) => {
			const { block, blocks, ended, here, later, ends, writes, awayEnds } =
				blocked();
			ends(ASK);
			ends(WHOLE);
			later(3);
			writes();
			later(2);
			const reply = `Still refused.\n\n${BLOCK}`;

			if (judged) ends(reply);
			else here.restedBlocked(reply, awayEnds(reply));

			expect(ended("question"), "their line answered it too").toBe(true);
			expect(block()).toMatchObject({
				since: new Date(T0 + 5 * MINUTE).toISOString(),
				firstSince: new Date(T0).toISOString(),
			});
			expect(blocks()).toBe(4);
		},
	);

	it("stands, marked, where their absence judges a run stopped after an earlier reply", () => {
		const { block, question, ended, here, later, ends, writes } = blocked();
		ends(ASK);
		ends(WHOLE);
		later(3);
		writes();
		const before = block();
		const asked = question();
		later(1);

		// The run ended on a reply, went on, and was stopped before it
		// wrote another: its last words are that earlier reply's.
		here.passed(undefined, { aborted: false, lastText: "Looking." }, true);

		expect(ended("blocked"), "a stopped run ends no block").toBe(false);
		expect(ended("question"), "nor a question").toBe(false);
		expect(block()).toEqual(before);
		expect(question()).toEqual(asked);
	});

	it("ends it where the reply ends unmarked, on an ask or on nothing left", () => {
		for (const reply of ["The key worked.", ASK, "Done: deployed."]) {
			forgetWants();
			const { block, later, ends, writes } = blocked();
			ends(WHOLE);
			later(1);
			writes();

			ends(reply);

			expect(block(), reply).toEqual({ kind: "blocked", said: null });
		}
	});

	it("rises anew where a `Blocked:` that names nothing follows one that named nothing", () => {
		const { block, ended, later, ends, writes } = blocked();
		ends("Blocked:");
		const before = block();
		later(1);
		writes();
		later(1);

		ends("Blocked:");

		expect(ended("blocked"), "nothing tells two of those apart").toBe(true);
		expect(block()?.said).toBe(before?.said);
		expect(block()).toHaveProperty(
			"since",
			new Date(T0 + 2 * MINUTE).toISOString(),
		);
	});
});

describe("the reply to a line written to a block, in a run their absence judges", () => {
	it("raises it anew, once, where it rests on that very line", () => {
		const { block, blocks, here, later, ends, writes, awayEnds } = blocked();
		ends(WHOLE);
		const before = block();
		later(3);
		writes();
		later(1);
		const reply = `The old key is refused.\n\n${BLOCK}`;

		const answers = awayEnds(reply);
		here.restedBlocked(reply, answers);

		expect(block()).toMatchObject({
			said: before?.said,
			since: new Date(T0 + 4 * MINUTE).toISOString(),
			firstSince: new Date(T0).toISOString(),
		});
		expect(blocks(), "said, marked, ended and said anew").toBe(4);
	});

	it("ends it as of their line where the run rests on another", () => {
		const { block, ended, here, later, ends, writes, awayEnds } = blocked();
		ends(WHOLE);
		later(3);
		writes();
		const reply = "Blocked: on the second key.";

		const answers = awayEnds(reply);
		here.restedBlocked(reply, answers);

		expect(ended("blocked"), "another line ends the kept row").toBe(true);
		expect(block()?.said).toBe("on the second key.");
	});

	it("says a block again that a later run rests on, once the kept one is over", () => {
		const { block, here, later, ends, writes, awayEnds } = blocked();
		ends(WHOLE);
		later(1);
		writes();
		const kept = `Still refused.\n\n${BLOCK}`;
		here.restedBlocked(kept, awayEnds(kept));
		later(1);
		writes();
		awayEnds("The key worked.");
		later(1);

		here.restedBlocked(WHOLE, awayEnds(WHOLE));

		expect(block()?.said, "said anew, not taken for the one kept").toBe(
			"on the key only you hold.",
		);
	});
});
