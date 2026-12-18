/**
 * The few lines every caller of pi-carry names turn node's compile
 * cache on before the program loads, and load little before that.
 *
 * Whatever loads ahead of the cache is compiled afresh on every start,
 * so an import added to those lines, or to what they reach, puts back
 * the time the cache saves, and one of the program itself puts all of
 * it back with every test still passing. This file is read here by its
 * path, which `vitest --changed` chooses for no edit, so it lies with
 * the rules that run on every check.
 */

import { existsSync, readFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { expect, it } from "vitest";

const ROOT = join(import.meta.dirname, "..", "..", "..");
const SHIM = join(ROOT, "scripts", "pi-carry.ts");

/** Each import a file makes as it loads, a type's own left out. */
const STATIC =
	/(?:^|\n)\s*(?:import|export)(\s+type)?\b[^;]*?\bfrom\s*["']([^"']+)["']/g;
const BARE = /(?:^|\n)\s*import\s*["']([^"']+)["']/g;

/** The specifiers `source` loads before its first line runs. */
function loadedFirst(source: string): string[] {
	return [
		...[...source.matchAll(STATIC)]
			.filter(([, typeOnly]) => typeOnly === undefined)
			.map(([, , specifier]) => specifier ?? ""),
		...[...source.matchAll(BARE)].map(([, specifier]) => specifier ?? ""),
	];
}

/** Every file of the package `file` loads before its first line runs. */
function reachedFirst(file: string): string[] {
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

it("pi-carry loads its program only after the cache is on", () => {
	const shim = readFileSync(SHIM, "utf8");
	// The line whole: the words it was asked say which starts keep none,
	// and node's own switch is what turns the cache on
	// (tests/scripts/pi-carry-kept-compiled.process.test.ts starts the
	// program through the same call, with the folder given).
	const on = shim.indexOf(
		"\nkeepCompiled(process.argv.slice(2), { enable: enableCompileCache });\n",
	);
	const loads = shim.indexOf('await import("./pi-carry-run.ts")');

	expect(on).toBeGreaterThan(-1);
	expect(loads).toBeGreaterThan(on);
});

it("pi-carry imports only node's own switch and where the cache is kept", () => {
	expect(loadedFirst(readFileSync(SHIM, "utf8"))).toEqual([
		"node:module",
		"../lib/internal/carry/compiled-kept.ts",
	]);
});

it("pi-carry loads four of the package's files before the cache is on", () => {
	// One more here is one more compiled afresh at every start: weigh it
	// against the half second the cache saves before adding its name.
	expect(reachedFirst(SHIM)).toEqual([
		"lib/internal/carry/compiled-kept.ts",
		"lib/internal/fence/compile-cache-place.ts",
		"lib/internal/machine/realm.ts",
		"lib/internal/paths.ts",
	]);
});
