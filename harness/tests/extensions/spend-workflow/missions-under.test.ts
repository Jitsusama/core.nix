/**
 * What a lead's row says of the hyphae under it: each row's `parent`,
 * the one hypha its record puts it under, and `under`, what every row
 * beneath it by `parent` spent and landed, at every depth, its own
 * left out.
 */

import { describe, expect, it } from "vitest";
import type { MissionRow } from "../../../extensions/spend-workflow/missions.ts";
import {
	type HyphaAbove,
	hyphaeAbove,
	rowsPlaced,
} from "../../../extensions/spend-workflow/missions-under.ts";
import { hyphaeSaid } from "../../../extensions/spend-workflow/reports.ts";
import { discoverQuests } from "../../../lib/internal/quest/discovery/discovery.ts";
import { seedQuest, useQuestsRoot } from "../../core/quest/support/quests.ts";

const LEAD = "QEST-20261201-LEAD01";
const MID = "QEST-20261202-MID002";
const LOW = "QEST-20261203-LOW003";
const SIDE = "QEST-20261204-SIDE04";
const LONE = "QEST-20261205-LONE05";

/** A change that reached trunk, as a row names it. */
const landing = (number: number) => ({
	url: `https://github.com/acme/widgets/pull/${number}`,
	at: number,
});

/** A row that spent a dollar here and landed nothing, but for what `over` says. */
const row = (quest: string, over: Partial<MissionRow> = {}): MissionRow => ({
	quest,
	here: 1,
	said: 0,
	day: 0,
	live: [],
	merged: [],
	unknown: [],
	open: 0,
	unread: 0,
	whole: true,
	...over,
});

/** What the hyphae a machine keeps say of who each is under, by id. */
const kept = (said: Readonly<Record<string, HyphaAbove>>) =>
	new Map(Object.entries(said));

/** Each row's `parent` by its hypha, the rows that say none left out. */
const parents = (rows: readonly MissionRow[]) =>
	Object.fromEntries(
		rows.flatMap((one) =>
			one.parent === undefined ? [] : [[one.quest, one.parent]],
		),
	);

/** Each row's `under` by its hypha, the rows that say none left out. */
const unders = (rows: readonly MissionRow[]) =>
	Object.fromEntries(
		rows.flatMap((one) =>
			one.under === undefined ? [] : [[one.quest, one.under]],
		),
	);

describe("the hypha a row is under", () => {
	it("is the one its record names as leading it, else its asker's, else the one its work split from", () => {
		const placed = rowsPlaced(
			[row(MID), row(LOW), row(SIDE), row(LONE)],
			kept({
				[LEAD]: {},
				[MID]: { leading: LEAD, asker: "SIDE04", splitFrom: "LOW003" },
				[LOW]: { asker: "MID002", splitFrom: "SIDE04" },
				[SIDE]: { splitFrom: "lead01" },
				[LONE]: {},
			}),
		);

		expect([parents(placed.rows), placed.unplaced]).toEqual([
			{ [MID]: LEAD, [LOW]: MID, [SIDE]: LEAD },
			0,
		]);
	});

	it("is said by its whole id where this machine keeps no such hypha, and nothing is said of a hypha this machine doesn't keep", () => {
		const placed = rowsPlaced(
			[row(MID), row(LONE)],
			kept({ [MID]: { leading: LEAD } }),
		);

		expect([parents(placed.rows), placed.unplaced]).toEqual([
			{ [MID]: LEAD },
			0,
		]);
	});

	it("is its maker's where its asker is the person or a cell no hypha here answers to", () => {
		const placed = rowsPlaced(
			[row(MID), row(LOW)],
			kept({
				[LEAD]: {},
				[MID]: { asker: "person", splitFrom: "LEAD01" },
				[LOW]: { asker: "GONE99", splitFrom: "LEAD01" },
			}),
		);

		expect([parents(placed.rows), placed.unplaced]).toEqual([
			{ [MID]: LEAD, [LOW]: LEAD },
			0,
		]);
	});
});

describe("the rows that name a cell no hypha here answers to", () => {
	it("say no parent and are counted, where the person's and those that name nobody are not", () => {
		const placed = rowsPlaced(
			[row(MID), row(LOW), row(SIDE), row(LONE)],
			kept({
				[MID]: { asker: "GONE99" },
				[LOW]: { splitFrom: "a1b2c3d4" },
				[SIDE]: { asker: "person" },
				[LONE]: {},
			}),
		);

		expect([
			parents(placed.rows),
			unders(placed.rows),
			placed.unplaced,
		]).toEqual([{}, {}, 2]);
	});

	it("count a tag two hyphae here share as answered by neither", () => {
		const placed = rowsPlaced(
			[row(LOW)],
			kept({
				"QEST-20261101-LEAD01": {},
				"HYPH-20261201-LEAD01": {},
				[LOW]: { asker: "LEAD01" },
			}),
		);

		expect([parents(placed.rows), placed.unplaced]).toEqual([{}, 1]);
	});
});

describe("what a lead's row says of the rows under it", () => {
	it("sums every row beneath it at every depth, its own left out, and a row with none beneath says nothing", () => {
		const placed = rowsPlaced(
			[
				row(LEAD, { here: 100, live: [landing(1)], open: 9 }),
				row(MID, {
					here: 20,
					said: 5,
					live: [landing(2), landing(3)],
					merged: [landing(4)],
					open: 1,
				}),
				row(LOW, {
					here: 3,
					said: 0.5,
					unknown: [landing(5)],
					unread: 2,
					open: 1,
				}),
				row(LONE, { here: 50, live: [landing(6)] }),
			],
			kept({
				[LEAD]: {},
				[MID]: { leading: LEAD },
				[LOW]: { asker: "MID002" },
				[LONE]: {},
			}),
		);

		expect(unders(placed.rows)).toEqual({
			[LEAD]: {
				quests: 2,
				here: 23,
				said: 5.5,
				live: 2,
				merged: 1,
				unknown: 1,
				open: 2,
				unread: 2,
				whole: true,
			},
			[MID]: {
				quests: 1,
				here: 3,
				said: 0.5,
				live: 0,
				merged: 0,
				unknown: 1,
				open: 1,
				unread: 2,
				whole: true,
			},
		});
	});

	it("counts a row beneath a hypha that spent nothing, which is no row itself", () => {
		const placed = rowsPlaced(
			[row(LEAD), row(LOW, { here: 7, merged: [landing(1)] })],
			kept({ [LEAD]: {}, [MID]: { leading: LEAD }, [LOW]: { leading: MID } }),
		);

		expect([parents(placed.rows), unders(placed.rows)]).toEqual([
			{ [LOW]: MID },
			{
				[LEAD]: {
					quests: 1,
					here: 7,
					said: 0,
					live: 0,
					merged: 1,
					unknown: 0,
					open: 0,
					unread: 0,
					whole: true,
				},
			},
		]);
	});

	it("is not whole where any row beneath it is in part, however deep", () => {
		const placed = rowsPlaced(
			[
				row(LEAD),
				row(MID),
				row(LOW, { whole: false, partly: "gone" }),
				row(SIDE),
			],
			kept({
				[LEAD]: {},
				[MID]: { leading: LEAD },
				[LOW]: { leading: MID },
				[SIDE]: { leading: LEAD },
			}),
		);

		expect(
			placed.rows.map((one) => [
				one.quest,
				one.under?.quests,
				one.under?.whole,
			]),
		).toEqual([
			[LEAD, 3, false],
			[MID, 1, false],
			[LOW, undefined, undefined],
			[SIDE, undefined, undefined],
		]);
	});

	it("keeps the rows in the order given and changes nothing else of them", () => {
		const rows = [row(LOW, { here: 2, title: "Low" }), row(LEAD, { said: 4 })];

		const placed = rowsPlaced(
			rows,
			kept({ [LEAD]: {}, [LOW]: { leading: LEAD } }),
		);

		expect(
			placed.rows.map(({ parent: _parent, under: _under, ...rest }) => rest),
		).toEqual(rows);
	});
});

describe("hyphae that are under each other in a loop", () => {
	it("count each row once, say each row of the loop as not whole, and count the loop's rows as unplaced", () => {
		const placed = rowsPlaced(
			[
				row(LEAD, { here: 10 }),
				row(MID, { here: 20 }),
				row(LOW, { here: 3, live: [landing(1)] }),
				row(LONE),
			],
			kept({
				[LEAD]: { leading: MID },
				[MID]: { asker: "LEAD01" },
				[LOW]: { leading: LEAD },
				[LONE]: {},
			}),
		);

		expect([
			parents(placed.rows),
			unders(placed.rows),
			placed.unplaced,
		]).toEqual([
			{ [LEAD]: MID, [MID]: LEAD, [LOW]: LEAD },
			{
				[LEAD]: {
					quests: 2,
					here: 23,
					said: 0,
					live: 1,
					merged: 0,
					unknown: 0,
					open: 0,
					unread: 0,
					whole: false,
				},
				[MID]: {
					quests: 2,
					here: 13,
					said: 0,
					live: 1,
					merged: 0,
					unknown: 0,
					open: 0,
					unread: 0,
					whole: false,
				},
			},
			2,
		]);
	});

	it("says a row that names itself as a loop of one, with nothing under it", () => {
		const placed = rowsPlaced(
			[row(LONE)],
			kept({ [LONE]: { asker: "LONE05" } }),
		);

		expect([unders(placed.rows), placed.unplaced]).toEqual([
			{
				[LONE]: {
					quests: 0,
					here: 0,
					said: 0,
					live: 0,
					merged: 0,
					unknown: 0,
					open: 0,
					unread: 0,
					whole: false,
				},
			},
			1,
		]);
	});
});

describe("what a machine's hyphae say of who each is under", () => {
	const questState = useQuestsRoot();

	it("is each README's leading hypha, its asker and the cell its work split from, and a tie is none of them", () => {
		const state = questState();
		seedQuest(state, "Lead", { id: LEAD });
		seedQuest(state, "Mid", { id: MID, kind: "subquest", parent: LEAD });
		seedQuest(state, "Low", {
			id: LOW,
			_extra: { asker: "MID002", "split-from": " MID002 " },
		});
		seedQuest(state, "Side", {
			id: SIDE,
			_extra: {
				asker: ["LEAD01"],
				"split-from": "not a cell",
				ties: [{ cause: "nourishes", to: LEAD, since: "2026-12-04" }],
			},
		});

		const said = hyphaeAbove(discoverQuests(state.questsRoot).index);

		expect(Object.fromEntries(said)).toEqual({
			[LEAD]: {},
			[MID]: { leading: LEAD },
			[LOW]: { asker: "MID002", splitFrom: "MID002" },
			[SIDE]: {},
		});
	});

	it("reaches the missions' rows beside each hypha's title, and a machine that holds no hypha says neither", () => {
		const state = questState();
		seedQuest(state, "Lead", { id: LEAD });
		seedQuest(state, "Low", { id: LOW, _extra: { asker: "LEAD01" } });

		const said = hyphaeSaid(state.questsRoot);
		const none = hyphaeSaid(`${state.questsRoot}-gone`);

		expect([
			[LEAD, LOW].map((id) => said.titleOf?.(id)),
			rowsPlaced([row(LEAD), row(LOW)], said.above ?? new Map()).rows.map(
				(one) => [one.parent, one.under?.quests],
			),
			none.titleOf?.(LEAD),
			[...(none.above ?? [])],
		]).toEqual([
			["Lead", "Low"],
			[
				[undefined, 1],
				[LEAD, undefined],
			],
			undefined,
			[],
		]);
	});
});
