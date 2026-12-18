/**
 * A census of sessions other machines hold: the node is asked once and
 * each is judged by what it said, with nothing made to wait on for
 * each, since every look of every session judges every one of them.
 */

import { createHook } from "node:async_hooks";
import { describe, expect, it } from "vitest";
import type { ProcessFacts } from "../../../lib/core/process/index.ts";
import { census } from "../../../lib/mesh/liveness.ts";
import type { Held } from "../../../lib/mesh/node.ts";
import type { Presence } from "../../../lib/mesh/presence.ts";

/** A machine on which nothing runs. */
const nothingRuns: ProcessFacts = {
	alive: () => false,
	startedAt: async () => undefined,
};

/** `count` sessions on kestrel, every third parked and the rest listening. */
function elsewhere(count: number): Presence[] {
	return Array.from({ length: count }, (_, at) => ({
		session: `far-${at}`,
		addresses: [`FAR${at}`],
		groups: [],
		worksOn: "",
		owns: [],
		busy: false,
		state: at % 3 === 0 ? ("parked" as const) : ("listening" as const),
		at: "2026-11-06T16:00:00.000Z",
		machine: "kestrel",
	}));
}

/** A node that holds each of `sessions` as `held` says of its place in them. */
function nodeOf(sessions: readonly Presence[], held: (at: number) => Held) {
	const said = new Map(sessions.map((one, at) => [one.session, held(at)]));
	return async () => said;
}

/** How many promises `work` makes before it settles. */
async function promisesMadeBy(work: () => Promise<unknown>): Promise<number> {
	let made = 0;
	const hook = createHook({
		init(_id, type) {
			if (type === "PROMISE") made += 1;
		},
	}).enable();
	try {
		await work();
	} finally {
		hook.disable();
	}
	return made;
}

describe("a census of sessions elsewhere", () => {
	it("makes no more to wait on for four hundred sessions than for four", async () => {
		const few = elsewhere(4);
		const many = elsewhere(400);
		// What a first census alone makes, as it first reads the boot.
		await census(
			few,
			nothingRuns,
			nodeOf(few, () => "idle"),
		);

		const forFew = await promisesMadeBy(() =>
			census(
				few,
				nothingRuns,
				nodeOf(few, () => "idle"),
			),
		);
		const forMany = await promisesMadeBy(() =>
			census(
				many,
				nothingRuns,
				nodeOf(many, () => "idle"),
			),
		);

		expect(forMany).toBe(forFew);
	});

	it("judges each as it did: by what the node holds, a parked one present though ended", async () => {
		const sessions = elsewhere(6);
		const says: Held[] = ["ended", "ended", "busy", "unreachable", "idle"];

		const judged = await census(
			sessions,
			nothingRuns,
			nodeOf(sessions.slice(0, 5), (at) => says[at] ?? "idle"),
		);

		expect(
			judged.present.map((one) => one.session),
			"a parked one the node holds ended, a busy, an unreachable and an idle one",
		).toEqual(["far-0", "far-2", "far-3", "far-4"]);
		expect(
			judged.gone.map((one) => one.session),
			"one that ended, and one the node holds no more",
		).toEqual(["far-1", "far-5"]);
	});

	it("keeps the order of a listing that mixes sessions here and elsewhere", async () => {
		const [far, farther] = elsewhere(2);
		const here: Presence = {
			session: "here",
			addresses: ["HERE01"],
			groups: [],
			worksOn: "",
			owns: [],
			busy: false,
			at: "2026-11-06T16:00:00.000Z",
			owner: { pid: 40, startedAt: 1000 },
		};
		if (far === undefined || farther === undefined) throw new Error("none");

		const { present } = await census(
			[far, here, farther],
			{ alive: () => true, startedAt: async () => 1000 },
			nodeOf([far, farther], () => "idle"),
		);

		expect(present.map((one) => one.session)).toEqual([
			"far-0",
			"here",
			"far-1",
		]);
	});

	it("counts every session elsewhere as there where no node answers", async () => {
		const sessions = elsewhere(3);

		const { present, gone } = await census(
			sessions,
			nothingRuns,
			async () => undefined,
		);

		expect([present.length, gone.length]).toEqual([3, 0]);
	});
});
