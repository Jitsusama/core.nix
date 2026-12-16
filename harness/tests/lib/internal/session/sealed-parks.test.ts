/**
 * What a sealer asks of the mesh for the sessions parked on what it
 * sealed, and what it then says of them.
 */

import { describe, expect, it } from "vitest";
import {
	askSealedParks,
	isSealedParksAsk,
	SEALED_PARKS_ASK,
	type SealedParksAsk,
	sealedParksSaid,
} from "../../../../lib/internal/session/sealed-parks.ts";

const SEALED = "QEST-20261216-KESTRL";
const OTHER = "QEST-20261216-OSPREY";

const TERN = { session: "s-tern", name: "TERN", hypha: SEALED };
const SKIFF = { session: "s-skiff", name: "SKIFF", hypha: SEALED };

/** A bus on which one listener, or none, fills the ask. */
function bus(fill?: (ask: SealedParksAsk) => void) {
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
			ask.asked = [TERN];
			ask.refused = [SKIFF];
		});

		const said = askSealedParks(on, [SEALED], "concluded");

		expect(on.heard).toEqual([
			[
				SEALED_PARKS_ASK,
				{
					ids: [SEALED],
					how: "concluded",
					asked: [TERN],
					refused: [SKIFF],
				},
			],
		]);
		expect(said).toEqual({ asked: [TERN], refused: [SKIFF] });
	});

	it("answers nothing where the mesh's listener threw, so the seal stands", () => {
		const thrown = {
			emit: () => {
				throw new Error("the mesh's folder is gone");
			},
		};

		expect(askSealedParks(thrown, [SEALED], "concluded")).toBeUndefined();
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

describe("what a sealer says of the sessions parked on a hypha it sealed", () => {
	/** A marker of this machine, woken by a file or by a message alone. */
	const marked = (session: string, name: string, wake = "") => ({
		session,
		addresses: [name],
		wake,
	});

	it("says it sent one the ask, never that it woke", () => {
		expect(sealedParksSaid(SEALED, { asked: [TERN], refused: [] }, [])).toBe(
			"Sent TERN, parked with it where only a message wakes it, the ask to end: once woken it ends itself, within about four minutes.",
		);
	});

	it("says it sent several", () => {
		expect(
			sealedParksSaid(SEALED, { asked: [TERN, SKIFF], refused: [] }, []),
		).toBe(
			"Sent TERN, SKIFF, parked with it where only a message wakes them, the ask to end: once woken each ends itself, within about four minutes.",
		);
	});

	it("says only of those parked on that hypha", () => {
		const elsewhere = { ...SKIFF, hypha: OTHER };
		const said = { asked: [TERN, elsewhere], refused: [] };

		expect(sealedParksSaid(SEALED, said, [])).toContain("Sent TERN, parked");
		expect(sealedParksSaid(OTHER, said, [])).toContain("Sent SKIFF, parked");
	});

	it("says could not of one whose send was refused", () => {
		expect(
			sealedParksSaid(SEALED, { asked: [TERN], refused: [SKIFF] }, []),
		).toBe(
			"Sent TERN, parked with it where only a message wakes it, the ask to end: once woken it ends itself, within about four minutes. Could not ask SKIFF, parked with it where only a message wakes it, since the mesh did not send it: it stays parked until a message wakes it, and ends itself then.",
		);
	});

	it("says could not of one a marker here says is parked that the mesh sent nothing", () => {
		const here = [
			marked("s-tern", "TERN"),
			marked("s-skiff", "SKIFF"),
			// Woken by its file, which the sealer says of elsewhere.
			marked("s-kestrel", "KESTREL", "/run/wake/kestrel"),
		];

		expect(sealedParksSaid(SEALED, { asked: [TERN], refused: [] }, here)).toBe(
			"Sent TERN, parked with it where only a message wakes it, the ask to end: once woken it ends itself, within about four minutes. Could not ask SKIFF, parked with it where only a message wakes it, since the mesh did not send it: it stays parked until a message wakes it, and ends itself then.",
		);
	});

	it("says could not of every such marker where nobody keeps the mesh", () => {
		const here = [marked("s-tern", "TERN"), marked("s-skiff", "SKIFF")];

		expect(sealedParksSaid(SEALED, undefined, here)).toBe(
			"Could not ask TERN, SKIFF, parked with it where only a message wakes them, since no mesh is kept here to send it by: they stay parked until a message wakes them, and end themselves then.",
		);
	});

	it("says nothing where none was parked so", () => {
		expect(
			sealedParksSaid(SEALED, { asked: [], refused: [] }, []),
		).toBeUndefined();
		expect(sealedParksSaid(SEALED, undefined, [])).toBeUndefined();
		expect(
			sealedParksSaid(SEALED, undefined, [marked("s-k", "KESTREL", "/w")]),
		).toBeUndefined();
	});
});
