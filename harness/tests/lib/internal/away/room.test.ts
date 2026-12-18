/**
 * A machine's name tells a room from afar by the opening its place
 * gives each one, which the layout a machine reads holds.
 */

import { describe, expect, it } from "vitest";
import { isRoom } from "../../../../lib/internal/away/room.ts";

const ROOM = "skiff-cloud-room-lane-1";

describe("a machine's name", () => {
	it("is a room's where it opens as the place names its rooms, and no other's", () => {
		expect(isRoom(ROOM), "a room").toBe(true);
		expect(isRoom("desk"), "a machine a person works at").toBe(false);
		expect(isRoom(`on-${ROOM}`), "a name that only holds it").toBe(false);
		expect(isRoom(""), "no name").toBe(false);
	});

	it("is a room's by the opening the layout handed in tells", () => {
		const told = { machines: "tern-room-" };
		expect(isRoom("tern-room-7", told), "named so").toBe(true);
		expect(isRoom(ROOM, told), "named as another place does").toBe(false);
	});

	// A place that tells no opening has said nothing of its machines'
	// names, and a name that opens with nothing is every name.
	it("is no room's where the layout tells no opening", () => {
		expect(isRoom(ROOM, {}), "a layout with none").toBe(false);
		expect(isRoom("", {}), "no name").toBe(false);
	});
});
