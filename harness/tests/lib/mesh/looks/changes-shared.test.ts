/**
 * A quest's changes shared between the machines its sessions ran on:
 * what a pass writes beside the quest's record, what it takes in of
 * the other machines' files, and how a quest's changes then read.
 */

import { mkdtempSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { sharedChangesFrom } from "../../../../lib/internal/carry/shared-changes.ts";
import {
	shareEveryQuests,
	shareQuestChanges,
} from "../../../../lib/mesh/looks/changes-shared.ts";
import {
	keepProposed,
	proposedOnThisMachine,
	proposingQuest,
	saidElsewhereBeside,
} from "../../../../lib/mesh/looks/own-changes.ts";
import {
	changesKeptHere,
	dueToAsk,
	keepStands,
	ownChanges,
	type Stands,
	tallyOf,
} from "../../../../lib/mesh/looks/own-landed.ts";
import { openLeftCount } from "../../../../lib/mesh/looks/own-open.ts";
import {
	fileFrom,
	keepStanding,
	mergedOnTrunk,
	pullOfWidgets as pull,
	questHeld,
	rowsWrittenBy,
	seatKept,
} from "../../../support/kept-changes.ts";

const QUEST = "QEST-20261201-SHARE2";
const OTHER = "QEST-20261202-SHARE3";
/** The id the hypha had, or took, under the other prefix an id opens with. */
const TWIN = "HYPH-20261201-SHARE2";
const NOON = Date.parse("2026-12-16T12:00:00Z");
const HOUR = 3_600_000;

let root: string;
let own: string;
let quests: string;
let questDir: string;
beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "changes-shared-"));
	own = join(root, "own-changes");
	quests = join(root, "quests");
	questDir = questHeld(quests, QUEST);
});
afterEach(() => rmSync(root, { recursive: true, force: true }));

/** One pass over the quest on kestrel at `now`. */
const pass = (now = NOON, ran = true) =>
	shareQuestChanges({
		ownChanges: own,
		questDir,
		quest: QUEST,
		machine: "kestrel",
		now,
		ran,
	});

/** A change as a test reads it: its address and how it stands. */
const read = (changes: readonly { url: string; stands?: Stands }[]) =>
	changes
		.map((one) => [one.url, one.stands?.state ?? "unread"])
		.sort((a, b) => String(a[0]).localeCompare(String(b[0])));

describe("a pass over a hypha's changes", () => {
	it("writes this machine's own beside the hypha's record, for another machine to read", () => {
		keepStanding(own, QUEST, pull(1), mergedOnTrunk(NOON - HOUR));

		pass();

		const view = sharedChangesFrom(questDir, QUEST, "osprey", NOON);
		expect(view.from.map((one) => [one.machine, read(one.changes)])).toEqual([
			["kestrel", [[pull(1), "merged"]]],
		]);
	});

	it("reads what another machine said it proposed after this machine's own, marked as said", () => {
		keepStanding(own, QUEST, pull(1), { state: "open", readAt: NOON - HOUR });
		fileFrom(
			questDir,
			QUEST,
			"osprey",
			[
				{ url: pull(2), stands: mergedOnTrunk(NOON - 3 * HOUR, "Draw it") },
				{ url: pull(3) },
			],
			{ written: NOON - HOUR },
		);

		const { whole } = pass();

		expect([
			[...whole],
			ownChanges(own, QUEST).map((one) => [
				one.url,
				one.stands?.state ?? "unread",
				one.said === true,
			]),
			tallyOf(ownChanges(own, QUEST))?.onMain,
			// Sealed here, the one osprey left unread would be left with nobody.
			openLeftCount(own, QUEST),
		]).toEqual([
			["osprey"],
			[
				[pull(1), "open", false],
				[pull(2), "merged", true],
				[pull(3), "unread", true],
			],
			1,
			2,
		]);
	});

	it("keeps another machine's word apart: never this machine's own, and never sent on as its own", () => {
		fileFrom(
			questDir,
			QUEST,
			"osprey",
			[{ url: pull(2), stands: mergedOnTrunk(NOON - HOUR) }],
			{ written: NOON },
		);

		pass();
		pass(NOON + HOUR);

		expect([
			changesKeptHere(own, QUEST),
			proposedOnThisMachine(own, pull(2)),
			proposingQuest(own, pull(2)),
			rowsWrittenBy(questDir, "kestrel"),
		]).toEqual([[], false, undefined, []]);
	});

	// A file is whoever could write there: its «merged» must not end this
	// machine's asks about a change of its own.
	it("reads a change this machine keeps as this machine read it, whatever another said", () => {
		keepStanding(own, QUEST, pull(1), { state: "open", readAt: NOON - HOUR });
		keepStanding(own, QUEST, pull(2), mergedOnTrunk(NOON - 5 * HOUR));
		keepStanding(own, QUEST, pull(3), { state: "open", readAt: NOON });
		fileFrom(
			questDir,
			QUEST,
			"osprey",
			[
				{ url: pull(1), stands: mergedOnTrunk(NOON - 2 * HOUR) },
				{ url: pull(2), stands: { state: "open", readAt: NOON } },
				{ url: pull(3), stands: { state: "closed", readAt: NOON - HOUR } },
			],
			{ written: NOON },
		);

		pass();

		expect([
			read(ownChanges(own, QUEST)),
			ownChanges(own, QUEST).filter((one) => one.said),
			dueToAsk(ownChanges(own, QUEST), NOON + HOUR).pulls.map((one) => one.url),
		]).toEqual([
			[
				[pull(1), "open"],
				[pull(2), "merged"],
				[pull(3), "open"],
			],
			[],
			[pull(1), pull(3)],
		]);
	});

	it("asks of this machine's own before any another machine said, however long ago that was read", () => {
		keepStanding(own, QUEST, pull(1), { state: "open", readAt: NOON });
		fileFrom(
			questDir,
			QUEST,
			"osprey",
			[
				{ url: pull(2) },
				{ url: pull(3), stands: { state: "open", readAt: NOON - 9 * HOUR } },
			],
			{ written: NOON },
		);
		pass();

		const due = dueToAsk(ownChanges(own, QUEST), NOON + HOUR);

		expect(due.pulls.map((one) => one.url)).toEqual([
			pull(1),
			pull(2),
			pull(3),
		]);
	});

	it("has a change another machine last read open asked of again from here, and keeps what its host says", () => {
		fileFrom(
			questDir,
			QUEST,
			"osprey",
			[{ url: pull(4), stands: { state: "open", readAt: NOON - HOUR } }],
			{ written: NOON - HOUR },
		);
		pass();

		const due = dueToAsk(ownChanges(own, QUEST), NOON);
		for (const change of due.pulls) {
			keepStands(change, mergedOnTrunk(NOON - 30 * 60_000));
		}
		// The machine that said it open says so again, with nothing newer.
		pass(NOON + HOUR);

		expect([
			due.pulls.map((one) => one.url),
			read(ownChanges(own, QUEST)),
		]).toEqual([[pull(4)], [[pull(4), "merged"]]]);
	});

	it("counts a machine whole only where its file says the whole of what its sessions proposed", () => {
		fileFrom(questDir, QUEST, "osprey", [], { written: NOON });
		fileFrom(questDir, QUEST, "skiff", [], { written: NOON, unkept: true });
		fileFrom(questDir, QUEST, "tern", [{ url: pull(1) }], {
			written: NOON,
			more: 3,
		});
		fileFrom(questDir, QUEST, "tern-2", [{ url: pull(2) }], {
			written: NOON,
			names: { quest: OTHER },
		});

		const { whole, unread } = pass();

		expect([[...whole], unread, read(ownChanges(own, QUEST))]).toEqual([
			["osprey"],
			[
				{
					name: "changes-from-tern-2.json",
					why: "it names another hypha, or none",
				},
			],
			[[pull(1), "unread"]],
		]);
	});

	it("reads a machine's file that names the hypha by its other id", () => {
		fileFrom(questDir, QUEST, "osprey", [{ url: pull(1) }], {
			written: NOON,
			names: { quest: TWIN },
		});

		const { whole, unread } = pass();

		expect([[...whole], unread, read(ownChanges(own, QUEST))]).toEqual([
			["osprey"],
			[],
			[[pull(1), "unread"]],
		]);
	});

	// A row that read whole with a machine's changes left out is the
	// reading the whole count is there to end.
	it("counts no machine whole whose rows it couldn't keep", () => {
		fileFrom(
			questDir,
			QUEST,
			"osprey",
			[{ url: pull(2), stands: mergedOnTrunk(NOON - HOUR) }],
			{ written: NOON },
		);
		writeFileSync(saidElsewhereBeside(own), "a file where the record goes");

		expect([[...pass().whole], read(ownChanges(own, QUEST))]).toEqual([[], []]);
	});

	it("does nothing for a hypha this machine doesn't hold", () => {
		keepProposed(own, OTHER, [pull(1)]);

		const { whole } = shareQuestChanges({
			ownChanges: own,
			questDir: join(quests, OTHER),
			quest: OTHER,
			machine: "kestrel",
			now: NOON,
			ran: true,
		});

		expect([[...whole], readdirSync(quests)]).toEqual([[], [QUEST]]);
	});

	// The gathering hands over a quest's name as another machine said it.
	it("writes nothing for a name that is no hypha's id, though a folder answers to it", () => {
		const beside = questHeld(root, "beside");

		shareQuestChanges({
			ownChanges: own,
			questDir: join(quests, "../beside"),
			quest: "../beside",
			machine: "kestrel",
			now: NOON,
			ran: true,
		});

		expect(readdirSync(join(beside, "attachments"))).toEqual([]);
	});

	it("writes for a hypha whose id opens with the newer of its two prefixes", () => {
		const newer = "HYPH-20261216-SHARE4";
		const questDir = questHeld(quests, newer);
		keepProposed(own, newer, [pull(9)]);

		shareQuestChanges({
			ownChanges: own,
			questDir,
			quest: newer,
			machine: "kestrel",
			now: NOON,
			ran: true,
		});

		expect(rowsWrittenBy(questDir, "kestrel")).toEqual([{ url: pull(9) }]);
	});
});

describe("a day's sweep of what a machine keeps", () => {
	/** Sweep kestrel's record at `now`. */
	const sweep = (now: number) =>
		shareEveryQuests({ ownChanges: own, quests, machine: "kestrel", now });

	it("says every hypha's changes beside its record once a UTC day, whoever asks", () => {
		const otherDir = questHeld(quests, OTHER);
		keepProposed(own, QUEST, [pull(1)]);
		keepProposed(own, OTHER, [pull(2)]);
		keepProposed(own, "01a27dfd-82e6-72a8-8018-3091fc286b82", [pull(3)]);

		const first = sweep(NOON);
		keepProposed(own, OTHER, [pull(4)]);
		const sameDay = sweep(NOON + HOUR);
		const said = () =>
			sharedChangesFrom(otherDir, OTHER, "osprey", NOON + 24 * HOUR).from.map(
				(one) => read(one.changes),
			);
		const before = said();
		const nextDay = sweep(NOON + 24 * HOUR);

		expect([first, sameDay, before, nextDay, said()]).toEqual([
			2,
			0,
			[[[pull(2), "unread"]]],
			2,
			[
				[
					[pull(2), "unread"],
					[pull(4), "unread"],
				],
			],
		]);
	});

	// A cell that only read or reviewed proposed nothing, and its row at
	// home stayed in part for want of its machine's word.
	it("says a hypha whose sessions ran here proposed nothing, where this machine keeps its sessions", () => {
		const otherDir = questHeld(quests, OTHER);
		seatKept(questDir, "kestrel");
		seatKept(otherDir, "osprey");

		const swept = sweep(NOON);

		const said = (dir: string, quest: string) =>
			sharedChangesFrom(dir, quest, "tern", NOON).from.map((one) => [
				one.machine,
				one.changes.length,
			]);
		expect([swept, said(questDir, QUEST), said(otherDir, OTHER)]).toEqual([
			1,
			[["kestrel", 0]],
			[],
		]);
	});

	it("marks no day where it keeps nothing, so the first change kept is swept the same day", () => {
		const none = sweep(NOON);
		keepProposed(own, QUEST, [pull(1)]);

		expect([none, sweep(NOON + HOUR)]).toEqual([0, 1]);
	});
});
