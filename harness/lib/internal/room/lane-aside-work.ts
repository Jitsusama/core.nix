/**
 * Whether a folder set aside holds work no remote has, asked before
 * it goes whole.
 *
 * A capture refuses a folder as holding more than it keeps before it
 * has bundled any repository in it, and also for a repository with
 * more commits than it bundles, a patch or a bundle past its bound,
 * or one deeper than it looks (`lane-capture.ts`). So the folders
 * set aside are the ones that may hold the most work no remote has,
 * and a build can be made again where a commit can't. Every
 * repository in the folder is found, with no bound on how deep or
 * how many, and asked: the folder goes only where each holds no
 * commit that no remote's branch it views holds, no stash and no
 * uncommitted change. What lies outside any repository goes unkept,
 * counted for the line that says so.
 *
 * Known wrong: nothing keeps such work yet, so a folder holding it
 * stands aside until a session asks for it back; the files git
 * ignores in a repository go uncounted; and a repository whose
 * branches a worktree elsewhere shares is asked for all of them.
 */

import { lstatSync, readdirSync } from "node:fs";
import { join } from "node:path";
import type { Exec, ExecResult } from "../../core/exec/index.ts";
import { oneLine } from "../../mesh/one-line.ts";
import { messageOf } from "../carry/message.ts";
import { whyNotRun } from "../carry/room-git.ts";

/** What goes unkept with a folder set aside whose repositories hold nothing no remote has. */
export interface AsideLoose {
	/** The files outside any repository, and the bytes they hold. */
	readonly files: number;
	readonly bytes: number;
	/** The repositories asked. */
	readonly repositories: number;
}

/** What the line that a folder goes says of `loose`. */
export const looseSaid = (loose: AsideLoose): string =>
	`${
		loose.repositories === 0
			? "No repository lies in it."
			: `Every repository in it was asked, ${loose.repositories} in all, and each holds no commit that no remote's branch it views holds, no stash and no uncommitted change.`
	} Outside any repository it holds ${loose.bytes} bytes in files numbering ${loose.files}, which go unkept.`;

const BARE = ["HEAD", "objects", "refs"];

/** Why the repository at `at` keeps its folder aside, or nothing. */
async function workIn(exec: Exec, at: string): Promise<string | undefined> {
	const git = (...args: string[]) => exec("git", ["-C", at, ...args]);
	const unasked = (what: string, ran: ExecResult): string =>
		`couldn't be asked for ${what} (${
			oneLine(whyNotRun(ran) ?? ran.stderr) || `git exited ${ran.code}`
		})`;
	const status = await git("status", "--porcelain");
	if (status.code !== 0) return unasked("its uncommitted changes", status);
	if (status.stdout.trim() !== "") return "holds uncommitted changes";
	const stash = await git("rev-parse", "-q", "--verify", "refs/stash");
	if (whyNotRun(stash) !== undefined) return unasked("a stash", stash);
	if (stash.code === 0) return "holds a stash";
	const counted = await git(
		"rev-list",
		"--count",
		"--branches",
		"--tags",
		"HEAD",
		"--not",
		"--remotes",
	);
	if (counted.code !== 0 || !/^\d+$/.test(counted.stdout.trim())) {
		return unasked("its commits no remote holds", counted);
	}
	const commits = Number(counted.stdout);
	return commits === 0
		? undefined
		: `holds commits no remote's branch it views holds, ${commits} in all`;
}

/**
 * What goes unkept with the folder set aside at `folder`, where every
 * repository in it holds nothing no remote has; or why it stays
 * aside: a repository that holds such work or couldn't be asked, or
 * a folder that couldn't be looked through whole. It never throws.
 */
export async function looseOnly(
	exec: Exec,
	folder: string,
): Promise<AsideLoose | string> {
	const clones: string[] = [];
	let files = 0;
	let bytes = 0;
	try {
		const ahead = [{ at: folder, cloned: false }];
		for (let next = ahead.pop(); next !== undefined; next = ahead.pop()) {
			const entries = readdirSync(next.at, { withFileTypes: true });
			const names = new Set(entries.map((entry) => entry.name));
			const bare = BARE.every((name) => names.has(name));
			const clone = bare || names.has(".git");
			if (clone) clones.push(next.at);
			if (bare) continue;
			const within = next.cloned || clone;
			for (const entry of entries) {
				if (entry.name === ".git") continue;
				const at = join(next.at, entry.name);
				if (entry.isDirectory()) {
					ahead.push({ at, cloned: within });
				} else if (!within) {
					files += 1;
					bytes += lstatSync(at).size;
				}
			}
		}
		for (const at of clones.sort()) {
			const held = await workIn(exec, at);
			if (held !== undefined) {
				return `the repository at ${at} ${held}, and nothing keeps that yet, so it stays whole until a living session asks for it back`;
			}
		}
	} catch (error) {
		return `it couldn't be looked through whole for work no remote has (${oneLine(messageOf(error))})`;
	}
	return { files, bytes, repositories: clones.length };
}
