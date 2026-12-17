/**
 * A session that refused an ordered carry keeps why in its log. The
 * screen was all that said it, and a screen keeps nothing: a session
 * that refused a carry held no word of it in its log after, so
 * neither it nor a reader of its log could tell it had been asked to
 * go, or why it stayed.
 *
 * And its run is waited on no longer than leaves the refusal it says
 * in its presence two minutes to be read, inside the ten the program
 * that empties a machine gives a session.
 */

import { describe, expect, it } from "vitest";
import { ORDERED_WAIT_MS } from "../../../extensions/mesh-workflow/ordered-carry.ts";
import { isAutomatedText } from "../../../lib/internal/automated.ts";
import type { CarrySaid } from "../../../lib/mesh/presence-carry.ts";
import { ORDER, session } from "./support/ordering.ts";

const HELD = "it holds a lease";

/** What the conversation keeps of {@link ORDER} refused for {@link HELD}. */
const KEPT =
	"This session refused an ordered carry to skiff by WCJQSG: it holds a lease. Nothing was carried; it stays here, working.";

/** A session whose holds refuse every order. */
const holding = { holds: async () => HELD };

/** A turn of the loop, as a write that isn't instant takes. */
const tick = () => new Promise<void>((done) => setImmediate(done));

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

	it("is written once the refusal its node reads has landed, never ahead of it", async () => {
		const { ordering, did } = session({
			...holding,
			// A write takes a turn to land, as a file's does.
			refuse: async () => {
				await tick();
				did.push("refusal");
			},
			kept: () => {
				did.push("kept");
			},
		});

		await ordering.order(ORDER);

		expect(did).toEqual(["refusal", "kept", "note"]);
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

	it("is written where that turn can't be started, so the refusal is kept all the same", async () => {
		const { ordering, noted } = session({
			...holding,
			carryOn: () => {
				throw new Error("the session is stale");
			},
		});

		await ordering.order({ ...ORDER, endedRun: true });

		expect(noted).toHaveLength(1);
		expect(noted[0]).toContain(KEPT);
	});

	it("is not written while another carry is taking the session's conversation", async () => {
		const { ordering, refused, noted, logged } = session({
			...holding,
			carrying: () => true,
		});

		await ordering.order(ORDER);

		expect(refused).toEqual([HELD]);
		expect(noted).toEqual([]);
		expect(logged).toEqual([]);
	});

	// A refusal stamped from its steer leaves later orders through while
	// it is written, so one may carry the session before the write lands.
	it("is not written once an order taken since has carried the session", async () => {
		let landed: () => void = () => undefined;
		const writing = new Promise<void>((done) => {
			landed = done;
		});
		let held: string | undefined = HELD;
		const { ordering, did, noted, logged } = session({
			holds: async () => {
				const was = held;
				held = undefined;
				return was;
			},
			refuse: () => writing,
		});

		const first = ordering.order({ ...ORDER, put: new Date(0) });
		await tick();
		await ordering.order(ORDER);
		landed();
		await first;

		expect(did).toContain("carry to skiff");
		expect(noted).toEqual([]);
		expect(logged).toEqual([]);
	});

	it("is not written for a carry turned down as it was taken, whose words no node here is proved to have put", async () => {
		const { ordering, refused, noted, logged } = session();

		await ordering.order({ ...ORDER, refused: "no node here began it" });

		expect(refused, "nothing is written where a node reads").toEqual([]);
		expect(noted).toEqual([]);
		expect(logged).toEqual([]);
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

	it("still refuses, and says the same on screen, where what is taking the session can't be asked", async () => {
		const told: string[] = [];
		const { ordering, refused } = session({
			...holding,
			tell: (text) => told.push(text),
			carrying: () => {
				throw new Error("the session is stale");
			},
		});

		await ordering.order(ORDER);

		expect(refused).toEqual([HELD]);
		expect(told.at(-1)).toBe(
			"Its refusal isn't kept in the conversation: the session is stale",
		);
	});
});

describe("a refused ordered carry, in the session's log", () => {
	// pi writes a note handed over in a run only when that run's turn
	// ends, and drops it where the session ends first. The refusal the
	// log lacked was of a run that never ended.
	it("is kept at once where a run is under way, and no note is left for that run to write late", async () => {
		let now = 0;
		const { ordering, noted, logged } = session({
			idle: () => false,
			now: () => now,
			lookMs: 1_000,
			sleep: async (ms) => {
				now += ms;
			},
		});

		await ordering.order(ORDER);

		expect(logged).toEqual([
			{
				to: "skiff",
				why: `its run didn't end within ${ORDERED_WAIT_MS / 1000} s`,
				at: new Date(ORDERED_WAIT_MS).toISOString(),
			},
		]);
		expect(noted).toEqual([]);
	});

	it("is kept beside the note where the session was idle", async () => {
		const { ordering, logged, noted } = session({ ...holding, now: () => 0 });

		await ordering.order(ORDER);

		expect(logged).toEqual([
			{ to: "skiff", why: HELD, at: new Date(0).toISOString() },
		]);
		expect(noted).toHaveLength(1);
	});

	// The program that empties a machine asks a session that refused
	// again each minute, thirty times round at the most.
	it("is kept once for an order asked again with the same why inside an hour, and again once the why changes or the hour is up", async () => {
		let now = 0;
		let why = HELD;
		const { ordering, refused, logged, noted } = session({
			holds: async () => why,
			now: () => now,
		});

		for (let asked = 0; asked < 30; asked += 1) {
			await ordering.order(ORDER);
			now += 60_000;
		}
		why = "a prompt is open for the person";
		await ordering.order(ORDER);
		why = HELD;
		await ordering.order(ORDER);
		now += 60 * 60_000;
		await ordering.order(ORDER);

		expect(refused, "each is still refused where its node reads").toHaveLength(
			33,
		);
		const whys = [HELD, "a prompt is open for the person", HELD, HELD];
		expect(logged.map((kept) => kept.why)).toEqual(whys);
		expect(noted).toHaveLength(4);
	});

	it("keeps the why on one line, cut, with no credential in it, in the log and the note alike", async () => {
		const token = `ghp_${"a1B2".repeat(9)}`;
		const { ordering, logged, noted } = session({
			holds: async () =>
				`its work couldn't be carried\n(curl -H "token ${token}") ${"x".repeat(500)}`,
		});

		await ordering.order(ORDER);

		const why = logged[0]?.why ?? "";
		expect(why).toMatch(
			/^its work couldn't be carried \(curl -H "token .*x\.\.\.$/,
		);
		expect(why).not.toContain(token);
		// Cut at 400, as its presence says it, with the dots that say so.
		expect(why.length).toBeLessThanOrEqual(400 + "...".length);
		expect(noted[0]).toContain(`: ${why}. Nothing was carried;`);
		expect(noted[0]).not.toContain(token);
	});
});

describe("how long an ordered carry waits for a run to end", () => {
	// The program that empties a machine gives a session 600 s to stand
	// where it went, unless told (modules/mycelium/empties/a-machine.sh,
	// --within), and reads a refusal from the session's presence
	// (reads-back.sh). The number is that script's, copied: nothing here
	// holds the two together.
	const PROGRAM_GIVES_MS = 600_000;

	it("says in its presence that it refused a run that never ends two minutes inside what that program gives, ahead of the refusal's write", async () => {
		let now = 0;
		const said: { state: CarrySaid["state"]; at: number }[] = [];
		const wrote: number[] = [];
		const { ordering, refused } = session({
			idle: () => false,
			now: () => now,
			lookMs: 1_000,
			sleep: async (ms) => {
				now += ms;
			},
			stands: (carry) => {
				if (carry !== undefined) said.push({ state: carry.state, at: now });
				if (carry?.state === "refused") wrote.push(refused.length);
			},
		});

		await ordering.order(ORDER);

		expect(refused).toEqual([
			`its run didn't end within ${ORDERED_WAIT_MS / 1000} s`,
		]);
		expect(said.at(-1)).toEqual({ state: "refused", at: ORDERED_WAIT_MS });
		expect(wrote, "said before the refusal was written").toEqual([0]);
		expect(ORDERED_WAIT_MS).toBeLessThanOrEqual(PROGRAM_GIVES_MS - 120_000);
	});
});
