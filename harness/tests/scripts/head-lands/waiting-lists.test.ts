/**
 * scripts/head-lands/waiting-lists.sh, which judges three of the
 * repository's waiting lists at what git makes of main and a head
 * before the head's run starts a lane. Run in a clone of an origin
 * whose main holds the three rules' Nix files and lists, with a
 * stand-in for each rule's script (rule-stand-in.sh) that ends as the
 * tree has it end and says what the tree has it say, in the rule's
 * own words.
 */

import { existsSync, mkdirSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { git } from "../../support/git-fixture.ts";
// Imported only to be named, so `--changed` runs this file when the
// program it runs, or the stand-in for the rules, changes alone.
import "../../../scripts/head-lands/waiting-lists.sh";
import "./rule-stand-in.sh";
import {
	type Kept,
	kept,
	keptGone,
	pushed,
	SLOW,
} from "../support/hgate-run.ts";
import { parted } from "../support/merged-run.ts";
import {
	CHECKS,
	HOLDS,
	JOIN,
	LISTS,
	listed,
	NAMES,
	NOTES,
	RULES,
	says,
	scriptOf,
	WAITS,
	WAITS_RED,
	WAITS_SAID,
	withRipgrep,
} from "./support/listed.ts";
import { bash, PACKAGE } from "./support/road.ts";

afterEach(keptGone);

const MINE = { [`${PACKAGE}/mine.txt`]: "a change\n" };
/** What the program says of a rule that holds. */
const holds = (rule: string): string => `lists: ${rule} holds at ${JOIN}`;
/** How it opens what it says of a rule it didn't read, and closes it. */
const unread = (rule: string, since: string): string =>
	`lists: unread: ${rule} wasn't read at ${JOIN}, since ${since}; the run's end judges it as it did`;
/** What stands-alone-holds says of a row passed, a row whose folder is gone and a line under none. */
const HOLDS_SAID = `./${PACKAGE}/lib/x.ts:3:a fir here
${PACKAGE}/lib names what builds on core.nix on 6 lines, and its row holds 4.
The lines above are all of them. A name of what builds on core belongs where
it is built: say the new line in core's own words, or take it out. A row of
${HOLDS}/ is lowered as lines go, never raised.
stands-alone-holds: ${PACKAGE}/old is gone, so its row goes too.
./${PACKAGE}/scripts/y.sh:1:a fir there
The lines above name what builds on core.nix under no row of
${HOLDS}/, and a folder with no row may say
none. A name of what builds on core belongs where it is built: say each line
in core's own words, or take it out. A row is never added for a new line.
`;
/** What the folders' rule says of one that says nothing and two that wait no more. */
const NOTES_SAID = `These folders don't say what they hold: give each a README.md, or an
entry file (home.nix, nixos.nix, checks.nix, package.nix, main.rs, lib.rs
and the like) whose first line is a comment saying what goes in it, or a
line in its parent's README.md opening with its name, as - \`launcher/\`: ...,
or, for a top folder, a line of the map in README.md, as checks/   # ...
  ${PACKAGE}/lib/new
These folders are waiting for a note they now have, or are gone; take
them out of the waiting list in checks.nix:
  ${PACKAGE}/lib/quiet
  other/keymap
`;

/** A clone of an origin whose main holds the three rules, their lists and `more`. */
async function ruled(more: Record<string, string> = {}) {
	const on = await kept({
		[`${PACKAGE}/list.txt`]: "one\n",
		...listed(),
		...more,
	});
	withRipgrep(on.bin);
	return on;
}

/** How the program ended for `head` over `on`'s main, and each line it said. */
async function read(on: Kept, head: string, given: NodeJS.ProcessEnv = {}) {
	const main = await git(on.checkout, "rev-parse", "origin/main");
	const work = join(on.run, "lists");
	const ended = await bash([LISTS, main, head, work], on.checkout, {
		PATH: `${on.bin}:${process.env.PATH ?? ""}`,
		HOME: on.state,
		GIT_CONFIG_GLOBAL: "/dev/null",
		...given,
	});
	return { ...ended, work, lines: ended.out.trimEnd().split("\n") };
}

describe("waiting-lists.sh judging a head whose lists hold", SLOW, () => {
	it("runs each rule's script as its check does, and says each holds", async () => {
		const on = await ruled();
		const head = await pushed(on, MINE);

		const { code, lines, err } = await read(on, head);

		// A stand-in given other than its check gives it ends 3, which
		// is said as unread: so each was given the list and the words
		// its Nix file works out, in an environment holding a path alone.
		expect(lines).toEqual(NAMES.map(holds));
		expect(err).toBe("");
		expect(code).toBe(0);
	});

	it("leaves the clone's files as they were, and takes its folder away", async () => {
		const on = await ruled();
		const head = await pushed(on, MINE);

		const { work } = await read(on, head);

		expect(existsSync(work), "its folder is gone").toBe(false);
		expect(await git(on.checkout, "status", "--porcelain")).toBe("");
	});
});

describe(
	"waiting-lists.sh refusing a head that leaves a list off",
	SLOW,
	() => {
		it("names each entry of stands-alone-waits whose file counts other than it holds, and what to write there", async () => {
			const on = await ruled();
			const head = await pushed(on, says("stands-alone-waits", WAITS_SAID));

			const { code, lines, out } = await read(on, head);

			expect(code).toBe(1);
			expect(lines.slice(-6)).toEqual([
				holds("stands-alone-holds"),
				holds("every-folder-says-what-it-holds"),
				...WAITS_RED,
			]);
			// The rule's own words come first.
			expect(out).toMatch(
				new RegExp(
					`^-- what stands-alone-waits said over ${JOIN}\\nThe lines that name `,
				),
			);
		});

		it("names each row of stands-alone-holds a folder passed or lost, and a line under no row", async () => {
			const on = await ruled();
			const head = await pushed(on, says("stands-alone-holds", HOLDS_SAID));

			const { code, lines } = await read(on, head);

			expect(code).toBe(1);
			expect(lines.slice(-3)).toEqual([
				`lists: red: ${HOLDS}/${PACKAGE}+lib.nix holds 4, and ${JOIN} counts 6 line(s) under ${PACKAGE}/lib that name what builds on core.nix: say 2 of them in core's own words or take them out, since a row is never raised`,
				`lists: red: ${HOLDS}/${PACKAGE}+old.nix holds a row for ${PACKAGE}/old, which ${JOIN} no longer has: delete that file`,
				`lists: red: ${JOIN} names what builds on core.nix under no row of ${HOLDS}/, where a folder with no row may say none: say each such line in core's own words or take it out, as they stand above, since no row is added for a new line`,
			]);
		});

		it("names each folder that waits no more by the list that holds it, and one that says nothing", async () => {
			const on = await ruled();
			const head = await pushed(
				on,
				says("every-folder-says-what-it-holds", NOTES_SAID),
			);

			const { code, lines } = await read(on, head);

			expect(code).toBe(1);
			expect(lines.slice(-3)).toEqual([
				`lists: red: ${NOTES} lists 2 folder(s) still waiting to say what they hold, and ${JOIN} leaves 1 of them waiting: take out the line(s) "${PACKAGE}/lib/quiet", each folder having its note there or being gone`,
				`lists: red: the list \`waiting\` of every-folder-says-what-it-holds in ${CHECKS} holds 1 folder(s), and ${JOIN} leaves 0 of them waiting: take out the line(s) "other/keymap", each folder having its note there or being gone`,
				`lists: red: 1 folder(s) of ${JOIN} say nothing of what they hold, and the list of folders still waiting takes no new one: give each a README.md, or a line of its parent's README.md that opens with its name: ${PACKAGE}/lib/new`,
			]);
		});

		it("reads the lists as the head leaves them, an entry lowered being what the rule is given", async () => {
			const lowered = `${WAITS}/${PACKAGE}+a.txt.nix`;
			const on = await ruled();
			const head = await pushed(on, {
				[lowered]: `{ "${PACKAGE}/a.txt" = 1; }\n`,
			});

			const { code, out } = await read(on, head);

			// The tree's given/ still says 2, so the stand-in ends 3 and
			// says what it was given, which isn't a failure of the rule's.
			expect(code).toBe(0);
			expect(out).toContain(`file:\n${PACKAGE}/a.txt:1\n`);
			expect(out).toContain(
				unread(
					"stands-alone-waits",
					"its script ended 3 in words this doesn't know",
				),
			);
		});
	},
);

describe(
	"waiting-lists.sh refusing no head the run's end would pass",
	SLOW,
	() => {
		it("passes over a rule that fails at main alone too, as main's own red", async () => {
			const on = await ruled(says("stands-alone-waits", WAITS_SAID));
			const head = await pushed(on, MINE);

			const { code, lines } = await read(on, head);

			expect(code).toBe(0);
			expect(lines).toEqual([
				`lists: stands-alone-waits fails at ${JOIN} and at origin's main alone too, which is main's own red and holds no head here: the run's end says whether the head adds to it`,
				holds("stands-alone-holds"),
				holds("every-folder-says-what-it-holds"),
			]);
		});

		it("runs no script the head wrote, and reads the other rules", async () => {
			const moved = scriptOf("stands-alone-waits");
			const on = await ruled();
			const head = await pushed(on, { [moved]: "#!/bin/sh\nexit 1\n" });

			const { code, lines } = await read(on, head);

			expect(code).toBe(0);
			expect(lines).toEqual([
				unread(
					"stands-alone-waits",
					`the head moves ${moved}, and only main's own copy of a rule is run here`,
				),
				holds("stands-alone-holds"),
				holds("every-folder-says-what-it-holds"),
			]);
		});

		it("stands down where a rule's Nix file no longer runs it by a line this knows, naming the line", async () => {
			const file = `${RULES}/every-folder-says-what-it-holds.nix`;
			const on = await ruled();
			const head = await pushed(on, {
				[file]: "  bash ./another-way.sh\n",
				...says("every-folder-says-what-it-holds", NOTES_SAID),
			});

			const { code, lines } = await read(on, head);

			expect(code).toBe(0);
			expect(lines.slice(0, 2)).toEqual(NAMES.slice(0, 2).map(holds));
			expect(lines[2]).toMatch(
				new RegExp(
					`^lists: unread: every-folder-says-what-it-holds wasn't read at ${JOIN}, since ${file} no longer holds the line '  \\$\\{lib\\.getExe bash\\} .*', by which this knows how the rule is run`,
				),
			);
		});

		it("stands down where the words aren't each a plain string, for both rules that count by them", async () => {
			const on = await ruled();
			const head = await pushed(on, {
				[`${RULES}/stands-alone-waits.nix`]: (
					listed()[`${RULES}/stands-alone-waits.nix`] ?? ""
				).replace('"birch tree"', "(more words)"),
			});

			const { code, lines } = await read(on, head);

			const since = `the words of \`leaving\` in ${RULES}/stands-alone-waits.nix aren't each one plain string on a line`;
			expect(code).toBe(0);
			expect(lines).toEqual([
				unread("stands-alone-waits", since),
				unread("stands-alone-holds", since),
				holds("every-folder-says-what-it-holds"),
			]);
		});

		it("stands down where a list holds an entry of another shape", async () => {
			const odd = `${HOLDS}/${PACKAGE}+two.nix`;
			const on = await ruled();
			const head = await pushed(on, {
				[odd]: `{\n  "${PACKAGE}/two" = 1;\n}\n`,
			});

			const { code, lines } = await read(on, head);

			expect(code).toBe(0);
			expect(lines[1]).toBe(
				unread(
					"stands-alone-holds",
					`${odd} is no entry as this reads one, a path and its count on one line`,
				),
			);
		});

		it("stands down where checks.nix gives the folders' rule its list another way", async () => {
			const on = await ruled();
			const head = await pushed(on, {
				[CHECKS]: (listed()[CHECKS] ?? "").replace(
					"      ]\n",
					'      ]\n      ++ [ "one/more" ]\n',
				),
			});

			const { code, lines } = await read(on, head);

			expect(code).toBe(0);
			expect(lines[2]).toBe(
				unread(
					"every-folder-says-what-it-holds",
					`${CHECKS} no longer gives every-folder-says-what-it-holds its list as this reads it: a \`waiting\` of strings, then the harness's list, and the whole tree`,
				),
			);
		});

		it("takes a script's end it doesn't know for no word on the head, showing what it said", async () => {
			const on = await ruled();
			const head = await pushed(on, {
				"says/stands-alone-holds": "ripgrep couldn't search\n",
			});

			const { code, out, lines } = await read(on, head);

			expect(code).toBe(0);
			expect(out).toContain(
				`-- what stands-alone-holds said over ${JOIN}\nripgrep couldn't search\n`,
			);
			expect(lines.at(-2)).toBe(
				unread(
					"stands-alone-holds",
					"its script ended 1 in words this doesn't know",
				),
			);
		});

		it("reads no pattern with a ripgrep that has no PCRE2", async () => {
			const on = await ruled();
			const head = await pushed(on, says("stands-alone-holds", HOLDS_SAID));

			const { code, lines } = await read(on, head, { FAKE_RG: "1" });

			expect(code).toBe(0);
			expect(lines[1]).toBe(
				unread(
					"stands-alone-holds",
					"this machine's ripgrep has no PCRE2, which the rule's patterns are written in",
				),
			);
		});

		it("reads nothing where git can't join the two, which the gate says", async () => {
			const both = `${PACKAGE}/list.txt`;
			const on = await ruled();
			const { head, main } = await parted(
				on,
				{ [both]: "the head's\n" },
				{ [both]: "main's\n" },
			);

			const { code, lines } = await read(on, head);

			expect(code).toBe(0);
			expect(lines).toEqual([
				`lists: unread: git makes no one tree of main ${main} and the head ${head} in this clone (merge-tree ended 1), so no list was read, and the gate says what git couldn't join`,
			]);
		});
	},
);

describe("waiting-lists.sh asked in words of no form", SLOW, () => {
	it("ends 64 for a head that is no commit's whole id", async () => {
		const on = await ruled();

		const { code, err, out } = await read(on, "abc");

		expect(code).toBe(64);
		expect(out).toBe("");
		expect(err).toContain("each a commit's whole id");
	});

	it("ends 64 for a folder that is there already, and leaves it", async () => {
		const on = await ruled();
		const head = await pushed(on, MINE);
		mkdirSync(join(on.run, "lists"));

		const { code, err, work } = await read(on, head);

		expect(code).toBe(64);
		expect(err).toContain("a folder's whole path that isn't there yet");
		expect(existsSync(work), "the folder that was there stays").toBe(true);
	});
});
