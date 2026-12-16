/**
 * The person's words written to an asking that gave way before they
 * arrived: handed to the session as a line of theirs, they mark and
 * end only the very ask they were written to, said again since. To
 * another ask, or to none, they are leave for nothing, and the
 * session is told what they were written to.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { hereWants } from "../../../extensions/away-workflow/here.ts";
import { keptWants } from "../../../extensions/away-workflow/kept-wants.ts";
import { writtenToText } from "../../../extensions/away-workflow/written-to.ts";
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

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "earlier-asking-"));
});
afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

/** A session that asks, what its wants say, and what it is told of their lines. */
function asking() {
	const all = createWants(0);
	const said: WantEvent[] = [];
	const told: [string | undefined, Earlier | undefined][] = [];
	const bus = createEventBus();
	onWants(bus, (want) => said.push(want));
	all.bind(bus);
	const wants = keptWants(createOwnWants(all), {
		written: (ask, to) => told.push([ask, to]),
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
	return { wants, here, told, ended, marked, ends };
}

describe("words written to an asking that gave way to another ask", () => {
	const to: Earlier = { asking: "other", kind: "question", was: FIRST };

	it("mark and end nothing, and the session is told what they were written to and what it asks now", () => {
		const { wants, here, told, ended, marked } = asking();
		wants.say("question", NOW, ASKED);
		wants.say("blocked", BLOCK, ASKED);

		const answered = here.wrote(ASKED.getTime() + 1_000, true, false, to);

		expect(answered, "nothing was answered").toEqual([]);
		expect(marked(), "the question is not written to").toBe(false);
		expect(ended("question"), "the question stands").toBe(false);
		expect(ended("blocked"), "the block stands").toBe(false);
		expect(told).toEqual([[NOW, to]]);
	});

	it("leave the ask standing whatever the reply to them ends on", () => {
		const { wants, here, ended, ends } = asking();
		wants.say("question", NOW, ASKED);
		here.wrote(ASKED.getTime() + 1_000, true, false, to);

		ends("Your line came for the merge I asked about before; I left it.");

		expect(ended("question"), "the question stands").toBe(false);
		expect(wants.standing("question")).toMatchObject({ said: NOW });
	});

	it("leave a block standing where they were written to a block before it", () => {
		const { wants, here, told, ended } = asking();
		wants.say("blocked", BLOCK, ASKED);
		const block: Earlier = { asking: "other", kind: "blocked" };

		here.wrote(ASKED.getTime() + 1_000, true, false, block);

		expect(ended("blocked"), "the block stands").toBe(false);
		expect(told).toEqual([[BLOCK, block]]);
	});
});

describe("words written to an asking where nothing of its kind is asked now", () => {
	it("end nothing else the session waits on, and the session is told so", () => {
		const { wants, here, told, ended } = asking();
		wants.say("blocked", BLOCK, ASKED);
		const to: Earlier = { asking: "none", kind: "question", was: FIRST };

		const answered = here.wrote(ASKED.getTime() + 1_000, true, false, to);

		expect(answered).toEqual([]);
		expect(ended("blocked"), "the block stands").toBe(false);
		expect(told).toEqual([[undefined, to]]);
	});
});

describe("words written to an earlier asking of the ask that stands, said again since", () => {
	const to: Earlier = { asking: "again", kind: "question" };

	it("mark the question as written to, though written before it was said again", () => {
		const { wants, here, told, marked, ended } = asking();
		wants.say("question", NOW, ASKED);
		expect(here.wrote(WROTE), "written before it stood").not.toContain(
			"question",
		);

		const answered = here.wrote(WROTE, true, false, to);

		expect(answered).toEqual(["question"]);
		expect(marked(), "the question is written to").toBe(true);
		expect(ended("question"), "and stands for the reply").toBe(false);
		expect(told).toEqual([[NOW, to]]);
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

describe("what a session is told with words written to an earlier asking", () => {
	const plain = writtenToText(NOW);

	it("says, of the same ask said again, all it says of a line to a standing ask and that it was written before", () => {
		const text = writtenToText(NOW, { asking: "again", kind: "question" });

		expect(text).not.toBe(plain);
		expect(text).toContain(`"${NOW}"`);
		expect(text).toContain("end your reply on that same `Needs you:` line");
		expect(text).toContain("earlier asking");
	});

	it("names the ask they wrote to and the one that stands, and says the line answers the first alone and is leave for nothing asked now", () => {
		const text = writtenToText(NOW, {
			asking: "other",
			kind: "question",
			was: FIRST,
		});

		expect(text).toContain(`"${FIRST}"`);
		expect(text).toContain(`"${NOW}"`);
		expect(text).toContain("their answer to the earlier ask");
		expect(text).toContain("leave for nothing you ask now");
		expect(text).toContain("in one sentence");
		expect(text).not.toContain("read as answered");
	});

	it("says nothing is asked now where nothing is, and that the line is leave for nothing but the ask it names", () => {
		const to: Earlier = { asking: "none", kind: "question", was: FIRST };
		const text = writtenToText(undefined, to);

		expect(text).toContain(`"${FIRST}"`);
		expect(text).toContain("You ask them nothing now");
		expect(text).toContain("leave for nothing else");
		expect(text).toContain("in one sentence");
	});

	// After a start no line of an earlier asking is held: the session
	// has no ask to take the words as answering.
	it.each([
		["another ask stands", NOW, "other"],
		["nothing stands", undefined, "none"],
	] as const)(
		"names no line it does not hold, and gives the line leave for nothing, where %s",
		(_where, ask, asking) => {
			const text = writtenToText(ask, { asking, kind: "question" });

			expect(text).toContain("whose words this session no longer holds");
			expect(text).toContain("is leave for nothing");
			expect(text).toContain("in one sentence");
			expect(text).not.toContain("Take their line");
		},
	);
});
