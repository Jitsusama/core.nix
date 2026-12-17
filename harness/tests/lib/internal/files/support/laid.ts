/**
 * The two things that move a kept file's stamp, for the tests of what
 * a reader keeps through each: a new file laid whole in its place, as
 * a writer that renames lays one, and its time moved alone, as a node
 * moves a presence's to vouch for a far session.
 */
import { renameSync, utimesSync, writeFileSync } from "node:fs";

/** Lays a new file of these words at `path`: a temporary name, renamed in. */
export function lay(path: string, words: string): void {
	writeFileSync(`${path}.tmp`, words);
	renameSync(`${path}.tmp`, path);
}

/** Moves the time of the file at `path` alone, to that minute of an hour. */
export function touch(path: string, minute: number): void {
	const when = new Date(Date.UTC(2026, 11, 17, 10, minute));
	utimesSync(path, when, when);
}
