/**
 * The signs that a session's work has outgrown it, through a
 * rollover: the log carries on under a new id, and the session's own
 * tellings, starts and compactions still count as its own.
 */

import { describe, expect, it, vi } from "vitest";
import { tellOutgrown } from "../../../extensions/standing-widget/outgrown.ts";
import { ROLLOVER_CARRY } from "../../../lib/internal/session/rollover.ts";
import {
	compacted,
	fakeSession,
	HOUR,
	loaded,
	NOON,
	ROLLED,
	recorded,
	useOutgrownWorld,
	world,
} from "./outgrown-session.ts";

useOutgrownWorld();

// A rollover carries on in a fresh log under a new id, with every
// entry of the session's own copied as it stood, naming the old one.
describe("a session whose log has rolled over", () => {
	/** A session told at noon that then started a cell, a minute later. */
	const toldAndSplit = async () => {
		const session = loaded();
		await compacted(session, 3);
		await session.stands();
		await session.sprouts({
			sprouted: { machine: "kestrel", held: "ab12cd34" },
		});
		vi.setSystemTime(NOON + 60_000);
		return session;
	};

	it("is not told again for the roll alone", async () => {
		const fresh = loaded((await toldAndSplit()).rolls(), ROLLED);

		expect([await fresh.stands(), recorded().length]).toEqual([undefined, 2]);
	});

	it("names the telling it read before the roll in a cell it starts after", async () => {
		const fresh = loaded((await toldAndSplit()).rolls(), ROLLED);

		await fresh.sprouts({ sprouted: { machine: "osprey", held: "ef56ab78" } });

		expect(recorded()[2]).toMatchObject({
			session: ROLLED,
			told_at: "2026-12-16T12:00:00.000Z",
		});
	});

	it("counts the cells it started and the compactions it had before the roll", async () => {
		const fresh = loaded((await toldAndSplit()).rolls(), ROLLED);
		vi.setSystemTime(NOON + HOUR);
		await fresh.compacts();

		const told = await fresh.stands();

		expect([told?.split("\n")[1], told?.split("\n")[4]]).toEqual([
			"Compactions this session's log holds in the last day: 4. Landings this hypha's record holds in that day: 0.",
			"Cells this session started with mesh_sprout in the last day: 1.",
		]);
	});

	// The entry kept beside a compaction is appended in a handler that
	// may run after the roll has read the branch, and the compaction
	// itself is left in the parent by the roll after: what the roll is
	// asked to carry holds it whichever came first.
	it("counts a compaction only the log itself held when it rolled, and still after it rolls again", async () => {
		const session = loaded([
			{
				type: "compaction",
				id: "unkept",
				timestamp: new Date(NOON - 2 * HOUR).toISOString(),
			},
		]);
		await compacted(session, 2);
		const once = loaded(session.rolls(), ROLLED);
		vi.setSystemTime(NOON + HOUR);
		await once.compacts();
		const twice = loaded(once.rolls(), ROLLED);

		await twice.stands();

		expect(recorded()[0]?.compactions).toBe(4);
	});

	it("is asked to carry nothing by a roll where its log holds nothing to count", () => {
		const session = fakeSession();
		tellOutgrown(session.pi, world.places);
		const carry = { carried: {} };

		session.pi.events.emit(ROLLOVER_CARRY, carry);

		expect(carry.carried).toEqual({});
	});

	// A fork's log holds its parent's entries too, and no word of the
	// roll that it carries on from that one.
	it("still takes a forked log's telling for another's", async () => {
		const fork = loaded((await toldAndSplit()).log(), "a-fork");
		world.mesh = undefined;

		expect(await fork.stands()).toBeUndefined();
	});
});
