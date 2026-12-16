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
import { existsSync, lstatSync } from "node:fs";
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

const run = promisify(execFile);
const PACKAGE = "pkg";
const IN = { HGATE_PACKAGE: PACKAGE };

/** A kept machine whose main holds the package, and its gate, in a folder. */
const holding = (more: Record<string, string> = {}) =>
	kept({
		[`${PACKAGE}/scripts/lent-check.sh`]: CHECK,
		[`${PACKAGE}/scripts/gate-objects.sh`]: `GATE_FOLDER=${PACKAGE}\n`,
		[`${PACKAGE}/package.json`]: "{}\n",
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
		const on = await holding();
		const { head, main, tree, joined } = await parted(on);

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
		expect(lines.at(-1)).toMatch(endedAs(0));
	});

	it("runs the gate at the tree git made, where what each brought lies, and not at the head", async () => {
		const on = await holding();
		const { head, main, tree } = await parted(on);
		const at = join(on.bin, "installed-at");
		const lay = join(on.bin, "lay");

		const { result } = await joinedRun(on, head, main, {
			FAKE_INSTALL_DOES: `git rev-parse 'HEAD^{tree}' > '${at}'; ls > '${lay}'`,
		});

		expect(read(at)).toBe(`${tree}\n`);
		expect(read(lay).split("\n")).toEqual(
			expect.arrayContaining(["change.txt", "main.txt"]),
		);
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

	it("takes the head by its id where its branch has moved past it", async () => {
		const on = await holding();
		const { head, main, tree } = await parted(on);
		await git(on.checkout, "checkout", "-q", "work");
		await git(on.checkout, "commit", "-q", "--amend", "-m", "made again");
		await git(on.checkout, "push", "-q", "--force", "origin", "work");

		const { code, result } = await joinedRun(on, head, main);

		expect(code).toBe(0);
		expect(result).toContain(
			"note: the branch isn't at the head asked, which is judged all the same\n",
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
			FAKE_INSTALL_DOES: "echo forged > ../../out/join.txt",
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

		const { code, result } = await joinedRun(on, head, main);

		expect(code).toBe(0);
		expect(result).toContain(
			"join: no join.txt is left, since the gate left no pass that ends rc=0 for it to lie beside\n",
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
				[`${PACKAGE}/apart.txt`]: "the head's alone\n",
			},
			{
				[`${PACKAGE}/change.txt`]: "main's\n",
				[`${PACKAGE}/other.txt`]: "main's\n",
			},
		);

		const { code, result, lines } = await joinedRun(on, head, main);

		expect(code).toBe(94);
		expect(result).toContain(
			`stopped: git makes no one tree of main ${main} and the head ${head}, where 2 path(s) conflict, such as ${PACKAGE}/change.txt: out/conflict.txt names each, a line a path, and the head goes back to its writer to be made again on main\n`,
		);
		expect(left(on, "conflict.txt")).toBe(
			`${PACKAGE}/change.txt\n${PACKAGE}/other.txt\n`,
		);
		unjoined(on, result);
		expect(lines.at(-1)).toMatch(endedAs(94));
	});

	it("joins by git's own merge alone, whatever driver the head's attributes name", async () => {
		const on = await holding({ [`${PACKAGE}/list.txt`]: "a line\n" });
		const { head, main } = await parted(
			on,
			{
				[`${PACKAGE}/.gitattributes`]: "list.txt merge=union\n",
				[`${PACKAGE}/list.txt`]: "a line\nthe head's\n",
			},
			{ [`${PACKAGE}/list.txt`]: "a line\nmain's\n" },
		);

		const { code, result } = await joinedRun(on, head, main);

		expect(code).toBe(94);
		expect(left(on, "conflict.txt")).toBe(`${PACKAGE}/list.txt\n`);
		unjoined(on, result);
	});

	it("names the first 200 paths and counts the rest", async () => {
		const on = await holding();
		const names = Array.from(
			{ length: 203 },
			(_, at) => `${PACKAGE}/f${String(at).padStart(3, "0")}.txt`,
		);
		const each = (whose: string) =>
			Object.fromEntries(names.map((name) => [name, `${whose}\n`]));
		const { head, main } = await parted(on, each("the head's"), each("main's"));

		const { code, result } = await joinedRun(on, head, main);

		expect(code).toBe(94);
		expect(result).toContain("where 203 path(s) conflict, such as ");
		expect(left(on, "conflict.txt")).toBe(
			`${names.slice(0, 200).join("\n")}\nmore 3\n`,
		);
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

	it("ends 99 at a main named by no full commit id", async () => {
		const on = await holding();
		const head = await pushed(on);

		const { code, err } = await joinedRun(on, head, "main");

		expect(code).toBe(99);
		expect(err).toContain(
			`hgate-run: MAIN_SHA is 'main', no full commit id, so nothing judged ${head}.\n`,
		);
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
		const { head, main, joined } = await parted(on);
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

		const { code, result } = await joinedRun(on, head, main, { MERGED: "1" });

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
