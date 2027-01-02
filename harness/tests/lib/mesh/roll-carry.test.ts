/**
 * What the mesh reads from a roll's record about the person: whether
 * they wrote in the log it rolled from, and when they last did.
 */

import { describe, expect, it } from "vitest";
import { ROLLOVER_RECORD } from "../../../lib/internal/session/rollover.ts";
import {
	drivenBeforeRoll,
	MESH_CARRY,
	spokenBeforeRoll,
} from "../../../lib/mesh/roll-carry.ts";

/** A log entry holding words a user said. */
const user = (content: string) => ({
	type: "message",
	message: { role: "user", content },
});

describe("a log that rolled over, its person's words left in the old log", () => {
	/** The record a roll leaves, carrying `mesh` under the mesh's name. */
	const rolled = (mesh: unknown) => ({
		type: "custom",
		customType: ROLLOVER_RECORD,
		data: {
			parentSession: "/logs/before.jsonl",
			parentLeaf: "e0",
			dropped: 12,
			carried: mesh === undefined ? {} : { [MESH_CARRY]: mesh },
		},
	});
	// A rolled log holds none of the words he typed in the old one, and
	// a hosted conversation's presence is gone by the fresh log's start
	// (Joel, 11 December: his steward's seat read undriven after a roll).
	it("says he drove the old log where its roll said so", () => {
		const branch = [rolled({ session: "s-1", driven: true })];

		expect(drivenBeforeRoll(branch), "his words were in it").toBe(true);
	});

	it.each([
		["said nothing of it", { session: "s-1" }],
		["carried nothing across", undefined],
		["said it by no yes", { session: "s-1", driven: "yes" }],
		["said he did not", { session: "s-1", driven: false }],
	] as const)("says nobody drove it where its roll %s", (_what, mesh) => {
		expect(drivenBeforeRoll([rolled(mesh)]), "no word of his").toBe(false);
	});

	it("says nothing of a log that never rolled", () => {
		expect(drivenBeforeRoll([user("fix the lock")]), "no roll").toBe(false);
		expect(drivenBeforeRoll([]), "an empty log").toBe(false);
	});

	it("says when he last wrote in the old log where its roll said a time", () => {
		const wrote = "2026-12-11T09:30:00.000Z";
		const said = { session: "s-1", driven: true, spoken_at: wrote };

		expect(spokenBeforeRoll([rolled(said)])).toBe(Date.parse(wrote));
		expect(
			spokenBeforeRoll([rolled({ ...said, spoken_at: "09:00" }), rolled(said)]),
			"the latest roll's",
		).toBe(Date.parse(wrote));
	});

	it.each([
		["said no time", { session: "s-1", driven: true }],
		["carried nothing across", undefined],
		["said a time with no zone", { spoken_at: "2026-12-11T09:30:00" }],
		["said a count for a time", { spoken_at: 1_797_000_000_000 }],
	] as const)("says no time where its roll %s", (_what, mesh) => {
		expect(spokenBeforeRoll([rolled(mesh)])).toBeUndefined();
	});

	it("says no time of a log that never rolled, whose own lines date it", () => {
		expect(spokenBeforeRoll([user("fix the lock")])).toBeUndefined();
		expect(spokenBeforeRoll([])).toBeUndefined();
	});
});
