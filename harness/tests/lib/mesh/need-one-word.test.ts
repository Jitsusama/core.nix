/**
 * What a need is routed over once routing finds it a cell by one word
 * alone that many cells work on, and which cell it is said to have
 * passed by; and what it is routed over once a cell it reached by one
 * word alone has turned it away.
 */

import { describe, expect, it } from "vitest";
import {
	MANY_HOLD,
	onlyByTwoWords,
	pastOneWord,
} from "../../../lib/mesh/need-one-word.ts";
import type { Reach } from "../../../lib/mesh/need-route.ts";
import { asked, cells, routeNeed, ties } from "./support/needs.ts";

/** Cells on a gate of their own, as many as make a word one many work on. */
const gates = (count: number): Record<string, string[]> =>
	Object.fromEntries(
		Array.from({ length: count }, (_, at) => [`GATE0${at}`, ["gate"]]),
	);

/** The asker tied to a cell on the bash gate, beside `others`. */
const beside = (others: Record<string, string[]>): Reach => ({
	foragers: cells({
		AAAAAA: ["web"],
		RESTED: ["bash", "gate"],
		...others,
	}),
	ties: ties(["AAAAAA", "RESTED", 3]),
	hubs: [],
	live: () => true,
});

const landing = asked("AAAAAA", "landing", "gate");

describe("a need routing finds a cell for by one word alone", () => {
	it("passes that cell by where as many cells as are many work on the word", () => {
		const reach = beside(gates(MANY_HOLD - 1));

		const past = pastOneWord(landing, reach);

		expect(past.passed).toEqual({
			cell: "RESTED",
			word: "gate",
			held: MANY_HOLD,
			common: ["gate"],
		});
		expect(routeNeed(landing, past.reach)).toMatchObject({
			fit: null,
			words: [],
		});
	});

	it("goes to that cell where one cell fewer works on the word", () => {
		const reach = beside(gates(MANY_HOLD - 2));

		const past = pastOneWord(landing, reach);

		expect(past.reach).toBe(reach);
		expect(past.passed).toBeUndefined();
	});

	it("goes by the list to a cell working on two words of it, each a word many work on", () => {
		const need = asked("AAAAAA", "harness", "gate");
		const reach = beside({
			...gates(MANY_HOLD),
			...Object.fromEntries(
				Array.from({ length: MANY_HOLD }, (_, at) => [
					`HARN0${at}`,
					["harness"],
				]),
			),
			FULLER: ["harness", "gate"],
		});

		const past = pastOneWord(need, reach);

		expect([...(past.passed?.common ?? [])].sort()).toEqual([
			"gate",
			"harness",
		]);
		expect(routeNeed(need, past.reach)).toMatchObject({
			fit: "FULLER",
			by: ["harness", "gate"],
			byList: true,
		});
	});

	it("goes by the list to a cell on a word few work on, though it is one word alone", () => {
		const reach = beside({ ...gates(MANY_HOLD), STRIP0: ["landing"] });

		const past = pastOneWord(landing, reach);

		expect(past.passed).toMatchObject({ cell: "RESTED", word: "gate" });
		expect(routeNeed(landing, past.reach)).toMatchObject({
			fit: "STRIP0",
			by: ["landing"],
		});
	});

	it("counts a cell that works on more of the need among those that work on the word", () => {
		const reach = beside({
			...gates(MANY_HOLD - 2),
			FULLER: ["landing", "gate"],
		});

		const past = pastOneWord(landing, reach);

		expect(past.passed).toMatchObject({ cell: "RESTED", held: MANY_HOLD });
		expect(routeNeed(landing, past.reach)).toMatchObject({ fit: "FULLER" });
	});
});

describe("a need turned away by the cell it reached by one word alone", () => {
	/**
	 * The need counted on 18 December 2026, as it stood once the cell on
	 * the mesh's checks had turned it away, over a list shaped as its
	 * asker's node kept: of 40 cells one worked on mesh, two on live and
	 * five on session, and no cell on two of its words.
	 */
	const counted = {
		...asked(
			"AAAAAA",
			..."mesh send refused session address hypha growing live cell".split(" "),
		),
		passed: ["CHECKS"],
	};

	const listed = (others: Record<string, string[]> = {}): Reach => ({
		foragers: cells({
			AAAAAA: ["velocity", "workstream"],
			CHECKS: ["checks", "mesh", "cadence", "card"],
			MERGES: ["integration", "merge", "live", "hour"],
			MAPPED: ["website", "live", "map", "network"],
			...Object.fromEntries(
				Array.from({ length: 5 }, (_, at) => [
					`SESS0${at}`,
					["session", `slot${at}`],
				]),
			),
			...others,
		}),
		ties: ties(["AAAAAA", "CHECKS", 3]),
		hubs: [],
		live: () => true,
	});

	it("went on to a cell that works on live alone of it, before this rule", () => {
		expect(routeNeed(counted, listed())).toMatchObject({
			fit: "MERGES",
			by: ["live"],
		});
	});

	it("goes to no cell that works on one word of it, and is lost as turned away", () => {
		const past = onlyByTwoWords(counted, listed());

		expect([...past.alone].sort()).toEqual(["live", "mesh", "session"]);
		expect(routeNeed(counted, past.reach)).toMatchObject({
			fit: null,
			words: [],
			notMine: ["CHECKS"],
		});
	});

	it("goes by the list to a cell that works on two words of it", () => {
		const past = onlyByTwoWords(
			counted,
			listed({ SWITCH: ["session", "stays", "live", "switch"] }),
		);

		expect(routeNeed(counted, past.reach)).toMatchObject({
			fit: "SWITCH",
			by: ["session", "live"],
			byList: true,
		});
	});

	it("goes to no cell whose second word of it is another numbered id's part", () => {
		const need = { ...asked("AAAAAA", "leg", "leg-27", "pass"), passed: ["B"] };
		const reach: Reach = {
			foragers: cells({
				AAAAAA: ["web"],
				B: ["pass"],
				OTHLEG: ["leg", "leg-26", "pass"],
			}),
			ties: ties(["AAAAAA", "B", 3]),
			hubs: [],
			live: () => true,
		};

		const past = onlyByTwoWords(need, reach);

		expect(routeNeed(need, past.reach)).toMatchObject({ fit: null });
	});

	it("leaves the asker's own words as they were", () => {
		const reach = listed();

		const past = onlyByTwoWords({ ...counted, asker: "MAPPED" }, reach);

		expect(
			past.reach.foragers.find(({ address }) => address === "MAPPED"),
		).toEqual(reach.foragers.find(({ address }) => address === "MAPPED"));
	});
});

describe("a need routing finds a cell for by more than one word, or finds none", () => {
	it("is routed over the reach it was given", () => {
		const reach = beside(gates(MANY_HOLD));
		const both = asked("AAAAAA", "bash", "gate");
		const neither = asked("AAAAAA", "tether");

		expect(pastOneWord(both, reach).reach).toBe(reach);
		expect(pastOneWord(neither, reach)).toEqual({ reach });
	});
});
