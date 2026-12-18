/**
 * Words a steer brings as a run begins are read once: pi refuses, and
 * tells no caller, words that meet a run with no word of how they go
 * into it, and a second run begun beside the first (steer-handed.ts).
 */
import { readdirSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	GIVEN_BACK_ENTRY,
	PI_GONE,
	SEAT_ENDED,
	UNHANDED_ENTRY,
} from "../../../extensions/mesh-workflow/peer/steer-handed.ts";
import { giveSteer, inboxOf } from "../../../lib/mesh/steer.ts";
import { ADDRESS, steeredPi } from "./support/pi-takes.ts";

let sessions: ReturnType<typeof steeredPi>[] = [];
afterEach(() => {
	for (const session of sessions) {
		session.stop();
		rmSync(session.root, { recursive: true, force: true });
	}
	sessions = [];
});

/** A session at rest, steered on a pi that takes words as pi does. */
function atRest() {
	const session = steeredPi();
	sessions.push(session);
	return session;
}

/**
 * A machine's program's words, put in the session's inbox. Two put
 * there in one millisecond are told apart by the time each says.
 */
function give(root: string, text: string, id?: string): void {
	const at = text === FIRST ? EARLIER : LATER;
	giveSteer(root, ADDRESS, {
		text,
		at,
		from: "machine",
		by: "nix-offload",
		...(id === undefined ? {} : { id }),
	});
}

/** The steers waiting in the session's inbox, as their files say them. */
function waiting(root: string): unknown[] {
	const inbox = inboxOf(root, ADDRESS);
	return readdirSync(inbox)
		.filter((name) => name.endsWith(".json"))
		.sort()
		.map((name) => JSON.parse(readFileSync(join(inbox, name), "utf8")));
}

const FIRST = "No builder answers.";
const SECOND = "A builder answers again.";
const EARLIER = "2026-01-05T10:00:00.000Z";
const LATER = "2026-01-05T10:00:01.000Z";
const UNBROUGHT = "Words no steer brought.";

describe("a steer's words handed to pi as a run begins", () => {
	it("are read once, after the run a note began just as they were handed", async () => {
		const session = atRest();
		give(session.root, FIRST);
		session.afterHanded(session.noteAsksTurn);

		await session.look();
		expect(session.refused, "refused by pi, and so lost").toEqual([]);
		expect(session.read, "into the note's run").toEqual([]);
		session.settle();

		expect(session.read, "as that run ended").toEqual([
			expect.stringContaining(FIRST),
		]);
	});

	it("are each read once, in the order written, where one look takes two", async () => {
		const session = atRest();
		give(session.root, FIRST);
		give(session.root, SECOND);

		await session.look();
		expect(session.refused, "refused by pi, and so lost").toEqual([]);
		expect(session.read, "the first, as its own turn").toEqual([
			expect.stringContaining(FIRST),
		]);
		session.settle();

		expect(session.read, "the second, as that run ended").toEqual([
			expect.stringContaining(FIRST),
			expect.stringContaining(SECOND),
		]);
	});

	// Pins: what stood before, and stands beside it.
	it("begin a turn at once where the session is idle and no run begins", async () => {
		const session = atRest();
		give(session.root, FIRST);

		await session.look();

		expect(session.read, "with no run ended first").toEqual([
			expect.stringContaining(FIRST),
		]);
		expect(session.refused).toEqual([]);
	});

	it("wait for the run's end where one is under way, as before", async () => {
		const session = atRest();
		session.noteAsksTurn();
		give(session.root, FIRST);

		await session.look();
		expect(session.read, "into the run under way").toEqual([]);
		session.settle();

		expect(session.read, "as it ended").toEqual([
			expect.stringContaining(FIRST),
		]);
		expect(session.refused).toEqual([]);
	});
});

describe("a steer whose words can't be handed to pi", () => {
	it("is given back to its inbox as written, and the log says so, where pi takes no more", async () => {
		const session = atRest();
		give(session.root, FIRST, "talk-1");
		session.giveUp();

		await session.look();

		expect(waiting(session.root), "in its inbox again").toEqual([
			{
				text: FIRST,
				at: EARLIER,
				from: "machine",
				by: "nix-offload",
				id: "talk-1",
			},
		]);
		expect(session.logged).toEqual([
			[
				GIVEN_BACK_ENTRY,
				{
					file: expect.stringMatching(/\.json$/),
					address: ADDRESS,
					talk: "talk-1",
					why: PI_GONE,
					// The file it went back as, which the next take names it by.
					back: readdirSync(inboxOf(session.root, ADDRESS)).find((name) =>
						name.endsWith(".json"),
					),
				},
			],
		]);
		// Taken by this seat again, it would be given back for ever.
		await session.look();
		expect(
			waiting(session.root),
			"left for the seat that follows",
		).toHaveLength(1);
	});

	it("is given back where the session ends while its words wait on a run to begin", async () => {
		const session = atRest();
		give(session.root, FIRST);
		give(session.root, SECOND);
		// The first words begin no run, so the second wait here on one.
		session.stall();

		await session.look();
		session.end();

		expect(waiting(session.root), "the words that waited").toEqual([
			{ text: SECOND, at: LATER, from: "machine", by: "nix-offload" },
		]);
		expect(session.logged).toEqual([
			[GIVEN_BACK_ENTRY, expect.objectContaining({ why: SEAT_ENDED })],
		]);
	});

	// An answer's words come with their answer (steerer-answer-given-back).
	it("has its words kept in the log, whose they were unsaid, where no steer brought them and the session ends as they wait", () => {
		const session = atRest();
		session.stall();
		session.steerer.steered("Earlier words.", true);
		session.steerer.steered(UNBROUGHT, true);

		session.end();

		expect(session.logged).toEqual([
			[UNHANDED_ENTRY, { text: UNBROUGHT, why: SEAT_ENDED, whose: "unsaid" }],
		]);
	});
});
