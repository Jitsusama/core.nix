/**
 * What a sealer asks of the mesh for the sessions parked on what it
 * sealed, and what it then says of them.
 */

import { describe, expect, it } from "vitest";
import {
	askSealedParks,
	isSealedParksAsk,
	SEALED_PARKS_ASK,
	sealedParksSaid,
} from "../../../../lib/internal/session/sealed-parks.ts";

const SEALED = "QEST-20261216-KESTRL";

/** A bus on which one listener, or none, fills the ask. */
function bus(fill?: (ask: { asked?: string[]; refused?: string[] }) => void) {
	const heard: [string, unknown][] = [];
	return {
		heard,
		emit(channel: string, data: unknown) {
			heard.push([channel, data]);
			if (fill && isSealedParksAsk(data)) fill(data);
		},
	};
}

describe("asking the mesh to wake what is parked on a sealed hypha", () => {
	it("says what was sealed and how, and answers whom the mesh asked", () => {
		const on = bus((ask) => {
			ask.asked = ["TERN"];
			ask.refused = ["SKIFF"];
		});

		const said = askSealedParks(on, [SEALED], "concluded");

		expect(on.heard).toEqual([
			[
				SEALED_PARKS_ASK,
				{
					ids: [SEALED],
					how: "concluded",
					asked: ["TERN"],
					refused: ["SKIFF"],
				},
			],
		]);
		expect(said).toEqual({ asked: ["TERN"], refused: ["SKIFF"] });
	});

	it("answers nothing where nobody on the bus keeps the mesh", () => {
		expect(askSealedParks(bus(), [SEALED], "retired")).toBeUndefined();
	});

	it("asks nothing where nothing was sealed", () => {
		const on = bus();

		expect(askSealedParks(on, [], "concluded")).toBeUndefined();
		expect(on.heard).toEqual([]);
	});

	it("takes only an ask that names what was sealed and how", () => {
		expect(
			[
				{ ids: [SEALED], how: "concluded" },
				{ ids: [SEALED], how: "paused" },
				{ ids: [7], how: "retired" },
				undefined,
			].map(isSealedParksAsk),
			"only the first names ids that are words and an ending",
		).toEqual([true, false, false, false]);
	});
});

describe("what a sealer says of the sessions parked on what it sealed", () => {
	it("says it asked one, and how it ends", () => {
		expect(sealedParksSaid({ asked: ["TERN"], refused: [] })).toBe(
			"Asked its one session parked where its node wakes it (TERN) to end: woken for the ask, it ends itself two looks after its line.",
		);
	});

	it("says it asked several", () => {
		expect(sealedParksSaid({ asked: ["TERN", "SKIFF"], refused: [] })).toBe(
			"Asked its 2 sessions parked where their nodes wake them (TERN, SKIFF) to end: woken for the ask, each ends itself two looks after its line.",
		);
	});

	it("says could not only of one whose ask was refused", () => {
		expect(sealedParksSaid({ asked: ["TERN"], refused: ["SKIFF"] })).toBe(
			"Asked its one session parked where its node wakes it (TERN) to end: woken for the ask, it ends itself two looks after its line. Could not ask SKIFF, parked so too, since the mesh refused the send: it stays parked until a message wakes it, and ends itself then.",
		);
	});

	it("says could not of several", () => {
		expect(sealedParksSaid({ asked: [], refused: ["TERN", "SKIFF"] })).toBe(
			"Could not ask TERN, SKIFF, parked where their nodes wake them, since the mesh refused the send: they stay parked until a message wakes them, and end themselves then.",
		);
	});

	it("says nothing where none was parked so, or nobody answered", () => {
		expect(sealedParksSaid({ asked: [], refused: [] })).toBeUndefined();
		expect(sealedParksSaid(undefined)).toBeUndefined();
	});
});
