/**
 * What ships holds what a machine's root writer looks for in it.
 *
 * A machine that lays the harness for its accounts has a root writer
 * take a new one only where it finds three fence extensions and, in
 * three files, a variable's binding on a line of its own beside a
 * read of it as `env[BINDING]`. It runs none of the code, so it finds
 * them as text. A harness that reads one another way, however
 * rightly, is refused and laid on no such machine; this is the check
 * that says so here.
 */

import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { expect, it } from "vitest";

const ROOT = join(import.meta.dirname, "..", "..", "..");

/** Each variable the writer looks for, and the file it looks in. */
const READS = [
	{
		file: "lib/internal/pineapple/stops.ts",
		binding: "STOPS_FOLDER_VARIABLE",
		variable: "PINEAPPLE_STOPS_DIR",
	},
	{
		file: "lib/internal/carry/went.ts",
		binding: "OPEN_HERE_ENV",
		variable: "PI_CARRIED_OPEN_HERE",
	},
	{
		file: "lib/internal/reload/sprout-tree.ts",
		binding: "CUT_TAKES_MOVED_ENV",
		variable: "PI_ROOM_CUT_TAKES_MOVED",
	},
];

/** The extensions that fence a seat, which the writer wants present. */
const FENCES = [
	"sandbox-file-interceptor",
	"shell-workflow",
	"secret-scrub-interceptor",
];

it("binds each variable on a line of its own and reads it by that name", () => {
	const missing = READS.flatMap(({ file, binding, variable }) => {
		const text = `\n${readFileSync(join(ROOT, file), "utf8")}\n`;
		const bound = `export const ${binding} = "${variable}";`;
		const read = `env[${binding}]`;
		return [
			...(text.includes(`\n${bound}\n`) ? [] : [`${file}: ${bound}`]),
			...(text.includes(read) ? [] : [`${file}: ${read}`]),
		];
	});
	expect(missing).toEqual([]);
});

it("ships each fence extension's index.ts", () => {
	const missing = FENCES.map((name) =>
		join("extensions", name, "index.ts"),
	).filter((path) => !existsSync(join(ROOT, path)));
	expect(missing).toEqual([]);
});
