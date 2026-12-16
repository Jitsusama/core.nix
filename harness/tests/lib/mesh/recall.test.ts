/**
 * A recall: which quests' records hold a need, by a passage saying its
 * words together, never by one shared word or by words scattered.
 */

import { describe, expect, it } from "vitest";
import { wordsOf } from "../../../lib/mesh/need-route.ts";
import {
	MOST_HOLDERS,
	MOST_LINES,
	PASSAGE_CHARS,
	type RecallLine,
	type RecallRecord,
	recalled,
} from "../../../lib/mesh/recall.ts";

/** A record of one quest, each text a journey's entry unless placed. */
function record(
	hypha: string,
	title: string,
	...lines: (string | RecallLine)[]
): RecallRecord {
	return {
		hypha,
		title,
		status: "active",
		lines: [
			{ place: "title", text: title },
			...lines.map(
				(line): RecallLine =>
					typeof line === "string" ? { place: "journey", text: line } : line,
			),
		],
	};
}

/** Records that say nothing of any need here, to count rarity over. */
const others = Array.from({ length: 8 }, (_, at) =>
	record(`QEST-20261101-OTHER${at}`, `Launcher Drawer ${at}`, "Drew a row."),
);

const holdersOf = (about: string, ...records: RecallRecord[]) =>
	recalled(wordsOf(about), [...records, ...others]).holders;

describe("a recall", () => {
	it("finds the record whose one entry says the need's words together", () => {
		const repack = record(
			"QEST-20261025-KESTRL",
			"Git Maintenance That Stays Out of the Way",
			"The night repack was stopped on the steward's grant: 12 GB at its peak.",
		);

		const [holder, ...rest] = holdersOf("night repack stopped", repack);

		expect(rest).toEqual([]);
		expect(holder).toMatchObject({
			hypha: "QEST-20261025-KESTRL",
			says: ["night", "repack", "stopped"],
			share: 1,
		});
		expect(holder?.lines[0]?.text).toContain("stopped on the steward's grant");
	});

	it("holds nothing by one shared word of a need that has several", () => {
		const cells = record(
			"QEST-20261101-OSPREY",
			"Receptors Feed Cells",
			"Each cell is fed what it subscribes to.",
		);

		expect(holdersOf("fifteen thousand cells proved", cells)).toEqual([]);
	});

	it("holds nothing by one shared word that is also part of an id the need names", () => {
		const key = record(
			"QEST-20261101-OSPREY",
			"Keys",
			"The host key changed after the reinstall.",
		);
		const hand = record("QEST-20261101-SKIFFS", "Builds", "Rebuilt by hand.");

		// A need's words hold pi-host beside host, and hand-over beside
		// hand: one word said is one thing said, not two.
		expect(holdersOf("pi-host reboot", key)).toEqual([]);
		expect(holdersOf("hand over the keys", hand)).toEqual([]);
	});

	it("counts how rare a word is by whole words, never by letters inside others", () => {
		const held = record(
			"QEST-20261101-HELDXX",
			"A Change",
			"PR 42 is held at the merge gate.",
		);
		// Each says merge gate, and holds pr and 42 only inside other words.
		const gates = Array.from({ length: 6 }, (_, at) =>
			record(
				`QEST-20261102-GATES${at}`,
				"Gates",
				"The process improved at 06:42 and the merge gate ran.",
			),
		);

		const holders = holdersOf("PR 42 merge gate", held, ...gates);

		// PR 42 is the need's rarest thing, said by one record: counted by
		// letters every record says it, it weighs least and all seven hold.
		expect(holders.map((one) => one.hypha)).toEqual(["QEST-20261101-HELDXX"]);
	});

	it("holds nothing where less than half the need's weight is said, in a journey or a summary", () => {
		const two = record(
			"QEST-20261101-TWOXXX",
			"Two",
			"The shaper met the launcher.",
		);
		const about = record("QEST-20261101-ABOUTX", "About", {
			place: "summary",
			text: "The shaper met the launcher.",
		});
		const three = record(
			"QEST-20261101-THREEX",
			"Three",
			"The drawer, the repack and the timer moved.",
			"Then the drawer, the repack and the timer moved back.",
		);

		const holders = recalled(wordsOf("shaper launcher drawer repack timer"), [
			two,
			about,
			three,
		]).holders;

		// Two of five things as rare as each other is under half, and a
		// summary's place puts a record first without lowering that bar.
		expect(holders.map((one) => one.hypha)).toEqual(["QEST-20261101-THREEX"]);
	});

	it("holds a long need by a passage saying four of its things, a little under half its weight", () => {
		const four = record(
			"QEST-20261101-FOURXX",
			"Four",
			"The shaper, the launcher, the drawer and the repack moved.",
		);
		const three = record(
			"QEST-20261101-THREEX",
			"Three",
			"The timer, the kettle and the lantern moved.",
		);
		const anchor = record("QEST-20261101-ANCHOR", "One", "An anchor.");
		const compass = record("QEST-20261101-COMPAS", "Other", "A compass.");

		const holders = recalled(
			wordsOf(
				"shaper launcher drawer repack timer kettle lantern anchor compass",
			),
			[four, three, anchor, compass],
		).holders;

		// A cell that says what it lacks in nine words is held by no one
		// passage at half their weight; four of nine things together is no
		// shared word, and three of nine still is too little.
		expect(holders.map((one) => one.hypha)).toEqual(["QEST-20261101-FOURXX"]);
	});

	it("holds nothing by words scattered over separate entries", () => {
		const scattered = record(
			"QEST-20261101-SKIFFS",
			"A Long Record",
			"The repack ran at noon.",
			"Nothing happened overnight, a quiet night.",
			"The timer was stopped.",
		);

		expect(holdersOf("night repack stopped", scattered)).toEqual([]);
	});

	it("holds nothing by words far apart in one long entry", () => {
		const filler = "the launcher drew its rows and nothing else moved ".repeat(
			Math.ceil((PASSAGE_CHARS * 2) / 50),
		);
		const long = record(
			"QEST-20261101-TERNSX",
			"Ten Things at Once",
			`The repack was looked at. ${filler} It was a quiet night.`,
		);

		expect(holdersOf("night repack", long)).toEqual([]);
	});

	it("says the passage of a long entry that holds the need, cut at both ends", () => {
		const filler = "the launcher drew its rows and nothing else moved ".repeat(
			12,
		);
		const long = record(
			"QEST-20261101-TERNSX",
			"Ten Things at Once",
			`${filler}The night repack was stopped by hand at 06:41. ${filler}`,
		);

		const [holder] = holdersOf("night repack stopped", long);

		const said = holder?.lines[0]?.text ?? "";
		expect(said).toContain("The night repack was stopped by hand at 06:41.");
		expect(said).toMatch(/^\.\.\..*\.\.\.$/s);
		expect(said.length).toBeLessThanOrEqual(PASSAGE_CHARS + 6);
	});

	it("finds the passage of a long entry wherever it stands, whichever word is said most", () => {
		const often =
			"The repack ran again while the launcher drew its rows. ".repeat(80);
		const long = record(
			"QEST-20261101-TERNSX",
			"Ten Things at Once",
			`${often}The night repack was stopped by hand at 06:41.`,
		);

		// Repack is said eighty times before the one passage saying all
		// three, and is the first word looked for.
		const [holder] = holdersOf("repack night stopped", long);

		expect(holder?.lines[0]?.text).toContain(
			"The night repack was stopped by hand at 06:41.",
		);
	});

	it("puts the record saying the need's rarest words first", () => {
		const common = record(
			"QEST-20261101-COMMON",
			"Drawers",
			"The launcher drawer shows a row for the shaper.",
		);
		const rare = record(
			"QEST-20261101-RARELY",
			"The Shaper",
			"The shaper tops the line at 81 MB a minute.",
		);
		const drawers = Array.from({ length: 6 }, (_, at) =>
			record(`QEST-20261102-DRAWE${at}`, "Drawers", "A launcher drawer."),
		);

		const holders = holdersOf(
			"shaper tops launcher drawer",
			common,
			rare,
			...drawers,
		);

		expect(holders[0]?.hypha).toBe("QEST-20261101-RARELY");
	});

	it("puts a quest that is about the need before one that mentions it", () => {
		// It says the need in more passages and sorts later by id, so only
		// what a summary counts for puts the other first.
		const mentions = record(
			"QEST-20261101-MENTIO",
			"The Ledger",
			"The merge gate ran green.",
			"The merge gate ran green again.",
			"The merge gate ran red.",
		);
		const about = record("QEST-20261101-ABOUTX", "The Merge Gate", {
			place: "summary",
			text: "The merge gate ran green before every merge.",
		});

		const holders = holdersOf("merge gate", mentions, about);

		expect(holders.map((one) => one.hypha)).toEqual([
			"QEST-20261101-ABOUTX",
			"QEST-20261101-MENTIO",
		]);
	});

	it("holds a need of one word by any entry saying it, the fuller record first", () => {
		const once = record("QEST-20261101-ONCEXX", "A", "The shaper ran.");
		const often = record(
			"QEST-20261101-OFTENX",
			"B",
			"The shaper ran.",
			"The shaper stopped.",
		);

		const holders = holdersOf("shaper", once, often);

		expect(holders.map((one) => one.hypha)).toEqual([
			"QEST-20261101-OFTENX",
			"QEST-20261101-ONCEXX",
		]);
	});

	it("reads a joined id as said by its parts, as a need's words are", () => {
		const gate = record(
			"QEST-20261101-GATEXX",
			"Gates",
			"The merge gate timed out twice before the fix.",
		);

		const [holder] = holdersOf("merge-gate timed", gate);

		expect(holder?.says).toContain("merge-gate");
	});

	it("names the need's words no record says", () => {
		const gate = record(
			"QEST-20261101-GATEXX",
			"Gates",
			"The merge gate timed out twice.",
		);

		const found = recalled(wordsOf("merge gate zeppelin"), [gate, ...others]);

		expect(found.unsaid).toEqual(["zeppelin"]);
		expect(found.holders[0]?.hypha).toBe("QEST-20261101-GATEXX");
	});

	it("names a word as said by no record where it stands only inside other words", () => {
		const ship = record("QEST-20261101-SHIPXX", "Ships", "We navigate.");

		expect(recalled(wordsOf("gate"), [ship, ...others])).toEqual({
			holders: [],
			unsaid: ["gate"],
		});
	});

	it("holds nothing by the one word said of a need whose other word no record says", () => {
		const gate = record("QEST-20261101-GATEXX", "Gates", "The gate ran.");

		expect(recalled(wordsOf("gate zeppelin"), [gate, ...others])).toEqual({
			holders: [],
			unsaid: ["zeppelin"],
		});
	});

	it("finds nothing, and names every word, where no record says any", () => {
		expect(recalled(wordsOf("zeppelin mooring"), others)).toEqual({
			holders: [],
			unsaid: ["zeppelin", "mooring"],
		});
	});

	it("names at most the records and passages it says it will", () => {
		const many = Array.from({ length: MOST_HOLDERS + 3 }, (_, at) =>
			record(
				`QEST-20261103-MANYX${at}`,
				"Gates",
				...Array.from(
					{ length: MOST_LINES + 2 },
					(_unused, n) => `The merge gate ran, try ${n}.`,
				),
			),
		);

		const holders = holdersOf("merge gate", ...many);

		expect(holders).toHaveLength(MOST_HOLDERS);
		expect(holders[0]?.lines).toHaveLength(MOST_LINES);
	});

	it("says a record's newest entry first among entries saying as much", () => {
		const dated = record(
			"QEST-20261101-DATEDX",
			"Gates",
			{ place: "journey", day: "2026-12-01", text: "The merge gate ran, old." },
			{ place: "journey", day: "2026-12-09", text: "The merge gate ran, new." },
		);

		const [holder] = holdersOf("merge gate", dated);

		expect(holder?.lines[0]?.day).toBe("2026-12-09");
	});
});
