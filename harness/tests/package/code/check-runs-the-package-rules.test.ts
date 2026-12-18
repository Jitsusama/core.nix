/**
 * `pnpm check` runs the rules under tests/package, and every lane that
 * runs the rules runs every folder of them.
 *
 * Those rules read across every file and import none of them, so
 * `vitest run --changed` reaches one only when the rule itself
 * changes. The gates run them all at every head, and `pnpm check` ran
 * none: on 16 December 2026 two heads that passed `pnpm check` whole
 * went red at the gate on rules it had not run, one on three ellipsis
 * glyphs and five expects with no message, one on two such expects
 * and a bus name its list lacked, and each lost a gate's round to
 * them. So the check a writer runs before a push names them too, in
 * the lanes the gates run them in (scripts/merged-rules.sh).
 *
 * A folder named `package` anywhere under tests/ holds such rules. On
 * 17 December 2026 a change took away the one line a rule under
 * tests/core/package watched: every lane ran tests/package alone, so
 * it passed its gate and main stood red for an hour and a half. So
 * each lane is held to name every such folder there is.
 */

import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
// Each lane's script is read below, so a change to one runs this rule.
import "../../../scripts/lent-check-run.sh";
import "../../../scripts/merged-rules.sh";

const TOP = join(import.meta.dirname, "..", "..", "..");

/** The lanes the rules run in, as vitest is told them. */
const LANES = "--project unit --project process";

/** The step of `pnpm check` that runs the rules. */
const RULES = `vitest run ${LANES} tests/package tests/core/package`;

/** Every folder under tests/ named `package`, where rules read across every file. */
function ruleFolders(): string[] {
	const found: string[] = [];
	const walk = (folder: string): void => {
		for (const entry of readdirSync(join(TOP, folder), {
			withFileTypes: true,
		})) {
			if (!entry.isDirectory()) continue;
			const path = `${folder}/${entry.name}`;
			if (entry.name === "package") found.push(path);
			else walk(path);
		}
	};
	walk("tests");
	return found.sort();
}

/** The folders the first line of FILE holding MARK runs, as the words after it. */
function ruled(file: string, mark: string): string[] {
	const line = readFileSync(join(TOP, file), "utf8")
		.split("\n")
		.find((each) => each.includes(mark));
	if (line === undefined) return [];
	const after = line.slice(line.indexOf(mark) + mark.length);
	const end = after.indexOf("&&");
	return (end < 0 ? after : after.slice(0, end))
		.replaceAll('"', " ")
		.trim()
		.split(/\s+/)
		.sort();
}

/** The steps of the `check` script, in the order pnpm runs them. */
function steps(): string[] {
	const read: { scripts?: Record<string, unknown> } = JSON.parse(
		readFileSync(join(TOP, "package.json"), "utf8"),
	);
	return String(read.scripts?.check ?? "")
		.split("&&")
		.map((step) => step.trim());
}

describe("pnpm check", () => {
	it("runs every rule under tests/package, in the lanes the gates run them", () => {
		expect(
			steps(),
			"a rule `--changed` doesn't reach is otherwise first run at the gate",
		).toContain(RULES);
	});

	it("names every folder of rules under tests/, as each gate's lane does", () => {
		const folders = ruleFolders();

		expect(
			ruled("package.json", `vitest run ${LANES} `),
			"`pnpm check` runs every folder named package under tests/",
		).toEqual(folders);
		expect(
			ruled("scripts/merged-rules.sh", `vitest run ${LANES} `),
			"the merged run's rules run every folder named package under tests/",
		).toEqual(folders);
		expect(
			ruled("scripts/lent-check-run.sh", "judge package "),
			"the lent check runs every folder named package under tests/",
		).toEqual(folders);
	});

	it("runs the tests a change reaches before them, as it did", () => {
		const all = steps();

		expect(
			all.indexOf("vitest run --changed origin/main"),
			"the tests a change reaches are still run",
		).toBeGreaterThanOrEqual(0);
		expect(
			all.indexOf("vitest run --changed origin/main"),
			"a change's own tests fail first, being the likelier red",
		).toBeLessThan(all.indexOf(RULES));
	});
});
