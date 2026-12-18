/**
 * pi-carry started for real with node's compile cache on: the start
 * writes what node compiled of the program where it was told to keep
 * it, the next start reads that back and says what the first did, and
 * both say what a start that keeps none says. And a start that runs
 * inside a fence writes nothing. Every other test starts it where it
 * keeps none.
 */

import { execFile } from "node:child_process";
import { existsSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { promisify } from "node:util";
import { afterEach, describe, expect, it } from "vitest";
import { folder, removeAll } from "../lib/internal/carry/support/machines.ts";
import { machineIn, piCarrySaid } from "./support/carry-machines.ts";

const run = promisify(execFile);

/** The script but for where it keeps its compiled code (its head says). */
const KEPT_IN = join(import.meta.dirname, "fixtures", "pi-carry-kept-in.mts");

/**
 * Has node say, on what the start prints its errors to, each module
 * whose kept code it took: the one word it gives of a cache being
 * read back and not only written, and node's own to change.
 */
const SAYS_WHAT_IT_TOOK = { NODE_DEBUG_NATIVE: "COMPILE_CACHE" };

/** A line of node's for a module whose kept code it took, by its path. */
const TOOK = /^\[compile cache\] .* (\S+) was accepted/gm;

/**
 * Three starts of the program, the first compiling every module of it
 * afresh: as long as its sibling tests give a start of pi-carry.
 */
const STARTS_WITHIN_MS = 60_000;

const made: string[] = [];
afterEach(() => removeAll(made));

/** What pi-carry said and ended with, asked `words` and keeping in `kept`. */
async function saidKeeping(
	env: NodeJS.ProcessEnv,
	kept: string,
	...words: string[]
) {
	const started = run(
		"node",
		["--disable-warning=MODULE_TYPELESS_PACKAGE_JSON", KEPT_IN, ...words],
		{
			env: { ...env, PI_CARRY_TEST_KEPT: kept },
			// Node's account of a cache runs to megabytes.
			maxBuffer: 64 * 1024 * 1024,
		},
	);
	return started.then(
		({ stdout, stderr }) => ({ code: 0, stdout, stderr }),
		(failed: { code?: number; stdout?: string; stderr?: string }) => ({
			code: failed.code ?? -1,
			stdout: failed.stdout ?? "",
			stderr: failed.stderr ?? "",
		}),
	);
}

/** Every file under `kept`, at any depth; none where it was never made. */
function keptIn(kept: string): string[] {
	if (!existsSync(kept)) return [];
	return readdirSync(kept, { recursive: true, withFileTypes: true })
		.filter((entry) => entry.isFile())
		.map((entry) => entry.name);
}

describe("pi-carry with its compiled code kept", () => {
	it(
		"writes what node compiled of it, which the next start reads back, each saying what a start with none kept says",
		async () => {
			const one = machineIn(made, "room", folder(made, "cache"));
			const kept = join(folder(made, "runtime"), "node");
			const uncached = await piCarrySaid(one.env, "takes");

			const first = await saidKeeping(one.env, kept, "takes");
			const written = keptIn(kept).length;
			const second = await saidKeeping(
				{ ...one.env, ...SAYS_WHAT_IT_TOOK },
				kept,
				"takes",
			);

			expect(first).toEqual({ ...uncached, code: 0 });
			// Far more than the few files loaded before the cache is on: the
			// program's own modules, some 1,800 on 18 December, which are what
			// a start waits on.
			expect(written).toBeGreaterThan(100);
			expect({ code: second.code, stdout: second.stdout }).toEqual({
				code: 0,
				stdout: first.stdout,
			});
			// Read back, not only written again: node took the kept code of
			// the program itself and of the modules under it, 666 of them on
			// 18 December, where a start that finds none takes none.
			const took = [...second.stderr.matchAll(TOOK)].map(([, path]) => path);
			expect(took).toContainEqual(
				expect.stringMatching(/\/scripts\/pi-carry-run\.ts$/),
			);
			expect(took.length).toBeGreaterThan(100);
			expect(keptIn(kept)).toHaveLength(written);
		},
		STARTS_WITHIN_MS,
	);

	it(
		"writes none for a form that runs inside a session's fence, which answers as it does with none kept",
		async () => {
			const one = machineIn(made, "fenced", folder(made, "cache"));
			const kept = join(folder(made, "runtime"), "node");
			const uncached = await piCarrySaid(one.env, "reads");

			const fenced = await saidKeeping(one.env, kept, "reads");

			// The program ran and refused the ask as it always does, so the
			// empty folder is its doing and not a start that never began.
			expect(uncached.code).toBe(64);
			expect(fenced).toEqual(uncached);
			expect(keptIn(kept)).toEqual([]);
		},
		STARTS_WITHIN_MS,
	);
});
