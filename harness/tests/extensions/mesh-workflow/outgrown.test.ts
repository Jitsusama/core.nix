/**
 * A session's last telling that its work has outgrown one cell, said
 * over pi's bus by whoever told it, held in the session's presence for
 * the harness of a cell it starts to read on its own machine.
 */

import { describe, expect, it } from "vitest";
import { sayOutgrownTold } from "../../../lib/internal/session/outgrown-told.ts";
import { ownPresence, session, startSession } from "./support/mesh.ts";

const NOON = "2026-12-16T12:00:00.000Z";
const LATER = "2026-12-16T15:30:00.000Z";

describe("a session's last telling on the mesh", () => {
	it("is held in its presence each time it is told", async () => {
		const { emit } = await startSession();
		expect(ownPresence()).not.toHaveProperty("outgrown");

		sayOutgrownTold(
			{ emit },
			{ session, toldAt: NOON, signs: ["summarizing"] },
		);
		const first = ownPresence()?.outgrown;
		sayOutgrownTold(
			{ emit },
			{ session, toldAt: LATER, signs: ["summarizing", "waited-on"] },
		);

		expect(first).toEqual({ toldAt: NOON, signs: ["summarizing"] });
		expect(ownPresence()?.outgrown).toEqual({
			toldAt: LATER,
			signs: ["summarizing", "waited-on"],
		});
	});

	// Every extension of a pi shares its bus, and a host's conversations
	// may: a telling is taken only for the session it names.
	it("takes none said for another session", async () => {
		const { emit } = await startSession();

		sayOutgrownTold(
			{ emit },
			{ session: "another-session", toldAt: NOON, signs: ["summarizing"] },
		);

		expect(ownPresence()).not.toHaveProperty("outgrown");
	});

	it("takes none out of shape, and keeps the one that stood", async () => {
		const { emit } = await startSession();
		sayOutgrownTold({ emit }, { session, toldAt: NOON, signs: ["delegating"] });

		sayOutgrownTold(
			{ emit },
			{ session, toldAt: "later", signs: ["delegating"] },
		);
		sayOutgrownTold(
			{ emit },
			{ session, toldAt: LATER, signs: ["start a cell"] },
		);

		expect(ownPresence()?.outgrown).toEqual({
			toldAt: NOON,
			signs: ["delegating"],
		});
	});
});
