/**
 * Whether what a hypha merged has reached the person's machines: on
 * every machine whose build holds its repository, with no landing
 * undone on trunk, and never where the node or a host gave no answer.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { BuiltFrom } from "../../../../lib/mesh/built-from.ts";
import {
	buildsSaid,
	concludeAwaits,
	deliveryOf,
	heldAgainst,
	keepConcludeAwaits,
	keepHeldAgainst,
	leaveForGood,
	undoneAskOf,
	undoneFrom,
} from "../../../../lib/mesh/looks/delivered.ts";
import { ownChanges } from "../../../../lib/mesh/looks/own-landed.ts";
import { keepOfCommit } from "../../../../lib/mesh/looks/trunk-held.ts";
import { keepStanding } from "../../../support/kept-changes.ts";

const NOON = Date.parse("2026-12-16T12:00:00Z");
const MINUTE = 60_000;
const BUILD = "d3049eb44b15c83bcf8d2f46f63d9f7ec8d368a3";
const OTHER_BUILD = "0123456789abcdef0123456789abcdef01234567";
const MERGED_AS = "fedcba9876543210fedcba9876543210fedcba98";
const WIDGETS = "github.com/acme/widgets";
const HYPHA = "QEST-20261215-ABC123";
const PULL = "https://github.com/acme/widgets/pull/51";

let root: string;
let dir: string;
let trunkHeld: string;
beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "delivered-"));
	dir = join(root, "own-changes");
	trunkHeld = join(root, "trunk-held");
});
afterEach(() => rmSync(root, { recursive: true, force: true }));

/** The hypha's one change, merged onto main a minute before noon as `commit`. */
function merged(commit: string | undefined = MERGED_AS) {
	keepStanding(dir, HYPHA, PULL, {
		state: "merged",
		readAt: NOON,
		mergedAt: NOON - MINUTE,
		onTrunk: true,
		base: "main",
		...(commit === "" ? {} : { commit }),
	});
	return ownChanges(dir, HYPHA);
}

/** Kestrel and osprey, each built from a commit that holds the widgets' trunk as of a time. */
function machines(kestrel: number, osprey?: number): BuiltFrom[] {
	keepOfCommit(trunkHeld, BUILD, WIDGETS, kestrel, NOON);
	if (osprey === undefined) {
		return [{ machine: "kestrel", commit: BUILD, since: NOON }];
	}
	keepOfCommit(trunkHeld, OTHER_BUILD, WIDGETS, osprey, NOON);
	return [
		{ machine: "kestrel", commit: BUILD, since: NOON },
		{ machine: "osprey", commit: OTHER_BUILD, since: NOON },
	];
}

/** The host's answer to a search for the merge: the commits whose messages it gives. */
const searched = (...said: string[]) =>
	JSON.stringify({ count: said.length, said });

/**
 * Hold the hypha's changes against `built`, the host answering each
 * ask with `answer`, or with nothing where it is null.
 */
function held(
	changes: ReturnType<typeof ownChanges>,
	built: readonly BuiltFrom[] | undefined,
	answer: string | null = searched("Merge it"),
) {
	return deliveryOf(changes, {
		trunkHeld,
		built: async () => built,
		gh: async () => answer ?? undefined,
		now: NOON,
	});
}

describe("holding what a hypha merged against their machines", () => {
	it("is delivered once every machine's build holds the merge, naming each build", async () => {
		expect(await held(merged(), machines(NOON, NOON + MINUTE))).toEqual({
			found: "delivered",
			to: [
				{ machine: "kestrel", commit: BUILD },
				{ machine: "osprey", commit: OTHER_BUILD },
			],
			changes: [PULL],
		});
	});

	it("waits while one machine's build is older than the merge", async () => {
		expect(await held(merged(), machines(NOON, NOON - 5 * MINUTE))).toEqual({
			found: "waits",
		});
	});

	it("waits where the hypha merged nothing onto trunk", async () => {
		keepStanding(dir, HYPHA, PULL, { state: "open", readAt: NOON });

		expect(await held(ownChanges(dir, HYPHA), machines(NOON))).toEqual({
			found: "waits",
		});
	});

	it("is unanswered where no node says what their machines are built from", async () => {
		expect(await held(merged(), undefined)).toEqual({ found: "unanswered" });
	});

	it("is unanswered where the host said nothing of what a machine's build holds", async () => {
		const built = [{ machine: "kestrel", commit: BUILD, since: NOON }];

		expect(await held(merged(), built, null)).toEqual({
			found: "unanswered",
		});
	});

	it("is undone where a commit on trunk says it reverts the merge", async () => {
		const reverting = `Revert "Merge it"\n\nThis reverts commit ${MERGED_AS}, reversing\nchanges made to ${BUILD}.`;

		expect(
			await held(merged(), machines(NOON), searched("Merge it", reverting)),
		).toEqual({ found: "undone", changes: [PULL] });
	});

	it("is unanswered where the host won't say whether the merge was undone", async () => {
		expect(await held(merged(), machines(NOON), null)).toEqual({
			found: "unanswered",
		});
		expect(
			await held(merged(), machines(NOON), '{"message":"Validation Failed"}'),
		).toEqual({ found: "unanswered" });
	});

	it("is unanswered where the record keeps no commit the merge was made as", async () => {
		expect(await held(merged(""), machines(NOON))).toEqual({
			found: "unanswered",
		});
	});
});

describe("asking a host whether a merge was undone", () => {
	it("searches the repository's trunk for the commit, on github.com", () => {
		expect(undoneAskOf(WIDGETS, MERGED_AS)).toEqual([
			"api",
			"--hostname",
			"github.com",
			"--method",
			"GET",
			"search/commits",
			"-f",
			`q=repo:acme/widgets ${MERGED_AS}`,
			"-f",
			"per_page=100",
			"--jq",
			"{count: .total_count, said: [.items[].commit.message]}",
		]);
	});

	it("asks nothing of another host, or of a commit not shaped as one", () => {
		expect(undoneAskOf("example.org/acme/widgets", MERGED_AS)).toBeUndefined();
		expect(undoneAskOf(WIDGETS, "main")).toBeUndefined();
	});

	it("reads a revert only from a message that names the commit whole", () => {
		const other = `This reverts commit ${BUILD}.`;

		expect(
			undoneFrom(searched("Merge it", other), MERGED_AS),
			"a revert of another commit undoes this one",
		).toBe(false);
		expect(
			undoneFrom(searched(`This reverts commit ${MERGED_AS}.`), MERGED_AS),
			"a revert of this commit is not read",
		).toBe(true);
		expect(undoneFrom("", MERGED_AS)).toBeUndefined();
	});
});

describe("what a hypha's record keeps of delivery", () => {
	it("keeps that a conclude of it was held for delivery", () => {
		merged();

		expect(concludeAwaits(dir, HYPHA), "kept before any was held").toBe(false);
		keepConcludeAwaits(dir, HYPHA, NOON);
		expect(concludeAwaits(dir, HYPHA), "the held conclude is not kept").toBe(
			true,
		);
	});

	it("is held once against the same builds, in whatever order they are said", () => {
		merged();
		const [kestrel, osprey] = machines(NOON, NOON);
		if (!kestrel || !osprey) throw new Error("two machines were made");

		keepHeldAgainst(dir, HYPHA, buildsSaid([kestrel, osprey]));

		expect(
			heldAgainst(dir, HYPHA, buildsSaid([osprey, kestrel])),
			"the same builds in another order read as others",
		).toBe(true);
		expect(
			heldAgainst(dir, HYPHA, buildsSaid([kestrel])),
			"other builds read as the ones it was held against",
		).toBe(false);
	});

	it("is held against no build once it is left for good", () => {
		merged();

		leaveForGood(dir, HYPHA);

		expect(
			heldAgainst(dir, HYPHA, "kestrel=anything"),
			"a hypha left for good is held again",
		).toBe(true);
	});
});
