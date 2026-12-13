/**
 * hgate-run.sh weighing what git makes of main and a head, as a run
 * told MERGED=1: where main moved the package after the head left it
 * and the two moved no path of it both, main's rules that read the
 * package whole run over the tree git makes of the two, and the run
 * leaves a line of its own that names that tree. Run as
 * hgate-run.test.ts runs the script, against an origin whose main
 * holds stand-ins for its gate and its rules.
 */

import { existsSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { git } from "../support/git-fixture.ts";
// Imported only to be named, so `--changed` runs this file when the
// script it runs, the rules that script starts by their name, the
// gate main must hold for a run to judge at all, or the mover a
// merged run is to tell nothing, changes alone.
import "../../scripts/hgate-run.sh";
import "../../scripts/judged-main.sh";
import "../../scripts/lent-check.sh";
import "../../scripts/merged-rules.sh";
import {
	CHECK,
	endedAs,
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

const MERGED = { MERGED: "1" };

/**
 * merged-rules.sh's stand-in: whose rules ran, the folder they ran in
 * and the tree checked out there, what lay in that folder, and an end
 * the checkout's `ends` file names.
 */
const rulesOf = (whose: string): string =>
	`#!/bin/sh\necho "merged-rules: ${whose} rules ran in $(basename "$PWD") over $(git rev-parse 'HEAD^{tree}')"\nls > "$FAKE_RULES"\nexit "$(cat ends 2> /dev/null || echo 0)"\n`;

/** A kept machine whose main holds the rules beside its gate. */
const ruled = (more: Record<string, string> = {}) =>
	kept({
		"scripts/lent-check.sh": CHECK,
		"scripts/merged-rules.sh": rulesOf("main's"),
		host: "unowed\n",
		...more,
	});

/** Where the stand-in rules say what lay in the folder they ran in. */
const lay = (on: Kept): string => join(on.bin, "rules-lay");

/**
 * A head off `on`'s main that holds `mine`, and a main that has moved
 * on from where the head left it by `theirs`: the head, that main,
 * where the head left main, and the tree git makes of the two.
 */
async function parted(
	on: Kept,
	mine: Record<string, string> = { "change.txt": "a change\n" },
	theirs: Record<string, string> = { "main.txt": "main's own\n" },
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
	return { head, main, left, tree: made.split("\n")[0] ?? "" };
}

/** How a run of the merged tree at `head` ended on `on`. */
const weighed = (on: Kept, head: string, given: NodeJS.ProcessEnv = {}) =>
	ran(on, head, { ...MERGED, FAKE_RULES: lay(on), ...given });

/** The id git gives the copy of the rules `main` holds under `folder`. */
const rules = (on: Kept, main: string, folder = ""): Promise<string> =>
	git(on.checkout, "rev-parse", `${main}:${folder}scripts/merged-rules.sh`);

/** The line a run leaves for the repository's gate, or nothing. */
const line = (on: Kept, head: string): string =>
	read(join(on.run, "out", `merged-${head.slice(0, 8)}.log`));

describe(
	"hgate-run.sh weighing what git makes of main and a head",
	SLOW,
	() => {
		it("runs main's rules over the tree git makes of the two and names it in a line of its own", async () => {
			const on = await ruled();
			const { head, main, left, tree } = await parted(on);

			const { code, result, lines } = await weighed(on, head);

			expect(code).toBe(0);
			expect(result).toContain(
				`merged: what git makes of origin's main ${main} and the head, which left main at ${left}, is the tree ${tree}\n`,
			);
			expect(result).toContain(
				`merged-rules: main's rules ran in work over ${tree}\n`,
			);
			expect(line(on, head)).toBe(
				`head ${head} main ${main} merged ${tree}\nrules ${await rules(on, main)}\nrc=0\n`,
			);
			expect(lines.at(-1)).toMatch(endedAs(0));
		});

		it("runs them where both what main brought and what the head brought lie", async () => {
			const on = await ruled();
			const { head } = await parted(on);

			await weighed(on, head);

			const there = read(lay(on)).split("\n");
			expect(there).toContain("change.txt");
			expect(there).toContain("main.txt");
		});

		it("leaves nothing a whole gate's pass is read from, having run no gate", async () => {
			const on = await ruled();
			const { head } = await parted(on);

			const { code, result } = await weighed(on, head);

			expect(code).toBe(0);
			expect(result).not.toContain("main's gate judged");
			const left = readdirSync(join(on.run, "out")).filter(
				(name) => name.startsWith("gate-") || name.startsWith("rc.txt"),
			);
			expect(left).toEqual([]);
		});

		it("ends as the rules did where they fail, and leaves no line", async () => {
			const on = await ruled();
			const { head } = await parted(on, { ends: "3\n" });

			const { code, result, lines } = await weighed(on, head);

			expect(code).toBe(3);
			expect(result).toMatch(/\npart rules rc=3 began \S+ ended \S+\n/);
			expect(line(on, head)).toBe("");
			expect(lines.at(-1)).toMatch(endedAs(3));
		});

		it("runs main's copy of the rules, whatever the head brings in their place", async () => {
			const on = await ruled();
			const { head } = await parted(on, {
				"scripts/merged-rules.sh": rulesOf("the head's"),
			});

			const { code, result } = await weighed(on, head);

			expect(code).toBe(0);
			expect(result).toContain("merged-rules: main's rules ran in work over ");
			expect(result).not.toContain("the head's rules ran");
		});

		it("ends 97 with no line where the rules wrote to main's gate as they ran", async () => {
			const on = await ruled({
				"scripts/merged-rules.sh":
					'#!/bin/sh\necho "# a line more" >> "$0"\nexit 0\n',
			});
			const { head } = await parted(on);

			const { code, result } = await weighed(on, head);

			expect(code).toBe(97);
			expect(result).toContain("gate CHANGED while the rules ran, from sum ");
			expect(line(on, head)).toBe("");
		});

		it("tells main's judged-main.sh nothing, a merged tree being no main", async () => {
			const on = await ruled({ "scripts/judged-main.sh": JUDGED });
			const { head } = await parted(on);

			const { code } = await weighed(on, head);

			expect(code).toBe(0);
			expect(told(on)).toEqual([]);
		});
	},
);

describe("hgate-run.sh refusing to weigh a merged tree", SLOW, () => {
	/** That `on`'s rules never ran and no line was left for `head`. */
	const unweighed = (on: Kept, head: string): void => {
		expect(existsSync(lay(on)), "the rules ran all the same").toBe(false);
		expect(line(on, head)).toBe("");
	};

	it("ends 96 where main and the head both moved a path, which only a whole gate speaks for", async () => {
		const on = await ruled();
		const same = { "shared.txt": "the same words\n" };
		const { head, main, left } = await parted(on, same, same);

		const { code, result } = await weighed(on, head);

		expect(code).toBe(96);
		expect(result).toContain(
			`stopped: origin's main ${main} and the head both moved 1 path(s) of the package since the head left main at ${left}, such as shared.txt, and the rules alone don't speak for a file two changes made: the head is made again on main and run whole\n`,
		);
		unweighed(on, head);
	});

	it("ends 96 where git makes no one tree of the two", async () => {
		const on = await ruled();
		const { head, main } = await parted(
			on,
			{ "spot/inside.txt": "a folder there\n" },
			{ spot: "a file there\n" },
		);

		const { code, result } = await weighed(on, head);

		expect(code).toBe(96);
		expect(result).toContain(
			`stopped: git makes no one tree of origin's main ${main} and the head (merge-tree ended 1, and out/clone.log holds what it said), so there is nothing to weigh: the head is made again on main and run whole\n`,
		);
		unweighed(on, head);
	});

	it("ends 96 where main holds the package as the head left it, which the head's own run speaks for", async () => {
		const on = await ruled();
		const main = await git(on.checkout, "rev-parse", "HEAD");
		const head = await pushed(on);

		const { code, result } = await weighed(on, head);

		expect(code).toBe(96);
		expect(result).toContain(
			`stopped: origin's main ${main} holds the package as the head left it, so nothing was made of two: the head's own run, told no MERGED, is the one to ask\n`,
		);
		unweighed(on, head);
	});

	it("ends 96 where main holds no rules to run over a merged tree", async () => {
		const on = await kept();
		const { head, main } = await parted(on);

		const { code, result } = await weighed(on, head);

		expect(code).toBe(96);
		expect(result).toContain(
			`stopped: main's ${main} holds no scripts/merged-rules.sh among its gate's scripts, so it has no rules to run over a merged tree: the head is made again on main and run whole\n`,
		);
		unweighed(on, head);
	});

	it.each([
		[
			{ MERGED: "yes" },
			"MERGED is 'yes', neither 1 nor nothing, so nothing judged",
		],
		[
			{ MERGED: "1", NET: "1" },
			"MERGED and NET are both 1, and a run is of a main already made or of what git makes of main and a head, never both, so nothing judged",
		],
	])("ends 99 told %j, judging nothing", async (given, why) => {
		const on = await ruled();
		const { head } = await parted(on);

		const { code, err } = await ran(on, head, {
			FAKE_RULES: lay(on),
			...given,
		});

		expect(code).toBe(99);
		expect(err).toContain(`hgate-run: ${why} ${head}`);
		unweighed(on, head);
	});
});

describe(
	"hgate-run.sh weighing a merged tree where the package is a folder",
	SLOW,
	() => {
		const PACKAGE = "pkg/inner";
		const IN = { HGATE_PACKAGE: PACKAGE };
		/** A kept machine whose main holds the package, gate and rules, there. */
		const holding = () =>
			kept({
				[`${PACKAGE}/scripts/lent-check.sh`]: CHECK,
				[`${PACKAGE}/scripts/merged-rules.sh`]: rulesOf("main's"),
				[`${PACKAGE}/scripts/gate-objects.sh`]: `# The gates' word.\nGATE_FOLDER=${PACKAGE}\n`,
				[`${PACKAGE}/package.json`]: "{}\n",
				"beside.txt": "outside the package\n",
				host: "unowed\n",
			});

		it("runs the rules in the folder and names the folder's tree in what git makes of the two", async () => {
			const on = await holding();
			const { head, main, tree } = await parted(
				on,
				{ [`${PACKAGE}/change.txt`]: "a change\n" },
				{ [`${PACKAGE}/main.txt`]: "main's own\n" },
			);
			const folder = await git(on.checkout, "rev-parse", `${tree}:${PACKAGE}`);

			const { code, result } = await weighed(on, head, IN);

			expect(code).toBe(0);
			expect(result).toContain("merged-rules: main's rules ran in inner over ");
			expect(result).toContain(
				`\npackage ${PACKAGE}, whose tree ${folder} is in what git makes of the two, ${tree}\n`,
			);
			expect(line(on, head)).toBe(
				`head ${head} main ${main} merged ${folder}\nrules ${await rules(on, main, `${PACKAGE}/`)}\nrc=0\n`,
			);
			expect(read(lay(on)).split("\n")).toContain("main.txt");
		});

		it("ends 96 where main moved only what lies beside the folder", async () => {
			const on = await holding();
			const { head, main } = await parted(
				on,
				{ [`${PACKAGE}/change.txt`]: "a change\n" },
				{ "beside.txt": "moved, outside the package\n" },
			);

			const { code, result } = await weighed(on, head, IN);

			expect(code).toBe(96);
			expect(result).toContain(
				`stopped: origin's main ${main} holds the package as the head left it, so nothing was made of two: `,
			);
			expect(line(on, head)).toBe("");
		});

		it("weighs two that both moved a path beside the folder and none within it", async () => {
			const on = await holding();
			const beside = { "beside.txt": "moved the same by both\n" };
			const { head } = await parted(
				on,
				{ [`${PACKAGE}/change.txt`]: "a change\n", ...beside },
				{ [`${PACKAGE}/main.txt`]: "main's own\n", ...beside },
			);

			const { code } = await weighed(on, head, IN);

			expect(code).toBe(0);
			expect(line(on, head)).toMatch(
				/^head \S+ main \S+ merged \S+\nrules [0-9a-f]{40}\nrc=0\n$/,
			);
		});
	},
);
