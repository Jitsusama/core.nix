/**
 * What a room's seat answers a carry's ask to start again now, by the
 * hands its follower lends: whether it is on its way out, what it
 * found laid, where it stands against the bar and how its start went.
 */

import { describe, expect, it } from "vitest";
import {
	type SeatHands,
	startsNow,
} from "../../../extensions/reload-workflow/room-now.ts";

/** A seat past the bar that nothing keeps, with what a case changes. */
function seat(given: Partial<SeatHands> = {}) {
	const went: string[] = [];
	const now = startsNow({
		leaving: () => false,
		busy: () => undefined,
		judge: () => ({ laid: "/store/now" }),
		lag: () => "past",
		go: async (laid, before) => {
			before?.();
			went.push(laid);
			return undefined;
		},
		...given,
	});
	return { now, went };
}

describe("a seat asked to start again now", () => {
	it("starts again on the harness laid past the bar, leaving what it was given", async () => {
		const { now, went } = seat();
		let left = 0;

		const answer = await now(() => {
			left += 1;
		});

		expect(answer).toEqual({ leaving: true });
		expect(went).toEqual(["/store/now"]);
		expect(left, "run by the start, the once").toBe(1);
	});

	it("starts again where its lag can't be read", async () => {
		const { now, went } = seat({ lag: () => "unread" });

		expect(await now()).toEqual({ leaving: true });
		expect(went).toEqual(["/store/now"]);
	});

	it("stays inside the bar with nothing to say, though something would keep it", async () => {
		const { now, went } = seat({
			judge: () => ({ laid: "/store/now", why: "a reload waits" }),
			lag: () => "inside",
		});
		let left = 0;

		const answer = await now(() => {
			left += 1;
		});

		expect(answer, "no why: its carry says nothing of a start").toEqual({
			leaving: false,
		});
		expect(went).toEqual([]);
		expect(left, "nothing is left for a start that isn't made").toBe(0);
	});

	it("starts again inside the bar where its asker says it is past it, as a thaw does", async () => {
		const { now, went } = seat({ lag: () => "inside" });

		expect(await now(undefined, undefined, true)).toEqual({ leaving: true });
		expect(went).toEqual(["/store/now"]);
	});

	it("stays, saying why, where something keeps a seat said to be past the bar", async () => {
		const { now, went } = seat({
			judge: () => ({ laid: "/store/now", why: "a reload waits" }),
			lag: () => "inside",
		});

		expect(await now(undefined, undefined, true)).toEqual({
			leaving: false,
			why: "a reload waits",
		});
		expect(went).toEqual([]);
	});

	it("reads its lag only once it has judged what is laid", async () => {
		const order: string[] = [];
		const { now } = seat({
			judge: () => {
				order.push("judge");
				return { laid: "/store/now" };
			},
			lag: () => {
				order.push("lag");
				return "past";
			},
		});

		await now();

		expect(order).toEqual(["judge", "lag"]);
	});

	it("stays with nothing to say where it runs the harness laid", async () => {
		const { now, went } = seat({ judge: () => ({}) });

		expect(await now()).toEqual({ leaving: false });
		expect(went).toEqual([]);
	});

	it("stays past the bar, saying why, where something keeps it", async () => {
		const { now, went } = seat({
			judge: () => ({ laid: "/store/now", why: "a reload waits" }),
		});

		expect(await now()).toEqual({ leaving: false, why: "a reload waits" });
		expect(went).toEqual([]);
	});

	it("stays, saying why, where its start didn't go", async () => {
		const { now } = seat({ go: async () => "its node wouldn't" });

		expect(await now()).toEqual({ leaving: false, why: "its node wouldn't" });
	});

	it("says why it can be asked nothing for now, judging nothing", async () => {
		let judged = false;
		const { now } = seat({
			busy: () => "its node is being asked already",
			judge: () => {
				judged = true;
				return {};
			},
		});

		expect(await now()).toEqual({
			leaving: false,
			why: "its node is being asked already",
		});
		expect(judged, "nothing is judged while it is busy").toBe(false);
	});

	it("on its way out already, leaves what it is given and says it is leaving, inside the bar too", async () => {
		const { now, went } = seat({ leaving: () => true, lag: () => "inside" });
		let left = 0;

		const answer = await now(() => {
			left += 1;
		});

		expect(answer).toEqual({ leaving: true });
		expect(left).toBe(1);
		expect(went, "no second start is made").toEqual([]);
	});

	it("on its way out, says it is leaving though what it is given throws", async () => {
		const { now } = seat({ leaving: () => true });

		const answer = await now(() => {
			throw new Error("no space left");
		});

		expect(answer).toEqual({ leaving: true });
	});
});
