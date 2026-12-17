/**
 * A quest's changes on the machine a carry brought its session to:
 * each the carry named stands as the quest's other machines said
 * beside its record, until this machine's own ask of its host is
 * answered, so the count there is the count it left.
 */

import { mkdtempSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { keepArrivedProposed } from "../../../../lib/internal/carry/proposed-along.ts";
import { shareQuestChanges } from "../../../../lib/mesh/looks/changes-shared.ts";
import {
	keepProposed,
	ownChangesBeside,
} from "../../../../lib/mesh/looks/own-changes.ts";
import {
	changesKeptHere,
	dueToAsk,
	keepStands,
	onTrunkSince,
	ownChanges,
	type Stands,
	tallyOf,
} from "../../../../lib/mesh/looks/own-landed.ts";
import { openLeftCount } from "../../../../lib/mesh/looks/own-open.ts";
import {
	fileFrom,
	mergedOnTrunk,
	pullOfWidgets as pull,
	questHeld,
	rowsWrittenBy,
} from "../../../support/kept-changes.ts";

const QUEST = "QEST-20261204-CARRY2";
const SESSION = "01a24553-carried";
const HOUR = 3_600_000;
const NOON = Date.parse("2026-12-17T12:00:00Z");
/** When the carry arrived on kestrel. */
const ARRIVED = NOON - HOUR;
/** When the first two changes merged, as osprey read their host. */
const FIRST = NOON - 30 * HOUR;
const SECOND = NOON - 20 * HOUR;

let root: string;
let looks: string;
let own: string;
let questDir: string;
beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "as-left-"));
	looks = join(root, "looks");
	own = ownChangesBeside(looks);
	questDir = questHeld(join(root, "quests"), QUEST);
});
afterEach(() => rmSync(root, { recursive: true, force: true }));

/** Osprey, the machine left, says how the quest's changes stood there. */
function ospreySaid(
	changes: readonly { readonly url: string; readonly stands?: Stands }[],
): void {
	fileFrom(questDir, QUEST, "osprey", changes, { written: ARRIVED - HOUR });
}

/**
 * The session arrives on kestrel, its done file naming `proposed` of
 * its quest, where kestrel holds its quests' records at `questsAt`.
 */
function arrive(
	proposed: readonly { readonly url: string; readonly merged?: number }[],
	questsAt: string = join(root, "quests"),
): void {
	keepArrivedProposed(
		{
			session: SESSION,
			quest: QUEST,
			cwd: "src/app",
			trees: [],
			proposed: { quest: proposed },
		},
		{ scratch: join(root, "workspaces", QUEST), looksInto: looks, questsAt },
		undefined,
		ARRIVED,
	);
}

/** Kestrel's pass over the quest's changes, which takes in what osprey said. */
function pass(): void {
	shareQuestChanges({
		ownChanges: own,
		questDir,
		quest: QUEST,
		machine: "kestrel",
		now: NOON,
		ran: true,
	});
}

/** A session carried with two changes on trunk and one open, as osprey read them. */
function carriedWithThree(): void {
	ospreySaid([
		{ url: pull(1), stands: mergedOnTrunk(FIRST) },
		{ url: pull(2), stands: mergedOnTrunk(SECOND) },
		{ url: pull(3), stands: { state: "open", readAt: ARRIVED - 2 * HOUR } },
	]);
	arrive([
		{ url: pull(1), merged: FIRST },
		{ url: pull(2), merged: SECOND },
		{ url: pull(3) },
	]);
	pass();
}

describe("a hypha's changes where a carry brought its session", () => {
	it("count as they did on the machine left, before this one has asked a host", () => {
		carriedWithThree();

		const changes = ownChanges(own, QUEST);

		expect(tallyOf(changes)).toMatchObject({
			proposed: 3,
			onMain: 2,
			last: SECOND,
			unread: 0,
		});
		expect(onTrunkSince(changes, SECOND)).toBe(1);
		expect(openLeftCount(own, QUEST), "only the open one may be open").toBe(1);
	});

	it("are each still asked of their host from here, the settled ones too", () => {
		carriedWithThree();

		const due = dueToAsk(ownChanges(own, QUEST), NOON);

		expect(due.pulls.map((one) => one.url).sort()).toEqual([
			pull(1),
			pull(2),
			pull(3),
		]);
		expect(
			due.pulls.map((one) => one.stands),
			"and none is asked of as though this machine had read it",
		).toEqual([undefined, undefined, undefined]);
	});

	it("stand as their host says once it answers here, whatever the machine left said", () => {
		carriedWithThree();
		const [third] = dueToAsk(ownChanges(own, QUEST), NOON).pulls.filter(
			(one) => one.url === pull(3),
		);
		if (third === undefined) throw new Error("the open one is not due");

		keepStands(third, mergedOnTrunk(NOON - HOUR));

		expect(tallyOf(ownChanges(own, QUEST))).toMatchObject({
			proposed: 3,
			onMain: 3,
			last: NOON - HOUR,
		});
		expect(
			ownChanges(own, QUEST).filter((one) => one.asLeft).length,
			"and it no longer stands as another machine said",
		).toBe(2);
	});

	it("leave this machine's own record unread, and its file beside the record saying so", () => {
		carriedWithThree();
		pass();

		expect(
			changesKeptHere(own, QUEST).map((one) => one.stands),
			"another machine's word is never written as this machine's reading",
		).toEqual([undefined, undefined, undefined]);
		expect(rowsWrittenBy(questDir, "kestrel")).toHaveLength(3);
		expect(rowsWrittenBy(questDir, "kestrel")).toEqual(
			expect.arrayContaining(
				[pull(1), pull(2), pull(3)].map((url) => ({ url })),
			),
		);
	});

	it("merged when the carry's mark says, where the machine left gave no time", () => {
		ospreySaid([
			{
				url: pull(1),
				stands: { state: "merged", readAt: ARRIVED - HOUR, onTrunk: true },
			},
		]);
		arrive([{ url: pull(1), merged: FIRST }]);
		pass();

		expect(tallyOf(ownChanges(own, QUEST))).toMatchObject({
			onMain: 1,
			last: FIRST,
		});
	});

	it("stay not yet read where no other machine said how they stand", () => {
		ospreySaid([{ url: pull(1) }]);
		arrive([{ url: pull(1) }, { url: pull(2) }]);
		pass();

		expect(tallyOf(ownChanges(own, QUEST))).toMatchObject({
			proposed: 2,
			onMain: 0,
			unread: 2,
		});
	});
});

describe("a hypha's changes at the first count after its session arrived", () => {
	/** Three changes as osprey read them, and the arrival that names them. */
	function arrivedWithThree(questsAt?: string): void {
		ospreySaid([
			{ url: pull(1), stands: mergedOnTrunk(FIRST) },
			{ url: pull(2), stands: mergedOnTrunk(SECOND) },
			{ url: pull(3), stands: { state: "open", readAt: ARRIVED - 2 * HOUR } },
		]);
		arrive(
			[
				{ url: pull(1), merged: FIRST },
				{ url: pull(2), merged: SECOND },
				{ url: pull(3) },
			],
			questsAt,
		);
	}

	it("count as they did on the machine left, before any pass of this machine's", () => {
		arrivedWithThree();

		const changes = ownChanges(own, QUEST);

		expect(tallyOf(changes)).toMatchObject({
			proposed: 3,
			onMain: 2,
			last: SECOND,
			unread: 0,
		});
		expect(openLeftCount(own, QUEST), "only the open one may be open").toBe(1);
	});

	it("are each still asked of their host from here", () => {
		arrivedWithThree();

		expect(
			dueToAsk(ownChanges(own, QUEST), NOON)
				.pulls.map((one) => one.url)
				.sort(),
		).toEqual([pull(1), pull(2), pull(3)]);
	});

	it("have nothing of this machine's own written beside the record by the arrival", () => {
		arrivedWithThree();

		expect(readdirSync(join(questDir, "attachments"))).toEqual([
			"changes-from-osprey.json",
		]);
		expect(
			changesKeptHere(own, QUEST).map((one) => one.stands),
			"nor another machine's word written as this machine's reading",
		).toEqual([undefined, undefined, undefined]);
	});

	it("are kept and not yet read where this machine holds no record of the hypha", () => {
		arrivedWithThree(join(root, "no-quests-here"));

		expect(tallyOf(ownChanges(own, QUEST))).toMatchObject({
			proposed: 3,
			onMain: 0,
			unread: 3,
		});
	});

	it("take in nothing said of another hypha than the one arrived for", () => {
		const other = "QEST-20261204-OTHER1";
		fileFrom(
			questHeld(join(root, "quests"), other),
			other,
			"osprey",
			[{ url: pull(9), stands: mergedOnTrunk(FIRST) }],
			{ written: ARRIVED - HOUR },
		);
		arrivedWithThree();

		expect(ownChanges(own, other)).toEqual([]);
	});
});

describe("a change this machine's own tool proposed", () => {
	it("is not yet read until its host answers here, whatever another machine said", () => {
		keepProposed(own, QUEST, [pull(1)]);
		ospreySaid([{ url: pull(1), stands: mergedOnTrunk(FIRST) }]);
		pass();

		const changes = ownChanges(own, QUEST);

		expect(tallyOf(changes)).toMatchObject({
			proposed: 1,
			onMain: 0,
			unread: 1,
		});
		expect(changes.filter((one) => one.asLeft)).toEqual([]);
	});
});
