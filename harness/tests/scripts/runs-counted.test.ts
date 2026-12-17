import { describe, expect, it } from "vitest";
import { notHeld, wordsOf } from "../../scripts/counts-shared.ts";
import {
	noRuns,
	type PairRow,
	type RunsReport,
	runsOfDay,
} from "../../scripts/runs-by-pair.ts";
import { runsCounted, whyWord } from "../../scripts/runs-counted.ts";

const DAY = "2026-12-15";
const NOW = Date.parse("2026-12-16T06:00:00Z");
const MACHINES = new Set(["skiff", "tern"]);

/** A pair's row, each count none but those of `more`. */
const pair = (
	from: string,
	on: string,
	more: Partial<PairRow> = {},
): PairRow => ({ ...noRuns(from, on, ""), ...more });

/** A day's report holding `more` and nothing else. */
const report = (more: Partial<RunsReport> = {}): RunsReport => ({
	rows: [],
	failed: new Map(),
	refused: new Map(),
	unread: 0,
	...more,
});

/** A machine's `count` refusals of a run for `why`, a word of the count's. */
const refusal = (machine: string, why: string, count: number) => ({
	machine,
	why,
	says: "why, as the section says it",
	count,
});

/** The line a node keeps as a run begins from `from` on `on`. */
const began = (run: string, from: string, on: string) =>
	JSON.stringify({
		run,
		at: "2026-12-15T00:01:00Z",
		by: { Agent: "fence" },
		sessions: [],
		from,
		on,
		folder: null,
		command: ["true"],
	});

describe("why a run failed or was refused, as a word", () => {
	it.each([
		["tern declares no act named wake; it declares: frees", "act-not-declared"],
		["tern declares no acts, so none named wake.", "act-not-declared"],
		[
			'"…" is no room beside MADE that a run here may name, since it made MADE',
			"names-no-machine",
		],
		["no link here reaches skiff now", "no-link"],
		[
			"tern runs frees no sooner than 300 s after its last run there",
			"act-held-apart",
		],
		["tern runs frees now, asked by SKIFF1: nothing is queued", "act-going"],
		[
			"tern runs 4 for it already, the most it runs at once for one",
			"too-many-going",
		],
		[
			"tern runs nothing for skiff: nothing proved it is skiff",
			"asker-not-given-it",
		],
		["the fence refused the folder QUEST began in", "other"],
		["", "other"],
	])("reads %j as %s", (why, word) => {
		expect(whyWord(why)).toBe(word);
	});

	it("says only words its section may say", () => {
		const words = wordsOf("runs-by-pair") ?? [];
		for (const why of ["tern declares no acts", "no link here", "anything"]) {
			expect(words).toContain(whyWord(why));
		}
	});
});

describe("the day's runs as a count a run from another machine may read", () => {
	it("says each pair by how its runs ended, a made machine by no name", () => {
		const counted = runsCounted(
			report({
				rows: [
					pair("a made machine", "skiff", { began: 4, ok: 3, letGo: 1 }),
					pair("skiff", "tern", {
						through: "a made machine",
						began: 2,
						acts: 1,
						fenced: 1,
						open: 1,
					}),
				],
			}),
			DAY,
			MACHINES,
		);
		expect(counted).toEqual({
			name: "runs-by-pair",
			day: DAY,
			rows: [
				{
					kind: "pair",
					from: "a made machine",
					on: "skiff",
					through: "direct",
					began: 4,
					acts: 0,
					"ended-0": 3,
					"asker-let-go": 1,
					"exit-126": 0,
					"other-exit": 0,
					stopped: 0,
					failed: 0,
					"no-end": 0,
				},
				{
					kind: "pair",
					from: "skiff",
					on: "tern",
					through: "a made machine",
					began: 2,
					acts: 1,
					"ended-0": 0,
					"asker-let-go": 0,
					"exit-126": 1,
					"other-exit": 0,
					stopped: 0,
					failed: 0,
					"no-end": 1,
				},
			],
		});
	});

	it("says a machine the node doesn't list as another machine, never by name", () => {
		const counted = runsCounted(
			report({ rows: [pair("wren", "gull", { through: "wren", began: 1 })] }),
			DAY,
			MACHINES,
		);
		expect(counted.rows).toEqual([
			expect.objectContaining({
				from: "another machine",
				on: "another machine",
				through: "another machine",
			}),
		]);
	});

	it("says each reason as a word with its count, the same word's counts as one", () => {
		const counted = runsCounted(
			report({
				failed: new Map([
					["tern declares no act named wake; it declares: frees", 2],
					["tern declares no acts, so none named frees.", 1],
					["the far end hung up at /home/someone/src", 4],
				]),
				refused: new Map([["no link here reaches MADE now", 3]]),
			}),
			DAY,
			MACHINES,
		);
		expect(counted.rows).toEqual([
			{ kind: "failed-for", why: "other", count: 4 },
			{ kind: "failed-for", why: "act-not-declared", count: 3 },
			{ kind: "refused-here", why: "no-link", count: 3 },
		]);
	});

	it("says what each machine's node refused and why, as a word, and how many counted", () => {
		const counted = runsCounted(
			report({
				there: {
					by: [
						refusal("a made machine", "names-no-machine", 7),
						refusal("tern", "asker-strict", 2),
						refusal("tern", "worker-not-given-it", 2),
						refusal("wren", "names-no-machine", 1),
					],
					counted: 3,
					uncounted: 9,
					left: 0,
				},
			}),
			DAY,
			MACHINES,
		);
		expect(counted.rows).toEqual([
			{
				kind: "refused-there",
				machine: "a made machine",
				why: "names-no-machine",
				count: 7,
			},
			{ kind: "refused-there", machine: "tern", why: "asker-strict", count: 2 },
			{
				kind: "refused-there",
				machine: "tern",
				why: "worker-not-given-it",
				count: 2,
			},
			{
				kind: "refused-there",
				machine: "another machine",
				why: "names-no-machine",
				count: 1,
			},
			{ kind: "machines", counted: 3, uncounted: 9 },
		]);
		expect(
			notHeld(counted.rows, wordsOf("runs-by-pair") ?? [], MACHINES),
		).toBeUndefined();
	});

	it("says how many machines that left are in the count, only where any is", () => {
		const counted = runsCounted(
			report({
				there: {
					by: [refusal("a made machine", "names-no-machine", 2)],
					counted: 4,
					uncounted: 35,
					left: 2,
				},
			}),
			DAY,
			MACHINES,
		);
		expect(counted.rows.at(-1)).toEqual({
			kind: "machines",
			counted: 4,
			uncounted: 35,
			left: 2,
		});
		expect(
			notHeld(counted.rows, wordsOf("runs-by-pair") ?? [], MACHINES),
		).toBeUndefined();
	});

	it("holds the shape its folder takes, whatever sentence a node wrote", () => {
		const counted = runsCounted(
			report({
				rows: [pair("skiff", "QEST-20261216-SKSS47", { began: 1 })],
				failed: new Map([["/home/someone/secret was refused", 1]]),
				refused: new Map([["Joel said so", 1]]),
				there: {
					by: [refusal("a title", "names-no-machine", 1)],
					counted: 1,
					uncounted: 0,
					left: 0,
				},
			}),
			DAY,
			MACHINES,
		);
		expect(counted.rows).toHaveLength(5);
		expect(
			notHeld(counted.rows, wordsOf("runs-by-pair") ?? [], MACHINES),
		).toBeUndefined();
	});
});

describe("the day's runs, read for the measure and for its counts", () => {
	const lines = [
		began("skiff.1", "skiff", "tern"),
		JSON.stringify({
			run: "skiff.1",
			at: "2026-12-15T00:02:00Z",
			ended: { Exited: 0 },
		}),
	];
	const listed = () =>
		JSON.stringify({ Ok: { Machines: [{ name: "skiff" }, { name: "tern" }] } });
	const read = (realm: () => string | undefined) =>
		runsOfDay(
			NOW,
			() => lines,
			() => "",
			listed,
			realm,
		);

	it("offers the count where the node's record is the work realm's", () => {
		const { section, counted } = read(() => "work");
		expect(section).toContain("## Runs Across Machines, 2026-12-15");
		expect(counted).toEqual({
			name: "runs-by-pair",
			day: DAY,
			rows: [
				expect.objectContaining({ kind: "pair", from: "skiff", on: "tern" }),
				{ kind: "machines", counted: 0, uncounted: 2 },
			],
		});
	});

	it.each([
		["another realm's", () => "personal"],
		["no realm's that is said", () => undefined],
	])(
		"leaves the count out where the record is %s, and still writes the section",
		(_whose, realm) => {
			const { section, counted } = read(realm);
			expect(section).toContain("| skiff | tern |");
			expect(counted).toEqual({
				name: "runs-by-pair",
				leftOut: "this machine's record of runs is not the work realm's",
			});
		},
	);

	it("leaves the count out where the record can't be read", () => {
		const { section, counted } = runsOfDay(
			NOW,
			() => undefined,
			() => "",
			listed,
			() => "work",
		);
		expect(section).toContain("keeps no record of runs");
		expect(counted).toEqual({
			name: "runs-by-pair",
			leftOut: "this machine's record of runs wasn't read",
		});
	});
});
