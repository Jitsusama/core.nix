/**
 * A session's pi says how its log is rolled for a carry: what a carry
 * of the session is handed is the fresh log a rollover would write,
 * with what each extension gathers for it on the session's own bus,
 * and only for a machine that says it lays the whole log that follows.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { SessionManager } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import rolloverWorkflow from "../../../extensions/rollover-workflow/index.ts";
import { rollsFor } from "../../../lib/internal/carry/rolls-here.ts";
import { ROLLOVER_CARRY } from "../../../lib/internal/session/rollover.ts";
import {
	BEHIND_CARRY,
	START_BEHIND,
} from "../../../lib/internal/session/start-behind.ts";
import { type FakePi, fakePi } from "../../support/fake-pi.ts";

/** A machine's word that its arrival lays a rolled log's parent. */
const LAYS = '{"takes":1,"sessionParent":true}';

let dir: string;
let pi: FakePi;

beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "rolls-for-carry-"));
	pi = fakePi({
		getThinkingLevel: () => "high",
		setThinkingLevel: () => {},
		setModel: async () => true,
	});
	rolloverWorkflow(pi);
});

afterEach(async () => {
	await said("session_shutdown", {});
	rmSync(dir, { recursive: true, force: true });
});

/** Say one of pi's events to the extension, for `sessions` where given. */
async function said(name: string, event: object, sessions?: SessionManager) {
	const ctx = {
		hasUI: true,
		sessionManager: sessions,
		model: { provider: "anthropic", id: "claude" },
		modelRegistry: { find: () => undefined },
		ui: { notify: () => {}, setStatus: () => {} },
	};
	for (const handler of pi.recorded.handlers.get(name) ?? []) {
		await handler(event, ctx);
	}
}

const typed = (text: string) => ({
	role: "user" as const,
	content: text,
	timestamp: 1,
});

/** A session whose compaction kept its last line, started under the extension. */
async function started(): Promise<SessionManager> {
	const sessions = SessionManager.create(dir, dir);
	sessions.appendMessage(typed("early"));
	const kept = sessions.appendMessage(typed("kept"));
	sessions.appendCompaction("early work", kept, 100);
	await said("session_start", { reason: "startup" }, sessions);
	return sessions;
}

describe("a session's roll as a carry is handed it", () => {
	it("is the fresh log a rollover writes, its record naming the parent the carry gives and holding what the session's bus gathered", async () => {
		const sessions = await started();
		pi.events.on(ROLLOVER_CARRY, (data) => {
			(data as { carried: Record<string, unknown> }).carried.gathered = 7;
		});

		const { rolls } = rollsFor(sessions, "skiff", LAYS);
		const rolled = rolls?.roll("/store/log.jsonl.parent");

		expect(rolled?.record.parentSession).toBe("/store/log.jsonl.parent");
		expect(rolled?.record.carried).toMatchObject({ gathered: 7 });
		const texts = rolled?.entries.flatMap((entry) => {
			const message = entry.message as { content?: unknown } | undefined;
			return typeof message?.content === "string" ? [message.content] : [];
		});
		expect(texts, "only what the compaction kept").toEqual(["kept"]);
	});

	it("keeps who the session's node said is behind its start, which the node where it lands can't say", async () => {
		const launched = { at: 1, words: "c".repeat(64), from: "tern" };
		const sessions = await started();
		sessions.appendCustomEntry(START_BEHIND, launched);

		const { rolls } = rollsFor(sessions, "skiff", LAYS);
		const rolled = rolls?.roll("/store/log.jsonl.parent");

		expect(rolled?.record.carried).toMatchObject({
			[BEHIND_CARRY]: launched,
		});
	});

	it("is handed for no machine that doesn't say it lays the parent, which is named as laying none where it gave a word, and for no session whose pi has closed", async () => {
		const sessions = await started();

		expect(rollsFor(sessions, "skiff", undefined), "no word").toEqual({});
		expect(rollsFor(sessions, "skiff", '{"takes":1}'), "an older word").toEqual(
			{ laysNone: "skiff" },
		);
		await said("session_shutdown", {});
		expect(rollsFor(sessions, "skiff", LAYS), "closed").toEqual({});
	});

	it("is nothing where the session never compacted, so its log goes whole", async () => {
		const sessions = SessionManager.create(dir, dir);
		sessions.appendMessage(typed("only"));
		await said("session_start", { reason: "startup" }, sessions);

		expect(rollsFor(sessions, "skiff", LAYS).rolls?.roll("/p")).toBeUndefined();
	});
});
