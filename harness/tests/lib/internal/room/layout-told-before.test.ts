/**
 * The layout the package held before a config could tell one, written
 * out here so a change to it is a change someone made on purpose: it
 * decides where every cloud machine with a silent config keeps its
 * trees. It goes with the file it pins.
 */

import { describe, expect, it } from "vitest";
import { ROOM_BEFORE } from "../../../../lib/internal/room/layout-told-before.ts";
import { settledRoom } from "../../../../lib/internal/workplace/room.ts";

describe("the layout held before a config could tell one", () => {
	it("is the root, the bare repository, the two folders, the opening of a machine's name and the path from a home the code held", () => {
		expect(ROOM_BEFORE).toEqual({
			root: "/world",
			store: "world.git",
			repositories: [
				["home", "world", "git"],
				["home", "world", "trees"],
			],
			machines: "v2s-gcp-provider-",
			link: ["world", "trees"],
		});
	});

	it("is in the shape a config may tell, so a machine can tell the same", () => {
		const room = {
			root: ROOM_BEFORE.root,
			store: ROOM_BEFORE.store,
			repositories: ROOM_BEFORE.repositories.map((parts) => parts.join("/")),
			machines: ROOM_BEFORE.machines,
			link: ROOM_BEFORE.link?.join("/"),
		};
		expect(
			settledRoom({
				ok: true,
				path: "/home/someone/config.json",
				config: { version: 1, sections: { workplace: { room } } },
			}),
		).toEqual({ value: ROOM_BEFORE });
	});
});
