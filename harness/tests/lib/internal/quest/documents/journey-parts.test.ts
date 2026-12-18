import {
	mkdirSync,
	mkdtempSync,
	readdirSync,
	readFileSync,
	rmSync,
	statSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { questRecordPath } from "../../../../../lib/core/internal/quest/record.ts";
import { nowYmd } from "../../../../../lib/internal/quest/dates.ts";
import { appendJourneyByPath } from "../../../../../lib/internal/quest/documents/append-journey.ts";
import {
	entryStamp,
	JOURNEY_FOLDER,
	JOURNEY_POINTER,
	JOURNEY_TITLE,
	journeyDayFilePath,
	journeyDayFiles,
	journeyLinesHolding,
	recentJourney,
} from "../../../../../lib/internal/quest/documents/journey.ts";
import {
	JOURNEY_PART_BYTES,
	journeyDayFileOf,
	newestJourneyFileFirst,
} from "../../../../../lib/internal/quest/documents/journey-parts.ts";
import { sweepJourney } from "../../../../../lib/internal/quest/documents/journey-sweep.ts";
import { WRITING } from "../../../../../lib/internal/write-whole.ts";

let questDir: string;

beforeEach(() => {
	questDir = mkdtempSync(join(tmpdir(), "journey-parts-"));
	writeFileSync(
		join(questDir, "README.md"),
		`# Title\n\n## 🌄 Journey\n\n${JOURNEY_POINTER}\n`,
	);
});

afterEach(() => {
	rmSync(questDir, { recursive: true, force: true });
});

const fixedNow = () => new Date("2026-06-03T12:00:00Z");
const day = nowYmd(fixedNow);
const stamp = entryStamp(fixedNow());

/** Whose files an entry goes to in these tests, and when. */
const here = { now: fixedNow, machine: "tern" };

const folder = () => join(questDir, JOURNEY_FOLDER);
const readme = () => readFileSync(join(questDir, "README.md"), "utf8");

/** The names of tern's files of the day, as the folder lists them. */
const parts = () =>
	readdirSync(folder())
		.filter((name) => name !== WRITING)
		.sort(newestJourneyFileFirst)
		.reverse();

/** One part of tern's day, as it stands. */
const part = (number?: string) =>
	readFileSync(journeyDayFilePath(questDir, "tern", day, number), "utf8");

/** Every entry of the hypha, newest first, by what each says. */
const said = () =>
	recentJourney(questDir, readme(), 100_000).map((entry) => entry.prose);

/** An entry's prose of about `bytes`, told apart by `word`. */
const prose = (word: string, bytes: number) =>
	`${word} ${"x".repeat(Math.max(0, bytes - word.length - 1))}`;

/** Lays a part of tern's day as a hand would, holding `entries`. */
function laid(number: string | undefined, entries: readonly string[]): void {
	mkdirSync(folder(), { recursive: true });
	const lines = entries.map((entry) => `- **${stamp}**: ${entry}`);
	writeFileSync(
		journeyDayFilePath(questDir, "tern", day, number),
		`${JOURNEY_TITLE}\n\n${lines.join("\n")}\n`,
	);
}

describe("a day's Journey kept in parts", () => {
	// On the machine every worker shares through, 108 entries in ten
	// minutes laid 8,451,593 bytes to add 123,383: each wrote its day's
	// file whole, and the busiest day's file held 647,915 bytes.
	it("lays at most a part's size for an entry, however much the day holds", () => {
		const entries = Array.from({ length: 150 }, (_, at) =>
			prose(`entry-${at}`, 1024),
		);
		for (const entry of entries) {
			appendJourneyByPath(questDir, entry, here);
			// An entry writes one file, so no file past a part's size means
			// no entry wrote more than that.
			const largest = Math.max(
				...parts().map((name) => statSync(join(folder(), name)).size),
			);
			expect(
				largest,
				`no file is past a part's size once ${entry.slice(0, 9)} is written`,
			).toBeLessThanOrEqual(JOURNEY_PART_BYTES);
		}
		expect(
			parts().length,
			`150 KiB of entries make more than four parts of ${JOURNEY_PART_BYTES} bytes: ${parts().join(", ")}`,
		).toBeGreaterThan(4);
		expect(said(), "every entry reads back, the newest first").toEqual(
			[...entries].reverse(),
		);
	});

	it("begins the next part with the entry that would take the open one past its size", () => {
		const first = prose("first", JOURNEY_PART_BYTES - 2048);
		appendJourneyByPath(questDir, first, here);
		appendJourneyByPath(questDir, "second", here);
		const closed = part();

		appendJourneyByPath(questDir, prose("third", 4096), here);

		expect(parts(), "the day has a second part").toEqual([
			`${day}-from-tern.md`,
			`${day}.2-from-tern.md`,
		]);
		expect(part(), "the closed part stands byte for byte").toBe(closed);
		expect(part("2"), "the new part holds the entry alone").toBe(
			`${JOURNEY_TITLE}\n\n- **${stamp}**: ${prose("third", 4096)}\n`,
		);
	});

	it("never writes a closed part again, and goes on in the last", () => {
		laid(undefined, [prose("one", JOURNEY_PART_BYTES)]);
		laid("2", [prose("two", JOURNEY_PART_BYTES)]);
		laid("3", ["three"]);
		const closed = [part(), part("2")];

		appendJourneyByPath(questDir, "four", here);

		expect([part(), part("2")], "parts 1 and 2 stand as they were").toEqual(
			closed,
		);
		expect(part("3"), "the entry goes to the head of the last part").toBe(
			`${JOURNEY_TITLE}\n\n- **${stamp}**: four\n- **${stamp}**: three\n`,
		);
	});

	it("takes the last part by its number, so part 10 follows part 9", () => {
		laid(undefined, ["one"]);
		for (const number of ["2", "3", "4", "5", "6", "7", "8", "9", "10"]) {
			laid(number, [`part ${number}`]);
		}

		appendJourneyByPath(questDir, "the newest", here);

		expect(part("10"), "the entry is written to part 10").toContain(
			"the newest",
		);
		expect(part("9"), "and part 9 is left as it was").not.toContain(
			"the newest",
		);
		expect(said().slice(0, 3), "read back newest first, 10 ahead of 9").toEqual(
			["the newest", "part 10", "part 9"],
		);
	});

	it("gives an entry past a part's size a part of its own", () => {
		const long = prose("long", JOURNEY_PART_BYTES * 2);
		appendJourneyByPath(questDir, "before", here);
		appendJourneyByPath(questDir, long, here);
		appendJourneyByPath(questDir, "after", here);

		expect(parts(), "three parts, the long entry alone in the second").toEqual([
			`${day}-from-tern.md`,
			`${day}.2-from-tern.md`,
			`${day}.3-from-tern.md`,
		]);
		expect(part("2")).toBe(`${JOURNEY_TITLE}\n\n- **${stamp}**: ${long}\n`);
		expect(said()).toEqual(["after", long, "before"]);
	});

	it("writes a part that holds no entry, whatever is added to it", () => {
		mkdirSync(folder(), { recursive: true });
		writeFileSync(
			journeyDayFilePath(questDir, "tern", day),
			`${JOURNEY_TITLE}\n`,
		);
		const long = prose("long", JOURNEY_PART_BYTES * 2);

		appendJourneyByPath(questDir, long, here);

		expect(parts(), "no part is begun beside an empty one").toEqual([
			`${day}-from-tern.md`,
		]);
		expect(said()).toEqual([long]);
	});

	it("moves what a README still holds into the part an entry begins", () => {
		laid(undefined, [prose("full", JOURNEY_PART_BYTES)]);
		writeFileSync(
			join(questDir, "README.md"),
			`# Title\n\n## 🌄 Journey\n\n${JOURNEY_POINTER}\n\n- **2026-06-02**: left in the README\n`,
		);

		appendJourneyByPath(questDir, "new", here);

		expect(part("2")).toBe(
			`${JOURNEY_TITLE}\n\n- **${stamp}**: new\n- **2026-06-02**: left in the README\n`,
		);
		expect(readme()).toBe(`# Title\n\n## 🌄 Journey\n\n${JOURNEY_POINTER}\n`);
	});

	it("begins no part for a sweep that adds nothing", () => {
		laid(undefined, [prose("full", JOURNEY_PART_BYTES * 2)]);
		const closed = part();

		expect(sweepJourney(questDir, here), "nothing moved").toBe(0);

		expect(parts()).toEqual([`${day}-from-tern.md`]);
		expect(part(), "and the file stands byte for byte").toBe(closed);
	});

	it("keeps another machine's parts apart from its own", () => {
		mkdirSync(folder(), { recursive: true });
		const theirs = join(folder(), `${day}.7-from-wren.md`);
		const written = `${JOURNEY_TITLE}\n\n- **${stamp}**: wren's seventh part\n`;
		writeFileSync(theirs, written);

		appendJourneyByPath(questDir, "tern's first", here);

		expect(readFileSync(theirs, "utf8"), "wren's part is not written").toBe(
			written,
		);
		expect(parts()).toEqual([`${day}-from-tern.md`, `${day}.7-from-wren.md`]);
		expect(said().sort()).toEqual(["tern's first", "wren's seventh part"]);
	});

	it("finds a line in any part, with the part that holds it", () => {
		laid(undefined, ["the oldest, of a heron"]);
		laid("2", ["the newest, of a heron"]);

		const found = journeyLinesHolding(questDir, (line) =>
			line.includes("heron"),
		);

		expect(found.map(({ file, text }) => [file, text])).toEqual([
			[`${JOURNEY_FOLDER}/${day}.2-from-tern.md`, "the newest, of a heron"],
			[`${JOURNEY_FOLDER}/${day}-from-tern.md`, "the oldest, of a heron"],
		]);
	});
});

describe("the name of a day's part", () => {
	it("says the day, the part and the machine", () => {
		expect(journeyDayFileOf("2026-12-04-from-osprey.md")).toEqual({
			day: "2026-12-04",
			part: "1",
			machine: "osprey",
		});
		expect(journeyDayFileOf("2026-12-04.2-from-osprey.md")).toEqual({
			day: "2026-12-04",
			part: "2",
			machine: "osprey",
		});
		expect(journeyDayFileOf("2026-12-04.137-from-a.b-from-tern.md")).toEqual({
			day: "2026-12-04",
			part: "137",
			machine: "a.b-from-tern",
		});
	});

	// One part has one name, and mycelium's node reads the same shape:
	// a name it takes for a part and the harness for an attachment, or
	// the other way, would be read by one and passed over by the other.
	it("is no part's with a 1, a zero first or more than digits after the dot", () => {
		for (const nearly of [
			"2026-12-04.1-from-osprey.md",
			"2026-12-04.0-from-osprey.md",
			"2026-12-04.02-from-osprey.md",
			"2026-12-04.2x-from-osprey.md",
			"2026-12-04.x2-from-osprey.md",
			"2026-12-04.2.3-from-osprey.md",
			"2026-12-04..2-from-osprey.md",
			"2026-12-04.-from-osprey.md",
			"2026-12-04.+2-from-osprey.md",
			"2026-12-04. 2-from-osprey.md",
			"2026-12-04-2-from-osprey.md",
			"2026-12-04.2.md",
			"2026-12-4.2-from-osprey.md",
		]) {
			expect(journeyDayFileOf(nearly), `${nearly} names no part`).toBe(
				undefined,
			);
			const at = `/quests/QEST-20260924-ABC123/attachments/journey/${nearly}`;
			expect(
				questRecordPath("/quests", at)?.place,
				`${nearly} is an attachment like any other`,
			).toBe("attachment");
		}
		const part =
			"/quests/QEST-20260924-ABC123/attachments/journey/2026-12-04.2-from-osprey.md";
		expect(questRecordPath("/quests", part)?.place).toBe("journey");
	});

	it("orders the newest day first, and of a day its last part first", () => {
		const names = [
			"2026-12-03-from-osprey.md",
			"2026-12-04-from-kestrel.md",
			"2026-12-04-from-osprey.md",
			"2026-12-04.2-from-osprey.md",
			"2026-12-04.9-from-osprey.md",
			"2026-12-04.10-from-osprey.md",
			"2026-12-04.100-from-osprey.md",
			"2026-12-05-from-kestrel.md",
		];

		expect([...names].reverse().sort(newestJourneyFileFirst)).toEqual([
			"2026-12-05-from-kestrel.md",
			"2026-12-04.100-from-osprey.md",
			"2026-12-04.10-from-osprey.md",
			"2026-12-04.9-from-osprey.md",
			"2026-12-04.2-from-osprey.md",
			"2026-12-04-from-osprey.md",
			"2026-12-04-from-kestrel.md",
			"2026-12-03-from-osprey.md",
		]);
	});

	it("is read in that order from a hypha's folder", () => {
		mkdirSync(folder(), { recursive: true });
		const names = [
			"2026-12-04-from-osprey.md",
			"2026-12-04.2-from-osprey.md",
			"2026-12-04.10-from-osprey.md",
			"2026-12-04.1-from-osprey.md",
			"notes.md",
		];
		for (const name of names) writeFileSync(join(folder(), name), "");

		expect(journeyDayFiles(questDir)).toEqual(
			[
				"2026-12-04.10-from-osprey.md",
				"2026-12-04.2-from-osprey.md",
				"2026-12-04-from-osprey.md",
			].map((name) => join(folder(), name)),
		);
	});
});
