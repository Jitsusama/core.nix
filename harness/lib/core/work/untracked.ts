/**
 * What a tree holds uncommitted when a replay is asked of it, and whether
 * the replay goes ahead past it.
 *
 * Uncommitted work and a replay don't mix, and git's own autostash would
 * hide the problem rather than state it, so a change to a tracked file is
 * refused: the one who wants it kept records it. That refusal once took in
 * every untracked path too. On one machine it met a replay five times in a
 * day, in four sessions, and the case read closely was a folder of test
 * logs that a replay of three commits would never have touched; each
 * session got past by moving its files somewhere git ignores.
 *
 * A replay writes in two steps: git checks out the base, then applies each
 * commit. So an untracked path is in the way only where the base holds
 * something at it, under it or as a file over it, or a commit to be
 * replayed writes there. Every other untracked path is left where it is,
 * and the answer counts them. One in the way is refused by name, with what
 * writes there, before anything moves: git would stop at it part-way,
 * which costs more to read than a refusal does.
 *
 * The base is asked what it holds rather than what each of its commits
 * wrote: what the checkout writes is the base's own tree, and reading every
 * commit a busy trunk gained costs minutes. A commit that only removes a
 * path writes nothing there. A path a rename's follow-on moves a commit's
 * file to isn't foreseen; there git stops rather than write over anything,
 * and the replay halts as any does.
 *
 * Nothing here moves, stashes or removes a file. Where git won't say what
 * the replay writes, the replay is refused as every untracked path once
 * was.
 *
 * A file git ignores is not untracked to git, and was never read here:
 * git's status leaves it out, and git writes over one where the base or a
 * commit holds its path, as it always has.
 *
 * Every path is asked after as the name it is, from the repository's top,
 * which is where git's status names it from: a name opening with a colon
 * or holding a star is no pattern here, and a tree path below the top
 * reads the same paths.
 */

import { count, verb } from "../../ui/count.ts";
import type { Exec, ExecResult } from "../exec/index.ts";
import { gitSaid } from "./resume-stage.ts";

/** A replay refused before it began, with the step that mends it last. */
interface Refused {
	kind: "refused";
	reason: string;
}

/** The untracked paths of a tree with no tracked change, as git names them. */
interface Untracked {
	kind: "untracked";
	paths: readonly string[];
}

/**
 * What a replay's answer says of the untracked paths it went ahead past:
 * how many were left where they are, absent where the tree held none.
 */
export interface LeftAlone {
	untracked?: number;
}

/** The most paths a refusal names before it counts the rest. */
const MOST_NAMED = 20;

/** Up to {@link MOST_NAMED} of the lines, and a count of the rest. */
function named(lines: readonly string[]): string {
	const rest = lines.length - MOST_NAMED;
	return [
		...lines.slice(0, MOST_NAMED),
		...(rest > 0 ? [`and ${rest} more`] : []),
	].join("\n");
}

/**
 * What the tree holds uncommitted: a refusal naming each tracked change,
 * staged or not, or else its untracked paths, a folder of them as one.
 * A status git can't give stops nothing here, as it never did: git's own
 * replay then refuses what it must.
 */
export async function looseIn(
	exec: Exec,
	treePath: string,
): Promise<Refused | Untracked> {
	// Not through `ask`, which trims: an unstaged change opens with a space.
	const status = await exec("git", [
		"-C",
		treePath,
		"status",
		"--porcelain",
		"-z",
	]);
	const fields = status.code === 0 ? status.stdout.split("\0") : [];
	const tracked: string[] = [];
	const paths: string[] = [];
	for (let at = 0; at < fields.length; at += 1) {
		const entry = fields[at] ?? "";
		const state = entry.slice(0, 2);
		const path = entry.slice(3);
		if (path === "") continue;
		if (state === "??") paths.push(path);
		// A rename or a copy says the name it came from in a field of its own.
		else if (/[RC]/.test(state)) {
			at += 1;
			tracked.push(`${state} ${fields[at] ?? ""} -> ${path}`);
		} else tracked.push(`${state} ${path}`);
	}
	if (tracked.length === 0) return { kind: "untracked", paths };
	return {
		kind: "refused",
		reason: `This tree has uncommitted changes to ${count(tracked.length, "tracked file")}, and a replay would have to move them:\n\n${named(tracked)}\n\nRecord them, then rebase again.`,
	};
}

/** A path without the slash git ends an untracked folder's name with. */
function bare(path: string): string {
	return path.replace(/\/+$/, "");
}

/**
 * Why each path is in the way of checking out the base at `ontoAt`, by
 * path, or git's answer where it gave none. The tree is asked a level at
 * a time, since paths under one another change what `ls-tree` lists: at
 * each level only the names that deep, and only under what the level
 * above found to be a folder.
 */
async function heldByBase(
	exec: Exec,
	treePath: string,
	paths: readonly string[],
	ontoAt: string,
): Promise<Map<string, string> | ExecResult> {
	const why = new Map<string, string>();
	let open = paths.map((path) => ({ path, parts: path.split("/") }));
	for (let depth = 1; open.length > 0; depth += 1) {
		const upTo = (parts: readonly string[]) => parts.slice(0, depth).join("/");
		const asked = [...new Set(open.map((one) => upTo(one.parts)))];
		const said = await exec("git", [
			"-C",
			treePath,
			"--literal-pathspecs",
			"ls-tree",
			"-z",
			"--full-tree",
			ontoAt,
			"--",
			...asked,
		]);
		if (said.code !== 0) return said;
		const kinds = new Map<string, string>();
		for (const entry of said.stdout.split("\0")) {
			const tab = entry.indexOf("\t");
			if (tab === -1) continue;
			kinds.set(entry.slice(tab + 1), entry.slice(0, tab).split(" ")[1] ?? "");
		}
		const deeper: typeof open = [];
		for (const one of open) {
			const at = upTo(one.parts);
			const kind = kinds.get(at);
			if (kind === undefined) continue;
			if (depth === one.parts.length) {
				why.set(
					one.path,
					kind === "tree"
						? "the base holds files under it"
						: "the base holds it",
				);
			} else if (kind === "tree") deeper.push(one);
			else why.set(one.path, `the base holds a file at ${at}, over it`);
		}
		open = deeper;
	}
	return why;
}

/**
 * Why each path is in the way of a commit above `from` that the replay
 * applies, by path, naming the first such commit, or git's answer where
 * it gave none. Only the top folder of each path is asked after, so the
 * commits' other files aren't read out; a commit that only removes a
 * path is left out, and so is a merge, which a replay drops. The whole
 * history is asked for, since git otherwise follows one side of a merge
 * the paths read the same across, and a replay applies both sides.
 */
async function writtenByReplay(
	exec: Exec,
	treePath: string,
	paths: readonly string[],
	from: string,
): Promise<Map<string, string> | ExecResult> {
	const tops = [...new Set(paths.map((path) => path.split("/")[0] ?? path))];
	const said = await exec("git", [
		"-C",
		treePath,
		"log",
		"--reverse",
		"--full-history",
		"--no-merges",
		"--no-renames",
		"--diff-filter=d",
		"--format=%x00%h",
		"--name-only",
		"-z",
		`${from}..HEAD`,
		"--",
		...tops.map((top) => `:(top,literal)${top}`),
	]);
	if (said.code !== 0) return said;
	const why = new Map<string, string>();
	const fields = said.stdout.split("\0");
	let commit = "";
	for (let at = 0; at < fields.length; at += 1) {
		const field = fields[at] ?? "";
		// An empty field is the format's own mark: the commit follows it.
		if (field === "") {
			at += 1;
			commit = fields[at] ?? "";
			continue;
		}
		// git ends a commit's line before the first of its names.
		const wrote = field.replace(/^\n/, "");
		for (const path of paths) {
			if (why.has(path)) continue;
			if (wrote === path) why.set(path, `commit ${commit} writes it`);
			else if (wrote.startsWith(`${path}/`))
				why.set(path, `commit ${commit} writes ${wrote}, under it`);
			else if (path.startsWith(`${wrote}/`))
				why.set(path, `commit ${commit} writes ${wrote}, over it`);
		}
	}
	return why;
}

/**
 * Whether a replay onto the commit `ontoAt`, of the commits above `from`,
 * goes ahead past the tree's untracked paths: clear, with what its answer
 * says of them, where nothing it writes is at, under or over one, and
 * otherwise refused, naming each path in the way and what writes there.
 */
export async function leftAlone(
	exec: Exec,
	treePath: string,
	loose: Untracked,
	ontoAt: string,
	from: string,
): Promise<Refused | { kind: "clear"; said: LeftAlone }> {
	const total = loose.paths.length;
	if (total === 0) return { kind: "clear", said: {} };
	const paths = loose.paths.map(bare);
	const them = (n: number) => verb(n, "it", "them");
	const way = (n: number) =>
		`Record ${them(n)}, or move ${them(n)} out of the tree, then rebase again.`;
	// Unjudged is refused, as every untracked path once was.
	const unsaid = (git: ExecResult): Refused => ({
		kind: "refused",
		reason: `This tree has ${count(total, "untracked path")}, and git didn't say whether the replay would write there (${gitSaid(git, "git").split("\n")[0]}). ${way(total)}`,
	});
	const base = await heldByBase(exec, treePath, paths, ontoAt);
	if (!(base instanceof Map)) return unsaid(base);
	const replayed = await writtenByReplay(exec, treePath, paths, from);
	if (!(replayed instanceof Map)) return unsaid(replayed);
	const inTheWay = loose.paths.flatMap((path) => {
		const why = base.get(bare(path)) ?? replayed.get(bare(path));
		return why === undefined ? [] : [`?? ${path}: ${why}`];
	});
	if (inTheWay.length === 0)
		return { kind: "clear", said: { untracked: total } };
	return {
		kind: "refused",
		reason: `This tree has ${count(inTheWay.length, "untracked path")} in the way of the replay, which would write there:\n\n${named(inTheWay)}\n\n${way(inTheWay.length)}`,
	};
}
