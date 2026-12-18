/**
 * The mark a session keeps in the launcher while it refuses calls for
 * a panel left unanswered: the panel's own want ends with the panel,
 * so without it a person at work elsewhere has nothing saying this
 * session needs them. It comes down when they are seen, not at the
 * next call (the third round on #2733).
 */

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { approvalUnder } from "../../../lib/guardian/apply.ts";
import {
	settleUnanswered,
	TAKEN_BACK_AFTER_MS,
} from "../../../lib/guardian/unanswered.ts";
import {
	comeBack,
	goAway,
	hearLines,
	restore,
	sawTyping,
} from "../../../lib/internal/away/state.ts";
import { sessionWants } from "../../../lib/internal/session/wants.ts";
import { watchKeys } from "../../../lib/ui/dock.ts";
import {
	type HeardInWindow,
	type WatchedSession,
	watchedSession,
} from "./watched-session.ts";

const GUARD = "t-mark";
const MINUTE = 60_000;
const FOCUS_LEAVING = "\x1b[O";

/** Ends the session a case started. */
let leave: WatchedSession;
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

/**
 * A reload ends a session and starts it in one process: the window's
 * watch stops at the end and begins again at the start, and between
 * them no copy watches. What a panel left unanswered began is
 * forgotten where nothing could see the person, so it is asked here
 * whether that gap forgets it. It doesn't, where the session hears
 * their lines: that is said at each start and taken back by no end,
 * so it holds through the gap.
 */
describe("a session refusing calls, between a reload's end and its start", () => {
	/** What reaches the refusing while no copy watches the window. */
	const GAP: readonly (readonly [string, () => void])[] = [
		["it is asked whether they were seen", settleUnanswered],
		[
			"the start puts back an absence that was none",
			() => restore({ held: [], decided: [] }),
		],
		[
			"words written before the panel are taken",
			() => sawTyping(new Date(Date.now() - 20 * MINUTE)),
		],
	];

	it.each(GAP)(
		"keeps the mark, and refuses at once after, where %s",
		async (_, reached) => {
			await leftUnanswered();
			await vi.advanceTimersByTimeAsync(MINUTE);
			leave.unwatch();

			reached();

			expect(marked(), "with no copy watching").toBe(true);
			const unwatch = watchKeys(
				{ hasUI: true, ui: { onTerminalInput: () => () => {} } } as never,
				settleUnanswered,
			);
			try {
				expect(await asked(), "the next call").toMatchObject({
					takenBack: expect.anything(),
				});
				expect(marked(), "watched again").toBe(true);
			} finally {
				unwatch();
			}
		},
	);

	// What is left: a session that never said it hears their lines has
	// only the window's watch, and with that stopped nothing could see
	// them, so the first thing to ask forgets, as a start that can see
	// nobody does.
	it("forgets where the session hears no line of theirs", async () => {
		await leftUnanswered();
		hearLines(false);
		leave.unwatch();

		settleUnanswered();

		expect(marked(), "nothing could see them").toBe(false);
	});
});
