/**
 * How many of a quest's own changes are kept as on trunk, since a time
 * where one is given: the landings a session's own reading counts.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { keepProposed } from "../../../../lib/mesh/looks/own-changes.ts";
import {
	keepStands,
	type OwnChange,
	onTrunkSince,
	ownChanges,
	type Stands,
} from "../../../../lib/mesh/looks/own-landed.ts";

const QUEST = "QEST-20261201-ABC123";
const NOON = Date.parse("2026-12-08T12:00:00Z");
const MINUTE = 60_000;

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "on-trunk-since-"));
});
afterEach(() => rmSync(dir, { recursive: true, force: true }));

/** A pull request's page in a made-up repository. */
const pull = (number: number) =>
	`https://github.com/acme/widgets/pull/${number}`;

/** The quest's changes. */
const kept = (): OwnChange[] => ownChanges(dir, QUEST);

/** Keep `number` as the quest's, standing as `stands`, read at noon. */
function standing(number: number, stands: Omit<Stands, "readAt">): void {
	keepProposed(dir, QUEST, [pull(number)]);
	const change = kept().find((one) => one.url === pull(number));
	if (change === undefined) throw new Error(`${pull(number)} is not kept`);
	keepStands(change, { ...stands, readAt: NOON });
}

describe("a quest's changes on trunk since a time", () => {
	it("counts those merged onto trunk at or after it, one whose host says no time by when it was read", () => {
		standing(1, {
			state: "merged",
			mergedAt: NOON - 10 * MINUTE,
			onTrunk: true,
		});
		standing(2, { state: "merged", mergedAt: NOON - MINUTE, onTrunk: true });
		standing(3, { state: "merged" });
		standing(4, { state: "open" });
		standing(5, { state: "closed" });

		expect([
			onTrunkSince(kept()),
			onTrunkSince(kept(), NOON - MINUTE),
			onTrunkSince(kept(), NOON),
			onTrunkSince(kept(), NOON + 1),
		]).toEqual([3, 2, 1, 0]);
	});

	it("counts every one on trunk where the time is no number, never none", () => {
		standing(1, { state: "merged", mergedAt: NOON - MINUTE, onTrunk: true });
		standing(2, { state: "merged", onTrunk: true });

		expect([
			onTrunkSince(kept(), Number.NaN),
			onTrunkSince(kept(), Number.POSITIVE_INFINITY),
		]).toEqual([2, 2]);
	});

	it("counts one merged beneath another by when the change it went into reached trunk", () => {
		const beneath = (number: number, base: string, head: string, at: number) =>
			standing(number, {
				state: "merged",
				mergedAt: at,
				onTrunk: base === "main",
				base,
				head,
			});
		beneath(3, "someone/two", "someone/three", NOON - 9 * MINUTE);
		beneath(2, "someone/one", "someone/two", NOON - 8 * MINUTE);
		beneath(1, "main", "someone/one", NOON - 5 * MINUTE);

		expect([
			onTrunkSince(kept()),
			onTrunkSince(kept(), NOON - 5 * MINUTE),
			onTrunkSince(kept(), NOON - 5 * MINUTE + 1),
		]).toEqual([3, 3, 0]);
	});

	it("counts none merged beneath a change that is still open", () => {
		standing(2, {
			state: "merged",
			mergedAt: NOON - 8 * MINUTE,
			onTrunk: false,
			base: "someone/one",
			head: "someone/two",
		});
		standing(1, { state: "open", base: "main", head: "someone/one" });

		expect(onTrunkSince(kept())).toBe(0);
	});
});
