/**
 * Harness code finds the mesh's road for a need over the session's
 * bus: a session on the mesh answers with one, and a session off it
 * answers with none, so its asker says so rather than sending nowhere.
 */

import { describe, expect, it } from "vitest";
import {
	announceNeedRoad,
	findNeedRoad,
	type NeedRoad,
} from "../../../lib/mesh/need-road.ts";
import { fakePi } from "../../support/fake-pi.ts";

const WENT = { sent: true, reached: ["K3STRL"], said: "sent" };

describe("the mesh's road for a need", () => {
	it("is found where a session on the mesh announces one", async () => {
		const bus = fakePi().events;
		const road: NeedRoad = async () => WENT;
		announceNeedRoad(bus, () => road);

		const found = findNeedRoad(bus);

		expect(await found?.({ about: "rudder pin", text: "fit it" })).toBe(WENT);
	});

	it("is not found where nothing announces one", () => {
		expect(findNeedRoad(fakePi().events)).toBeUndefined();
	});

	it("is not found while the session is off the mesh", () => {
		const bus = fakePi().events;
		announceNeedRoad(bus, () => undefined);

		expect(findNeedRoad(bus)).toBeUndefined();
	});

	it("is the road open at the moment it is asked for", () => {
		const bus = fakePi().events;
		let open: NeedRoad | undefined;
		announceNeedRoad(bus, () => open);
		const road: NeedRoad = async () => WENT;

		const before = findNeedRoad(bus);
		open = road;

		expect(before).toBeUndefined();
		expect(findNeedRoad(bus)).toBe(road);
	});

	it("is gone once its announcer stops", () => {
		const bus = fakePi().events;
		const stop = announceNeedRoad(bus, () => async () => WENT);

		stop();

		expect(findNeedRoad(bus)).toBeUndefined();
	});

	it("leaves another's question on the channel unanswered", () => {
		const bus = fakePi().events;
		announceNeedRoad(bus, () => async () => WENT);

		expect(() =>
			bus.emit("agentic-harness.pi/mesh/need-road", "not a question"),
		).not.toThrow();
	});
});
