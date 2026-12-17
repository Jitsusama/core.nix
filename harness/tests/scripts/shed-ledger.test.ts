/**
 * The ledger's shedding as it is run with no session: by hand for a
 * ledger's first, and after the daily measure's report from then on.
 * A ledger in a folder it is given is shed with its sums read before
 * and after, which must agree to the cent.
 */

import { existsSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { SHED_NAME, shedHere } from "../../extensions/spend-workflow/shed.ts";
import { openTurnStore } from "../../lib/core/observability/ledger/index.ts";
import { shedAfter } from "../../scripts/measure.ts";
import {
	shedAgreeing,
	shedArguments,
	sumsApart,
	sumsOf,
} from "../../scripts/shed-ledger.ts";
import { callAged, turnAged } from "../core/observability/ledger/aged.ts";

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

	it("takes a folder to shed in, and whether to read its sums", () => {
		expect(shedArguments(["--dir", "/copy", "--agree"])).toEqual({
			shrink: false,
			minutes: 20,
			dir: "/copy",
			agree: true,
		});
		expect(shedArguments(["--dir"])).toEqual({ stray: "--dir" });
	});
});

describe("a shedding whose sums are read before and after", () => {
	const MODELS = ["claude-fable-5-2", "claude-opus-5", ""];
	const KINDS = ["assistant", "compaction", "side"] as const;
	const HYPHAE = ["QEST-A", "QEST-B", null];

	/** Three hundred turns of uneven cents, 240 of them old enough to roll. */
	async function unevenTurns(): Promise<void> {
		const store = await openTurnStore(join(dir, "ledger.db"));
		for (const [sessionId, repo] of [
			["s1", "kestrel/tools"],
			["s2", "osprey/site"],
		]) {
			await store.recordSession({
				sessionId: String(sessionId),
				cwd: "/work",
				repo: String(repo),
				quest: "QEST-A",
				firstSeen: "2026-01-01T00:00:00.000Z",
				lastSeen: "2026-12-16T00:00:00.000Z",
			});
		}
		await store.recordTurns(
			Array.from({ length: 300 }, (_, i) =>
				turnAged(`t${i}`, i < 240 ? 400 + (i % 7) : 2, 0.0137 * (i + 1), {
					sessionId: `s${1 + (i % 3)}`,
					model: MODELS[i % 3] ?? "",
					kind: KINDS[Math.floor(i / 3) % 3] ?? "assistant",
					quest: HYPHAE[Math.floor(i / 9) % 3] ?? null,
					...(i % 11 === 0 ? { cost: null } : {}),
				}),
			),
		);
		await store.close();
	}

	it("leaves the whole and spend by model, day, session, kind, repo and hypha as they were, to the cent", async () => {
		await unevenTurns();
		const before = await sumsOf(dir);

		const shed = await shedAgreeing({ byHand: true }, dir);

		expect(shed.apart).toEqual([]);
		expect(sumsApart(before, await sumsOf(dir))).toEqual([]);
		expect(Object.keys(before).sort()).toEqual([
			"day",
			"kind",
			"model",
			"quest",
			"repo",
			"session",
			"whole",
		]);
		expect(before.whole?.all?.[1], "every turn is counted").toBe(300);
	});

	it("counts the rows old enough before against those it took", async () => {
		await unevenTurns();

		const shed = await shedAgreeing({ byHand: true }, dir);

		expect(shed.old).toEqual([
			{ tool_calls: 2, inner_calls: 0, dropped_calls: 0, turns: 240 },
			{ tool_calls: 0, inner_calls: 0, dropped_calls: 0, turns: 0 },
		]);
		if (shed.settled.kind !== "shed") throw new Error(shed.settled.kind);
		expect(shed.settled.record.tables.map((t) => [t.table, t.shed])).toEqual([
			["tool_calls", 2],
			["inner_calls", 0],
			["dropped_calls", 0],
			["turns", 240],
		]);
	});

	it("says each sum that came apart by a cent or a turn, and none closer", () => {
		const before = {
			whole: { all: [10.004, 5] },
			model: { a: [4, 2], b: [6.004, 3] },
		} as const;

		expect(
			sumsApart(before, {
				whole: { all: [10.0041, 5] },
				model: { a: [4.01, 2], c: [6.004, 3] },
			}),
		).toEqual([
			"model a: 4.00 over 2 turns before, 4.01 over 2 after.",
			"model b: 6.00 over 3 turns before, 0.00 over 0 after.",
			"model c: 0.00 over 0 turns before, 6.00 over 3 after.",
		]);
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
