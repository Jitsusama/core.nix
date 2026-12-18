/**
 * What the merge gate reads of main's own tree by path, rather than
 * of the head it judges, is named in `scripts/judged-by-main.txt`.
 *
 * A gate judges a head by main's copy of its own scripts, of the two
 * rules that count, of their lists and of the helper they import, and
 * names what main's Biome configs and plugins would fault. So for a
 * head that holds all a later main has of the package, a pass made
 * against one main is a pass by the later one's judges only where
 * none of those moved between the two: a path left off is a judge
 * main changed that nothing can say the pass never met. Which of
 * them void a pass made early is the shorter list's to say, the one
 * of what decides a lane's run, which names only paths this one
 * does (`the-gate-lists-what-decides-a-lane.test.ts`); a gate that
 * lets a pass stand across a move of another says so on the pass.
 * This holds the list to the scripts as they stand. Every path merge-gate.sh names
 * for main's copy is on it, and so is every script a kept run runs as
 * main's gate: the folder's shell scripts, and each program one of
 * them runs from the folder it lies in. A kept run lays the folder
 * whole and runs no more of it than that, so a script it only lays,
 * as one that counts what a week cost, is on no line: main changing
 * it changes no judge, and a pass made before stands.
 *
 * The last case is a guard against forgetting, and no fence. Every
 * line of the folder's shell scripts that names main, by one of the
 * names this file knows, is kept whole in `gate-lines-naming-main.txt`
 * beside this: one that changes, or a new one, fails here until the
 * list is weighed against what it reads. A read of main under a name
 * this file doesn't know passes it.
 *
 * The list is read as git reads glob pathspecs from the top of the
 * repository the package is a folder of, one a line, `#` opening a
 * comment, and is asked of a repository made here, so what a line
 * covers is git's word and not this file's.
 *
 * Three reads take in more of main than a path names. merge-gate.sh
 * and gate-objects.sh count over what git makes of main and the head,
 * and host-gate.sh walks main's tree for what a host reaches: for a
 * head beside a change main made, the list answers neither.
 * lent-check-run.sh runs the checkout of the commit the head left
 * main at, to excuse what that commit fails too, which a pass answers
 * for on its third line. The list's opening says what each means for
 * a pass made early.
 *
 * `--changed` runs this file for the four scripts it imports below.
 * A change to another script that names main, or to the list alone,
 * is caught where the whole of tests/package runs, as every gate
 * runs it.
 */

import {
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { wordIn } from "../../scripts/support/gate-folder.ts";
import {
	disposeRepo,
	freshRepo,
	git,
	REAL_GIT_MS,
} from "../../support/git-fixture.ts";
import { packageFiles } from "./package-files.ts";
// Imported only to be named, so `--changed` runs this file when a
// script it reads changes alone.
import "../../../scripts/gate-there-run.sh";
import "../../../scripts/hgate-run.sh";
import "../../../scripts/host-gate.sh";
import "../../../scripts/merge-gate.sh";

const ROOT = join(import.meta.dirname, "..", "..", "..");
const SCRIPTS = join(ROOT, "scripts");
const LIST = join(SCRIPTS, "judged-by-main.txt");
const WEIGHED = join(import.meta.dirname, "gate-lines-naming-main.txt");

/** A gate script's text, as it stands. */
const script = (name: string): string =>
	readFileSync(join(SCRIPTS, name), "utf8");

/** The list's lines that name a path, or none where no list is there. */
function listed(): string[] {
	if (!existsSync(LIST)) return [];
	return readFileSync(LIST, "utf8")
		.split("\n")
		.filter((line) => line !== "" && !line.startsWith("#"));
}

/** `path` of the package as the repository's top names it. */
function fromTop(path: string): string {
	const folder = wordIn();
	return folder === "" ? path : `${folder}/${path}`;
}

/** The words between `NAME=(` and its `)` in `text`, quotes taken off. */
function array(text: string, name: string): string[] {
	const body = new RegExp(`^${name}=\\(([^)]*)\\)`, "m").exec(text)?.[1];
	if (body === undefined) throw new Error(`no array ${name} was found`);
	return body
		.split(/\s+/)
		.map((word) => word.replace(/^['"]|['"]$/g, ""))
		.filter((word) => word !== "");
}

/**
 * The rules merge-gate.sh swaps for main's, each with its list, and
 * those of them that hold settings and so have none.
 */
function counted(): string[] {
	const gate = script("merge-gate.sh");
	const code = /^code=(\S+)$/m.exec(gate)?.[1];
	if (code === undefined) throw new Error("merge-gate.sh names no code=");
	const listed = [
		...gate.matchAll(/^ {2}"\$code\/(\S+) \$code\/(\S+) \w+"$/gm),
	].flatMap((found) => [`${code}/${found[1]}`, `${code}/${found[2]}`]);
	return [
		...array(gate, "settled").map((word) => word.replace("$code", code)),
		...listed,
	];
}

/**
 * The lines of code in the folder's shell scripts that name main, by
 * a name the scripts have for it today, each whole after its script's
 * name. A line that only says something of main to a reader (`say`,
 * `echo`, `printf`, `fail`) is no read and is left.
 */
function namingMain(): string[] {
	const names =
		/\$\{?(?:main_id|asked_main|main|laying|began_on|MAIN_SHA)\b|main_index |\bmain=|origin\/main|origin main|refs\/heads\/main|archive "\$from"/;
	const says = /^(?:say|echo|printf|fail|local out=|")/;
	return readdirSync(SCRIPTS)
		.filter((name) => name.endsWith(".sh"))
		.flatMap((name) =>
			script(name)
				.split("\n")
				.map((line) => line.trim())
				.filter(
					(line) =>
						!line.startsWith("#") && names.test(line) && !says.test(line),
				)
				.map((line) => `${name}: ${line}`),
		)
		.sort();
}

/** The folder's shell scripts, by name. */
const shells = (): string[] =>
	readdirSync(SCRIPTS).filter((name) => name.endsWith(".sh"));

/**
 * The programs a shell script of the folder runs from the folder it
 * lies in, which for a kept run is main's laid copy: one named behind
 * the script's own folder, however the script says that. One named
 * from the working folder is the head's own copy, run where the head
 * is checked out, and is no judge of main's.
 */
function ranBeside(): string[] {
	const beside =
		/(?:\$\(dirname "\$\{BASH_SOURCE\[0\]\}"\)|\$here|\$gate)\/([\w-]+\.(?:ts|mts|mjs|js))\b/g;
	return [
		...new Set(
			shells().flatMap((name) =>
				script(name)
					.split("\n")
					.filter((line) => !line.trim().startsWith("#"))
					.flatMap((line) =>
						[...line.matchAll(beside)].map((found) => found[1]),
					),
			),
		),
	]
		.filter((name) => name !== undefined)
		.sort();
}

/** The lines the list was last weighed against, as the file keeps them. */
const weighed = (): string[] =>
	readFileSync(WEIGHED, "utf8")
		.split("\n")
		.filter((line) => line !== "" && !line.startsWith("#"));

/** Paths the list must cover, by what reads each of main. */
const samples = (): string[] =>
	[
		...counted(),
		...array(script("merge-gate.sh"), "helpers"),
		...array(script("merge-gate.sh"), "config_names").map((name) =>
			name.replace(/^\*\//, "lib/deep/"),
		),
		"plugin.grit",
		"lib/deep/plugin.grit",
		...shells().map((name) => `scripts/${name}`),
		...ranBeside().map((name) => `scripts/${name}`),
		"scripts/judged-by-main.txt",
		"scripts/lanes-decided-by-main.txt",
	].map(fromTop);

/**
 * Paths no line may cover: the package's code, a script the gate lays
 * and never runs, one in a folder under the scripts, and the top's own.
 */
const others = (): string[] => [
	fromTop("scripts/measure.ts"),
	fromTop("scripts/deep/helper.ts"),
	fromTop("lib/internal/other.ts"),
	fromTop("tests/package/code/another.test.ts"),
	fromTop("notes/biome.md"),
	fromTop("lib/biome/json.ts"),
	"scripts-beside/merge-gate.sh",
];

describe("the list of what main's gate reads of main", () => {
	let repo = "";
	let covered = new Set<string>();

	beforeAll(async () => {
		repo = await freshRepo("judged-by-main");
		for (const path of [...samples(), ...others()]) {
			mkdirSync(dirname(join(repo, path)), { recursive: true });
			writeFileSync(join(repo, path), "held\n");
		}
		await git(repo, "add", "-A");
		const lines = listed();
		if (lines.length === 0) return;
		const said = await git(
			repo,
			"ls-files",
			"--",
			...lines.map((line) => `:(top,glob)${line}`),
		);
		covered = new Set(said.split("\n"));
	}, REAL_GIT_MS);

	afterAll(() => {
		disposeRepo(repo);
	});

	it("holds a path, and every line names one under the package's folder", () => {
		const lines = listed();

		expect(lines.length, "the list holds no path").toBeGreaterThan(0);
		expect(
			lines.filter((line) => !line.startsWith(fromTop("")) || /\s/.test(line)),
		).toEqual([]);
	});

	it("names every rule, list and helper merge-gate.sh takes from main", () => {
		const rules = ["rules", "settled"]
			.flatMap((name) => array(script("merge-gate.sh"), name))
			.filter((word) => word.startsWith("$code/"));
		expect(rules.length, "merge-gate.sh's rules").toBeGreaterThan(3);
		expect(counted().length, "each rule and list, read").toBe(rules.length);

		expect(samples().filter((path) => !covered.has(path))).toEqual([]);
	});

	it("names each program a gate script runs from the folder it lies in", () => {
		expect(ranBeside(), "what host-gate.sh walks main's tree by").toContain(
			"host-reach.ts",
		);
		expect(
			ranBeside()
				.map((name) => fromTop(`scripts/${name}`))
				.filter((path) => !covered.has(path)),
		).toEqual([]);
	});

	it("names nothing of the package's code, of a script the gate only lays, or of the repository beside it", () => {
		expect(others().filter((path) => covered.has(path))).toEqual([]);
	});

	// The repository's own gate lets no early pass stand by a list with
	// a line that names no file main holds, since a judge mistyped or
	// renamed would go unread. So a line for a name no file has yet is
	// a list by which nothing stands.
	it(
		"names with every line a file the package holds",
		async () => {
			const held = await freshRepo("judged-by-main-held");
			try {
				for (const file of packageFiles(ROOT)) {
					const path = join(held, fromTop(file));
					mkdirSync(dirname(path), { recursive: true });
					writeFileSync(path, "");
				}
				await git(held, "add", "-A");
				const naming: string[] = [];
				for (const line of listed()) {
					const said = await git(held, "ls-files", "--", `:(top,glob)${line}`);
					if (said.trim() !== "") naming.push(line);
				}

				expect(naming).toEqual(listed());
			} finally {
				disposeRepo(held);
			}
		},
		REAL_GIT_MS,
	);

	it("fails when a line of the gate's scripts that names main changes", () => {
		expect(namingMain()).toEqual(weighed());
	});
});
