/**
 * The missions' rows: what each quest spent in seven days against
 * what it landed that is live, gathered from a ledger, the record of
 * what each quest proposed and what a machine is built from, and how
 * the report reads.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	dayCounted,
	formatMissions,
	MISSION_WINDOW_MS,
	type MissionRow,
	missionsCounted,
	missionsOrdered,
} from "../../../extensions/spend-workflow/missions.ts";
import {
	gatherMissions,
	type MissionsSources,
} from "../../../extensions/spend-workflow/missions-input.ts";
import { hyphaeSaid } from "../../../extensions/spend-workflow/reports.ts";
import {
	openLedgerReader,
	openTurnStore,
} from "../../../lib/core/observability/ledger/index.ts";
import { createQuestState } from "../../../lib/core/quest/state.ts";
import { sharedChangesFrom } from "../../../lib/internal/carry/shared-changes.ts";
import { keepProposed } from "../../../lib/mesh/looks/own-changes.ts";
import { ownChanges, type Stands } from "../../../lib/mesh/looks/own-landed.ts";
import { seedQuest } from "../../core/quest/support/quests.ts";
import {
	fileFrom,
	keepStanding,
	mergedOnTrunk,
	questHeld,
} from "../../support/kept-changes.ts";

const NOW = Date.parse("2026-12-16T06:00:00Z");
const HOUR = 3_600_000;
const DAY = 24 * HOUR;
const COMMIT = "d3049eb44b15c83bcf8d2f46f63d9f7ec8d368a3";
const SHIPS = "QEST-20261201-SHIPS1";
const MERGES = "QEST-20261202-MERGES";
const TALKS = "QEST-20261203-TALKS1";
const AWAY = "QEST-20261204-AWAY01";

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "missions-"));
});
afterEach(() => rmSync(dir, { recursive: true, force: true }));

/** A pull request's page in a made-up repository. */
const pull = (number: number, repository = "widgets") =>
	`https://github.com/acme/${repository}/pull/${number}`;

/** Keep `url` as `quest`'s, standing as `stands`. */
function standing(
	quest: string,
	url: string,
	stands: Omit<Stands, "readAt">,
): void {
	keepStanding(join(dir, "own-changes"), quest, url, {
		...stands,
		readAt: NOW - HOUR,
	});
}

/** A change merged onto trunk at `at`. */
const merged = (at: number, title?: string): Omit<Stands, "readAt"> => ({
	state: "merged",
	mergedAt: at,
	onTrunk: true,
	base: "main",
	...(title === undefined ? {} : { title }),
});

/** What the ledger answers each of its queries with. */
interface Spent {
	readonly here?: Readonly<Record<string, number>>;
	readonly said?: Readonly<Record<string, number>>;
	/** What each machine's sessions said they took, by quest. */
	readonly saidBy?: Readonly<Record<string, Readonly<Record<string, number>>>>;
	readonly offers?: Readonly<Record<string, number>>;
	readonly unnamed?: number;
	/** Spent in this machine's logs on the day counted. */
	readonly day?: Readonly<Record<string, number>>;
	/** Said from other machines of the day counted. */
	readonly daySaid?: Readonly<Record<string, number>>;
}

/** A ledger that answers each query by the view it reads. */
const ledger = (spent: Spent) => async (sql: string) => {
	const rows = (by: Readonly<Record<string, number>> = {}, column = "cost") =>
		Object.entries(by).map(([quest, amount]) => ({ quest, [column]: amount }));
	if (sql.includes("tool_calls")) return rows(spent.offers, "offers");
	if (sql.includes("WHERE day =")) return rows(spent.daySaid);
	if (sql.includes("AND timestamp <")) return rows(spent.day);
	if (sql.includes("spend_elsewhere")) {
		return [
			...rows(spent.said),
			...Object.entries(spent.saidBy ?? {}).flatMap(([quest, by]) =>
				Object.entries(by).map(([machine, cost]) => ({ quest, machine, cost })),
			),
		];
	}
	return [
		...rows(spent.here),
		...(spent.unnamed ? [{ quest: null, cost: spent.unnamed }] : []),
	];
};

/** GitHub saying the commit holds widgets' trunk as of five hours ago. */
const gh = async (args: readonly string[]) =>
	args.some((arg) => arg.includes("/widgets/compare/"))
		? JSON.stringify({
				status: "behind",
				made: new Date(NOW - 5 * HOUR).toISOString(),
			})
		: JSON.stringify({ message: "Not Found", status: "404" });

/** Sources with one machine built from the commit, unless said otherwise. */
const sources = (over: Partial<MissionsSources> = {}): MissionsSources => ({
	now: NOW,
	ownChanges: join(dir, "own-changes"),
	trunkHeld: join(dir, "trunk-held"),
	built: [{ machine: "kestrel", commit: COMMIT, since: NOW - 4 * HOUR }],
	gh,
	...over,
});

/** A row as a test reads it: its counts, and whether it is whole. */
const read = (row: MissionRow) => ({
	quest: row.quest,
	live: row.live.length,
	merged: row.merged.length,
	unknown: row.unknown.length,
	open: row.open,
	whole: row.whole,
});

describe("a mission's row", () => {
	it("sets its spend against its landings in the window, by how far each came", async () => {
		standing(SHIPS, pull(1), merged(NOW - DAY, "Draw the tide"));
		standing(SHIPS, pull(2), merged(NOW - HOUR));
		standing(SHIPS, pull(3), merged(NOW - MISSION_WINDOW_MS - HOUR));
		standing(SHIPS, pull(4, "gears"), merged(NOW - DAY));
		standing(SHIPS, pull(5), { state: "open", base: "main" });
		standing(SHIPS, pull(6), { state: "closed" });

		const input = await gatherMissions(
			ledger({ here: { [SHIPS]: 120 }, offers: { [SHIPS]: 9 } }),
			sources(),
		);

		expect([input.rows.map(read), input.rows[0]?.live]).toEqual([
			[{ quest: SHIPS, live: 1, merged: 1, unknown: 1, open: 1, whole: true }],
			[{ url: pull(1), at: NOW - DAY, title: "Draw the tide" }],
		]);
	});

	it("is in part, never empty, where its sessions ran elsewhere or proposed with no record here", async () => {
		standing(AWAY, pull(1), merged(NOW - DAY));

		const input = await gatherMissions(
			ledger({
				here: { [TALKS]: 40, [MERGES]: 10 },
				said: { [AWAY]: 300 },
				offers: { [TALKS]: 12 },
			}),
			sources(),
		);

		expect(missionsOrdered(input.rows).map(read)).toEqual([
			{ quest: TALKS, live: 0, merged: 0, unknown: 0, open: 0, whole: false },
			{ quest: MERGES, live: 0, merged: 0, unknown: 0, open: 0, whole: true },
			{ quest: AWAY, live: 1, merged: 0, unknown: 0, open: 0, whole: false },
		]);
	});

	it("says every landing is not known where no machine says what it is built from", async () => {
		standing(SHIPS, pull(1), merged(NOW - DAY));
		const spent = ledger({ here: { [SHIPS]: 5 } });

		const [unbuilt, unheard] = await Promise.all([
			gatherMissions(spent, sources({ built: [] })),
			gatherMissions(spent, sources({ built: undefined })),
		]);

		expect([
			unbuilt.rows.map(read),
			unheard.rows.map(read),
			formatMissions(unbuilt, 5).includes(
				"no machine says what it is built from, so every landing is not known",
			),
			formatMissions(unheard, 5).includes("no mycelium node answered"),
		]).toEqual([
			[{ quest: SHIPS, live: 0, merged: 0, unknown: 1, open: 0, whole: true }],
			[{ quest: SHIPS, live: 0, merged: 0, unknown: 1, open: 0, whole: true }],
			true,
			true,
		]);
	});

	it("says a landing is not known where one machine's host gave no answer, whatever another holds", async () => {
		standing(SHIPS, pull(1), merged(NOW - DAY));
		const other = COMMIT.replace(/^./, (first) => (first === "a" ? "b" : "a"));
		const oneAnswers = async (args: readonly string[]) =>
			args.some((arg) => arg.endsWith(COMMIT)) ? gh(args) : undefined;

		const input = await gatherMissions(
			ledger({ here: { [SHIPS]: 5 } }),
			sources({
				gh: oneAnswers,
				built: [
					{ machine: "kestrel", commit: COMMIT, since: NOW - 4 * HOUR },
					{ machine: "osprey", commit: other, since: NOW - 4 * HOUR },
				],
			}),
		);

		expect(input.rows.map(read)).toEqual([
			{ quest: SHIPS, live: 0, merged: 0, unknown: 1, open: 0, whole: true },
		]);
	});

	it("leaves a machine built from another repository out of «live», and names it in the head", async () => {
		standing(SHIPS, pull(1), merged(NOW - DAY));
		const other = COMMIT.replace(/^./, (first) => (first === "a" ? "b" : "a"));
		const oneHolds = async (args: readonly string[]) =>
			args.some((arg) => arg.endsWith(COMMIT))
				? gh(args)
				: JSON.stringify({ message: "Not Found", status: "404" });

		const input = await gatherMissions(
			ledger({ here: { [SHIPS]: 5 } }),
			sources({
				gh: oneHolds,
				built: [
					{ machine: "kestrel", commit: COMMIT, since: NOW - 4 * HOUR },
					{ machine: "tern", commit: other, since: NOW - 4 * HOUR },
				],
			}),
		);

		expect([
			input.rows.map(read),
			input.reach,
			formatMissions(input, 5).split("\n").slice(1, 4),
		]).toEqual([
			[{ quest: SHIPS, live: 1, merged: 0, unknown: 0, open: 0, whole: true }],
			{ read: ["kestrel"], unknown: ["tern"] },
			[
				"  live: merged onto trunk no later than the trunk held by kestrel (commit d3049eb4, run since 16 Dec 02:00Z)",
				"  trunk held: widgets as of 16 Dec 01:00Z; a change in any other repository is not known",
				"  Reach is read on kestrel; not known on tern.",
			],
		]);
	});

	it("reads from its host a change this machine has not read, and keeps what it said", async () => {
		const changes = join(dir, "own-changes");
		keepProposed(changes, SHIPS, [pull(7)]);
		const asked: string[] = [];
		const answering = async (args: readonly string[]) => {
			if (!args.includes("graphql")) return gh(args);
			asked.push(args.at(-1) ?? "");
			return JSON.stringify({
				data: {
					p0: {
						defaultBranchRef: { name: "main" },
						pullRequest: {
							state: "MERGED",
							mergedAt: new Date(NOW - 6 * HOUR).toISOString(),
							baseRefName: "main",
							headRefName: "tide",
							title: "Draw the tide",
							changedFiles: 1,
							files: { nodes: [{ path: "sails/tide.txt" }] },
						},
					},
				},
			});
		};

		const input = await gatherMissions(
			ledger({ here: { [SHIPS]: 5 } }),
			sources({ gh: answering }),
		);

		expect([
			input.rows.map(read),
			asked.length,
			ownChanges(changes, SHIPS)[0]?.stands?.state,
		]).toEqual([
			[{ quest: SHIPS, live: 1, merged: 0, unknown: 0, open: 0, whole: true }],
			1,
			"merged",
		]);
	});

	it("asks its host of more changes than one ask holds, in a second ask", async () => {
		const sixty = Array.from({ length: 60 }, (_, at) => pull(100 + at));
		keepProposed(join(dir, "own-changes"), SHIPS, sixty);
		const asked: string[] = [];
		const silent = async (args: readonly string[]) => {
			if (!args.includes("graphql")) return gh(args);
			asked.push(args.at(-1) ?? "");
			return JSON.stringify({ data: {} });
		};

		await gatherMissions(
			ledger({ here: { [SHIPS]: 5 } }),
			sources({ gh: silent }),
		);

		expect(asked.map((query) => query.match(/\bp\d+:/g)?.length)).toEqual([
			50, 10,
		]);
	});
});

describe("a mission whose sessions ran on other machines", () => {
	/** Sources on kestrel, which holds its quests under the test's folder. */
	const onKestrel = () =>
		sources({ shared: { quests: join(dir, "quests"), machine: "kestrel" } });

	/** The folder kestrel holds `quest` in. */
	const held = (quest: string) => questHeld(join(dir, "quests"), quest);

	it("names what they merged there, from the file that machine wrote beside the hypha", async () => {
		fileFrom(
			held(AWAY),
			AWAY,
			"osprey",
			[{ url: pull(1), stands: mergedOnTrunk(NOW - DAY, "Draw the tide") }],
			{ written: NOW - HOUR },
		);

		const input = await gatherMissions(
			ledger({ saidBy: { [AWAY]: { osprey: 300 } } }),
			onKestrel(),
		);

		expect([input.rows.map(read), input.rows[0]?.live]).toEqual([
			[{ quest: AWAY, live: 1, merged: 0, unknown: 0, open: 0, whole: true }],
			[{ url: pull(1), at: NOW - DAY, title: "Draw the tide" }],
		]);
	});

	it("stays in part until every machine that said spend for it wrote a file that says the whole", async () => {
		const landed = [{ url: pull(1), stands: mergedOnTrunk(NOW - DAY) }];
		fileFrom(held(AWAY), AWAY, "osprey", landed, { written: NOW });
		fileFrom(held(TALKS), TALKS, "osprey", landed, { written: NOW, more: 4 });
		fileFrom(held(MERGES), MERGES, "osprey", [], {
			written: NOW,
			unkept: true,
		});

		const input = await gatherMissions(
			ledger({
				saidBy: {
					[AWAY]: { osprey: 300, skiff: 20 },
					[TALKS]: { osprey: 200 },
					[MERGES]: { osprey: 100 },
				},
			}),
			onKestrel(),
		);

		const rows = missionsOrdered(input.rows);
		expect([rows.map(read), rows.map((row) => row.partly)]).toEqual([
			[
				{
					quest: MERGES,
					live: 0,
					merged: 0,
					unknown: 0,
					open: 0,
					whole: false,
				},
				{ quest: AWAY, live: 1, merged: 0, unknown: 0, open: 0, whole: false },
				{ quest: TALKS, live: 1, merged: 0, unknown: 0, open: 0, whole: false },
			],
			[
				"no whole record here from the other machine it ran on",
				"no whole record here from 1 of the 2 other machines it ran on",
				"no whole record here from the other machine it ran on",
			],
		]);
	});

	// What another machine landed is no sign that this one kept what
	// its own sessions proposed.
	it("is in part where its sessions here proposed with nothing kept, whatever another machine landed", async () => {
		fileFrom(
			held(AWAY),
			AWAY,
			"osprey",
			[{ url: pull(1), stands: mergedOnTrunk(NOW - DAY) }],
			{ written: NOW - HOUR },
		);

		const input = await gatherMissions(
			ledger({
				here: { [AWAY]: 40 },
				saidBy: { [AWAY]: { osprey: 300 } },
				offers: { [AWAY]: 3 },
			}),
			onKestrel(),
		);

		expect(input.rows.map((row) => [read(row), row.partly])).toEqual([
			[
				{ quest: AWAY, live: 1, merged: 0, unknown: 0, open: 0, whole: false },
				"its sessions here proposed and no change of theirs is kept here",
			],
		]);
	});

	it("says what this machine keeps beside each hypha that spent here, for the others", async () => {
		standing(SHIPS, pull(1), merged(NOW - DAY));
		const ships = held(SHIPS);
		const talks = held(TALKS);
		const away = held(AWAY);

		await gatherMissions(
			ledger({
				here: { [SHIPS]: 120, [TALKS]: 40 },
				said: { [AWAY]: 300 },
				offers: { [TALKS]: 12 },
			}),
			onKestrel(),
		);
		// A week on the calls have left the window; what they kept hasn't changed.
		await gatherMissions(ledger({ here: { [SHIPS]: 120, [TALKS]: 40 } }), {
			...onKestrel(),
			now: NOW + 8 * DAY,
		});

		const said = (questDir: string, quest: string) =>
			sharedChangesFrom(questDir, quest, "osprey", NOW).from.map((one) => [
				one.machine,
				one.changes.map((change) => change.url),
				one.unkept,
			]);
		expect([said(ships, SHIPS), said(talks, TALKS), said(away, AWAY)]).toEqual([
			[["kestrel", [pull(1)], false]],
			[["kestrel", [], true]],
			[],
		]);
	});
});

describe("the missions report", () => {
	it("names the missions with nothing live first, the one that spent most first", async () => {
		standing(SHIPS, pull(1), merged(NOW - DAY, "Draw the tide"));
		standing(MERGES, pull(2), merged(NOW - HOUR, "Count the gulls"));

		const input = await gatherMissions(
			ledger({
				here: { [SHIPS]: 900, [MERGES]: 50.5, [TALKS]: 250 },
				said: { [MERGES]: 1200 },
				unnamed: 7,
				day: { [SHIPS]: 100, [MERGES]: 20.5 },
				daySaid: { [MERGES]: 30 },
			}),
			sources({ titleOf: (quest) => (quest === SHIPS ? "Ships" : undefined) }),
		);

		expect(formatMissions(input, 12)).toBe(
			[
				"Missions with spend from 9 Dec 06:00Z to 16 Dec 06:00Z, against what each landed that is live",
				"  live: merged onto trunk no later than the trunk held by kestrel (commit d3049eb4, run since 16 Dec 02:00Z)",
				"  trunk held: widgets as of 16 Dec 01:00Z; a change in any other repository is not known",
				"  Reach is read on kestrel.",
				"  3 missions spent $2,401: $1,201 in this machine's logs, $1,200 as sessions on other machines said it",
				"  nothing live: 2 missions, $1,501",
				"  rows this machine's record is the whole of: 2 of 3, with what each hypha's other machines wrote beside it; a row «in part» says why, as sessions on a machine that is gone, and may have landed more than it says",
				"  spend whose session named no mission: $7.00",
				"  on 15 Dec (UTC): 2 missions spent $151; this machine's record is the whole of 1 of them; nothing live in seven days: 1 of them, $50.50",
				"",
				"Nothing live",
				`  ${MERGES}`,
				"      $50.50 + $1,200 said · live 0 · merged, not live 1 · open 0 · in part: no whole record here from the other machine it ran on",
				"      merged 16 Dec, not live: «Count the gulls»",
				`  ${TALKS}`,
				"      $250 · live 0 · merged, not live 0 · open 0",
				"",
				"Something live",
				`  ${SHIPS}  Ships`,
				"      $900 · live 1 · merged, not live 0 · open 0",
				"      live, merged 15 Dec: «Draw the tide»",
			].join("\n"),
		);
	});

	// On 16 December a change to the harness alone ran in every session
	// on the laptop, and its mission's row read «merged, not live».
	it("reads a change to the harness alone as live once a living session runs it, and says which code", async () => {
		const code = "2222222222222222222222222222222222222222";
		standing(SHIPS, pull(1), {
			...merged(NOW - 2 * HOUR, "Draw the tide"),
			moves: "code",
		});
		standing(MERGES, pull(2), {
			...merged(NOW - 2 * HOUR, "Count the gulls"),
			moves: "system",
		});
		const held = async (args: readonly string[]) =>
			args.some((arg) => arg.endsWith(code))
				? JSON.stringify({ made: new Date(NOW - HOUR).toISOString() })
				: gh(args);

		const input = await gatherMissions(
			ledger({ here: { [SHIPS]: 9, [MERGES]: 5 } }),
			sources({
				gh: held,
				built: [
					{
						machine: "kestrel",
						commit: COMMIT,
						since: NOW - 4 * HOUR,
						code: [{ commit: code, loaded: NOW - 30 * 60_000 }],
					},
				],
			}),
		);

		expect(
			[input.rows.map(read), formatMissions(input, 12).split("\n").slice(1, 5)],
			"each mission's row, and what the head says live is held against",
		).toEqual([
			[
				{ quest: SHIPS, live: 1, merged: 0, unknown: 0, open: 0, whole: true },
				{ quest: MERGES, live: 0, merged: 1, unknown: 0, open: 0, whole: true },
			],
			[
				"  live: merged onto trunk no later than the trunk held by kestrel (commit d3049eb4, run since 16 Dec 02:00Z)",
				"  trunk held: widgets as of 16 Dec 01:00Z; a change in any other repository is not known",
				"  harness: a change to the harness alone is live once a living session runs it, on kestrel (commit 22222222, loaded since 16 Dec 05:30Z, widgets as of 16 Dec 05:00Z); one that also moved the system is live when both hold it",
				"  Reach is read on kestrel.",
			],
		]);
	});

	it("says that no living session says its code, where a change to the harness is held against it", async () => {
		standing(SHIPS, pull(1), { ...merged(NOW - 2 * HOUR), moves: "code" });

		const input = await gatherMissions(
			ledger({ here: { [SHIPS]: 9 } }),
			sources(),
		);

		expect(
			[input.rows.map(read), formatMissions(input, 12).split("\n")[3]],
			"the mission's row, and the head's line of the harness",
		).toEqual([
			[{ quest: SHIPS, live: 0, merged: 0, unknown: 1, open: 0, whole: true }],
			"  harness: no living session on those machines says the code it runs, so whether a change to the harness is live is not known",
		]);
	});

	it("shows as many rows as asked and says how many are left", async () => {
		const input = await gatherMissions(
			ledger({ here: { [SHIPS]: 3, [MERGES]: 2, [TALKS]: 1 } }),
			sources(),
		);
		const lines = formatMissions(input, 1).split("\n");

		expect([lines.includes(`  ${SHIPS}`), lines.at(-1)]).toEqual([
			true,
			"2 more, ask for a larger limit",
		]);
	});

	// On 18 December a lead's row read one change against $558 in seven
	// days, with some 25 merged changes built for it on hyphae of their
	// own: «is every dollar giving me value» had no answer at a lead.
	it("says under a lead's row what the hyphae under it spent and landed, and counts the rows that are unplaced", async () => {
		standing(SHIPS, pull(1), merged(NOW - DAY, "Draw the tide"));
		standing(MERGES, pull(2), merged(NOW - HOUR, "Count the gulls"));

		const input = await gatherMissions(
			ledger({
				here: { [SHIPS]: 900, [MERGES]: 50.5, [TALKS]: 250, [AWAY]: 4 },
				said: { [MERGES]: 1200 },
			}),
			sources({
				above: new Map([
					[TALKS, {}],
					[SHIPS, { leading: TALKS }],
					[MERGES, { asker: "SHIPS1" }],
					[AWAY, { asker: "GONE99" }],
				]),
			}),
		);
		const lines = formatMissions(input, 12).split("\n");

		expect([
			input.unplaced,
			input.rows.map((one) => [one.quest, one.parent, one.under?.quests]),
			lines[7],
			lines.slice(lines.indexOf(`  ${TALKS}`)),
		]).toEqual([
			1,
			[
				[SHIPS, TALKS, 1],
				[MERGES, SHIPS, undefined],
				[TALKS, undefined, 2],
				[AWAY, undefined, undefined],
			],
			"  rows that name an asker or a maker no hypha here answers to, or that sit in a loop: 1",
			[
				`  ${TALKS}`,
				"      $250 · live 0 · merged, not live 0 · open 0",
				"      under it, at every depth: 2 hyphae spent $951 + $1,200 said · live 1 · merged, not live 1 · open 0 · in part: a row under it is in part or sits in a loop with it",
				`  ${AWAY}`,
				"      $4.00 · live 0 · merged, not live 0 · open 0",
				"",
				"Something live",
				`  ${SHIPS}`,
				"      $900 · live 1 · merged, not live 0 · open 0",
				"      live, merged 15 Dec: «Draw the tide»",
				"      under it, at every depth: 1 hypha spent $50.50 + $1,200 said · live 0 · merged, not live 1 · open 0 · in part: a row under it is in part or sits in a loop with it",
			],
		]);
	});

	it("counts what the day's figures are made of", async () => {
		standing(SHIPS, pull(1), merged(NOW - DAY));

		const input = await gatherMissions(
			ledger({
				here: { [SHIPS]: 10, [TALKS]: 30 },
				said: { [TALKS]: 5 },
				day: { [SHIPS]: 4, [TALKS]: 5 },
				daySaid: { [TALKS]: 1 },
			}),
			sources(),
		);

		expect(missionsCounted(input.rows, NOW)).toEqual({
			missions: 2,
			here: 40,
			said: 5,
			nothingLive: { missions: 1, spent: 35 },
			whole: 1,
			day: {
				on: "2026-12-15",
				missions: 2,
				spent: 10,
				whole: 1,
				nothingLive: { missions: 1, spent: 6 },
			},
		});
	});

	it("counts the whole UTC day before the reading, and says so where no mission spent on it", async () => {
		const asked: string[] = [];
		const spent = ledger({ here: { [SHIPS]: 10 } });

		const input = await gatherMissions(async (sql) => {
			asked.push(sql);
			return spent(sql);
		}, sources());
		const bounds = dayCounted(NOW);

		expect([
			[bounds.from, bounds.to].map((at) => new Date(at).toISOString()),
			dayCounted(bounds.to - 1),
			asked.some(
				(sql) =>
					sql.includes("AND timestamp <") &&
					sql.includes(String(bounds.from)) &&
					sql.includes(String(bounds.to)),
			),
			formatMissions(input, 0).split("\n").at(-3),
		]).toEqual([
			["2026-12-15T00:00:00.000Z", "2026-12-16T00:00:00.000Z"],
			{ from: bounds.from - DAY, to: bounds.from },
			true,
			"  on 15 Dec (UTC): no mission spent",
		]);
	});
});

describe("what the rows are told of this machine's hyphae", () => {
	it("is each one's title and who each is under, and neither on a machine that holds no hypha", async () => {
		const state = createQuestState({ questsRoot: join(dir, "quests") });
		seedQuest(state, "Talks", { id: TALKS });
		seedQuest(state, "Ships", { id: SHIPS, _extra: { asker: "TALKS1" } });

		const input = await gatherMissions(
			ledger({ here: { [SHIPS]: 3, [TALKS]: 2 } }),
			sources(hyphaeSaid(state.questsRoot)),
		);
		const none = hyphaeSaid(join(dir, "gone"));

		expect([
			input.rows.map((one) => [one.title, one.parent, one.under?.quests]),
			none.titleOf?.(TALKS),
			[...(none.above ?? [])],
		]).toEqual([
			[
				["Ships", TALKS, undefined],
				["Talks", undefined, 1],
			],
			undefined,
			[],
		]);
	});
});

describe("the queries the rows are read by", () => {
	it("run against a ledger as it is made, naming only what it holds", async () => {
		const path = join(dir, "ledger.db");
		await (await openTurnStore(path)).close();
		const reader = await openLedgerReader(path);
		try {
			const input = await gatherMissions(
				async (sql) => (await reader.query(sql)).rows,
				sources(),
			);

			expect([input.rows, input.unnamed]).toEqual([[], 0]);
		} finally {
			await reader.close();
		}
	});
});
