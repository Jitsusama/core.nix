/**
 * What the merge gate reads of main's own tree by path, rather than
 * of the head it judges, is named in `scripts/judged-by-main.txt`.
 *
 * A gate judges a head by main's copy of its own scripts, of the two
 * rules that count, of their lists and of the helper they import, and
 * names what main's Biome configs and plugins would fault. So for a
 * head that holds all a later main has of the package, a pass made
 * against one main is a pass against the later one only where none of
 * those moved between the two, which the repository's own gate is to
 * ask of the list before it lets a pass made early stand: a path left
 * off is a judge main changed that the pass never met. This holds the
 * list to the scripts as they stand. Every path merge-gate.sh names
 * for main's copy is on it, every script a kept run lays as main's
 * gate is on it, and every line of the folder's shell scripts that
 * names main is pinned whole: one that changes, or a new one, fails
 * here until the list is weighed against what it reads.
 *
 * The list is read as git reads glob pathspecs from the top of the
 * repository the package is a folder of, one a line, `#` opening a
 * comment, and is asked of a repository made here, so what a line
 * covers is git's word and not this file's.
 *
 * Three reads take in main's whole tree and no path names them:
 * merge-gate.sh and gate-objects.sh judge what git makes of main and
 * the head, host-gate.sh walks main's tree for what a host reaches,
 * and lent-check-run.sh runs the checkout of the commit the head was
 * cut from to excuse what that commit fails too. The list's opening
 * says what each means for a pass made early.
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
// Imported only to be named, so `--changed` runs this file when a
// script it reads changes alone.
import "../../../scripts/gate-there-run.sh";
import "../../../scripts/hgate-run.sh";
import "../../../scripts/host-gate.sh";
import "../../../scripts/merge-gate.sh";

const SCRIPTS = join(import.meta.dirname, "..", "..", "..", "scripts");
const LIST = join(SCRIPTS, "judged-by-main.txt");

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

/** The rules merge-gate.sh swaps for main's, each with its list. */
function counted(): string[] {
	const gate = script("merge-gate.sh");
	const code = /^code=(\S+)$/m.exec(gate)?.[1];
	if (code === undefined) throw new Error("merge-gate.sh names no code=");
	return [
		...gate.matchAll(/^ {2}"\$code\/(\S+) \$code\/(\S+) \w+"$/gm),
	].flatMap((found) => [`${code}/${found[1]}`, `${code}/${found[2]}`]);
}

/**
 * The lines of code in the folder's shell scripts that name main, by
 * any name a script has for it, each after its script's name and up
 * to where its errors go. A line that only says something of main to
 * a reader (`say`, `echo`, `printf`, `fail`) is no read and is left.
 */
function namingMain(): string[] {
	const names =
		/\$\{?(?:main_id|asked_main|main|laying)\b|main_index |origin\/main|archive "\$from"/;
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
				.map((line) => `${name}: ${line.replace(/\s+2>.*$/, "")}`),
		)
		.sort();
}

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
		"scripts/merge-gate.sh",
		"scripts/deep/helper.ts",
		"scripts/judged-by-main.txt",
	].map(fromTop);

/** Paths no line may cover: the package's code, and the top's own. */
const others = (): string[] => [
	fromTop("lib/internal/other.ts"),
	fromTop("tests/package/code/another.test.ts"),
	fromTop("notes/biome.json.md"),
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
		const rules = array(script("merge-gate.sh"), "rules").filter((word) =>
			word.startsWith("$code/"),
		);
		expect(rules.length, "merge-gate.sh's rules").toBeGreaterThan(3);
		expect(counted().length, "each rule and list, read").toBe(rules.length);

		expect(samples().filter((path) => !covered.has(path))).toEqual([]);
	});

	it("names nothing of the package's code or of the repository beside it", () => {
		expect(others().filter((path) => covered.has(path))).toEqual([]);
	});

	it("is weighed against every line of the gate's scripts that names main", () => {
		expect(namingMain()).toEqual([
			"gate-objects.sh: asked_main=$main_id",
			'gate-objects.sh: if ! cut=$(stored -c core.commitGraph=false merge-base "$main_id" "$head_id"); then',
			'gate-objects.sh: if ! holds "$main_id" "refs/gate/commits/$main_id"; then',
			'gate-objects.sh: if ! of_main=$(folder_of "$main_id"); then',
			'gate-objects.sh: if ! { holds "$main_id" "refs/gate/commits/$main_id" && whole "$main_id"; }; then',
			'gate-objects.sh: if ! { holds "$main_id" "refs/gate/commits/$main_id" && whole "$main_id"; }; then',
			'gate-objects.sh: if [[ $against != "$main_id" ]]; then',
			"gate-objects.sh: if [[ -z $main_id ]]; then",
			'gate-objects.sh: lands=$(merged_of "$main_id" "$head_id") || landed=$?',
			'gate-objects.sh: said+=$\'\\n\'$(fetched signing_in "$url" "$main_id" "refs/gate/commits/$main_id" again',
			'gate-objects.sh: said=$(fetched signing_in "$url" "$main_id" "refs/gate/commits/$main_id"',
			'gate-there-run.sh: elif ! git cat-file -e "$main:scripts/merge-gate.sh"',
			"gate-there-run.sh: from=$main",
			"gate-there-run.sh: from=$main:$folder",
			'gate-there-run.sh: git -C "$tree/head" archive "$from" scripts | tar -x -C "$tree/gate"',
			'gate-there-run.sh: if ! git cat-file -e "$main:$folder/scripts/merge-gate.sh"',
			'hgate-run.sh: [[ $(package_tree "$main") != "$was" ]] || {',
			'hgate-run.sh: [[ -z $laying ]] || ! git cat-file -e "$laying:scripts/lent-check.sh"',
			"hgate-run.sh: from=$main",
			'hgate-run.sh: git archive "$laying" scripts',
			'hgate-run.sh: git commit-tree --no-gpg-sign "$made" -p "$main" -p "$HEAD_SHA" \\',
			"hgate-run.sh: git fetch --quiet --no-tags origin '+refs/heads/main:refs/remotes/origin/main' >> ../out/clone.log",
			'hgate-run.sh: git merge-base --is-ancestor "$HEAD_SHA" refs/remotes/origin/main',
			"hgate-run.sh: git rev-list --first-parent refs/remotes/origin/main",
			'hgate-run.sh: git update-ref refs/remotes/origin/main "$before"',
			'hgate-run.sh: if [[ -n $new ]] && printf \'head %s main %s merged %s\\nrules %s\\nrc=0\\n\' "$HEAD_SHA" "$main" "$judging" "$ruled_by" > "$new" && mv -fT "$new" "$line" && [[ -f $line && ! -L $line ]]; then',
			'hgate-run.sh: if word=$(git cat-file blob "$laying:scripts/gate-objects.sh"',
			'hgate-run.sh: made=$(bare merge-tree --write-tree "$main" HEAD',
			"hgate-run.sh: main=$(git rev-parse --verify --quiet refs/remotes/origin/main)",
			'hgate-run.sh: parted=$(bare merge-base "$main" HEAD',
			'hgate-run.sh: ruled_by=$(git rev-parse --verify --quiet "$laying:scripts/merged-rules.sh"',
			'hgate-run.sh: { differ "$main" "$made" "$T/of-main" && differ "$HEAD_SHA" "$made" "$T/of-head" && alike "$T/of-main" "$T/of-head" "$T/neither"; } || unread',
			'hgate-run.sh: { differ "$parted" "$main" "$T/main" && differ "$parted" HEAD "$T/head" && alike "$T/main" "$T/head" "$T/both"; } || unread',
			'host-gate.sh: base=$(stored -c core.commitGraph=false merge-base "$main_id" "$head_id")',
			'host-gate.sh: if walking read-tree "$main_id"',
			'lent-check-gate.sh: base=$(stored -c core.commitGraph=false merge-base "$main_id" "$head_id")',
			'merge-gate.sh: base=$(unattributed merge-base "$main_id" "$head_id")',
			'merge-gate.sh: elif ! unattributed cat-file -e "$main_id:$rule"',
			'merge-gate.sh: gate_next "$asked_id $main_id" "$here/lent-check-gate.sh" "$asked_id"',
			'merge-gate.sh: if unattributed cat-file -e "$main_id:$list"',
			'merge-gate.sh: if unattributed cat-file -e "$main_id:$name"',
			'merge-gate.sh: if unattributed cat-file -e "$main_id:$rule"',
			`merge-gate.sh: main_index checkout-index --prefix="$before/" -- "\${main_configs[@]}"`,
			`merge-gate.sh: main_index checkout-index --prefix="$before/" -- "\${main_plugins[@]}"`,
			`merge-gate.sh: main_index ls-files -z -- "\${config_names[@]}" > "$scratch/main-configs"`,
			"merge-gate.sh: main_index ls-files -z -- '*.grit' > \"$scratch/main-grits\"",
			'merge-gate.sh: main_index read-tree "$main_id"',
			'merge-gate.sh: main_list=$(unattributed cat-file blob "$main_id:$list")',
			'merge-gate.sh: merged=$(unattributed merge-tree --write-tree --name-only --no-messages "$main_id" "$head_id" \\',
			'merge-gate.sh: unattributed cat-file blob "$main_id:$rule" > "$whole/$rule"',
		]);
	});
});
