/**
 * Whether node was started on a file, rather than loading it for
 * another: what a file that is both a program and a module asks before
 * it runs.
 *
 * Node names a file it loads by where it really lies, and what it was
 * started on by the path it was given. Every program of this package
 * is given its path through the link to the version in use, so the two
 * compared as given never agree there: a hook started so ran nothing
 * and ended 0, which passed a push over its repository's own hooks.
 *
 * Node's own word (`import.meta.main`) is taken where it has one, as
 * every node this package asks for has, and as pi's loader gives a
 * module it loads. On a node older than that word the path given is
 * followed to where it lies and compared there, rather than read as
 * never started: for a hook that reading is the fault itself, a push
 * passed over in silence.
 *
 * Plain `.mjs` because node runs its callers directly, from where
 * consumers install this package, and won't strip types there.
 */

import { realpathSync } from "node:fs";
import { pathToFileURL } from "node:url";

/**
 * Whether node was started on the module whose `import.meta` is
 * `meta`, given the path it was started on (`process.argv[1]`).
 *
 * @param {{ readonly url: string, readonly main?: unknown }} meta
 * @param {string | undefined} started
 * @returns {boolean}
 */
export function startedHere(meta, started) {
	if (typeof meta.main === "boolean") return meta.main;
	if (!started) return false;
	try {
		return meta.url === pathToFileURL(realpathSync(started)).href;
	} catch {
		// Started on nothing that is a file: not on this one.
		return false;
	}
}
