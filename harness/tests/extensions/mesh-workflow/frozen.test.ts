/**
 * A peer on either side of a freeze, by its parts: what it leaves in
 * its log comes before it hangs up, its steering is never stopped,
 * and a thaw makes it awake, linked and looking once.
 */

import { beforeEach, describe, expect, it } from "vitest";
import {
	afterThaw,
	beforeFreeze,
} from "../../../extensions/mesh-workflow/peer/frozen.ts";
import type { Lease } from "../../../lib/mesh/lease.ts";
import { LEASES_KEPT } from "../../../lib/mesh/worker-leases.ts";
import { PRESENCE_KEPT } from "../../../lib/mesh/worker-presences.ts";

const SESSION = "01a1af3c-26bc-7b80-990f-37848859ff67";

const lease = (kind: Lease["kind"], subject: string) =>
	({ kind, subject, until: "2026-12-19T00:00:00.000Z" }) as unknown as Lease;

/** Each thing a part of the peer did, in order. */
let order: string[];
/** Each entry left in the session's log. */
let entries: { type: string; data: Record<string, unknown> }[];
let keepsPresence: boolean;
/** How a look at its steer inboxes ends. */
let look: () => unknown;

beforeEach(() => {
	order = [];
	entries = [];
	keepsPresence = true;
	look = () => true;
});

const peer = () =>
	({
		pi: {
			appendEntry: (type: string, data: Record<string, unknown>) => {
				order.push(`left ${type}`);
				entries.push({ type, data });
			},
		},
		env: {},
		peer: {
			session: SESSION,
			tellHeld: () => order.push("held words told"),
			unpark: () => order.push("awake"),
		},
		own: {
			leases: [
				lease("hold", "main"),
				lease("change", "harness/lib"),
				lease("answer", "a question"),
				lease("wait", "a merge"),
				lease("heavy", "a build"),
			],
		},
		workerLink: {
			rest: async () => {
				await Promise.resolve();
				order.push("link hung up");
			},
			wake: () => order.push("link dialled"),
		},
		presences: {
			of: () => ({ session: SESSION, addresses: ["A1B2C3"], parked: true }),
			settle: () => order.push("presence said"),
		},
		nodeKeepsPresence: () => keepsPresence,
		screen: { parkUndone: () => order.push("screen as before") },
		steering: {
			look: () => {
				order.push("inboxes looked at");
				return look();
			},
			stop: () => order.push("steering stopped"),
		},
	}) as unknown as Parameters<typeof beforeFreeze>[0];

const ports = {
	absent: () => order.push("present no more"),
	present: () => order.push("present again"),
};

const left = (type: string) =>
	entries.filter((one) => one.type === type).map((one) => one.data);

describe("a peer before its node freezes it", () => {
	it("leaves what a parked quit leaves, then hangs up every connection to its node", async () => {
		await beforeFreeze(peer(), ports);

		expect(order).toEqual([
			`left ${LEASES_KEPT}`,
			"held words told",
			`left ${PRESENCE_KEPT}`,
			"presence said",
			"present no more",
			"link hung up",
		]);
	});

	it("keeps its presence as it said it, parked and not ended", async () => {
		await beforeFreeze(peer(), ports);

		expect(left(PRESENCE_KEPT)).toEqual([
			{
				presence: { session: SESSION, addresses: ["A1B2C3"], parked: true },
				at: expect.any(String),
				machine: expect.any(String),
			},
		]);
	});

	it("leaves the leases a quit would, without its run's or its heavy work's", async () => {
		const stands = peer();

		await beforeFreeze(stands, ports);

		expect(left(LEASES_KEPT)).toEqual([
			{ leases: [lease("hold", "main"), lease("wait", "a merge")] },
		]);
		expect(stands.own?.leases, "and holds every one still").toHaveLength(5);
	});

	it("never stops its steering, which a thaw looks with", async () => {
		await beforeFreeze(peer(), ports);

		expect(order).not.toContain("steering stopped");
		expect(order).not.toContain("inboxes looked at");
	});
});

describe("a peer thawed where it stood", () => {
	it("marks what it left taken, is awake and present, dials its node and looks once", () => {
		afterThaw(peer(), ports);

		expect(order).toEqual([
			`left ${PRESENCE_KEPT}`,
			"screen as before",
			"awake",
			"present again",
			"link dialled",
			"inboxes looked at",
		]);
		expect(left(PRESENCE_KEPT)).toEqual([{ taken: expect.any(String) }]);
	});

	it("marks nothing taken where its node keeps no presence of it", () => {
		keepsPresence = false;

		afterThaw(peer(), ports);

		expect(entries).toEqual([]);
		expect(order).toContain("link dialled");
	});

	it("goes on where its look at its inboxes fails", async () => {
		look = () => Promise.reject(new Error("an inbox couldn't be read"));

		expect(() => afterThaw(peer(), ports)).not.toThrow();
		await new Promise((done) => setTimeout(done, 0));
	});
});
