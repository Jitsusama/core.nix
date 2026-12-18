/**
 * Harness code finds the mesh's road to one cell over the session's
 * bus: a session on the mesh answers with one, and a session off it
 * answers with none, so its asker says so rather than sending nowhere.
 */

import { describe, expect, it } from "vitest";
import {
	type AddressRoad,
	announceAddressRoad,
	findAddressRoad,
} from "../../../lib/mesh/address-road.ts";
import { fakePi } from "../../support/fake-pi.ts";

const WENT = { sent: true, reached: ["K3STRL"], said: "sent" };

describe("the mesh's road to one cell", () => {
	it("is found where a session on the mesh announces one", async () => {
		const bus = fakePi().events;
		const road: AddressRoad = async () => WENT;
		announceAddressRoad(bus, () => road);

		const found = findAddressRoad(bus);

		expect(await found?.({ to: "K3STRL", text: "fit the pin" })).toBe(WENT);
	});

	it("is not found where nothing announces one", () => {
		expect(findAddressRoad(fakePi().events)).toBeUndefined();
	});

	it("is not found while the session is off the mesh", () => {
		const bus = fakePi().events;
		announceAddressRoad(bus, () => undefined);

		expect(findAddressRoad(bus)).toBeUndefined();
	});

	it("is gone once its announcer stops", () => {
		const bus = fakePi().events;
		const stop = announceAddressRoad(bus, () => async () => WENT);

		stop();

		expect(findAddressRoad(bus)).toBeUndefined();
	});
});
