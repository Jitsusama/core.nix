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
import { program } from "./support/gate-there.ts";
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
 * the checkout's `ends` file names, said as a pass where it is 0.
 */
const rulesOf = (whose: string): string =>
	`#!/bin/sh\necho "merged-rules: ${whose} rules ran in $(basename "$PWD") over $(git rev-parse 'HEAD^{tree}')"\nls > "$FAKE_RULES"\nends=$(cat ends 2> /dev/null || echo 0)\n[ "$ends" != 0 ] || echo "merged-rules: passed: the stand-in's"\nexit "$ends"\n`;

/** A dozen lines, enough for git to know the file again once moved. */
const LONG = `${Array.from({ length: 12 }, (_, at) => `line ${at}`).join("\n")}\n`;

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

		it("installs in the checkout of what git makes of the two", async () => {
			const on = await ruled();
			const { head, tree } = await parted(on);
			const at = join(on.bin, "installed-at");

			await weighed(on, head, {
				FAKE_INSTALL_DOES: `git rev-parse 'HEAD^{tree}' > '${at}'`,
			});

			expect(read(at)).toBe(`${tree}\n`);
		});

		it("ends 90 with no line where the rules end 0 and never say they passed", async () => {
			const on = await ruled({
				"scripts/merged-rules.sh": "#!/bin/sh\nexit 0\n",
			});
			const { head } = await parted(on);

			const { code, result } = await weighed(on, head);

			expect(code).toBe(90);
			expect(result).toContain(
				"merged: the rules ended 0 and said no line opening 'merged-rules: passed: ', so what they ran isn't known and no line is left\n",
			);
			expect(line(on, head)).toBe("");
		});

		it("takes out a line the tree's own code left where the rules fail", async () => {
			const on = await ruled({
				"scripts/merged-rules.sh":
					'#!/bin/sh\necho "rc=0" > "../out/merged-$(git rev-parse HEAD^2 | cut -c1-8).log"\nexit 3\n',
			});
			const { head } = await parted(on);

			const { code, result } = await weighed(on, head);

			expect(code).toBe(3);
			expect(result).toContain(
				"merged: no line left in out/, since the run ends 3; out/rules.log says what the rules found\n",
			);
			expect(line(on, head)).toBe("");
		});

		it("writes its line through no link the tree's own code laid at the line's name", async () => {
			const on = await ruled({
				"scripts/merged-rules.sh":
					'#!/bin/sh\nln -s "$FAKE_RULES" "../out/merged-$(git rev-parse HEAD^2 | cut -c1-8).log"\necho "merged-rules: passed: the stand-in\'s"\nexit 0\n',
			});
			const { head, main, tree } = await parted(on);

			const { code } = await weighed(on, head);

			expect(code).toBe(0);
			expect(read(lay(on))).toBe("");
			expect(line(on, head)).toBe(
				`head ${head} main ${main} merged ${tree}\nrules ${await rules(on, main)}\nrc=0\n`,
			);
		});

		it("lays its line in no folder a link at the line's name points at", async () => {
			const on = await ruled({
				"scripts/merged-rules.sh":
					'#!/bin/sh\nmkdir "$FAKE_RULES"\nln -s "$FAKE_RULES" "../out/merged-$(git rev-parse HEAD^2 | cut -c1-8).log"\necho "merged-rules: passed: the stand-in\'s"\nexit 0\n',
			});
			const { head, main, tree } = await parted(on);

			const { code } = await weighed(on, head);

			expect(code).toBe(0);
			expect(readdirSync(lay(on))).toEqual([]);
			expect(line(on, head)).toBe(
				`head ${head} main ${main} merged ${tree}\nrules ${await rules(on, main)}\nrc=0\n`,
			);
		});

		it("ends 1 where the tree's own code laid a folder at the line's name, saying no line was written and the folder lies there still", async () => {
			const on = await ruled({
				"scripts/merged-rules.sh":
					'#!/bin/sh\nmkdir "../out/merged-$(git rev-parse HEAD^2 | cut -c1-8).log"\necho "merged-rules: passed: the stand-in\'s"\nexit 0\n',
			});
			const { head } = await parted(on);
			const named = join(on.run, "out", `merged-${head.slice(0, 8)}.log`);

			const { code, result, lines } = await weighed(on, head);

			expect(code).toBe(1);
			expect(result).toContain(
				"merged: the line couldn't be written in out/, so the run ends 1 though the rules passed\n",
			);
			expect(result).toContain(
				"merged: a file under the line's name lies in out/ still, which the run didn't write and couldn't take out, though the run ends 1\n",
			);
			expect(readdirSync(named), "what the folder at the name holds").toEqual(
				[],
			);
			expect(
				readdirSync(join(on.run, "out")).filter((name) =>
					name.startsWith("merged."),
				),
				"lines left under a name of the run's own",
			).toEqual([]);
			expect(lines.at(-1)).toMatch(endedAs(1));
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
					'#!/bin/sh\necho "# a line more" >> "$0"\necho "merged-rules: passed: the stand-in\'s"\nexit 0\n',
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

describe(
	"hgate-run.sh weighing a path both moved that main's list gives to the rules",
	SLOW,
	() => {
		const LIST = "scripts/both-moved-by-rules.txt";
		/** A machine whose main lists `lines` and holds a dozen lines at each path. */
		const listing = (lines: string[], ...paths: string[]) =>
			ruled({
				[LIST]: `# what the rules alone speak for\n\n${lines.join("\n")}\n`,
				...Object.fromEntries(paths.map((path) => [path, LONG])),
			});
		/** Every one of `paths` with `line` written over by `whose`. */
		const wrote = (paths: string[], line: string, whose: string) =>
			Object.fromEntries(
				paths.map((path) => [path, LONG.replace(line, `${whose} line`)]),
			);
		/** A head and a main that each wrote a line of its own to each path. */
		const bothWrote = (on: Kept, ...paths: string[]) =>
			parted(
				on,
				wrote(paths, "line 2", "the head's"),
				wrote(paths, "line 9", "main's"),
			);
		const stoppedAt = (main: string, left: string, such: string): string =>
			`stopped: origin's main ${main} and the head both moved 1 path(s) of the package since the head left main at ${left}, such as ${such}, and the rules alone don't speak for a file two changes made: `;

		it.each([
			["a README.md in any folder", "docs/README.md", "**/README.md"],
			[
				"a list under tests/package",
				"tests/package/code/waiting.txt",
				"tests/package/**/*.txt",
			],
			["a data file the list names", "data/clocks.json", "data/clocks.json"],
		])(
			"runs main's rules where both moved %s, and says the path",
			async (_kind, path, named) => {
				const on = await listing([named], path);
				const { head, main, tree } = await bothWrote(on, path);

				const { code, result } = await weighed(on, head);

				expect(code).toBe(0);
				expect(result).toContain(
					`merged: origin's main ${main} and the head both moved 1 path(s) that main's ${LIST} gives to the rules alone, each on a line below\nby-rules ${path}\n`,
				);
				expect(result).toContain(
					`merged-rules: main's rules ran in work over ${tree}\n`,
				);
				expect(line(on, head)).toContain(
					`head ${head} main ${main} merged ${tree}\n`,
				);
			},
		);

		it("ends 96 where both moved a data file the list doesn't name, beside a path it does", async () => {
			const on = await listing(
				["**/README.md"],
				"README.md",
				"data/steers.json",
			);
			const { head, main, left } = await bothWrote(
				on,
				"README.md",
				"data/steers.json",
			);

			const { code, result } = await weighed(on, head);

			expect(code).toBe(96);
			expect(result).toContain(stoppedAt(main, left, "data/steers.json"));
			expect(result).not.toContain("by-rules ");
			expect(line(on, head)).toBe("");
		});

		it("reads main's copy of the list and never the head's", async () => {
			const on = await ruled({ "data/steers.json": LONG });
			const { head, main, left } = await parted(
				on,
				{
					[LIST]: "data/steers.json\n",
					...wrote(["data/steers.json"], "line 2", "the head's"),
				},
				wrote(["data/steers.json"], "line 9", "main's"),
			);

			const { code, result } = await weighed(on, head);

			expect(code).toBe(96);
			expect(result).toContain(stoppedAt(main, left, "data/steers.json"));
			expect(line(on, head)).toBe("");
		});

		it.each([
			"/README.md",
			":(glob)**",
			"!README.md",
			"^README.md",
			"data/../README.md",
		])(
			"leaves the whole list unread where a line of it is %s, naming the line",
			async (line) => {
				const on = await listing(["**/README.md", line], "README.md");
				const { head, main, left } = await bothWrote(on, "README.md");

				const { code, result } = await weighed(on, head);

				expect(code).toBe(96);
				expect(result).toContain(
					`unlisted: main's ${LIST} holds the line ${line}, no path under the package since it opens with /, :, ! or ^ or holds .. as a part, so the list gives the rules nothing\n`,
				);
				expect(result).toContain(stoppedAt(main, left, "README.md"));
				expect(result).not.toContain("by-rules ");
			},
		);

		it("ends 96 where git can't join a path the list names", async () => {
			const on = await listing(["**/README.md"], "README.md");
			const { head, main } = await parted(
				on,
				wrote(["README.md"], "line 3", "the head's"),
				wrote(["README.md"], "line 3", "main's"),
			);

			const { code, result } = await weighed(on, head);

			expect(code).toBe(96);
			expect(result).toContain(
				`stopped: git makes no one tree of origin's main ${main} and the head (merge-tree ended 1, `,
			);
			expect(line(on, head)).toBe("");
		});
	},
);

describe("hgate-run.sh refusing to weigh a merged tree", SLOW, () => {
	/** That `on`'s rules never ran and no line was left for `head`. */
	const unweighed = (on: Kept, head: string): void => {
		expect(existsSync(lay(on)), "the rules ran all the same").toBe(false);
		expect(read(join(on.bin, "pnpm-words")), "nothing was installed").toBe("");
		expect(line(on, head)).toBe("");
	};
	/** A stand-in on `on`'s path that fails where its words hold `word`. */
	const failing = (on: Kept, name: string, word: string): void =>
		program(
			on.bin,
			name,
			`#!/bin/sh\nfor word in "$@"; do [ "$word" != "${word}" ] || exit 128; done\nPATH="${process.env.PATH ?? ""}" exec ${name} "$@"\n`,
		);

	it("ends 96 where the head moved a file away that main wrote to, a move being a path gone and a path come", async () => {
		const on = await ruled({ "long.txt": LONG });
		const { head, main, left } = await parted(
			on,
			(checkout) => git(checkout, "mv", "long.txt", "moved.txt").then(),
			{ "long.txt": LONG.replace("line 3", "main's line") },
		);

		const { code, result } = await weighed(on, head);

		expect(code).toBe(96);
		expect(result).toContain(
			`stopped: origin's main ${main} and the head both moved 1 path(s) of the package since the head left main at ${left}, such as long.txt, `,
		);
		unweighed(on, head);
	});

	it("ends 96 where what each moved couldn't be read, taking no list for an empty one", async () => {
		const on = await ruled();
		const same = { "shared.txt": "the same words\n" };
		const { head, main } = await parted(on, same, same);
		failing(on, "comm", "-12");

		const { code, result } = await weighed(on, head);

		expect(code).toBe(96);
		expect(result).toContain(
			`stopped: what origin's main ${main} and the head each moved of the package couldn't be read, out/clone.log may say why, so nothing was weighed\n`,
		);
		unweighed(on, head);
	});

	it("ends 96 where the two share no commit", async () => {
		const on = await ruled();
		const left = await git(on.checkout, "rev-parse", "HEAD");
		await git(on.checkout, "checkout", "-q", "--orphan", "lone");
		await git(on.checkout, "commit", "-q", "-m", "a history of its own");
		await git(on.checkout, "push", "-q", "origin", "HEAD:work");
		const head = await git(on.checkout, "rev-parse", "HEAD");
		await git(on.checkout, "checkout", "-q", "--detach", left);
		const main = await landed(on, { "main.txt": "main's own\n" });

		const { code, result } = await weighed(on, head);

		expect(code).toBe(96);
		expect(result).toContain(
			`stopped: origin's main ${main} and the head share no commit, so the head left main nowhere and nothing was weighed\n`,
		);
		unweighed(on, head);
	});

	it("ends 96 naming the machine, not the head, where git couldn't make the tree", async () => {
		const on = await ruled();
		const { head, main } = await parted(on);
		failing(on, "git", "merge-tree");

		const { code, result } = await weighed(on, head);

		expect(code).toBe(96);
		expect(result).toContain(
			`stopped: git couldn't make a tree of origin's main ${main} and the head (merge-tree ended 128, and out/clone.log holds what it said): that is this machine's git or disk and no fault of the head, so the run is laid again as it is\n`,
		);
		unweighed(on, head);
	});

	it("ends 96 where the install left the checkout at other than what git made", async () => {
		const on = await ruled();
		const { head } = await parted(on);

		const { code, result } = await weighed(on, head, {
			FAKE_INSTALL_DOES: "git checkout -q --detach refs/remotes/origin/main",
		});

		expect(code).toBe(96);
		expect(result).toMatch(
			/\nstopped: the install left the checkout at [0-9a-f]{40}, which isn't what git made of main and the head\n/,
		);
		expect(existsSync(lay(on)), "the rules ran all the same").toBe(false);
		expect(line(on, head)).toBe("");
	});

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
		const holding = (more: Record<string, string> = {}) =>
			kept({
				...more,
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

		it("leaves nothing a whole gate's pass is read from, having run no gate", async () => {
			const on = await holding();
			const { head } = await parted(
				on,
				{ [`${PACKAGE}/change.txt`]: "a change\n" },
				{ [`${PACKAGE}/main.txt`]: "main's own\n" },
			);

			const { code, result } = await weighed(on, head, IN);

			expect(code).toBe(0);
			expect(result).not.toContain("main's gate judged");
			const left = readdirSync(join(on.run, "out")).filter(
				(name) => name.startsWith("gate-") || name.startsWith("rc.txt"),
			);
			expect(left).toEqual([]);
		});

		it("ends 96 where main moved a file into the folder that the head wrote to beside it", async () => {
			const on = await holding({ "tools/long.txt": LONG });
			const { head, main } = await parted(
				on,
				{
					"tools/long.txt": LONG.replace("line 3", "the head's line"),
					[`${PACKAGE}/change.txt`]: "a change\n",
				},
				(checkout) =>
					git(checkout, "mv", "tools/long.txt", `${PACKAGE}/long.txt`).then(),
			);

			const { code, result } = await weighed(on, head, IN);

			expect(code).toBe(96);
			expect(result).toContain(
				`stopped: what git makes of origin's main ${main} and the head holds 1 path(s) of the package as neither left them, such as ${PACKAGE}/long.txt, as where one moved a file over the package's edge and the other wrote to it: the head is made again on main and run whole\n`,
			);
			expect(line(on, head)).toBe("");
		});

		// The path is the tree's own to name, and the result is read a line
		// at a time: a name holding a newline would otherwise open a line
		// of its choosing there, as a merged line's or a part's.
		it("says a path that holds a newline on the one line, so no name opens a line of the result", async () => {
			const named = `${PACKAGE}/long\nmerged-00000000.log: a line of its own\tmaking`;
			const on = await holding({ "tools/long.txt": LONG });
			const { head, main } = await parted(
				on,
				{
					"tools/long.txt": LONG.replace("line 3", "the head's line"),
					[`${PACKAGE}/change.txt`]: "a change\n",
				},
				(checkout) => git(checkout, "mv", "tools/long.txt", named).then(),
			);

			const { code, result } = await weighed(on, head, IN);

			expect(code).toBe(96);
			expect(
				result.split("\n").filter((said) => said.startsWith("merged-")),
				"lines of the result the name opened",
			).toEqual([]);
			expect(result).toContain(
				`stopped: what git makes of origin's main ${main} and the head holds 1 path(s) of the package as neither left them, such as ${PACKAGE}/long merged-00000000.log: a line of its own making, as where`,
			);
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
