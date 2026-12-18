import { describe, expect, it } from "vitest";
import {
	documentRead,
	documentReadReason,
} from "../../../../../lib/internal/quest/documents/document-reads.ts";

const HOME = "/home/someone";
const QUESTS = `${HOME}/.local/share/pi/agentic-harness.pi/quest-workflow/quests`;
const PLAN = `${QUESTS}/QEST-20261025-85PKB2/plans/PLAN-20261025-QR647O.md`;
const shell = (command: string) =>
	documentRead("bash", { command }, HOME, HOME);

describe("which calls read a quest document the costly way", () => {
	it("knows a shell search or print of a document, by its id", () => {
		expect(shell(`cat ${PLAN}`)).toEqual({
			id: "PLAN-20261025-QR647O",
			how: "shell",
		});
		expect(
			shell(
				"sed -n '/^## /,$p' ~/.local/share/pi/agentic-harness.pi/quest-workflow/quests/QEST-20261025-85PKB2/research/RSCH-20261025-FUKUC5.md | head -90",
			),
		).toEqual({ id: "RSCH-20261025-FUKUC5", how: "shell" });
		expect(shell(`f=${PLAN}; wc -l $f; grep -n "^### " $f`)?.id).toBe(
			"PLAN-20261025-QR647O",
		);
	});

	it("knows a read of a whole document, from any spelling of its path", () => {
		expect(documentRead("read", { path: PLAN }, "/x", HOME)).toEqual({
			id: "PLAN-20261025-QR647O",
			how: "whole",
		});
		expect(
			documentRead(
				"read",
				{
					path: "~/.local/share/pi/agentic-harness.pi/quest-workflow/quests/QEST-20261025-QCXZEB/plans/PLAN-20261025-FZUA02.md",
				},
				"/x",
				HOME,
			)?.id,
		).toBe("PLAN-20261025-FZUA02");
	});

	it("knows a quests folder kept elsewhere, however a command spells it", () => {
		const root = `${HOME}/notes/quests`;
		const doc = "QEST-20261025-QCXZEB/plans/PLAN-20261025-FZUA02.md";
		for (const spelled of [
			`${root}/${doc}`,
			`~/notes/quests/${doc}`,
			`$HOME/notes/quests/${doc}`,
		]) {
			expect(
				documentRead("bash", { command: `cat ${spelled}` }, HOME, HOME, root)
					?.id,
				spelled,
			).toBe("PLAN-20261025-FZUA02");
		}
		expect(
			documentRead(
				"bash",
				{ command: `cat ~/notes/quests/${doc}` },
				HOME,
				HOME,
			),
		).toBeUndefined();
	});

	it("leaves alone what is not a costly read of a document", () => {
		expect(
			documentRead("read", { path: PLAN, offset: 10, limit: 40 }, "/x", HOME),
		).toBeUndefined();
		for (const command of [
			`ls ${QUESTS}/QEST-20261025-85PKB2/plans`,
			`grep -n x ${QUESTS}/QEST-20261025-85PKB2/README.md`,
			`sed -i 's/a/b/' ${PLAN}`,
			`cat > $TMPDIR/note.md <<'EOF'\ngrep -n x ${PLAN}\nEOF`,
			"grep -rn PLAN-20261025-QR647O lib",
		]) {
			expect(shell(command), command).toBeUndefined();
		}
		expect(documentRead("edit", { path: PLAN }, "/x", HOME)).toBeUndefined();
	});

	it("names the quest tool's call that answers instead", () => {
		const reason = documentReadReason({
			id: "PLAN-20261025-QR647O",
			how: "shell",
		});
		expect(reason).toContain("reads PLAN-20261025-QR647O from the shell");
		expect(reason).toContain("`hypha show` with id PLAN-20261025-QR647O");
	});
});

/**
 * The refusal named three ways to read a document and left the
 * session to turn its search into one: of 5 searches refused in a day
 * to 2026-12-18, each was followed by a `show` of one of its phrases
 * and then a `read`, or made again.
 */
describe("the one call a refused search is given", () => {
	const reasonFor = (command: string) => {
		const read = shell(command);
		if (!read) throw new Error(`not a read: ${command}`);
		return documentReadReason(read);
	};

	it("holds the session's own words, for a search for phrases", () => {
		const reason = reasonFor(
			`grep -n "done_read\\|plain true\\|one plain\\|bound by" ${PLAN} | cut -c1-900 | head -20`,
		);
		expect(reason).toMatch(
			/^Hypha workflow: This reads PLAN-20261025-QR647O from the shell, /,
		);
		expect(reason).toContain(
			'Make this call instead: `hypha show` with id PLAN-20261025-QR647O and query "done_read|plain true|one plain|bound by".',
		);
		expect(reason).toContain("each line holding any of them, whole");
		expect(reason).not.toContain("`title`");
	});

	it("says one phrase as one", () => {
		const reason = reasonFor(`rg -n 'kept presence' ${PLAN}`);
		expect(reason).toContain(
			'`hypha show` with id PLAN-20261025-QR647O and query "kept presence".',
		);
		expect(reason).toContain("each line holding it, whole");
	});

	it("is the outline, for a search for its headings", () => {
		const reason = reasonFor(`f=${PLAN}; grep -n '^##' $f; wc -l $f`);
		expect(reason).toContain(
			"Make this call instead: `hypha show` with id PLAN-20261025-QR647O and nothing else.",
		);
		expect(reason).toContain("the line it starts at");
		expect(reason).not.toContain("query");
	});

	it("stays the three ways to read it, for a print of it", () => {
		const reason = reasonFor(`sed -n '300,340p' ${PLAN}`);
		expect(reason).toContain("Read it through the hypha tool instead");
		expect(reason).toContain("`title`");
		expect(reason).toContain("`query`");
	});
});
