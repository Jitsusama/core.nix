/**
 * A merged run, as hgate-run.sh's cases ask one of a kept machine: a
 * main that holds stand-in rules beside its gate, a head and a main
 * that have parted, the run told MERGED=1 at that head, and the line
 * it leaves for the repository's gate.
 */

import { join } from "node:path";
import { git } from "../../support/git-fixture.ts";
// Imported only to be named: the gate and the rules a ruled machine's
// main holds a stand-in for, each by its name.
import "../../../scripts/lent-check.sh";
import "../../../scripts/merged-rules.sh";
import {
	CHECK,
	type Kept,
	kept,
	landed,
	pushed,
	ran,
	read,
} from "./hgate-run.ts";

const MERGED = { MERGED: "1" };

/**
 * merged-rules.sh's stand-in: whose rules ran, the folder they ran in
 * and the tree checked out there, what lay in that folder, and an end
 * the checkout's `ends` file names, said as a pass where it is 0.
 */
export const rulesOf = (whose: string): string =>
	`#!/bin/sh\necho "merged-rules: ${whose} rules ran in $(basename "$PWD") over $(git rev-parse 'HEAD^{tree}')"\nls > "$FAKE_RULES"\nends=$(cat ends 2> /dev/null || echo 0)\n[ "$ends" != 0 ] || echo "merged-rules: passed: the stand-in's"\nexit "$ends"\n`;

/** A dozen lines, enough for git to know the file again once moved. */
export const LONG = `${Array.from({ length: 12 }, (_, at) => `line ${at}`).join("\n")}\n`;

/** What one side brings: files by their paths, or what it does there. */
type Brought = Record<string, string> | ((checkout: string) => Promise<void>);

/** Does in `on`'s checkout what `brought` is, and names what to write. */
async function bring(
	on: Kept,
	brought: Brought,
): Promise<Record<string, string>> {
	if (typeof brought !== "function") return brought;
	await brought(on.checkout);
	return {};
}

/** A kept machine whose main holds the rules beside its gate. */
export const ruled = (more: Record<string, string> = {}) =>
	kept({
		"scripts/lent-check.sh": CHECK,
		"scripts/merged-rules.sh": rulesOf("main's"),
		host: "unowed\n",
		...more,
	});

/** Where the stand-in rules say what lay in the folder they ran in. */
export const lay = (on: Kept): string => join(on.bin, "rules-lay");

/**
 * A head off `on`'s main that holds `mine`, and a main that has moved
 * on from where the head left it by `theirs`: the head, that main,
 * where the head left main, and the tree git makes of the two.
 */
export async function parted(
	on: Kept,
	mine: Brought = { "change.txt": "a change\n" },
	theirs: Brought = { "main.txt": "main's own\n" },
) {
	const left = await git(on.checkout, "rev-parse", "HEAD");
	const head = await pushed(on, await bring(on, mine));
	await git(on.checkout, "checkout", "-q", "--detach", left);
	const main = await landed(on, await bring(on, theirs));
	const made = await git(
		on.checkout,
		"merge-tree",
		"--write-tree",
		"--name-only",
		main,
		head,
	).catch(() => "");
	return { head, main, left, tree: made.split("\n")[0] ?? "" };
}

/** How a run of the merged tree at `head` ended on `on`. */
export const weighed = (
	on: Kept,
	head: string,
	given: NodeJS.ProcessEnv = {},
) => ran(on, head, { ...MERGED, FAKE_RULES: lay(on), ...given });

/** The id git gives the copy of the rules `main` holds under `folder`. */
export const rules = (on: Kept, main: string, folder = ""): Promise<string> =>
	git(on.checkout, "rev-parse", `${main}:${folder}scripts/merged-rules.sh`);

/** The line a run leaves for the repository's gate, or nothing. */
export const line = (on: Kept, head: string): string =>
	read(join(on.run, "out", `merged-${head.slice(0, 8)}.log`));

/**
 * How a run opens the sentence it stops on where main and the head
 * both moved one path, `such`, that nothing of main's speaks for.
 */
export const stoppedAt = (main: string, left: string, such: string): string =>
	`stopped: origin's main ${main} and the head both moved 1 path(s) of the package since the head left main at ${left}, such as ${such}, and the rules alone don't speak for a file two changes made: `;

/** Every one of `paths` holding LONG with its line `over` written by `whose`. */
export const wrote = (paths: string[], over: string, whose: string) =>
	Object.fromEntries(
		paths.map((path) => [path, LONG.replace(over, `${whose} line`)]),
	);

/**
 * A head and a main off `on`'s main that each wrote a line of its own
 * to each of `paths`, which git joins.
 */
export const bothWrote = (on: Kept, ...paths: string[]) =>
	parted(
		on,
		wrote(paths, "line 2", "the head's"),
		wrote(paths, "line 9", "main's"),
	);
