/**
 * `ask` in a session started as a rehearsal: the question stands as
 * a rehearsal's want whatever the shell says of the person, and one
 * nobody answers comes down, never onto the person's look list.
 */

import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { PARK_AFTER_MS } from "../../../extensions/ask-workflow/parking.ts";
import { stateDir } from "../../../lib/internal/paths.ts";
import { boundWithNoScreen } from "../../../lib/internal/session/no-screen.ts";
import {
	forgetRehearsal,
	learnRehearsal,
	REHEARSAL,
} from "../../../lib/internal/session/rehearsal.ts";
import type { WantEvent } from "../../../lib/internal/session/wants.ts";
import { looksIn } from "../../../lib/mesh/looks/looks.ts";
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

/** `ask` as a call under a signal calls it. */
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

/** The shell says the person's screen is locked. */
const locked = (): void =>
	writeFileSync(
		join(String(process.env.XDG_RUNTIME_DIR), "quickshell-locked"),
		"locked\n",
	);

/** The looks kept for the person. */
const looks = () => looksIn(stateDir("looks"));

/** Start this case's session as a rehearsal. */
const rehearsing = () =>
	learnRehearsal(
		{ MYCELIUM_WORKER_SOCKET: "/run/mycelium/worker.sock" },
		async () => true,
	);

eachCaseAttended("ask-rehearsal-", () => {
	forgetRehearsal();
	heard = hearWants();
	boundWithNoScreen();
});

afterEach(() => {
	vi.useRealTimers();
	forgetRehearsal();
});

describe("ask in a session started as a rehearsal", () => {
	// The control: any other session's question is parked at once.
	it("is parked on the look list where the session is none and the screen is locked", async () => {
		locked();

		const answer = await asked(new AbortController().signal);

		expect(answer).toContain("Parked, unanswered");
		expect(looks()).toHaveLength(1);
	});

	it("stands as a rehearsal's want while the screen is locked, and lays no look", async () => {
		await rehearsing();
		locked();
		const call = new AbortController();

		const answer = asked(call.signal);
		await expect.poll(() => heard.at(-1)?.said ?? null).toBe("Which scope?");

		expect(heard.at(-1)).toMatchObject({ kind: "question", rehearsal: true });
		expect(looks()).toEqual([]);
		call.abort();
		expect(await answer).toContain("the call that asked was stopped");
	});

	it("comes down once nobody has answered it, kept for no person", async () => {
		await rehearsing();
		vi.useFakeTimers({
			toFake: ["setTimeout", "clearTimeout", "setInterval", "clearInterval"],
		});

		const answer = asked(new AbortController().signal);
		await vi.advanceTimersByTimeAsync(PARK_AFTER_MS);

		const said = await answer;
		expect(said).toContain("Not parked");
		expect(said).toContain(REHEARSAL);
		expect(looks()).toEqual([]);
		expect(heard.at(-1)?.said ?? null, "the want came down").toBeNull();
	});
});
