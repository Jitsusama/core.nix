/**
 * A standing ask its session says again changed is a new ask only
 * where something of the person's reached that session since it
 * rose: it then begins at the second it changed, rings as a new ask
 * does and says when what of theirs came, never a word of it. Where
 * nothing of theirs came, it is a rewording of an ask not yet met:
 * its start stays and it says no such time.
 *
 * On 17 December 2026 an ask changed under its row at 21:23:28Z,
 * after his key on an approval of that session, and the row kept its
 * old start with no bell (VV0WMB's ruling, the same day). A line or
 * a pick of theirs was read as theirs first; their key on an approval
 * of the session's is too, by the time it came alone.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { keptWants } from "../../../extensions/away-workflow/kept-wants.ts";
import type { AskedAgain } from "../../../extensions/away-workflow/written-to.ts";
import {
	readKept,
	readTaken,
	writeKept,
} from "../../../lib/internal/session/kept-wants.ts";
import type { OwnWants } from "../../../lib/internal/session/wants.ts";

const ASK = "may I merge the change.";
const OTHER = "which of the two rooms should hold the desk.";
const THIRD = "is the red door the one to paint.";
const ROSE = new Date("2026-12-17T20:59:47.000Z");
const KEY = new Date("2026-12-17T20:59:48.000Z");
const AT = new Date("2026-12-17T21:10:00.000Z");
const WROTE = new Date("2026-12-17T21:15:00.000Z");
const CHANGED = new Date("2026-12-17T21:23:28.000Z");
const LATER = new Date("2026-12-17T21:40:00.000Z");

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "changed-after-"));
});
afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

/** Wants that list each say and settle, kept in this test's folder. */
function kept() {
	const said: unknown[][] = [];
	const again: AskedAgain[] = [];
	const inner: OwnWants = {
		say: (kind, line, now, _asked, _held, _answer, more) =>
			said.push([
				kind,
				line,
				now?.toISOString(),
				...(more?.anew ? ["anew"] : []),
				...(more?.changedAfterPersonsWord
					? [{ changedAfterPersonsWord: more.changedAfterPersonsWord }]
					: []),
			]),
		settle: (kind) => said.push([kind, null]),
	};
	const wants = keptWants(inner, {
		session: () => "sess-1",
		load: (session) => readKept(session, dir) ?? [],
		taken: (session) => readTaken(session, dir),
		save: (session, all, taken) => writeKept(session, all, dir, taken),
		askedAgain: (one) => again.push(one),
	});
	return { wants, said, again, onDisk: () => readKept("sess-1", dir) };
}

/** An ask their line came for, whose run ended with no reply to settle it. */
function writtenToAndKept() {
	const all = kept();
	all.wants.say("question", ASK, AT);
	all.wants.written(WROTE);
	all.wants.unreplied("stopped", new Date(WROTE.getTime() + 60_000));
	all.said.length = 0;
	all.again.length = 0;
	return all;
}

describe("a standing ask said again changed, after a line of theirs came for it", () => {
	it("ends as the ask it was and is raised as new, from the second it changed", () => {
		const { wants, said } = writtenToAndKept();

		wants.say("question", OTHER, CHANGED);

		expect(said).toEqual([
			["question", null],
			[
				"question",
				OTHER,
				CHANGED.toISOString(),
				"anew",
				{ changedAfterPersonsWord: WROTE.toISOString() },
			],
		]);
		expect(wants.standing("question")?.since).toBe(CHANGED.toISOString());
	});

	it("says in its log when what of theirs came, beside the line that gave way", () => {
		const { wants, again } = writtenToAndKept();

		wants.say("question", OTHER, CHANGED);

		expect(again).toEqual([
			{
				asked: OTHER,
				taken: {
					said: ASK,
					since: AT.toISOString(),
					at: CHANGED.toISOString(),
				},
				changed: true,
				changedAfterPersonsWord: WROTE.toISOString(),
			},
		]);
	});

	it("says so again as a start restores it, from its file", () => {
		const first = writtenToAndKept();
		first.wants.say("question", OTHER, CHANGED);
		const next = kept();

		next.wants.restore(() => false);

		expect(next.said).toEqual([
			[
				"question",
				OTHER,
				CHANGED.toISOString(),
				{ changedAfterPersonsWord: WROTE.toISOString() },
			],
		]);
	});

	it("is known to have had a line of theirs through a start", () => {
		const first = kept();
		first.wants.say("question", ASK, AT);
		first.wants.written(WROTE);
		const next = kept();
		next.wants.restore(() => false);
		next.said.length = 0;

		next.wants.say("question", OTHER, CHANGED);

		expect(next.said.at(-1)).toContainEqual({
			changedAfterPersonsWord: WROTE.toISOString(),
		});
	});

	it("changes again in its place, since nothing of theirs has come for the new ask", () => {
		const { wants, said, onDisk } = writtenToAndKept();
		wants.say("question", OTHER, CHANGED);
		said.length = 0;

		wants.say("question", THIRD, LATER);

		expect(said).toEqual([["question", THIRD, LATER.toISOString(), "anew"]]);
		expect(wants.standing("question")?.since).toBe(CHANGED.toISOString());
		expect(onDisk()?.[0]).not.toHaveProperty("changedAfterPersonsWord");
	});
});

describe("a standing ask said again changed, after their key on an approval of its session's", () => {
	it("ends as the ask it was and is raised as new, saying when their key came", () => {
		const { wants, said, again } = kept();
		wants.say("question", ASK, ROSE);
		said.length = 0;

		expect(wants.keyCame(KEY), "its time is kept").toBe(true);
		wants.say("question", OTHER, CHANGED);

		expect(said).toEqual([
			["question", null],
			[
				"question",
				OTHER,
				CHANGED.toISOString(),
				"anew",
				{ changedAfterPersonsWord: KEY.toISOString() },
			],
		]);
		expect(wants.standing("question")?.since).toBe(CHANGED.toISOString());
		expect(again).toEqual([
			{
				asked: OTHER,
				taken: {
					said: ASK,
					since: ROSE.toISOString(),
					at: CHANGED.toISOString(),
				},
				changed: true,
				changedAfterPersonsWord: KEY.toISOString(),
			},
		]);
	});

	it("keeps the time alone, with no mark on the ask and nothing said of it", () => {
		const { wants, said, onDisk } = kept();
		wants.say("question", ASK, ROSE);
		said.length = 0;

		wants.keyCame(KEY);

		expect(said).toEqual([]);
		expect(onDisk()).toEqual([
			{
				kind: "question",
				said: ASK,
				since: ROSE.toISOString(),
				heardAt: KEY.toISOString(),
			},
		]);
	});

	it("is known to have had their key through a start", () => {
		const first = kept();
		first.wants.say("question", ASK, ROSE);
		first.wants.keyCame(KEY);
		const next = kept();
		next.wants.restore(() => false);

		next.wants.say("question", OTHER, CHANGED);

		expect(next.said.at(-1)).toContainEqual({
			changedAfterPersonsWord: KEY.toISOString(),
		});
	});

	it("keeps when their key came through a line of theirs that came after it", () => {
		const { wants } = kept();
		wants.say("question", ASK, ROSE);
		wants.keyCame(KEY);

		wants.written(WROTE);

		expect(wants.standing("question")).toMatchObject({
			heardAt: KEY.toISOString(),
			writtenTo: WROTE.toISOString(),
		});
	});

	it("keeps when a line of theirs came through a key that came after it", () => {
		const { wants, onDisk } = writtenToAndKept();

		expect(wants.keyCame(LATER), "the later time is not kept").toBe(false);

		expect(onDisk()?.[0]?.heardAt).toBe(WROTE.toISOString());
	});

	it("came for no ask where none stood yet, so an ask risen since changes in its place", () => {
		const { wants, said } = kept();

		expect(wants.keyCame(KEY), "no ask stood to keep it on").toBe(false);
		wants.say("question", ASK, AT);
		said.length = 0;
		wants.say("question", OTHER, CHANGED);

		expect(said).toEqual([["question", OTHER, CHANGED.toISOString(), "anew"]]);
		expect(wants.standing("question")?.since).toBe(AT.toISOString());
	});

	it("came for no answer kept to be read, which asks nothing", () => {
		const { wants, onDisk } = kept();
		wants.sayAnswered(ASK, ASK);

		expect(wants.keyCame(KEY), "an answer keeps no such time").toBe(false);

		expect(onDisk()?.[0]).not.toHaveProperty("heardAt");
	});

	it("came for no question a look asks, whose row is the look's", () => {
		const { wants, onDisk } = kept();
		const look = { kind: "url", target: "https://example.test/pull/7" };
		wants.sayByLook(ASK, ASK, look, ROSE);

		expect(wants.keyCame(KEY), "a look's ask keeps no such time").toBe(false);

		expect(onDisk()?.[0]).not.toHaveProperty("heardAt");
	});
});

describe("a standing ask said again changed, with nothing of theirs come since it rose", () => {
	it("is said in its place, its start unmoved and no such time on it", () => {
		const { wants, said, again } = kept();
		wants.say("question", ASK, AT);
		said.length = 0;

		wants.say("question", OTHER, CHANGED);

		expect(said).toEqual([["question", OTHER, CHANGED.toISOString(), "anew"]]);
		expect(wants.standing("question")?.since).toBe(AT.toISOString());
		expect(again).toEqual([
			{
				asked: OTHER,
				taken: {
					said: ASK,
					since: AT.toISOString(),
					at: CHANGED.toISOString(),
				},
				changed: true,
			},
		]);
	});
});
