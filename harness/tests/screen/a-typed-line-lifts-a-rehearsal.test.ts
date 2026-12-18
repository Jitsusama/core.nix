/**
 * A line typed in a rehearsal's window, in real pi.
 *
 * What lifts a rehearsal's word (`extensions/away-workflow/rehearsal.ts`)
 * rests on what pi says of a line: that one sent by its editor comes
 * from `interactive`, and that the hooks hear it in the order they were
 * added. Only real pi shows both. Here pi's own editor and keys carry
 * the line, in a session whose node says it was started as a rehearsal,
 * and the log pi keeps is read back: the lift is said once, ahead of the
 * line's own typed mark, and the session is a rehearsal no longer.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { learnsStart } from "../../extensions/away-workflow/rehearsal.ts";
import {
	TYPED_ENTRY,
	timeCalls,
} from "../../extensions/observability-workflow/timing.ts";
import { forgetNoPerson } from "../../lib/internal/session/no-person.ts";
import {
	forgetRehearsal,
	REHEARSAL_ENTRY,
	REHEARSAL_LIFTED_ENTRY,
	rehearsalHere,
} from "../../lib/internal/session/rehearsal.ts";
import { bootPi, type PiSession, screenUntil } from "./pi-session.ts";

vi.setConfig({ testTimeout: 30_000 });

/** A machine whose node can be asked of a start. */
const ROOM = { MYCELIUM_WORKER_SOCKET: "/run/mycelium/worker.sock" };

/** The entries this reads, of all the log holds. */
const READ: ReadonlySet<string> = new Set([
	REHEARSAL_ENTRY,
	REHEARSAL_LIFTED_ENTRY,
	TYPED_ENTRY,
]);

let pi: PiSession | undefined;

/**
 * What a start learns of itself, from a node that says it is a
 * rehearsal, then the log's mark of each typed line, as pi loads the
 * two; with no prompt on a command line of either's.
 */
function rehearsal(api: ExtensionAPI): void {
	learnsStart(
		api,
		ROOM,
		async () => false,
		async () => true,
		[],
	);
	timeCalls(api, []);
}

/** The custom types the log holds of those read here, in order. */
function logged(session: PiSession): string[] {
	return session.runtime.session.sessionManager
		.getEntries()
		.flatMap((entry) =>
			entry.type === "custom" && READ.has(entry.customType)
				? [entry.customType]
				: [],
		);
}

/** A process just started: nothing learnt, no start's prompt read. */
function fresh(): void {
	forgetRehearsal();
	forgetNoPerson();
	for (const kept of [
		"agentic-harness.pi/first-prompt",
		"agentic-harness.pi/start-prompts-left",
		"agentic-harness.pi/start-prompts-left-to-lift",
	]) {
		delete (globalThis as Record<symbol, unknown>)[Symbol.for(kept)];
	}
}

beforeEach(fresh);

afterEach(async () => {
	await pi?.stop();
	pi = undefined;
	fresh();
	vi.restoreAllMocks();
});

describe("a line typed in a rehearsal's window", () => {
	it("lifts the word before the line's own mark, once", async () => {
		vi.spyOn(console, "error").mockImplementation(() => {});
		const session = await bootPi({ extensions: [rehearsal] });
		pi = session;
		await screenUntil("the start to learn its word", () => rehearsalHere());
		expect(logged(session)).toEqual([REHEARSAL_ENTRY]);
		session.answer("MARK-first reply", "MARK-second reply");

		await session.prompt("this one is mine");
		await screenUntil("the reply", () => session.onScreen("MARK-first"));

		expect(rehearsalHere(), "a rehearsal no longer").toBe(false);
		expect(logged(session)).toEqual([
			REHEARSAL_ENTRY,
			REHEARSAL_LIFTED_ENTRY,
			TYPED_ENTRY,
		]);

		await session.prompt("and another");
		await screenUntil("the reply", () => session.onScreen("MARK-second"));

		expect(logged(session), "one entry, however many lines").toEqual([
			REHEARSAL_ENTRY,
			REHEARSAL_LIFTED_ENTRY,
			TYPED_ENTRY,
			TYPED_ENTRY,
		]);
	});
});
