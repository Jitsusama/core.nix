/**
 * `pnpm check` runs the rules under tests/package.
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
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const TOP = join(import.meta.dirname, "..", "..", "..");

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
		).toContain("vitest run --project unit --project process tests/package");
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
		).toBeLessThan(
			all.indexOf("vitest run --project unit --project process tests/package"),
		);
	});
});
