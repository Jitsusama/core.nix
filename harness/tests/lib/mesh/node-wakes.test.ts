/**
 * Whether a worker machine's node wakes a parked session for a
 * message, read from what the node says of its own build: only a row
 * for this machine whose revision is the build of 13 December or later
 * says it does, and everything short of that says why not.
 */
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	nodeWakesNot,
	type Ran,
	WAKES_SINCE,
} from "../../../lib/mesh/node-wakes.ts";

let state: string;
/** Each program asked, with its words. */
let asked: string[][];

beforeEach(() => {
	state = mkdtempSync(join(tmpdir(), "node-wakes-"));
	mkdirSync(join(state, "mycelium"));
	writeFileSync(join(state, "mycelium", "machine"), "kestrel\n");
	asked = [];
});
afterEach(() => {
	rmSync(state, { recursive: true, force: true });
});

/** Why this machine's node wouldn't wake one, where the node answers `ran`. */
const unwoken = (ran: Ran): string | undefined =>
	nodeWakesNot({ XDG_STATE_HOME: state }, (program, words) => {
		asked.push([program, ...words]);
		return ran;
	});

/** The node's answer for a machine's row holding `row`. */
const row = (machine: object): Ran => ({
	status: 0,
	stdout: JSON.stringify({ Ok: { Machine: { name: "kestrel", ...machine } } }),
});

describe("whether a worker machine's node wakes a parked session for a message", () => {
	it("asks the node for this machine's own row", () => {
		unwoken(row({ revision: WAKES_SINCE }));

		expect(asked).toEqual([["mycelium", "machines", "kestrel", "-o", "json"]]);
	});

	it.each([
		{ build: "the first build that does", revision: WAKES_SINCE },
		{ build: "a later build", revision: WAKES_SINCE + 86_400 },
	])("is so on $build", ({ revision }) => {
		expect(unwoken(row({ revision }))).toBeUndefined();
	});

	it("is not so on a build from before it, which wakes for a steer alone", () => {
		expect(unwoken(row({ revision: WAKES_SINCE - 1 }))).toBe(
			"its worker machine's node is a build from before 13 December, which wakes a parked session for a steer alone and never for a message",
		);
	});

	it.each([
		{ said: "a row with no revision", ran: row({}) },
		{ said: "a revision that is no number", ran: row({ revision: "new" }) },
		{
			said: "a list of machines",
			ran: { status: 0, stdout: '{"Ok":{"Machines":[]}}' },
		},
	])("is not so where the node says $said", ({ ran }) => {
		expect(unwoken(ran)).toBe(
			"its node doesn't say what build it runs, so nothing shows it would wake a parked session for a message",
		);
	});

	it("is not so where the node refuses the ask, saying how it ended", () => {
		expect(unwoken({ status: 1, stdout: "" })).toBe(
			"its node didn't say what build it runs (exit 1), so nothing shows it would wake a parked session for a message",
		);
	});

	it("is not so where the node didn't answer in time", () => {
		expect(unwoken({ status: null, stdout: "" })).toContain("(exit none)");
	});

	it("is not so where what the node printed can't be read", () => {
		expect(unwoken({ status: 0, stdout: "mycelium: no such verb" })).toMatch(
			/^its node's build couldn't be read \(.+\), so nothing shows/u,
		);
	});

	it("is not so where this machine's name can't be read, asking nothing", () => {
		writeFileSync(join(state, "mycelium", "machine"), "\n");

		expect(unwoken(row({ revision: WAKES_SINCE }))).toBe(
			"its node's build couldn't be read (this machine's record of its name names no machine), so nothing shows it would wake a parked session for a message",
		);
		expect(asked).toEqual([]);
	});
});
