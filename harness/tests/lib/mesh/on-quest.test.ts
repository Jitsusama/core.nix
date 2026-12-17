/**
 * The live sessions on a quest beside one: only those the machine says
 * are surely there, and none at rest.
 */

import { describe, expect, it } from "vitest";
import {
	type LivenessAsked,
	othersOnQuest,
} from "../../../lib/mesh/on-quest.ts";
import type { Presence } from "../../../lib/mesh/presence.ts";

const QUEST = "QEST-20261021-7M6JKG";

function presence(session: string, over: Partial<Presence> = {}): Presence {
	return {
		session,
		addresses: [session.toUpperCase()],
		groups: [],
		worksOn: "",
		owns: [],
		busy: false,
		at: "2026-12-16T05:00:00.000Z",
		quest: QUEST,
		...over,
	};
}

/** A machine that says each session stands as `standing` names it. */
function machine(standing: Record<string, string> = {}): LivenessAsked & {
	asked: number;
} {
	const asked = {
		asked: 0,
		census: async (everyone: readonly Presence[]) => {
			asked.asked += 1;
			return {
				present: everyone.filter((one) => standing[one.session] !== "gone"),
			};
		},
		liveness: async (one: Presence) => standing[one.session] ?? "present",
	};
	return asked;
}

const self = { session: "self0001", quest: QUEST };

describe("the live sessions on a quest beside one", () => {
	it("are those whose presence names the quest, by address, in order", async () => {
		const others = await othersOnQuest(
			self,
			[
				presence("self0001"),
				presence("tern0001", { machine: "tern" }),
				presence("skiff001"),
				presence("osprey01", { quest: "QEST-20261021-5GV2AH" }),
				presence("kestrel1", { quest: undefined }),
			],
			machine(),
		);

		expect(others).toEqual([
			{ session: "skiff001", addresses: ["SKIFF001"] },
			{ session: "tern0001", addresses: ["TERN0001"], machine: "tern" },
		]);
	});

	it("leave out one that ended, one at rest, one gone and one that can't be told", async () => {
		const others = await othersOnQuest(
			self,
			[
				presence("self0001"),
				presence("ended001", { ended: "2026-12-16T04:00:00.000Z" }),
				presence("rests001", { state: "parked" }),
				presence("gone0001"),
				presence("far00001", { machine: "tern" }),
				presence("here0001"),
			],
			machine({ gone0001: "gone", far00001: "unknown" }),
		);

		expect(others.map((one) => one.session)).toEqual(["here0001"]);
	});

	it("ask the machine nothing where no presence names the quest", async () => {
		const asked = machine();

		const others = await othersOnQuest(
			self,
			[presence("self0001"), presence("osprey01", { quest: undefined })],
			asked,
		);

		expect(others).toEqual([]);
		expect(asked.asked).toBe(0);
	});

	it("name a session only by the addresses no other signs with", async () => {
		const others = await othersOnQuest(
			self,
			[
				presence("self0001", { addresses: ["7M6JKG"] }),
				presence("tern0001", { addresses: ["TERN0001", "7M6JKG"] }),
			],
			machine(),
		);

		expect(others).toEqual([{ session: "tern0001", addresses: ["TERN0001"] }]);
	});
});
