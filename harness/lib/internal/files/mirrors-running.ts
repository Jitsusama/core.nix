/**
 * The folder mirrors running in this process, whichever copy of the
 * mirror's module made each, so a session's end can put them all down.
 *
 * A host loads a copy of the harness for each version its conversations
 * run, and within one a copy of a module for each extension that reads
 * it, so a module's own list would name only that copy's mirrors. A
 * mirror is listed here while its clock runs, by the function that puts
 * it down, and leaves the list as it rests: nothing here outlives a
 * mirror's own clock, or holds a copy whose mirrors are down.
 */

import { processGlobal } from "../process/process-global.ts";

/** What puts each running mirror down, kept once for the process. */
export function runningMirrors(): Set<() => void> {
	return processGlobal(
		"agentic-harness.files.mirrors-running",
		() => new Set<() => void>(),
	);
}

/**
 * Put down every folder mirror running in this process: its clock, its
 * watch and its feed end at once. One still read takes them up at its
 * next ask, which answers from what it last read while it lists again,
 * as an ask after an idle spell does. Called at a session's end, since
 * a copy of the harness a reload replaced is asked no more, and its
 * mirrors' watches would hold it in memory until none had been asked
 * for a minute. It is not final: a mirror asked after it runs again.
 */
export function restMirrors(): void {
	for (const rest of [...runningMirrors()]) rest();
}
