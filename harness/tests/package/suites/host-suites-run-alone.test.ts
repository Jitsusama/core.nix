/**
 * Every whole-host suite is named in vitest's process lane.
 *
 * Each file in tests/host/end-to-end starts a host, or a plain pi in a
 * terminal, which spawns node from node, so it runs one file at a time in the process lane, the one
 * `pnpm test:host` runs. The lane names its files one by one, in its
 * list or each by its own name, `*.process.test.ts`, and a file
 * left out falls into the unit lane, where no host's pi is found: its
 * cases skip themselves, and the run reads as green though none of them
 * ran. E29 and E30 sat out that way.
 */

import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { expect, it } from "vitest";

const ROOT = join(import.meta.dirname, "..", "..", "..");
const SUITES = "tests/host/end-to-end";

/** The line of the config that takes a suite naming itself into the lane. */
const BY_NAME =
	'const SELF_NAMED_PROCESS_TESTS = "tests/**/*.process.test.ts";';

/**
 * Each suite under `dir` that the config text doesn't name, and that
 * doesn't name itself where that text takes such a name.
 */
function unnamed(config: string, dir: string, files: string[]): string[] {
	const byName = config.split("\n").includes(BY_NAME);
	return files
		.filter((file) => file.endsWith(".test.ts"))
		.filter((file) => !(byName && file.endsWith(".process.test.ts")))
		.map((file) => `${dir}/${file}`)
		.filter((path) => !config.includes(`"${path}"`));
}

it("names every whole-host suite in the process lane", () => {
	const config = readFileSync(join(ROOT, "vitest.config.ts"), "utf8");
	const files = readdirSync(join(ROOT, SUITES));
	expect(unnamed(config, SUITES, files)).toEqual([]);
});

it("tells a named suite from one left out", () => {
	const config = '\t"tests/host/end-to-end/a.test.ts",\n';
	expect(
		unnamed(config, SUITES, ["a.test.ts", "b.test.ts", "README.md"]),
	).toEqual(["tests/host/end-to-end/b.test.ts"]);
});

it("counts a suite that names itself where the config takes the name", () => {
	const files = ["a.process.test.ts", "b.test.ts"];
	expect(unnamed(`\n${BY_NAME}\n`, SUITES, files)).toEqual([
		"tests/host/end-to-end/b.test.ts",
	]);
	expect(unnamed(`\n// ${BY_NAME}\n`, SUITES, files)).toHaveLength(2);
});
