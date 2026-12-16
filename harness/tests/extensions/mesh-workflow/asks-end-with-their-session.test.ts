/**
 * What a session asks its person goes from their list as the session
 * ends for good by its own choice, since nothing is left to take their
 * answer: its last presences say no want, and its hypha's Journey
 * keeps a line of what was asked. A reload, an end that is not a quit,
 * and a quit a signal made or its record can't tell from one, keep
 * the ask.
 */

import { readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	askQuit,
	KEY_QUITS,
	takeBackQuit,
} from "../../../lib/internal/session/quit-asker.ts";
import { SESSION_WANTS } from "../../../lib/internal/session/wants.ts";
import {
	fixture,
	onQuest,
	ownPresence,
	session,
	startSession,
} from "./support/mesh.ts";

const QUEST = "QEST-20261021-7M6JKG";

const HELD = {
	kind: "approval",
	since: "2026-12-16T16:36:30.000Z",
	said: "Held for your word: conclude the tide table",
};

const ASKED = {
	kind: "question",
	since: "2026-12-16T17:24:20.000Z",
	said: "Which ferry?",
};

/** A secret's ask sent home, which the person's own machine answers. */
const SECRET = {
	kind: "secret-ask",
	since: "2026-12-16T17:29:29.000Z",
	said: "A token for the ferry's timetable",
};

/**
 * Write the session's record as its registry keeps it, open unless
 * `over` says how it ended.
 */
function recorded(over: Record<string, unknown> = {}): void {
	writeFileSync(
		join(fixture.paths.sessions, `${session}.json`),
		JSON.stringify({
			sessionId: session,
			instanceId: "tern-1",
			cwd: fixture.root,
			openedAt: "2026-12-16T16:00:00.000Z",
			quest: QUEST,
			...over,
		}),
		"utf8",
	);
}

/** Every word the fixture's hypha keeps in its Journey. */
function journey(): string {
	const dir = join(fixture.paths.quests, QUEST, "attachments", "journey");
	try {
		return readdirSync(dir)
			.filter((name) => name.endsWith(".md"))
			.map((name) => readFileSync(join(dir, name), "utf8"))
			.join("\n");
	} catch {
		// No entry was written, so the folder was never made.
		return "";
	}
}

/** What a carry names itself as when it asks a session's close. */
const CARRY = "a carry to osprey from outside its window, steered by tern";

describe("a session that asks its person something as it ends", () => {
	// Each quit is the person's own /quit unless a case says otherwise.
	beforeEach(() => askQuit(KEY_QUITS.command));
	afterEach(() => {
		takeBackQuit(KEY_QUITS.command);
		takeBackQuit(CARRY);
	});

	it("says no held act in the presence it leaves, once it quits for good", async () => {
		recorded();
		const { emit, fire } = await startSession();
		emit(SESSION_WANTS, HELD);
		expect(ownPresence()?.wants?.said, "held while it runs").toBe(HELD.said);

		await fire("session_shutdown", { reason: "quit" });

		const left = ownPresence();
		expect(left?.ended, "it says it ended").toBeDefined();
		expect(left?.wants, "an ended session holds no act").toBeUndefined();
		expect(left?.wanting, "and lists no ask").toBeUndefined();
		expect(left?.state, "nor reads as waiting").not.toBe("waiting");
	});

	it("keeps one line of what it asked in its hypha's Journey", async () => {
		onQuest();
		recorded();
		const { emit, fire } = await startSession();
		emit(SESSION_WANTS, HELD);
		emit(SESSION_WANTS, ASKED);

		await fire("session_shutdown", { reason: "quit" });

		const kept = journey();
		expect(kept).toContain("ended for good while it asked the person 1 thing");
		expect(kept).toContain(`«${HELD.said}» (asked 2026-12-16T16:36Z)`);
		expect(kept, "a question is not taken back").not.toContain(ASKED.said);
		expect(
			kept.match(/ended for good while it asked/gu),
			"one line, however many it asked",
		).toHaveLength(1);
	});

	it("takes them back where its record already says it quit", async () => {
		onQuest();
		recorded({ closedAt: "2026-12-16T18:00:00.000Z", endReason: "quit" });
		const { emit, fire } = await startSession();
		emit(SESSION_WANTS, HELD);

		await fire("session_shutdown", { reason: "quit" });

		expect(ownPresence()?.wants).toBeUndefined();
		expect(journey()).toContain("asked the person 1 thing");
	});

	it("keeps the ask where a signal took the session away, which pi calls a quit", async () => {
		onQuest();
		recorded();
		const { emit, fire } = await startSession();
		emit(SESSION_WANTS, HELD);
		// The stamp a signal's own listener writes as it arrives.
		recorded({
			closedAt: "2026-12-16T18:00:00.000Z",
			endReason: "signalled",
		});

		await fire("session_shutdown", { reason: "quit" });

		const left = ownPresence();
		expect(left?.ended, "it says it ended").toBeDefined();
		expect(left?.wants?.said, "its ask stands as it did").toBe(HELD.said);
		expect(journey()).not.toContain("ended for good");
	});

	it("takes back a held act alone, and leaves a question for who takes its work up", async () => {
		onQuest();
		recorded();
		const { emit, fire } = await startSession();
		emit(SESSION_WANTS, HELD);
		emit(SESSION_WANTS, ASKED);

		await fire("session_shutdown", { reason: "quit" });

		const left = ownPresence();
		expect(left?.wants?.said, "its question stands").toBe(ASKED.said);
		expect(
			left?.wanting?.map((one) => one.kind),
			"the held act is gone",
		).toEqual(["question"]);
		expect(journey()).toContain("asked the person 1 thing");
		expect(journey()).not.toContain(ASKED.said);
	});

	it("says its end was chosen, in the emptied presence and the last", async () => {
		recorded();
		const { emit, fire } = await startSession();
		emit(SESSION_WANTS, HELD);
		emit(SESSION_WANTS, ASKED);
		expect(ownPresence()?.endChosen, "not while it runs").toBeUndefined();

		await fire("session_shutdown", { reason: "quit" });

		const left = ownPresence();
		expect(left?.ended, "it says it ended").toBeDefined();
		expect(left?.endChosen, "and that the end was chosen").toBe(true);
		expect(left?.wants?.said, "beside what still stands").toBe(ASKED.said);
	});

	it("says so at a chosen end that held nothing for its person", async () => {
		recorded();
		const { fire } = await startSession();

		await fire("session_shutdown", { reason: "quit" });

		expect(ownPresence()?.endChosen, "the end was chosen").toBe(true);
	});

	it("says no chosen end where a signal, nobody or no record ended it", async () => {
		const ends: (() => void)[] = [
			() =>
				recorded({
					closedAt: "2026-12-16T18:00:00.000Z",
					endReason: "signalled",
				}),
			() => {
				recorded();
				takeBackQuit(KEY_QUITS.command);
			},
			() =>
				rmSync(join(fixture.paths.sessions, `${session}.json`), {
					force: true,
				}),
		];
		for (const [at, end] of ends.entries()) {
			const { emit, fire } = await startSession();
			emit(SESSION_WANTS, HELD);
			end();

			await fire("session_shutdown", { reason: "quit" });

			const left = ownPresence();
			expect(left?.ended, `end ${at} says it ended`).toBeDefined();
			expect(left?.endChosen, `end ${at} chose nothing`).toBeUndefined();
			askQuit(KEY_QUITS.command);
		}
	});

	it("says no chosen end through a reload, which carries the session on", async () => {
		recorded();
		const { emit, fire } = await startSession();
		emit(SESSION_WANTS, HELD);

		await fire("session_shutdown", { reason: "reload" });

		expect(ownPresence()?.endChosen).toBeUndefined();
	});

	it("keeps the ask where nobody named the quit, as a held pi's unasked one", async () => {
		onQuest();
		recorded();
		const { emit, fire } = await startSession();
		emit(SESSION_WANTS, HELD);
		takeBackQuit(KEY_QUITS.command);

		await fire("session_shutdown", { reason: "quit" });

		expect(ownPresence()?.wants?.said).toBe(HELD.said);
		expect(journey()).not.toContain("ended for good");
	});

	it("keeps the ask where a carry asked the quit, since it asks on where it went", async () => {
		onQuest();
		recorded();
		const { emit, fire } = await startSession();
		emit(SESSION_WANTS, HELD);
		askQuit(CARRY);

		await fire("session_shutdown", { reason: "quit" });

		expect(ownPresence()?.wants?.said).toBe(HELD.said);
		expect(journey()).not.toContain("ended for good");
	});

	it("keeps the ask where no record says how it ended", async () => {
		onQuest();
		const { emit, fire } = await startSession();
		emit(SESSION_WANTS, HELD);

		await fire("session_shutdown", { reason: "quit" });

		expect(ownPresence()?.wants?.said).toBe(HELD.said);
		expect(journey()).not.toContain("ended for good");
	});

	it("writes no line where it asked nothing", async () => {
		onQuest();
		recorded();
		const { fire } = await startSession();

		await fire("session_shutdown", { reason: "quit" });

		expect(journey()).not.toContain("ended for good");
	});

	it("leaves an ask its person's own machine answers as it was said", async () => {
		onQuest();
		recorded();
		const { emit, fire } = await startSession();
		emit(SESSION_WANTS, SECRET);

		await fire("session_shutdown", { reason: "quit" });

		expect(
			ownPresence()?.wanting?.map((one) => "said" in one && one.said),
			"a secret's ask is the machine's to end",
		).toEqual([SECRET.said]);
		expect(journey()).not.toContain("ended for good");
	});

	it("keeps the ask through a reload, which carries the session on", async () => {
		onQuest();
		recorded();
		const { emit, reload } = await startSession();
		emit(SESSION_WANTS, HELD);

		await reload();

		expect(ownPresence()?.wants?.said).toBe(HELD.said);
		expect(journey()).not.toContain("ended for good");
	});

	it("keeps the ask through an end that is no quit, as a rollover's is", async () => {
		onQuest();
		recorded();
		const { emit, fire } = await startSession();
		emit(SESSION_WANTS, HELD);

		await fire("session_shutdown", { reason: "new" });

		expect(ownPresence()?.wants?.said).toBe(HELD.said);
		expect(journey()).not.toContain("ended for good");
	});
});
