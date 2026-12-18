/**
 * The extension as a session loads it: pi's events handed to it by a
 * stand-in, beside a log in a folder of the test's own.
 */

import {
	mkdirSync,
	mkdtempSync,
	readdirSync,
	rmSync,
	statSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import replySoFarWorkflow, {
	WRITE_EVERY_MS,
} from "../../../extensions/reply-so-far-workflow/index.ts";
import {
	FOLLOWED_FOR_MS,
	layMark,
	markOf,
	readSoFar,
	soFarFile,
	writeSoFar,
} from "../../../lib/internal/logs/so-far.ts";
import { type FakePi, fakePi } from "../../support/fake-pi.ts";

const BEGAN = Date.parse("2026-12-09T10:00:00.000Z");

/** The name of the file the session keeps its message so far in. */
const SO_FAR = "2026-12-09T10-00-00-000Z_s1.so-far.json";

let folder: string;
let log: string;
let pi: FakePi;

/** The session's context, as far as the extension reads it. */
const ctx = () => ({ sessionManager: { getSessionFile: () => log } });

/** Hands the extension one of pi's events. */
async function hear(event: string, said: object = {}): Promise<void> {
	for (const handler of pi.recorded.handlers.get(event) ?? [])
		await handler({ type: event, ...said }, ctx());
}

/** The model's message, written as far as `text`. */
const writing = (text: string) =>
	hear("message_update", {
		message: { role: "assistant", content: [{ type: "text", text }] },
	});

beforeEach(() => {
	vi.useFakeTimers({ toFake: ["Date"] });
	vi.setSystemTime(BEGAN);
	folder = mkdtempSync(join(tmpdir(), "reply-so-far-"));
	log = join(folder, "2026-12-09T10-00-00-000Z_s1.jsonl");
	writeFileSync(log, "{}\n");
	pi = fakePi();
	replySoFarWorkflow(pi);
});

afterEach(() => {
	vi.useRealTimers();
	rmSync(folder, { recursive: true, force: true });
});

describe("a session with no reader following its log", () => {
	it("writes nothing beside it, however much its model writes", async () => {
		for (let at = 0; at < 5; at += 1) {
			await writing(`It ran ${at}`);
			vi.advanceTimersByTime(WRITE_EVERY_MS);
		}

		expect(readdirSync(folder)).toEqual(["2026-12-09T10-00-00-000Z_s1.jsonl"]);
	});

	it("writes nothing once the follower's mark has run out, and takes the mark away", async () => {
		layMark(log, BEGAN - FOLLOWED_FOR_MS);

		await writing("It ran");

		expect(readdirSync(folder)).toEqual(["2026-12-09T10-00-00-000Z_s1.jsonl"]);
	});

	it("stops writing, and takes its file away, once the mark is laid no more", async () => {
		layMark(log, BEGAN);
		await writing("It");
		vi.advanceTimersByTime(FOLLOWED_FOR_MS);

		await writing("It ran");

		expect(readdirSync(folder)).not.toContain(SO_FAR);
	});
});

describe("a session whose log a reader follows", () => {
	beforeEach(() => {
		layMark(log, BEGAN);
	});

	it("writes its message so far, whole, with when it wrote it", async () => {
		await writing("It");
		vi.advanceTimersByTime(WRITE_EVERY_MS);
		await writing("It ran.");

		expect(readSoFar(log)?.soFar).toEqual({
			at: new Date(BEGAN + WRITE_EVERY_MS).toISOString(),
			text: "It ran.",
		});
	});

	it("writes no more than once a second", async () => {
		await writing("It");
		vi.advanceTimersByTime(WRITE_EVERY_MS - 1);
		await writing("It ran.");

		expect(readSoFar(log)?.soFar.text).toBe("It");
	});

	it("says its file is still its own, written anew or not, while its model writes", async () => {
		await writing("It");
		const first = statSync(soFarFile(log)).ino;
		vi.advanceTimersByTime(WRITE_EVERY_MS);

		await writing("It");

		// The same file, not written again, with a later time on it.
		expect(statSync(soFarFile(log)).ino).toBe(first);
		expect(statSync(soFarFile(log)).mtimeMs).toBe(BEGAN + WRITE_EVERY_MS);
	});

	it("goes on through a mark another follower lifted as it left", async () => {
		await writing("It");
		rmSync(markOf(log));
		vi.advanceTimersByTime(WRITE_EVERY_MS);

		await writing("It ran.");

		expect(readSoFar(log)?.soFar.text).toBe("It ran.");
	});

	it("writes nothing of a person's message, or of one with nothing in it yet", async () => {
		await hear("message_update", {
			message: { role: "user", content: [{ type: "text", text: "Go" }] },
		});
		await hear("message_update", {
			message: { role: "assistant", content: [] },
		});

		expect(readdirSync(folder)).not.toContain(SO_FAR);
	});

	it.each([
		["the message lands", "message_end", { message: { role: "assistant" } }],
		["the run is stopped", "agent_settled", { aborted: true }],
		["the run ends", "agent_end", { messages: [] }],
		["the session parks or quits", "session_shutdown", { reason: "quit" }],
		["the session reloads", "session_shutdown", { reason: "reload" }],
	])("takes its file away when %s", async (_when, event, said) => {
		await writing("It");

		await hear(event, said);

		expect(readdirSync(folder)).not.toContain(SO_FAR);
	});

	it("keeps its file through a tool's answer landing mid-run", async () => {
		await writing("It");

		await hear("message_end", { message: { role: "toolResult" } });

		expect(readSoFar(log)?.soFar.text).toBe("It");
	});

	it("writes its next message at once, however soon after the last landed", async () => {
		await writing("It ran.");
		await hear("message_end", { message: { role: "assistant" } });

		await writing("Next");

		expect(readSoFar(log)?.soFar.text).toBe("Next");
	});

	it("takes away at its start a file an earlier run of it left", async () => {
		writeSoFar(log, { at: "2026-12-09T09:00:00.000Z", text: "Left" });

		await hear("session_start", { reason: "resume" });

		expect(readdirSync(folder)).not.toContain(SO_FAR);
	});

	it("carries on where its file can't be written, and writes once it can", async () => {
		// A folder stands where the file is written before its rename.
		mkdirSync(`${soFarFile(log)}.part`);

		await writing("It");
		expect(readdirSync(folder)).not.toContain(SO_FAR);
		rmSync(`${soFarFile(log)}.part`, { recursive: true });
		vi.advanceTimersByTime(WRITE_EVERY_MS);
		await writing("It ran.");

		expect(readSoFar(log)?.soFar.text).toBe("It ran.");
	});
});
