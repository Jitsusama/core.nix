/**
 * Whether what a hypha merged has reached the person's machines: on
 * every machine whose build holds its repository, with no landing
 * undone on trunk, and never where the node or a host gave no answer.
 */

import { mkdtempSync, rmSync, statSync, utimesSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { BuiltFrom } from "../../../../lib/mesh/built-from.ts";
import {
	buildsSaid,
	concludeAwaits,
	deliveryOf,
	forgetConcludeAwaits,
	heldAgainst,
	keepConcludeAwaits,
	keepHeldAgainst,
	keepOnce,
	keepTried,
	leaveForGood,
	MOST_TRIES_A_BUILD,
	triedAgainst,
	undoneAskOf,
	undoneFrom,
	undoneOnTrunk,
} from "../../../../lib/mesh/looks/delivered.ts";
import { ownerFolder } from "../../../../lib/mesh/looks/own-changes.ts";
import {
	landingsOf,
	ownChanges,
} from "../../../../lib/mesh/looks/own-landed.ts";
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

/**
 * The host's answer to a search for the merge: the merge itself, then
 * a commit for each other message it gives.
 */
const searched = (...said: string[]) =>
	JSON.stringify({
		count: said.length,
		cut: false,
		said: said.map((message, at) => ({
			sha: at === 0 ? MERGED_AS : `${at}`.padStart(40, "0"),
			message,
		})),
	});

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
			"{count: .total_count, cut: .incomplete_results, said: [.items[] | {sha, message: .commit.message}]}",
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
			undoneFrom(
				searched("Merge it", `This reverts commit ${MERGED_AS}.`),
				MERGED_AS,
			),
			"a revert of this commit is not read",
		).toBe(true);
		expect(undoneFrom("", MERGED_AS)).toBeUndefined();
	});

	it("knows nothing from an answer that is not whole or does not hold the merge itself", () => {
		const whole = JSON.parse(searched("Merge it"));

		expect(
			undoneFrom(JSON.stringify({ ...whole, cut: true }), MERGED_AS),
		).toBeUndefined();
		expect(
			undoneFrom(JSON.stringify({ ...whole, count: 101 }), MERGED_AS),
		).toBeUndefined();
		expect(
			undoneFrom(JSON.stringify({ count: 0, cut: false, said: [] }), MERGED_AS),
		).toBeUndefined();
		expect(undoneFrom(searched("Merge it"), BUILD)).toBeUndefined();
	});

	it("asks nothing of a change merged beneath another, which stands with the one it merged into", async () => {
		const [landing] = landingsOf(merged());
		if (!landing?.change.stands) throw new Error("the merge landed");
		const beneath = {
			...landing,
			change: {
				...landing.change,
				stands: { ...landing.change.stands, onTrunk: false },
			},
		};
		const asked: (readonly string[])[] = [];

		const undone = await undoneOnTrunk([beneath], async (args) => {
			asked.push(args);
			return undefined;
		});

		expect(undone).toEqual([]);
		expect(asked).toEqual([]);
	});
});

describe("what a hypha's record keeps of delivery", () => {
	it("keeps that a conclude of it was held for delivery", () => {
		merged();

		expect(concludeAwaits(dir, HYPHA, [PULL]), "kept before any was held").toBe(
			false,
		);
		keepConcludeAwaits(dir, HYPHA, [PULL]);
		expect(
			concludeAwaits(dir, HYPHA, [PULL]),
			"the held conclude is not kept",
		).toBe(true);
	});

	it("keeps a held conclude only for the changes it was held with, until it is forgotten", () => {
		merged();
		const later = "https://github.com/acme/widgets/pull/52";
		keepConcludeAwaits(dir, HYPHA, [PULL]);

		expect(
			concludeAwaits(dir, HYPHA, [later, PULL]),
			"a conclude held before a later change stands for it too",
		).toBe(false);
		forgetConcludeAwaits(dir, HYPHA);
		expect(
			concludeAwaits(dir, HYPHA, [PULL]),
			"a held conclude that was forgotten still stands",
		).toBe(false);
	});

	it("is tried against the same builds a few times and then waits for others", () => {
		merged();
		const builds = "kestrel=one";

		keepTried(dir, HYPHA, builds, MOST_TRIES_A_BUILD - 1);
		expect(triedAgainst(dir, HYPHA, builds)).toBe(MOST_TRIES_A_BUILD - 1);
		expect(
			heldAgainst(dir, HYPHA, builds),
			"a hypha with a try left reads as held",
		).toBe(false);

		keepTried(dir, HYPHA, builds, MOST_TRIES_A_BUILD);
		expect(
			heldAgainst(dir, HYPHA, builds),
			"a hypha tried as often as one is gets tried again",
		).toBe(true);
		expect(triedAgainst(dir, HYPHA, "kestrel=other")).toBe(0);
		expect(
			heldAgainst(dir, HYPHA, "kestrel=other"),
			"tries against one build count against another",
		).toBe(false);
	});

	it("leaves the time its record was last written as it was", () => {
		merged();
		const folder = ownerFolder(dir, HYPHA);
		const before = new Date(NOON - 20 * 24 * 60 * MINUTE);
		utimesSync(folder, before, before);

		keepHeldAgainst(dir, HYPHA, "kestrel=one");
		keepOnce(dir, HYPHA, ".delivery-said", NOON);

		expect(statSync(folder).mtimeMs).toBe(before.getTime());
	});

	it("keeps a thing said once for one caller alone", () => {
		merged();

		expect(
			keepOnce(dir, HYPHA, ".delivery-said", NOON),
			"the first caller is refused",
		).toBe(true);
		expect(
			keepOnce(dir, HYPHA, ".delivery-said", NOON),
			"a second caller keeps it too",
		).toBe(false);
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
