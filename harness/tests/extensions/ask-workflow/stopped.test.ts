/**
 * A question whose call is stopped comes down with the call.
 *
 * A script in the background that asks the person something holds
 * the question as its own: on 17 December a guard's panel a stopped
 * script had asked stood on the person's list for 149 seconds after
 * the stop, and `ask` read its call's signal no more than the guard
 * did. A question a stopped call asked is taken back in that second,
 * and its caller is told so, never that the person cancelled.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { resetAway } from "../../../lib/internal/away/state.ts";
import { forgetNoPerson } from "../../../lib/internal/session/no-person.ts";
import { boundWithNoScreen } from "../../../lib/internal/session/no-screen.ts";
import type { WantEvent } from "../../../lib/internal/session/wants.ts";
import { forgetHeard, hearWants } from "../../support/heard-wants.ts";
import { askTool } from "./asked.ts";

const SCOPE = {
	id: "scope",
	prompt: "Which scope?",
	options: [
		{ value: "small", label: "Small" },
		{ value: "large", label: "Large" },
	],
};

/** A theme that colours nothing. */
const plain = {
	fg: (_role: string, text: string) => text,
	bg: (_role: string, text: string) => text,
	bold: (text: string) => text,
	italic: (text: string) => text,
	underline: (text: string) => text,
	strikethrough: (text: string) => text,
};

let heard: WantEvent[] = [];
let scratch: string;

/** `ask` as a call under a signal calls it, which the shared stand-in never is. */
interface SignalledTool {
	execute(
		id: string,
		params: unknown,
		signal: AbortSignal,
		onUpdate: undefined,
		ctx: unknown,
	): Promise<{ content: { type: string; text: string }[] }>;
}

/** What `ask` answers a call under `signal`, in a session with no interface. */
async function asked(signal: AbortSignal): Promise<string> {
	const tool = askTool() as unknown as SignalledTool;
	const result = await tool.execute(
		"t1",
		{ questions: [SCOPE] },
		signal,
		undefined,
		{
			hasUI: false,
			ui: { theme: plain },
			sessionManager: { getSessionId: () => "s-1" },
		},
	);
	return result.content[0]?.text ?? "";
}

/** What the session's want says now, or null where none stands. */
const said = (): string | null => heard.at(-1)?.said ?? null;

beforeEach(() => {
	scratch = mkdtempSync(join(tmpdir(), "ask-stopped-"));
	vi.stubEnv("XDG_RUNTIME_DIR", scratch);
	vi.stubEnv("XDG_STATE_HOME", join(scratch, "state"));
	resetAway();
	forgetNoPerson();
	heard = hearWants();
	boundWithNoScreen();
});

afterEach(() => {
	forgetHeard();
	vi.unstubAllEnvs();
	rmSync(scratch, { recursive: true, force: true });
});

describe("a question whose call is stopped", () => {
	it("comes down in that second, and its caller is told it was taken back", async () => {
		const call = new AbortController();
		const answer = asked(call.signal);
		await expect.poll(said).toBe("Which scope?");

		call.abort();

		expect(said(), "the question still stood").toBeNull();
		expect(await answer).toBe(
			"Not answered: the call that asked was stopped while its questions stood, so they were taken back and the user is asked nothing. Ask again if they are still wanted.",
		);
	});

	it("asks nothing where the call was stopped before it asked", async () => {
		const call = new AbortController();
		call.abort();

		expect(await asked(call.signal)).toContain(
			"the call that asked was stopped",
		);
		expect(said()).toBeNull();
	});
});
