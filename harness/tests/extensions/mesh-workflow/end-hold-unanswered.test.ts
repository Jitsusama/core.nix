/**
 * The gate before another session's hold is ended is taken back when
 * nobody answers, and the hold stands
 * (lib/guardian/unanswered.ts says the whole of the cure).
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import {
	afterEach,
	beforeAll,
	beforeEach,
	describe,
	expect,
	it,
	vi,
} from "vitest";
import { confirmEnd } from "../../../extensions/mesh-workflow/end-hold.ts";
import {
	resetUnanswered,
	TAKEN_BACK_AFTER_MS,
} from "../../../lib/guardian/unanswered.ts";
import { goAway, resetAway } from "../../../lib/internal/away/state.ts";
import {
	declareGuards,
	GUARDS,
} from "../../../lib/internal/guardian/guards.ts";
import {
	boundWithNoScreen,
	forgetNoScreen,
} from "../../../lib/internal/session/no-screen.ts";
import type { Message } from "../../../lib/mesh/message.ts";

/** A ctx whose panel nobody answers. */
const unanswered = {
	hasUI: true,
	ui: { setStatus: () => {}, custom: () => new Promise(() => {}) },
} as unknown as ExtensionContext;

const HOLD: Message = {
	v: 1,
	id: "01JE0000000000000000000000",
	at: "2026-12-03T20:00:00.000Z",
	from: "AAAAAA",
	to: ["#machine"],
	intent: "hold",
	text: "hold before the reboot",
	pid: 1,
};

beforeAll(() => declareGuards(GUARDS.meshEndHold));

beforeEach(() => {
	vi.useFakeTimers();
	resetAway();
	resetUnanswered();
});

afterEach(() => {
	vi.useRealTimers();
	resetAway();
	resetUnanswered();
	forgetNoScreen();
});

describe("the gate before a hold is ended, nobody answering", () => {
	it("leaves the hold standing after ten minutes, and says why", async () => {
		const confirming = confirmEnd(unanswered, HOLD, "the reboot is done", []);
		await vi.advanceTimersByTimeAsync(TAKEN_BACK_AFTER_MS);

		expect(await confirming).toContain(
			"nobody answered its panel in ten minutes",
		);
	});

	it("is taken back at once when the session goes away, and held for the return", async () => {
		const confirming = confirmEnd(unanswered, HOLD, "the reboot is done", []);
		// A turn of the queue first, so the panel stands when they go.
		await vi.advanceTimersByTimeAsync(0);
		goAway("finish the plan");

		expect(await confirming).toContain("Held as #1");
	});
});

describe("the gate before a hold is ended, with no screen to ask on", () => {
	/** A ctx with no interface, as a subagent's or a no-screen session's. */
	const noScreen = { hasUI: false } as unknown as ExtensionContext;

	it("says the session has nobody to ask", async () => {
		expect(await confirmEnd(noScreen, HOLD, "the reboot is done", [])).toBe(
			"only AAAAAA may end [01JE0000000000000000000000] unless the person confirms it, and this session has nobody to ask. Ask AAAAAA to answer its hold instead.",
		);
	});

	// Its person reads it from a window that is not pi's, so somebody is
	// there to ask: what is missing is a way to put this to them.
	it("says a session bound with no screen of pi's can't ask there, and to say so in its reply", async () => {
		boundWithNoScreen();

		expect(await confirmEnd(noScreen, HOLD, "the reboot is done", [])).toBe(
			"only AAAAAA may end [01JE0000000000000000000000] unless the person confirms it, and this session has no screen of pi's to ask it on: so far only a question with its choices is answered from the window that reads it. Ask AAAAAA to answer its hold instead, or say in your reply what waits on their yes and why.",
		);
	});
});
