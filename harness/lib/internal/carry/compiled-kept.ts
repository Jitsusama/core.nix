/**
 * Where pi-carry keeps what node compiled of it between its starts,
 * so a start after the first reads its modules back as compiled code.
 *
 * A launcher, a room's pi and mycelium each start pi-carry as a node
 * of its own, and node compiled its modules afresh each time. On
 * 18 December a start that answers a launcher's one question took
 * 1.02 to 1.07 s on node 24, and a session landing on a machine waits
 * on one such start before its pi begins. With the cache on, the same
 * start took 0.48 to 0.50 s.
 *
 * It is kept only in the folder every pi's node compiles into in the
 * login's runtime folder (fence/compile-cache-place.ts): private to
 * this account at each level, and emptied in a fenced command's root,
 * so nothing a fence runs can plant code a start outside it reads
 * back. Never in pi's state, which that module falls back to: pi-carry
 * is started by more than one account on a machine, as a session's and
 * its node's, and a state folder is found by a variable its starter
 * sets. Where the runtime folder can't be had, as on a Mac, a start
 * compiles afresh as it always did.
 *
 * Three starts keep none. One whose starter already names node a
 * place (`NODE_COMPILE_CACHE`) uses that. `reads` and `packs` run
 * inside a session's fence (start-fenced.ts), where the runtime folder
 * is an empty one of the fence's own: a cache written there costs its
 * writing and is read by nothing. And a start that can't have or use
 * the folder goes on without, saying nothing: its caller reads what it
 * says, and the cache changes nothing it does.
 *
 * Any other form a session's own command starts inside a fence does
 * write one there, about a tenth of a second that nothing reads back:
 * a fence takes its mark off a command before it runs, so no start is
 * told it is inside one. And the first start after a boot, or after a
 * harness is laid, finds the folder empty and pays that tenth too:
 * node writes what it compiled as the process ends, after an arrival's
 * stopwatch has stopped, so a line says it in neither `loaded` nor a
 * step, and `mycelium moves` counts it in the time pi took to answer.
 *
 * What it writes, about 3 MB for each harness laid, lies beside what
 * every pi's node writes there, and is swept with it by the pass a
 * session starts as a run of its ends (fence/compile-cache-sweep.ts).
 */

import {
	COMPILE_CACHE_VARIABLE,
	loginRuntimeFolder,
	runtimeCompileFolderOf,
} from "../fence/compile-cache-place.ts";

/** Finds the folder a start may keep its compiled code in, by its environment. */
type FolderOf = (env: NodeJS.ProcessEnv) => string | undefined;

/** The forms a carry runs inside a session's fence. */
const FENCED_FORMS: readonly string[] = ["reads", "packs"];

/**
 * Every pi's node's folder in the runtime folder `env` names, where it
 * is the login's own, `login`, and can be had private; and no other,
 * pi's state least of all.
 */
export function runtimeFolder(
	env: NodeJS.ProcessEnv = process.env,
	platform: NodeJS.Platform = process.platform,
	login: string | null = loginRuntimeFolder(platform) ?? null,
): string | undefined {
	return runtimeCompileFolderOf("node", env, platform, login);
}

/**
 * The folder a start of pi-carry asked `words` keeps its compiled code
 * in, or nothing where it keeps none of its own: its starter named
 * node a place, it runs inside a fence, or `folder`, asked of `env`,
 * finds none.
 */
export function compiledKeptIn(
	words: readonly string[],
	env: NodeJS.ProcessEnv = process.env,
	folder: FolderOf = runtimeFolder,
): string | undefined {
	if (env[COMPILE_CACHE_VARIABLE] !== undefined) return undefined;
	if (FENCED_FORMS.includes(words[0] ?? "")) return undefined;
	return folder(env);
}

/** What {@link keepCompiled} works through; the process's own unless given. */
export interface KeepsThrough {
	/** Turns node's compile cache on in a folder. */
	readonly enable: (folder: string) => unknown;
	readonly env?: NodeJS.ProcessEnv;
	readonly folder?: FolderOf;
}

/**
 * Turns node's compile cache on for a start of pi-carry asked `words`,
 * where {@link compiledKeptIn} names a folder. Whatever fails, the
 * start goes on as it would have without.
 */
export function keepCompiled(
	words: readonly string[],
	{ enable, env, folder }: KeepsThrough,
): void {
	try {
		const kept = compiledKeptIn(words, env, folder);
		if (kept !== undefined) enable(kept);
	} catch {
		// Uncached is how it always ran: nothing is said, since its
		// caller reads its output.
	}
}
