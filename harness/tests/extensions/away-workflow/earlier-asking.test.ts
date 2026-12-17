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
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { Earlier } from "../../../lib/internal/session/askings.ts";
import { askingIn } from "./support/asking.ts";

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

/** A session that asks, what its wants say, and each ask it is told a line of theirs came for. */
const asking = () => askingIn(dir, "sess-earlier");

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

	it("are a line of theirs all the same, so an ask a reply before them ended on waits for the reply to them", () => {
		const { here } = asking();
		const endedAt = ASKED.getTime();
		const ran = {
			lastText: "Told the peer where its branch stands.",
			toolCalls: 0,
			aborted: false,
			earlierAsk: { lastText: `Two ways on.\n\n${NOW}`, endedAt },
		};
		expect(here.earlier(ran), "judged while no line came").toBeDefined();

		here.wrote(endedAt + 1_000, true, false, to);

		expect(here.earlier(ran), "left to the reply").toBeUndefined();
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
