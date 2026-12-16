/**
 * The ledger's shedding as it is run with no session: by hand for a
 * ledger's first, and after the daily measure's report from then on.
 */

import { existsSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { SHED_NAME, shedHere } from "../../extensions/spend-workflow/shed.ts";
import { openTurnStore } from "../../lib/core/observability/ledger/index.ts";
import { shedAfter } from "../../scripts/measure.ts";
import { shedArguments } from "../../scripts/shed-ledger.ts";
import { callAged } from "../core/observability/ledger/aged.ts";

let dir: string;

beforeEach(async () => {
	dir = mkdtempSync(join(tmpdir(), "shed-ledger-"));
	const store = await openTurnStore(join(dir, "ledger.db"));
	// Old by any clock this runs under: the script ages rows against now.
	await store.recordCalls([callAged("old", 40), callAged("older", 400)]);
	await store.close();
});

afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

/** How many calls the ledger holds. */
async function calls(): Promise<number> {
	const store = await openTurnStore(join(dir, "ledger.db"));
	try {
		return (await store.queryCalls()).length;
	} finally {
		await store.close();
	}
}

describe("shedding the ledger with no session", () => {
	it("takes nothing by itself from a ledger never shed by hand", async () => {
		expect(await shedHere({}, dir)).toEqual({ kind: "none" });
		expect(await calls()).toBe(2);
	});

	it("sheds by hand, and by itself from then on", async () => {
		const first = await shedHere({ byHand: true }, dir);

		expect(first.kind).toBe("shed");
		expect(await calls()).toBe(0);
		expect(existsSync(join(dir, SHED_NAME)), "its record stands").toBe(true);
		expect((await shedHere({}, dir)).kind).toBe("shed");
	});

	it("takes a shrink and its minutes as options, and nothing else", () => {
		expect(shedArguments([])).toEqual({ shrink: false, minutes: 20 });
		expect(shedArguments(["--shrink", "--minutes", "45"])).toEqual({
			shrink: true,
			minutes: 45,
		});
		expect(shedArguments(["--minutes", "soon"])).toEqual({
			stray: "--minutes",
		});
		expect(shedArguments(["--all"])).toEqual({ stray: "--all" });
	});
});

describe("the measure's word on its shedding", () => {
	it("says how many rows went", async () => {
		expect(await shedAfter(() => shedHere({ byHand: true }, dir))).toBe(
			"Shed 2 rows from the ledger.",
		);
	});

	it("says a ledger never shed by hand was left alone", async () => {
		expect(await shedAfter(() => shedHere({}, dir))).toBe(
			"Shed nothing from the ledger.",
		);
	});

	it("says a failure and does not throw it", async () => {
		expect(
			await shedAfter(async () => {
				throw new Error("The disk is full.");
			}),
		).toBe("The ledger's shedding failed: The disk is full.");
	});

	it("says a refusal as it was given", async () => {
		expect(
			await shedAfter(async () => ({ kind: "refused", why: "No room." })),
		).toBe("No room.");
	});
});
