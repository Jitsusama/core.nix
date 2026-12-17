/**
 * What the mesh holds of a session's flow, asked over pi's bus: said
 * whole where whoever keeps its peer answers with the address it signs
 * with, and not at all where nobody does.
 */
import { describe, expect, it } from "vitest";
import {
	askOwnFlow,
	isOwnFlowAsk,
	OWN_FLOW_ASK,
	type OwnFlowAsk,
} from "../../../../lib/internal/session/own-flow-ask.ts";

/** A bus whose one listener fills each ask as `fill` does. */
const busThat = (fill: (ask: OwnFlowAsk) => void) => ({
	emit(channel: string, data: unknown) {
		if (channel === OWN_FLOW_ASK && isOwnFlowAsk(data)) fill(data);
	},
});

describe("what the mesh holds of a session's flow, asked over the bus", () => {
	it("is what its peer's keeper filled in before the ask returned", () => {
		const bus = busThat((ask) => {
			ask.cell = "SKIFF1";
			ask.web = ["HARBOR", "KESTRL"];
			ask.twins = ["OSPREY"];
			ask.askerEnded = true;
			ask.taken = "HARBOR";
			ask.questions = 1;
			ask.asked = 2;
			ask.waits = 3;
			ask.paused = true;
		});

		expect(askOwnFlow(bus, "the-session")).toEqual({
			cell: "SKIFF1",
			web: ["HARBOR", "KESTRL"],
			twins: ["OSPREY"],
			askerEnded: true,
			taken: "HARBOR",
			questions: 1,
			asked: 2,
			waits: 3,
			paused: true,
		});
	});

	it("names the session it asks of, and the asker its record gives", () => {
		const asked: [string, string | undefined][] = [];

		askOwnFlow(
			busThat((ask) => asked.push([ask.session, ask.asker])),
			"the-session",
			"KESTRL",
		);

		expect(asked).toEqual([["the-session", "KESTRL"]]);
	});

	it("names the remains it put, where it asks who answered them", () => {
		const asked: unknown[] = [];
		const put = { id: "1797400000000-abcd1234", to: ["HARBOR"] };

		askOwnFlow(
			busThat((ask) => asked.push(ask.remains)),
			"the-session",
			undefined,
			put,
		);

		expect(asked).toEqual([put]);
	});

	it("is nothing where nobody answered with the address it signs with", () => {
		expect([
			askOwnFlow({ emit() {} }, "the-session"),
			askOwnFlow(
				busThat((ask) => {
					ask.web = ["HARBOR"];
				}),
				"the-session",
			),
		]).toEqual([undefined, undefined]);
	});

	it("reads what is out of shape as nothing counted", () => {
		const bus = busThat((ask) => {
			ask.cell = "SKIFF1";
			Reflect.set(ask, "web", ["HARBOR", 7]);
			Reflect.set(ask, "waits", "many");
			Reflect.set(ask, "twins", "OSPREY");
			Reflect.set(ask, "askerEnded", "yes");
			Reflect.set(ask, "taken", 7);
		});

		expect(askOwnFlow(bus, "the-session")).toEqual({
			cell: "SKIFF1",
			web: ["HARBOR"],
			twins: [],
			askerEnded: false,
			questions: 0,
			asked: 0,
			waits: 0,
			paused: false,
		});
	});
});
