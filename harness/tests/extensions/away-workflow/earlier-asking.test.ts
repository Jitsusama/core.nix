/**
 * The person's words written to an asking that gave way before they
 * arrived: handed to the session as a line of theirs, they mark and
 * end only the very ask they were written to, said again since. To
 * another ask, or to none, they mark and end nothing: the frame they
 * come under tells the session what they were written to.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { askIn } from "../../../extensions/away-workflow/asking.ts";
import { judgeEarlier } from "../../../extensions/away-workflow/earlier-ask.ts";
import { hereWants } from "../../../extensions/away-workflow/here.ts";
import type { RunSummary } from "../../../extensions/away-workflow/keep-going.ts";
import { keptWants } from "../../../extensions/away-workflow/kept-wants.ts";
import type { Earlier } from "../../../lib/internal/session/askings.ts";
import {
	readKept,
	readTaken,
	writeKept,
} from "../../../lib/internal/session/kept-wants.ts";
import {
	createOwnWants,
	createWants,
	onWants,
	type WantEvent,
} from "../../../lib/internal/session/wants.ts";

const ASKED = new Date("2026-12-16T12:00:00.000Z");
/** When they wrote: before the ask that stands was said. */
const WROTE = ASKED.getTime() - 5 * 60_000;
const FIRST = "Needs you: shall I merge the widgets change into main tonight?";
const NOW = "Needs you: which region should the new store open in first?";
const BLOCK = "it needs the token";
/** A settling whose earlier reply ended on an ask, and its last on none. */
const SETTLING = {
	lastText: "Your line came for the merge I asked about before; I left it.",
	toolCalls: 0,
	aborted: false,
	earlierAsk: { lastText: `Two ways on.\n\n${NOW}`, endedAt: ASKED.getTime() },
};
/** The line that earlier reply asks on. */
const ASKS = askIn(SETTLING.earlierAsk.lastText) ?? "";
/** The words of the reply that first laid an ask out. */
const LAID_OUT = "The store can open in either region.\n\nNeeds you: which?";

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "earlier-asking-"));
});
afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

/** A session that asks, what its wants say, and each ask it is told a line of theirs came for. */
function asking() {
	const all = createWants(0);
	const said: WantEvent[] = [];
	const told: string[] = [];
	const bus = createEventBus();
	onWants(bus, (want) => said.push(want));
	all.bind(bus);
	const wants = keptWants(createOwnWants(all), {
		written: (ask) => told.push(ask),
		save: (name, kept, taken) => writeKept(name, kept, dir, taken),
		taken: (name) => readTaken(name, dir),
		load: (name) => readKept(name, dir) ?? [],
		session: () => "sess-earlier",
	});
	const here = hereWants(wants, (kind) => all.stands?.(kind) ?? false);
	/** Whether a want of `kind` was ever said ended. */
	const ended = (kind: string) =>
		said.some((want) => want.kind === kind && want.said === null);
	/** Whether the question, as last said, says a line of theirs came. */
	const marked = () => {
		const last = said.filter((want) => want.kind === "question").at(-1);
		return last !== undefined && "writtenTo" in last;
	};
	const ctx = { sessionManager: { getSessionId: () => "sess-earlier" } };
	const ends = (text: string) => here.settled(ctx as never, text);
	/**
	 * The settling `ran` ends as its session rests: each reply is
	 * judged in turn, none sent back first, as where the ask stood
	 * already or settling first is off.
	 */
	const judges = (ran: RunSummary = SETTLING) => {
		const by = { sendBack: () => false, log: () => undefined };
		judgeEarlier(here, ctx as never, ran, by);
	};
	const settles = (ran: RunSummary = SETTLING) => {
		judges(ran);
		ends(ran.lastText);
	};
	return { wants, here, told, ended, marked, ends, judges, settles };
}

describe("words written to an asking that gave way to another ask", () => {
	const to: Earlier = { asking: "other", kind: "question", was: FIRST };

	it("mark and end nothing the session waits on", () => {
		const { wants, here, told, ended, marked } = asking();
		wants.say("question", NOW, ASKED);
		wants.say("blocked", BLOCK, ASKED);

		const answered = here.wrote(ASKED.getTime() + 1_000, true, false, to);

		expect(answered, "nothing was answered").toEqual([]);
		expect(marked(), "the question is not written to").toBe(false);
		expect(ended("question"), "the question stands").toBe(false);
		expect(ended("blocked"), "the block stands").toBe(false);
		expect(told, "no note of a line to what stands").toEqual([]);
	});

	it.each([
		"Your line came for the merge I asked about before; I left it.",
		"Merged, as you said of the first.\n\nDone: the widgets change is on main.",
	])(
		"leave the ask standing whatever the reply to them ends on: %s",
		(reply) => {
			const { wants, here, ended, ends } = asking();
			wants.say("question", NOW, ASKED);
			here.wrote(ASKED.getTime() + 1_000, true, false, to);

			ends(reply);

			expect(ended("question"), "the question stands").toBe(false);
			expect(wants.standing("question")).toMatchObject({ said: NOW });
		},
	);

	it("leave a block standing where they were written to a block before it", () => {
		const { wants, here, ended } = asking();
		wants.say("blocked", BLOCK, ASKED);

		here.wrote(ASKED.getTime() + 1_000, true, false, {
			asking: "other",
			kind: "blocked",
		});

		expect(ended("blocked"), "the block stands").toBe(false);
	});

	// They answer nothing the session asks now, so they are no line of
	// theirs to an ask a reply of the run ended on before they came:
	// left to the reply to them, that ask was said to nobody.
	it.each<[string, Earlier]>([
		["another ask", to],
		["no ask", { asking: "none", kind: "question", was: FIRST }],
	])(
		"leave an ask a reply before them ended on to be raised as the run ends, written to %s",
		(_name, wroteTo) => {
			const { wants, here, settles } = asking();

			here.wrote(SETTLING.earlierAsk.endedAt + 1_000, true, false, wroteTo);
			settles();

			expect(wants.standing("question"), "the ask is raised").toMatchObject({
				said: expect.stringContaining("which region"),
			});
		},
	);

	// The earlier reply ended before they wrote, so it answers no line
	// of theirs: it says nothing anew of an ask that stood already.
	it("leave an ask that stood, which a reply before them ended on again, with the words that first laid it out", () => {
		const { wants, here, settles } = asking();
		wants.say("question", ASKS, ASKED, LAID_OUT);

		here.wrote(SETTLING.earlierAsk.endedAt + 1_000, true, false, to);
		settles();

		expect(wants.standing("question"), "as first laid out").toMatchObject({
			said: ASKS,
			asked: LAID_OUT,
		});
	});

	it("are answered by the reply to them, not by one that ended before they came", () => {
		const { here, judges } = asking();

		const wroteAt = SETTLING.earlierAsk.endedAt + 1_000;
		here.wrote(wroteAt, true, false, to);
		judges();

		const answers = here.passed(wroteAt + 1_000);
		expect(answers, "their line still awaits its reply").toBe(true);
	});

	it("leave a block a reply before them ended on to be said, too", () => {
		const { wants, here, settles } = asking();
		const endedAt = SETTLING.earlierAsk.endedAt;
		const ran = {
			lastText: SETTLING.lastText,
			toolCalls: 0,
			aborted: false,
			earlierBlocked: { lastText: `Blocked: ${BLOCK}`, endedAt },
		};

		here.wrote(endedAt + 1_000, true, false, to);
		settles(ran);

		expect(wants.standing("blocked"), "the block is said").toMatchObject({
			said: BLOCK,
		});
	});
});

describe("words written to an asking where nothing of its kind is asked now", () => {
	it("end nothing else the session waits on", () => {
		const { wants, here, ended } = asking();
		wants.say("blocked", BLOCK, ASKED);
		const to: Earlier = { asking: "none", kind: "question", was: FIRST };

		const answered = here.wrote(ASKED.getTime() + 1_000, true, false, to);

		expect(answered).toEqual([]);
		expect(ended("blocked"), "the block stands").toBe(false);
	});
});

describe("words written to an earlier asking of the ask that stands, said again since", () => {
	const to: Earlier = { asking: "again", kind: "question" };

	it("mark the question as written to, though written before it was said again, and the session is told as of any line to it", () => {
		const { wants, here, told, marked, ended } = asking();
		wants.say("question", NOW, ASKED);
		expect(here.wrote(WROTE), "written before it stood").not.toContain(
			"question",
		);

		const answered = here.wrote(WROTE, true, false, to);

		expect(answered).toEqual(["question"]);
		expect(marked(), "the question is written to").toBe(true);
		expect(ended("question"), "and stands for the reply").toBe(false);
		expect(told).toEqual([NOW]);
	});

	it("are a line of theirs, so an ask a reply before them ended on waits for the reply to them", () => {
		const { here } = asking();
		expect(here.earlier(SETTLING), "judged while no line came").toBeDefined();

		here.wrote(SETTLING.earlierAsk.endedAt + 1_000, true, false, to);

		expect(here.earlier(SETTLING), "left to the reply").toBeUndefined();
	});

	it("end nothing but the ask they were written to", () => {
		const { wants, here, ended } = asking();
		wants.say("question", NOW, ASKED);
		wants.say("blocked", BLOCK, ASKED);

		here.wrote(ASKED.getTime() + 1_000, true, false, to);

		expect(ended("blocked"), "the block stands").toBe(false);
	});

	it("end a block they were written to, as a line of theirs does", () => {
		const { wants, here, ended } = asking();
		wants.say("blocked", BLOCK, ASKED);

		const answered = here.wrote(WROTE, true, false, {
			asking: "again",
			kind: "blocked",
		});

		expect(answered).toEqual(["blocked"]);
		expect(ended("blocked"), "the block is over").toBe(true);
	});
});
