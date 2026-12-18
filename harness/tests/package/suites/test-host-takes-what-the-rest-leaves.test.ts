/**
 * Every process file the rest of a gate's check leaves to test:host
 * is one test:host's own run takes.
 *
 * A room's gate runs test:host beside the rest of a head's check, and
 * the rest then leaves out the folders `pnpm test:host` names
 * (scripts/lent-check-left.ts, for scripts/lent-check-run.sh), so the
 * host's whole suites run once and not twice at a time. A file left
 * out that test:host doesn't take would be run by neither, and a gate
 * would pass a change that breaks it.
 *
 * These cases read the two as vitest does. test:host takes a file of
 * the process lane where its path holds one of the script's words, and
 * a run leaves a file out where a glob matches its path. So they hold
 * that no file of that lane is matched by a glob without holding the
 * word the glob was made from, and that the script asks vitest for
 * the process lane, its reporters and those folders and nothing more:
 * any other word, a name pattern, a shard or a folder to look in,
 * could narrow what test:host takes under a folder the rest has left
 * whole.
 */

import { readdirSync, readFileSync } from "node:fs";
import { join, matchesGlob } from "node:path";
import { describe, expect, it } from "vitest";
import { isRecord } from "../../../lib/internal/record.ts";
import { hostTestFolders, leftGlob } from "../../../scripts/lent-check-left.ts";
import "../../../scripts/lent-check-run.sh";

const ROOT = join(import.meta.dirname, "..", "..", "..");

/** The words of the `test:host` script in a package.json's text. */
function hostScript(packageJson: string): string[] {
	const read: unknown = JSON.parse(packageJson);
	const scripts = isRecord(read) ? read.scripts : undefined;
	const script = isRecord(scripts) ? scripts["test:host"] : undefined;
	return typeof script === "string" ? script.split(/\s+/) : [];
}

/**
 * What a test:host of `words` asks of vitest beside its reporters and
 * its folders of tests: every other word past `vitest`, in order.
 */
function asks(words: readonly string[]): string[] {
	return words
		.slice(words.indexOf("vitest") + 1)
		.filter(
			(word) => !(word.startsWith("--reporter=") || word.startsWith("tests/")),
		);
}

/**
 * Each of `files` that a run given `globs` leaves out and that a
 * test:host of `words` wouldn't take.
 */
function runByNeither(
	globs: readonly string[],
	words: readonly string[],
	files: readonly string[],
): string[] {
	return files.filter(
		(file) =>
			globs.some((glob) => matchesGlob(file, glob)) &&
			!words.some((word) => file.includes(word)),
	);
}

/** Every test file under `folder` of the package, from its root. */
function testFiles(folder: string): string[] {
	return readdirSync(join(ROOT, folder), { recursive: true })
		.map((file) => `${folder}/${String(file)}`)
		.filter((file) => file.endsWith(".test.ts"));
}

describe("what the rest of a gate's check leaves to test:host", () => {
	const packageJson = readFileSync(join(ROOT, "package.json"), "utf8");

	it("is read from folders the test:host script names", () => {
		const folders = hostTestFolders(packageJson);

		expect(
			folders.length,
			"test:host names no folder of tests",
		).toBeGreaterThan(0);
		expect(
			folders.filter((folder) => testFiles(folder).length === 0),
			"a folder test:host names holds no test",
		).toEqual([]);
	});

	it("is taken by a test:host that asks vitest for the process lane whole and nothing more", () => {
		expect(
			asks(hostScript(packageJson)),
			"test:host asks vitest for more than the process lane, its reporters and folders of tests",
		).toEqual(["run", "--project", "process"]);
	});

	it("tells each word of a test:host that could narrow what it takes", () => {
		const narrowed =
			"A=1 vitest run --project process --reporter=default --shard=1/2 tests/host/soak -t woken --dir tests/host";

		expect(asks(narrowed.split(" "))).toEqual([
			"run",
			"--project",
			"process",
			"--shard=1/2",
			"-t",
			"woken",
			"--dir",
		]);
	});

	it("holds no file of the package's tests that test:host wouldn't take", () => {
		const folders = hostTestFolders(packageJson);

		expect(
			runByNeither(folders.map(leftGlob), folders, testFiles("tests")),
		).toEqual([]);
	});

	it("tells a file a glob leaves out that test:host's words don't take", () => {
		const files = [
			"tests/host/soak/a.test.ts",
			"tests/host/service/b.test.ts",
			"tests/lib/c.test.ts",
		];

		expect(runByNeither(["tests/host/**"], ["tests/host/soak"], files)).toEqual(
			["tests/host/service/b.test.ts"],
		);
		expect(
			runByNeither(["tests/host/soak/**"], ["tests/host/soak"], files),
		).toEqual([]);
	});

	it("reads no folder from a script that names none, or from no script", () => {
		const script = JSON.stringify({
			scripts: { "test:host": "vitest run --project process lib/x" },
		});

		expect(hostTestFolders(script)).toEqual([]);
		expect(hostTestFolders("{}")).toEqual([]);
	});

	it("makes a glob of a folder that leaves out its files alone", () => {
		const glob = leftGlob("tests/host/soak");

		expect(
			["tests/host/soak/deep/a.test.ts", "tests/host/soaked/a.test.ts"].filter(
				(file) => matchesGlob(file, glob),
			),
		).toEqual(["tests/host/soak/deep/a.test.ts"]);
		expect(leftGlob("tests/host/whole/")).toBe("tests/host/whole/**");
	});
});
