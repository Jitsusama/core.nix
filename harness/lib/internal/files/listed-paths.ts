/**
 * The paths of a folder's files of one ending, each made once, and
 * what a listing of them reads as.
 *
 * A folder read as asked (folder-mirror.ts) is listed whenever a file
 * came or went, which a busy folder's does every minute, and a path
 * was joined for each name at each listing, twice. Joining writes a
 * path out several times over: on a cloud room of 505 presences on 18
 * December it was 1.2 MB of the 19 MB a resting pi allocated a minute,
 * and the paths, held while the listing's reads were awaited, were
 * moved to where only a collection of the whole heap finds them. Kept
 * by name, a path is joined when its file is first listed, and a
 * listing of the same files makes one list and no path. What a
 * listing reads as is one map, and the set of its paths that said
 * which kept file is listed no longer (63 KB a look left where only a
 * collection of the whole heap finds it) is made only once one is.
 */

import { join } from "node:path";

/**
 * How many more names than a listing holds are kept before those gone
 * are let go: a folder's files come and go, and a path is kept only
 * for one that may be listed again.
 */
const GONE_KEPT = 2;

/**
 * A lister of the paths of the files in `dir` ending in `suffix`,
 * among a listing's `names` and in their order. A path is joined once
 * and answered as the very string it was while its file stays listed.
 */
export function listedPaths(
	dir: string,
	suffix: string,
): (names: readonly string[]) => string[] {
	const pathOf = new Map<string, string>();
	return (names) => {
		const paths: string[] = [];
		for (const name of names) {
			if (!name.endsWith(suffix)) continue;
			let path = pathOf.get(name);
			if (path === undefined) {
				path = join(dir, name);
				pathOf.set(name, path);
			}
			paths.push(path);
		}
		// Mostly names gone: all let go, and joined again as they are listed.
		if (pathOf.size > GONE_KEPT * Math.max(paths.length, 1)) pathOf.clear();
		return paths;
	};
}

/**
 * A listing's files by path: each of `paths` as `values` says at its
 * place. Whatever `kept` holds of a path the listing does not name is
 * let go, which it is asked for only where `kept` holds more than the
 * listing's own: a file gone since is never stat'd again to say so.
 */
export function listedFiles<T>(
	paths: readonly string[],
	values: readonly (T | undefined)[],
	kept: Map<string, unknown>,
): Map<string, T | undefined> {
	const files = new Map<string, T | undefined>();
	let held = 0;
	// By its place, which makes no pair for each path as `entries` does.
	for (let at = 0; at < paths.length; at++) {
		const path = paths[at];
		if (path === undefined) continue;
		files.set(path, values[at]);
		if (kept.has(path)) held += 1;
	}
	if (kept.size > held) {
		for (const path of kept.keys()) if (!files.has(path)) kept.delete(path);
	}
	return files;
}
