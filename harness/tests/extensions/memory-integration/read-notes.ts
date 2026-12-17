/**
 * What a reading of a quest's other machines' notes holds, built for
 * the cases that say what a session and a recall make of one.
 */

import type {
	MachineNotes,
	SharedView,
} from "../../../lib/internal/carry/shared-notes.ts";

/** The quest whose notes the cases read. */
export const QUEST = "QEST-20261202-SHARE3";
/** When every file the cases read says it was written. */
export const WRITTEN = "2026-12-02T09:00:00.000Z";

/** A machine's notes as a reader takes them from its file. */
export function notesOf(
	machine: string,
	texts: readonly string[],
	more: Partial<MachineNotes> = {},
): MachineNotes {
	return {
		quest: QUEST,
		machine,
		written: WRITTEN,
		notes: texts.map((text) => ({ text, tags: [] })),
		held: [],
		heldHere: 0,
		forgotHere: 0,
		alike: 0,
		...more,
	};
}

/** A reading that found `from`, with what it did not read. */
export function viewOf(
	from: readonly MachineNotes[],
	more: Partial<SharedView> = {},
): SharedView {
	return { from, dropped: [], more: [], holds: [], ...more };
}
