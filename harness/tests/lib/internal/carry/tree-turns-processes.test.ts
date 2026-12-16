/**
 * A machine's turns to make a tree, taken by processes that are each
 * their own, as arrivals are: no two take one turn, so no more trees
 * are made at once than the machine's count, whichever process asks.
 *
 * Inside one process a turn is taken between two awaits, so nothing
 * there can show that the taking itself lets only one through. Here
 * three processes each bring three trees through the same folder of
 * two turns, and each writes a line as a tree begins and as it ends.
 */

import { execFile } from "node:child_process";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { promisify } from "node:util";
import { afterEach, describe, expect, it } from "vitest";
import { folder, removeAll } from "./support/machines.ts";

const run = promisify(execFile);

const made: string[] = [];
afterEach(() => removeAll(made));

/** The module under test, as a process of its own imports it. */
const TURNS = pathToFileURL(
	join(
		import.meta.dirname,
		"..",
		"..",
		"..",
		"..",
		"lib",
		"internal",
		"carry",
		"tree-turns.ts",
	),
).href;

/**
 * A program that brings three trees, each a tenth of a second, through
 * the turns in the folder it is given, two at once at most, and
 * appends a line to the file it is given as each begins and ends.
 */
const ARRIVAL = `
import { appendFileSync } from "node:fs";
import { treeTurns } from ${JSON.stringify(TURNS)};
const [turns, lines, name] = process.argv.slice(2);
const turn = treeTurns({
	folder: turns,
	most: 2,
	clock: {
		now: () => Date.now(),
		sleep: (ms) => new Promise((done) => setTimeout(done, ms)),
	},
	say: () => {},
});
await Promise.all(
	[0, 1, 2].map((tree) =>
		turn(async () => {
			appendFileSync(lines, \`begins \${name}\${tree}\\n\`);
			// Held a tenth of a second, so the three processes' trees overlap.
			await new Promise((done) => setTimeout(done, 100));
			appendFileSync(lines, \`ends \${name}\${tree}\\n\`);
		}),
	),
);
`;

describe("a machine's turns, taken by processes of their own", () => {
	it("let no more trees be made at once than the machine's count", async () => {
		const dir = folder(made, "arrivals");
		const program = join(dir, "arrival.ts");
		const turns = join(dir, "turns");
		const lines = join(dir, "lines");
		writeFileSync(program, ARRIVAL);
		writeFileSync(lines, "");

		await Promise.all(
			["a", "b", "c"].map((name) =>
				run(process.execPath, [
					"--disable-warning=MODULE_TYPELESS_PACKAGE_JSON",
					program,
					turns,
					lines,
					name,
				]),
			),
		);

		// An append is whole, so the file's order is the order they happened in.
		const said = readFileSync(lines, "utf8").trim().split("\n");
		let making = 0;
		let most = 0;
		for (const line of said) {
			making += line.startsWith("begins ") ? 1 : -1;
			most = Math.max(most, making);
		}
		expect(said.filter((line) => line.startsWith("begins "))).toHaveLength(9);
		expect(making, "each that began ended").toBe(0);
		expect(most, "the most made at once").toBe(2);
		expect(readdirSync(turns), "and every turn was given back").toEqual([]);
	}, 60_000);
});
