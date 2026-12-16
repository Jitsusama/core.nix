/**
 * Harness code finds the mesh's door for a need over the session's
 * bus: a session on the mesh answers with one, and a session off it
 * answers with none, so its asker says so rather than sending nowhere.
 */

import { describe, expect, it } from "vitest";
import {
	announceNeedDoor,
	findNeedDoor,
	type NeedDoor,
} from "../../../lib/mesh/need-door.ts";
import { fakePi } from "../../support/fake-pi.ts";

const WENT = { sent: true, reached: ["K3STRL"], said: "sent" };

describe("the mesh's door for a need", () => {
	it("is found where a session on the mesh announces one", async () => {
		const bus = fakePi().events;
		const door: NeedDoor = async () => WENT;
		announceNeedDoor(bus, () => door);

		const found = findNeedDoor(bus);

		expect(await found?.({ about: "rudder pin", text: "fit it" })).toBe(WENT);
	});

	it("is not found where nothing announces one", () => {
		expect(findNeedDoor(fakePi().events)).toBeUndefined();
	});

	it("is not found while the session is off the mesh", () => {
		const bus = fakePi().events;
		announceNeedDoor(bus, () => undefined);

		expect(findNeedDoor(bus)).toBeUndefined();
	});

	it("is the door open at the moment it is asked for", () => {
		const bus = fakePi().events;
		let open: NeedDoor | undefined;
		announceNeedDoor(bus, () => open);
		const door: NeedDoor = async () => WENT;

		const before = findNeedDoor(bus);
		open = door;

		expect(before).toBeUndefined();
		expect(findNeedDoor(bus)).toBe(door);
	});

	it("is gone once its announcer stops", () => {
		const bus = fakePi().events;
		const stop = announceNeedDoor(bus, () => async () => WENT);

		stop();

		expect(findNeedDoor(bus)).toBeUndefined();
	});

	it("leaves another's question on the channel unanswered", () => {
		const bus = fakePi().events;
		announceNeedDoor(bus, () => async () => WENT);

		expect(() =>
			bus.emit("agentic-harness.pi/mesh/need-door", "not a question"),
		).not.toThrow();
	});
});
