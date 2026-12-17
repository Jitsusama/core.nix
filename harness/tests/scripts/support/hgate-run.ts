/**
 * A machine kept for the gate, as hgate-run.sh's cases stand one up:
 * an origin whose main holds a stand-in gate, a clone to commit in,
 * stand-ins for pnpm and nix-store, and a run folder and a state
 * folder of the test's own. What a run leaves in ./out/result.txt is
 * what a writer lands by, so `ran` answers that file and how it ended.
 */

import { execFile } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { promisify } from "node:util";
import { isRecord } from "../../../lib/internal/record.ts";
import {
	bareOrigin,
	cloneAt,
	folder,
	removeAll,
} from "../../lib/internal/carry/support/machines.ts";
import { git, REAL_GIT_MS } from "../../support/git-fixture.ts";
// Imported only to be named: the script every case here runs, and the
// gate a kept machine's main holds a stand-in for by its name.
import "../../../scripts/hgate-run.sh";
import "../../../scripts/lent-check.sh";
import { scriptsAtTop } from "./gate-folder.ts";
import { program } from "./gate-there.ts";

const run = promisify(execFile);
/** The script, where the repository keeps it. */
export const RUN = join(scriptsAtTop(), "hgate-run.sh");
/** The stand-in for main's gate. */
export const CHECK = readFileSync(
	join(import.meta.dirname, "..", "hgate-run-check.sh"),
	"utf8",
);
/** A gate a commit brings of its own, which says whose it is. */
export const gateOf = (whose: string): string =>
	`#!/bin/sh\necho "lent-check-gate: ${whose} gate judged"\nexit 0\n`;
/**
 * judged-main.sh's stand-in: its words, where it ran and the remote
 * said, and for `read` the commit FAKE_JUDGED_NAMES says the ref
 * names, failing where it says none.
 */
export const JUDGED =
	'#!/bin/sh\necho "$* in $(basename "$PWD") from $JUDGED_MAIN_REMOTE" >> "$FAKE_JUDGED"\n[ "$1" = read ] || exit "$FAKE_JUDGED_EXIT"\n[ -n "$FAKE_JUDGED_NAMES" ] || exit 1\necho "$FAKE_JUDGED_NAMES"\n';
/** A judged-main.sh a commit brings of its own, which says whose it is. */
export const judgedOf = (whose: string): string =>
	`#!/bin/sh\necho "${whose} was told $*" >> "$FAKE_JUDGED"\n`;
/** pnpm's stand-in: its words, what lay beside the clone, what it did. */
const PNPM =
	'#!/bin/sh\necho "$*" > "$FAKE_PNPM"\nls .. > "$FAKE_PNPM.beside"\n[ -z "$FAKE_INSTALL_DOES" ] || sh -c "$FAKE_INSTALL_DOES"\nexit "$FAKE_INSTALL"\n';
/** nix-store's stand-in: its words, and the path where it is to bring one. */
const NIX =
	'#!/bin/sh\necho "$*" > "$FAKE_NIX"\n[ -z "$FAKE_NIX_MAKES" ] || mkdir -p "$2"\n';
/** How a run's last line reads when it ended `code`. */
export const endedAs = (code: number): RegExp =>
	new RegExp(`^ended \\d{4}-\\d\\d-\\d\\dT\\d\\d:\\d\\d:\\d\\dZ rc=${code}$`);
/** Several clones and a gate's stand-in, under a busy machine's load. */
export const SLOW = { timeout: 4 * REAL_GIT_MS };

const made: string[] = [];

/** Removes every kept machine made, for a file's `afterEach`. */
export function keptGone(): void {
	removeAll(made);
}

/** A folder of the test's own, which goes with the kept machines. */
export function ownFolder(name: string): string {
	return folder(made, name);
}

/** Writes `files` into `checkout`, each by its path there. */
function written(checkout: string, files: Record<string, string>): void {
	for (const [name, text] of Object.entries(files)) {
		mkdirSync(dirname(join(checkout, name)), { recursive: true });
		writeFileSync(join(checkout, name), text);
	}
}

/**
 * A machine kept for the gate: an origin whose main holds `files`, a
 * clone to commit in, the stand-ins, and a run folder and a state
 * folder of its own.
 */
export async function kept(
	files: Record<string, string> = {
		"scripts/lent-check.sh": CHECK,
		host: "unowed\n",
	},
) {
	const bare = await bareOrigin(made);
	const checkout = await cloneAt(bare, join(folder(made, "clone"), "h"));
	written(checkout, files);
	await git(checkout, "add", ".");
	await git(checkout, "commit", "-q", "-m", "what main holds");
	await git(checkout, "push", "-q", "origin", "HEAD:main");
	const bin = folder(made, "bin");
	program(bin, "pnpm", PNPM);
	program(bin, "nix-store", NIX);
	return {
		bare,
		checkout,
		bin,
		run: folder(made, "run"),
		state: folder(made, "state"),
		said: join(folder(made, "said"), "words"),
	};
}

export type Kept = Awaited<ReturnType<typeof kept>>;

/** A commit holding `files` on `branch` of `on`'s origin, off main. */
export async function pushed(
	on: Kept,
	files: Record<string, string> = { "change.txt": "a change\n" },
	branch = "work",
): Promise<string> {
	await git(on.checkout, "checkout", "-q", "-B", branch);
	written(on.checkout, files);
	await git(on.checkout, "add", ".");
	await git(on.checkout, "commit", "-q", "-m", "a change");
	await git(on.checkout, "push", "-q", "origin", branch);
	return git(on.checkout, "rev-parse", "HEAD");
}

/** A commit holding `files` that `on`'s origin has as its main. */
export async function landed(
	on: Kept,
	files: Record<string, string> = { "change.txt": "a change\n" },
): Promise<string> {
	written(on.checkout, files);
	await git(on.checkout, "add", ".");
	await git(on.checkout, "commit", "-q", "-m", "a landing");
	await git(on.checkout, "push", "-q", "origin", "HEAD:main");
	return git(on.checkout, "rev-parse", "HEAD");
}

/**
 * How the run of `file` ended at `sha`, and what it left for its
 * reader in `on`'s run folder. An HGATE_FOLDER given as nothing leaves
 * the script to its own. The package is the origin's top unless
 * `given` names a folder, or `undefined` for the script's own.
 */
export async function ran(
	on: Kept,
	sha: string,
	given: NodeJS.ProcessEnv = {},
	file = RUN,
) {
	const env: NodeJS.ProcessEnv = {
		PATH: `${on.bin}:${process.env.PATH ?? ""}`,
		HOME: on.state,
		XDG_STATE_HOME: on.state,
		GIT_CONFIG_GLOBAL: "/dev/null",
		HEAD_SHA: sha,
		BRANCH: "work",
		HGATE_FOLDER: on.run,
		HGATE_ORIGIN: `file://${on.bare}`,
		HGATE_PACKAGE: "",
		FAKE_INSTALL: "0",
		FAKE_INSTALL_DOES: "",
		FAKE_PNPM: join(on.bin, "pnpm-words"),
		FAKE_NIX: join(on.bin, "nix-words"),
		FAKE_NIX_MAKES: "",
		FAKE_JUDGED: on.said,
		FAKE_JUDGED_EXIT: "0",
		...given,
	};
	let code = 0;
	let err = "";
	try {
		const { stderr } = await run("bash", [file], { cwd: on.run, env });
		err = stderr;
	} catch (error) {
		if (!isRecord(error)) throw error;
		code = typeof error.code === "number" ? error.code : -1;
		err = typeof error.stderr === "string" ? error.stderr : "";
	}
	const result = read(join(on.run, "out", "result.txt"));
	return { code, err, result, lines: result.trimEnd().split("\n") };
}

/** What `file` holds, or nothing where there is none. */
export function read(file: string): string {
	return existsSync(file) ? readFileSync(file, "utf8") : "";
}

/** What `on`'s stand-in judged-main.sh was told, a line each time. */
export function told(on: Kept): string[] {
	if (!existsSync(on.said)) return [];
	return readFileSync(on.said, "utf8").trimEnd().split("\n");
}
