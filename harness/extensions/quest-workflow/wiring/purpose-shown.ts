/**
 * What a hypha's cell is for, as the hypha's line above the editor
 * says it: the purpose its README states, read from the record and
 * written by no session.
 *
 * On 18 December Joel typed «what is the purpose of this cell?» at a
 * window whose hypha stated one. The cell was told its mission every
 * turn and the launcher drew it, but nothing at the window said it,
 * so reading it there took a line and a turn. The line is drawn after
 * every turn and tool call, and a long-lived hypha's README took 32 ms
 * to read and parse where its stat took two thousandths of one, so it
 * is read again only when its stamp says it changed.
 */

import { readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { sessionSlot } from "../../../lib/core/session/index.ts";
import { stampOf } from "../../../lib/internal/files/stamped-read.ts";
import { parseQuestFrontMatter } from "../../../lib/internal/quest/documents/frontmatter.ts";
import { missionFrom } from "../../../lib/internal/quest/fields/mission.ts";

/** The slot a session keeps its last reading in, across its reloads. */
const READ_SLOT = "agentic-harness.quest-workflow.purpose-shown.v1";

/** The purpose last read, and the README it was read from as it stood. */
interface Reading {
	last?: { readonly stood: string; readonly purpose: string | undefined };
}

/**
 * The reading of the session whose hook or tool is running, or one of
 * its own for a call a host wrapped in no session, which then reads
 * the README each time rather than drawing no line.
 */
function readingHere(): Reading {
	try {
		return sessionSlot<Reading>(READ_SLOT, undefined, () => ({}));
	} catch {
		return {};
	}
}

/**
 * The purpose the hypha in `questDir` states, or nothing where it
 * states no whole mission, no hypha is loaded or its README can't be
 * read. Never throws: the line is drawn without one then.
 */
export function purposeShown(questDir: string | null): string | undefined {
	if (!questDir) return undefined;
	const readme = join(questDir, "README.md");
	const reading = readingHere();
	try {
		const stood = `${readme} ${stampOf(statSync(readme))}`;
		if (reading.last?.stood === stood) return reading.last.purpose;
		const parsed = parseQuestFrontMatter(readFileSync(readme, "utf8"));
		const purpose = missionFrom(parsed?.frontMatter._extra)?.purpose;
		reading.last = { stood, purpose };
		return purpose;
	} catch {
		// Gone or torn as it was read: no purpose to say, and the next
		// drawing reads it again.
		return undefined;
	}
}
