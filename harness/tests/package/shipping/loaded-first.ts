/**
 * What a file of the package loads before its first line runs, read
 * from its text: for the rules that hold a start to few files
 * (pi-carry-loads-little-uncached.test.ts, a-hand-loads-little.test.ts,
 * begins-loads-little.test.ts).
 *
 * An import that names only types still counts unless the whole
 * statement is `import type`: node takes the types out and loads the
 * file all the same.
 */

import { existsSync, readFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { expect } from "vitest";

/** The package's own folder. */
export const ROOT = join(import.meta.dirname, "..", "..", "..");

/** Each import a file makes as it loads, a type's own left out. */
const STATIC =
	/(?:^|\n)\s*(?:import|export)(\s+type)?\b[^;]*?\bfrom\s*["']([^"']+)["']/g;
const BARE = /(?:^|\n)\s*import\s*["']([^"']+)["']/g;

/** The specifiers `source` loads before its first line runs. */
export function loadedFirst(source: string): string[] {
	return [
		...[...source.matchAll(STATIC)]
			.filter(([, typeOnly]) => typeOnly === undefined)
			.map(([, , specifier]) => specifier ?? ""),
		...[...source.matchAll(BARE)].map(([, specifier]) => specifier ?? ""),
	];
}

/** Every file of the package `file` loads before its first line runs. */
export function reachedFirst(file: string): string[] {
	const reached = new Set<string>();
	const todo = [file];
	for (let at = todo.pop(); at !== undefined; at = todo.pop()) {
		for (const specifier of loadedFirst(readFileSync(at, "utf8"))) {
			if (!specifier.startsWith(".")) continue;
			const next = resolve(dirname(at), specifier);
			expect(existsSync(next), `${specifier} from ${at}`).toBe(true);
			if (reached.has(next)) continue;
			reached.add(next);
			todo.push(next);
		}
	}
	return [...reached].map((path) => relative(ROOT, path)).sort();
}
