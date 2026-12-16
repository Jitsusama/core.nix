/**
 * What the tests of the firings count share: a scratch folder made
 * afresh for each test and removed after it, to stand for the
 * machine's state, and the lines of the file kept in one.
 */

import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach } from "vitest";
import { firingsFile } from "../../lib/internal/firings/kept.ts";

/**
 * A scratch folder for each test of the file or `describe` this is
 * called in, its name opening with `prefix`. Answers how to ask for
 * the one the running test has.
 */
export function scratchFolder(prefix: string): () => string {
	let root = "";
	beforeEach(() => {
		root = mkdtempSync(join(tmpdir(), prefix));
	});
	afterEach(() => {
		rmSync(root, { recursive: true, force: true });
	});
	return () => root;
}

/** The firings file in `folder`, a holding a line; none where it isn't. */
export function keptIn(folder: string): Record<string, unknown>[] {
	let text = "";
	try {
		text = readFileSync(firingsFile(folder), "utf8");
	} catch {
		// Nothing has been kept yet.
	}
	return text
		.split("\n")
		.filter((line) => line !== "")
		.map((line) => JSON.parse(line));
}
