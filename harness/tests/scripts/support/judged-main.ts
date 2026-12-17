/**
 * A machine a gate runs on, as judged-main.sh's cases stand one up: a
 * clone of an origin of the test's own and the machine's list of
 * trees, with the script run on it under none of the person's git
 * settings, and what origin's ref and the list then hold.
 */

import { execFile } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import {
	bareOrigin,
	cloneAt,
	commit,
	folder,
} from "../../lib/internal/carry/support/machines.ts";
import { git, withoutGitSettings } from "../../support/git-fixture.ts";
// Imported only to be named: the script every case here runs.
import "../../../scripts/judged-main.sh";
import { scriptsAtTop } from "./gate-folder.ts";

/**
 * The script as it reads a package that is its repository's top, so
 * these cases read the same whichever way the gates' word for the
 * package's folder stands (gate-folder.ts).
 */
export const SCRIPT = join(scriptsAtTop(), "judged-main.sh");
export const REF = "refs/judged/main";

/** Every folder the cases made, for a file's `afterEach` to remove. */
export const made: string[] = [];

/** A machine a gate runs on: a clone of an origin, and its list of trees. */
export interface Machine {
	readonly origin: string;
	readonly clone: string;
	readonly list: string;
}

export async function machine(): Promise<Machine> {
	const origin = await bareOrigin(made);
	const clone = await cloneAt(origin, join(folder(made, "gate"), "clone"));
	return { origin, clone, list: join(folder(made, "state"), "judged-trees") };
}

/** What the script said and how it ended. */
interface Said {
	readonly code: number;
	readonly out: string;
	readonly err: string;
}

/**
 * Runs the script on `on` with `words`, from `cwd` where one is named,
 * told `more` over what every run is told: none of the person's git
 * settings, no remote or state folder the suite was started with, and
 * no maintenance left running in a folder the case then removes. It
 * is the script at `script`, where a case runs another than the one
 * that reads the package as its repository's top.
 */
export function run(
	on: Machine,
	words: string[],
	cwd = on.clone,
	more: Record<string, string | undefined> = {},
	script = SCRIPT,
): Promise<Said> {
	const {
		JUDGED_MAIN_REMOTE: _remote,
		XDG_STATE_HOME: _state,
		...inherited
	} = withoutGitSettings(process.env);
	return new Promise((resolve) => {
		execFile(
			"bash",
			[script, ...words],
			{
				cwd,
				env: {
					...inherited,
					GIT_CONFIG_GLOBAL: "/dev/null",
					GIT_CONFIG_NOSYSTEM: "1",
					GIT_CONFIG_COUNT: "1",
					GIT_CONFIG_KEY_0: "maintenance.auto",
					GIT_CONFIG_VALUE_0: "false",
					JUDGED_MAIN_TREES: on.list,
					...more,
				},
			},
			(error, out, err) => {
				const code = typeof error?.code === "number" ? error.code : 0;
				resolve({ code: error ? code || 1 : 0, out, err });
			},
		);
	});
}

/** A landing on origin's main holding `file`: its commit and its tree. */
export async function landing(
	on: Machine,
	file: string,
): Promise<{ commit: string; tree: string }> {
	const id = await commit(on.clone, file, `${file}\n`);
	await git(on.clone, "push", "-q", "origin", "HEAD:main");
	return { commit: id, tree: await git(on.clone, "rev-parse", `${id}^{tree}`) };
}

/** The commit origin's ref names, by its whole name alone, or nothing. */
export const named = (on: Machine) =>
	git(on.origin, "show-ref", "--verify", "-s", REF).catch(() => "");

/** The lines of the machine's list of trees, or none where it has none. */
export const lines = (on: Machine) =>
	existsSync(on.list)
		? readFileSync(on.list, "utf8").split("\n").filter(Boolean)
		: [];
