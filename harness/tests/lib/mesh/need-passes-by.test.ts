/**
 * Which cells a need passes by though a presence lists them, and what
 * a need is routed over once they are: a parked cell the node's tie
 * list says sent nothing in the last day, and one whose presence says
 * its hypha is sealed.
 */

import { describe, expect, it } from "vitest";
import {
	atRest,
	passingBy,
	restedCells,
} from "../../../lib/mesh/need-passes-by.ts";
import type { Reach } from "../../../lib/mesh/need-route.ts";
import { AT, asked, cells, routeNeed, ties } from "./support/needs.ts";

/** A node's tie list, as its one answer line. */
const listed = (...records: object[]): string => JSON.stringify({ records });

/** The asker tied to a parked cell, nearest, and to a live one. */
const reach: Reach = {
	foragers: cells({
		AAAAAA: ["web"],
		PARKED: ["carry", "session"],
		LIVE00: ["carry"],
	}),
	ties: ties(["AAAAAA", "PARKED", 3], ["AAAAAA", "LIVE00", 1]),
	hubs: [],
	live: () => true,
};

/** The asker's tie to the parked cell, each end's count as given. */
const tieToParked = (today: [number, number]) => ({
	key: "tie:AAAAAA~PARKED",
	strength: 3,
	heard: AT,
	today,
});

const parked = atRest([{ addresses: ["PARKED", "0000BEEF"], state: "parked" }]);

const carry = asked("AAAAAA", "carry");

describe("the cells at rest among those present", () => {
	it("names a parked cell by every address it answers to, and a cell on a sealed hypha", () => {
		const info = (status: string) => ({
			id: "QEST-20261110-SEALED",
			title: "Carry a Session",
			short: "SEALED",
			status,
		});

		const rest = atRest([
			{ addresses: ["PARKED", "0000BEEF"], state: "parked" },
			{ addresses: ["SEALED"], state: "listening", questInfo: info("retired") },
			{ addresses: ["ACTIVE"], state: "listening", questInfo: info("active") },
			{ addresses: ["LIVE00"] },
		]);

		expect(rest.parked).toEqual([["PARKED", "0000BEEF"]]);
		expect([...rest.sealed]).toEqual(["SEALED"]);
	});
});

describe("the cells at rest a started cell is told", () => {
	it("are each said once, by the first address passed, with the hypha its presence names", () => {
		const present = [
			{
				addresses: ["PARKED", "0000BEEF"],
				quest: "QEST-20261110-PARKED",
				state: "parked" as const,
			},
			{ addresses: ["SEALED"], state: "parked" as const },
		];

		expect(restedCells(["0000BEEF", "SEALED", "PARKED"], present)).toEqual([
			{ address: "0000BEEF", hypha: "QEST-20261110-PARKED" },
			{ address: "SEALED" },
		]);
	});

	it("take no hypha from a live cell that answers to the same address", () => {
		const present = [
			{ addresses: ["PARKED"], quest: "QEST-20261201-LIVE00" },
			{
				addresses: ["0000BEEF", "PARKED"],
				quest: "QEST-20261110-PARKED",
				state: "parked" as const,
			},
		];

		expect(restedCells(["PARKED", "0000BEEF"], present)).toEqual([
			{ address: "PARKED", hypha: "QEST-20261110-PARKED" },
		]);
	});
});

describe("a need routed past the cells at rest", () => {
	it("passes by a parked cell no tie says sent in the last day, and names it", () => {
		const over = passingBy(carry, reach, listed(tieToParked([2, 0])), parked);

		expect(routeNeed(carry, over)).toMatchObject({
			fit: "LIVE00",
			ended: ["PARKED"],
		});
	});

	it("takes a parked cell that sent under another address it answers to", () => {
		const over = passingBy(
			carry,
			reach,
			listed(tieToParked([2, 0]), { key: "tie:0000BEEF", today: 1 }),
			parked,
		);

		expect(routeNeed(carry, over)).toMatchObject({ fit: "PARKED" });
	});

	it("is the same reach where nobody is passed by", () => {
		const sent = listed(tieToParked([0, 1]));

		expect(passingBy(carry, reach, sent, parked)).toBe(reach);
		expect(passingBy(carry, reach, "not a list", parked)).toBe(reach);
		expect(
			passingBy(carry, reach, listed(tieToParked([2, 0])), atRest([])),
		).toBe(reach);
	});

	it("goes by the list only where a cell passed by works on the need", () => {
		const silent = listed(tieToParked([2, 0]));

		expect(passingBy(carry, reach, silent, parked)).toMatchObject({
			far: true,
		});
		expect(
			passingBy(asked("AAAAAA", "web"), reach, silent, parked),
		).not.toHaveProperty("far");
	});

	it("walks through none, so a need only it led to is lost where no list is gone by", () => {
		const beyond: Reach = {
			...reach,
			foragers: [...reach.foragers, ...cells({ BEYOND: ["signal"] })],
			ties: ties(["AAAAAA", "PARKED", 3], ["PARKED", "BEYOND", 2]),
		};
		const signal = asked("AAAAAA", "signal");
		const silent = listed(tieToParked([2, 0]));

		expect(routeNeed(signal, beyond)).toMatchObject({ fit: "BEYOND" });
		expect(
			routeNeed(signal, passingBy(signal, beyond, silent, parked)),
		).toMatchObject({ fit: null });
	});

	it("never passes by the asker, whatever its own presence says", () => {
		const own = atRest([
			{
				addresses: ["AAAAAA"],
				state: "parked",
				questInfo: {
					id: "QEST-20261110-AAAAAA",
					title: "Carry a Session",
					short: "AAAAAA",
					status: "concluded",
				},
			},
		]);

		expect(passingBy(carry, reach, listed(tieToParked([0, 1])), own)).toBe(
			reach,
		);
	});

	it("lets a cell on a sealed hypha own nothing, though it spoke today and works on more", () => {
		const sealed = atRest([
			{
				addresses: ["PARKED"],
				state: "listening",
				questInfo: {
					id: "QEST-20261110-PARKED",
					title: "Carry a Session",
					short: "PARKED",
					status: "concluded",
				},
			},
		]);
		const need = asked("AAAAAA", "carry", "session");

		const over = passingBy(need, reach, listed(tieToParked([1, 1])), sealed);

		expect(routeNeed(need, over)).toMatchObject({
			fit: "LIVE00",
			ended: ["PARKED"],
		});
	});
});
