/**
 * The program that runs the pass over the compiled code pis share:
 * one line for each cache, saying what went and what is left.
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
import { agePasses } from "../../scripts/age-temp-code.ts";

let base = "";

beforeEach(() => {
	base = mkdtempSync(join(tmpdir(), "age-temp-code-"));
});

afterEach(() => {
	rmSync(base, { recursive: true, force: true });
});

it("runs a pass over each cache and says each in a line", async () => {
	const cache = join(base, "jiti");
	mkdirSync(cache);
	const idle = join(cache, "lib-idle.0a1b2c3d.mjs");
	writeFileSync(idle, "compiled");
	const longAgo = new Date(Date.now() - 30 * 24 * 60 * 60 * 1000);
	utimesSync(idle, longAgo, longAgo);
	writeFileSync(join(cache, "lib-used.0a1b2c3d.mjs"), "compiled");
	const none = join(base, "none", "jiti");
	const said: string[] = [];

	const code = await agePasses([cache, none], (line) => said.push(line));

	expect(code).toBe(0);
	expect(existsSync(idle), `${idle} is gone`).toBe(false);
	expect(said).toEqual([
		`${cache}: 1 file and 0 MiB of compiled code removed, 1 file and 0 MiB left`,
		`${none}: nothing removed, since no folder of this account's stands there; a pi that compiles makes one`,
	]);
});
