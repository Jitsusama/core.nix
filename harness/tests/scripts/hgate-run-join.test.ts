/**
 * hgate-run.sh running the whole gate at what git makes of a main and
 * a head, as a run told MAIN_SHA: the join is made in the run's own
 * clone, main's gate judges it against the main named, and beside the
 * pass the gate leaves lies join.txt, the three ids the repository's
 * own gate makes the join again from. A join git can't make stops the
 * run with the paths that conflict, and no gate. A merged run told a
 * main the same way weighs what git makes of origin's main and that
 * join. Run as hgate-run.test.ts runs the script, against an origin
 * whose main holds a stand-in gate in the package's folder.
 */

import { execFile } from "node:child_process";
import { existsSync, lstatSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { promisify } from "node:util";
import { afterEach, describe, expect, it } from "vitest";
import { git, withoutGitSettings } from "../support/git-fixture.ts";
// Imported only to be named, so `--changed` runs this file when the
// script it runs, its stand-in gate, the gate that one stands in for,
// or the script of main's that writes the pass, changes alone.
import "../../scripts/gate-objects.sh";
import "../../scripts/hgate-run.sh";
import "../../scripts/lent-check.sh";
import "./hgate-run-check.sh";
import {
	CHECK,
	endedAs,
	gateOf,
	JUDGED,
	type Kept,
	kept,
	keptGone,
	landed,
	pushed,
	ran,
	read,
	SLOW,
	told,
} from "./support/hgate-run.ts";

afterEach(keptGone);

const run = promisify(execFile);
const PACKAGE = "pkg";
const IN = { HGATE_PACKAGE: PACKAGE };
/** Main's list of what its gate judges by, and the one path it names. */
const JUDGES = `${PACKAGE}/scripts/judged-by-main.txt`;
const JUDGE = `${PACKAGE}/scripts/gate-objects.sh`;
/** Main's list of the files that decide what a lane runs, and the one it names. */
const LANES = `${PACKAGE}/scripts/lanes-decided-by-main.txt`;
const LANE = `${PACKAGE}/scripts/gate-lanes.sh`;
/** A file of the package both a head and a main write, lines apart. */
const LIST = `${PACKAGE}/list.txt`;
const HEADS = { [LIST]: "the head's\ntwo\nthree\nfour\nfive\n" };
const MAINS = { [LIST]: "one\ntwo\nthree\nfour\nmain's\n" };
const BOTH = "the head's\ntwo\nthree\nfour\nmain's\n";
/** What a head's own code does at the install to leave a join.txt. */
const FORGES = "echo forged > ../../out/join.txt";

/** A kept machine whose main holds the package, and its gate, in a folder. */
const holding = (more: Record<string, string> = {}) =>
	kept({
		[`${PACKAGE}/scripts/lent-check.sh`]: CHECK,
		[JUDGE]: `GATE_FOLDER=${PACKAGE}\n`,
		[JUDGES]: `# What main's gate judges by.\n${JUDGE}\n${LANE}\n`,
		[LANES]: `# What decides a lane's run.\n${LANE}\n`,
		[`${PACKAGE}/package.json`]: "{}\n",
		[LIST]: "one\ntwo\nthree\nfour\nfive\n",
		host: "unowed\n",
		...more,
	});

/**
 * The commit a run makes of `tree`, what git makes of `main` and
 * `head`: the same id wherever it is made, since who made it and when
 * are fixed and nothing signs it. The repository's own gate makes it
 * by these words from join.txt, so they are said here apart from the
 * script's.
 */
async function joinOf(
	on: Kept,
	tree: string,
	main: string,
	head: string,
): Promise<string> {
	const { stdout } = await run(
		"git",
		[
			"commit-tree",
			"--no-gpg-sign",
			tree,
			"-p",
			main,
			"-p",
			head,
			"-m",
			"what git makes of main and the head",
		],
		{
			cwd: on.checkout,
			env: {
				...withoutGitSettings(process.env),
				GIT_CONFIG_GLOBAL: "/dev/null",
				GIT_CONFIG_NOSYSTEM: "1",
				GIT_AUTHOR_NAME: "hgate-run",
				GIT_AUTHOR_EMAIL: "hgate-run@localhost",
				GIT_AUTHOR_DATE: "@0 +0000",
				GIT_COMMITTER_NAME: "hgate-run",
				GIT_COMMITTER_EMAIL: "hgate-run@localhost",
				GIT_COMMITTER_DATE: "@0 +0000",
			},
		},
	);
	return stdout.trim();
}

/**
 * A head off `on`'s main that holds `mine`, and a main that has moved
 * on from where the head left it by `theirs`: the head, that main,
 * the tree git makes of the two and the commit a run makes of it.
 */
async function parted(
	on: Kept,
	mine: Record<string, string> = { [`${PACKAGE}/change.txt`]: "a change\n" },
	theirs: Record<string, string> = { [`${PACKAGE}/main.txt`]: "main's own\n" },
) {
	const left = await git(on.checkout, "rev-parse", "HEAD");
	const head = await pushed(on, mine);
	await git(on.checkout, "checkout", "-q", "--detach", left);
	const main = await landed(on, theirs);
	const made = await git(
		on.checkout,
		"merge-tree",
		"--write-tree",
		"--name-only",
		main,
		head,
	).catch(() => "");
	const tree = made.split("\n")[0] ?? "";
	const joined = tree === "" ? "" : await joinOf(on, tree, main, head);
	return { head, main, left, tree, joined };
}

/** How a run at `head` joined with `main` ended on `on`. */
const joinedRun = (
	on: Kept,
	head: string,
	main: string,
	given: NodeJS.ProcessEnv = {},
) => ran(on, head, { ...IN, MAIN_SHA: main, ...given });

/** What lies in `on`'s out under `name`, or nothing. */
const left = (on: Kept, name: string): string =>
	read(join(on.run, "out", name));

/** That no gate ran on `on`, nothing was installed and no join was left. */
const unjoined = (on: Kept, result: string): void => {
	expect(result, "a gate ran all the same").not.toContain("lent-check-gate:");
	expect(read(join(on.bin, "pnpm-words")), "nothing was installed").toBe("");
	expect(left(on, "join.txt")).toBe("");
	expect(left(on, "rc.txt")).toBe("");
};

describe("hgate-run.sh at what git makes of a main and a head", SLOW, () => {
	it("makes the join, runs main's gate at it against the main named, and leaves join.txt's three lines beside the pass", async () => {
		const on = await holding({
			[`${PACKAGE}/scripts/judged-main.sh`]: JUDGED,
		});
		const { head, main, tree, joined } = await parted(on);
		const inFolder = await git(on.checkout, "rev-parse", `${tree}:${PACKAGE}`);
		const from = `file://${on.bare}`;

		const { code, result, lines } = await joinedRun(on, head, main);

		expect(code).toBe(0);
		expect(result).toContain(
			`join: what git makes of main ${main} and the head ${head} is the tree ${tree}, which stands as the commit ${joined}\n`,
		);
		expect(result).toContain(
			`lent-check-gate: main's gate judged ${joined} against ${main}, `,
		);
		expect(left(on, "join.txt")).toBe(
			`main ${main}\nhead ${head}\ntree ${tree}\n`,
		);
		expect(left(on, `gate-${joined.slice(0, 8)}.log`)).toBe(
			`head ${joined} base ${main} tip none\nthe folder ${PACKAGE}, judged as ${joined} against ${main}\nrc=0\n`,
		);
		expect(left(on, "rc.txt")).toBe("rc=0\n");
		expect(result).toContain(
			`pass gate-${joined.slice(0, 8)}.log: head ${joined} base ${main} tip none\n`,
		);
		expect(result).toContain(
			`join.txt: main ${main} head ${head} tree ${tree}\n`,
		);
		expect(result).toContain(`\ntree ${inFolder} main ${main} `);
		expect(told(on)).toEqual([
			`move in work from ${from}`,
			`record ${inFolder} in work from ${from}`,
			`move in work from ${from}`,
		]);
		expect(result).toMatch(/\ntool git is git version \d+\.\d+/);
		expect(lines.at(-1)).toMatch(endedAs(0));
	});

	it("runs the gate at the tree git made, where a file both wrote holds what each brought, and not at the head", async () => {
		const on = await holding();
		const { head, main, tree } = await parted(on, HEADS, MAINS);
		const at = join(on.bin, "installed-at");
		const lay = join(on.bin, "lay");

		const { code, result } = await joinedRun(on, head, main, {
			FAKE_INSTALL_DOES: `git rev-parse 'HEAD^{tree}' > '${at}'; cat list.txt > '${lay}'`,
		});

		expect(code).toBe(0);
		expect(read(at)).toBe(`${tree}\n`);
		expect(read(lay)).toBe(BOTH);
		expect(result).not.toContain(`main's gate judged ${head} `);
	});

	it("judges against the main named, by that main's gate, though origin's main has moved on since", async () => {
		const on = await holding();
		const { head, main, joined } = await parted(on);
		await landed(on, {
			[`${PACKAGE}/scripts/lent-check.sh`]: gateOf("a later main's"),
		});

		const { code, result } = await joinedRun(on, head, main);

		expect(code).toBe(0);
		expect(result).toContain(
			`lent-check-gate: main's gate judged ${joined} against ${main}, `,
		);
		expect(result).not.toContain("a later main's gate judged");
	});

	it("takes the head by its id where its branch was made again, and says so, for a join alone", async () => {
		const on = await holding();
		const { head, main, tree } = await parted(on);
		await git(on.checkout, "checkout", "-q", "work");
		await git(on.checkout, "commit", "-q", "--amend", "-m", "made again");
		await git(on.checkout, "push", "-q", "--force", "origin", "work");

		const alone = await ran(on, head, IN);
		const { code, result } = await joinedRun(on, head, main);

		expect(alone.code).toBe(96);
		expect(alone.result).toContain("stopped: the head isn't in the clone\n");
		expect(code).toBe(0);
		expect(result).toContain(
			"note: no branch the clone brought holds the head, which origin gave by its id: whoever named it answers for it being one a writer pushed\n",
		);
		expect(left(on, "join.txt")).toBe(
			`main ${main}\nhead ${head}\ntree ${tree}\n`,
		);
	});

	it("leaves join.txt through no link laid at its name", async () => {
		const on = await holding();
		const { head, main, tree } = await parted(on);
		const aimed = join(on.bin, "aimed");

		const { code } = await joinedRun(on, head, main, {
			FAKE_INSTALL_DOES: `ln -s '${aimed}' ../../out/join.txt`,
		});

		expect(code).toBe(0);
		expect(existsSync(aimed), "the link was written through").toBe(false);
		expect(
			lstatSync(join(on.run, "out", "join.txt")).isFile(),
			"join.txt is a file of its own, and no link",
		).toBe(true);
		expect(left(on, "join.txt")).toBe(
			`main ${main}\nhead ${head}\ntree ${tree}\n`,
		);
	});

	it("leaves no join.txt where the check fails, and takes out one the head's own code left", async () => {
		const on = await holding();
		const { head, main } = await parted(on, {
			[`${PACKAGE}/change.txt`]: "a change\n",
			ends: "1\n",
		});

		const { code, result, lines } = await joinedRun(on, head, main, {
			FAKE_INSTALL_DOES: FORGES,
		});

		expect(code).toBe(1);
		expect(left(on, "join.txt")).toBe("");
		expect(result).not.toContain("\njoin.txt: ");
		expect(lines.at(-1)).toMatch(endedAs(1));
	});

	it("leaves no join.txt where the gate passed and left no pass for it to lie beside", async () => {
		const on = await holding();
		const { head, main } = await parted(on, {
			[`${PACKAGE}/change.txt`]: "a change\n",
			nopass: "\n",
		});

		const { code, result } = await joinedRun(on, head, main, {
			FAKE_INSTALL_DOES: FORGES,
		});

		expect(code).toBe(0);
		expect(result).toContain(
			"join: no join.txt is left, since the gate left no pass that ends rc=0 for it to lie beside\n",
		);
		expect(left(on, "join.txt")).toBe("");
	});

	it("leaves no join.txt at a run told no main, though it passed and the head's own code left one", async () => {
		const on = await holding();
		const head = await pushed(on, { [`${PACKAGE}/change.txt`]: "a change\n" });

		const { code } = await ran(on, head, { ...IN, FAKE_INSTALL_DOES: FORGES });

		expect(code).toBe(0);
		expect(left(on, "rc.txt")).toBe("rc=0\n");
		expect(left(on, "join.txt")).toBe("");
	});

	it("ends 95 where the join doesn't install, saying what was installed, and leaves no join.txt", async () => {
		const on = await holding();
		const { head, main } = await parted(on);

		const { code, result } = await joinedRun(on, head, main, {
			FAKE_INSTALL: "1",
			FAKE_INSTALL_DOES: FORGES,
		});

		expect(code).toBe(95);
		expect(result).toContain(
			"can't install here. What was installed is what git made of the main named and the head: where the head's own run installs, a lockfile joined of the two is the likely cause, and the head is made again on main\n",
		);
		expect(left(on, "join.txt")).toBe("");
	});
});

describe("hgate-run.sh stopping at a join git can't make", SLOW, () => {
	it("ends 94 with each path that conflicts, running no gate", async () => {
		const on = await holding();
		const { head, main } = await parted(
			on,
			{
				[`${PACKAGE}/change.txt`]: "the head's\n",
				[`${PACKAGE}/other.txt`]: "the head's\n",
				[`${PACKAGE}/two\nlines.txt`]: "the head's\n",
				[`${PACKAGE}/apart.txt`]: "the head's alone\n",
			},
			{
				[`${PACKAGE}/change.txt`]: "main's\n",
				[`${PACKAGE}/other.txt`]: "main's\n",
				[`${PACKAGE}/two\nlines.txt`]: "main's\n",
			},
		);

		const { code, result, lines } = await joinedRun(on, head, main);

		expect(code).toBe(94);
		expect(result).toContain(
			`stopped: git makes no one tree of main ${main} and the head ${head}, where 3 path(s) conflict, such as ${PACKAGE}/change.txt: out/conflict.txt names each, a line a path, and the head goes back to its writer to be made again on main\n`,
		);
		expect(left(on, "conflict.txt")).toBe(
			`${PACKAGE}/change.txt\n${PACKAGE}/other.txt\n${PACKAGE}/two lines.txt\n`,
		);
		unjoined(on, result);
		expect(lines.at(-1)).toMatch(endedAs(94));
	});

	it("joins by git's own merge alone, whatever driver the head's attributes name", async () => {
		const on = await holding({ [LIST]: "a line\n" });
		const { head, main } = await parted(
			on,
			{
				[`${PACKAGE}/.gitattributes`]: "list.txt merge=union\n",
				[LIST]: "a line\nthe head's\n",
			},
			{ [LIST]: "a line\nmain's\n" },
		);

		const { code, result } = await joinedRun(on, head, main);

		expect(code).toBe(94);
		expect(left(on, "conflict.txt")).toBe(`${LIST}\n`);
		unjoined(on, result);
	});

	/** How a run ended where `count` paths conflict, and their names. */
	async function conflicting(count: number) {
		const on = await holding();
		const names = Array.from(
			{ length: count },
			(_, at) => `${PACKAGE}/f${String(at).padStart(3, "0")}.txt`,
		);
		const each = (whose: string) =>
			Object.fromEntries(names.map((name) => [name, `${whose}\n`]));
		const { head, main } = await parted(on, each("the head's"), each("main's"));
		const { code, result } = await joinedRun(on, head, main);
		return { code, result, names, named: left(on, "conflict.txt") };
	}

	it("names the first 200 paths and counts the rest", async () => {
		const { code, result, names, named } = await conflicting(203);

		expect(code).toBe(94);
		expect(result).toContain("where 203 path(s) conflict, such as ");
		expect(named).toBe(`${names.slice(0, 200).join("\n")}\nmore 3\n`);
	});

	it("names 200 paths and counts none more", async () => {
		const { code, names, named } = await conflicting(200);

		expect(code).toBe(94);
		expect(named).toBe(`${names.join("\n")}\n`);
	});
});

describe("hgate-run.sh refusing a join", SLOW, () => {
	it("ends 96 at a main named that isn't among origin's main's first parents, though main holds it", async () => {
		const on = await holding();
		const side = await pushed(
			on,
			{ [`${PACKAGE}/side.txt`]: "a pull's own\n" },
			"side",
		);
		await git(on.checkout, "checkout", "-q", "--detach", "origin/main");
		await git(on.checkout, "merge", "-q", "--no-ff", "-m", "a landing", side);
		await git(on.checkout, "push", "-q", "origin", "HEAD:main");
		const head = await pushed(on);

		const { code, result } = await joinedRun(on, head, side);

		expect(code).toBe(96);
		expect(result).toContain(
			`stopped: the main named, ${side}, isn't among origin's main's first parents, so it is no main to join the head with\n`,
		);
		unjoined(on, result);
	});

	it("ends 96 where the main named holds the head already", async () => {
		const on = await holding();
		const head = await pushed(on);
		await git(on.checkout, "push", "-q", "origin", "work:main");

		const { code, result } = await joinedRun(on, head, head);

		expect(code).toBe(96);
		expect(result).toContain(
			`stopped: the main named, ${head}, holds the head already, so there is nothing to join\n`,
		);
		unjoined(on, result);
	});

	it("ends 96 where the main named and the head share no commit", async () => {
		const on = await holding();
		const main = await git(on.checkout, "rev-parse", "HEAD");
		await git(on.checkout, "checkout", "-q", "--orphan", "work");
		await git(on.checkout, "commit", "-q", "-m", "a first commit");
		await git(on.checkout, "push", "-q", "origin", "work");
		const head = await git(on.checkout, "rev-parse", "HEAD");

		const { code, result } = await joinedRun(on, head, main);

		expect(code).toBe(96);
		expect(result).toContain(
			`stopped: the main named, ${main}, and the head share no commit, so git joins nothing of the two\n`,
		);
		unjoined(on, result);
	});

	it("ends 96 where the head holds a main past the one named", async () => {
		const on = await holding();
		const named = await git(on.checkout, "rev-parse", "HEAD");
		const past = await landed(on, { [`${PACKAGE}/main.txt`]: "main's\n" });
		const head = await pushed(on);

		const { code, result } = await joinedRun(on, head, named);

		expect(code).toBe(96);
		expect(result).toContain(
			`stopped: the head holds ${past}, a main past the one named, ${named}, whose gate would judge main's own landings since as the head's: the join is with a main the head isn't on yet, as origin's main is\n`,
		);
		unjoined(on, result);
	});

	it("ends 96 where origin's main has moved a file that decides what a lane runs since the main named", async () => {
		const on = await holding();
		const { head, main } = await parted(on);
		const later = await landed(on, { [LANE]: "# Moved since.\n" });

		const { code, result } = await joinedRun(on, head, main);

		expect(code).toBe(96);
		expect(result).toContain(
			`stopped: since the main named, ${main}, origin's main ${later} moved 1 path(s) that decide what a lane runs, such as ${LANE} (${LANES} names them), so the main named's gate runs what main's no longer does: the join is laid again with origin's main\n`,
		);
		unjoined(on, result);
	});

	// A judge that decides no lane may move past the main named: what
	// it judges, a run over what git makes of the newer main and the
	// head judges again. The result says which main it moved since.
	it("joins the head with the main named, saying a judge moved since, where origin's main has since moved a path its gate judges by that decides no lane", async () => {
		const on = await holding();
		const { head, main, tree, joined } = await parted(on);
		const later = await landed(on, {
			[JUDGE]: `GATE_FOLDER=${PACKAGE}\n# Moved since.\n`,
		});

		const { code, result } = await joinedRun(on, head, main);

		expect(code).toBe(0);
		expect(result).toContain(
			`note: judge moved since: ${main}: origin's main ${later} moved 1 path(s) its gate judges by, such as ${JUDGE} (${JUDGES} names them), and none that decides what a lane runs (${LANES} names those), so the join is judged by the main named's gate all the same\n`,
		);
		expect(left(on, "join.txt")).toBe(
			`main ${main}\nhead ${head}\ntree ${tree}\n`,
		);
		expect(result).toContain(
			`pass gate-${joined.slice(0, 8)}.log: head ${joined} base ${main} tip none\n`,
		);
	});

	it("says nothing of a judge where origin's main has moved none since the main named", async () => {
		const on = await holding();
		const { head, main } = await parted(on);
		await landed(on, { [`${PACKAGE}/later.txt`]: "later\n" });

		const { code, result } = await joinedRun(on, head, main);

		expect(code).toBe(0);
		expect(result).not.toContain("judge moved since");
	});

	it("ends 96 at a main named behind origin's main, where that main's list of what decides a lane's run names no path", async () => {
		const on = await holding({ [LANES]: "# Nothing named.\n" });
		const { head, main } = await parted(on);
		const later = await landed(on, { [`${PACKAGE}/later.txt`]: "later\n" });

		const { code, result } = await joinedRun(on, head, main);

		expect(code).toBe(96);
		expect(result).toContain(
			`stopped: origin's main ${later} keeps no list of what decides a lane's run, ${LANES}, or one that names no path, so nothing says the main named, ${main}, runs the lanes main does: the join is laid with origin's main itself\n`,
		);
		unjoined(on, result);
	});

	it("ends 96 on a git that can't keep attributes out of a join", async () => {
		const on = await holding();
		const { head, main } = await parted(on);
		const real = (await run("sh", ["-c", "command -v git"])).stdout.trim();
		writeFileSync(
			join(on.bin, "git"),
			`#!/bin/sh\n[ "$1" != --version ] || { echo "git version 2.41.9"; exit 0; }\nexec '${real}' "$@"\n`,
			{ mode: 0o755 },
		);

		const { code, result } = await joinedRun(on, head, main);

		expect(code).toBe(96);
		expect(result).toContain(
			"stopped: this machine's git, 'git version 2.41.9', can't keep attributes out of what it joins, which needs git 2.42: that is the machine's and no fault of the head, so the run is laid where git is newer\n",
		);
		unjoined(on, result);
	});

	it("ends 99 at a main named by no full commit id, with no earlier join's join.txt left", async () => {
		const on = await holding();
		const { head, main } = await parted(on);
		const earlier = await joinedRun(on, head, main);
		const lay = left(on, "join.txt");

		const { code, err } = await joinedRun(on, head, "main");

		expect(earlier.code).toBe(0);
		expect(lay, "the earlier join left none to take out").not.toBe("");
		expect(code).toBe(99);
		expect(err).toContain(
			`hgate-run: MAIN_SHA is 'main', no full commit id, so nothing judged ${head}.\n`,
		);
		expect(left(on, "join.txt")).toBe("");
	});

	it("ends 99 where a main is named to a net", async () => {
		const on = await holding();
		const { head, main } = await parted(on);

		const { code, err } = await joinedRun(on, head, main, { NET: "1" });

		expect(code).toBe(99);
		expect(err).toContain(
			`hgate-run: MAIN_SHA names a main to join the head with, and a net is of a main already made, so nothing judged ${head}.\n`,
		);
	});

	it("ends 99 where a main is named for a package at its repository's top, which leaves no pass", async () => {
		const on = await holding();
		const { head, main } = await parted(on);

		const { code, err } = await joinedRun(on, head, main, {
			HGATE_PACKAGE: "",
		});

		expect(code).toBe(99);
		expect(err).toContain(
			`hgate-run: MAIN_SHA names a main to join the head with, and a package at its repository's top leaves no pass for a join's word to lie beside, so nothing judged ${head}.\n`,
		);
	});
});

describe("hgate-run.sh weighing main beside a join", SLOW, () => {
	/** merged-rules.sh's stand-in: where it ran, over which tree, and its end. */
	const RULES =
		'#!/bin/sh\necho "merged-rules: main\'s rules ran in $(basename "$PWD") over $(git rev-parse \'HEAD^{tree}\')"\necho "merged-rules: passed: the stand-in\'s"\n';

	/**
	 * A head and the main it is joined with, as `parted` makes them, and
	 * a later main that moved the package beside both: that main, the
	 * tree git makes of it and the join, and the package's tree there.
	 */
	async function movedPast(on: Kept) {
		const { head, main, joined } = await parted(on, HEADS, MAINS);
		const later = await landed(on, {
			[`${PACKAGE}/later.txt`]: "a later main's own\n",
		});
		const tree = await git(
			on.checkout,
			"merge-tree",
			"--write-tree",
			later,
			joined,
		);
		const inFolder = await git(on.checkout, "rev-parse", `${tree}:${PACKAGE}`);
		return { head, main, joined, later, tree, inFolder };
	}

	it("makes the same join and leaves the merged run's line as the join's commit's", async () => {
		const on = await holding({
			[`${PACKAGE}/scripts/merged-rules.sh`]: RULES,
		});
		const { head, main, joined, later, tree, inFolder } = await movedPast(on);
		const rules = await git(
			on.checkout,
			"rev-parse",
			`${later}:${PACKAGE}/scripts/merged-rules.sh`,
		);

		const { code, result } = await joinedRun(on, head, main, {
			MERGED: "1",
			FAKE_INSTALL_DOES: FORGES,
		});

		expect(code).toBe(0);
		expect(result).toContain(`which stands as the commit ${joined}\n`);
		expect(result).toContain(
			`merged: what git makes of origin's main ${later} and the head, which left main at ${main}, is the tree ${tree}\n`,
		);
		expect(result).toContain(
			`merged-rules: main's rules ran in ${PACKAGE} over ${tree}\n`,
		);
		expect(left(on, `merged-${joined.slice(0, 8)}.log`)).toBe(
			`head ${joined} main ${later} merged ${inFolder}\nrules ${rules}\nrc=0\n`,
		);
		expect(left(on, `merged-${head.slice(0, 8)}.log`)).toBe("");
		expect(left(on, "join.txt")).toBe("");
	});

	it("sends whoever asked to the join's own run where origin's main holds the package as the main named does", async () => {
		const on = await holding({
			[`${PACKAGE}/scripts/merged-rules.sh`]: RULES,
		});
		const { head, main } = await parted(on, HEADS, MAINS);

		const { code, result } = await joinedRun(on, head, main, { MERGED: "1" });

		expect(code).toBe(96);
		expect(result).toContain(
			`stopped: origin's main ${main} holds the package as the head left it, so nothing was made of two: the join's own run, told this MAIN_SHA and no MERGED, is the one to ask\n`,
		);
	});

	it("sends the head to be joined with origin's main where that main moved a path the join did", async () => {
		const on = await holding({
			[`${PACKAGE}/scripts/merged-rules.sh`]: RULES,
		});
		const { head, main } = await parted(on, HEADS, MAINS);
		await landed(on, { [LIST]: "one\ntwo\na later main's\nfour\nmain's\n" });

		const { code, result } = await joinedRun(on, head, main, { MERGED: "1" });

		expect(code).toBe(96);
		expect(result).toContain(
			`both moved 1 path(s) of the package since the head left main at ${main}, such as ${LIST}, and the rules alone don't speak for a file two changes made: the head is joined with origin's main as it now is and run whole, by a run told that main as MAIN_SHA, or made again on it\n`,
		);
	});

	it("ends 94 where git can't join the main named and the head, weighing nothing", async () => {
		const on = await holding({
			[`${PACKAGE}/scripts/merged-rules.sh`]: RULES,
		});
		const { head, main } = await parted(
			on,
			{ [`${PACKAGE}/change.txt`]: "the head's\n" },
			{ [`${PACKAGE}/change.txt`]: "main's\n" },
		);

		const { code, result } = await joinedRun(on, head, main, { MERGED: "1" });

		expect(code).toBe(94);
		expect(left(on, "conflict.txt")).toBe(`${PACKAGE}/change.txt\n`);
		expect(result).not.toContain("merged-rules:");
	});
});
