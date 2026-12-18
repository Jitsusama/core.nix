import { EventEmitter } from "node:events";
import { describe, expect, it } from "vitest";
import {
	type CallOut,
	callsOutLine,
	watchCallsOut,
} from "../../../../lib/internal/session/calls-out.ts";

/** A process a test ends for want of work when it likes, and what the watch said of it. */
function watched() {
	const events = new EventEmitter();
	const said: (readonly CallOut[])[] = [];
	const clock = { at: 0 };
	const calls = watchCallsOut({
		events,
		now: () => clock.at,
		ending: (out) => said.push(out),
	});
	return { events, said, clock, calls };
}

describe("a pi that ends for want of work", () => {
	it("says each tool call still out, and how long it was", () => {
		const { events, said, clock, calls } = watched();
		calls.started("a", "reads_a_page");
		clock.at = 200;
		calls.started("b", "asks_a_queue");
		clock.at = 700;
		calls.ended("a");
		events.emit("beforeExit", 0);
		expect(said).toEqual([[{ name: "asks_a_queue", outMs: 500 }]]);
	});

	it("says nothing where every call has ended, or none began", () => {
		const { events, said, calls } = watched();
		events.emit("beforeExit", 0);
		calls.started("a", "read");
		calls.ended("a");
		events.emit("beforeExit", 0);
		expect(said).toEqual([]);
	});

	it("says it once, though node asks again", () => {
		const { events, said, calls } = watched();
		calls.started("a", "read");
		events.emit("beforeExit", 0);
		events.emit("beforeExit", 0);
		expect(said).toHaveLength(1);
	});

	it("says nothing once it has stopped watching, and leaves no listener", () => {
		const { events, said, calls } = watched();
		calls.started("a", "read");
		calls.stop();
		events.emit("beforeExit", 0);
		expect(said).toEqual([]);
		expect(events.listenerCount("beforeExit")).toBe(0);
	});
});

describe("the line a pi says as it ends with calls out", () => {
	it("names one call and why the run is unfinished", () => {
		expect(callsOutLine([{ name: "asks_a_queue", outMs: 540 }])).toBe(
			"pi: ended with a tool call unanswered (asks_a_queue, out 0.5 s): nothing held the process open while it waited, so the run is unfinished and status is 70. The tool's wait must hold the process.",
		);
	});

	it("counts and names several", () => {
		expect(
			callsOutLine([
				{ name: "a", outMs: 10_500 },
				{ name: "b", outMs: 10_490 },
			]),
		).toContain("2 tool calls unanswered (a, out 10.5 s; b, out 10.5 s)");
	});
});
