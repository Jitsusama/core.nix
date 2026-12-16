/**
 * What a session asks its person goes from their list as the session
 * ends for good, since nothing is left to take their answer: its last
 * presences say no want, and its hypha's Journey keeps a line of what
 * was asked. A reload, and any end that is not a quit, keeps the ask.
 */

import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { SESSION_WANTS } from "../../../lib/internal/session/wants.ts";
import { fixture, onQuest, ownPresence, startSession } from "./support/mesh.ts";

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

describe("a session that asks its person something as it ends", () => {
	it("says no want in the presence it leaves, once it quits for good", async () => {
		const { emit, fire } = await startSession();
		emit(SESSION_WANTS, HELD);
		emit(SESSION_WANTS, ASKED);
		expect(ownPresence()?.wants?.said, "asked while it runs").toBe(HELD.said);

		await fire("session_shutdown", { reason: "quit" });

		const left = ownPresence();
		expect(left?.ended, "it says it ended").toBeDefined();
		expect(left?.wants, "an ended session waits on nobody").toBeUndefined();
		expect(left?.wanting, "and lists no ask").toBeUndefined();
		expect(left?.state, "nor reads as waiting").not.toBe("waiting");
	});

	it("keeps one line of what it asked in its hypha's Journey", async () => {
		onQuest();
		const { emit, fire } = await startSession();
		emit(SESSION_WANTS, HELD);
		emit(SESSION_WANTS, ASKED);

		await fire("session_shutdown", { reason: "quit" });

		const kept = journey();
		expect(kept).toContain("ended for good while it asked the person 2 things");
		expect(kept).toContain(`«${HELD.said}» (asked 2026-12-16T16:36Z)`);
		expect(kept).toContain(`«${ASKED.said}» (asked 2026-12-16T17:24Z)`);
		expect(
			kept.match(/ended for good while it asked/gu),
			"one line, however many it asked",
		).toHaveLength(1);
	});

	it("writes no line where it asked nothing", async () => {
		onQuest();
		const { fire } = await startSession();

		await fire("session_shutdown", { reason: "quit" });

		expect(journey()).not.toContain("ended for good");
	});

	it("leaves an ask its person's own machine answers as it was said", async () => {
		onQuest();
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
		const { emit, reload } = await startSession();
		emit(SESSION_WANTS, HELD);

		await reload();

		expect(ownPresence()?.wants?.said).toBe(HELD.said);
		expect(journey()).not.toContain("ended for good");
	});

	it("keeps the ask through an end that is no quit, as a rollover's is", async () => {
		onQuest();
		const { emit, fire } = await startSession();
		emit(SESSION_WANTS, HELD);

		await fire("session_shutdown", { reason: "new" });

		expect(ownPresence()?.wants?.said).toBe(HELD.said);
		expect(journey()).not.toContain("ended for good");
	});
});
