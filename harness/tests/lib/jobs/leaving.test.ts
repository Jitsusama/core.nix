/**
 * A carry's ask that a session's log holds the ends of the jobs its
 * close stops: answered before `emit` returns, by whoever keeps the
 * session's jobs, and nothing written where nobody answers.
 */

import { createEventBus } from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import {
	answerLeaveEnds,
	type LeftEnd,
	leaveEnds,
} from "../../../lib/jobs/leaving.ts";

const END: LeftEnd = { jobId: "j1", label: "sleep 60", text: "stopped" };

describe("a carry's ask to leave its jobs' ends", () => {
	it("reaches the answerer with the session and its ends, and returns how to take them back", () => {
		const bus = createEventBus();
		const asked: unknown[] = [];
		const taken: string[] = [];
		answerLeaveEnds(bus, (session, ends) => {
			asked.push({ session, ends });
			return () => taken.push(session);
		});

		const back = leaveEnds(bus, "s1", [END]);
		expect(asked).toEqual([{ session: "s1", ends: [END] }]);
		back?.();
		expect(taken).toEqual(["s1"]);
	});

	it("takes them back once, however often it is asked to", () => {
		const bus = createEventBus();
		const taken: string[] = [];
		answerLeaveEnds(bus, (session) => () => taken.push(session));

		const back = leaveEnds(bus, "s1", [END]);
		back?.();
		back?.();

		expect(taken, "a carry that fails and is then found unleft").toEqual([
			"s1",
		]);
	});

	it("returns nothing where nobody answers, or the answerer wrote nothing", () => {
		const bus = createEventBus();
		expect(leaveEnds(bus, "s1", [END]), "nobody there").toBeUndefined();
		answerLeaveEnds(bus, () => undefined);
		expect(leaveEnds(bus, "s1", [END]), "nothing written").toBeUndefined();
	});

	it("is written once where two answer, and by nobody once disposed", () => {
		const bus = createEventBus();
		const wrote: string[] = [];
		const first = answerLeaveEnds(bus, () => {
			wrote.push("first");
			return () => {};
		});
		answerLeaveEnds(bus, () => {
			wrote.push("second");
			return () => {};
		});
		leaveEnds(bus, "s1", [END]);
		expect(wrote, "the first to write is the only one").toEqual(["first"]);

		first();
		leaveEnds(bus, "s1", [END]);
		expect(wrote).toEqual(["first", "second"]);
	});

	it("is never answered for an ask out of shape", () => {
		const bus = createEventBus();
		const asked: unknown[] = [];
		answerLeaveEnds(bus, (session) => {
			asked.push(session);
			return () => {};
		});
		bus.emit("jobs:leave:v1", { session: "s1", ends: [{ jobId: 1 }] });
		bus.emit("jobs:leave:v1", { session: 1, ends: [] });
		bus.emit("jobs:leave:v1", "s1");
		expect(asked).toEqual([]);
	});
});
