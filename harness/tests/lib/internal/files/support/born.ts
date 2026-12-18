/**
 * When a file was made, as a test says it in place of its disk: a
 * file system may say none, or say a file's ctime for it, and no test
 * can make an inode come round again. A test file puts these over
 * `node:fs` and `node:fs/promises`, then sets `born.at`.
 */

/** The birth every stat says while it is set; the disk's own while it is not. */
export const born: { at?: number } = {};

/** How many stats went off the thread, for a test of where a reader takes its own. */
export const stats = { off: 0 };

/** A stat's answer, saying the birth a test set. */
function said<S extends { birthtimeMs: number }>(seen: S): S {
	if (born.at !== undefined) seen.birthtimeMs = born.at;
	return seen;
}

/** `node:fs` with its stat on the thread saying the birth a test set. */
export function onThread(
	real: typeof import("node:fs"),
): typeof import("node:fs") {
	const statSync = (path: string) => said(real.statSync(path));
	return { ...real, statSync: statSync as typeof real.statSync };
}

/** `node:fs/promises` with its stat saying the birth a test set. */
export function offThread(
	real: typeof import("node:fs/promises"),
): typeof import("node:fs/promises") {
	const stat = async (path: string) => {
		stats.off += 1;
		return said(await real.stat(path));
	};
	return { ...real, stat: stat as typeof real.stat };
}
