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
 * watching. The rename is done when the list is empty.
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

/** Whether a line of code says the old word to a reader. */
function codeSays(line: string): boolean {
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

	it("has its list lowered as it is said less", () => {
		// A line left above what its file says is room for the word to
		// come back, so the head that lowers the count lowers the line.
		const stale = [...list]
			.filter(([path, count]) => (found.get(path) ?? 0) < count)
			.map(([path, count]) => {
				const now = found.get(path) ?? 0;
				return now === 0
					? `${path} no longer says it: take its line (${count}) off quest-is-said.txt`
					: `${path} says it on ${now} lines: lower its line from ${count}`;
			});

		expect(stale).toEqual([]);
	});

	it("counts prose a reader meets, and no identifier, path or comment", () => {
		const prose = [
			'return refuse("Load a quest first.");',
			"`Quest loaded: ` + id",
		];
		const code = [
			'if (kind === "quest") return;',
			'import { x } from "../quest-workflow/state.ts";',
			"// a quest's folder",
			" * Load a quest first.",
			'const dir = join(root, "quest-workflow");',
		];

		expect([...prose, ...code].filter(codeSays)).toEqual(prose);
	});
});
