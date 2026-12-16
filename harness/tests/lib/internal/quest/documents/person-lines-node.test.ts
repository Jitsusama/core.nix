/**
 * What a machine's node said of a line, kept beside the line a hypha
 * holds: written with it, read back, said in the listing and counted
 * as marked, not vouched for, or not asked.
 */

import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { beforeEach, describe, expect, it } from "vitest";
import {
	countMarks,
	type KeptLine,
	keepLine,
	marksSaid,
	parseLines,
	readLines,
	renderLine,
} from "../../../../../lib/internal/quest/documents/person-lines.ts";
import { linesAnswer } from "../../../../../lib/internal/quest/documents/person-lines-said.ts";
import { lineSha } from "../../../../../lib/mesh/line-need.ts";
import type { Vouch } from "../../../../../lib/mesh/typed-mark.ts";
import { scratchFolder } from "../../../../support/firings-scratch.ts";

const MARKED: Vouch = {
	kind: "marked",
	mark: {
		at: Date.parse("2026-12-16T18:00:00.900Z"),
		session: "session-a",
		machine: "kestrel",
		joined: true,
		fenced: false,
	},
};
const UNVOUCHED: Vouch = {
	kind: "unvouched",
	why: "the node holds no mark of it",
};
const ELSEWHERE: Vouch = { kind: "elsewhere", machine: "osprey" };

/** A line carried to the hypha, typed at `second` past 18:00, with `node` beside it. */
const carried = (second: number, node?: Vouch): KeptLine => {
	const words = `line ${second} of the tide table`;
	return {
		sha: lineSha(words),
		at: `2026-12-16T18:00:0${second}.000Z`,
		how: "typed",
		typedTo: { address: "K3STRL", session: "session-a" },
		machine: "kestrel",
		came: { need: `9c41d2a${second}` },
		...(node !== undefined && { node }),
		kept: "2026-12-16T18:00:09.000Z",
		words,
	};
};

const folder = scratchFolder("person-lines-node-");
const here = { machine: "tern", now: () => new Date("2026-12-16T18:00:09Z") };
let dir = "";
beforeEach(() => {
	dir = folder();
	writeFileSync(join(dir, "README.md"), "# Keep the Tide Table\n");
});

describe("the node's word beside a kept line", () => {
	it.each([
		["a mark", MARKED],
		["a node that doesn't vouch", UNVOUCHED],
		["a line typed on another machine", ELSEWHERE],
	])("is written with the line and read back: %s", (_what, node) => {
		const line = carried(1, node);

		expect(parseLines(renderLine(line)).lines).toEqual([line]);
	});

	it("is one field of the entry, on one line", () => {
		expect(renderLine(carried(1, ELSEWHERE))).toContain(
			"\n- node: typed on osprey, not asked here\n",
		);
		expect(renderLine(carried(1, UNVOUCHED))).toContain(
			"\n- node: the node doesn't vouch: the node holds no mark of it\n",
		);
	});

	it("is left out of a line no node was asked of, which reads as it always did", () => {
		const line = carried(1);

		expect(renderLine(line)).not.toContain("- node:");
		expect(parseLines(renderLine(line)).lines).toEqual([line]);
	});

	it("that reads as none of a node's words leaves the line held, with no word beside it", () => {
		const entry = renderLine(carried(1, ELSEWHERE)).replace(
			"typed on osprey, not asked here",
			"vouched by somebody",
		);

		expect(parseLines(entry).lines).toEqual([carried(1)]);
	});
});

describe("the lines a hypha holds, by what a node said of each", () => {
	const held = () => {
		for (const line of [
			carried(1, MARKED),
			carried(2, UNVOUCHED),
			carried(3, ELSEWHERE),
			carried(4),
		]) {
			keepLine(dir, line, here);
		}
		return readLines(dir);
	};

	it("are counted as marked, not vouched for, and not asked", () => {
		expect(countMarks(held())).toEqual({ marked: 1, unvouched: 1, unasked: 2 });
	});

	it("are said in one sentence", () => {
		expect(marksSaid(countMarks(held()))).toBe(
			"Of a machine's node: 1 marked as typed at a terminal, 1 it was asked of and doesn't vouch for, 2 not asked.",
		);
	});

	it("are each listed with the node's word, and counted above them", () => {
		held();

		const answer = linesAnswer("QEST-20261216-SKIFF1", dir, {}, here);

		const said = "said" in answer ? answer.said : "";
		expect(said).toContain(
			"1 marked as typed at a terminal, 1 it was asked of and doesn't vouch for, 2 not asked.",
		);
		expect(said).toContain(
			"nothing live · its node marked it typed at 18:00:00Z on kestrel (a terminal joined: yes; fenced: no)",
		);
		expect(said).toContain(
			"nothing live · the node doesn't vouch: the node holds no mark of it",
		);
		expect(said).toContain("nothing live · typed on osprey, not asked here");
		expect(said).toContain("nothing live · no node asked");
	});
});
