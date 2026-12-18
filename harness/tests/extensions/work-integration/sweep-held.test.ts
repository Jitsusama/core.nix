/**
 * The hold on a machine's whole sweep as its passes read it: what a
 * pass stands down for, what the sweeper says of it once a run, and
 * what the pass over session folders and the one over the strict
 * sandbox's folders are handed of it.
 */

import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it } from "vitest";
import {
	heldFor,
	heldOr,
	sayHeld,
} from "../../../extensions/work-integration/sweep-held.ts";
import { lanesAsking } from "../../../extensions/work-integration/sweep-passes.ts";
import { sandboxPassLine } from "../../../extensions/work-integration/sweep-sandbox.ts";

let state = "";
let hold = "";

beforeEach(() => {
	state = mkdtempSync(join(tmpdir(), "sweep-held-"));
	hold = join(state, "sweep-list-only");
});

afterEach(() => {
	rmSync(state, { recursive: true, force: true });
});

it("stands a pass down for the hold before anything else, read afresh at each ask", () => {
	const down = heldOr(() => "an armed switch", state);

	expect(down(), "with no hold laid").toBe("an armed switch");
	writeFileSync(hold, "");
	expect(down(), "once it is laid").toBe(`the hold laid at ${hold}`);
	expect(heldFor(state)).toBe(`the hold laid at ${hold}`);
	rmSync(hold);
	expect(heldOr(() => undefined, state)(), "once it is removed").toBe(
		undefined,
	);
});

it("says the hold once a run, in the journal and the log, and nothing where none stands", () => {
	const told: string[] = [];
	const logged: Record<string, unknown>[] = [];
	const say = () =>
		sayHeld(
			(line) => told.push(line),
			(line) => logged.push(line),
			state,
		);

	say();
	expect([told, logged]).toEqual([[], []]);

	writeFileSync(hold, "the rest's keeper: sixteen days off\n");
	say();
	const why = `while ${hold} stands, which says: the rest's keeper: sixteen days off`;
	expect(logged).toEqual([{ heldToListing: why }]);
	expect(told).toEqual([
		`held to listing: every pass of this run takes nothing, ${why}; it still says it starts here and leaves its stamp, so no session sweeps in its place, and a run once that file is removed takes as before`,
	]);
});

it("hands the pass over session folders the hold, read at each ask", () => {
	const asking = lanesAsking({}, false, state);

	expect(asking.heldFor()).toBeUndefined();
	writeFileSync(hold, "why\n");
	expect(asking.heldFor()).toBe(`while ${hold} stands, which says: why`);
});

it("begins no pass over the strict sandbox's folders under the hold, so none counts what a later pass would take", async () => {
	writeFileSync(hold, "");
	const home = join(state, "home");
	mkdirSync(home);
	const stamp = join(home, ".passed.json");

	const line = await sandboxPassLine({
		began: Date.now(),
		env: {},
		onCall: async () => false,
		away: true,
		links: [],
		state,
		pass: { home, stamp },
	});

	expect(line).toBe(
		`sandbox folders: none taken this run: this machine's sweep is held to listing while ${hold} stands`,
	);
	expect(existsSync(stamp), "the stamp a pass leaves as it begins").toBe(false);
});
