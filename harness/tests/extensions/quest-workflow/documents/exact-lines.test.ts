/**
 * What `show` answers a session that wants a few exact lines of a large
 * plan: what its shell search would have, said by the call the guard's
 * refusal of that search names. The three searches here are the ones
 * read word for word of the 5 refused on one machine in the day to
 * 2026-12-18.
 */

import { describe, expect, it } from "vitest";
import { readText } from "../../../../extensions/quest-workflow/verbs/document.ts";
import {
	documentRead,
	documentReadReason,
} from "../../../../lib/internal/quest/documents/document-reads.ts";
import { succeeded } from "../_helpers.ts";

const HOME = "/home/someone";
const FILE = `${HOME}/.local/share/pi/agentic-harness.pi/quest-workflow/quests/QEST-20261218-09ALWV/plans/PLAN-20261218-U3NB5Z.md`;
const SHOWN = "~/hyphae/PLAN-20261218-U3NB5Z.md";

/** A rule of the plan, long as its rules are: one line of some 800 characters. */
const RULE = `The done file's mark is done_read, one plain line bound by its node: ${"a landing reads it once and keeps what it read. ".repeat(15)}`;

const PLAN = [
	"---",
	"id: PLAN-20261218-U3NB5Z",
	"stage: build",
	"---",
	"# The Parked Move",
	"",
	"## Work",
	"",
	"- [x] 1. Lay the pass ahead",
	"  - The landing wants nothing of the machine left.",
	"- [ ] 2. Read the done file",
	"",
	`  ${RULE}`,
	"  - A cell holding a sense is told once, plain true or not at all.",
	"",
	"## Rules",
	"",
	"### Presence",
	"",
	"The kept presence is dropped at the carry's end.",
	"",
].join("\n");

/** What `show` says of the plan for a call's parameters. */
function show(params: { query?: string }): string {
	return succeeded(
		readText(
			{ name: "PLAN-20261218-U3NB5Z", where: SHOWN, text: PLAN },
			{ action: "show", id: "PLAN-20261218-U3NB5Z", ...params },
		),
	).message;
}

/** The `show` call the guard's refusal of a shell `command` names. */
function namedBy(command: string): { query?: string } {
	const read = documentRead("bash", { command }, HOME, HOME);
	if (!read) throw new Error(`not refused: ${command}`);
	const reason = documentReadReason(read);
	const call =
		/Make this call instead: `hypha show` with id PLAN-20261218-U3NB5Z and (?:query (".*?")|nothing else)\./.exec(
			reason,
		);
	if (!call) throw new Error(`names no call: ${reason}`);
	return call[1] ? { query: JSON.parse(call[1]) as string } : {};
}

describe("the call a refused shell search names", () => {
	it("lists a rule's lines by any of its phrases, whole, as the grep would", () => {
		const said = show(
			namedBy(
				`grep -n "done_read\\|plain true\\|one plain\\|bound by" ${FILE} | cut -c1-900 | head -20`,
			),
		);

		expect(said).toContain(
			`2 lines holding "done_read|plain true|one plain|bound by" (no item reads it), each whole, numbered as ${SHOWN} counts them, for read's offset:`,
		);
		expect(said).toContain(`- 13, under Work, item 2: ${RULE.trim()}`);
		expect(said).toContain(
			"- 14, under Work, item 2: - A cell holding a sense is told once, plain true or not at all.",
		);
	});

	it("lists the lines of three phrases, each with where it stands", () => {
		const said = show(
			namedBy(
				`grep -n "wants nothing\\|holding a sense\\|kept presence" ${FILE} | head -20`,
			),
		);

		expect(said).toContain(
			"- 10, under Work, item 1: - The landing wants nothing of the machine left.",
		);
		expect(said).toContain(
			"- 14, under Work, item 2: - A cell holding a sense",
		);
		expect(said).toContain(
			"- 20, under Rules: The kept presence is dropped at the carry's end.",
		);
	});

	it("outlines the plan with the line each section starts at, and its lines", () => {
		const said = show(namedBy(`f=${FILE}; grep -n '^##' $f; wc -l $f`));

		expect(said).toContain(`bytes, 20 lines; ${SHOWN}`);
		expect(said).toContain(
			"Sections, each with its size in bytes and the line it starts at, for read's offset:",
		);
		expect(said).toMatch(/^- Work \([\d,]+, line 7\)$/m);
		expect(said).toMatch(/^- Rules \([\d,]+, line 16\)$/m);
	});
});

describe("a search for words no line holds as written", () => {
	it("finds a line by its short words and marks too, saying it holds them apart", () => {
		const said = show({ query: "bound by §3 node" });

		expect(said).toContain(
			'the line holding 3 of the 4 words in "bound by §3 node", which no line holds whole (no item reads it)',
		);
		expect(said).toContain("- 13, under Work, item 2: The done file's mark");
	});
});

describe("words found inside one item's line", () => {
	it("read that item, saying its line and the lines outside it that hold them", () => {
		const said = show({ query: "lay the pass" });
		const again = show({
			query: "read the done",
		});

		expect(said).toContain("PLAN-20261218-U3NB5Z, line 9, item:");
		expect(said).toContain("- [x] 1. Lay the pass ahead");
		expect(said).not.toContain("Outside it");
		expect(again).toContain("PLAN-20261218-U3NB5Z, line 11, item:");
		expect(again).not.toContain("Outside it");
	});

	it("name the lines outside the item that hold them too", () => {
		const text = `${PLAN}\nA landing must read the done file once.\n\n- [ ] 3. Carry it\n  - Then read the done file again.\n`;
		const said = succeeded(
			readText(
				{ name: "PLAN-1", where: SHOWN, text },
				{ action: "show", id: "PLAN-1", query: "read the done file" },
			),
		).message;

		expect(said).toContain("PLAN-1, line 11, item:");
		expect(said).toContain(
			'Outside it, "read the done file" is held by lines 22, 25 (item 3), numbered as the file counts them.',
		);
		expect(said.indexOf("Outside it")).toBeLessThan(
			said.indexOf("- [ ] 2. Read the done file"),
		);
	});
});

describe("a document kept elsewhere", () => {
	it("names no file here for a read's offset", () => {
		const outline = succeeded(
			readText(
				{ name: "PLAN-1", where: "kept on tern", text: PLAN, readOnly: true },
				{ action: "show", id: "PLAN-1" },
			),
		).message;
		const found = succeeded(
			readText(
				{ name: "PLAN-1", where: "kept on tern", text: PLAN, readOnly: true },
				{ action: "show", id: "PLAN-1", query: "kept presence" },
			),
		).message;

		expect(outline).toContain(
			"Sections, each with its size in bytes and the line it starts at:",
		);
		expect(found).toContain("each whole, numbered as the file counts them:");
	});
});
