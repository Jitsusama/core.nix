/**
 * What a search of a hypha's record asks of a line: the words whole,
 * or, where no line holds them so, most of them in any order.
 */

import { describe, expect, it } from "vitest";
import {
	bestHeld,
	soughtBy,
	WHOLE,
} from "../../../../../lib/internal/quest/documents/sought.ts";

/** A row of a cell's order, as a session remembered it. */
const REMEMBERED = "held of an unmeasured disk across a restart";

describe("what a search asks of a line", () => {
	it("is held whole by a line that says it as written, without case", () => {
		const sought = soughtBy("Own Socket");
		expect(sought.held("Chose the node's own socket.")).toBe(WHOLE);
		expect(sought.held("A socket of its own.")).not.toBe(WHOLE);
	});

	it("is held whole by a line that says either side of a pipe", () => {
		for (const query of ["prune|recording", "prune\\|recording"]) {
			const sought = soughtBy(query);
			expect(sought.held("One recording helper"), query).toBe(WHOLE);
			expect(sought.held("Prune the fetch"), query).toBe(WHOLE);
		}
		expect(soughtBy("| H17 |").alternatives).toEqual(["| h17 |"]);
	});

	it("counts each of its words once, the short ones and the marks too", () => {
		expect(soughtBy(REMEMBERED).words).toEqual([
			"held",
			"of",
			"an",
			"unmeasured",
			"disk",
			"across",
			"a",
			"restart",
		]);
		expect(soughtBy("bound by §3").words).toEqual(["bound", "by", "§3"]);
		expect(soughtBy("the gate|the timer").words).toEqual([
			"the",
			"gate",
			"timer",
		]);
	});

	it("counts no words where it has fewer than two to count", () => {
		expect(soughtBy("restart").words).toEqual([]);
		expect(soughtBy("  ").words).toEqual([]);
	});

	it("is held by a line saying most of its words in another order", () => {
		const sought = soughtBy(REMEMBERED);
		expect(
			sought.held("Kept across a restart: the count of an unmeasured disk."),
		).toBe(7);
		expect(sought.held("An Unmeasured Disk, HELD across a RESTART.")).toBe(7);
	});

	// A search that counted only words of three letters or more told a
	// session no line held `bound by`, which a line said as `bound, by`.
	it("holds a short word or a mark only where it stands by itself", () => {
		const short = soughtBy("bound by");
		expect(short.held("The read is bound, by its node.")).toBe(2);
		expect(short.held("A bound nearby.")).toBe(0);
		const marked = soughtBy("rule §3");
		expect(marked.held("§3 is the rule.")).toBe(2);
		expect(marked.held("§31 is the rule.")).toBe(0);
	});

	it("is held by a line saying most of its longer words, whatever short ones it asks for", () => {
		const sought = soughtBy("node bound to §3");
		expect(sought.held("The read is bound by its node.")).toBe(2);
		expect(sought.held("A node, to §3.")).toBe(3);
		expect(sought.held("Bound to nothing.")).toBe(0);
	});

	it("says where a line first holds it, its longer words before its short", () => {
		expect(soughtBy("own socket").firstAt("Chose its own socket.")).toBe(10);
		const apart = soughtBy("a socket own");
		expect(apart.firstAt("What a day: its own socket.")).toBe(16);
		expect(soughtBy("by §3").firstAt("Nearby, by §3.")).toBe(8);
		expect(soughtBy("own socket").firstAt("Nothing here.")).toBe(-1);
	});

	it("is not held by a line saying half its words or fewer", () => {
		expect(soughtBy(REMEMBERED).held("The disk filled at a restart.")).toBe(0);
		expect(soughtBy("gate timer").held("The gate ran.")).toBe(0);
		expect(soughtBy("one two three four").held("Two and four.")).toBe(0);
	});

	it("is held by no line when it asks for nothing", () => {
		expect(soughtBy("  ").held("Anything at all.")).toBe(0);
	});
});

describe("the best of what a search found", () => {
	const sought = soughtBy(REMEMBERED);
	const held = (line: string) => sought.held(line);

	it("is every line holding it whole, leaving out those holding words", () => {
		const whole = `It was ${REMEMBERED}.`;
		const again = `Again: ${REMEMBERED}.`;
		const apart = "An unmeasured disk, held across a restart.";
		expect(bestHeld([apart, whole, again], held)).toEqual({
			lines: [whole, again],
			held: WHOLE,
		});
	});

	it("is the lines holding the most of its words where none holds it whole", () => {
		const four = "Kept across a restart: the count of an unmeasured disk.";
		const six = "The disk is unmeasured after a restart of an hour.";
		expect(bestHeld([six, four, six], held)).toEqual({
			lines: [four],
			held: 7,
		});
	});

	it("is nothing where no line holds enough of it", () => {
		expect(bestHeld(["The disk filled.", "A restart."], held)).toEqual({
			lines: [],
			held: 0,
		});
		expect(bestHeld([], held)).toEqual({ lines: [], held: 0 });
	});
});
