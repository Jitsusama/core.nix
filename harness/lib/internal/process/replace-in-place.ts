/**
 * Replacing this process with another program in place: the same pid,
 * terminal and holder, so whatever holds it never sees an exit. A plain
 * pi starting again on a fresh log does (park-workflow's restart.ts),
 * and one handing its session to a host and leaving its tender
 * (quest-workflow's starts/no-screen-start.ts).
 */

import { accessSync, constants } from "node:fs";

/**
 * Replaces this process with `argv` by `execve`. It returns only when it
 * couldn't, as on a Node without execve, where `argv[0]` can't be run,
 * or when execve throws, for the caller to start it another way.
 *
 * Node ends the process by abort, never returning, when the execve call
 * itself fails (PV3TE0 saw ENOENT do so on node 24, 21 November), so
 * the program is checked first: Node upgraded or collected under a
 * long-running pi is the likeliest way it fails, and that way the
 * caller's fallback still runs.
 */
export function replaceInPlace(
	execve: NodeJS.Process["execve"],
	argv: readonly [string, ...string[]],
	env: NodeJS.ProcessEnv,
	canRun: (file: string) => boolean = runnable,
): void {
	if (execve === undefined || !canRun(argv[0])) return;
	try {
		execve(argv[0], argv, env);
	} catch {
		// Not replaced: the process runs on as it was, and the caller knows.
	}
}

/** Whether this account may run `file`. */
export function runnable(file: string): boolean {
	try {
		accessSync(file, constants.X_OK);
		return true;
	} catch {
		return false;
	}
}
