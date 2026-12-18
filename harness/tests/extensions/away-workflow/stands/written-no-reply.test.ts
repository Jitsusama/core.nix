/**
 * A line the person wrote to a session's ask stands as its answer
 * until a reply settles it: a run that ends with no reply, stopped,
 * wordless or cut by its session starting again, changes nothing,
 * and the next reply settles the ask whoever began that run.
 *
 * On 18 December 2026 a compaction stopped the run a line of Joel's
 * had begun and carried it on after. The mark of his line came off at
 * that stop, in place, so the ask he had answered was counted as
 * waiting on him again, with no bell, while its session worked on
 * what he had said; the reply that run then ended on settled nothing.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { hereWants } from "../../../../extensions/away-workflow/here.ts";
import { forgetWants } from "../../../../lib/internal/session/wants.ts";
import {
	ASK,
	LINE,
	MINUTE,
	T0,
	WHOLE,
	writtenSession,
} from "../support/written.ts";

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "written-no-reply-"));
	vi.useFakeTimers({ now: T0 });
});
afterEach(() => {
	vi.useRealTimers();
	rmSync(dir, { recursive: true, force: true });
	forgetWants();
});

/** A session that asks, its wants kept in this case's folder. */
const session = () => writtenSession(dir);

describe("a line written to an ask whose run no reply ends", () => {
	// The fault of 18 December 2026: a compaction stops the run under
	// way and carries it on after, and the mark came off at that stop,
	// in place: the ask he had answered was counted as waiting again
	// with no bell while its session worked on what he had said.
	it("leaves the ask marked, answered as of their line, where the run was stopped", () => {
		const { heard, question, ended, later, ends, writes, stops, onDisk } =
			session();
		ends(WHOLE);
		later(1);
		writes();
		const marked = question();

		stops();

		expect(ended(), "a stopped run ends no ask").toBe(false);
		expect(heard, "and says nothing of it").toHaveLength(2);
		expect(question()).toEqual(marked);
		expect(onDisk()?.[0]?.writtenTo).toBe(marked.writtenTo);
	});

	it("leaves it so where the run ended with no words", () => {
		const { heard, question, later, ends, writes } = session();
		ends(WHOLE);
		later(1);
		writes();
		const marked = question();

		ends("");

		expect(heard).toHaveLength(2);
		expect(question()).toEqual(marked);
	});

	it("leaves it so where a run their absence judges was stopped", () => {
		const { question, later, ends, writes, wants } = session();
		ends(WHOLE);
		later(1);
		writes();
		const marked = question();

		hereWants(wants(), () => true).passed(undefined, {
			aborted: true,
			lastText: "Enforcing on the fir",
		});

		expect(question()).toEqual(marked);
	});

	it("has the next reply settle it, whoever began that run: asked again where it ends on the ask", () => {
		const { question, later, ends, writes, stops } = session();
		ends(WHOLE);
		const before = question();
		later(1);
		writes();
		stops();
		later(9);

		ends(`A peer wrote.\n\n${WHOLE}`);

		expect(question()).toMatchObject({
			since: new Date(T0 + 10 * MINUTE).toISOString(),
			firstSince: before.since,
		});
		expect(question().writtenTo).toBeUndefined();
	});

	it("has the next reply settle it: over where it ends on none", () => {
		const { heard, later, ends, writes, stops } = session();
		ends(WHOLE);
		later(1);
		writes();
		stops();

		ends("Enforced on both machines, as you said.");

		expect(heard.at(-1)).toEqual({ kind: "question", said: null });
	});

	// Counted by cause, to see whether any answer of theirs is left
	// with a session that never replies to it.
	it("writes each to its log under a name of its own, with how the run ended", () => {
		const { logged, unreplied, later, ends, writes, stops, starts } = session();
		ends(WHOLE);
		later(1);
		writes();
		later(1);
		stops();
		later(2);
		ends("");
		later(2);
		starts();

		const at = (minutes: number) =>
			new Date(T0 + minutes * MINUTE).toISOString();
		expect(
			unreplied.map((one) => [one.at, one.ended, one.cause]),
			"their line, the run's end and how it ended",
		).toEqual([
			[at(1), at(2), "stopped"],
			[at(1), at(4), "no words"],
			[at(1), at(6), "start"],
		]);
		expect(
			unreplied.every(
				(one) =>
					one.kind === "question" && one.asked === LINE && one.since === at(0),
			),
			"each names the ask and its start",
		).toBe(true);
		expect(logged, "none is an ask asked again").toEqual([]);
	});
});

// While they are away a reply is judged by their absence, and where
// nobody reads a session by nothing: their words from the launcher
// still reach it, and its reply settles the ask by the same rule.
describe("the reply to a line written to an ask, in a run not judged with them here", () => {
	it("asks the ask again where it ends on it, and says so in its log", () => {
		const { logged, question, ended, later, ends, writes, awayEnds } =
			session();
		ends(WHOLE);
		const before = question();
		later(1);
		writes();
		later(1);

		awayEnds(`Here is where we are.\n\n${WHOLE}`);

		expect(ended(), "over as of their line").toBe(true);
		expect(question()).toMatchObject({
			said: before.said,
			since: new Date(T0 + 2 * MINUTE).toISOString(),
			firstSince: before.since,
		});
		expect(question().writtenTo).toBeUndefined();
		expect(logged.map((one) => one.cause)).toEqual(["reply", undefined]);
	});

	it("asks it again so in a session nobody reads, where nothing else says an ask", () => {
		const { question, later, ends, writes, unreadEnds } = session();
		ends(WHOLE);
		const before = question();
		later(1);
		writes();
		later(1);

		unreadEnds(`${ASK}\nHolds up: the release notes.`);

		expect(question()).toMatchObject({
			since: new Date(T0 + 2 * MINUTE).toISOString(),
			firstSince: before.since,
			parts: { holdsUp: "the release notes." },
		});
	});

	it("ends the ask where it ends on none, and writes no line of an ask kept", () => {
		const { logged, heard, later, ends, writes, awayEnds } = session();
		ends(WHOLE);
		later(1);
		writes();

		awayEnds("Enforced on both machines, as you said.");

		expect(heard.at(-1)).toEqual({ kind: "question", said: null });
		expect(logged.map((one) => [one.kept, one.cause])).toEqual([
			[undefined, "unmarked"],
		]);
	});

	it("ends the ask where it rests blocked, which is then said", () => {
		const { logged, heard, later, ends, writes, awayEnds, rests } = session();
		ends(WHOLE);
		later(1);
		writes();

		awayEnds("Blocked: on the key only you hold.");
		rests("Blocked: on the key only you hold.");

		expect(heard).toContainEqual({ kind: "question", said: null });
		expect(heard.at(-1)).toMatchObject({ kind: "blocked" });
		expect(logged.map((one) => [one.kept, one.cause])).toEqual([
			[undefined, "blocked"],
		]);
	});

	it("leaves an ask nobody wrote to standing, whatever such a run ends on", () => {
		const { ended, ends, awayEnds, rests } = session();
		ends(WHOLE);

		awayEnds("Blocked: on the key only you hold.");
		rests("Blocked: on the key only you hold.");
		awayEnds("Carried on with the plan.");

		expect(ended(), "nobody wrote to it").toBe(false);
	});

	it("settles it so in a session nobody reads", () => {
		const { heard, later, ends, writes, unreadEnds } = session();
		ends(WHOLE);
		later(1);
		writes();

		unreadEnds("Enforced on both machines, as you said.");

		expect(heard.at(-1)).toEqual({ kind: "question", said: null });
	});
});

describe("a line written to an ask whose session starts again", () => {
	it("keeps the mark as the session starts again, in its file and as it is said", () => {
		const { heard, question, later, ends, writes, starts, onDisk } = session();
		ends(WHOLE);
		later(1);
		writes();
		const marked = question();

		starts();

		expect(heard).toHaveLength(1);
		// A new process raises it anew, so only its raising differs.
		expect(question()).toEqual({ ...marked, ask: question().ask });
		expect(onDisk()?.[0]?.writtenTo).toBe(marked.writtenTo);
	});

	it("keeps the mark through a reload in place, for the run under way to settle", () => {
		const { heard, question, later, ends, writes, reloads } = session();
		ends(WHOLE);
		const before = question();
		later(1);
		writes();
		const marked = question();

		reloads();
		expect(question(), "as it was said before the reload").toEqual(marked);
		ends(WHOLE);

		expect(heard, "asked again by the reply, as with no reload").toHaveLength(
			4,
		);
		expect(question().firstSince).toBe(before.since);
	});
});
