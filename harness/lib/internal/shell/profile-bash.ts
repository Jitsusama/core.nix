/**
 * The system's own bash, found by a process that loads no pi.
 *
 * The shell a command starts in lays that command's fence, and PATH
 * holds folders a fenced command can write, so a bash found there
 * could be one a command planted. The system's profile holds one only
 * root can change (system-program.ts). A pi looks there first and
 * then as pi does ([`shell-here.ts`](shell-here.ts)); a program
 * that runs before any pi, as a carry's arrival does, has the
 * profile's or `/bin/bash` and nothing else.
 */

import { existsSync } from "node:fs";
import { systemFolders, systemProgram } from "../sandbox/system-program.ts";

/** Where bash is on every machine that keeps one outside a profile. */
const BASH = "/bin/bash";

/**
 * The bash in the first of the system profile's `folders` that holds
 * one only root can change, by its name there; nothing where none
 * does, or where the profile can't be read, when pi looks as it did.
 */
export function profileBash(
	folders: () => readonly string[] = systemFolders,
	sealed: (folder: string) => boolean = (folder) =>
		systemProgram("bash", [folder]) !== undefined,
): string | undefined {
	try {
		const folder = folders().find((one) => sealed(one));
		return folder === undefined ? undefined : `${folder}/bash`;
	} catch {
		// A profile that can't be read holds no bash to take on trust.
		return undefined;
	}
}

/**
 * How a command's shell is started by a program that loads no pi: the
 * profile's bash, else `/bin/bash`, given the command as pi's shell
 * is. Throws where the machine has neither, so nothing is started in
 * a shell PATH would name.
 */
export function systemShell(
	profile: () => string | undefined = profileBash,
	exists: (path: string) => boolean = existsSync,
): { readonly shell: string; readonly args: readonly string[] } {
	const shell = profile() ?? (exists(BASH) ? BASH : undefined);
	if (shell === undefined) {
		throw new Error(
			`this machine has no bash in its system's profile and none at ${BASH}, so no shell is started`,
		);
	}
	return { shell, args: ["-c"] };
}
