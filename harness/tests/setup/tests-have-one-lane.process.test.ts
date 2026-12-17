// What a test's own file name does, end to end: vitest itself is asked
// which lane it gives each test file on this repo's own config. A file
// named `*.process.test.ts` is in the process lane and out of the unit
// lane, as this one is, named in no list; and every test file has one
// lane. It runs vitest itself, so it names itself for the process lane.
import { execFile } from "node:child_process";
import { readdirSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";
import { describe, expect, it } from "vitest";
import { isRecord } from "../../lib/internal/record.ts";

const run = promisify(execFile);
const ROOT = resolve(fileURLToPath(new URL("../..", import.meta.url)));
const VITEST = join(ROOT, "node_modules", ".bin", "vitest");
/** This file, as a path under the package's top. */
const SELF = relative(ROOT, fileURLToPath(import.meta.url));
/** The folder whose tests the browser lane runs, by a config of its own. */
const BROWSER = "tests/core/browser/";
/**
 * How long vitest may take to list the files of both lanes, about a
 * second alone, before it is killed, so a starved run says so.
 */
const LIST_MS = 60_000;
/** The most the listing may print: a line for each test file. */
const LIST_BYTES = 16 * 1024 * 1024;

/**
 * The lanes vitest gives each test file of the config, by the file's
 * path under the package's top: one name for each lane that takes it.
 */
async function lanes(): Promise<Map<string, string[]>> {
	// The vitest running this test says so in its environment; the one
	// it starts reads the config afresh.
	const env = Object.fromEntries(
		Object.entries(process.env).filter(
			([name]) => !(name.startsWith("VITEST") || name.startsWith("VITE_")),
		),
	);
	const { stdout } = await run(VITEST, ["list", "--filesOnly", "--json"], {
		cwd: ROOT,
		env,
		timeout: LIST_MS,
		killSignal: "SIGKILL",
		maxBuffer: LIST_BYTES,
	});
	const listed: unknown = JSON.parse(stdout);
	const read = new Map<string, string[]>();
	for (const one of Array.isArray(listed) ? listed : []) {
		if (!isRecord(one) || typeof one.file !== "string") continue;
		const path = relative(ROOT, one.file);
		read.set(path, [...(read.get(path) ?? []), String(one.projectName)]);
	}
	return read;
}

/** Every test file under the package's tests but the browser lane's. */
function testFiles(): string[] {
	return readdirSync(join(ROOT, "tests"), {
		recursive: true,
		withFileTypes: true,
	})
		.filter((entry) => entry.isFile() && entry.name.endsWith(".test.ts"))
		.map((entry) => relative(ROOT, join(entry.parentPath, entry.name)))
		.filter((path) => !path.startsWith(BROWSER));
}

describe("the lane vitest gives a test file", () => {
	it(
		"is the process lane alone for a file named *.process.test.ts, in no list",
		async () => {
			expect((await lanes()).get(SELF)).toEqual(["process"]);
		},
		LIST_MS + 10_000,
	);

	it(
		"is one lane for every test file, and neither for the browser lane's",
		async () => {
			const read = await lanes();
			const files = testFiles();

			expect(files.length).toBeGreaterThan(1000);
			expect(files.filter((path) => read.get(path)?.length !== 1)).toEqual([]);
			expect([...read.keys()].filter((path) => !files.includes(path))).toEqual(
				[],
			);
		},
		LIST_MS + 10_000,
	);
});
