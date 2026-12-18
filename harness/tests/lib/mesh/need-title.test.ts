/**
 * A cell's window title ends in the folder its session runs in, which
 * is no word of its work: on 17 December 2026 the node listed 473
 * cells and 207 of them held `worker`, the name of the home folder a
 * session on a worker machine starts in, so a need saying worker and
 * one more word found a cell that worked on the one word alone.
 */

import { describe, expect, it } from "vitest";
import { foragersFrom } from "../../../lib/mesh/need-route.ts";
import { asked, routeNeed, ties } from "./support/needs.ts";

/** A node's list of cells, as its one answer line. */
const listed = (...records: object[]): string => JSON.stringify({ records });

/** The words routing reads of one cell's record. */
const wordsOf = (record: object): readonly string[] =>
	foragersFrom(listed({ key: "cell:J7XHQN", ...record }))[0]?.words ?? [];

describe("the words of a cell whose title is a window's", () => {
	it("leave out the folder its session runs in, and pi's mark", () => {
		expect(
			wordsOf({ title: "\u03c0 - The Bash Gate Passes a Watch Loop - worker" }),
		).toEqual(["bash", "gate", "passes", "watch", "loop"]);
	});

	it("keep a name that holds the joiner, whatever folder follows it", () => {
		expect(
			wordsOf({ title: "\u03c0 - Park Markers - A True Guide - worker" }),
		).toEqual(["park", "markers", "true", "guide"]);
	});

	it("hold the repository its record names, the folder aside", () => {
		expect(
			wordsOf({ title: "\u03c0 - Tether Rows - checkout-7", repo: "lanterns" }),
		).toEqual(["tether", "rows", "lanterns"]);
	});

	it("are none where the session has no name, only a folder", () => {
		expect(wordsOf({ title: "\u03c0 - worker" })).toEqual([]);
	});
});

describe("the words of a cell whose title is no window's", () => {
	it("are those of the title whole", () => {
		expect(wordsOf({ title: "Tether Rows - worker" })).toEqual([
			"tether",
			"rows",
			"worker",
		]);
	});
});

describe("a need saying the name of a folder many sessions start in", () => {
	it("is found a cell by the words of its work alone", () => {
		const foragers = foragersFrom(
			listed(
				{ key: "cell:AAAAAA", title: "\u03c0 - A Web, Not a Funnel - worker" },
				{
					key: "cell:J7XHQN",
					title: "\u03c0 - The Bash Gate Passes a Watch Loop - worker",
				},
			),
		);

		const found = routeNeed(asked("AAAAAA", "worker", "gate"), {
			foragers,
			ties: ties(["AAAAAA", "J7XHQN", 3]),
			hubs: [],
		});

		expect(found).toMatchObject({ fit: "J7XHQN", by: ["gate"] });
	});
});
