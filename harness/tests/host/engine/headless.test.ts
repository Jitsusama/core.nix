/**
 * The journal's line for an error a headless conversation's extension
 * threw: the extension and its event, then the extension's own stack when
 * pi kept one, and its message when not. And that binding a conversation
 * headless marks its session as drawing nothing, before any extension of
 * it is bound, so the first panel one raises is said rather than dropped.
 */
import { afterEach, describe, expect, it } from "vitest";
import {
	bindHeadless,
	extensionErrorLine,
} from "../../../host/engine/headless.ts";
import type { AgentSessionRuntime } from "../../../host/engine/pi-session.ts";
import {
	drawsNothing,
	forgetNoScreen,
} from "../../../lib/internal/session/no-screen.ts";

afterEach(() => {
	forgetNoScreen();
});

describe("bindHeadless", () => {
	it("marks the session as drawing nothing before its extensions are bound", async () => {
		const marked: boolean[] = [];
		const runtime = {
			session: {
				sessionId: "conversation-1",
				bindExtensions: async () => {
					marked.push(drawsNothing());
				},
			},
		} as unknown as AgentSessionRuntime;
		const host = { close: async () => {}, reload: async () => {} };

		expect(drawsNothing(), "a session is not so until bound so").toBe(false);
		await bindHeadless(runtime, host, () => {});

		expect(marked).toEqual([true]);
	});
});

describe("extensionErrorLine", () => {
	it("names the extension and its event, then its own stack", () => {
		expect(
			extensionErrorLine({
				extensionPath: "/x/quest-workflow/index.ts",
				event: "session_start",
				error: "boom",
				stack: "Error: boom\n    at start (/x/quest-workflow/index.ts:4:9)",
			}),
		).toBe(
			"Extension error (/x/quest-workflow/index.ts, session_start): Error: boom\n    at start (/x/quest-workflow/index.ts:4:9)",
		);
	});

	it("says the message when pi kept no stack", () => {
		expect(
			extensionErrorLine({
				extensionPath: "/x/park-workflow/index.ts",
				event: "turn_end",
				error: "the record is gone",
			}),
		).toBe(
			"Extension error (/x/park-workflow/index.ts, turn_end): the record is gone",
		);
	});
});
