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

import { describe, expect, it } from "vitest";
import { boundWithNoScreen } from "../../../lib/internal/session/no-screen.ts";
import type { WantEvent } from "../../../lib/internal/session/wants.ts";
import { hearWants } from "../../support/heard-wants.ts";
import { askTool, eachCaseAttended, NO_SCREEN } from "./asked.ts";

const SCOPE = {
	id: "scope",
	prompt: "Which scope?",
	options: [
		{ value: "small", label: "Small" },
		{ value: "large", label: "Large" },
	],
};

let heard: WantEvent[] = [];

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
		NO_SCREEN,
	);
	return result.content[0]?.text ?? "";
}

/** What the session's want says now, or null where none stands. */
const said = (): string | null => heard.at(-1)?.said ?? null;

eachCaseAttended("ask-stopped-", () => {
	heard = hearWants();
	boundWithNoScreen();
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
