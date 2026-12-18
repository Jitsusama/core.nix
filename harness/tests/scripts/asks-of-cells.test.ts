/**
 * The lines that ask a cell where it stands, counted for a day on one
 * machine, written where a run from another reads them and read from
 * every machine's file of the day.
 */
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	keepOwnLine,
	type OwnLine,
} from "../../lib/internal/session/own-lines.ts";
import {
	type AskedPlaces,
	askedOfDay,
	askedOfRealm,
	askedRealmSection,
	dayIn,
} from "../../scripts/asks-of-cells.ts";
import { notHeld, wordsOf } from "../../scripts/counts-shared.ts";

const DAY = "2026-12-11";
const ALPHA = "019a0000-0000-7000-8000-0000abcd1234";
const BRAVO = "019a0000-0000-7000-8000-0000dcba4321";
const GATE = "QEST-20261211-GATE01";
const PAGE = "QEST-20261211-PAGE02";

/** Noon of the day, UTC. */
const NOON = Date.parse(`${DAY}T12:00:00Z`);

describe("a machine's day of lines that ask a cell where it stands", () => {
	let root: string;
	let places: AskedPlaces;
	beforeEach(() => {
		root = mkdtempSync(join(tmpdir(), "asks-of-cells-"));
		places = {
			lines: join(root, "own-lines"),
			ours: () => true,
			notWork: () => undefined,
			kept: () => undefined,
		};
	});
	afterEach(() => {
		rmSync(root, { recursive: true, force: true });
	});

	/** Keep a line said `at`, as the record's writer does. */
	function said(at: number, words: string, given: Partial<OwnLine> = {}): void {
		const why = keepOwnLine(
			places.lines,
			{ at, session: ALPHA, machine: "kestrel", words, how: "typed", ...given },
			"UTC",
		);
		expect(why, "the line was kept").toBeUndefined();
	}

	/** The day's lines: three that ask, of two hyphae and of none, and one that asks nothing. */
	function aDay(): void {
		said(NOON, "where are we at", { quest: GATE });
		said(NOON + 1, "what is stalling you", { quest: GATE });
		said(NOON + 2, "what is the purpose of this cell?", {
			session: BRAVO,
			quest: PAGE,
		});
		said(NOON + 3, "any progress?");
		said(NOON + 4, "rebase and push", { quest: GATE });
	}

	it("says each kind and each cell asked, and no word of his", () => {
		aDay();
		said(NOON + 5, "where are we at, harbour master?", { quest: GATE });

		const { section, counted } = askedOfDay(DAY, places);

		expect(section).toContain(
			`Of the 6 lines he typed or said from the launcher to this machine's sessions on ${DAY}, 5 asked a cell where it stands (3), what holds it (1) or what it is for (1), of 3 cells.`,
		);
		expect(section).toContain("| GATE01 | 2 | 1 | 0 |");
		expect(section).toContain("| PAGE02 | 0 | 0 | 1 |");
		expect(section).toContain("| no-hypha | 1 | 0 | 0 |");
		expect(JSON.stringify([section, counted])).not.toContain("harbour");
	});

	it("offers the day as rows a run from another machine may read", () => {
		aDay();

		const { counted } = askedOfDay(DAY, places);

		expect(counted).toEqual({
			name: "asks-of-cells",
			day: DAY,
			rows: [
				{
					kind: "day",
					day: DAY,
					said: 5,
					asking: 4,
					status: 2,
					stall: 1,
					purpose: 1,
					cells: 3,
					"passed-over": 0,
				},
				{ kind: "cell", cell: "GATE01", status: 1, stall: 1, purpose: 0 },
				{ kind: "cell", cell: "no-hypha", status: 1, stall: 0, purpose: 0 },
				{ kind: "cell", cell: "PAGE02", status: 0, stall: 0, purpose: 1 },
			],
		});
		const rows = "rows" in counted ? counted.rows : [];
		expect(
			notHeld(rows, wordsOf("asks-of-cells") ?? [], undefined),
		).toBeUndefined();
	});

	it("names a hypha under no six-character address as another cell", () => {
		said(NOON, "where are we at", { quest: "QEST-20261211-TOOLONG1" });

		const { counted } = askedOfDay(DAY, places);

		expect("rows" in counted ? counted.rows[1] : undefined).toMatchObject({
			cell: "another cell",
			status: 1,
		});
	});

	it("counts the day and nothing a millisecond outside it", () => {
		said(Date.parse(`${DAY}T00:00:00.000Z`), "where are we at");
		said(Date.parse(`${DAY}T23:59:59.999Z`), "where are we at");
		said(Date.parse(`${DAY}T00:00:00.000Z`) - 1, "where are we at");
		said(Date.parse(`${DAY}T23:59:59.999Z`) + 1, "where are we at");

		const { counted } = askedOfDay(DAY, places);

		expect("rows" in counted ? counted.rows[0] : undefined).toMatchObject({
			said: 2,
			status: 2,
		});
	});

	it("counts only the lines of sessions the realm's record names", () => {
		aDay();

		const { counted } = askedOfDay(DAY, {
			...places,
			ours: (session) => session === BRAVO,
		});

		expect("rows" in counted ? counted.rows : []).toEqual([
			expect.objectContaining({ said: 1, asking: 1, purpose: 1, cells: 1 }),
			{ kind: "cell", cell: "PAGE02", status: 0, stall: 0, purpose: 1 },
		]);
	});

	it("counts nothing where the run's sessions are not the work realm's", () => {
		aDay();

		const { section, counted } = askedOfDay(DAY, {
			...places,
			notWork: () => "this run's sessions are not the work realm's",
		});

		expect(section).toContain(
			"Not counted: this run's sessions are not the work realm's.",
		);
		expect(counted).toEqual({
			name: "asks-of-cells",
			leftOut: "this run's sessions are not the work realm's",
		});
	});

	it("offers again what the work realm's run wrote, where another realm's run finds it kept", () => {
		aDay();
		const written = askedOfDay(DAY, places).counted;
		const kept = JSON.stringify({
			schema: "pi.counts/1",
			section: "asks-of-cells",
			day: DAY,
			rows: "rows" in written ? written.rows : [],
		});
		const other = {
			...places,
			notWork: () => "this run's sessions are not the work realm's",
		};

		const again = askedOfDay(DAY, { ...other, kept: () => kept });
		const another = askedOfDay(DAY, {
			...other,
			kept: () => kept.replace(DAY, "2026-12-10"),
		});
		const none = askedOfDay(DAY, { ...other, kept: () => "not a count" });

		expect(again.section).toContain("Not counted:");
		expect(again.counted, "so its file is not taken away").toEqual(written);
		expect(another.counted, "a count of another day").toHaveProperty("leftOut");
		expect(none.counted, "a file that is no count").toHaveProperty("leftOut");
	});

	it("says a file it could not read, never a day of none", () => {
		mkdirSync(join(places.lines, `${DAY}-from-osprey.jsonl`), {
			recursive: true,
		});

		const { section, counted } = askedOfDay(DAY, places);

		expect(section).toContain(
			"1 of the record's files could not be read, so the day may hold more.",
		);
		expect("rows" in counted ? counted.rows[0] : undefined).toMatchObject({
			"passed-over": 1,
		});
	});

	it("leaves its rows out in fixed words where the count throws", () => {
		const { section, counted } = askedOfDay(DAY, {
			...places,
			notWork: () => {
				throw new Error(`no realm at ${root}`);
			},
		});

		expect(section).toContain("Not counted this time:");
		expect(counted).toEqual({
			name: "asks-of-cells",
			leftOut: "it wasn't counted this time",
		});
	});
});

/** A machine's file of the day, as its measure writes it. */
const fileOf = (rows: readonly Record<string, string | number>[]) =>
	JSON.stringify({
		schema: "pi.counts/1",
		section: "asks-of-cells",
		day: DAY,
		rows,
	});

const dayRow = (given: Record<string, number>) => ({
	kind: "day",
	day: DAY,
	said: 0,
	asking: 0,
	status: 0,
	stall: 0,
	purpose: 0,
	cells: 0,
	"passed-over": 0,
	...given,
});

describe("the realm's day of lines that ask a cell where it stands", () => {
	const files: Record<string, string> = {
		kestrel: fileOf([
			dayRow({ said: 9, asking: 3, status: 2, stall: 1, cells: 2 }),
			{ kind: "cell", cell: "GATE01", status: 2, stall: 0, purpose: 0 },
			{ kind: "cell", cell: "PAGE02", status: 0, stall: 1, purpose: 0 },
		]),
		osprey: fileOf([
			dayRow({ said: 4, asking: 1, purpose: 1, cells: 1, "passed-over": 1 }),
			{ kind: "cell", cell: "GATE01", status: 0, stall: 0, purpose: 1 },
		]),
		skiff: fileOf([dayRow({ said: 2 })]),
	};
	const ask = async (machine: string) => files[machine];

	it("reads a machine's day from its file", () => {
		expect(dayIn(files.kestrel ?? "", DAY)).toEqual({
			said: 9,
			status: 2,
			stall: 1,
			purpose: 0,
			cells: [
				{ cell: "GATE01", status: 2, stall: 0, purpose: 0 },
				{ cell: "PAGE02", status: 0, stall: 1, purpose: 0 },
			],
			passedOver: 0,
		});
	});

	it("refuses a file that holds a word no count may", () => {
		const held = fileOf([
			dayRow({ said: 1 }),
			{ kind: "cell", cell: "what is stalling you", status: 1 },
		]);

		const read = dayIn(held, DAY);

		expect(read).toEqual(expect.stringContaining('the column "cell" of row 2'));
		expect(read).not.toContain("stalling");
	});

	it("adds the machines' days, and each cell's across them", async () => {
		const report = await askedOfRealm(
			DAY,
			["kestrel", "osprey", "skiff", "tern"],
			ask,
		);

		expect(report).toContain("3 of the 4 machines asked gave their day.");
		expect(report).toContain("| kestrel | 9 | 3 | 2 | 1 | 0 |");
		expect(report).toContain("| osprey | 4 | 1 | 0 | 0 | 1 |");
		expect(report).not.toContain("| skiff |");
		expect(report).toContain("| **All 3** | 15 | 4 | 2 | 1 | 1 |");
		expect(report).toContain("1 of them gave a day with no such line.");
		expect(report).toContain(
			"1 of them could not read every file of their record, so their day may hold more.",
		);
		expect(report).toContain("| GATE01 | 2 | 0 | 1 |");
		expect(report).toContain("| PAGE02 | 0 | 1 | 0 |");
		expect(report).toContain(
			"- 1: it gave no file of the day, or no answer (tern)",
		);
	});

	it("is a section of the daily measure, one heading down", async () => {
		const section = await askedRealmSection(DAY, () => ["kestrel"], ask);

		expect(section).toMatch(
			/^## Lines That Ask a Cell Where It Stands Across the Realm, 2026-12-11\n/,
		);
		expect(await askedRealmSection(DAY, () => undefined, ask)).toContain(
			"This machine's node lists no machines to ask.",
		);
	});
});
