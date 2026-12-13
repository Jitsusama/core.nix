/**
 * hgate-run.sh and the pass the repository above the package's folder
 * reads before it lets a head merge: the run names its own out folder
 * to main's gate (HARNESS_GATE_OUT), so what the gate leaves there
 * comes back with everything else the run leaves, and says in its
 * result whether a pass was left. A net, and a package at its
 * repository's top, ask for none.
 */

import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { git } from "../support/git-fixture.ts";
// Imported only to be named, so `--changed` runs this file when the
// script it runs, its stand-in gate, the gate that one stands in for,
// or the script of main's that writes the pass, changes alone.
import "../../scripts/gate-objects.sh";
import "../../scripts/hgate-run.sh";
import "../../scripts/lent-check.sh";
import "./hgate-run-check.sh";
import {
	CHECK,
	type Kept,
	kept,
	keptGone,
	landed,
	pushed,
	ran,
	read,
	SLOW,
} from "./support/hgate-run.ts";

afterEach(keptGone);

const PACKAGE = "pkg";
const IN = { HGATE_PACKAGE: PACKAGE };
const CHANGE = { [`${PACKAGE}/change.txt`]: "a change\n" };

/** A kept machine whose main holds the package, and its gate, in a folder. */
const holding = () =>
	kept({
		[`${PACKAGE}/scripts/lent-check.sh`]: CHECK,
		[`${PACKAGE}/scripts/gate-objects.sh`]: `GATE_FOLDER=${PACKAGE}\n`,
		[`${PACKAGE}/package.json`]: "{}\n",
		host: "unowed\n",
	});

/** The log a gate that passed `sha` leaves, by its name in `on`'s out. */
const passOf = (on: Kept, sha: string): string =>
	join(on.run, "out", `gate-${sha.slice(0, 8)}.log`);

describe("hgate-run.sh and the pass read above the folder", SLOW, () => {
	it("tells main's gate to leave its pass in the run's own out folder, and says the pass it left", async () => {
		const on = await holding();
		const main = await git(on.checkout, "rev-parse", "HEAD");
		const sha = await pushed(on, CHANGE);

		const { code, result } = await ran(on, sha, IN);

		expect(code).toBe(0);
		expect(result).toContain(
			`lent-check-gate: told to leave its pass in: ${join(on.run, "out")}\n`,
		);
		expect(result).toContain(
			`pass gate-${sha.slice(0, 8)}.log: head ${sha} base ${main} tip none\n`,
		);
		expect(read(passOf(on, sha))).toBe(
			`head ${sha} base ${main} tip none\nrc=0\n`,
		);
	});

	it("says no pass was left where the gate passed and left none", async () => {
		const on = await holding();
		const sha = await pushed(on, { ...CHANGE, nopass: "\n" });

		const { code, result } = await ran(on, sha, IN);

		expect(code).toBe(0);
		expect(result).toContain(
			"pass: none left in out/, so the repository's own gate has nothing of this run to read; out/gate.log may say why\n",
		);
	});

	it("says no pass was left where the check failed", async () => {
		const on = await holding();
		const sha = await pushed(on, { ...CHANGE, ends: "1\n" });

		const { code, result } = await ran(on, sha, IN);

		expect(code).toBe(1);
		expect(result).toContain("pass: none left in out/, ");
		expect(read(passOf(on, sha)), "no pass was left").toBe("");
	});

	it("names no folder for a pass on a net, which judges a main that has landed", async () => {
		const on = await holding();
		const sha = await landed(on, CHANGE);

		const { code, result } = await ran(on, sha, {
			...IN,
			NET: "1",
			BRANCH: "main",
		});

		expect(code).toBe(0);
		expect(result).toContain(
			"lent-check-gate: told to leave its pass in: nowhere\n",
		);
		expect(result).not.toContain("\npass");
	});

	it("names no folder for a pass where the package is its repository's top", async () => {
		const on = await kept();
		const sha = await pushed(on);

		const { code, result } = await ran(on, sha);

		expect(code).toBe(0);
		expect(result).toContain(
			"lent-check-gate: told to leave its pass in: nowhere\n",
		);
		expect(result).not.toContain("\npass");
	});
});
