/**
 * A line the person writes to a session that asks closes no ask of
 * its own: the question stands, marked as written to, and the reply
 * to that line settles it.
 *
 * On 16 December 2026 a question with two choices had stood on Joel's
 * list for an hour and three quarters when he opened its session and
 * typed «where are we at…». His line ended the ask: the row left his
 * list, the choice was still his to make, and nothing said so. Its
 * session asked again twenty-two minutes on, as a new ask, and rang.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { hereWants } from "../../../extensions/away-workflow/here.ts";
import {
	type AskedAgain,
	keptWants,
} from "../../../extensions/away-workflow/kept-wants.ts";
import {
	carriedWants,
	readKept,
	readTaken,
	writeKept,
} from "../../../lib/internal/session/kept-wants.ts";
import {
	createOwnWants,
	createWants,
	forgetWants,
	onWants,
	type WantEvent,
} from "../../../lib/internal/session/wants.ts";
import { wantFrom } from "../../../lib/mesh/want.ts";

const T0 = Date.parse("2026-12-16T14:03:47.000Z");
const MINUTE = 60_000;

const ASK = "Needs you: enforce the switch now, or not yet?";
const LINE = "enforce the switch now, or not yet?";
const WHOLE = [
	ASK,
	"Led to it: the dry run passed on both machines.",
	"Holds up: the next update.",
].join("\n");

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

/** A want as it stands, among the events heard. */
type Standing = Extract<WantEvent, { since: string }>;

/** A session whose wants are said on a bus, each event listed, and kept in `dir`. */
function session() {
	const bus = createEventBus();
	const heard: WantEvent[] = [];
	const logged: AskedAgain[] = [];
	onWants(bus, (want) => heard.push(want));
	const all = createWants(0);
	all.bind(bus);
	// One owner's wants for as long as its process lives, reloads and all.
	let own = createOwnWants(all);
	const make = () => {
		const wants = keptWants(own, {
			session: () => "sess-1",
			load: (one) => readKept(one, dir) ?? [],
			taken: (one) => readTaken(one, dir),
			save: (one, kept, taken) => writeKept(one, kept, dir, taken),
			askedAgain: (one) => logged.push(one),
		});
		return {
			wants,
			here: hereWants(wants, (kind) => all.stands?.(kind) ?? false),
		};
	};
	const ctx = { sessionManager: { getSessionId: () => "sess-1" } };
	let { here, wants } = make();
	/** The question as last said, which must stand. */
	const question = (): Standing => {
		const last = heard.filter((one) => one.kind === "question").at(-1);
		if (!last || last.said === null) throw new Error("no question stands");
		return last;
	};
	return {
		heard,
		logged,
		question,
		/** Whether the question was ever said ended. */
		ended: () =>
			heard.some((one) => one.kind === "question" && one.said === null),
		/** `minutes` go by. */
		later: (minutes: number) => vi.advanceTimersByTime(minutes * MINUTE),
		/** A run ends on `text`. */
		ends: (text: string) => here.settled(ctx as never, text),
		/** Their line arrives, written now or `minutes` ago. */
		writes: (minutes = 0) => here.wrote(Date.now() - minutes * MINUTE),
		/** The line `text` asks on, where that is an ask said for the first time. */
		anew: (text: string) => here.asksAnew(text),
		/** A run ends that is not judged here: one stopped. */
		stops: () => here.passed(),
		/** A run their absence judges rests blocked on `text`. */
		rests: (text: string) => here.restedBlocked(text, true),
		/** What the session's file holds. */
		onDisk: () => readKept("sess-1", dir),
		wants: () => wants,
		/** The session starts again in a new process, its wants read from its file. */
		starts: () => {
			all.end("question");
			heard.length = 0;
			own = createOwnWants(all);
			({ here, wants } = make());
			here.restore();
		},
		/** The session's extensions load again in place: its wants stand. */
		reloads: () => {
			({ here, wants } = make());
			wants.restore((kind) => all.stands?.(kind) ?? false);
		},
	};
}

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

	it("still ends a `Blocked:` at their line, as their rule for a session says", () => {
		const { heard, later, ends, writes } = session();
		ends("Blocked: on the key only you hold.");
		later(3);

		const wrote = writes();

		expect(wrote).toContain("blocked");
		expect(heard.at(-1)).toEqual({ kind: "blocked", said: null });
	});

	it("marks neither an answer kept to be read nor a question a look asks", () => {
		const read = session();
		read.wants().sayAnswered("Answered you: both merged.", "Both merged.");
		expect(
			read.wants().written(new Date()),
			"an answer asks only to be read",
		).toBe(false);
		expect(
			read.wants().unwritten("no words"),
			"and has no mark to take off",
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
	it("keeps the same want where it ends on that ask, with the mark off", () => {
		const { heard, question, ended, later, ends, writes, onDisk } = session();
		ends(WHOLE);
		const before = question();
		later(102);
		writes();
		later(2);

		ends(`Here is where we are.\n\n${WHOLE}`);

		expect(ended(), "never off their list").toBe(false);
		expect(heard, "the mark's coming and its going").toHaveLength(3);
		const after = question();
		expect(after.writtenTo).toBeUndefined();
		expect(after.since, "the start a launcher knows it by").toBe(before.since);
		expect(after.ask, "the raising a bell is rung by").toEqual(before.ask);
		expect(after.said).toBe(before.said);
		expect(after.parts).toEqual(before.parts);
		expect(onDisk()?.[0]?.writtenTo).toBeUndefined();
		expect(onDisk()?.[0]?.since).toBe(before.since);
	});

	it("says the parts as the reply says them now, the line being the ask's name", () => {
		const { question, ended, later, ends, writes } = session();
		ends(WHOLE);
		const before = question();
		later(1);
		writes();

		ends(`${ASK}\nHolds up: the next update and the release notes.`);

		expect(ended(), "other parts are no other ask").toBe(false);
		expect(question().since).toBe(before.since);
		expect(question().parts).toEqual({
			holdsUp: "the next update and the release notes.",
		});
	});

	it("writes one line to its log each time an ask is kept so: its start, their line and the reply's end", () => {
		const { logged, later, ends, writes } = session();
		ends(WHOLE);
		later(102);
		writes();
		later(2);

		ends(WHOLE);

		expect(logged).toEqual([
			{
				asked: LINE,
				taken: {
					said: LINE,
					since: new Date(T0).toISOString(),
					at: new Date(T0 + 102 * MINUTE).toISOString(),
					by: "word",
				},
				kept: new Date(T0 + 104 * MINUTE).toISOString(),
				cause: "reply",
			},
		]);
	});

	it("writes no such line where the ask ends, or where nobody wrote", () => {
		const { logged, later, ends, writes } = session();
		ends(WHOLE);
		ends(`A peer wrote.\n\n${WHOLE}`);
		later(1);
		writes();

		ends("Enforced on both machines, as you said.");

		expect(logged).toEqual([]);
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
		expect(anew(other), "while it stands unwritten").toBeUndefined();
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

	it("says nothing anew for a run that ends on the ask with no line of theirs since, as before", () => {
		const { heard, ends } = session();
		ends(WHOLE);

		ends(WHOLE);

		expect(heard).toHaveLength(1);
	});
});

describe("a line written to an ask whose run no reply ends", () => {
	it("leaves the ask as it was, the mark off, where the run was stopped", () => {
		const { heard, question, ended, later, ends, writes, stops, onDisk } =
			session();
		ends(WHOLE);
		const before = question();
		later(1);
		writes();

		stops();

		expect(ended(), "a stopped run ends no ask").toBe(false);
		expect(heard).toHaveLength(3);
		expect(question(), "the want it was, so it rings nothing").toEqual(before);
		expect(onDisk()?.[0]?.writtenTo).toBeUndefined();
	});

	it("leaves it so where the run ended with no words", () => {
		const { question, ended, later, ends, writes } = session();
		ends(WHOLE);
		const before = question();
		later(1);
		writes();

		ends("");

		expect(ended(), "a run with no words ends no ask").toBe(false);
		expect(question(), "the want it was, so it rings nothing").toEqual(before);
	});

	// Counted beside the asks a reply kept, each with what left it
	// standing, so how long such an ask then stood can be read.
	it("writes each to its log as an ask kept, with what left it standing", () => {
		const { logged, later, ends, writes, stops, starts } = session();
		ends(WHOLE);
		later(1);
		writes();
		later(1);
		stops();
		later(1);
		writes();
		later(1);
		ends("");
		later(1);
		writes();
		later(1);
		starts();

		const at = (minutes: number) =>
			new Date(T0 + minutes * MINUTE).toISOString();
		expect(
			logged.map((one) => [one.taken.at, one.kept, one.cause]),
			"their line, the run's end and how it ended",
		).toEqual([
			[at(1), at(2), "not judged"],
			[at(3), at(4), "no words"],
			[at(5), at(6), "start"],
		]);
		expect(
			logged.every((one) => one.asked === LINE && one.taken.since === at(0)),
			"each names the ask and its start",
		).toBe(true);
	});

	it("ends the ask where a run their absence judges rests blocked", () => {
		const { heard, later, ends, writes, stops, rests } = session();
		ends(WHOLE);
		later(1);
		writes();
		stops();

		rests("Blocked: on the key only you hold.");

		expect(heard).toContainEqual({ kind: "question", said: null });
		expect(heard.at(-1)).toMatchObject({ kind: "blocked" });
	});

	it("leaves an ask nobody wrote to standing where such a run rests blocked", () => {
		const { ended, ends, stops, rests } = session();
		ends(WHOLE);
		stops();

		rests("Blocked: on the key only you hold.");

		expect(ended(), "nobody wrote to it").toBe(false);
	});

	it("takes the mark off as the session starts again, in its file and as it is said", () => {
		const { heard, question, later, ends, writes, starts, onDisk } = session();
		ends(WHOLE);
		const before = question();
		later(1);
		writes();

		starts();

		expect(heard).toHaveLength(1);
		// A new process raises it anew, so only its raising differs.
		expect(question()).toEqual({ ...before, ask: question().ask });
		expect(onDisk()?.[0]?.writtenTo).toBeUndefined();
	});

	it("keeps the mark through a reload in place, for the run under way to settle", () => {
		const { heard, question, ended, later, ends, writes, reloads } = session();
		ends(WHOLE);
		const before = question();
		later(1);
		writes();
		const marked = question();

		reloads();
		expect(question(), "as it was said before the reload").toEqual(marked);
		ends(WHOLE);

		expect(ended(), "kept by the reply, as with no reload").toBe(false);
		expect(heard).toHaveLength(3);
		expect(question()).toEqual(before);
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

	it("is read from a session's file on a question alone, and only as a time", () => {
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
			{ kind: "blocked", said: "Blocked: on a key", since },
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

	it("is left behind by a carry: the run their line started stays where it ran", () => {
		const carried = carriedWants(
			[{ kind: "question", said: LINE, since, writtenTo: at }],
			T0 + 2 * MINUTE,
		);

		expect(carried).toEqual([{ kind: "question", said: LINE, since }]);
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
