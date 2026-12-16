/**
 * Whether a window is joined to the hold a worker machine's session
 * runs in, read from the one record its node answers a fenced session
 * with: a join that stands keeps it awake, and anything that says of
 * no join leaves the park to whatever else holds it.
 */
import { describe, expect, it } from "vitest";
import type { Ran } from "../../../lib/mesh/node-wakes.ts";
import { ownJoined, WINDOW_JOINED } from "../../../lib/mesh/own-joined.ts";

/** What is said of a window joined, where the node answers `ran`. */
const said = (ran: Ran): string | undefined => ownJoined(() => ran);

/** The node's answer of one hold whose record holds `more`. */
const hold = (more: object): Ran => ({
	status: 0,
	stdout: `${JSON.stringify({ id: "e65b1c7e", pid: 2, ...more })}\n`,
});

describe("a window joined to a worker machine's session's own hold", () => {
	it("asks its node for the holds it may see", () => {
		const asked: string[][] = [];

		ownJoined((program, words) => {
			asked.push([program, ...words]);
			return hold({ joined: 0 });
		});

		expect(asked).toEqual([["mycelium", "holds", "-o", "json"]]);
	});

	it.each([1, 3])("keeps it awake while %i stand", (joined) => {
		expect(said(hold({ joined }))).toBe(WINDOW_JOINED);
	});

	it.each([
		{ how: "none stands", ran: hold({ joined: 0 }) },
		{ how: "its node keeps no count", ran: hold({}) },
		{ how: "its node refuses the ask", ran: { status: 1, stdout: "" } },
		{ how: "its node answers nothing", ran: { status: 0, stdout: "" } },
		{ how: "its node prints no record", ran: { status: 0, stdout: "no" } },
		{
			how: "its node answers for several holds, none known as its own",
			ran: { status: 0, stdout: '{"joined":1}\n{"joined":1}\n' },
		},
	])("says nothing where $how", ({ ran }) => {
		expect(said(ran)).toBeUndefined();
	});
});
