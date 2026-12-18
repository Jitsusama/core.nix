/**
 * A session started as a rehearsal says no landing: one is listed
 * for its person whatever line it bears.
 */

import { EventEmitter } from "node:events";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	type Landing,
	onLanded,
	sayLanded,
} from "../../../../lib/internal/session/landings.ts";
import {
	forgetRehearsal,
	learnRehearsal,
} from "../../../../lib/internal/session/rehearsal.ts";

const LANDED = {
	ref: "harness#12",
	what: "A fix merged",
	person: "Type /harness to read which code runs",
};

/** A bus, and the landings heard on it. */
function bus() {
	const emitter = new EventEmitter();
	const events = {
		emit: (channel: string, data: unknown) => emitter.emit(channel, data),
		on: (channel: string, handler: (data: unknown) => void) => {
			emitter.on(channel, handler);
			return () => emitter.off(channel, handler);
		},
	};
	const heard: Landing[] = [];
	onLanded(events, (one) => heard.push(one));
	return { heard, emit: events.emit };
}

beforeEach(() => {
	forgetRehearsal();
});

afterEach(() => {
	forgetRehearsal();
});

describe("a landing said by a session started as a rehearsal", () => {
	it("is said on the bus where the session is none", () => {
		const { heard, emit } = bus();

		sayLanded({ emit }, LANDED, 1_000);

		expect(heard.map((one) => one.person)).toEqual([LANDED.person]);
	});

	it("is said to nobody in a rehearsal, and still answered to its caller", async () => {
		await learnRehearsal(
			{ MYCELIUM_WORKER_SOCKET: "/run/mycelium/worker.sock" },
			async () => true,
		);
		const { heard, emit } = bus();

		const landing = sayLanded({ emit }, LANDED, 1_000);

		expect(heard, "no line for the person, and no row").toEqual([]);
		expect(landing.ref).toBe("harness#12");
	});
});
