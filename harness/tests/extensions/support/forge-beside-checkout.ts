/**
 * What the cases of a branch ending with its change share: one change,
 * acme/tern#7, proposed from a branch of a real remote that lies
 * beside a real checkout of it, and the review tool asked over both
 * with real git, since what matters there is what each is left
 * holding.
 */

import { execFile, execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { promisify } from "node:util";
import { runCommandsWith } from "../../../extensions/review-integration/commands.ts";
import type {
	Change,
	ChangeRef,
	RepoLocator,
} from "../../../lib/core/review/index.ts";
import { packageConfigPath, stateDir } from "../../../lib/internal/paths.ts";
import {
	keepProposed,
	ownChangesBeside,
} from "../../../lib/mesh/looks/own-changes.ts";
import { activate, HEADLESS, toolNamed } from "./review-extension.ts";

/** The branch the change proposes. */
export const BRANCH = "lane/tidy-the-shelf";

const URL = "https://forge.example/acme/tern/pull/7";
const KEY = "plain-forge:acme/tern";

/** Git's answer to `args`, trimmed. */
export const git = (...args: string[]): string =>
	execFileSync("git", args, { encoding: "utf8" }).trim();

/** A remote and a checkout of it, under one folder a test removes. */
export interface Beside {
	readonly root: string;
	readonly origin: string;
	readonly checkout: string;
	/** The commit the change's branch stands at on both. */
	readonly head: string;
}

/**
 * A bare remote holding main and the change's branch one commit past
 * it, and a checkout that has both, under a new folder whose name
 * begins `prefix`.
 */
export function remoteBesideCheckout(prefix: string): Beside {
	const root = mkdtempSync(join(tmpdir(), prefix));
	// Named as a host names a repository, which is how the checkout's
	// origin is told to be the change's own.
	mkdirSync(join(root, "acme"));
	const origin = join(root, "acme", "tern");
	const checkout = join(root, "checkout");
	execFileSync("git", ["init", "-q", "--bare", origin]);
	const stamp = "committer Test <test@example.com> 1700000000 +0000";
	execFileSync("git", ["--git-dir", origin, "fast-import", "--quiet"], {
		input: [
			"commit refs/heads/main",
			stamp,
			"data 5",
			"main",
			"",
			`commit refs/heads/${BRANCH}`,
			stamp,
			"data 5",
			"tidy",
			"from refs/heads/main",
			"",
		].join("\n"),
	});
	git("--git-dir", origin, "symbolic-ref", "HEAD", "refs/heads/main");
	git("clone", "-q", origin, checkout);
	git("-C", checkout, "branch", "-q", BRANCH, `origin/${BRANCH}`);
	return {
		root,
		origin,
		checkout,
		head: git("-C", checkout, "rev-parse", BRANCH),
	};
}

/** How the forge of these cases claims the change and its repository. */
export const PLAIN_FORGE = {
	id: "plain-forge",
	priority: 50,
	claimRepo: (): RepoLocator => ({ key: KEY }),
	claimReference: (input: string): ChangeRef => ({
		provider: "plain-forge",
		repo: { key: KEY },
		id: input,
		label: `acme/tern#${input}`,
	}),
};

/** The change as its forge reports it, standing at `head`. */
export function tidyChange(
	head: string,
	state: Change["state"] = "open",
): Change {
	return {
		ref: PLAIN_FORGE.claimReference("7"),
		title: "Tidy the Shelf",
		body: "It was untidy.\n",
		state,
		draft: false,
		author: { id: "somebody" },
		base: "main",
		head: BRANCH,
		headCommit: head,
		url: URL,
	};
}

/** Real commands, in place of the stub's empty answers. */
const REAL = {
	exec: async (command: string, args: string[] = []) => {
		try {
			const { stdout, stderr } = await promisify(execFile)(command, args);
			return { code: 0, stdout, stderr, killed: false };
		} catch (error) {
			const e = error as { code?: number; stdout?: string; stderr?: string };
			return {
				code: typeof e.code === "number" ? e.code : 1,
				stdout: e.stdout ?? "",
				stderr: e.stderr ?? "",
				killed: false,
			};
		}
	},
};

/** The extension as `run` drives it, its commands real while it does. */
export async function withRealCommands<T>(
	run: (stub: ReturnType<typeof activate>) => Promise<T>,
): Promise<T> {
	const stub = activate();
	runCommandsWith(REAL as never);
	try {
		return await run(stub);
	} finally {
		runCommandsWith(undefined);
	}
}

/** What the tool answered: its words, and what it kept beside them. */
export interface Offered {
	readonly said: string;
	readonly details: unknown;
}

/** Ask `stub`'s review_offer to act on the change as `args` say. */
export async function offer(
	stub: ReturnType<typeof activate>,
	args: Record<string, unknown>,
): Promise<Offered> {
	const answer = (await toolNamed(stub, "review_offer").execute(
		"1",
		{ change: "7", ...args },
		undefined,
		undefined,
		HEADLESS,
	)) as { content: { text: string }[]; details: unknown };
	return { said: answer.content[0]?.text ?? "", details: answer.details };
}

/** Act on the change through the tool once, with real commands. */
export function offered(args: Record<string, unknown>): Promise<Offered> {
	return withRealCommands((stub) => offer(stub, args));
}

/** Whether `ref` stands in the repository at `at`. */
export function stands(at: string, ref: string): boolean {
	try {
		git("-C", at, "rev-parse", "--verify", "--quiet", ref);
		return true;
	} catch {
		// Git exits non-zero for a ref that is not there.
		return false;
	}
}

/**
 * A folder under `root` that is no repository, as the scratch folder
 * a session asks its acts from is.
 */
export function scratchUnder(root: string): string {
	const folder = join(root, "scratch");
	mkdirSync(folder, { recursive: true });
	return folder;
}

/**
 * Have the machine's review settings say the change's repository is
 * checked out at `path`; a test that calls it removes
 * `packageConfigPath()` after.
 */
export function settingsName(path: string): void {
	mkdirSync(dirname(packageConfigPath()), { recursive: true });
	writeFileSync(
		packageConfigPath(),
		JSON.stringify({
			version: 1,
			sections: { review: { repos: [{ match: "acme/tern", path }] } },
		}),
	);
}

/** Keep the change as one a tool on this machine proposed. */
export function proposedHere(): void {
	keepProposed(ownChangesBeside(stateDir("looks")), "0193-session", [URL]);
}
