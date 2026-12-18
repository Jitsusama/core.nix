/**
 * A search of a hypha's document for words no item of it reads: what
 * it lists where no line holds them as written, and what it says where
 * nothing holds them at all.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	itemOf,
	splitAtBody,
} from "../../../../../lib/internal/quest/documents/body-edits.ts";
import {
	type SearchFound,
	searched,
} from "../../../../../lib/internal/quest/documents/document-search.ts";
import { JOURNEY_FOLDER } from "../../../../../lib/internal/quest/documents/journey.ts";

const PLAN = [
	"---",
	"stage: build",
	"---",
	"# The Plan",
	"",
	"## Work",
	"",
	"- [ ] First item",
	"- [ ] Second item",
	"",
	"## Notes",
	"",
	"Old notes.",
	"",
].join("\n");

/** A row of a cell's order, as a session remembered it. */
const REMEMBERED = "held of an unmeasured disk across a restart";

let questDir: string;

beforeEach(() => {
	questDir = mkdtempSync(join(tmpdir(), "document-search-"));
});

afterEach(() => {
	rmSync(questDir, { recursive: true, force: true });
});

/** Keep a day of the hypha's Journey, its entries the newest first. */
function journaled(...entries: string[]): void {
	mkdirSync(join(questDir, JOURNEY_FOLDER), { recursive: true });
	writeFileSync(
		join(questDir, JOURNEY_FOLDER, "2026-12-05-from-tern.md"),
		[
			"# 🌄 Journey",
			"",
			...entries.map((one) => `- **2026-12-05 18:12 -05:00**: ${one}`),
			"",
		].join("\n"),
	);
}

/** Where a search reads beside the document, and where that is kept. */
interface Beside {
	readonly journeyIn?: string;
	readonly hypha?: string;
	readonly where?: string;
}

/** Search the plan for words that name no item of it. */
function search(query: string, beside: Beside = {}): SearchFound {
	return searchOf(PLAN, query, beside);
}

/** Search a document's `text` for words that name no item of it. */
function searchOf(
	text: string,
	query: string,
	beside: Beside = {},
): SearchFound {
	const { head, body } = splitAtBody(text);
	const noItem = itemOf(body, query);
	if (noItem.ok) throw new Error(`"${query}" names an item`);
	return searched({ name: "PLAN-1", head, body, query, noItem, ...beside });
}

/** What a search that found something says. */
function said(found: SearchFound): string {
	if (!found.ok) throw new Error(found.reason);
	return found.said;
}

/** Why a search that found nothing was refused. */
function refusal(found: SearchFound): string {
	if (found.ok) throw new Error(`found: ${found.said}`);
	return found.reason;
}

describe("a search for words nothing holds", () => {
	it("is refused in a line, with no list of the items", () => {
		expect(refusal(search("nowhere"))).toBe(
			'No item reads "nowhere". No line holds it either.',
		);
	});

	it("names the call that searches the Journey, for a document of a hypha", () => {
		expect(refusal(search("nowhere", { hypha: "QEST-1" }))).toBe(
			'No item reads "nowhere". No line holds it either. Its hypha\'s Journey is searched by `show` with `id` QEST-1 and the same `query`.',
		);
	});

	it("says it was read both ways, where it has words to count", () => {
		expect(refusal(search("notes nowhere whatsoever"))).toBe(
			'No item reads "notes nowhere whatsoever". No line holds it either, whole or as most of its words.',
		);
		expect(
			refusal(search("notes nowhere whatsoever", { journeyIn: questDir })),
		).toBe(
			'No item reads "notes nowhere whatsoever". No line holds it either, whole or as most of its words, nor does its Journey.',
		);
	});

	it("says a document with no items has none", () => {
		const body = "# Notes\n\nOld notes.\n";
		const noItem = itemOf(body, "nowhere");
		if (noItem.ok) throw new Error("expected a refusal");
		const found = searched({
			name: "PLAN-1",
			head: "",
			body,
			query: "nowhere",
			noItem,
		});
		expect(refusal(found)).toBe(
			"The document has no checkbox items.\nNo line holds it either.",
		);
	});
});

describe("a search for words no line holds as written", () => {
	it("lists the lines holding them in another order, saying so", () => {
		const found = said(search("notes old"));
		expect(found).toContain(
			'PLAN-1, the line holding each of the 2 words in "notes old", which no line holds whole (no item reads it)',
		);
		expect(found).toContain("- 13, under Notes: Old notes.");
	});

	it("finds a Journey's entry by most of the words remembered of it", () => {
		journaled(
			"Kept across a restart: the count of an unmeasured disk.",
			"The disk filled at a restart.",
		);
		const found = said(search(REMEMBERED, { journeyIn: questDir }));
		expect(found).toContain(
			"Its Journey, the line holding 7 of the 8 words in it, which no line holds whole,",
		);
		expect(found).toContain(
			"- 3, 2026-12-05 18:12 -05:00: Kept across a restart: the count of an unmeasured disk.",
		);
		expect(found).not.toContain("The disk filled");
	});

	it("shows the part of a long entry that holds its words", () => {
		const long = `${"What was tried first. ".repeat(40)}An unmeasured disk, kept across a restart.`;
		journaled(long);
		const found = said(search(REMEMBERED, { journeyIn: questDir }));
		expect(found).toMatch(/: \.\.\..*An unmeasured disk, kept across a/m);
		expect(found.length).toBeLessThan(long.length);
	});

	it("leaves out the lines of a document that hold fewer of them than its Journey's", () => {
		journaled("Old plan notes of the second item.");
		const found = search("old second plan notes", { journeyIn: questDir });
		expect(said(found)).toContain(
			'PLAN-1: No line of the README holds "old second plan notes", and no item reads it.',
		);
		expect(said(found)).toContain("holding each of the 4 words");
		expect(found).toMatchObject({ lines: [], journey: [{ line: 3 }] });
	});
});

describe("a search for words a line holds as written", () => {
	it("leaves out the lines that hold them apart", () => {
		journaled("A socket of its own.", "Chose the node's own socket.");
		const found = said(search("own socket", { journeyIn: questDir }));
		expect(found).toContain("Its Journey, the line holding it,");
		expect(found).toContain("Chose the node's own socket.");
		expect(found).not.toContain("A socket of its own.");
	});
});

/**
 * What a shell search of a plan gave that a search here did not: on
 * one machine, in the day to 2026-12-18, 3 sessions were refused such
 * a search 5 times, each for the lines of a rule by two to four
 * phrases, as `grep -n "wants nothing\|holding a sense\|kept presence"`
 * cut to 900 characters a line. A search here answered each line cut
 * to 200, with no word of the item it sat under.
 */
describe("the lines a search lists", () => {
	const LONG = `A cell holding a sense ${"keeps what it was told. ".repeat(30)}`;
	const RULES = [
		"---",
		"stage: build",
		"---",
		"# The Plan",
		"",
		"## Work",
		"",
		"- [x] 13. Lay the pass",
		"  - The landing wants nothing of the machine left.",
		"- [ ] 14a. Read the done file",
		"",
		`  ${LONG}`,
		"",
		"## Rules",
		"",
		"The kept presence is one plain line.",
		"",
	].join("\n");
	const ASKED = "wants nothing\\|holding a sense\\|kept presence";

	it("says each whole, with its line, its section and the item it is under", () => {
		const found = said(searchOf(RULES, ASKED));
		expect(LONG.length).toBeGreaterThan(700);
		expect(found).toContain(
			`PLAN-1, 3 lines holding "${ASKED}" (no item reads it), each whole, numbered as the file counts them:`,
		);
		expect(found).toContain(
			"- 9, under Work, item 13: - The landing wants nothing of the machine left.",
		);
		expect(found).toContain(`- 12, under Work, item 14a: ${LONG.trim()}`);
		expect(found).toContain(
			"- 16, under Rules: The kept presence is one plain line.",
		);
	});

	it("names an item by its place where the document numbers none", () => {
		const found = said(search("second|old notes"));
		expect(found).toContain("- 9, under Work, item 2: - [ ] Second item");
		expect(found).toContain("- 13, under Notes: Old notes.");
	});

	it("says the file its numbers count, where that is a file here", () => {
		const found = said(search("old notes", { where: "~/hyphae/PLAN-1.md" }));
		expect(found).toContain(
			"each whole, numbered as ~/hyphae/PLAN-1.md counts them, for read's offset:",
		);
	});

	it("cuts a line past 900 characters round what it holds, and says so", () => {
		const past = `${"What was tried first. ".repeat(80)}The kept presence won.`;
		const found = said(searchOf(`## Rules\n\n${past}\n`, "kept presence"));
		expect(found).toContain(
			", each whole or, past 900 characters, cut round what it holds, numbered as",
		);
		const listed = found.split("\n").find((one) => one.startsWith("- 3"));
		expect(listed).toMatch(
			/^- 3, under Rules: \.\.\..*The kept presence won\.$/,
		);
		expect(listed?.length).toBeLessThan(950);
		expect(listed?.length).toBeGreaterThan(850);
	});

	it("lists no more than its answer holds, and says where the rest are", () => {
		const many = Array.from(
			{ length: 30 },
			(_, at) => `Rule ${at}: the kept presence ${"stays. ".repeat(70)}`,
		);
		const found = searchOf(`## Rules\n\n${many.join("\n")}\n`, "kept presence");
		const listed = said(found)
			.split("\n")
			.filter((one) => /^- \d+, under Rules: Rule/.test(one));
		expect(listed.length).toBeGreaterThan(5);
		expect(listed.length).toBeLessThan(30);
		expect(said(found)).toContain(
			`- and ${30 - listed.length} more, stored in $.lines;`,
		);
		expect(Buffer.byteLength(said(found))).toBeLessThan(8_192);
		expect(found).toMatchObject({ lines: { length: 30 } });
	});
});
