/**
 * A hosted conversation held from a compacted log still says whether
 * the person spoke in it, and which approvals taken back they have
 * spoken since, though their lines are left on disk.
 *
 * A post in the person's name is decided by whether they are behind
 * the session, read from the log the session's manager holds. A host
 * holds a compacted log in part, so a line they typed before the kept
 * tail is in no entry the manager answers; nothing rolls a hosted
 * conversation, so no roll's record carried it either. A review they
 * asked for was then refused once the conversation compacted between
 * the ask and the post.
 *
 * The mesh reads the same log at a start for whether a person drives
 * the session and when they last wrote in it, and a hosted
 * conversation's presence is gone by then, so the view says those
 * under the mesh's name as a roll would.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { SessionManager } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { holdKeptHistory } from "../../../host/engine/kept-history.ts";
import { automatedText } from "../../../lib/internal/automated.ts";
import {
	APPROVED_ENTRY,
	DISMISSED,
	takenBackOf,
	WITHDRAWN_ENTRY,
} from "../../../lib/internal/session/approvals.ts";
import { personSpokeIn } from "../../../lib/internal/session/person-behind.ts";
import {
	drivenBeforeRoll,
	spokenBeforeRoll,
} from "../../../lib/mesh/own-window.ts";

let dir: string;

beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "kept-history-behind-"));
});

afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

/** A user turn as pi records one. */
const user = (text: string) => ({
	role: "user" as const,
	content: text,
	timestamp: Date.now(),
});

/** Words the machine gave the session as a user's, under its header. */
const reported = (text: string) =>
	user(automatedText("background work is reporting", text));

/** An answer as pi records one. */
const answer = (text: string) => ({
	role: "assistant" as const,
	content: [{ type: "text" as const, text }],
	api: "openai-completions" as const,
	provider: "faux",
	model: "faux-1",
	usage: {
		input: 10,
		output: 10,
		cacheRead: 0,
		cacheWrite: 0,
		totalTokens: 20,
		cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, total: 0 },
	},
	stopReason: "stop" as const,
	timestamp: Date.now(),
});

const CHANGE = "https://example.test/pull/3212";
const APPROVED = {
	at: "2026-12-14T08:00:00.000Z",
	ref: "pull 3212 review 77",
	what: "approved",
	approval: { change: CHANGE },
};
const TAKEN_BACK = "2026-12-14T08:05:00.000Z";

/**
 * A log `early` wrote the start of, compacted so that its kept tail
 * holds no line of the person's, opened by pi and held in part.
 */
function heldAfter(early: (sessions: SessionManager) => void): SessionManager {
	const sessions = SessionManager.create(dir, dir);
	early(sessions);
	// Two answers stand between their line and the kept tail: the view
	// holds the entry right before the first kept one as it stands, and
	// the user messages before that.
	sessions.appendMessage(answer("an early answer"));
	sessions.appendMessage(answer("reading the change"));
	const kept = sessions.appendMessage(reported("a run ended"));
	sessions.appendMessage(answer("noted"));
	sessions.appendCompaction("what happened early", kept, 1000);
	sessions.appendMessage(reported("another run ended"));
	sessions.appendMessage(answer("carrying on"));
	const file = sessions.getSessionFile();
	if (!file) throw new Error("pi named no file");
	const held = holdKeptHistory(SessionManager.open(file));
	expect(
		JSON.stringify(held.getEntries()),
		"the view leaves the early turns on disk",
	).not.toContain("an early answer");
	return held;
}

/** Whether `held` reads as a log the person spoke in, as a host reads it. */
const spoke = (held: SessionManager) =>
	personSpokeIn(held.getEntries(), [], false);

describe("a conversation held from a compacted log", () => {
	it("says the person spoke where their line is left on disk", () => {
		const held = heldAfter((sessions) => {
			sessions.appendMessage(user("review the pool change"));
		});

		expect(spoke(held), "their line is on disk, and the view says so").toBe(
			true,
		);
	});

	it("says nobody spoke where the log holds no line of theirs", () => {
		const held = heldAfter((sessions) => {
			sessions.appendMessage(reported("a start's words"));
		});

		expect(spoke(held), "no line of theirs is anywhere in the log").toBe(false);
	});

	it("says to the mesh that they wrote, and when, their line left on disk", () => {
		const from = Date.now();
		const held = heldAfter((sessions) => {
			sessions.appendMessage(user("review the pool change"));
		});

		expect(drivenBeforeRoll(held.getEntries()), "a person drives it").toBe(
			true,
		);
		const wrote = spokenBeforeRoll(held.getEntries());
		expect(wrote, "as their line is dated").toBeGreaterThanOrEqual(from);
		expect(wrote).toBeLessThanOrEqual(Date.now());
	});

	it("says nothing of them to the mesh where the log holds no line of theirs", () => {
		const held = heldAfter((sessions) => {
			sessions.appendMessage(reported("a start's words"));
		});

		expect(drivenBeforeRoll(held.getEntries()), "nobody drives it").toBe(false);
		expect(spokenBeforeRoll(held.getEntries())).toBeUndefined();
	});

	it("says they spoke since an approval was taken back, their line left on disk", () => {
		const held = heldAfter((sessions) => {
			sessions.appendMessage(user("approve it"));
			sessions.appendCustomEntry(APPROVED_ENTRY, APPROVED);
			sessions.appendCustomEntry(WITHDRAWN_ENTRY, {
				approval: APPROVED.at,
				at: TAKEN_BACK,
				how: DISMISSED,
			});
			sessions.appendMessage(user("approve it again"));
		});

		expect(takenBackOf(held.getEntries(), CHANGE)).toBeUndefined();
	});

	it("keeps an approval taken back where they wrote nothing since", () => {
		const held = heldAfter((sessions) => {
			sessions.appendMessage(user("approve it"));
			sessions.appendCustomEntry(APPROVED_ENTRY, APPROVED);
			sessions.appendCustomEntry(WITHDRAWN_ENTRY, {
				approval: APPROVED.at,
				at: TAKEN_BACK,
				how: DISMISSED,
			});
		});

		expect(takenBackOf(held.getEntries(), CHANGE)).toBe(TAKEN_BACK);
	});
});
