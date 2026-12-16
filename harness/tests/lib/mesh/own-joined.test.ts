/**
 * Whether a window is joined to the hold a worker machine's session
 * runs in, read from the first record `mycelium holds` prints there,
 * which is the asker's own as its node answered it: a join that stands
 * keeps it awake, none lets the park go, and whatever says of neither
 * keeps it awake too, since not known is never nobody.
 */
import { describe, expect, it } from "vitest";
import type { Ran } from "../../../lib/internal/reload/begins-asked.ts";
import {
	JOINS_UNSAID,
	ownJoined,
	WINDOW_JOINED,
} from "../../../lib/mesh/own-joined.ts";

/** What is said of a window joined, where the node answers `ran`. */
const said = (ran: Ran): string | undefined => ownJoined(() => ran);

/** A hold's record as one line, holding `more`. */
const line = (more: object): string =>
	`${JSON.stringify({ id: "e65b1c7e", pid: 2, ...more })}\n`;

/** The node's answer of the asker's own hold alone. */
const hold = (more: object): Ran => ({ status: 0, stdout: line(more) });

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

	it("lets the park go where none stands", () => {
		expect(said(hold({ joined: 0 }))).toBeUndefined();
	});

	it.each([
		{
			how: "its account holds others, listed after it",
			ran: { status: 0, stdout: line({ joined: 1 }) + line({ joined: 0 }) },
			says: WINDOW_JOINED,
		},
		{
			how: "the listing after it is refused, the command ending so",
			ran: { status: 1, stdout: line({ joined: 0 }) },
			says: undefined,
		},
	])("reads its own record, printed first, where $how", ({ ran, says }) => {
		expect(said(ran)).toBe(says);
	});

	it.each([
		{ how: "its holder keeps no count", ran: hold({}) },
		{ how: "its node answers nothing", ran: { status: 1, stdout: "" } },
		{ how: "its node prints no record", ran: { status: 0, stdout: "no\n" } },
		{
			how: "its node gave no own hold, so the first line is another's",
			ran: {
				status: 0,
				stdout: line({ joined: 0 }),
				stderr:
					"mycelium: the hold this runs in wasn't read of its node: refused\n",
			},
		},
		{
			how: "mycelium didn't answer in time",
			ran: { status: null, stdout: "", failed: "ETIMEDOUT" },
		},
	])("keeps it awake, as not known, where $how", ({ ran }) => {
		expect(said(ran)).toBe(JOINS_UNSAID);
	});

	it("keeps it awake where mycelium can't be run at all", () => {
		expect(
			ownJoined(() => {
				throw new Error("spawn failed");
			}),
		).toBe(JOINS_UNSAID);
	});
});
