/**
 * Runs one pass over each cache of compiled code this machine's pis
 * share, with no pi session: the one pi's loader keeps in the
 * temporary folder, where what nothing read or wrote for a week goes
 * and the least lately used past 2 GiB
 * (`lib/internal/fence/temp-code-aging.ts`), and the one node keeps in
 * the login's runtime folder, which is memory, where what nothing read
 * or wrote for a day goes, a version's folder left with nothing, and
 * the least lately used past an eighth of that memory or 2 GiB
 * (`lib/internal/fence/compile-cache-sweep.ts`). A session starts it
 * as a run of its ends, where a pass is due
 * (`extensions/shell-workflow/compiled-code.ts`), and it may be run by
 * hand. Node runs it as it stands, stripping the types:
 *
 *   node scripts/age-compiled-code.ts
 *
 * It takes no argument: the folders are this machine's own, `/tmp/jiti`
 * and on a Mac the account's temporary folder's too, and on Linux
 * `pi-compile/node` in the login's runtime folder, so a folder named by
 * mistake is never walked. It prints one line for each, saying the
 * files and bytes it removed and left, or why it removed nothing: a
 * pass began there within the hour, another is at work, or no folder
 * stands. It ends 0 either way, and runs at the lowest priority the
 * system gives it.
 */

import { constants, setPriority } from "node:os";
import {
	type CompiledCache,
	compiledCaches,
} from "../lib/internal/fence/compiled-code.ts";
import { leastUsedLine } from "../lib/internal/files/least-used.ts";

/**
 * Run a pass over each of `caches`, giving `say` a line for each;
 * the code to exit with.
 */
export async function agePasses(
	caches: readonly Pick<CompiledCache, "folder" | "aged">[],
	say: (line: string) => void,
): Promise<number> {
	for (const cache of caches) {
		say(leastUsedLine(cache.folder, await cache.aged()));
	}
	return 0;
}

if (import.meta.main) {
	try {
		setPriority(constants.priority.PRIORITY_LOW);
	} catch {
		// A system that won't lower it runs the pass as it stands.
	}
	process.exitCode = await agePasses(compiledCaches(), (line) =>
		console.log(line),
	);
}
