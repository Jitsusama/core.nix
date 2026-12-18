/**
 * A panel is its call's, whichever gate showed it.
 *
 * A gate that shows its own panel passes no guard: a write that
 * asks its own leave does, and on 17 December one stood for 149 seconds after
 * the script that asked was stopped, where nothing read the call's
 * signal and the away tool's withdraw saw no panel. Every panel
 * passes `promptSingle` or `promptTabbed`, so the following is
 * there: a panel comes down the second its call is stopped, a call
 * already stopped asks nobody, and an approval stands in its
 * session's list for its session to take back.
 *
 * The script whose call met such a panel moved to the background
 * saying only that it ran: its session took it for hung, stopped it
 * and made the call again. So a call that may move is told there
 * too what its work waits on, by the panel's title, for as long as
 * the panel stands. A question is no approval and is told to nobody.
 *
 * These run on a real TUI and a real terminal emulator, through pi's
 * own mount (see `pi-screen.ts`), and assert what a person would see.
 */

import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	type CallAsks,
	waitsOnApproval,
} from "../../../../lib/core/exec/call-asks.ts";
import { withCallSignal } from "../../../../lib/core/exec/index.ts";
import {
	resetUnanswered,
	standingAsks,
	takeBackStanding,
} from "../../../../lib/guardian/unanswered.ts";
import { promptSingle, promptTabbed } from "../../../../lib/ui/panel.ts";
import type {
	SinglePromptConfig,
	TabbedPromptConfig,
} from "../../../../lib/ui/types.ts";
import { type PiScreen, pinStdout, piScreen } from "../pi-screen.ts";

const COLUMNS = 120;
const ROWS = 30;
/** When a panel was asked: the clock's own, so any time at all. */
const ASKED_AT = expect.any(Number);

/** A gate's own panel, as such a write's is: no closer. */
const gate = (name: string): SinglePromptConfig => ({
	title: name,
	content: () => [`${name} body`],
	options: [{ value: "approve", label: "Approve and run" }],
	actions: [{ key: "r", label: "Reject" }],
});

/** The same panel with a want the person may answer from their list. */
const answerable = (name: string): SinglePromptConfig => ({
	...gate(name),
	want: {
		kind: "approval",
		said: `${name}, said`,
		ask: {
			choices: [
				{ value: "approve", label: "Yes, run it" },
				{ value: "reject", label: "No, don't run it" },
			],
		},
	},
});

const batch: TabbedPromptConfig = {
	title: "BATCH",
	items: ["one", "two"].map((n) => ({
		label: n,
		views: [{ key: "c", label: "Body", content: () => [`tab ${n} body`] }],
	})),
	actions: [{ key: "r", label: "Reject" }],
};

let s: PiScreen;
let unpin: () => void;

beforeEach(() => {
	resetUnanswered();
	unpin = pinStdout(COLUMNS, ROWS);
	s = piScreen(COLUMNS, ROWS);
});

afterEach(() => {
	s.stop();
	unpin();
	resetUnanswered();
});

describe("a panel whose call is stopped", () => {
	it("comes down in that second, answering as a cancel does", async () => {
		const call = new AbortController();
		const answer = withCallSignal(call.signal, () =>
			promptSingle(s.ctx(), gate("Run slack_send_message")),
		);
		expect(await s.settled()).toContain("Run slack_send_message body");

		call.abort();

		expect(await answer).toBeNull();
		expect(await s.settled()).not.toContain("Run slack_send_message body");
		expect(standingAsks()).toEqual([]);
	});

	it("comes down where the person may answer it from their list", async () => {
		const call = new AbortController();
		const answer = withCallSignal(call.signal, () =>
			promptSingle(s.ctx(), answerable("Run slack_send_message")),
		);
		expect(await s.settled()).toContain("Run slack_send_message body");

		call.abort();

		expect(await answer).toBeNull();
		expect(await s.settled()).not.toContain("Run slack_send_message body");
	});

	it("is never shown where the call was stopped before it asked", async () => {
		const call = new AbortController();
		call.abort();

		const answer = await withCallSignal(call.signal, () =>
			promptSingle(s.ctx(), gate("Run slack_send_message")),
		);

		expect(answer).toBeNull();
		expect(await s.settled()).not.toContain("Run slack_send_message body");
	});

	it("comes down once its call has ended, as a script ended at its limit leaves it", async () => {
		let answer: Promise<unknown> | undefined;
		await withCallSignal(new AbortController().signal, async () => {
			answer = promptSingle(s.ctx(), gate("Run slack_send_message"));
			expect(await s.settled()).toContain("Run slack_send_message body");
		});

		expect(await answer).toBeNull();
		expect(await s.settled()).not.toContain("Run slack_send_message body");
		expect(standingAsks()).toEqual([]);
	});

	it("comes down as a batch does", async () => {
		const call = new AbortController();
		const answer = withCallSignal(call.signal, () =>
			promptTabbed(s.ctx(), batch),
		);
		expect(await s.settled()).toContain("tab one body");

		call.abort();

		expect(await answer).toBeNull();
		expect(await s.settled()).not.toContain("tab one body");
	});

	it("stands where another call is stopped", async () => {
		const call = new AbortController();
		const other = new AbortController();
		const answer = withCallSignal(call.signal, () =>
			promptSingle(s.ctx(), gate("Run slack_send_message")),
		);
		await s.settled();

		other.abort();

		expect(await s.settled()).toContain("Run slack_send_message body");
		call.abort();
		await answer;
	});
});

describe("a panel its session takes back", () => {
	it("stands in its session's list by its title, whichever gate showed it", async () => {
		const answer = promptSingle(s.ctx(), gate("Run slack_send_message"));
		await s.settled();

		expect(standingAsks()).toEqual([
			{ title: "Run slack_send_message", since: ASKED_AT },
		]);

		expect(takeBackStanding("run SLACK_send_message")).toEqual({
			title: "Run slack_send_message",
			since: ASKED_AT,
		});
		expect(await answer).toBeNull();
		expect(await s.settled()).not.toContain("Run slack_send_message body");
		expect(standingAsks()).toEqual([]);
	});

	it("is taken back by its place among those standing", async () => {
		const first = promptSingle(s.ctx(), gate("Run one"));
		const batched = promptTabbed(s.ctx(), batch);
		await s.settled();

		expect(standingAsks().map((one) => one.title)).toEqual([
			"Run one",
			"BATCH",
		]);
		expect(takeBackStanding(2)).toMatchObject({ title: "BATCH" });
		expect(await batched).toBeNull();
		expect(standingAsks()).toMatchObject([{ title: "Run one" }]);

		expect(takeBackStanding(1)).toMatchObject({ title: "Run one" });
		expect(await first).toBeNull();
	});

	it("leaves the list once the person answers it", async () => {
		const answer = promptSingle(s.ctx(), gate("Run slack_send_message"));
		await s.settled();

		s.terminal.press("\x1b");

		expect(await answer).toBeNull();
		expect(standingAsks()).toEqual([]);
		expect(takeBackStanding("Run slack_send_message")).toBeUndefined();
	});

	it("lists no question, which is its asker's to take back", async () => {
		const answer = promptSingle(s.ctx(), {
			...gate("Which scope?"),
			want: { kind: "question" },
		});
		await s.settled();

		expect(standingAsks()).toEqual([]);

		s.terminal.press("\x1b");
		await answer;
	});

	it("is not listed twice where its asker lists it itself", async () => {
		const closing = new AbortController();
		const answer = promptSingle(s.ctx(), {
			...gate("Send mail"),
			closer: { signal: closing.signal, verdict: "taken back", listed: true },
		});
		await s.settled();

		expect(standingAsks()).toEqual([]);

		closing.abort();
		expect(await answer).toBeNull();
	});
});

/** A call that may move, asking `config` and stopped by what is answered. */
function callAsking(config: SinglePromptConfig) {
	const asks: CallAsks = { standing: [] };
	const call = new AbortController();
	const answer = withCallSignal(
		call.signal,
		() => promptSingle(s.ctx(), config),
		asks,
	);
	return { asks, answer, stop: () => call.abort() };
}

describe("a gate's own approval panel, asked by a call that may move", () => {
	it("is what its call waits on, by its title, while it stands", async () => {
		const call = callAsking(gate("Run slack_send_message"));
		expect(await s.settled()).toContain("Run slack_send_message body");

		const standing = waitsOnApproval(call.asks);
		call.stop();
		await call.answer;

		expect(standing).toBe(
			`waits on the person's approval of "Run slack_send_message"`,
		);
		expect(waitsOnApproval(call.asks), "and no longer once down").toBe(
			undefined,
		);
	});

	it("is no wait of its call's where it is a question", async () => {
		const call = callAsking({
			...gate("Which channel?"),
			want: { kind: "question", said: "Which channel?" },
		});
		expect(await s.settled()).toContain("Which channel? body");

		const standing = waitsOnApproval(call.asks);
		call.stop();
		await call.answer;

		expect(standing).toBeUndefined();
	});
});
