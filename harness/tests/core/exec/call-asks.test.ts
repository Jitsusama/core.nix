/**
 * Which call's note an approval panel is put on, and how a panel is
 * named in a job's state.
 *
 * A panel is told to the call that may move to the background, so
 * that its job says what it waits on and a repeat of its act is sent
 * to that job. The note is the job's only where stopping the job
 * takes the panel down: work a call started and let go of, with no
 * signal of that call's, goes on past the stop, and a panel it
 * stands at is no wait of that job's.
 */

import { describe, expect, it } from "vitest";
import {
	type CallAsks,
	waitsOnApproval,
} from "../../../lib/core/exec/call-asks.ts";
import {
	callAsks,
	withCallSignal,
} from "../../../lib/core/exec/call-signal.ts";

/** A note with nothing on it yet. */
const note = (): CallAsks => ({ standing: [] });

describe("the note a call's work reads", () => {
	it("is its own call's", () => {
		const own = note();

		const read = withCallSignal(undefined, () => callAsks(), own);

		expect(read).toBe(own);
	});

	it("is the outer call's where a call inside it stops with it and carries none", () => {
		const outer = note();
		const stops = new AbortController();

		const read = withCallSignal(
			stops.signal,
			() => withCallSignal(stops.signal, () => callAsks()),
			outer,
		);

		expect(read).toBe(outer);
	});

	it("is nobody's in work a call let go of, which its stop never reaches", () => {
		const outer = note();
		const stops = new AbortController();

		const read = withCallSignal(
			stops.signal,
			() => withCallSignal(undefined, () => callAsks()),
			outer,
		);

		expect(read, "a panel there is no wait of the outer call's").toBe(
			undefined,
		);
	});

	it("is nobody's once the call has ended, in what it left running", async () => {
		const own = note();
		// Read in the call's own context, a tick after the call is over.
		const later = withCallSignal(
			undefined,
			() => ({
				read: new Promise<CallAsks | undefined>((resolve) =>
					setImmediate(() => resolve(callAsks())),
				),
			}),
			own,
		);

		expect(await later.read).toBe(undefined);
	});

	it("is nobody's outside any call", () => {
		expect(callAsks()).toBe(undefined);
	});
});

describe("a panel no guard asks, named in a job's state by its title", () => {
	it("is said on one line, with nothing that moves a terminal's cursor", () => {
		const asks: CallAsks = {
			standing: [{ title: "Run\u001b[2J a\ttool\r\nnow\u0007" }],
		};

		expect(waitsOnApproval(asks)).toBe(
			`waits on the person's approval of "Run [2J a tool now"`,
		);
	});
});
