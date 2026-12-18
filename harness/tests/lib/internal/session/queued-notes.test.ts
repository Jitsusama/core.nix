/**
 * The notes sessions keep of changes they queued, read across
 * sessions: whose note a change's is, whether that session still
 * runs, and a note taken out once another said its landing.
 */

import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	dropNote,
	keepQueuedIn,
	noteOf,
	type Queued,
	queuedFile,
	queuedIn,
} from "../../../../lib/internal/session/queued-notes.ts";

const GONE = "01a1b240-2928-74b2-80e2-000000000001";
const RUNNING = "01a1b240-2928-74b2-80e2-000000000002";

let root: string;
beforeEach(() => {
	root = mkdtempSync(`${tmpdir()}/queued-notes-`);
	vi.stubEnv("XDG_STATE_HOME", root);
});
afterEach(() => {
	vi.unstubAllEnvs();
	rmSync(root, { recursive: true, force: true });
});

/** A note of the change `id` in a made-up repository. */
const note = (id: string, person?: string): Queued => ({
	change: {
		provider: "delta",
		repo: { key: "delta:quay/wharf" },
		id,
		label: `quay/wharf#${id}`,
	},
	since: "2026-12-16T11:00:00.000Z",
	...(person ? { person } : {}),
});

describe("the note kept of a change", () => {
	it("is none where no session noted it", () => {
		expect(noteOf("quay/wharf#7", new Set())).toBeUndefined();
		keepQueuedIn(queuedFile(GONE), [note("8")]);

		expect(noteOf("quay/wharf#7", new Set())).toBeUndefined();
	});

	it("is one a session that ended left, whatever the label's case", () => {
		keepQueuedIn(queuedFile(GONE), [note("7", "Try it.")]);

		expect(noteOf("Quay/Wharf#7", new Set([RUNNING]))).toEqual({
			file: queuedFile(GONE),
			note: note("7", "Try it."),
			kept: false,
		});
	});

	it("is a running session's own where one keeps it, though an ended one does too", () => {
		keepQueuedIn(queuedFile(GONE), [note("7", "The ended session's.")]);
		keepQueuedIn(queuedFile(RUNNING), [note("7", "The running session's.")]);

		expect(noteOf("quay/wharf#7", new Set([RUNNING]))).toEqual({
			file: queuedFile(RUNNING),
			note: note("7", "The running session's."),
			kept: true,
		});
	});

	it("passes over a file a crash cut short", () => {
		keepQueuedIn(queuedFile(GONE), [note("7")]);
		writeFileSync(queuedFile(RUNNING), "[{");

		expect(noteOf("quay/wharf#7", new Set())?.kept, "the whole file's").toBe(
			false,
		);
	});
});

describe("a note whose landing another session said", () => {
	it("goes from its file, and the rest stay", () => {
		keepQueuedIn(queuedFile(GONE), [note("7"), note("8")]);

		dropNote(queuedFile(GONE), "quay/wharf#7");

		expect(queuedIn(queuedFile(GONE))).toEqual([note("8")]);
	});

	it("takes the file with it where it was the last", () => {
		keepQueuedIn(queuedFile(GONE), [note("7")]);

		dropNote(queuedFile(GONE), "quay/wharf#7");

		expect(noteOf("quay/wharf#7", new Set())).toBeUndefined();
	});
});
