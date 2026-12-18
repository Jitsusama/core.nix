/**
 * One close call rings the person once, however many rows it raises.
 *
 * A close by id that names several hyphae raises a row for each one
 * held for their word, and each rang them: a count one past the last
 * is a new ask to whatever rings. So each row a call raises after its
 * first is said as that ask said again, a start's count past it,
 * which the bell of their shell lets by unrung
 * (modules/quickshell/WantRaisings.js). The first row raised is the
 * one their list shows, and each of the rest comes up as the one
 * before it is answered (lib/guardian/rows-in-order.ts).
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { forgetNoPerson } from "../../../../lib/internal/session/no-person.ts";
import { aHomeEachCase } from "../../support/held-rows.ts";
import { succeeded } from "../_helpers.ts";
import { theirSession } from "../support/their-session.ts";

/**
 * How far past a count an ask is said for the bell to read it as
 * that ask said again, as lib/internal/session/wants.ts keeps it.
 */
const A_START_APART = 1000;

/** The answer a row offers that keeps its hypha open. */
const KEEP = "Keep It Open";

aHomeEachCase("rings-once-");

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "rings-once-quests-"));
	vi.stubEnv("XDG_CACHE_HOME", join(root, "cache"));
});

afterEach(() => {
	forgetNoPerson();
	rmSync(root, { recursive: true, force: true });
});

/**
 * A session the person wrote in that made hyphae titled `titles`
 * and put each down: a retire of some by id in one call, the count
 * of the row that stands and their keeping it open.
 */
async function putDown(titles: readonly string[]) {
	const { state, act, row, picks } = theirSession(root, ["make it so"], true);
	const ids: string[] = [];
	for (const title of titles) {
		succeeded(await act({ action: "create", title }));
		ids.push(state.questId ?? "");
		succeeded(await act({ action: "unload" }));
	}
	const retires = (some: readonly string[]) =>
		act({ action: "retire", id: some.join(","), reason: "no longer wanted" });
	const count = () => row()?.ask?.raised ?? Number.NaN;
	const keeps = () => picks(KEEP);
	return { ids, retires, row, count, keeps };
}

describe("a close by id that names several hyphae held for their word", () => {
	it("says the second row it raises a start's count past the first, as that ask said again", async () => {
		const { ids, retires, row, count, keeps } = await putDown([
			"Calm Water",
			"Far Gate",
		]);

		await retires(ids);

		expect(row()?.said).toContain("Calm Water");
		const first = count();
		expect(keeps(), "the first row took no answer").toBe(true);
		expect(row()?.said).toContain("Far Gate");
		expect(count() - first).toBeGreaterThanOrEqual(A_START_APART);
	});

	it("says each row after the first that far past the one before it", async () => {
		const { ids, retires, count, keeps } = await putDown([
			"Calm Water",
			"Far Gate",
			"Near Gate",
		]);

		await retires(ids);

		const first = count();
		keeps();
		const second = count();
		keeps();
		expect(second - first).toBeGreaterThanOrEqual(A_START_APART);
		expect(count() - second).toBeGreaterThanOrEqual(A_START_APART);
	});
});

describe("a close by id in a call after one that raised a row", () => {
	it("raises its row as a new ask, which rings as ever", async () => {
		const { ids, retires, count, keeps } = await putDown([
			"Calm Water",
			"Far Gate",
		]);
		await retires(ids.slice(0, 1));
		const first = count();

		await retires(ids.slice(1));

		// It waits behind the first, and comes up once that is answered.
		keeps();
		expect(count()).toBeGreaterThan(first);
		expect(count() - first).toBeLessThan(A_START_APART);
	});
});
