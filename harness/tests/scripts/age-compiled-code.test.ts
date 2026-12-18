/**
 * The program that runs the pass over the compiled code pis share:
 * one line for each cache, the temporary folder's and the runtime
 * folder's, saying what went and what is left.
 */
import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	rmSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it } from "vitest";
import { compiledCaches } from "../../lib/internal/fence/compiled-code.ts";
import { agePasses } from "../../scripts/age-compiled-code.ts";

let base = "";

beforeEach(() => {
	base = mkdtempSync(join(tmpdir(), "age-compiled-code-"));
});

afterEach(() => {
	rmSync(base, { recursive: true, force: true });
});

/** A file at `at`, last read and written so many days ago. */
function compiled(at: string, daysAgo = 0): string {
	mkdirSync(join(at, ".."), { recursive: true });
	writeFileSync(at, "compiled");
	const then = new Date(Date.now() - daysAgo * 24 * 60 * 60 * 1000);
	utimesSync(at, then, then);
	return at;
}

it("runs a pass over each cache and says each in a line", async () => {
	const cache = join(base, "jiti");
	const idle = compiled(join(cache, "lib-idle.0a1b2c3d.mjs"), 30);
	compiled(join(cache, "lib-used.0a1b2c3d.mjs"));
	const none = join(base, "none", "jiti");
	const runtime = join(base, "pi-compile", "node");
	// Idle by the runtime folder's day, not by the temporary folder's week.
	const stale = compiled(join(runtime, "v22.23.5-x64-9de703df-1001", "a"), 2);
	compiled(join(runtime, "v24.22.2-x64-964aae3f-1001", "b"));
	const said: string[] = [];

	const code = await agePasses(compiledCaches([cache, none], runtime), (line) =>
		said.push(line),
	);

	expect(code).toBe(0);
	expect(existsSync(idle), `${idle} is gone`).toBe(false);
	expect(existsSync(stale), `${stale} is gone`).toBe(false);
	expect(said).toEqual([
		`${cache}: 1 file and 0 MiB of compiled code removed, 1 file and 0 MiB left`,
		`${none}: nothing removed, since no folder of this account's stands there; a pi that compiles makes one`,
		`${runtime}: 1 file and 0 MiB of compiled code removed, 1 folder with nothing left in it removed, 1 file and 0 MiB left`,
	]);
});

it("passes over no runtime folder's cache where none stands, as off Linux", () => {
	expect(
		compiledCaches([join(base, "jiti")], null).map((one) => one.folder),
	).toEqual([join(base, "jiti")]);
});
