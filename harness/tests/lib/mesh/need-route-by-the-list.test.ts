/**
 * A need routed where the ties are only one machine's, as at a worker
 * machine's door, goes by that door's list of cells once no hub or tie
 * reaches a live cell working on it.
 *
 * A session a need started on a worker machine has no ties there, so
 * each need of its own was lost though a live cell on the list worked
 * on it, and it was told to name peers by address instead.
 */

import { describe, expect, it } from "vitest";
import type { NeedAsked, Reach } from "../../../lib/mesh/need-route.ts";
import { asked, cells, routeNeed, ties } from "./support/needs.ts";

/** A need of A's routed over `held` with no hub, tied only as `over` says. */
const routed = (
	need: NeedAsked,
	held: Record<string, string[]>,
	over: Partial<Reach> = { far: true },
) =>
	routeNeed(need, {
		foragers: cells({ A: [], ...held }),
		ties: ties(),
		hubs: [],
		...over,
	});

describe("a need no tie reaches, where the ties are one machine's", () => {
	it("goes to the live cell on the list that works on it, and its line says so", () => {
		const found = routed(asked("A", "carry"), { B: ["carry"] });

		expect(found).toMatchObject({
			path: ["B"],
			fit: "B",
			by: ["carry"],
			byList: true,
		});
	});

	it("is lost where the ties are the realm's whole, as before", () => {
		const found = routed(asked("A", "carry"), { B: ["carry"] }, {});

		expect(found).toMatchObject({ path: [], fit: null });
		expect(found.byList, "a need lost said to go by a list").toBeUndefined();
	});

	it("goes to the cell on the list working on most of it", () => {
		const found = routed(asked("A", "carry", "session"), {
			B: ["carry"],
			C: ["carry", "session"],
		});

		expect(found).toMatchObject({ path: ["C"], fit: "C", byList: true });
	});

	it("goes by a tie where one reaches a cell, whatever the list holds", () => {
		const found = routed(
			asked("A", "carry", "session"),
			{ B: ["carry"], C: ["carry", "session"] },
			{ far: true, ties: ties(["A", "B", 1]) },
		);

		expect(found).toMatchObject({ path: ["B"], fit: "B" });
		expect(
			found.byList,
			"a need a tie found said to go by a list",
		).toBeUndefined();
	});

	it("takes no cell on the list that has ended, and names it", () => {
		const found = routed(
			asked("A", "carry"),
			{ B: ["carry"] },
			{ far: true, live: (address) => address !== "B" },
		);

		expect(found).toMatchObject({ path: [], fit: null, ended: ["B"] });
	});

	it("takes no cell on the list that stopped its asker, and names it", () => {
		const found = routed(
			asked("A", "carry"),
			{ B: ["carry"] },
			{ far: true, stopped: (address) => address === "B" },
		);

		expect(found).toMatchObject({ path: [], fit: null, stopped: ["B"] });
	});

	it("takes no cell on the list that turned it away", () => {
		const found = routed(
			{ ...asked("A", "carry"), passed: ["B"] },
			{ B: ["carry"], C: ["carry"] },
		);

		expect(found).toMatchObject({ path: ["C"], fit: "C", notMine: ["B"] });
	});
});
