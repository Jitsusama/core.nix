/**
 * An approval panel tells the call that asked that it stands,
 * whichever gate showed it.
 *
 * A gate that shows its own panel passes no guard, and the script
 * whose call met one moved to the background saying only that it
 * ran: its session took it for hung, stopped it and made the call
 * again. Every panel passes `promptSingle`, so a call that may move
 * is told there what its work waits on, by the panel's title, for as
 * long as the panel stands. A question is no approval and is told to
 * nobody.
 *
 * These run on a real TUI and a real terminal emulator, through pi's
 * own mount (see `pi-screen.ts`).
 */

import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	type CallAsks,
	waitsOnApproval,
} from "../../../../lib/core/exec/call-asks.ts";
import { withCallSignal } from "../../../../lib/core/exec/index.ts";
import { resetUnanswered } from "../../../../lib/guardian/unanswered.ts";
import { promptSingle } from "../../../../lib/ui/panel.ts";
import type { SinglePromptConfig } from "../../../../lib/ui/types.ts";
import { type PiScreen, pinStdout, piScreen } from "../pi-screen.ts";

const COLUMNS = 120;
const ROWS = 30;

/** A gate's own panel: no closer and no guard. */
const gate = (name: string): SinglePromptConfig => ({
	title: name,
	content: () => [`${name} body`],
	options: [{ value: "approve", label: "Approve and run" }],
	actions: [{ key: "r", label: "Reject" }],
});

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
