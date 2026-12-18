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

	it("reads it as a start in a line it can only read by pattern", () => {
		const unread = "for i in 1; do node scripts/pi-carry-run.ts arrive Q; done";

		expect(read(unread).map((write) => write.kind)).toContain("start");
	});

	it("lets a file that only shares the name's start go", () => {
		expect(read("node scripts/pi-carry-runs.ts")).toEqual([]);
		expect(read("node tool.mjs scripts/pi-carry-run.ts")).toEqual([]);
	});
});
