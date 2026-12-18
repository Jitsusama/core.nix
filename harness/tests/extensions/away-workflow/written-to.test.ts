/**
 * A line the person writes to a session that asks closes no ask of
 * its own: the question stands, marked as written to, which reads as
 * answered from that second, and only the reply to that line settles
 * it: over, or asked again once as a new want.
 *
 * On 16 December 2026 a question with two choices had stood on Joel's
 * list for an hour and three quarters when he opened its session and
 * typed «where are we at…». His line ended the ask: the row left his
 * list, the choice was still his to make, and nothing said so. Its
 * session asked again twenty-two minutes on, as a new ask, and rang.
 *
 * On 18 December 2026 an ask he had answered went back to waiting on
 * him in place, with no bell, as a compaction cut the run his answer
 * began; a reply that ended on the same ask did the same.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { writtenToText } from "../../../extensions/away-workflow/written-to.ts";
import {
	carriedWants,
	KEPT_FOR_MS,
	readKept,
	writeKept,
} from "../../../lib/internal/session/kept-wants.ts";
import {
	createWants,
	forgetWants,
	onWants,
	type WantEvent,
} from "../../../lib/internal/session/wants.ts";
import { wantFrom } from "../../../lib/mesh/want.ts";
import {
	ASK,
	LINE,
	MINUTE,
	type Standing,
	T0,
	WHOLE,
	writtenSession,
} from "./support/written.ts";

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "written-to-"));
	vi.useFakeTimers({ now: T0 });
});
afterEach(() => {
	vi.useRealTimers();
	rmSync(dir, { recursive: true, force: true });
	forgetWants();
});

/** A session that asks, its wants kept in this case's folder. */
const session = () => writtenSession(dir);

describe("what a session is told with a line of theirs", () => {
	it("is the ask that stands, each time a line of theirs comes for it", () => {
		const { told, later, ends, writes } = session();
		ends(WHOLE);
		later(5);
		writes();
		later(1);

		writes();

		expect(told).toEqual([LINE, LINE]);
	});

	it("is nothing where no ask of the session's stands", () => {
		const { told, ends, writes } = session();
		ends("Nine of ten are merged.");
		writes();
		ends("Blocked: on the key only you hold.");

		writes();

		expect(told, "a `Blocked:` is no ask to be told of").toEqual([]);
	});

	// Held letter for letter: what asks the ask again, what ends it, and
	// what another ask does. KP0L6A's words of 16 December 2026, but
	// for what ending on the same line now does.
	it("says the ask's line and how the reply asks it again, ends it or asks anew", () => {
		expect(writtenToText(LINE)).toBe(
			`Harness note: this line of the user's came while your ask to them stands: "${LINE}". From now their list says it answered, and your reply settles that. If their line does not answer it, end your reply on that same \`Needs you:\` line, word for word, with the lines under it: it is put to them once more, saying it asks again, and rings once. If their line answers it, end without that line, and the ask is over. A different \`Needs you:\` line is a new ask, which ends this one and rings.`,
		);
	});
});

describe("a line of theirs to a session that asks", () => {
	it("marks the question as written to, and leaves it the want it was", () => {
		const { heard, question, ended, later, ends, writes, onDisk } = session();
		ends(WHOLE);
		const before = question();
		later(102);

		const wrote = writes();

		expect(wrote, "the kinds their words were written to").toContain(
			"question",
		);
		expect(ended(), "their line closes no ask of the session's").toBe(false);
		expect(heard, "said once more, with the mark").toHaveLength(2);
		expect(question()).toEqual({
			...before,
			writtenTo: new Date(T0 + 102 * MINUTE).toISOString(),
		});
		expect(onDisk()?.[0]?.writtenTo, "kept, so a reload knows it").toBe(
			new Date(T0 + 102 * MINUTE).toISOString(),
		);
	});

	// What their machine showed from that second is counted against this.
	it("writes the mark to its log once, with the ask, its start and when their line came", () => {
		const { stamps, later, ends, writes } = session();
		ends(WHOLE);
		later(5);
		writes();
		later(1);

		writes();

		expect(stamps, "a second line marks nothing anew").toEqual([
			{
				kind: "question",
				asked: LINE,
				since: new Date(T0).toISOString(),
				at: new Date(T0 + 5 * MINUTE).toISOString(),
			},
		]);
	});

	it("writes the mark of a `Blocked:` to its log too", () => {
		const { stamps, later, ends, writes } = session();
		ends("Blocked: on the key only you hold.");
		later(3);

		writes();

		expect(stamps.map((one) => [one.kind, one.at])).toEqual([
			["blocked", new Date(T0 + 3 * MINUTE).toISOString()],
		]);
	});

	it("keeps the time of their first line through a second, and says nothing more", () => {
		const { heard, question, later, ends, writes } = session();
		ends(WHOLE);
		later(5);
		writes();
		const marked = question();
		later(1);

		writes();

		expect(heard).toHaveLength(2);
		expect(question()).toEqual(marked);
	});

	it("marks nothing for words written before the ask stood", () => {
		const { heard, question, later, ends, writes } = session();
		later(5);
		ends(WHOLE);

		const wrote = writes(1);

		expect(wrote).not.toContain("question");
		expect(heard).toHaveLength(1);
		expect(question().writtenTo).toBeUndefined();
	});

	it("marks a `Blocked:` too, which stands through their line as an ask does", () => {
		const { heard, later, ends, writes } = session();
		ends("Blocked: on the key only you hold.");
		later(3);

		const wrote = writes();

		expect(wrote).toContain("blocked");
		expect(heard.at(-1)).toMatchObject({
			kind: "blocked",
			writtenTo: new Date(T0 + 3 * MINUTE).toISOString(),
		});
	});

	it("marks neither an answer kept to be read nor a question a look asks", () => {
		const read = session();
		read.wants().sayAnswered("Answered you: both merged.", "Both merged.");
		expect(
			read.wants().written(new Date()),
			"an answer asks only to be read",
		).toBe(false);
		expect(
			read.wants().unreplied("no words"),
			"and has no mark a reply is owed for",
		).toBe(false);

		const looked = session();
		looked
			.wants()
			.sayByLook(LINE, WHOLE, { kind: "terminal", target: "sess-1" });
		expect(
			looked.wants().written(new Date()),
			"the look's row is the ask",
		).toBe(false);
	});
});

describe("the reply to a line written to an ask", () => {
	// The fault of 18 December 2026: said in place with the mark off,
	// the ask he had answered was counted as waiting again with no
	// bell. Their machine knows a want by its kind and start, so the
	// ask asked again is a want begun as the reply ended.
	it("ends the want as of their line and raises the ask anew, once, where it ends on that ask", () => {
		const { heard, question, later, ends, writes, onDisk } = session();
		ends(WHOLE);
		const before = question();
		later(102);
		writes();
		later(2);

		ends(`Here is where we are.\n\n${WHOLE}`);

		const again = new Date(T0 + 104 * MINUTE).toISOString();
		expect(
			heard.map((one) =>
				one.said === null ? "ended" : [one.since, one.writtenTo],
			),
			"raised, marked, ended, raised anew",
		).toEqual([
			[before.since, undefined],
			[before.since, new Date(T0 + 102 * MINUTE).toISOString()],
			"ended",
			[again, undefined],
		]);
		const after = question();
		expect(after.firstSince, "it says it asks again").toBe(before.since);
		expect(after.ask?.raised, "so it rings, once").not.toBe(before.ask?.raised);
		expect(onDisk()?.[0]).toMatchObject({
			since: again,
			firstSince: before.since,
		});
		expect(onDisk()?.[0]?.writtenTo).toBeUndefined();
	});

	it("says nothing more where later runs end on that ask with no line of theirs between", () => {
		const { heard, later, ends, writes } = session();
		ends(WHOLE);
		later(1);
		writes();
		ends(`Here is where we are.\n\n${WHOLE}`);
		const said = heard.length;
		later(3);

		ends(`A peer wrote.\n\n${WHOLE}`);
		ends(WHOLE);

		expect(heard, "asked again once").toHaveLength(said);
	});

	it("says it asks again however long the reply to their line took", () => {
		const { question, later, ends, writes } = session();
		ends(WHOLE);
		const before = question();
		later(1);
		writes();
		later(26 * 60);

		ends(WHOLE);

		expect(question().firstSince).toBe(before.since);
	});

	it("says the ask as the reply lays it out now, the line being the ask's name", () => {
		const { question, later, ends, writes } = session();
		ends(WHOLE);
		const before = question();
		later(1);
		writes();

		ends(`${ASK}\nHolds up: the next update and the release notes.`);

		expect(question()).toMatchObject({
			said: before.said,
			firstSince: before.since,
			parts: { holdsUp: "the next update and the release notes." },
		});
	});

	// A reply that says nothing is left for them takes the question
	// back as the session's own word, which asked again is quiet. One
	// they wrote to is over by their line, so asked again it rings.
	it("ends it as of their line where it says nothing is left for them, so asked again it is new", () => {
		const { question, ended, later, ends, writes, endsDone } = session();
		ends(WHOLE);
		const before = question();
		later(1);
		writes();
		later(1);
		endsDone("Done: enforced on both machines.");
		expect(ended(), "the ask they answered is over").toBe(true);
		later(5);

		ends(WHOLE);

		const after = question();
		expect(after.since, "begun anew").toBe(
			new Date(T0 + 7 * MINUTE).toISOString(),
		);
		expect(after.firstSince).toBe(before.since);
		expect(after.ask?.raised).not.toBe(before.ask?.raised);
	});

	it("writes to its log each time a reply asks the ask again: its start, their line and the reply's end", () => {
		const { logged, later, ends, writes } = session();
		ends(WHOLE);
		later(102);
		writes();
		later(2);

		ends(WHOLE);

		const taken = {
			said: LINE,
			since: new Date(T0).toISOString(),
			at: new Date(T0 + 102 * MINUTE).toISOString(),
			by: "word",
		};
		expect(logged, "how the reply left it, then the ask raised anew").toEqual([
			{
				asked: LINE,
				taken,
				kept: new Date(T0 + 104 * MINUTE).toISOString(),
				cause: "reply",
			},
			{ asked: LINE, taken },
		]);
	});

	it("writes no line where nobody wrote", () => {
		const { logged, ends, endsDone } = session();
		ends(WHOLE);
		ends(`A peer wrote.\n\n${WHOLE}`);

		endsDone("Done: enforced on both machines.");

		expect(logged).toEqual([]);
	});

	// Read by eye after a week, these say how many asks a reply ended
	// that their line had not in truth answered.
	it("writes one line each time a reply to their line ends unmarked and so ends the ask", () => {
		const { logged, later, ends, writes } = session();
		ends(WHOLE);
		later(102);
		writes();
		later(2);

		ends("Nine of ten are merged; the choice is still yours.");

		expect(logged).toEqual([
			{
				asked: LINE,
				taken: {
					said: LINE,
					since: new Date(T0).toISOString(),
					at: new Date(T0 + 102 * MINUTE).toISOString(),
					by: "word",
				},
				over: new Date(T0 + 104 * MINUTE).toISOString(),
				cause: "unmarked",
			},
		]);
	});

	it.each([
		["on another ask", "Needs you: which machine goes first?", "other ask"],
		["blocked", "Blocked: on the key only you hold.", "blocked"],
	])("says in that line what the reply ended on: %s", (_how, text, cause) => {
		const { logged, later, ends, writes } = session();
		ends(WHOLE);
		later(1);
		writes();

		ends(text);

		expect(logged.map((one) => [one.asked, one.cause])).toEqual([
			[LINE, cause],
		]);
	});

	it("says in that line that the reply left nothing for them", () => {
		const { logged, later, ends, writes, endsDone } = session();
		ends(WHOLE);
		later(1);
		writes();

		endsDone("Done: enforced on both machines, as you said.");

		expect(logged.map((one) => [one.asked, one.cause])).toEqual([
			[LINE, "nothing left"],
		]);
	});

	it("ends the ask where it ends with none", () => {
		const { heard, later, ends, writes, onDisk } = session();
		ends(WHOLE);
		later(1);
		writes();

		ends("Enforced on both machines, as you said.");

		expect(heard.at(-1)).toEqual({ kind: "question", said: null });
		expect(onDisk()).toEqual([]);
	});

	it("ends the ask where it rests on a `Blocked:`", () => {
		const { heard, later, ends, writes } = session();
		ends(WHOLE);
		later(1);
		writes();

		ends("Blocked: on the key only you hold.");

		expect(heard).toContainEqual({ kind: "question", said: null });
		expect(heard.at(-1)).toMatchObject({ kind: "blocked" });
	});

	it("ends it and raises another ask as new, which rings", () => {
		const { question, ended, later, ends, writes } = session();
		ends(WHOLE);
		const before = question();
		later(1);
		writes();
		later(1);

		ends("Needs you: which room carries the release?");

		expect(ended(), "the ask they wrote to is over").toBe(true);
		const after = question();
		expect(after.said).toBe("which room carries the release?");
		expect(after.since).toBe(new Date(T0 + 2 * MINUTE).toISOString());
		expect(after.ask?.raised).not.toBe(before.ask?.raised);
		expect(after.writtenTo, "the mark never outlives its want").toBeUndefined();
		expect(after.firstSince, "another ask never stood before").toBeUndefined();
	});

	it("raises a near rewording as new too, saying when the ask first stood", () => {
		const { question, ended, later, ends, writes } = session();
		ends(WHOLE);
		later(1);
		writes();
		later(1);

		ends("Needs you: enforce the switch now, or not yet, or after the update?");

		expect(ended(), "the ask they wrote to is over").toBe(true);
		const after = question();
		expect(after.since).toBe(new Date(T0 + 2 * MINUTE).toISOString());
		expect(after.firstSince).toBe(new Date(T0).toISOString());
		expect(after.writtenTo).toBeUndefined();
	});

	// A first ask is sent back once before it reaches them, and one
	// that stands is not (settle-first.ts).
	it("is no first ask where it ends on the ask they wrote to, and is one on another", () => {
		const { later, ends, writes, anew } = session();
		ends(WHOLE);
		const other = "Done that.\n\nNeeds you: which room carries the release?";
		expect(anew(other), "another ask, over it unwritten").toBe(
			"which room carries the release?",
		);
		later(1);
		writes();

		expect(anew(`Here is where we are.\n\n${WHOLE}`)).toBeUndefined();
		expect(anew(other)).toBe("which room carries the release?");
	});

	it("carries no mark onto an ask said over the one they wrote to", () => {
		const { question, later, ends, writes, wants, onDisk } = session();
		ends(WHOLE);
		later(1);
		writes();

		wants().say("question", "which room carries the release?");

		expect(question().said).toBe("which room carries the release?");
		expect(question().writtenTo).toBeUndefined();
		expect(onDisk()?.[0]?.writtenTo).toBeUndefined();
	});

	// Only an end takes the mark: nothing that says the ask again in
	// place, with no end between, gives it back as waiting on them.
	it.each(["question", "blocked"] as const)(
		"keeps the mark on a %s said again in place, whatever says it",
		(kind) => {
			const { heard, later, ends, writes, wants, onDisk } = session();
			const reply = kind === "question" ? WHOLE : `Blocked: ${LINE}`;
			ends(reply);
			later(1);
			writes();
			const at = new Date(T0 + MINUTE).toISOString();

			wants().say(kind, LINE, new Date(), `Said again.\n\n${reply}`);

			const last = heard.filter((one) => one.kind === kind).at(-1);
			expect(last).toMatchObject({ said: LINE, writtenTo: at });
			expect(onDisk()?.[0]?.writtenTo).toBe(at);
		},
	);

	it("says nothing anew for a run that ends on the ask with no line of theirs since, as before", () => {
		const { heard, ends } = session();
		ends(WHOLE);

		ends(WHOLE);

		expect(heard).toHaveLength(1);
	});
});

describe("the mark as it is kept and carried", () => {
	const since = new Date(T0).toISOString();
	const at = new Date(T0 + MINUTE).toISOString();

	it("is said on a want with the raising that says it, and goes when that is said with none", () => {
		const heard: WantEvent[] = [];
		const bus = createEventBus();
		onWants(bus, (want) => heard.push(want));
		const all = createWants(0);
		all.bind(bus);
		const now = new Date(T0);

		const lower = all.raise(
			"question",
			LINE,
			now,
			undefined,
			WHOLE,
			false,
			false,
			{
				writtenTo: at,
			},
		);
		all.resay?.(lower, LINE, WHOLE, { writtenTo: at });
		all.resay?.(lower, LINE, WHOLE);
		all.resay?.(lower, LINE, WHOLE);

		expect(
			heard.map((one) => (one as Standing).writtenTo),
			"said with it, then once without; the same said again says nothing",
		).toEqual([at, undefined]);
		expect((heard[1] as Standing).ask, "the raising it was").toEqual(
			(heard[0] as Standing).ask,
		);
	});

	it("is read from a session's file on a question or a block, and only as a time", () => {
		writeKept(
			"sess-2",
			[
				{ kind: "question", said: LINE, since, writtenTo: at },
				{ kind: "blocked", said: "Blocked: on a key", since, writtenTo: at },
			] as never,
			dir,
		);
		expect(readKept("sess-2", dir)).toEqual([
			{ kind: "question", said: LINE, since, writtenTo: at },
			{ kind: "blocked", said: "Blocked: on a key", since, writtenTo: at },
		]);

		writeKept(
			"sess-3",
			[{ kind: "question", said: LINE, since, writtenTo: "soon" }],
			dir,
		);
		expect(readKept("sess-3", dir)).toEqual([
			{ kind: "question", said: LINE, since },
		]);
	});

	// A carry starts the session again on another machine: the run their
	// line began is cut as any start cuts it, and its reply there settles
	// the mark. Left behind, the ask they had answered landed waiting on
	// them, with no bell.
	it("crosses a carry with its want, a question's and a block's, with when the ask first stood", () => {
		const first = new Date(T0 - 5 * MINUTE).toISOString();
		const wants = [
			{ kind: "question", said: LINE, since, firstSince: first, writtenTo: at },
			{ kind: "blocked", said: "on a key", since, writtenTo: at },
		];

		expect(carriedWants(wants, T0 + 2 * MINUTE)).toEqual(wants);
	});

	it("crosses a carry only as times that could be, spelled afresh", () => {
		const now = T0 + 2 * MINUTE;
		const carried = (writtenTo: unknown, firstSince?: unknown) =>
			carriedWants(
				[{ kind: "question", said: LINE, since, writtenTo, firstSince }],
				now,
			)[0];
		const wordy = `Dec 16 2026 14:04:47 GMT+0000 (${"y".repeat(1000)})`;

		expect(carried(wordy)?.writtenTo, "a time and no more").toBe(at);
		expect(
			carried("2999-01-01T00:00:00Z")?.writtenTo,
			"no later than its arrival",
		).toBe(new Date(now).toISOString());
		expect(
			carried("0001-01-01T00:00:00Z")?.writtenTo,
			"no earlier than the ask stood",
		).toBe(since);
		expect(carried("soon"), "none that is no time").not.toHaveProperty(
			"writtenTo",
		);
		expect(
			carried(at, "0001-01-01T00:00:00Z")?.firstSince,
			"a first start no older than a kept file lies",
		).toBe(new Date(now - KEPT_FOR_MS).toISOString());
		expect(carried(at, at), "nor one after its start").not.toHaveProperty(
			"firstSince",
		);
	});

	it("crosses in a session's presence as a time, and as nothing where it reads as none", () => {
		const want = { kind: "question", said: LINE, since };

		expect(wantFrom({ ...want, writtenTo: at })?.writtenTo).toBe(at);
		expect(
			wantFrom({ ...want, writtenTo: "2026-12-16T14:04:47Z" })?.writtenTo,
			"spelled as every time a want says is",
		).toBe(at);
		for (const none of ["soon", 7, null, true]) {
			expect(wantFrom({ ...want, writtenTo: none })).toEqual(wantFrom(want));
		}
	});
});
