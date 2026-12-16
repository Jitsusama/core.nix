/**
 * A session that refused an ordered carry keeps why in its
 * conversation. The screen was all that said it, and a screen keeps
 * nothing: a session that refused a carry held no word of it in its
 * log after, so neither it nor a reader of its log could tell it had
 * been asked to go, or why it stayed.
 *
 * And its run is waited on no longer than leaves its refusal time to
 * be written and read inside the ten minutes the program that empties
 * a machine gives a session.
 */

import { describe, expect, it } from "vitest";
import {
	ORDERED_WAIT_MS,
	REFUSE_WRITE_MS,
} from "../../../extensions/mesh-workflow/ordered-carry.ts";
import { isAutomatedText } from "../../../lib/internal/automated.ts";
import { ORDER, session } from "./support/ordering.ts";

const HELD = "it holds a lease";

/** What the conversation keeps of {@link ORDER} refused for {@link HELD}. */
const KEPT =
	"This session refused an ordered carry to skiff by WCJQSG: it holds a lease. Nothing was carried; it stays here, working.";

/** A session whose holds refuse every order. */
const holding = { holds: async () => HELD };

describe("a refused ordered carry, in the session's conversation", () => {
	it("is written there, marked automated, where the session was idle and no turn says it", async () => {
		const { ordering, refused, noted } = session(holding);

		await ordering.order(ORDER);

		expect(refused).toEqual([HELD]);
		expect(noted).toHaveLength(1);
		expect(noted[0]).toContain(KEPT);
		expect(
			isAutomatedText(noted[0] ?? ""),
			"a host counts it as no line of the person's",
		).toBe(true);
	});

	it("is written once the refusal its node reads is, never ahead of it", async () => {
		const { ordering, did } = session({
			...holding,
			refuse: async () => {
				did.push("refusal");
			},
		});

		await ordering.order(ORDER);

		expect(did).toEqual(["refusal", "note"]);
	});

	it("is left to the turn that takes up a run the order ended, which says it", async () => {
		const taken: string[] = [];
		const { ordering, noted } = session({
			...holding,
			carryOn: (text) => taken.push(text),
		});

		await ordering.order({ ...ORDER, endedRun: true });

		expect(taken).toHaveLength(1);
		expect(taken[0]).toContain(HELD);
		expect(noted).toEqual([]);
	});

	it("is not written while another carry is taking the session's conversation", async () => {
		const { ordering, refused, noted } = session({
			...holding,
			carrying: () => true,
		});

		await ordering.order(ORDER);

		expect(refused).toEqual([HELD]);
		expect(noted).toEqual([]);
	});

	it("is not written for a carry turned down as it was taken, whose words no node here is proved to have put", async () => {
		const { ordering, refused, noted } = session();

		await ordering.order({ ...ORDER, refused: "no node here began it" });

		expect(refused, "nothing is written where a node reads").toEqual([]);
		expect(noted).toEqual([]);
	});

	it("still refuses where the conversation can't be written, and says so on screen", async () => {
		const told: string[] = [];
		const { ordering, refused } = session({
			...holding,
			tell: (text) => told.push(text),
			note: () => {
				throw new Error("the session's file is gone");
			},
		});

		await ordering.order(ORDER);

		expect(refused).toEqual([HELD]);
		expect(told.at(-1)).toBe(
			"Its refusal isn't kept in the conversation: the session's file is gone",
		);
	});
});

describe("how long an ordered carry waits for a run to end", () => {
	// The program that empties a machine gives a session 600 s to stand
	// where it went (modules/mycelium/empties/a-machine.sh, --within).
	const PROGRAM_GIVES_MS = 600_000;

	it("refuses a run that never ends a minute inside what that program gives, its refusal written", async () => {
		let now = 0;
		const at: number[] = [];
		const { ordering, refused } = session({
			idle: () => false,
			now: () => now,
			lookMs: 1_000,
			sleep: async (ms) => {
				now += ms;
			},
			refuse: async (why, stamp) => {
				refused.push(why);
				at.push(stamp.getTime());
			},
		});

		await ordering.order(ORDER);

		expect(refused).toEqual([
			`its run didn't end within ${ORDERED_WAIT_MS / 1000} s`,
		]);
		expect(at[0]).toBe(ORDERED_WAIT_MS);
		expect(ORDERED_WAIT_MS + REFUSE_WRITE_MS).toBeLessThanOrEqual(
			PROGRAM_GIVES_MS - 60_000,
		);
	});
});
