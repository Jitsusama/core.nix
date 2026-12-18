/**
 * No code runs `mycelium` by its bare name: each asks which program
 * the machine's node runs.
 *
 * A process finds `mycelium` by the search path it started with, and a
 * session outlives many builds of it: on 18 December fifteen sessions
 * on one machine ran a build eight days old beside a newer node, and
 * one wrote a share ledger over what newer builds had written. So the
 * package's commands run the program `nodesMycelium` names
 * (lib/mesh/nodes-program.ts), the node's own, and that only helps
 * where it is asked: one call left on the bare name is a command that
 * runs whatever build its session began with.
 *
 * The name is a word in the package's own code only as a folder's
 * under `join`, since a node keeps its state, sockets and logs in
 * folders called by it, or as a word another is compared with. Any
 * other use is read as a program to run, the first word of a call or
 * of a command's words, and fails here unless its file is named below
 * with what the word is there.
 *
 * What it doesn't see: a command written whole in one string, as a
 * line for a shell, and the shell scripts under `scripts/`, which run
 * what the search path of whoever runs them names.
 *
 * It runs under `pnpm check`, a full `pnpm test` and the merge gate,
 * which run tests/package whole. The program's own file is imported so
 * that a change to it reaches this file among its own tests too.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import "../../../lib/mesh/nodes-program.ts";
import { packageFiles } from "./package-files.ts";

const ROOT = join(import.meta.dirname, "..", "..", "..");

/** The package's own code: what runs, not what tests it. */
const CODE = /^(?:lib|host|extensions|scripts|packs)\/.*\.(?:ts|mjs)$/;

/** The name as a word of its own in code, however it is quoted. */
const NAME = /(?:"mycelium"|'mycelium'|`mycelium`)/g;

/** The calls whose words are the parts of a path. */
const JOINS = new Set(["join"]);

/** The files where the name is a word of another kind, and what it is there. */
const OTHER_WORDS: ReadonlyMap<string, string> = new Map([
	[
		"lib/mesh/nodes-program.ts",
		"the program by name, which it runs where a node names none",
	],
	[
		"lib/internal/session/host-holds.ts",
		"the first of the words that join a hosted conversation, kept for a window and said to the person, which outlast the build a node runs today",
	],
	[
		"extensions/quest-workflow/verbs/spawn-held.ts",
		"a program a spawn's command may open with, read and never run",
	],
	[
		"lib/mesh/node-name.ts",
		"the folder a node keeps its name in, joined a line below",
	],
	[
		"lib/internal/fence/fence-node-folders.ts",
		"the folder a Mac's node serves in, joined where the fence lays it",
	],
	[
		"lib/internal/fence/fence-config-home.ts",
		"a folder of the config home the fence keeps",
	],
	[
		"lib/internal/fence/fence-machine-through.ts",
		"the folder a node serves its full socket in, a name no machine's file lets through",
	],
	["lib/internal/carry/timings.ts", "a folder of the carry's timing logs"],
	["lib/mesh/receptor.ts", "a name no receptor's source goes by"],
	["lib/subagent/runpi/room-launch.ts", "a repository a room keeps"],
]);

/** How long a read of every file may take on a busy machine. */
const WALK = { timeout: 60_000 };

/** `text` with each comment's letters blanked, its lines kept. */
function code(text: string): string {
	return text
		.split("\n")
		.map((line) => (/^\s*(?:\/\/|\*|\/\*)/.test(line) ? "" : line))
		.join("\n");
}

/** The name of the call whose words hold the letter at `at`, or nothing. */
function callAround(text: string, at: number): string | undefined {
	let depth = 0;
	for (let i = at - 1; i >= 0; i -= 1) {
		const letter = text[i];
		if (letter === ")") depth += 1;
		else if (letter === "(" && depth > 0) depth -= 1;
		else if (letter === "(") return /([\w$]+)\s*$/.exec(text.slice(0, i))?.[1];
	}
	return undefined;
}

/**
 * The lines of `text`, counted from 1, where the name stands as a
 * program to run: not a part of a path, and not a word compared with.
 */
function bare(text: string): number[] {
	const read = code(text);
	return [...read.matchAll(NAME)]
		.filter(({ index }) => {
			if (JOINS.has(callAround(read, index) ?? "")) return false;
			return !/[!=]==\s*$/.test(read.slice(0, index));
		})
		.map(({ index }) => read.slice(0, index).split("\n").length);
}

describe("the package's commands of mycelium", () => {
	it("tell a program run by its bare name from a folder and a word compared", () => {
		// A matcher that finds nothing passes everything. This is the check
		// that it finds what it is meant to and lets the rest by.
		expect(bare('await exec("mycelium", ["share", quest]);\n')).toEqual([1]);
		expect(bare('execFileSync(\n\t"mycelium",\n\t[verb],\n);\n')).toEqual([2]);
		expect(bare('const words = ["mycelium", "--realm", realm];\n')).toEqual([
			1,
		]);
		expect(bare("spawnSync('mycelium', words);\n")).toEqual([1]);
		expect(bare('const PROGRAM = "mycelium";\n')).toEqual([1]);
		expect(bare('const reader = found ?? "mycelium";\n')).toEqual([1]);
		expect(bare('systemProgram("mycelium");\n')).toEqual([1]);
		expect(bare('readEach(exec, "mycelium", records);\n')).toEqual([1]);
		expect(
			bare(
				[
					'const kept = join(state, "mycelium", "realm");',
					"const socket = join(",
					"\tbase,",
					'\t"mycelium",',
					"\t`${realm}.sock`,",
					");",
					'if (name === "mycelium") return start(args);',
					'const node = taken.kind !== "mycelium";',
					'// A stale one: exec("mycelium", words) ran the old build.',
					' * as `exec("mycelium", words)` would.',
					"await exec(nodesMycelium(), words);",
					'const said = "mycelium share exited 1";',
				].join("\n"),
			),
			"none of these runs it by name",
		).toEqual([]);
	});

	it("run the program the machine's node runs", WALK, () => {
		const files = packageFiles(ROOT)
			.filter((file) => CODE.test(file))
			.map((file) => ({ file, text: readFileSync(join(ROOT, file), "utf8") }));
		expect(files.length, "the package's files of code").toBeGreaterThan(500);

		const found = files
			.filter(({ file }) => !OTHER_WORDS.has(file))
			.flatMap(({ file, text }) => bare(text).map((line) => `${file}:${line}`));
		expect(
			found,
			"each runs mycelium by its bare name: run nodesMycelium() (lib/mesh/nodes-program.ts)",
		).toEqual([]);

		const wordless = [...OTHER_WORDS.keys()].filter(
			(file) => bare(readFileSync(join(ROOT, file), "utf8")).length === 0,
		);
		expect(
			wordless,
			"a file named here holds the word no more, so it comes off the list",
		).toEqual([]);
	});
});
