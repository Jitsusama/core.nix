/**
 * What the rest of a lent check leaves to test:host, for
 * scripts/lent-check-run.sh: the folders of tests `pnpm test:host`
 * names in package.json, each as the glob that leaves its files out of
 * a vitest run.
 *
 *   node scripts/lent-check-left.ts
 *
 * It prints a glob a line, read from the package.json in the working
 * folder, and nothing where the script names no folder of tests.
 *
 * A room's gate runs test:host beside the rest of the check
 * (scripts/gate-lanes.sh). Until 18 December 2026 the rest ran the
 * process files a change reaches, the host's whole suites among them
 * wherever the gate named a runtime, while test:host ran those same
 * suites beside it: one gate's rest took 1,904 s so, for 652 s of
 * test:host. The folders are read from the one place test:host itself
 * names them, so no second list can leave out a file that test:host
 * doesn't take.
 *
 * vitest takes a file for test:host where its path holds one of the
 * words, and leaves one out by a glob of the whole folder under that
 * word, so a file can be run by both and never by neither
 * (tests/package/suites/test-host-takes-what-the-rest-leaves.test.ts).
 */

import { readFileSync } from "node:fs";
import { isRecord } from "../lib/internal/record.ts";

/** The script whose words name the folders. */
const SCRIPT = "test:host";

/** What a word of the script that names a folder of tests opens with. */
const TESTS = "tests/";

/**
 * The folders of tests the `test:host` script of a package.json's text
 * names: each word of it that opens with `tests/`. None where the text
 * holds no such script.
 */
export function hostTestFolders(packageJson: string): string[] {
	const read: unknown = JSON.parse(packageJson);
	const scripts = isRecord(read) ? read.scripts : undefined;
	const script = isRecord(scripts) ? scripts[SCRIPT] : undefined;
	if (typeof script !== "string") return [];
	return script.split(/\s+/).filter((word) => word.startsWith(TESTS));
}

/** The glob that leaves every file under `folder` out of a vitest run. */
export function leftGlob(folder: string): string {
	return `${folder.replace(/\/+$/, "")}/**`;
}

if (import.meta.main) {
	const folders = hostTestFolders(readFileSync("package.json", "utf8"));
	for (const folder of folders) process.stdout.write(`${leftGlob(folder)}\n`);
}
