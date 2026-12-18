/**
 * hgate-run.sh weighing a path both moved that main's list gives to
 * the tests that reach it, as a run told MERGED=1: once main's rules
 * have passed over the tree git makes of the two, the run runs there
 * every test that reaches such a path, and leaves its line only where
 * they passed, the line counting the test files that did. Run as hgate-run-merged.test.ts runs the script, with
 * a stand-in pnpm (hgate-run-related.sh) whose vitest says what it
 * was asked and reports what the checkout tells it to.
 */

import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { git } from "../support/git-fixture.ts";
// Imported only to be named, so `--changed` runs this file when the
// script it runs, the list that script reads from main, the rules it
// runs first, or the stand-in for the tests it runs after them,
// changes alone.
import "../../scripts/hgate-run.sh";
import "../../scripts/merged-rules.sh";
import "./hgate-run-related.sh";
import { scriptsAtTop } from "./support/gate-folder.ts";
import { program } from "./support/gate-there.ts";
import {
	CHECK,
	endedAs,
	type Kept,
	kept,
	keptGone,
	read,
	SLOW,
} from "./support/hgate-run.ts";
import {
	bothWrote,
	LONG,
	line,
	parted,
	ruled,
	rules,
	rulesOf,
	stoppedAt,
	weighed,
	wrote,
} from "./support/merged-run.ts";

afterEach(keptGone);

const LIST = "scripts/both-moved-by-tests.txt";
const STAND_IN = join(import.meta.dirname, "hgate-run-related.sh");
/** The list as the repository keeps it, which a main hands a run. */
const KEPT = readFileSync(
	join(scriptsAtTop(), "both-moved-by-tests.txt"),
	"utf8",
);

/** Has `on`'s pnpm run the stand-in for the tests. */
function standsIn<At extends Kept>(on: At): At {
	program(on.bin, "pnpm", `#!/usr/bin/env bash\nexec bash ${STAND_IN} "$@"\n`);
	return on;
}

/**
 * A machine whose main keeps `list` for the tests, holds a dozen
 * lines at each of `paths` and `more` beside them, and whose pnpm is
 * the stand-in.
 */
const testing = async (
	paths: string[],
	more: Record<string, string> = {},
	list = KEPT,
) =>
	standsIn(
		await ruled({
			[LIST]: list,
			...Object.fromEntries(paths.map((path) => [path, LONG])),
			...more,
		}),
	);

/** Where the stand-in says what its vitest was asked. */
const asked = (on: Kept): string => join(on.bin, "related-words");

/** How a run of the merged tree at `head` ended, the stand-in told where to speak. */
const tested = (on: Kept, head: string, given: NodeJS.ProcessEnv = {}) =>
	weighed(on, head, { FAKE_RELATED: asked(on), ...given });

/** What the run asks of vitest for `paths` of `on`'s clone, in `folder` of it. */
const words = (on: Kept, paths: string[], folder = ""): string =>
	[
		"exec vitest related --run --project unit --project process",
		"--reporter=default --reporter=json",
		`--outputFile.json=${join(on.run, "out", "related.json")}`,
		...paths.map((path) => join(on.run, "work", folder, path)),
	].join(" ");

/** The line that opens the paths the tests speak for, `count` of them. */
const theirs = (main: string, count: number): string =>
	`merged: origin's main ${main} and the head both moved ${count} path(s) that main's ${LIST} gives to the tests that reach them, each on a line below\n`;

describe(
	"hgate-run.sh weighing a path both moved that main's list gives to its tests",
	SLOW,
	() => {
		it("runs the tests that reach a test both moved, after main's rules and over the same tree, and leaves its line", async () => {
			const path = "tests/lib/thing.test.ts";
			const on = await testing([path], { relates: `passed ${path}\n` });
			const { head, main, tree } = await bothWrote(on, path);

			const { code, result, lines } = await tested(on, head, {
				PI_HOST_WORKERS: "3",
			});

			expect(code).toBe(0);
			expect(result).toContain(`${theirs(main, 1)}by-tests ${path}\n`);
			expect(read(asked(on))).toBe(
				`${words(on, [path])}\nin work over ${tree} after the rules\nworkers untold\n`,
			);
			expect(result).toMatch(/\npart related rc=0 began \S+ ended \S+\n/);
			expect(result).toContain(
				"related: 1 test file(s) that reach the 1 path(s) both moved passed over what git made of the two\n",
			);
			expect(read(join(on.run, "out", "related.log"))).toBe(
				"the stand-in's tests ran\n",
			);
			const ruledBy = await rules(on, main);
			expect(line(on, head)).toBe(
				`head ${head} main ${main} merged ${tree}\nrules ${ruledBy}\ntests 1 rc=0\nrc=0\n`,
			);
			expect(result).toContain(
				`\nmerged-${head.slice(0, 8)}.log: head ${head} main ${main} merged ${tree} rules ${ruledBy} tests 1\n`,
			);
			expect(lines.at(-1)).toMatch(endedAs(0));
		});

		it("counts in its line each test file that passed", async () => {
			const path = "tests/support/machines.ts";
			const on = await testing([path], {
				relates:
					"passed tests/a.test.ts\npassed tests/b.test.ts\npassed tests/c.test.ts\n",
			});
			const { head } = await bothWrote(on, path);

			const { code, result } = await tested(on, head);

			expect(code).toBe(0);
			expect(result).toContain(
				"related: 3 test file(s) that reach the 1 path(s) both moved passed over what git made of the two\n",
			);
			expect(line(on, head)).toMatch(
				/\nrules [0-9a-f]{40}\ntests 3 rc=0\nrc=0\n$/,
			);
		});

		it.each([
			["a helper the tests share", "tests/support/machines.ts"],
			["a file the lanes are set up by", "tests/setup/global.mts"],
			["a reporter", "tests/reporters/slow.mjs"],
			["a file of the library", "lib/thing.ts"],
			["a file of an extension", "extensions/thing/tools.ts"],
		])(
			"runs them where both moved %s, by the list the repository keeps",
			async (_kind, path) => {
				const on = await testing([path]);
				const { head, main } = await bothWrote(on, path);

				const { code, result } = await tested(on, head);

				expect(code).toBe(0);
				expect(result).toContain(`${theirs(main, 1)}by-tests ${path}\n`);
				expect(read(asked(on))).toContain(`${words(on, [path])}\n`);
				expect(line(on, head)).toContain(`head ${head} main ${main} merged `);
				expect(line(on, head)).toMatch(/\ntests 1 rc=0\nrc=0\n$/);
			},
		);

		it.each([
			["a script", "scripts/thing.sh"],
			["a script's program", "scripts/thing.ts"],
			["a page of the library", "lib/thing.page.js"],
			["a module of the library run by its path", "lib/thing.mjs"],
			["a fixture the tests read", "tests/fixtures/said.json"],
			["a rule of the package", "tests/package/code/held.test.ts"],
			["prose among the tests", "tests/README.md"],
		])(
			"ends 96 where both moved %s, which that list gives to no test",
			async (_kind, path) => {
				const on = await testing([path]);
				const { head, main, left } = await bothWrote(on, path);

				const { code, result } = await tested(on, head);

				expect(code).toBe(96);
				expect(result).toContain(
					`${stoppedAt(main, left, path)}the head is made again on main and run whole\n`,
				);
				expect(result).not.toContain("by-tests ");
				expect(existsSync(asked(on)), "no test was run").toBe(false);
				expect(line(on, head)).toBe("");
			},
		);

		it("reads main's copy of the list and never the head's", async () => {
			const path = "tests/a.test.ts";
			const on = standsIn(await ruled({ [path]: LONG }));
			const { head, main, left } = await parted(
				on,
				{ [LIST]: KEPT, ...wrote([path], "line 2", "the head's") },
				wrote([path], "line 9", "main's"),
			);

			const { code, result } = await tested(on, head);

			expect(code).toBe(96);
			expect(result).toContain(stoppedAt(main, left, path));
			expect(existsSync(asked(on)), "no test was run").toBe(false);
		});

		it("leaves a path both lists name to the rules, and runs the tests of the others alone", async () => {
			const [names, test] = ["tests/lists/names.ts", "tests/b.test.ts"];
			const on = await testing([names, test], {
				"scripts/both-moved-by-rules.txt": "tests/lists/**\n",
				relates: `passed ${test}\n`,
			});
			const { head, main } = await bothWrote(on, names, test);

			const { code, result } = await tested(on, head);

			expect(code).toBe(0);
			expect(result).toContain(`\nby-rules ${names}\n`);
			expect(result).toContain(`${theirs(main, 1)}by-tests ${test}\n`);
			expect(result).not.toContain(`by-tests ${names}`);
			expect(read(asked(on))).toContain(`${words(on, [test])}\n`);
			expect(line(on, head)).toMatch(/\ntests 1 rc=0\nrc=0\n$/);
		});

		it.each(["/tests/a.test.ts", "tests/../lib/**"])(
			"leaves the whole list unread where a line of it is %s, naming the line",
			async (unsafe) => {
				const path = "tests/a.test.ts";
				const on = await testing([path], {}, `tests/**/*.ts\n${unsafe}\n`);
				const { head, main, left } = await bothWrote(on, path);

				const { code, result } = await tested(on, head);

				expect(code).toBe(96);
				expect(result).toContain(
					`unlisted: main's ${LIST} holds the line ${unsafe}, no path under the package since it opens with /, :, ! or ^ or holds .. as a part, so the list gives the tests nothing\n`,
				);
				expect(result).toContain(stoppedAt(main, left, path));
				expect(result).not.toContain("by-tests ");
			},
		);

		it("ends 90 where both took the path away, no test having a file to run over", async () => {
			const path = "tests/gone.test.ts";
			const on = await testing([path]);
			/** Takes the path away and brings `brought`, so the two trees differ. */
			const gone = (brought: string) => async (checkout: string) => {
				await git(checkout, "rm", "-q", path);
				writeFileSync(join(checkout, brought), "its own\n");
			};
			const { head } = await parted(on, gone("change.txt"), gone("main.txt"));

			const { code, result } = await tested(on, head);

			expect(code).toBe(90);
			expect(result).toContain(
				`related: what git made of the two holds none of the 1 path(s) main's ${LIST} gives to the tests that reach them, both having taken each away, so no test had a file to run over, the line can count none and none is left: the head is made again on main and run whole\n`,
			);
			expect(existsSync(asked(on)), "no test was run").toBe(false);
			expect(line(on, head)).toBe("");
		});
	},
);

describe(
	"hgate-run.sh leaving no line where the tests of a path both moved judged less than they were given",
	SLOW,
	() => {
		const PATH = "tests/support/machines.ts";
		/** How a run ended where both moved PATH and the checkout holds `more`. */
		const ended = async (more: Record<string, string>, ...paths: string[]) => {
			const on = await testing([PATH, ...paths], more);
			const { head } = await bothWrote(on, PATH, ...paths);
			return { on, head, ...(await tested(on, head)) };
		};

		it("ends as the tests did where one fails, naming it", async () => {
			const { on, head, code, result, lines } = await ended({
				relates: "failed tests/a.test.ts\npassed tests/b.test.ts\n",
				"related-ends": "1\n",
			});

			expect(code).toBe(1);
			expect(result).toMatch(/\npart related rc=1 began \S+ ended \S+\n/);
			expect(result).toContain(
				"\nrelated-failed tests/a.test.ts\nrelated: vitest ended 1 over what git made of the two, where 1 test file(s) that reach a path both moved failed, each on a line above opening 'related-failed ', and out/related.log says how: what the two changes make of those files together is broken, so the head is made again on main and run whole\n",
			);
			expect(result).not.toContain("related-failed tests/b.test.ts");
			expect(result).toContain(
				"merged: no line left in out/, since the run ends 1; out/related.log says what the tests found\n",
			);
			expect(line(on, head)).toBe("");
			expect(lines.at(-1)).toMatch(endedAs(1));
		});

		it("ends as the tests did where they end badly and report no file that failed", async () => {
			const { on, head, code, result } = await ended({
				"related-ends": "1\n",
			});

			expect(code).toBe(1);
			expect(result).toContain(
				"related: vitest ended 1 over what git made of the two and its report names no test file that failed, as where an error rose outside every case or it couldn't start: out/related.log says which, and the run is laid again where the machine failed it, else the head is made again on main and run whole\n",
			);
			expect(result).not.toContain("related-failed ");
			expect(line(on, head)).toBe("");
		});

		it("ends 90 where they end well and their report names a test that failed, naming it", async () => {
			const { on, head, code, result } = await ended({
				relates: "failed tests/a.test.ts\npassed tests/b.test.ts\n",
			});

			expect(code).toBe(90);
			expect(result).toMatch(/\npart related rc=0 began \S+ ended \S+\n/);
			expect(result).toContain(
				"\nrelated-failed tests/a.test.ts\nrelated: vitest ended 0 and its report names 1 test file(s) that reach a path both moved as failed, each on a line above opening 'related-failed ', so its end isn't taken for a pass and no line is left: out/related.log says how they failed, and the head is made again on main and run whole\n",
			);
			expect(result).not.toContain("related-failed tests/b.test.ts");
			expect(line(on, head)).toBe("");
		});

		it("ends 90 where they find no test that reaches the path", async () => {
			const { on, head, code, result } = await ended({
				relates: "nothing\n",
			});

			expect(code).toBe(90);
			expect(result).toContain(
				"related: vitest found no test that reaches any of the 1 path(s) both moved, so nothing judged a file two changes made and no line is left: the head is made again on main and run whole\n",
			);
			expect(line(on, head)).toBe("");
		});

		it("ends 90 where a test that reaches the path ran no case, beside one that passed, naming it", async () => {
			const { on, head, code, result } = await ended({
				relates: "passed tests/a.test.ts\nskipped tests/host/quit.test.ts\n",
			});

			expect(code).toBe(90);
			expect(result).toContain(
				"\nrelated-unrun tests/host/quit.test.ts\nrelated: 1 test file(s) that reach a path both moved ran no case over what git made of the two, each on a line above opening 'related-unrun ', as a host's runs none with no runtime to run on, so they judged nothing of it and no line is left: the head is made again on main and run whole\n",
			);
			expect(result).not.toContain("related-unrun tests/a.test.ts");
			expect(line(on, head)).toBe("");
		});

		it("ends 90 where they end well and leave no report of which ran", async () => {
			const { on, head, code, result } = await ended({ relates: "unsaid\n" });

			expect(code).toBe(90);
			expect(result).toContain(
				"related: vitest ended 0 and left no report of which tests ran (out/related.json), so what ran isn't known and no line is left: out/related.log says what it said, and the run is laid again as it is\n",
			);
			expect(line(on, head)).toBe("");
		});

		it("ends 90 where they find no test in a test both moved, naming it", async () => {
			const page = "tests/core/browser/page.test.ts";
			const { on, head, code, result } = await ended(
				{ relates: "passed tests/a.test.ts\n" },
				page,
			);

			expect(code).toBe(90);
			expect(result).toContain(
				`\nby-tests-unreached ${page}\nrelated: 1 path(s) both moved are tests that vitest ran in neither lane, each on a line above opening 'by-tests-unreached ', as one of the browser's lane is, so nothing judged them and no line is left: the head is made again on main and run whole\n`,
			);
			expect(line(on, head)).toBe("");
		});

		// Both lanes take a test by the one ending `.test.ts`, so a file
		// named as a test under another ending is a test neither runs.
		it.each(["tests/lib/told.test.mts", "tests/lib/told.test.mjs"])(
			"ends 90 where both moved %s, a test by its name that neither lane runs",
			async (told) => {
				const { on, head, code, result } = await ended(
					{ relates: "passed tests/a.test.ts\n" },
					told,
				);

				expect(code).toBe(90);
				expect(result).toContain(`\nby-tests-unreached ${told}\n`);
				expect(line(on, head)).toBe("");
			},
		);

		it("runs no test where main's rules fail", async () => {
			const { on, head, code, result } = await ended({ ends: "3\n" });

			expect(code).toBe(3);
			expect(existsSync(asked(on)), "no test was run").toBe(false);
			expect(result).toContain(
				"merged: no line left in out/, since the run ends 3; out/rules.log says what the rules found\n",
			);
			expect(line(on, head)).toBe("");
		});
	},
);

describe(
	"hgate-run.sh weighing a merged tree whose tests are owed no run",
	SLOW,
	() => {
		/** What the result says where the rules passed and no path both moved is the tests'. */
		const NONE_OWED = `related: main's rules passed and no path both moved is one main's ${LIST} gives to the tests that reach it, so no test was owed a run over what git made of the two and none ran\n`;

		it("says no test was owed a run where the rules passed and the two moved no path both", async () => {
			const on = await testing([]);
			const { head, main, tree } = await parted(on);

			const { code, result } = await tested(on, head);

			expect(code).toBe(0);
			expect(result).toContain(NONE_OWED);
			expect(result).not.toContain("part related ");
			expect(existsSync(asked(on)), "no test was run").toBe(false);
			expect(line(on, head)).toBe(
				`head ${head} main ${main} merged ${tree}\nrules ${await rules(on, main)}\nrc=0\n`,
			);
		});

		it("says it after the rules' part and before what the rules said", async () => {
			const on = await testing([]);
			const { head } = await parted(on);

			const { result } = await tested(on, head);

			expect(result).toMatch(
				/\npart rules rc=0 began \S+ ended \S+\nrelated: main's rules passed and no path both moved .*\nmerged-rules: /,
			);
		});

		it("says nothing of the tests where main's rules fail", async () => {
			const on = await testing([]);
			const { head } = await parted(on, { ends: "3\n" });

			const { code, result } = await tested(on, head);

			expect(code).toBe(3);
			expect(result).not.toContain("related: ");
		});

		it("says nothing of the tests where the rules end 0 and never say they passed", async () => {
			const on = await testing([], {
				"scripts/merged-rules.sh": "#!/bin/sh\nexit 0\n",
			});
			const { head } = await parted(on);

			const { code, result } = await tested(on, head);

			expect(code).toBe(90);
			expect(result).not.toContain("related: ");
		});

		it("says nothing so where a path both moved is the tests', which then say what they found", async () => {
			const path = "tests/lib/thing.test.ts";
			const on = await testing([path], { relates: `passed ${path}\n` });
			const { head } = await bothWrote(on, path);

			const { result } = await tested(on, head);

			expect(result).not.toContain(NONE_OWED);
			expect(result).toContain("related: 1 test file(s) that reach ");
		});
	},
);

describe(
	"hgate-run.sh weighing a path both moved that its tests speak for, where the package is a folder",
	SLOW,
	() => {
		const PACKAGE = "pkg/inner";
		const IN = { HGATE_PACKAGE: PACKAGE };
		/** A kept machine whose main holds the package, its gate, rules and list, there. */
		const holding = async (paths: string[], relates: string) =>
			standsIn(
				await kept({
					[`${PACKAGE}/scripts/lent-check.sh`]: CHECK,
					[`${PACKAGE}/scripts/merged-rules.sh`]: rulesOf("main's"),
					[`${PACKAGE}/scripts/gate-objects.sh`]: `# The gates' word.\nGATE_FOLDER=${PACKAGE}\n`,
					[`${PACKAGE}/${LIST}`]: KEPT,
					[`${PACKAGE}/package.json`]: "{}\n",
					[`${PACKAGE}/relates`]: relates,
					...Object.fromEntries(paths.map((path) => [path, LONG])),
					host: "unowed\n",
				}),
			);

		it("runs the tests in the folder, naming each path from the repository's top", async () => {
			const path = `${PACKAGE}/tests/a.test.ts`;
			const on = await holding([path], "passed tests/a.test.ts\n");
			const { head, main, tree } = await bothWrote(on, path);

			const { code, result } = await tested(on, head, IN);

			expect(code).toBe(0);
			expect(result).toContain(`${theirs(main, 1)}by-tests ${path}\n`);
			expect(read(asked(on))).toBe(
				`${words(on, ["tests/a.test.ts"], PACKAGE)}\nin inner over ${tree} after the rules\nworkers untold\n`,
			);
			expect(line(on, head)).toContain(`head ${head} main ${main} merged `);
			expect(line(on, head)).toMatch(/\ntests 1 rc=0\nrc=0\n$/);
		});

		it("ends 96 where both moved a rule of the package there", async () => {
			const path = `${PACKAGE}/tests/package/code/held.test.ts`;
			const on = await holding([path], "passed tests/a.test.ts\n");
			const { head, main, left } = await bothWrote(on, path);

			const { code, result } = await tested(on, head, IN);

			expect(code).toBe(96);
			expect(result).toContain(stoppedAt(main, left, path));
			expect(existsSync(asked(on)), "no test was run").toBe(false);
		});
	},
);
