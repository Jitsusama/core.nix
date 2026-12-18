/**
 * The mark a session keeps in the launcher while it refuses calls for
 * a panel left unanswered: the panel's own want ends with the panel,
 * so without it a person at work elsewhere has nothing saying this
 * session needs them. It comes down when they are seen, not at the
 * next call (the third round on #2733).
 */

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { approvalUnder } from "../../../lib/guardian/apply.ts";
import { TAKEN_BACK_AFTER_MS } from "../../../lib/guardian/unanswered.ts";
import {
	comeBack,
	goAway,
	sawTyping,
} from "../../../lib/internal/away/state.ts";
import { sessionWants } from "../../../lib/internal/session/wants.ts";
import { type HeardInWindow, watchedSession } from "./watched-session.ts";

const GUARD = "t-mark";
const MINUTE = 60_000;
const FOCUS_LEAVING = "\x1b[O";

/** Ends the session a case started. */
let leave: () => void;
/** What the terminal sends the session's window. */
let heardInWindow: HeardInWindow;

/** Cases run, each a day on: the window's last key outlives a case. */
let cases = 0;

beforeEach(() => {
	cases += 1;
	leave = watchedSession(GUARD, Date.UTC(2031, 5, cases), (heard) => {
		heardInWindow = heard;
	});
});

afterEach(() => {
	leave();
});

/** Asks under the guard with a panel nobody answers. */
function asked(): Promise<unknown> {
	const approval = approvalUnder(GUARD, "Send", () => "hi");
	if (approval.kind !== "ask") throw new Error(`it ${approval.kind}, not ask`);
	return approval.asked((closer) => {
		closer.shown?.();
		return new Promise<null>((resolve) => {
			closer.signal.addEventListener("abort", () => resolve(null));
		});
	});
}

/** A panel raised and left for its ten minutes. */
async function leftUnanswered(): Promise<void> {
	const first = asked();
	await vi.advanceTimersByTimeAsync(TAKEN_BACK_AFTER_MS);
	await first;
}

/** Whether the launcher is told this session waits on the person. */
const marked = () => sessionWants().stands?.("approval");

describe("a session refusing calls for a panel left unanswered", () => {
	it("stays marked as wanting the person for as long as it refuses", async () => {
		expect(marked(), "before any panel").toBe(false);
		await leftUnanswered();
		expect(marked(), "its panel's own want ended with the panel").toBe(true);

		await asked();

		expect(marked(), "after a call it refused").toBe(true);
	});

	it.each([
		["a key is pressed in the window", () => heardInWindow("a")],
		["they type a line", () => sawTyping(new Date())],
		[
			"they end an absence, wherever they said so",
			() => {
				goAway("finish the plan");
				comeBack();
			},
		],
	])("loses the mark once %s, before any call asks again", async (_, seen) => {
		await leftUnanswered();
		await vi.advanceTimersByTimeAsync(MINUTE);

		seen();

		expect(marked(), "with them back").toBe(false);
	});

	// A session that reloads onto this code keeps an older copy's wants,
	// which can't raise one beneath (the second round on #2751).
	it("is marked, and loses the mark, where its wants are an older copy's", async () => {
		const wants = sessionWants() as { raiseBeneath?: unknown };
		const beneath = wants.raiseBeneath;
		wants.raiseBeneath = undefined;
		try {
			await leftUnanswered();
			expect(marked(), "raised the older way").toBe(true);

			await vi.advanceTimersByTimeAsync(MINUTE);
			sawTyping(new Date());

			expect(marked(), "with them back").toBe(false);
		} finally {
			wants.raiseBeneath = beneath;
		}
	});

	it("keeps the mark for what the window hears that is no person", async () => {
		await leftUnanswered();
		await vi.advanceTimersByTimeAsync(MINUTE);

		heardInWindow(FOCUS_LEAVING);

		expect(marked(), "focus leaving is nobody arriving").toBe(true);
	});

	it("keeps the mark for a line typed before the panel went unanswered", async () => {
		const first = asked();
		await vi.advanceTimersByTimeAsync(MINUTE);
		sawTyping(new Date());
		await vi.advanceTimersByTimeAsync(TAKEN_BACK_AFTER_MS);
		await first;

		expect(marked(), "an earlier line is nobody back").toBe(true);
	});

	// Words from the launcher count from when they were written, and a
	// session parked or restarting takes them late.
	it("keeps the mark for words written before the panel went unanswered and taken after", async () => {
		await leftUnanswered();
		await vi.advanceTimersByTimeAsync(MINUTE);

		sawTyping(new Date(Date.now() - 20 * MINUTE));

		expect(marked(), "words from before are nobody back").toBe(true);
	});
});
