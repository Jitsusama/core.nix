/**
 * What a session or the person reads says hypha, and quest less each day.
 *
 * The workflow was the quest system until 16 December 2026, and its
 * words were everywhere a session reads: answers, refusals, prompt
 * lines, skills. Joel, that day: "we also need to rename the quest
 * system, it is not written in mycelial language at all and must
 * change. i was promised that weeks ago." The promise was of 1
 * December, and it died because nothing counted it.
 *
 * So this counts it. quest-is-said.txt lists each file that still says
 * quest, subquest or sidequest where a reader meets it, with how many
 * lines of it do. A file may say it on fewer lines than its line
 * allows, never more, and a file with no line may not say it at all:
 * a head that adds the word fails here, in its own gate, with nobody
 * watching. A file under its line passes, so a head that takes the
 * word out of a file it was in anyway is asked nothing: on 16 December
 * a list that refused such a head lost every race with a main that
 * moved the package each few minutes. Whoever lowers a count lowers
 * its line when they can, and the rename's own heads lower the rest.
 * The rename is done when the list is empty.
 *
 * Counted are the lines a reader meets: in code, a line whose quoted
 * text holds the word among other words, so prose and never an
 * identifier, a path or a key; in a skill or a verb, every line. A
 * comment is for whoever changes the code, and is not counted, nor is
 * the long id `QEST-`, which names every record made before for good.
 */

import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import { describe, expect, it } from "vitest";

const ROOT = join(import.meta.dirname, "..", "..", "..");

/** Where the allowed counts are kept, a path and a count a line. */
const LIST = join(import.meta.dirname, "quest-is-said.txt");

/** The old word, alone or as the kind of one. */
const OLD = /\b(?:sub|side)?quests?\b/i;

/** Quoted text holding the old word among other words: prose. */
const QUOTED_PROSE =
	/(["'`])(?:(?!\1).)*\b(?:sub|side)?quests?\b(?:(?!\1).)*\1/gi;

/**
 * What a template puts in from code, with one level of braces inside
 * it: a value named `quest` there is an identifier, never a word said.
 */
const PUT_IN = /\$\{[^{}]*(?:\{[^{}]*\}[^{}]*)*\}/g;

/**
 * Names that hold the old word and are no prose: the package's own
 * name, which is its log prefix and its config's, and a mesh group's.
 */
const NAMES = /quest-workflow|#quest\//g;

/**
 * Whether a line of code says the old word to a reader. What a
 * template puts in and the names above are read as nothing first, so
 * prose inside a template's own braces is not counted.
 */
function codeSays(told: string): boolean {
	const line = told.replace(PUT_IN, "").replace(NAMES, "");
	const trimmed = line.trimStart();
	if (
		trimmed.startsWith("*") ||
		trimmed.startsWith("//") ||
		trimmed.startsWith("/*") ||
		trimmed.startsWith("import ") ||
		/^\}? ?from ["']/.test(trimmed)
	) {
		return false;
	}
	return [...line.matchAll(QUOTED_PROSE)].some(([quoted]) =>
		quoted.slice(1, -1).trim().includes(" "),
	);
}

/** Every file under `dir` whose name ends as given. */
function filesUnder(dir: string, endings: readonly string[]): string[] {
	const found: string[] = [];
	for (const entry of readdirSync(dir)) {
		if (entry === "node_modules" || entry.startsWith(".")) continue;
		const path = join(dir, entry);
		if (statSync(path).isDirectory()) {
			found.push(...filesUnder(path, endings));
		} else if (endings.some((ending) => entry.endsWith(ending))) {
			found.push(path);
		}
	}
	return found;
}

/** How many lines of each file say the old word, for those that do. */
function said(): Map<string, number> {
	const counts = new Map<string, number>();
	const count = (path: string, says: (line: string) => boolean) => {
		const lines = readFileSync(path, "utf8").split("\n").filter(says);
		if (lines.length > 0) counts.set(relative(ROOT, path), lines.length);
	};
	for (const dir of ["extensions", "lib", "host", "scripts", "packs"]) {
		for (const path of filesUnder(join(ROOT, dir), [".ts", ".mts"])) {
			count(path, codeSays);
		}
	}
	for (const dir of ["skills", "verbs"]) {
		for (const path of filesUnder(join(ROOT, dir), ["SKILL.md", ".md"])) {
			if (path.endsWith("README.md")) continue;
			count(path, (line) => OLD.test(line));
		}
	}
	return counts;
}

/** The counts the list allows, by path. */
function allowed(): Map<string, number> {
	const counts = new Map<string, number>();
	for (const line of readFileSync(LIST, "utf8").split("\n")) {
		if (line.startsWith("#") || line.trim() === "") continue;
		const [path, count] = line.split(" ");
		if (path !== undefined) counts.set(path, Number(count));
	}
	return counts;
}

describe("quest, the word the mycelium replaced", () => {
	const found = said();
	const list = allowed();

	it("is said by no file on more lines than its line allows", () => {
		const over = [...found]
			.filter(([path, count]) => count > (list.get(path) ?? 0))
			.map(
				([path, count]) =>
					`${path} says it on ${count} lines, and may on ${list.get(path) ?? 0}: say hypha, ramus or anastomosis (lib/core/quest/said.ts has each word)`,
			);

		expect(over).toEqual([]);
	});

	it("counts prose a reader meets, and no identifier, path or comment", () => {
		// What a template puts in, written apart so no linter reads one in
		// the plain text of these lines.
		const putIn = (name: string) => ["$", "{", name, "}"].join("");
		const prose = [
			'return refuse("Load a quest first.");',
			"`Quest loaded: ` + id",
			["return `", putIn("id"), " has open work on its quest`;"].join(""),
		];
		const code = [
			'if (kind === "quest") return;',
			'import { x } from "../quest-workflow/state.ts";',
			"// a quest's folder",
			" * Load a quest first.",
			'const dir = join(root, "quest-workflow");',
			["return `", putIn("quest"), " draws on no budget.`;"].join(""),
			[
				"say(`[quest-workflow] a start waits on ",
				putIn("state.questsRoot"),
				"`);",
			].join(""),
			'"its hypha\'s (#quest/5gv2ah, hyphae under it too)"',
		];

		expect([...prose, ...code].filter(codeSays)).toEqual(prose);
	});
});
