/**
 * hgate-run.sh and the pass the repository above the package's folder
 * reads before it lets a head merge: the run names its own out folder
 * to main's gate (HARNESS_GATE_OUT), so what the gate leaves there
 * comes back with everything else the run leaves, and says in its
 * result whether a pass was left. A run that ends other than 0 leaves
 * none, whatever the gate wrote. A net, and a package at its
 * repository's top, ask for none, whatever folder the machine names.
 */

import { chmodSync, readdirSync } from "node:fs";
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
	ownFolder,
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

/** What lies in `on`'s out under the names a pass is written by. */
const passNames = (on: Kept): string[] =>
	readdirSync(join(on.run, "out")).filter((name) =>
		/^(rc\.txt|gate-.*\.log)/.test(name),
	);

/** What a run that ended 0 says where the gate left it no log to read. */
const NONE_LEFT =
	"pass: none left in out/, so the repository's own gate has nothing of this run to read; out/gate.log may say why\n";

/** What a run says of the log it left for `sha` whose run ended as `end`. */
const endedAs = (sha: string, end: string): string =>
	`pass: none, since gate-${sha.slice(0, 8)}.log in out/ ends its run with ${end}, not rc=0; out/gate.log may say why\n`;

/**
 * A case that stands on a mode keeping this account out, which keeps
 * out no account that may open and list anything: it isn't that one's
 * to run.
 */
const barred = it.skipIf(process.getuid?.() === 0);

/** How an end is said that reads rc=0 by what is shown of it, and isn't. */
const UNSHOWN = "rc=0 and characters that aren't shown";

/** What a run that ended as `code` says of the `count` files it took out. */
const tookOut = (code: number, count: number): string =>
	`pass: none, since the run ends ${code}; ${count} file(s) under a pass's names lay in out/ and were taken out, so the repository's own gate reads no pass of a run that didn't end 0\n`;

describe("hgate-run.sh and the pass read above the folder", SLOW, () => {
	it("tells main's gate to leave its pass in the run's own out folder, and says the pass it left", async () => {
		const on = await holding();
		const main = await git(on.checkout, "rev-parse", "HEAD");
		const sha = await pushed(on, CHANGE);

		const { code, result } = await ran(on, sha, {
			...IN,
			HARNESS_GATE_OUT: ownFolder("elsewhere"),
		});

		expect(code).toBe(0);
		expect(result).toContain(
			`lent-check-gate: told to leave its pass in: ${join(on.run, "out")}\n`,
		);
		expect(result).toContain(
			`pass gate-${sha.slice(0, 8)}.log: head ${sha} base ${main} tip none\n`,
		);
		expect(read(passOf(on, sha))).toBe(
			`head ${sha} base ${main} tip none\nthe folder ${PACKAGE}, judged as ${sha} against ${main}\nrc=0\n`,
		);
		expect(read(join(on.run, "out", "rc.txt"))).toBe("rc=0\n");
	});

	it("keeps what it wrote before the check through what the gate takes out as it begins", async () => {
		const on = await holding();
		const sha = await pushed(on, CHANGE);

		await ran(on, sha, IN);

		const left = readdirSync(join(on.run, "out"));
		expect(left).toEqual(
			expect.arrayContaining([
				"clone.log",
				"gate.log",
				"install.log",
				"result.txt",
			]),
		);
		expect(passNames(on).sort()).toEqual(
			[`gate-${sha.slice(0, 8)}.log`, "rc.txt"].sort(),
		);
	});

	it("says no pass was left where the gate passed and left none", async () => {
		const on = await holding();
		const sha = await pushed(on, { ...CHANGE, nopass: "\n" });

		const { code, result } = await ran(on, sha, IN);

		expect(code).toBe(0);
		expect(result).toContain(NONE_LEFT);
	});

	it("says no pass was left where the check failed", async () => {
		const on = await holding();
		const sha = await pushed(on, { ...CHANGE, ends: "1\n" });

		const { code, result } = await ran(on, sha, IN);

		expect(code).toBe(1);
		expect(result).toContain(tookOut(1, 0));
	});

	it("takes out a pass left by a check that then failed, and says so", async () => {
		const on = await holding();
		const sha = await pushed(on, { ...CHANGE, ends: "1\n", passes: "\n" });

		const { code, result } = await ran(on, sha, IN);

		expect(code).toBe(1);
		expect(result).toContain(tookOut(1, 2));
		expect(result).not.toContain("\npass gate-");
		expect(passNames(on), "what is left under a pass's names").toEqual([]);
	});

	it("takes out the half of an rc.txt a gate was stopped before naming, at a check that then failed", async () => {
		const on = await holding();
		const sha = await pushed(on, {
			...CHANGE,
			ends: "1\n",
			passes: "\n",
			halves: "\n",
		});

		const { code, result } = await ran(on, sha, IN);

		expect(code).toBe(1);
		expect(result).toContain(tookOut(1, 2));
		expect(passNames(on), "what is left under a pass's names").toEqual([]);
	});

	// What is taken out is counted by what lies there after, not by the
	// names found: a name that stayed was said as taken out with the rest.
	it("says what it couldn't take out, at a check that failed, where a pass's name is a folder that holds a file", async () => {
		const on = await holding();
		const sha = await pushed(on, {
			...CHANGE,
			ends: "1\n",
			passes: "\n",
			stuck: "\n",
		});

		const { code, result } = await ran(on, sha, IN);

		expect(code).toBe(1);
		expect(result).toContain(
			"pass: none, since the run ends 1; of 3 file(s) under a pass's names that lay in out/, 1 couldn't be taken out, so the repository's own gate may yet read what is left as a pass of a run that didn't end 0: take gate-*.log and rc.txt* out of the folder that gate is given before it is asked\n",
		);
		expect(result).not.toContain("were taken out");
		expect(passNames(on), "what is left under a pass's names").toEqual([
			"gate-stuck.log",
		]);
	});

	// The gate above opens the head's log by its name, so a look through
	// out/ that names nothing doesn't show that log gone.
	barred(
		"says the head's log lies there still, at a check that failed, where out/ can't be looked through",
		async () => {
			const on = await holding();
			const sha = await pushed(on, {
				...CHANGE,
				ends: "1\n",
				passes: "\n",
				unlisted: "\n",
			});

			const { code, result } = await ran(on, sha, IN);
			chmodSync(join(on.run, "out"), 0o755);

			expect(code).toBe(1);
			expect(result).toContain(
				`pass: none, since the run ends 1; a look through out/, after what lay under a pass's names was taken out, found nothing, yet gate-${sha.slice(0, 8)}.log lies there still, so the repository's own gate may yet read it as a pass of a run that didn't end 0: take gate-*.log and rc.txt* out of the folder that gate is given before it is asked\n`,
			);
			expect(result).not.toContain("were taken out");
			expect(passNames(on), "what is left under a pass's names").toContain(
				`gate-${sha.slice(0, 8)}.log`,
			);
		},
	);

	it("says no pass, and how the log ends, where its last line opening rc= only opens with rc=0", async () => {
		const on = await holding();
		const log = "head of a log\nrc=0\nrc=01\n";
		const sha = await pushed(on, { ...CHANGE, passlog: log });

		const { code, result } = await ran(on, sha, IN);

		expect(code).toBe(0);
		expect(read(passOf(on, sha))).toBe(log);
		expect(result).toContain(endedAs(sha, "rc=01"));
		expect(result).not.toContain("\npass gate-");
		expect(result).not.toContain("pass: none left");
	});

	// The repository's own gate reads a log's end as its last line that
	// opens rc=, with the space about it gone, whatever follows it
	// (`ended` in tools/merge-net/src/ready/writers.rs, whose own cases
	// are in writers/tests.rs): a run that read the last line whole said
	// no pass of a log whose end that gate takes. Only the end is held
	// here: that gate asks more of a log's first lines than these have.
	it("says the pass where the log's last line opening rc= is rc=0, with space about it and a line after it", async () => {
		const on = await holding();
		const log = "head of a log\nrc=1\n \trc=0 \r\na line more\n";
		const sha = await pushed(on, { ...CHANGE, passlog: log });

		const { code, result } = await ran(on, sha, IN);

		expect(code).toBe(0);
		expect(result).toContain(
			`pass gate-${sha.slice(0, 8)}.log: head of a log\n`,
		);
		expect(result).not.toContain("pass: none");
	});

	it("says the pass where the log's rc=0 ends on no new line", async () => {
		const on = await holding();
		const sha = await pushed(on, {
			...CHANGE,
			passlog: "head of a log\nrc=0",
		});

		const { code, result } = await ran(on, sha, IN);

		expect(code).toBe(0);
		expect(result).toContain(
			`pass gate-${sha.slice(0, 8)}.log: head of a log\n`,
		);
	});

	it("says no pass where the log left holds no line opening rc=", async () => {
		const on = await holding();
		const sha = await pushed(on, {
			...CHANGE,
			passlog: "head of a log\nits rc=0 is not at a line's start\n",
		});

		const { code, result } = await ran(on, sha, IN);

		expect(code).toBe(0);
		expect(result).toContain(
			`pass: none, since gate-${sha.slice(0, 8)}.log in out/ holds no line rc=N, which the gate writes last; out/gate.log may say why\n`,
		);
		expect(result).not.toContain("\npass gate-");
		expect(result).not.toContain("pass: none left");
	});

	barred(
		"says no pass was left where the log the gate left can't be read",
		async () => {
			const on = await holding();
			const sha = await pushed(on, { ...CHANGE, unread: "\n" });

			const { code, result } = await ran(on, sha, IN);

			expect(code).toBe(0);
			expect(passNames(on), "what lies under a pass's names").toContain(
				`gate-${sha.slice(0, 8)}.log`,
			);
			expect(result).toContain(NONE_LEFT);
			expect(result).not.toContain("pass: none, since");
		},
	);

	// The end is judged as it was written and only said plain: one that
	// reads rc=0 once a character that isn't shown is gone is no pass,
	// and is not said as ending rc=0, not rc=0.
	it("says no pass where the log's rc=0 holds a character that isn't shown", async () => {
		const on = await holding();
		const sha = await pushed(on, {
			...CHANGE,
			passlog: "head of a log\nrc=0\u0007\n",
		});

		const { code, result } = await ran(on, sha, IN);

		expect(code).toBe(0);
		expect(result).toContain(endedAs(sha, UNSHOWN));
		expect(result).not.toContain("\npass gate-");
	});

	it("says no pass where the log's rc=0 is followed by more, past what is said of an end", async () => {
		const on = await holding();
		const sha = await pushed(on, {
			...CHANGE,
			passlog: `head of a log\nrc=0${" ".repeat(300)}x\n`,
		});

		const { code, result } = await ran(on, sha, IN);

		expect(code).toBe(0);
		expect(result).toContain(endedAs(sha, UNSHOWN));
		expect(result).not.toContain("\npass gate-");
	});

	it("says how the log ends with no control character of the head's, cut at 40 characters", async () => {
		const on = await holding();
		const long = "9".repeat(100);
		const sha = await pushed(on, {
			...CHANGE,
			passlog: `head of a log\nrc=\u001b\b\u0007${long}\n`,
		});

		const { code, result } = await ran(on, sha, IN);

		expect(code).toBe(0);
		expect(result).toContain(endedAs(sha, `rc=${long}`.slice(0, 40)));
	});

	it("says the pass's first line with no control character of the head's but a tab, cut at 160 characters", async () => {
		const on = await holding();
		const long = "a".repeat(200);
		const sha = await pushed(on, {
			...CHANGE,
			passlog: `head\t\u001b\b\u0007\u000b\u001f\u007f\r${long}\nrc=0\n`,
		});

		const { code, result } = await ran(on, sha, IN);

		expect(code).toBe(0);
		expect(result).toContain(
			`pass gate-${sha.slice(0, 8)}.log: ${`head\t${long}`.slice(0, 160)}\n`,
		);
	});

	it("takes out the pass of a run whose gate was written to while it ran", async () => {
		const on = await holding();
		const sha = await pushed(on, { ...CHANGE, spoils: "line\n" });

		const { code, result } = await ran(on, sha, IN);

		expect(code).toBe(97);
		expect(result).toContain(tookOut(97, 2));
		expect(result).not.toContain("\npass gate-");
		expect(passNames(on), "what is left under a pass's names").toEqual([]);
	});

	it("takes out the pass of a run that doesn't stand for the whole gate", async () => {
		const on = await holding();
		const sha = await pushed(on, { ...CHANGE, nolog: "\n" });

		const { code, result } = await ran(on, sha, IN);

		expect(code).toBe(90);
		expect(result).toContain(tookOut(90, 2));
		expect(passNames(on), "what is left under a pass's names").toEqual([]);
	});

	it("names no folder for a pass on a net, which judges a main that has landed", async () => {
		const on = await holding();
		const sha = await landed(on, CHANGE);

		const { code, result } = await ran(on, sha, {
			...IN,
			NET: "1",
			BRANCH: "main",
			HARNESS_GATE_OUT: ownFolder("elsewhere"),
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

		const { code, result } = await ran(on, sha, {
			HARNESS_GATE_OUT: ownFolder("elsewhere"),
		});

		expect(code).toBe(0);
		expect(result).toContain(
			"lent-check-gate: told to leave its pass in: nowhere\n",
		);
		expect(result).not.toContain("\npass");
	});
});
