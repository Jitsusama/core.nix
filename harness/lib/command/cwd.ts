/**
 * Effective working directory of a command line: the base cwd
 * composed with the leading `cd` segments. Consumers that resolve a
 * relative path (the `git commit -F <file>` reader, say) ask here
 * instead of scraping the first `cd` with a regex. A `cd` to a
 * variable the line set to plain words before it is followed
 * (`variables.ts`); one to anything else the shell would have to
 * work out is not.
 */

import { isAbsolute, resolve } from "node:path";
import type { CommandLine } from "./types.ts";
import { staticValue, variablesBefore } from "./variables.ts";

/** The resolved directory, or a signal that it cannot be resolved. */
export type EffectiveCwd =
	| { dir: string }
	| { unresolvable: true; reason: string };

/**
 * Compose the base cwd with the cd segments of the command line. A
 * `before` source position bounds it to the cd segments that begin
 * before that position, so a cd after the consuming command does
 * not move the directory it runs in.
 */
export function effectiveCwd(
	line: CommandLine,
	baseCwd: string,
	before?: number,
): EffectiveCwd {
	let dir = baseCwd;
	for (const command of line.commands) {
		if (before !== undefined && command.span.start >= before) break;
		if (command.argv[0]?.text !== "cd") continue;
		const targetWord = command.argv[1];
		if (!targetWord) continue;

		// `cd -` goes where the shell last was, and a flag is no folder.
		const target = targetWord.text.startsWith("-")
			? undefined
			: staticValue(targetWord.text, variablesBefore(line, command.span.start));
		if (target === undefined) {
			return {
				unresolvable: true,
				reason: `cd target ${targetWord.text} is not statically resolvable`,
			};
		}
		dir = isAbsolute(target) ? target : resolve(dir, target);
	}
	return { dir };
}
