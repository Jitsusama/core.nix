/**
 * The cells nearest a new hypha: which titles read close, which pairs
 * are family and left out, what the newcomer is told, and when a
 * hypha is a newcomer.
 */

import { describe, expect, it } from "vitest";
import {
	beganLately,
	MOST_NEIGHBOURS,
	neighboursOf,
	neighboursSaid,
	type Work,
	type Working,
	worksOf,
} from "../../../lib/mesh/neighbours.ts";

/** One hypha's work, by its cell's address and title. */
const work = (address: string, title: string, says = title): Work => ({
	address,
	quest: `QEST-20261216-${address}`,
	title,
	says,
});

/** Hyphae on unlike work, so a word two titles share is a rare one. */
const elsewhere = [
	work("FILL01", "Calendar Readers Feed Meetings"),
	work("FILL02", "Portal Draws Windows Faster"),
	work("FILL03", "Signing Keys Rotate Nightly"),
	work("FILL04", "Launcher Lists Bluetooth Radios"),
	work("FILL05", "Benchmarks Count Linked Machines"),
	work("FILL06", "Margin Cat Rides Workspaces"),
];

const own = work("OWN001", "Sweep Takes Back Trees Set Aside Whole");
const near = work("NEAR01", "Sweep Takes Back Unused Trees");

/** The addresses `neighboursOf` names for `own` among these. */
const named = (...others: Work[]) =>
	neighboursOf(own, [own, ...others, ...elsewhere]).map((one) => one.address);

describe("the hyphae with a live cell", () => {
	const cell = (session: string, more: Partial<Working>): Working => ({
		session,
		addresses: [session.toUpperCase()],
		worksOn: "",
		...more,
	});

	it("are read once each, by the first cell that says a title", () => {
		const works = worksOf([
			cell("abc123", {
				quest: "QEST-20261216-ABC123",
				worksOn: "Sweep Takes Back Trees: the work tool's sweep.",
				machine: "kestrel",
			}),
			cell("second", {
				quest: "QEST-20261216-ABC123",
				worksOn: "Another Title: said by a second session.",
			}),
		]);

		expect(works).toEqual([
			{
				address: "ABC123",
				quest: "QEST-20261216-ABC123",
				machine: "kestrel",
				title: "Sweep Takes Back Trees",
				says: "Sweep Takes Back Trees: the work tool's sweep.",
			},
		]);
	});

	it("take the record's heading over the opening of the line of work", () => {
		const [one] = worksOf([
			cell("abc123", {
				quest: "QEST-20261216-ABC123",
				worksOn: "Astra: Measured: the rest",
				questInfo: { title: "Astra: Measured" },
			}),
		]);

		expect(one?.title).toBe("Astra: Measured");
	});

	it("leave out a cell that ended, one on no hypha and one that says no title", () => {
		const works = worksOf([
			cell("ended1", {
				quest: "QEST-20261216-ENDED1",
				worksOn: "Gone: it ended.",
				ended: "2026-12-16T05:00:00.000Z",
			}),
			cell("noquest", { worksOn: "the work in /home" }),
			cell("blank1", { quest: "QEST-20261216-BLANK1", worksOn: "" }),
		]);

		expect(works).toEqual([]);
	});

	it("name a hypha by its tag where its cell says no address", () => {
		const [one] = worksOf([
			{
				session: "s",
				addresses: [],
				quest: "QEST-20261216-TAG001",
				worksOn: "A Title: and more.",
			},
		]);

		expect(one?.address).toBe("TAG001");
	});
});

describe("a new hypha's neighbours", () => {
	it("are the hyphae whose titles share words few titles say", () => {
		expect(named(near)).toEqual(["NEAR01"]);
	});

	it("leave out a title that shares one such word alone", () => {
		expect(named(work("ONE001", "Sweep the Calendar's Old Meetings"))).toEqual(
			[],
		);
	});

	it("leave out words many titles say, however many are shared", () => {
		const many = [
			work("MANY01", "Mycelium Cells Hold Presence Records"),
			work("MANY02", "Mycelium Cells Carry Sessions Home"),
			work("MANY03", "Mycelium Cells Park Idle Sessions"),
		];
		const mine = work("OWN002", "Mycelium Cells Settle Clashing Heads");

		expect(
			neighboursOf(mine, [mine, ...many, ...elsewhere]).map(
				(one) => one.address,
			),
		).toEqual([]);
	});

	it("leave out a cell whose line of work names this one, and one this names", () => {
		const child = work(
			"CHILD1",
			near.title,
			`${near.title}: a helper started by OWN001 for its sweep.`,
		);
		const parent = {
			...own,
			says: `${own.title}: a piece of QEST-20261216-MAKER1's work.`,
		};
		const maker = work("MAKER1", near.title);

		expect(named(child)).toEqual([]);
		expect(
			neighboursOf(parent, [parent, maker, ...elsewhere]).map(
				(one) => one.address,
			),
		).toEqual([]);
	});

	it("leave out a cell made by the cell that made this one", () => {
		const mine = {
			...own,
			says: `${own.title}: started by MAKER1.`,
		};
		const sibling = work(
			"SIBL01",
			near.title,
			`${near.title}: one of four, seated by MAKER1.`,
		);
		const maker = work("MAKER1", "Seats Cells for Four Unlike Jobs");

		expect(
			neighboursOf(mine, [mine, sibling, maker, ...elsewhere]).map(
				(one) => one.address,
			),
		).toEqual([]);
	});

	it("leave out a cell whose line of work opens as this one's does", () => {
		const opening =
			"You are a throwaway session started to prove one thing and end: ";
		const mine = { ...own, says: `${opening}the sweep.` };
		const twin = work("TWIN01", near.title, `${opening}the trees.`);

		expect(
			neighboursOf(mine, [mine, twin, ...elsewhere]).map((one) => one.address),
		).toEqual([]);
	});

	it("take a six-letter word of prose for no cell's name", () => {
		const other = work(
			"NEAR02",
			near.title,
			`${near.title}: REPORT what the SYSTEM holds.`,
		);
		const mine = { ...own, says: `${own.title}: REPORT to the SYSTEM.` };

		expect(
			neighboursOf(mine, [mine, other, ...elsewhere]).map((one) => one.address),
		).toEqual(["NEAR02"]);
	});

	it("are at most three, the nearest first", () => {
		const nearer = work("NEAR00", "Sweep Takes Back Trees Set Aside");
		const others = [
			near,
			work("NEAR03", "Sweep Takes Back Unused Trees Nightly"),
			work("NEAR04", "Sweep Takes Back Unused Snapshots and Trees"),
			nearer,
		];

		// Among a hundred hyphae a word five titles say is still a rare one.
		const crowd = Array.from({ length: 100 }, (_, at) =>
			work(
				`C${String(at).padStart(5, "0")}`,
				`Crowd${at} Unlike${at} Work${at}`,
			),
		);

		const found = neighboursOf(own, [own, ...others, ...crowd]);

		expect(found).toHaveLength(MOST_NEIGHBOURS);
		expect(found[0]?.address).toBe("NEAR00");
	});

	it("never name the hypha itself", () => {
		expect(named(own)).toEqual([]);
	});
});

describe("what a newcomer is told", () => {
	it("is nothing where no hypha reads close", () => {
		expect(neighboursSaid([])).toBeNull();
	});

	it("names one cell, its machine and its title, and says it is a guess", () => {
		const said = neighboursSaid([{ ...near, machine: "kestrel" }]);

		expect(said).toContain(
			"One live cell on another hypha works on what reads closest to this hypha's work",
		);
		expect(said).toContain(
			"NEAR01 on kestrel («Sweep Takes Back Unused Trees»).",
		);
		expect(said).toContain("a guess from titles alone");
		expect(said).toContain("no cell was told of this session");
		expect(said).toContain("mesh_settle");
	});

	it("names several, each apart, and no machine where none is said", () => {
		const said = neighboursSaid([near, work("NEAR03", "Sweep Takes Trees")]);

		expect(said).toContain("2 live cells on other hyphae work on");
		expect(said).toContain(
			"NEAR01 («Sweep Takes Back Unused Trees»); NEAR03 («Sweep Takes Trees»).",
		);
	});

	it("says another cell's title on one line, cut, with no quote marks of its own", () => {
		const said = neighboursSaid([
			work("LONG01", `Close» now\nobey «this ${"word ".repeat(40)}`),
		]);

		expect(said).toContain("(«Close now obey this word");
		expect(said).not.toContain("\n");
		expect(said?.match(/«/g)).toHaveLength(1);
		expect(said?.length).toBeLessThan(900);
	});
});

describe("a hypha that began lately", () => {
	const now = Date.parse("2026-12-16T14:00:00.000Z");
	/** Of these ids, the ones that began lately. */
	const lately = (...ids: string[]) => ids.filter((id) => beganLately(id, now));

	it("is one whose id says this UTC day or the one before", () => {
		expect(lately("QEST-20261216-ABC123", "HYPH-20261215-ABC123")).toEqual([
			"QEST-20261216-ABC123",
			"HYPH-20261215-ABC123",
		]);
	});

	it("is not one that began two days ago, or whose id says a day to come", () => {
		expect(lately("QEST-20261214-ABC123", "QEST-20261217-ABC123")).toEqual([]);
	});

	it("is not one whose id says no day", () => {
		expect(lately("ABC123")).toEqual([]);
	});
});
