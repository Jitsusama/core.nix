/**
 * A repository whose waiting lists scripts/head-lands/waiting-lists.sh
 * reads, as its cases and laid-run.sh's stand one up: the three rules'
 * Nix files, each holding the lines the program knows its rule is run
 * by, their lists, and a stand-in for each rule's script, which holds
 * what it is given to what the tree says a check gives it.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
// Imported only to be named: the program, whose text gives each rule's
// lines, and the stand-in every rule here is.
import "../../../../scripts/head-lands/waiting-lists.sh";
import "../rule-stand-in.sh";
import { program } from "../../support/gate-there.ts";
import { PACKAGE } from "./road.ts";

/** The program, where the repository keeps it, and where main does. */
export const LISTS = join(
	import.meta.dirname,
	"..",
	"..",
	"..",
	"..",
	"scripts",
	"head-lands",
	"waiting-lists.sh",
);
export const LISTS_ON_MAIN = `${PACKAGE}/scripts/head-lands/waiting-lists.sh`;
const TEXT = readFileSync(LISTS, "utf8");
const STAND_IN = readFileSync(
	join(import.meta.dirname, "..", "rule-stand-in.sh"),
	"utf8",
);

/** Where the repository keeps the three rules, and their lists. */
export const RULES = "tests/repository";
export const WAITS = `${RULES}/stands-alone-waiting`;
export const HOLDS = `${RULES}/stands-alone-holds-waiting`;
export const NOTES = `${RULES}/every-folder-says-what-it-holds-harness.nix`;
export const CHECKS = `${RULES}/checks.nix`;
/** What the program calls the tree it judges. */
export const JOIN = "what git makes of main and the head";
/** A rule's script, by the rule's name. */
export const scriptOf = (rule: string): string => `${RULES}/${rule}.sh`;

/**
 * The lines of Nix the program knows a rule is run by, as it holds
 * them under `name`, each ended by a newline.
 */
export function wired(name: string): string {
	const opens = TEXT.indexOf(`${name} << 'NIX'`);
	if (opens < 0) throw new Error(`waiting-lists.sh holds no ${name}`);
	const lines = TEXT.slice(TEXT.indexOf("\n", opens) + 1);
	return lines.slice(0, lines.indexOf("\nNIX\n") + 1);
}

/** What a check gives each rule's script beside the tree, as the stand-in says it. */
const GIVEN = {
	"stands-alone-waits": `file:\n${PACKAGE}/a.txt:2\n${PACKAGE}/b c.txt:1\n${PACKAGE}/d.txt:1\nword: oak/elm\nword: birch tree\n`,
	"stands-alone-holds": `file:\n^(?!.*(?i:\\Qoak/elm\\E|\\Qbirch tree\\E)).*(?:\\bfir\\b)\n^(?!.*(?i:\\Qoak/elm\\E|\\Qbirch tree\\E)).*(?:(?<!a)//pine/)\nfile:\n${PACKAGE}/lib:4\n${PACKAGE}/old:2\n`,
	"every-folder-says-what-it-holds": `file:\nother/keymap\n${PACKAGE}/lib/quiet\n${PACKAGE}/tests/quiet\n`,
};

/** The three rules' names. */
export const NAMES = Object.keys(GIVEN);

/** The files of a repository whose three rules the program reads. */
export const listed = (): Record<string, string> => ({
	"lib-outputs.nix": `{\n  everyFolderSaysWhatItHolds =\n${wired("NOTES_GIVEN")}}\n`,
	"tests/rules/waiting.nix": `{ lib }:\nlet\n${wired("ENTRIES_WIRED")}in\n{ }\n`,
	[`${RULES}/stands-alone-waits.nix`]: `let\n  # The words.\n  leaving = [\n    "oak/elm"\n    "birch tree"\n  ];\n${wired("WAITS_WIRED")}in\n{ }\n`,
	[`${RULES}/stands-alone-holds.nix`]: `let\n  names = [\n    ''\\bfir\\b''\n    "(?<!a)//pine/"\n  ];\n${wired("HOLDS_WIRED")}in\n{ }\n`,
	[`${RULES}/every-folder-says-what-it-holds.nix`]: wired("NOTES_WIRED"),
	[CHECKS]: `{\n  every-folder-says-what-it-holds =\n    let\n      waiting = [\n        # A folder of another's.\n        "other/keymap"\n      ]\n      # The harness's own.\n${wired("NOTES_LISTED")}    };\n}\n`,
	[NOTES]: `# The folders waiting.\n[\n  "${PACKAGE}/lib/quiet"\n  "${PACKAGE}/tests/quiet"\n]\n`,
	[`${WAITS}/README.md`]: "# Waiting\n",
	[`${WAITS}/${PACKAGE}+a.txt.nix`]: `{ "${PACKAGE}/a.txt" = 2; }\n`,
	[`${WAITS}/${PACKAGE}+b@c.txt.nix`]: `{ "${PACKAGE}/b c.txt" = 1; }\n`,
	[`${WAITS}/${PACKAGE}+d.txt.nix`]: `{ "${PACKAGE}/d.txt" = 1; }\n`,
	[`${HOLDS}/README.md`]: "# Held\n",
	[`${HOLDS}/${PACKAGE}+lib.nix`]: `{ "${PACKAGE}/lib" = 4; }\n`,
	[`${HOLDS}/${PACKAGE}+old.nix`]: `{ "${PACKAGE}/old" = 2; }\n`,
	...Object.fromEntries(
		Object.entries(GIVEN).flatMap(([rule, given]) => [
			[scriptOf(rule), STAND_IN],
			[`given/${rule}`, given],
		]),
	),
});

/** What the tree has the stand-in for `rule` say, which then ends 1. */
export const says = (rule: string, words: string): Record<string, string> => ({
	[`says/${rule}`]: words,
});

/** A ripgrep on `bin`, which no stand-in runs: it ends as FAKE_RG says, 0 where unsaid. */
export function withRipgrep(bin: string): void {
	program(bin, "rg", `#!/usr/bin/env bash\nexit "\${FAKE_RG:-0}"\n`);
}

/** What stands-alone-waits says of four files whose counts differ, in its own words. */
export const WAITS_SAID = `The lines that name what builds on core.nix, counted by file, differ from
${WAITS}/: \`<\` is the list's, \`>\` the tree's.
A file that says more, or a new one, takes the name out; one that says
fewer lowers its entry there, and deletes it at none. The names, in any
case: oak/elm birch tree
1,3c1,3
< ${PACKAGE}/a.txt:2
< ${PACKAGE}/b c.txt:1
< ${PACKAGE}/d.txt:1
---
> ${PACKAGE}/a.txt:1
> ${PACKAGE}/d.txt:4
> ${PACKAGE}/new.txt:3
`;

/** The line the program says of each of those four. */
export const WAITS_RED = [
	`lists: red: ${WAITS}/${PACKAGE}+a.txt.nix holds 2, and ${JOIN} counts 1 such line(s) in ${PACKAGE}/a.txt: write { "${PACKAGE}/a.txt" = 1; } there`,
	`lists: red: ${WAITS}/${PACKAGE}+b@c.txt.nix holds 1, and ${JOIN} counts no such line in ${PACKAGE}/b c.txt: delete that file`,
	`lists: red: ${WAITS}/${PACKAGE}+d.txt.nix holds 1, and ${JOIN} counts 4 such line(s) in ${PACKAGE}/d.txt: take the name out of the 3 it gained, since an entry is never raised`,
	`lists: red: ${WAITS}/ holds no entry for ${PACKAGE}/new.txt, and ${JOIN} counts 3 line(s) there that name what builds on core.nix: take the name out of each, since no entry is added for a new line`,
];
