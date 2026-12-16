/**
 * What the spend tool's reports say of rows a shedding took: nothing
 * before one has run, and after it the day their answer reaches back
 * to, so none reads as covering what the ledger no longer holds.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	askedReport,
	type ReportAsked,
} from "../../../extensions/spend-workflow/reports.ts";
import { shedSaid } from "../../../extensions/spend-workflow/shed-said.ts";
import {
	openTurnStore,
	shedLedger,
	type TurnStore,
} from "../../../lib/core/observability/ledger/index.ts";
import {
	callAged,
	NOON,
	turnAged,
} from "../../core/observability/ledger/aged.ts";

let dir: string;
let store: TurnStore;

beforeEach(async () => {
	dir = mkdtempSync(join(tmpdir(), "ledger-shed-said-"));
	store = await openTurnStore(join(dir, "ledger.db"));
	await store.recordCalls([callAged("old", 40), callAged("young", 1)]);
	await store.recordTurns([turnAged("old", 70), turnAged("young", 1)]);
});

afterEach(async () => {
	await store.close();
	rmSync(dir, { recursive: true, force: true });
});

/** A source a report here never reaches for. */
const unread = (): never => {
	throw new Error("This report reads the ledger alone.");
};

/** The text of the report `asked` for, read from the ledger alone. */
async function report(asked: ReportAsked): Promise<string> {
	const answered = await askedReport(asked, {
		opened: store,
		reader: unread,
		results: unread,
		deferred: () => [],
		resourcesDir: dir,
		index: undefined,
		gh: unread,
		built: unread,
	});
	return (answered?.content ?? [])
		.map((part) => (part.type === "text" ? part.text : ""))
		.join("\n");
}

const CALLS_SAID =
	"Calls before 2026-11-16 were shed from the ledger, so this covers the calls since; the table calls_shed keeps how many of each tool each day held.";

const TURNS_SAID =
	"Turns before 2026-10-17 stand rolled, a row a day, session, model and kind with their tokens and cost summed: every total holds them, and nothing older says a turn by itself.";

describe("what a report says of a shedding", () => {
	it("is nothing while the ledger holds every row it was given", async () => {
		expect(shedSaid(await store.shedMarks(), "calls")).toBeUndefined();
		expect(shedSaid(await store.shedMarks(), "turns")).toBeUndefined();
		expect(await report({ verify: true })).not.toContain("shed");
	});

	it("is the day calls reach back to, under a report over calls", async () => {
		await shedLedger(join(dir, "ledger.db"), { now: NOON });

		expect(await report({ verify: true })).toContain(CALLS_SAID);
		expect(shedSaid(await store.shedMarks(), "calls")).toBe(CALLS_SAID);
	});

	it("is the day turns stand rolled before, under the payback's replay", async () => {
		await shedLedger(join(dir, "ledger.db"), { now: NOON });

		expect(await report({ payback: true })).toContain(TURNS_SAID);
		expect(shedSaid(await store.shedMarks(), "turns")).toBe(TURNS_SAID);
	});
});
