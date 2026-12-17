/**
 * The signs that a session's work has outgrown it, through a
 * rollover: the log carries on under a new id, and the session's own
 * tellings, starts and compactions still count as its own.
 */

import { describe, expect, it, vi } from "vitest";
import { tellOutgrown } from "../../../extensions/standing-widget/outgrown.ts";
import { ROLLOVER_CARRY } from "../../../lib/internal/session/rollover.ts";
import {
	AGAIN,
	compacted,
	compactedAgain,
	FORK,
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

// A rollover carries on in a fresh log under a new id, with every
// entry of the session's own copied as it stood, naming the old one.
describe("a session whose log has rolled over", () => {
	it("is not told again for the roll alone", async () => {
		const fresh = loaded((await toldAndSplit()).rolls(), ROLLED);
		await fresh.begins();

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
		await compactedAgain(fresh, NOON + HOUR);

		const told = await fresh.stands();

		expect([told?.split("\n")[1], told?.split("\n")[4]]).toEqual([
			"Compactions this session's log holds in the last day: 6. Landings this hypha's record holds in that day: 0.",
			"Cells this session started in the last day: 1.",
		]);
	});

	// A log rolls at a compaction, so the three since a telling lie
	// across the roll: the one it rolled at is carried, and counts.
	it("counts toward its next telling a compaction from before the roll", async () => {
		const session = await toldAndSplit();
		vi.setSystemTime(NOON + HOUR);
		await session.compacts();
		const fresh = loaded(session.rolls(), ROLLED);
		await fresh.begins();
		vi.setSystemTime(NOON + 2 * HOUR);
		await fresh.compacts();
		const early = await fresh.stands();
		vi.setSystemTime(NOON + 3 * HOUR);
		await fresh.compacts();

		const told = await fresh.stands();

		expect([early, told?.split("\n")[1]]).toEqual([
			undefined,
			"Compactions this session's log holds in the last day: 6. Landings this hypha's record holds in that day: 0.",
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
		const twice = loaded(once.rolls(AGAIN), AGAIN);

		await twice.stands();

		expect(recorded()[0]?.compactions).toBe(4);
	});

	// Each roll carries the ids before it, so what was told under the
	// first is still the session's own under the third.
	it("names a telling from two rolls back in a cell it starts", async () => {
		const once = loaded((await toldAndSplit()).rolls(), ROLLED);
		await once.begins();
		vi.setSystemTime(NOON + HOUR);
		await once.compacts();
		const twice = loaded(once.rolls(AGAIN), AGAIN);
		await twice.begins();

		await twice.sprouts({ sprouted: { machine: "osprey", held: "ef56ab78" } });

		expect(recorded().at(-1)).toMatchObject({
			kind: "split",
			session: AGAIN,
			told_at: "2026-12-16T12:00:00.000Z",
		});
	});

	it("is asked to carry nothing by a roll where its log holds nothing to count", async () => {
		const session = fakeSession();
		tellOutgrown(session.pi, world.places);
		await session.fire("session_start", { reason: "startup" });
		const carry = { carried: {} };

		session.pi.events.emit(ROLLOVER_CARRY, carry);

		expect(carry.carried).toEqual({});
	});

	it("is asked to carry its ids and its day's compactions where it was told", async () => {
		const session = await toldAndSplit();
		const carry: { carried: Record<string, unknown> } = { carried: {} };

		session.emits(ROLLOVER_CARRY, carry);

		expect(carry.carried).toEqual({
			outgrown: {
				sessions: ["the-session"],
				compactions: [
					{ id: "compaction-1", at: "2026-12-16T10:00:00.000Z" },
					{ id: "compaction-2", at: "2026-12-16T11:00:00.000Z" },
					{ id: "compaction-3", at: "2026-12-16T12:00:00.000Z" },
				],
			},
		});
	});
});

// A fork's log holds its parent's entries too, the record of a roll
// among them, and nothing in it says the fork carried on from one.
describe("a session whose log was forked from another's", () => {
	/** The lines a fork is told: its compactions, and the cells it started. */
	const counts = (told: string | undefined) => [
		told?.split("\n")[1],
		told?.split("\n")[4],
	];
	/** What a fork with nothing of its own is told of a log that was told. */
	const ITS_OWN = [
		"Compactions this session's log holds in the last day: 3. Landings this hypha's record holds in that day: 0.",
		"Cells this session started in the last day: 0.",
	];

	it("is told for itself, the other's telling and start being no one of its own", async () => {
		const fork = loaded((await toldAndSplit()).branch(), FORK);
		await fork.begins();

		expect(counts(await fork.stands())).toEqual(ITS_OWN);
	});

	// The roll's record names the ids before it, and the fork copies
	// the record: only the session that carried on from the roll said
	// so in the log, under an id that is not the fork's.
	it("is told for itself where the log it was forked from had rolled over", async () => {
		const rolled = loaded((await toldAndSplit()).rolls(), ROLLED);
		await rolled.begins();
		const fork = loaded(rolled.branch(), FORK);
		await fork.begins();

		expect(counts(await fork.stands())).toEqual(ITS_OWN);
	});

	it("carries its own id alone when it rolls, and the day's compactions", async () => {
		const rolled = loaded((await toldAndSplit()).rolls(), ROLLED);
		await rolled.begins();
		const fork = loaded(rolled.branch(), FORK);
		await fork.begins();
		const carry: { carried: Record<string, unknown> } = { carried: {} };

		fork.emits(ROLLOVER_CARRY, carry);

		expect(carry.carried.outgrown).toMatchObject({ sessions: [FORK] });
	});
});
