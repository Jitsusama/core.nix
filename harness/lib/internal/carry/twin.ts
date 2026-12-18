/**
 * A repository already on this machine with a carried tree's origin,
 * for arriving to clone from, hardlinking its objects, rather than taking
 * every object from the origin again.
 *
 * A heavy checkout's trees on a person's machine stand each as a
 * folder's `src` beside one another, worktrees of one repository
 * above them, and a carried tree of one cloned from its host alone
 * received nothing in forty minutes on 23 November while its sibling
 * trees already held nearly every object. So the twin is looked for beside where the
 * tree goes: among the folders in its parent, its grandparent and the
 * folder above that, and in each one's own folder of the tree's name.
 * Of those, the one changed last is looked at first, and where a place
 * holds more folders than are looked at by name, the few changed last
 * are looked at too. A session's trees that are cloned arrive one
 * after another (cut-beside.ts says which don't), so
 * the tree made a moment before is the twin of the next: it lends the
 * rest of a session's trees what the first took from origin, however
 * many other trees share the folder, where an older twin would leave
 * each to fetch again all that origin took since.
 * Only a repository that is neither shallow nor partial, and borrows no
 * objects from another, is taken, since a clone of one would still lack
 * what it left out.
 */

import { existsSync, readdirSync, statSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import type { Exec } from "../../core/exec/index.ts";
import { guardsGitFolder } from "../fence/fence.ts";
import { real } from "../sandbox/tree-git.ts";

/** How many folders above the tree's own are looked through. */
const LEVELS = 3;

/**
 * What names a clone an arrival makes beside a tree's path, before it is
 * renamed into place: never a twin, since it may be half made, or left
 * by an arrival that was killed.
 */
export const CLONING = ".cloning-";

/** A clone's whole name: the tree's, then the arrival's process and time. */
const CLONE = /^.+\.cloning-\d+-(\d+)$/;

/**
 * The name an arrival in this process gives the clone it makes beside
 * `path` at `at`, which only `isClone` reads back.
 */
export function cloningAt(path: string, at: number): string {
	return `${path}${CLONING}${process.pid}-${at}`;
}

/**
 * Whether `name` is the whole name an arrival gives a clone. A folder
 * that only holds `.cloning-` somewhere in its name is someone's own.
 */
function isClone(name: string): boolean {
	return CLONE.test(name);
}

/**
 * When the arrival that named a clone `name` began it, as its name
 * says; nothing where `name` is no clone's whole name.
 */
export function cloneMadeAt(name: string): number | undefined {
	const at = CLONE.exec(name)?.[1];
	return at === undefined ? undefined : Number(at);
}

/** How many folders in any one place are looked at by name, at most. */
const MOST_BESIDE = 64;

/** How many more are looked at there for being the last changed. */
const MOST_NEW = 16;

/**
 * When the folder at `path` last had something put in it or taken
 * out, which for a tree is about when it was made; the earliest there
 * is where that can't be read.
 */
function changedAt(path: string): number {
	try {
		return statSync(path).mtimeMs;
	} catch {
		return 0;
	}
}

/**
 * The git common folder of a repository here whose origin is `origin`,
 * found beside `path`, that `take` takes; or nothing.
 */
export async function twinOf(
	exec: Exec,
	path: string,
	origin: string,
	take: (common: string) => boolean = () => true,
): Promise<string | undefined> {
	const name = basename(path);
	let above = dirname(path);
	for (let level = 0; level < LEVELS; level++) {
		for (const candidate of beside(above, name)) {
			if (candidate === path) continue;
			const common = await commonOf(exec, candidate, origin);
			if (common !== undefined && take(common)) return common;
		}
		const up = dirname(above);
		if (up === above) return undefined;
		above = up;
	}
	return undefined;
}

/**
 * The git folder of a checkout the fence guards whose origin is
 * `origin`, for a tree where the work tool cuts them to be a worktree
 * of: one beside `path` as a twin is found, since a sibling tree is a
 * worktree of one, or one under `~/src` where the origin's own path
 * names it (`src/<host>/<owner>/<repo>`, `src/<owner>/<repo>` or
 * `src/<repo>`); or nothing.
 */
export async function guardedCheckoutOf(
	exec: Exec,
	path: string,
	origin: string,
	home: string,
): Promise<string | undefined> {
	const guarded = (common: string) => guardsGitFolder(real(common), real(home));
	const twin = await twinOf(exec, path, origin, guarded);
	if (twin !== undefined) return twin;
	for (const candidate of namedIn(home, origin)) {
		if (!existsSync(candidate)) continue;
		const common = await commonOf(exec, candidate, origin);
		if (common !== undefined && guarded(common)) return common;
	}
	return undefined;
}

/**
 * Where under `~/src` a checkout of `origin` would be, from the path
 * it names: `git@host:owner/repo.git`, a URL, or a plain path.
 */
function namedIn(home: string, origin: string): string[] {
	const scp = /^[^/@:]+@([^:/]+):(.+)$/.exec(origin);
	let host: string | undefined;
	let path = origin;
	if (scp) {
		host = scp[1];
		path = scp[2] ?? "";
	} else if (URL.canParse(origin)) {
		const url = new URL(origin);
		host = url.hostname === "" ? undefined : url.hostname;
		path = url.pathname;
	}
	const parts = path
		.replace(/\.git\/?$/, "")
		.split("/")
		.filter((part) => part !== "" && part !== "." && part !== "..");
	const repo = parts.at(-1);
	if (repo === undefined) return [];
	const owner = parts.at(-2);
	return [
		...(host !== undefined && owner !== undefined
			? [join(home, "src", host, owner, repo)]
			: []),
		...(owner === undefined ? [] : [join(home, "src", owner, repo)]),
		join(home, "src", repo),
	];
}

/**
 * The folders in `folder`, and each one's own folder named `name`:
 * the first of them by name and the last changed of the rest, the
 * last changed first.
 */
function beside(folder: string, name: string): string[] {
	if (!existsSync(folder)) return [];
	let entries: string[];
	try {
		const names = readdirSync(folder, { withFileTypes: true })
			.filter((entry) => entry.isDirectory() && !isClone(entry.name))
			.map((entry) => entry.name)
			.sort();
		const changed = new Map(
			names.map((one) => [one, changedAt(join(folder, one))]),
		);
		const lastFirst = (one: string, other: string) =>
			(changed.get(other) ?? 0) - (changed.get(one) ?? 0);
		entries = [
			...names.slice(0, MOST_BESIDE),
			...names.slice(MOST_BESIDE).sort(lastFirst).slice(0, MOST_NEW),
		].sort(lastFirst);
	} catch {
		return [];
	}
	return entries
		.flatMap((entry) => [join(folder, entry, name), join(folder, entry)])
		.filter((candidate) => existsSync(candidate));
}

/**
 * The common git folder of the repository at `folder` when its origin is
 * `origin` and it holds every object of what it has; or nothing.
 */
async function commonOf(
	exec: Exec,
	folder: string,
	origin: string,
): Promise<string | undefined> {
	const said = async (...args: string[]) => {
		const result = await exec("git", ["-C", folder, ...args]);
		return result.code === 0 ? result.stdout.trim() : undefined;
	};
	if ((await said("config", "--get", "remote.origin.url")) !== origin) {
		return undefined;
	}
	if ((await said("rev-parse", "--is-shallow-repository")) !== "false") {
		return undefined;
	}
	if ((await said("config", "--get", "remote.origin.promisor")) === "true") {
		return undefined;
	}
	const common = await said(
		"rev-parse",
		"--path-format=absolute",
		"--git-common-dir",
	);
	if (common === undefined || !existsSync(join(common, "objects"))) {
		return undefined;
	}
	// One that borrows its objects holds only part of them; a clone of it
	// would borrow the same, and break when the lender prunes.
	if (existsSync(join(common, "objects", "info", "alternates"))) {
		return undefined;
	}
	return common;
}
