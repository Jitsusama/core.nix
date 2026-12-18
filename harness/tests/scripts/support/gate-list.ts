/**
 * What the cases of the gate's two lists of main's files read alike:
 * `scripts/judged-by-main.txt`, every file a gate reads of main's own
 * tree, and `scripts/lanes-decided-by-main.txt`, those of them that
 * decide what a lane runs.
 *
 * A list is read as git reads glob pathspecs from the top of the
 * repository the package is a folder of, one a line, `#` opening a
 * comment. What a line covers is asked of a repository made for the
 * case, so it is git's word and no reading of the glob here.
 */

import { mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { packageFiles } from "../../package/code/package-files.ts";
import { disposeRepo, freshRepo, git } from "../../support/git-fixture.ts";
import { wordIn } from "./gate-folder.ts";

const ROOT = join(import.meta.dirname, "..", "..", "..");
/** The folder the gate's scripts and its lists lie in. */
export const SCRIPTS = join(ROOT, "scripts");

/** A gate script's text, as it stands. */
export const script = (name: string): string =>
	readFileSync(join(SCRIPTS, name), "utf8");

/** The folder's shell scripts, by name. */
export const shells = (): string[] =>
	readdirSync(SCRIPTS).filter((name) => name.endsWith(".sh"));

/** `path` of the package as the repository's top names it. */
export function fromTop(path: string): string {
	const folder = wordIn();
	return folder === "" ? path : `${folder}/${path}`;
}

/** One of the gate's lists, as it stands. */
interface GateList {
	/**
	 * Its lines that name a path. A line is taken whole, so one that
	 * opens or ends with a blank is a path no file has, and a list that
	 * isn't there fails whoever asks for it.
	 */
	lines(): string[];
	/** Those of its lines that name no one path under the package's folder. */
	outside(): string[];
	/** The files `repo` holds that its lines name. */
	namedIn(repo: string): Promise<Set<string>>;
	/** Those of its lines that name no file `repo` holds. */
	namingNothingIn(repo: string): Promise<string[]>;
}

/** The files `repo` holds that the list lines `lines` name. */
async function named(repo: string, lines: string[]): Promise<Set<string>> {
	if (lines.length === 0) return new Set();
	const said = await git(
		repo,
		"ls-files",
		"--",
		...lines.map((line) => `:(top,glob)${line}`),
	);
	return new Set(said.split("\n").filter((path) => path !== ""));
}

/** The gate's list `name`, of the folder its scripts lie in. */
export function gateList(name: string): GateList {
	const lines = (): string[] =>
		script(name)
			.split("\n")
			.filter((line) => line !== "" && !line.startsWith("#"));
	return {
		lines,
		outside: () =>
			lines().filter(
				(line) => !line.startsWith(fromTop("")) || /\s/.test(line),
			),
		namedIn: (repo) => named(repo, lines()),
		async namingNothingIn(repo) {
			const empty: string[] = [];
			for (const line of lines())
				if ((await named(repo, [line])).size === 0) empty.push(line);
			return empty;
		},
	};
}

/**
 * The programs the shell lines `lines` run from the folder their
 * script lies in, which for a kept run is main's laid copy: one named
 * behind the script's own folder, however the script says that. One
 * named from the working folder is the head's own copy, run where the
 * head is checked out, and is no judge of main's.
 */
export function ranBeside(lines: string[]): string[] {
	const beside =
		/(?:\$\(dirname "\$\{BASH_SOURCE\[0\]\}"\)|\$here|\$gate)\/([\w-]+\.(?:ts|mts|mjs|js))\b/g;
	const programs = lines.flatMap((line) =>
		[...line.matchAll(beside)].map((found) => found[1]),
	);
	return [...new Set(programs)].filter((name) => name !== undefined).sort();
}

/**
 * A repository made for a case that holds `paths`, each named from
 * its top and empty. Whoever asks disposes of it.
 */
export async function holding(name: string, paths: string[]): Promise<string> {
	const repo = await freshRepo(name);
	try {
		for (const path of paths) {
			mkdirSync(dirname(join(repo, path)), { recursive: true });
			writeFileSync(join(repo, path), "");
		}
		await git(repo, "add", "-A");
	} catch (error) {
		disposeRepo(repo);
		throw error;
	}
	return repo;
}

/** Such a repository, holding every file of the package where its folder is. */
export const holdingThePackage = (name: string): Promise<string> =>
	holding(name, packageFiles(ROOT).map(fromTop));
