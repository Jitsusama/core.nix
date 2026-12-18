/**
 * Runs one pass over the compiled code pis share in the temporary
 * folder, with no pi session: what nothing read or wrote for a week
 * goes, and the least lately used past 2 GiB, on the terms
 * `lib/internal/fence/temp-code-aging.ts` says. A session starts it as
 * a run of its ends, where a pass is due
 * (`extensions/shell-workflow/temp-code.ts`), and it may be run by
 * hand. Node runs it as it stands, stripping the types:
 *
 *   node scripts/age-temp-code.ts
 *
 * It takes no argument: the folders are this machine's own, `/tmp/jiti`
 * and on a Mac the account's temporary folder's too, so a folder named
 * by mistake is never walked. It prints one line for each, saying the
 * files and bytes it removed and left, or why it removed nothing: a
 * pass began there within the hour, another is at work, or no folder
 * stands. It ends 0 either way, and runs at the lowest priority the
 * system gives it.
 */

import { constants, setPriority } from "node:os";
import { tempJitiCaches } from "../lib/internal/fence/fence-temp-caches.ts";
import {
	ageTempCode,
	tempCodeLine,
} from "../lib/internal/fence/temp-code-aging.ts";

/**
 * Run a pass over each of `folders`, giving `say` a line for each;
 * the code to exit with.
 */
export async function agePasses(
	folders: readonly string[],
	say: (line: string) => void,
): Promise<number> {
	for (const folder of folders) {
		say(tempCodeLine(folder, await ageTempCode(folder)));
	}
	return 0;
}

if (import.meta.main) {
	try {
		setPriority(constants.priority.PRIORITY_LOW);
	} catch {
		// A system that won't lower it runs the pass as it stands.
	}
	process.exitCode = await agePasses(tempJitiCaches(), (line) =>
		console.log(line),
	);
}
