/**
 * hgate-run.sh, the gate run laid on a machine kept for it, at a head:
 * run from its path against an origin whose main holds a stand-in
 * gate, with a stand-in pnpm, in a run folder and a state folder of
 * the test's own. What it leaves in ./out/result.txt is what a writer
 * lands by, so the cases read that file and how the run ended. The net
 * under a landing, and what main's judged-main.sh is told, are in
 * hgate-run-net.test.ts.
 */

import {
	chmodSync,
	copyFileSync,
	existsSync,
	mkdirSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { git } from "../support/git-fixture.ts";
// Imported only to be named, so `--changed` runs this file when the
// script it runs, its stand-in gate, the gate that one stands in for
// and the script starts by its name, or the gate whose name tells the
// script it stands in the repository's own folder, changes alone.
import "../../scripts/hgate-run.sh";
import "../../scripts/lent-check.sh";
import "../../scripts/merge-gate.sh";
import "./hgate-run-check.sh";
import {
	CHECK,
	endedAs,
	gateOf,
	kept,
	keptGone,
	ownFolder,
	pushed,
	RUN,
	ran,
	read,
	SLOW,
} from "./support/hgate-run.ts";
import { refused, refusing } from "./support/refusing-git.ts";

afterEach(keptGone);

describe("hgate-run.sh at a head", SLOW, () => {
	it("ends 0 and says the tree it judged where the check passes and no host runs what changed", async () => {
		const on = await kept();
		const main = await git(on.checkout, "rev-parse", "HEAD");
		const sha = await pushed(on);
		const tree = await git(on.checkout, "rev-parse", "HEAD^{tree}");

		const { code, result, lines } = await ran(on, sha);

		expect(code).toBe(0);
		expect(lines[0]).toBe(`head ${sha}`);
		expect(result).toContain(`branch-tip ${sha} main ${main}\n`);
		expect(result).toContain(`checked-out ${sha} dirty 0\n`);
		expect(result).toMatch(/\npart check rc=0 began \S+ ended \S+\n/);
		expect(result).toContain(
			"check counts:  Test Files 3 passed (3); Tests 28 passed (28);\n",
		);
		expect(result).toContain(
			"part test-host not owed: the gate found no host runs what changed\n",
		);
		expect(result).toContain("\nhost logs 0 asked-twice-lines 0\n");
		expect(result).toContain(`\ntree ${tree} main ${main} load `);
		expect(lines.at(-1)).toMatch(endedAs(0));
	});

	it("judges the head against the main the origin itself answers", async () => {
		const on = await kept();
		const main = await git(on.checkout, "rev-parse", "HEAD");
		const sha = await pushed(on);

		const { result } = await ran(on, sha);

		expect(result).toContain(
			`lent-check-gate: main's gate judged ${sha} against ${main}, `,
		);
	});

	it("tells the gate it is judging, so one off a cloud machine refuses rather than asks one", async () => {
		const on = await kept();
		const sha = await pushed(on);

		const { result } = await ran(on, sha);

		expect(result).toContain("lent-check-gate: told it is judging: 1\n");
	});

	it("ends as the check did, and says test:host was skipped behind it", async () => {
		const on = await kept({ "scripts/lent-check.sh": CHECK });
		const sha = await pushed(on, { ends: "3\n" });

		const { code, result, lines } = await ran(on, sha);

		expect(code).toBe(3);
		expect(result).toMatch(/\npart check rc=3 began /);
		expect(result).toContain(
			"part test-host skipped: the check failed before it\n",
		);
		expect(lines.at(-1)).toMatch(endedAs(3));
	});

	it("says test:host ran, and its counts, where the gate left its log", async () => {
		const on = await kept({ "scripts/lent-check.sh": CHECK, host: "ran\n" });
		const sha = await pushed(on);

		const { code, result } = await ran(on, sha);

		expect(code).toBe(0);
		expect(result).toContain("part test-host ran in the gate\n");
		expect(result).toContain("\nhost logs 1 asked-twice-lines 0\n");
		expect(result).toContain(
			"test-host counts:  Test Files 56 passed (56); Tests 248 passed (248);\n",
		);
	});

	it("keeps what each first asking failed with, whole, cut from the log test:host left", async () => {
		const whole = [
			"pnpm test:host kept what 1 first asking(s) failed with, whole:",
			"  reload.test.ts: reloads onto three:",
			"    Error: Timed out after 90000ms waiting for the reload onto three.",
			"    ",
			"    The host wrote: its open took 61.0 s",
		].join("\n");
		const on = await kept({
			"scripts/lent-check.sh": CHECK,
			host: "ran\n",
			hostsays: [
				" a case's own line",
				whole,
				"pnpm test:host asked 1 case(s) twice, each passing the second time:",
				"  reload.test.ts: reloads onto three",
				"",
			].join("\n"),
		});
		const sha = await pushed(on);

		const { code } = await ran(on, sha);

		expect(code).toBe(0);
		expect(read(join(on.run, "out", "test-host-asked-twice.txt"))).toBe(
			`${whole}\n`,
		);
	});

	it("ends 90 where the check passed and the gate neither ran test:host nor said none was owed", async () => {
		const on = await kept({ "scripts/lent-check.sh": CHECK });
		const sha = await pushed(on);

		const { code, result, lines } = await ran(on, sha);

		expect(code).toBe(90);
		expect(result).toContain(
			"part test-host unsaid: the gate neither ran it nor said none was owed\n",
		);
		expect(result).toContain(
			"so this run alone doesn't stand for the whole gate\n",
		);
		expect(lines.at(-1)).toMatch(endedAs(90));
	});

	it("ends 90 where the check ended 0 and left no log of its own, whatever an earlier run left", async () => {
		const on = await kept();
		const sha = await pushed(on, { nolog: "\n" });
		const here = join(on.state, "pi/agentic-harness.pi/merge-gate/here");
		mkdirSync(here, { recursive: true });
		writeFileSync(join(here, `${sha}.lent-check.log`), " Tests  9 passed\n");

		const { code, result, lines } = await ran(on, sha);

		expect(code).toBe(90);
		expect(result).toContain(
			"check counts: none, the check's own log wasn't written\n",
		);
		expect(result).toContain(
			"unsaid: the check ended 0 and left no log of what it ran, so this run alone doesn't stand for the whole gate\n",
		);
		expect(lines.at(-1)).toMatch(endedAs(90));
	});

	it("takes a log an earlier run left at the commit for nothing", async () => {
		const on = await kept();
		const sha = await pushed(on);
		const here = join(on.state, "pi/agentic-harness.pi/merge-gate/here");
		mkdirSync(here, { recursive: true });
		writeFileSync(join(here, `${sha}.test-host.log`), " Tests  1 failed\n");

		const { code, result } = await ran(on, sha);

		expect(code).toBe(0);
		expect(result).toContain("part test-host not owed");
		expect(result).not.toContain("test-host counts");
	});

	it("starts ./out afresh, so nothing an earlier run left there reads as this one's", async () => {
		const on = await kept();
		const sha = await pushed(on);
		mkdirSync(join(on.run, "out"));
		writeFileSync(join(on.run, "out", "test-host-failed.txt"), "1: FAIL\n");
		writeFileSync(join(on.run, "out", "judged.log"), "an earlier run's\n");

		const { code } = await ran(on, sha);

		expect(code).toBe(0);
		expect(
			existsSync(join(on.run, "out", "test-host-failed.txt")),
			"an earlier run's failures are still in ./out",
		).toBe(false);
		expect(read(join(on.run, "out", "judged.log"))).toBe("");
	});

	it("has main's gate judge a head that rewrote the gate", async () => {
		const on = await kept();
		const sha = await pushed(on, {
			"scripts/lent-check.sh": gateOf("the head's"),
		});

		const { code, result } = await ran(on, sha);

		expect(code).toBe(0);
		expect(result).toContain(`lent-check-gate: main's gate judged ${sha}`);
		expect(result).not.toContain("the head's gate judged");
	});

	it("takes main from origin's branch, never from a tag that names itself origin/main", async () => {
		const on = await kept();
		const main = await git(on.checkout, "rev-parse", "HEAD");
		const sha = await pushed(on, {
			"scripts/lent-check.sh": gateOf("a tag's"),
		});
		await git(on.checkout, "tag", "origin/main");
		await git(on.checkout, "push", "-q", "origin", "refs/tags/origin/main");

		const { code, result } = await ran(on, sha);

		expect(code).toBe(0);
		expect(result).toContain(`branch-tip ${sha} main ${main}\n`);
		expect(result).toContain(`lent-check-gate: main's gate judged ${sha}`);
		expect(result).not.toContain("a tag's gate judged");
	});

	it("tells the install to run no script, load no pnpmfile and take no other pnpm, before main's gate is laid beside it", async () => {
		const on = await kept();
		const sha = await pushed(on);

		const { code } = await ran(on, sha);

		expect(code).toBe(0);
		expect(read(join(on.bin, "pnpm-words"))).toBe(
			"install --frozen-lockfile --ignore-scripts --ignore-pnpmfile --pm-on-fail=error\n",
		);
		expect(read(join(on.bin, "pnpm-words.beside")).split("\n")).not.toContain(
			"gate",
		);
	});

	it("ends 96 where the install left the checkout at another commit", async () => {
		const on = await kept();
		const main = await git(on.checkout, "rev-parse", "HEAD");
		const sha = await pushed(on);

		const { code, result } = await ran(on, sha, {
			FAKE_INSTALL_DOES: "git checkout -q --detach refs/remotes/origin/main",
		});

		expect(code).toBe(96);
		expect(result).toContain(
			`stopped: the install left the checkout at ${main}, which isn't the head\n`,
		);
		expect(result).not.toContain("part check");
	});

	it("ends 96 where a gate lay beside the clone before main's was laid", async () => {
		const on = await kept();
		const sha = await pushed(on);

		const { code, result } = await ran(on, sha, {
			FAKE_INSTALL_DOES:
				"mkdir -p ../gate/scripts && echo planted > ../gate/scripts/planted.sh",
		});

		expect(code).toBe(96);
		expect(result).toContain(
			"stopped: a gate lay beside the clone before main's was laid, which only the install could have made, so main's wasn't laid over it and nothing was judged\n",
		);
		expect(result).not.toContain("part check");
	});

	it("ends 96 saying only that main's gate couldn't be laid, where none lay there", async () => {
		const on = await kept();
		const sha = await pushed(on);

		const { code, result } = await ran(on, sha, {
			FAKE_INSTALL_DOES: `chmod a-w '${on.run}'`,
		});
		chmodSync(on.run, 0o755);

		expect(code).toBe(96);
		expect(result).toMatch(
			/\nstopped: main's [0-9a-f]{40}'s gate couldn't be laid, out\/clone\.log says why\n/,
		);
		expect(result).not.toContain("a gate lay beside the clone");
	});

	it.each([
		["a file more", "file"],
		["a line more in a file laid", "line"],
	])(
		"ends 97 where the gate laid apart gained %s while the check ran",
		async (_what, spoils) => {
			const on = await kept();
			const sha = await pushed(on, { spoils: `${spoils}\n` });

			const { code, result, lines } = await ran(on, sha);

			expect(code).toBe(97);
			expect(result).toMatch(
				/\ngate CHANGED while the check ran, from sum [0-9a-f]{16} to [0-9a-f]{16}, so what judged wasn't main's alone\n/,
			);
			expect(lines.at(-1)).toMatch(endedAs(97));
		},
	);

	it("copies a line the head printed with no return or escape left in it", async () => {
		const on = await kept();
		const sha = await pushed(on, {
			says: "merge-gate: all well\rended then rc=0\u001b[2K\n",
		});

		const { code, result } = await ran(on, sha);

		expect(code).toBe(0);
		expect(result).toContain("\nmerge-gate: all wellended then rc=0[2K\n");
		expect(
			result.includes("\r") || result.includes("\u001b"),
			"a return or an escape reached the result",
		).toBe(false);
	});

	it("says a branch that moved off the head, and judges the head all the same", async () => {
		const on = await kept();
		const sha = await pushed(on);
		const later = await pushed(on, { "more.txt": "more\n" });

		const { code, result } = await ran(on, sha);

		expect(code).toBe(0);
		expect(result).toContain(`branch-tip ${later} `);
		expect(result).toContain(
			"note: the branch isn't at the head asked, which is judged all the same\n",
		);
		expect(result).toContain(`checked-out ${sha} `);
	});

	it.each([
		["passed", {}, {}, 0],
		["failed", { ends: "3\n" }, {}, 3],
		["never installed", {}, { FAKE_INSTALL: "1" }, 95],
	])(
		"leaves no clone and no gate behind a run whose check %s",
		async (_how, files, given, ends) => {
			const on = await kept();
			const sha = await pushed(on, { "change.txt": "a change\n", ...files });

			const { code } = await ran(on, sha, given);

			expect(code).toBe(ends);
			for (const name of ["work", "gate"])
				expect(
					existsSync(join(on.run, name)),
					`${name} is still in the run folder`,
				).toBe(false);
			expect(
				existsSync(join(on.run, "out", "clone.log")),
				"what the clone said was kept",
			).toBe(true);
		},
	);

	it("runs in the folder it was laid in as a run's run.sh, where none is named", async () => {
		const on = await kept();
		const sha = await pushed(on);
		copyFileSync(RUN, join(on.run, "run.sh"));

		const { code, lines } = await ran(
			on,
			sha,
			{ HGATE_FOLDER: "" },
			join(on.run, "run.sh"),
		);

		expect(code).toBe(0);
		expect(lines.at(-1)).toMatch(endedAs(0));
	});
});

describe("hgate-run.sh that can't judge", SLOW, () => {
	it("ends 96 at a commit the origin doesn't hold", async () => {
		const on = await kept();
		await git(on.checkout, "commit", "-q", "--allow-empty", "-m", "kept back");
		const sha = await git(on.checkout, "rev-parse", "HEAD");

		const { code, result, lines } = await ran(on, sha);

		expect(code).toBe(96);
		expect(result).toContain("stopped: the head isn't in the clone\n");
		expect(lines.at(-1)).toMatch(endedAs(96));
	});

	it("ends 96 where the origin can't be cloned", async () => {
		const on = await kept();
		const sha = await pushed(on);

		const { code, result } = await ran(on, sha, {
			HGATE_ORIGIN: `file://${join(on.run, "no-such.git")}`,
		});

		expect(code).toBe(96);
		expect(result).toContain("part clone rc=128\n");
		expect(result).toContain(
			"stopped: the clone failed, out/clone.log says why\n",
		);
	});

	it("ends 96 where main holds no gate to judge with", async () => {
		const on = await kept({ "notes.txt": "no gate here\n" });
		const main = await git(on.checkout, "rev-parse", "HEAD");
		const sha = await pushed(on, {
			"scripts/lent-check.sh": gateOf("the head's"),
		});

		const { code, result } = await ran(on, sha);

		expect(code).toBe(96);
		expect(result).toContain(
			`stopped: main's ${main} holds no gate to judge with\n`,
		);
	});

	it("ends 95 where the dependencies don't install", async () => {
		const on = await kept();
		const sha = await pushed(on);

		const { code, result } = await ran(on, sha, { FAKE_INSTALL: "1" });

		expect(code).toBe(95);
		expect(result).toContain("part install rc=1\n");
		expect(result).toContain(
			"stopped: the install failed, out/install.log's end says why. It loads no pnpmfile and takes no pnpm but this machine's, so a head that needs a pnpmfile or pins another pnpm can't install here\n",
		);
		expect(result).not.toContain("part check");
	});

	it.each([
		["a branch's name", () => "main"],
		["a short id", (sha: string) => sha.slice(0, 12)],
		["an id in capitals", (sha: string) => sha.toUpperCase()],
		["an id with a word after it", (sha: string) => `${sha} x`],
	])(
		"refuses %s as a commit id, and leaves no earlier run's word standing",
		async (_what, said) => {
			const on = await kept();
			const sha = await git(on.checkout, "rev-parse", "HEAD");
			mkdirSync(join(on.run, "out"));
			writeFileSync(join(on.run, "out", "result.txt"), "ended then rc=0\n");

			const { code, err, result } = await ran(on, said(sha));

			expect(code).toBe(99);
			expect(err).toContain("no full commit id");
			expect(result).toBe("");
		},
	);

	it.each(["-x", "a b", "x:y"])(
		"refuses %j as a branch's name",
		async (branch) => {
			const on = await kept();
			const sha = await git(on.checkout, "rev-parse", "HEAD");

			const { code, err } = await ran(on, sha, { BRANCH: branch });

			expect(code).toBe(99);
			expect(err).toContain("no branch's name");
		},
	);

	it("refuses a NET that is neither 1 nor nothing, since either could have been meant", async () => {
		const on = await kept();
		const sha = await pushed(on);

		const { code, err } = await ran(on, sha, { NET: "0" });

		expect(code).toBe(99);
		expect(err).toContain("NET is '0'");
	});

	it("refuses a runtime that is no path", async () => {
		const on = await kept();
		const sha = await pushed(on);

		const { code, err } = await ran(on, sha, { HGATE_RUNTIME: "-r" });

		expect(code).toBe(99);
		expect(err).toContain("HGATE_RUNTIME is '-r'");
	});

	it("refuses to run in the repository's own scripts folder, where it would clone and remove", async () => {
		const on = await kept();
		const sha = await pushed(on);
		const scripts = ownFolder("scripts");
		copyFileSync(RUN, join(scripts, "hgate-run.sh"));
		writeFileSync(join(scripts, "merge-gate.sh"), "# the gate\n");
		mkdirSync(join(scripts, "work"));

		const { code, err } = await ran(
			on,
			sha,
			{ HGATE_FOLDER: "" },
			join(scripts, "hgate-run.sh"),
		);

		expect(code).toBe(99);
		expect(err).toContain("is the repository's own scripts folder");
		expect(
			existsSync(join(scripts, "work")),
			"a folder there was removed",
		).toBe(true);
		expect(existsSync(join(scripts, "out")), "an ./out was made there").toBe(
			false,
		);
	});
});

describe("hgate-run.sh and the runtime pi's hosts are proven on", SLOW, () => {
	it("hands the gate the one the machine's link names, and brings no other", async () => {
		const on = await kept();
		const sha = await pushed(on);
		const runtime = ownFolder("runtime");
		mkdirSync(join(on.state, "pi-host"));
		symlinkSync(runtime, join(on.state, "pi-host", "runtime"));

		const { result } = await ran(on, sha, {
			HGATE_RUNTIME: join(on.run, "another"),
			FAKE_NIX_MAKES: "1",
		});

		expect(result).toContain(`\nruntime ${runtime}\n`);
		expect(result).toContain(`, runtime ${runtime}\n`);
		expect(read(join(on.bin, "nix-words"))).toBe("");
	});

	it("brings the one named where the machine's link names none", async () => {
		const on = await kept();
		const sha = await pushed(on);
		const runtime = join(on.run, "brought");

		const { result } = await ran(on, sha, {
			HGATE_RUNTIME: runtime,
			FAKE_NIX_MAKES: "1",
		});

		expect(read(join(on.bin, "nix-words"))).toBe(`-r ${runtime}\n`);
		expect(result).toContain(`, runtime ${runtime}\n`);
	});

	it("hands on the one named as it is, where the machine already holds it", async () => {
		const on = await kept();
		const sha = await pushed(on);
		const runtime = ownFolder("runtime");

		const { result } = await ran(on, sha, { HGATE_RUNTIME: runtime });

		expect(read(join(on.bin, "nix-words"))).toBe("");
		expect(result).toContain(`, runtime ${runtime}\n`);
	});

	it("says it is missing where none is named, and hands the gate none it was given", async () => {
		const on = await kept();
		const sha = await pushed(on);

		const { code, result } = await ran(on, sha, {
			PI_HOST_RUNTIME: join(on.run, "given"),
		});

		expect(code).toBe(0);
		expect(result).toContain(
			"\nruntime MISSING: this machine's link names none, so the gate refuses a change pi hosts run\n",
		);
		expect(result).toContain(", runtime none\n");
	});

	it("says the one named couldn't be brought, where it couldn't", async () => {
		const on = await kept();
		const sha = await pushed(on);
		const runtime = join(on.run, "no-such-runtime");

		const { result } = await ran(on, sha, { HGATE_RUNTIME: runtime });

		expect(result).toContain(
			`link names none, and ${runtime} couldn't be brought (out/runtime.log says why), so the gate`,
		);
		expect(result).toContain(", runtime none\n");
	});
});

describe("hgate-run.sh under an origin that refuses connections", SLOW, () => {
	it("reads origin again, saying each try, and judges the head", async () => {
		const on = await kept();
		const sha = await pushed(on);

		// The clone's first two tries, and the first two of the branch's fetch.
		const { code, result } = await ran(on, sha, refusing(on.bin, 2));

		expect(code).toBe(0);
		expect(refused(on.bin)).toEqual(["clone", "clone", "fetch", "fetch"]);
		expect(result).toContain(
			"note: git's clone of origin ended 128, try 1 of 4, and is tried again in 0 s\nnote: git's clone of origin ended 128, try 2 of 4, and is tried again in 0 s\npart clone rc=0\nnote: git's fetch of origin ended 128, try 1 of 4, and is tried again in 0 s\nnote: git's fetch of origin ended 128, try 2 of 4, and is tried again in 0 s\nbranch-tip ",
		);
		expect(read(join(on.run, "out", "clone.log"))).toContain(
			"The requested URL returned error: 503",
		);
	});

	it("ends 96 as it did where origin refuses every try", async () => {
		const on = await kept();
		const sha = await pushed(on);

		const { code, result } = await ran(on, sha, refusing(on.bin, 99));

		expect(code).toBe(96);
		expect(refused(on.bin)).toEqual(["clone", "clone", "clone", "clone"]);
		expect(result).toContain(
			"try 3 of 4, and is tried again in 0 s\npart clone rc=128\nstopped: the clone failed, out/clone.log says why\n",
		);
	});

	it("asks once for a branch origin says it doesn't hold", async () => {
		const on = await kept();
		const sha = await pushed(on);

		const { code, result } = await ran(on, sha, {
			...refusing(on.bin, 0),
			BRANCH: "gone",
		});

		expect(code).toBe(0);
		expect(read(join(on.run, "out", "clone.log"))).toContain(
			"couldn't find remote ref refs/heads/gone",
		);
		expect(result).not.toContain("tried again");
	});
});
