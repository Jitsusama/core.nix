/**
 * `ask` whose one question the person clears from away, giving no yes
 * and no no: the panel comes down and the call returns saying so, so
 * its session goes on by another road. A clearing is taken only where
 * this machine's node vouched it was given at a window of the person's
 * own, and one that came for a question already cleared did nothing.
 * The node and that window are stood in for by what they would send.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { resetAway } from "../../../lib/internal/away/state.ts";
import { forgetNoPerson } from "../../../lib/internal/session/no-person.ts";
import { boundWithNoScreen } from "../../../lib/internal/session/no-screen.ts";
import { UNVOUCHED } from "../../../lib/internal/session/took.ts";
import type { WantEvent } from "../../../lib/internal/session/wants.ts";
import {
	answerStanding,
	forgetHeard,
	hearWants,
	type StandingWant,
	standingWant,
} from "../../support/heard-wants.ts";
import { askedOf, askTool } from "./asked.ts";

const SCOPE = {
	id: "scope",
	prompt: "Which scope?",
	recommended: "large",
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

const CLEARED = { cleared: true } as const;

/** A session with no screen of pi's, as `ask` is handed one. */
const NO_SCREEN = {
	hasUI: false,
	ui: { theme: plain },
	sessionManager: { getSessionId: () => "s-1" },
};

let heard: WantEvent[] = [];
let scratch: string;

/** What `ask` answers its caller for one question, in a session with no screen. */
function asked(): Promise<string> {
	boundWithNoScreen();
	return askedOf([SCOPE], NO_SCREEN);
}

/** The want standing, once one is said. */
async function standing(): Promise<StandingWant> {
	await expect.poll(() => heard.at(-1)?.said ?? null).not.toBeNull();
	return standingWant(heard);
}

beforeEach(() => {
	scratch = mkdtempSync(join(tmpdir(), "ask-cleared-"));
	vi.stubEnv("XDG_RUNTIME_DIR", scratch);
	vi.stubEnv("XDG_STATE_HOME", join(scratch, "state"));
	resetAway();
	forgetNoPerson();
	heard = hearWants();
});

afterEach(() => {
	forgetHeard();
	vi.unstubAllEnvs();
	rmSync(scratch, { recursive: true, force: true });
});

describe("ask whose question the person clears from away", () => {
	it("says on its row that its panel takes a clearing", async () => {
		const answer = asked();

		expect((await standing()).ask).toMatchObject({ clears: true });

		answerStanding(heard, { value: "large" });
		await answer;
	});

	it("returns that it was cleared by the person, no yes and no no, and how to go on", async () => {
		const answer = asked();
		await standing();

		expect(answerStanding(heard, CLEARED), "taken").toBe(true);

		const told = await answer;
		expect(told).toMatch(/^Cleared by the person: no yes and no no\./u);
		expect(told).toContain("take no recommendation");
		expect(told).toContain("Go on by a road that does not need it");
		expect(told, "nothing reads as an answer").not.toContain("user selected");
		expect(heard.at(-1)?.said, "its row is lowered").toBeNull();
	});

	it("keeps with its result that it was cleared, and no answer", async () => {
		boundWithNoScreen();
		const result = askTool().execute(
			"t1",
			{ questions: [SCOPE] },
			undefined,
			undefined,
			NO_SCREEN,
		);
		await standing();

		answerStanding(heard, CLEARED);

		expect(await result).toMatchObject({
			details: { answers: [], cancelled: true, cleared: true },
		});
	});

	it.each([
		["a terminal the node proved a login for", { asked: {} }],
		["a page", { asked: { surface: "launcher" }, page: true as const }],
		["nobody the node vouched for", {}],
	])(
		"takes no clearing given by %s: the question stands and a pick answers it",
		async (_who, giver) => {
			const answer = asked();
			await standing();

			expect(answerStanding(heard, CLEARED, giver)).toBe(UNVOUCHED);
			expect(standingWant(heard).ask?.choices, "it stands").toHaveLength(2);

			answerStanding(heard, { value: "small" });
			await expect(answer).resolves.toBe("Q1: user selected: 1. Small");
		},
	);

	it("gives a clearing that came once it was cleared to nothing: its row had ended", async () => {
		const answer = asked();
		const want = await standing();
		answerStanding(heard, CLEARED);

		expect(answerStanding([want], CLEARED), "taken").toBe(false);
		expect(await answer).toMatch(/^Cleared by the person/u);
	});
});
