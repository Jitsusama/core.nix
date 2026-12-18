/**
 * pi-carry started for real with node's compile cache on: the start
 * writes what node compiled of the program where it was told to keep
 * it, the next start says what the first did, and both say what a
 * start that keeps none says. And a start that runs inside a fence
 * writes nothing. Every other test starts it where it keeps none.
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
		{ env: { ...env, PI_CARRY_TEST_KEPT: kept } },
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
	it("writes what node compiled of it, and says the same on the next start as with none kept", async () => {
		const one = machineIn(made, "room", folder(made, "cache"));
		const kept = join(folder(made, "runtime"), "node");
		const uncached = await piCarrySaid(one.env, "takes");

		const first = await saidKeeping(one.env, kept, "takes");
		const written = keptIn(kept).length;
		const second = await saidKeeping(one.env, kept, "takes");

		expect(first).toEqual({ ...uncached, code: 0 });
		// Far more than the few files loaded before the cache is on: the
		// program's own modules, some 1,800 on 18 December, which are what
		// a start waits on.
		expect(written).toBeGreaterThan(100);
		expect(second).toEqual(first);
		expect(keptIn(kept)).toHaveLength(written);
	});

	it("writes none for a form that runs inside a session's fence", async () => {
		const one = machineIn(made, "fenced", folder(made, "cache"));
		const kept = join(folder(made, "runtime"), "node");

		await saidKeeping(one.env, kept, "reads");

		expect(keptIn(kept)).toEqual([]);
	});
});
