/**
 * A cloud room's repository whose package is kept in a folder, for the
 * cases of a gate reading one (GATE_FOLDER in gate-objects.sh): the
 * gates from scripts whose word names a folder, the package landed on
 * origin's main, a branch that changes it, and what a gate said and
 * made of both.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { git } from "../../support/git-fixture.ts";
// Imported only to be named, so `--changed` runs the files that use
// this when a gate it names, or the check a commit carries, changes
// alone.
import "../../../scripts/host-gate.sh";
import "../../../scripts/lent-check-gate.sh";
import "../../../scripts/lent-check-run.sh";
import "../../../scripts/merge-gate.sh";
import { scriptsReading } from "./gate-folder.ts";
import { CHECK, gateHome, type Machine } from "./room-gates.ts";

/**
 * What the cases of a package kept in the folder `PKG` are built from,
 * whatever they make going with what `made` holds.
 */
export function folderPackage(made: string[], PKG: string) {
	/** The gate's own store of hashed objects. */
	const store = (on: Machine): string => join(gateHome(on), "objects.git");

	/** The gates, from scripts whose word for the folder is `word`. */
	function gatesReading(word: string): {
		whole: string;
		lent: string;
		host: string;
	} {
		const scripts = scriptsReading(made, word);
		return {
			whole: join(scripts, "merge-gate.sh"),
			lent: join(scripts, "lent-check-gate.sh"),
			host: join(scripts, "host-gate.sh"),
		};
	}

	/** Commits `files`, each with its text, on `branch` cut from origin's main. */
	async function committed(
		on: Machine,
		branch: string,
		files: Record<string, string>,
	): Promise<string> {
		await git(on.checkout, "checkout", "-q", "-B", branch, "origin/main");
		for (const [file, text] of Object.entries(files)) {
			const path = join(on.checkout, file);
			mkdirSync(dirname(path), { recursive: true });
			writeFileSync(path, text);
		}
		const names = Object.keys(files);
		await git(on.checkout, "add", ...names);
		await git(
			on.checkout,
			"commit",
			"-q",
			"-m",
			`${branch} ${names.join(" ")}`,
		);
		return git(on.checkout, "rev-parse", "HEAD");
	}

	/**
	 * Lands the package in its folder on origin's main, beside a file of
	 * the repository's own: the check a commit carries, and a host
	 * program that loads lib/loaded.ts and never names lib/apart.ts, and
	 * `more` of the package's files, each named from its top.
	 */
	async function packaged(
		on: Machine,
		more: Record<string, string> = {},
	): Promise<string> {
		const main = await committed(on, "main", {
			...Object.fromEntries(
				Object.entries(more).map(([file, text]) => [`${PKG}/${file}`, text]),
			),
			"README.md": "the repository\n",
			[`${PKG}/scripts/lent-check-run.sh`]: CHECK,
			[`${PKG}/scripts/pi-host.ts`]: 'import "../lib/loaded.ts";\n',
			[`${PKG}/lib/loaded.ts`]: "export const loaded = 1;\n",
			[`${PKG}/lib/apart.ts`]: "export const apart = 1;\n",
		});
		await git(on.checkout, "push", "-q", "origin", "main");
		await git(on.checkout, "fetch", "-q", "origin");
		return main;
	}

	/** Commits what the index holds on the branch checked out, and pushes it as main. */
	async function landed(on: Machine, what: string): Promise<void> {
		await git(on.checkout, "commit", "-q", "-m", what);
		await git(on.checkout, "push", "-q", "origin", "HEAD:main");
		await git(on.checkout, "fetch", "-q", "origin");
	}

	/** Commits `files`, each holding its own name, on a branch off main. */
	function moved(on: Machine, ...files: string[]): Promise<string> {
		return committed(on, "work", Object.fromEntries(files.map((f) => [f, f])));
	}

	/** The commits a gate said it judged `sha` as, and against. */
	function judgedAs(said: string, sha: string): { head: string; base: string } {
		const found = new RegExp(
			`at ${sha} \\(the folder ${PKG} as ([0-9a-f]{40})\\) against ([0-9a-f]{40})`,
		).exec(said);
		if (found?.[1] === undefined || found[2] === undefined)
			throw new Error(`no gate said what it judged ${sha} as: ${said}`);
		return { head: found[1], base: found[2] };
	}

	/** The commits in the gate's store that a gate made itself. */
	async function madeByAGate(on: Machine): Promise<string[]> {
		const all = await git(
			store(on),
			"cat-file",
			"--batch-all-objects",
			"--batch-check=%(objecttype) %(objectname)",
		);
		const commits = all
			.split("\n")
			.filter((line) => line.startsWith("commit "))
			.map((line) => line.slice("commit ".length));
		const by = await git(
			store(on),
			"show",
			"-s",
			"--format=%H %ae",
			...commits,
		);
		return by
			.split("\n")
			.filter((line) => line.endsWith(" merge-gate@localhost"))
			.map((line) => line.slice(0, 40));
	}

	return {
		store,
		gatesReading,
		committed,
		packaged,
		landed,
		moved,
		judgedAs,
		madeByAGate,
	};
}
