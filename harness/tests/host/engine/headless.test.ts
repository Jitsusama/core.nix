/**
 * The journal's line for an error a headless conversation's extension
 * threw: the extension and its event, then the extension's own stack when
 * pi kept one, and its message when not. And that binding a conversation
 * headless marks its session as drawing nothing, before any extension of
 * it is bound, so the first panel one raises is said rather than dropped:
 * that conversation alone, read from inside it, as a host holds many.
 * And that what such a conversation throws where nothing caught it is
 * contained as its own, so the host it shares doesn't stop for it.
 */
import { afterEach, describe, expect, it } from "vitest";
import {
	bindHeadless,
	extensionErrorLine,
	headlessFaults,
} from "../../../host/engine/headless.ts";
import type { AgentSessionRuntime } from "../../../host/engine/pi-session.ts";
import { withSession } from "../../../lib/core/session/index.ts";
import {
	drawsNothing,
	forgetNoScreen,
} from "../../../lib/internal/session/no-screen.ts";
import { installTestHost } from "../../support/session-host.ts";

afterEach(() => {
	forgetNoScreen();
});

/** A conversation's runtime, saying what `read` answers as its extensions are bound. */
function conversation(sessionId: string, read: () => void) {
	return {
		session: { sessionId, bindExtensions: async () => read() },
	} as unknown as AgentSessionRuntime;
}

describe("bindHeadless", () => {
	// A host is the only place a conversation is bound so, and there the
	// mark is kept by conversation: written by its id, read from inside it.
	it("marks the conversation it binds, read from inside it, and no other", async () => {
		const installed = installTestHost();
		try {
			const host = { close: async () => {}, reload: async () => {} };
			const marked: boolean[] = [];
			const ctx = { sessionManager: { getSessionId: () => "a" } };

			await bindHeadless(
				conversation("a", () => marked.push(withSession("a", drawsNothing))),
				host,
				() => {},
			);

			expect(marked, "before its extensions are bound").toEqual([true]);
			expect(withSession("a", drawsNothing), "once it is bound").toBe(true);
			expect(drawsNothing(ctx), "named by its context too").toBe(true);
			expect(withSession("b", drawsNothing), "one beside it").toBe(false);
			await installed.host.close("a", "done");
			expect(withSession("a", drawsNothing), "gone with it").toBe(false);
		} finally {
			installed.dispose();
		}
	});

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

describe("headlessFaults", () => {
	// A screen contains its conversation's throw; one bound with no
	// interface had nothing to, so in a host with screens its throw would
	// have parked every conversation and stopped the host.
	it("contains the throw of a conversation bound here, reporting the first two", async () => {
		const host = { close: async () => {}, reload: async () => {} };
		const reported: unknown[] = [];
		const faults = headlessFaults((error) => reported.push(error));
		await bindHeadless(
			conversation("faulting", () => {}),
			host,
			() => {},
			faults,
		);
		const thrown = new Error("a timer of its own");

		const contained = [1, 2, 3].map(() => faults.faulted("faulting", thrown));

		expect(contained, "each is its own to contain").toEqual([true, true, true]);
		expect(reported).toHaveLength(2);
		expect(reported[0]).toMatchObject({
			message:
				"Conversation faulting, which has no screen, threw where nothing caught it; it and the host carry on",
			cause: thrown,
		});
	});

	it("leaves one it never bound to whatever else contains it", () => {
		const reported: unknown[] = [];
		const faults = headlessFaults((error) => reported.push(error));

		expect(
			faults.faulted("never-bound", new Error("x")),
			"not bound here",
		).toBe(false);
		expect(reported).toEqual([]);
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
