/**
 * A safe-word stop holds pi-carry's program started by its own file as
 * it holds one started by the few lines every caller names: the program
 * moved to a file of its own, and a stop that read only the old name
 * would let a carried session start past it.
 */

import { describe, expect, it } from "vitest";
import { writesInBash } from "../../../../lib/internal/pineapple/writes.ts";

const HERE = "/work/shop";

/** What a stop reads `command` as: each write's action and kind. */
function read(command: string): { action: string; kind: string }[] {
	return writesInBash(command, HERE).map(({ action, kind }) => ({
		action,
		kind,
	}));
}

describe("pi-carry's program started by its own file", () => {
	it.each([
		["node scripts/pi-carry-run.ts arrive QEST-1", "pi pi-carry-run"],
		["tsx --env-file x scripts/pi-carry-run.ts", "pi pi-carry-run"],
		["node --import ./scripts/pi-carry-run.ts x.mjs", "pi pi-carry-run"],
		["./scripts/pi-carry-run.ts begins --session one", "pi pi-carry-run"],
		["node scripts/pi-carry.ts arrive QEST-1", "pi pi-carry"],
	])("reads `%s` as a start of agents", (command, action) => {
		expect(read(command)).toEqual([{ action, kind: "start" }]);
	});

	// An expansion left open is a line no flattening makes readable, so
	// only the patterns find what it starts, under the name they give it.
	it.each([
		"echo ${x:-$(node scripts/pi-carry-run.ts arrive Q",
		"echo ${x:-$(node scripts/pi-carry.ts arrive Q",
		"echo ${x:-$(node --disable-warning=X scripts/pi-carry-run.ts arrive Q",
		"echo ${x:-$(node --no-warnings --disable-warning=X /h/scripts/pi-carry.ts",
	])("reads `%s`, which only the patterns read, as a start", (unread) => {
		expect(read(unread)).toEqual([{ action: "pi host move", kind: "start" }]);
	});

	it("lets a line only the patterns read go where it starts another file", () => {
		expect(read("echo ${x:-$(node scripts/pi-carry-runs.ts")).toEqual([]);
		expect(read("echo ${x:-$(node tool.mjs scripts/pi-carry-run.ts")).toEqual(
			[],
		);
	});

	it("lets a file that only shares the name's start go", () => {
		expect(read("node scripts/pi-carry-runs.ts")).toEqual([]);
		expect(read("node tool.mjs scripts/pi-carry-run.ts")).toEqual([]);
	});
});
