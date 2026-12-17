/**
 * What the mesh holds of a session itself, asked over pi's bus: said
 * whole where whoever keeps its peer answers with the address it
 * signs with, and not at all where nobody does.
 */
import { describe, expect, it } from "vitest";
import {
	askOwnOnMesh,
	isOwnOnMeshAsk,
	OWN_ON_MESH_ASK,
	type OwnOnMeshAsk,
} from "../../../../lib/internal/session/own-on-mesh.ts";

/** A bus whose one listener fills each ask as `fill` does. */
const busThat = (fill: (ask: OwnOnMeshAsk) => void) => ({
	emit(channel: string, data: unknown) {
		if (channel === OWN_ON_MESH_ASK && isOwnOnMeshAsk(data)) fill(data);
	},
});

describe("what the mesh holds of a session, asked over the bus", () => {
	it("is what its peer's keeper filled in before the ask returned", () => {
		const bus = busThat((ask) => {
			ask.cell = "HRDLLP";
			ask.unanswered = ["XL4N3E", "KP0L6A"];
			ask.waits = 2;
		});

		expect(askOwnOnMesh(bus, "the-session")).toEqual({
			cell: "HRDLLP",
			unanswered: ["XL4N3E", "KP0L6A"],
			waits: 2,
		});
	});

	it("says what asked something of it in the hour where its keeper counted, and nothing where the count is no count", () => {
		const sought = (filled: unknown) =>
			askOwnOnMesh(
				busThat((ask) => {
					ask.cell = "HRDLLP";
					Reflect.set(ask, "sought", filled);
				}),
				"the-session",
			)?.sought;

		expect([
			sought({ count: 18, by: 7 }),
			sought({ count: "many", by: 7 }),
			sought({ count: 18 }),
			sought("eighteen"),
			sought(undefined),
		]).toEqual([
			{ count: 18, by: 7 },
			undefined,
			undefined,
			undefined,
			undefined,
		]);
	});

	it("names the session it asks of", () => {
		const asked: string[] = [];

		askOwnOnMesh(
			busThat((ask) => asked.push(ask.session)),
			"the-session",
		);

		expect(asked).toEqual(["the-session"]);
	});

	it("is nothing where nobody answered, or none named the address it signs with", () => {
		expect([
			askOwnOnMesh({ emit() {} }, "the-session"),
			askOwnOnMesh(
				busThat((ask) => {
					ask.unanswered = ["XL4N3E"];
					ask.waits = 1;
				}),
				"the-session",
			),
			askOwnOnMesh(
				busThat((ask) => {
					ask.cell = "";
				}),
				"the-session",
			),
		]).toEqual([undefined, undefined, undefined]);
	});

	it("counts nothing for a part its keeper left out or filled with no count", () => {
		const said = askOwnOnMesh(
			busThat((ask) => {
				ask.cell = "HRDLLP";
				Reflect.set(ask, "unanswered", ["XL4N3E", 7, null]);
				Reflect.set(ask, "waits", "two");
			}),
			"the-session",
		);

		expect(said).toEqual({ cell: "HRDLLP", unanswered: ["XL4N3E"], waits: 0 });
	});

	it("takes for an ask only what names a session", () => {
		expect([
			isOwnOnMeshAsk({ session: "the-session" }),
			isOwnOnMeshAsk({ session: 7 }),
			isOwnOnMeshAsk({}),
			isOwnOnMeshAsk(undefined),
		]).toEqual([true, false, false, false]);
	});
});
