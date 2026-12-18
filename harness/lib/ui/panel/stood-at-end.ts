/**
 * The approval panels that stood as a session ended, for the record
 * its end leaves.
 *
 * A session cut off while a call of its stood at an approval panel
 * returned knowing only that it was cut mid-run, took the cut for a
 * failure and made the call again, which asked the person anew
 * (extensions/job-workflow/cut-off.ts). The record of the cut names
 * what stood, but a session's end also closes every panel
 * (extensions/panel-lifecycle-workflow), and which handler runs
 * first is nobody's promise. So the panels are kept here as the
 * closing begins, and whoever writes the record reads them whether
 * the panels are still up or just down.
 */

import { oneLine } from "../../core/exec/call-asks.ts";
import { sessionCell } from "../../core/session/index.ts";
import type { CutWait } from "../../internal/session/cut-off-record.ts";
import { type Stood, stood } from "./panel-standing.ts";

/** The panels kept as this session's end began closing them. */
const kept = () => sessionCell<readonly CutWait[]>("pi:approval-stood-at-end");

/**
 * A panel standing, as the record of a cut names it: its title on
 * one line and cut, since the return says it in the harness's words.
 */
function waitOf(one: Stood): CutWait {
	const { title, guard, since } = one.ask;
	return {
		...(guard !== undefined ? { guard } : {}),
		title: oneLine(title),
		...(one.act !== undefined ? { act: one.act } : {}),
		since: one.first ?? since,
	};
}

/** Keep the panels standing now, before the session's end closes them. */
export function keepStoodAtEnd(): void {
	kept().set(stood().map(waitOf));
}

/** Forget what an end kept, as a session starts. */
export function forgetStoodAtEnd(): void {
	kept().clear();
}

/**
 * The approvals this session's calls stand waiting on as it ends:
 * those kept as its panels were closed, or those still up.
 */
export function stoodAtEnd(): readonly CutWait[] {
	return kept().get() ?? stood().map(waitOf);
}
