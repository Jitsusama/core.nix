/**
 * The one home folder a test suite reads as telling no list for
 * commits bound for a public remote, whatever the machine's config
 * tells: a suite commits in made-up repositories on machines that hold
 * a list, and is the same suite on each.
 *
 * It stands apart from the reader (`public-commits.ts`) so the suite's
 * setup, which every lane loads, imports this file and nothing the
 * reader reads a config with. A home folder a case makes still tells
 * its own.
 */

import { homedir } from "node:os";
import { processGlobal } from "../process/process-global.ts";

/** The home folder held, one for the process, or nothing. */
const held = (): { home?: string } =>
	processGlobal("public-commits-held", (): { home?: string } => ({}));

/** Has the suite's own home folder tell no list for the rest of the process. */
export function holdPublicCommitsForTests(): void {
	held().home = homedir();
}

/** The home folder a suite holds, where one holds any. */
export function publicCommitsHeld(): string | undefined {
	return held().home;
}
