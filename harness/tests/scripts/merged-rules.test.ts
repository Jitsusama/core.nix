/**
 * merged-rules.sh, the rules that read the package whole, as a kept
 * run starts them over the tree git makes of main and a head
 * (hgate-run.sh told MERGED=1). Run in a folder of the test's own
 * with a stand-in for pnpm, which says the words it was given and
 * ends as the test tells it.
 */

import { execFile } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { promisify } from "node:util";
import { afterEach, describe, expect, it } from "vitest";
import { isRecord } from "../../lib/internal/record.ts";
import { folder, removeAll } from "../lib/internal/carry/support/machines.ts";
// Imported only to be named, so `--changed` runs this file when the
// script it runs changes alone.
import "../../scripts/merged-rules.sh";
import { scriptsAtTop } from "./support/gate-folder.ts";
import { program } from "./support/gate-there.ts";

const run = promisify(execFile);
const RULES = join(scriptsAtTop(), "merged-rules.sh");
/**
 * pnpm's stand-in: its words and the count of process files it was
 * told to run at once, a line each time, ending 2 where its words
 * hold what the test said fails.
 */
const PNPM =
	'#!/bin/sh\necho "$* (at once: $PI_HOST_WORKERS)" >> "$FAKE_WORDS"\nif echo "$*" | grep -qE "$FAKE_FAILS"; then exit 2; fi\nexit 0\n';
/** The build of what is installed, as pnpm is told it. */
const BUILD = "rebuild";
/** What the rules are, in the order they run, as pnpm is told them. */
const WORDS = [
	"lint",
	"typecheck",
	"knip",
	"exec vitest run --project unit --project process tests/package tests/core/package",
	"load-check",
];

const made: string[] = [];
afterEach(() => removeAll(made));

/** How the rules ended, what they said, and what pnpm was told. */
async function ruled(fails = "^$", given: NodeJS.ProcessEnv = {}) {
	const bin = folder(made, "bin");
	const words = join(bin, "words");
	program(bin, "pnpm", PNPM);
	const options = {
		cwd: folder(made, "package"),
		env: {
			PATH: `${bin}:${process.env.PATH ?? ""}`,
			FAKE_WORDS: words,
			FAKE_FAILS: fails,
			...given,
		},
	};
	let code = 0;
	let out = "";
	try {
		out = (await run("bash", [RULES], options)).stdout;
	} catch (error) {
		if (!isRecord(error)) throw error;
		code = typeof error.code === "number" ? error.code : -1;
		out = typeof error.stdout === "string" ? error.stdout : "";
	}
	const told = existsSync(words)
		? readFileSync(words, "utf8").trimEnd().split("\n")
		: [];
	return { code, lines: out.trimEnd().split("\n"), told };
}

describe("merged-rules.sh", () => {
	it("runs each rule that reads the package whole, by the package's own words, and says they passed", async () => {
		const { code, lines, told } = await ruled();

		expect(code).toBe(0);
		expect(told.slice(1)).toEqual(WORDS.map((words) => `${words} (at once: )`));
		expect(lines.at(-1)).toBe(
			"merged-rules: passed: lint, the type check, knip, every test under tests/package and tests/core/package, the load check",
		);
	});

	it("says how each rule ended on a line a kept run's result carries", async () => {
		const { lines } = await ruled("^knip");

		expect(lines.slice(1, 6)).toEqual([
			expect.stringMatching(/^merged-rules: lint rc=0 in \d+ s$/),
			expect.stringMatching(/^merged-rules: the type check rc=0 in \d+ s$/),
			expect.stringMatching(/^merged-rules: knip rc=2 in \d+ s$/),
			expect.stringMatching(
				/^merged-rules: every test under tests\/package and tests\/core\/package rc=0 in \d+ s$/,
			),
			expect.stringMatching(/^merged-rules: the load check rc=0 in \d+ s$/),
		]);
	});

	it("runs the rest where one fails, ends 1 and names each that failed", async () => {
		const { code, lines, told } = await ruled("^(typecheck|load-check)");

		expect(code).toBe(1);
		expect(told).toHaveLength(1 + WORDS.length);
		expect(lines.at(-1)).toBe(
			"merged-rules: FAILED: the type check, the load check",
		);
	});

	it("runs the tests a file at a time in the process lane, whatever the shell set", async () => {
		const { told } = await ruled("^$", { PI_HOST_WORKERS: "8" });

		expect(told[4]).toBe(`${WORDS[3]} (at once: )`);
	});

	it("builds first what is installed, which a kept run's own install leaves unbuilt", async () => {
		const { lines, told } = await ruled();

		expect(told[0]).toBe(`${BUILD} (at once: )`);
		expect(lines[0]).toMatch(
			/^merged-rules: the build of what is installed rc=0 in \d+ s$/,
		);
	});

	it("runs no rule where that build fails, and ends 1 saying so", async () => {
		const { code, lines, told } = await ruled("^rebuild");

		expect(code).toBe(1);
		expect(told).toEqual([`${BUILD} (at once: )`]);
		expect(lines.at(-1)).toBe(
			"merged-rules: FAILED: the build of what is installed, so no rule ran",
		);
	});
});
