/**
 * Which tree a `work` call means: one the broker holds, named by its key
 * or path, or one something else holds, such as a quest, found by a path
 * inside it; and, for a call that names none, which worktrees are its
 * session's own.
 */

import { existsSync, readdirSync, realpathSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, isAbsolute, join, sep } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import type { HeldTree, TreeBroker } from "../../../lib/core/work/broker.ts";
import {
	type TreeClaims,
	WORK_TREE_CLAIMS,
} from "../../../lib/core/work/events.ts";
import { real } from "../../../lib/internal/sandbox/tree-git.ts";
import { CARRIED } from "../../../lib/internal/work-records.ts";

/**
 * A name with home written out where it was written short, as a
 * listing prints a path under home.
 */
export function writtenOut(name: string): string {
	return name === "~" || name.startsWith("~/")
		? join(homedir(), name.slice(1))
		: name;
}

/** The folder a whole path leads to, or nothing where none stands there. */
function folderOf(path: string): string | undefined {
	if (!isAbsolute(path)) return undefined;
	try {
		return realpathSync(path);
	} catch {
		// Nothing stands there, or it can't be followed: it names no folder.
		return undefined;
	}
}

/**
 * Find a held tree by the key or path a caller named. A path names
 * the tree whose record spells it so, and failing that the one whose
 * record leads to the same folder another way: a tree a carry made
 * in the trees a room's sessions share is recorded by home's link to
 * them, and a session standing in it names it as the disk has it. A
 * path with home written short is read with home written out, since
 * a listing prints one so. It gives a tree its holder can act on by
 * any of these names, and costs one look at the disk for each held
 * tree where no record matched.
 */
export function heldByName(held: readonly HeldTree[], name: string) {
	const path = writtenOut(name);
	const spelled = held.find((h) => h.identity.key === name || h.path === path);
	if (spelled !== undefined) return spelled;
	const folder = folderOf(path);
	if (folder === undefined) return undefined;
	return held.find((h) => folderOf(h.path) === folder);
}

/**
 * Whether any record filed of the folder at `path` is a carry's,
 * by the path as followed, which is the path as written where it
 * can't be. Asked for the branch a
 * carried tree stands on among its own trees, the tool hands the
 * folder over as already cut and files it under its own key, and a
 * release by that key would take the folder and every record of it.
 */
export function carriedThere(broker: Pick<TreeBroker, "filed">, path: string) {
	const folder = real(path);
	return broker
		.filed()
		.some((one) => one.providerId === CARRIED && real(one.path) === folder);
}

/**
 * The worktrees among `held` a call that names no tree may mean: those
 * this session asked for itself, cut or taken up, and those whose
 * records name it, as a session a pi host resumed after a restart
 * holds its own.
 *
 * A record names a session two ways. Its process is the one a row
 * names, which the broker reads, and a pi host writes that anew when a
 * conversation starts again (`reownSession`, memory.ts). A plain pi's
 * row is left naming the process that went, and a cloud room's session
 * is a plain pi, so one started again, as onto a newly laid harness,
 * read as holding nothing, as one that had asked for one worktree was
 * told on 17 December. So a row naming the conversation, as the one a plain
 * pi ran or as a host's, says the tree is its own whatever process
 * asks. A listing still marks such a tree an earlier session's, and
 * the record's list of sessions says nothing here, since it names the
 * conversation that ran a lane beside the lane that cut the tree.
 *
 * The broker lists every tree the machine's records hold, since a tree
 * outlives the session that cut it, and on a machine many sessions
 * share that was 99 for a session that had cut one, so no call there
 * could leave its tree out (five sessions in the day to 17 December).
 *
 * None of the rest is acted on unnamed. A snapshot is read and shared,
 * and pinning one says nothing of where the session commits. A tree a
 * carry made may be the person's own checkout, and its record is
 * believed as said. Another session's worktree holds work this one
 * knows nothing of. A hypha's trees are not the broker's at all, and
 * extending a hypha takes none of them up here: it lists every tree it
 * ever cut, and several sessions extend one hypha at once, so it says
 * nothing of which tree this session works in.
 *
 * A plain pi runs one conversation after another in one process, and
 * a record names the process: a tree whose rows say which conversation
 * each ran, and none of them `session`, is another conversation's
 * until this one asks for it or lists it.
 */
export async function ownWorktrees(
	broker: Pick<TreeBroker, "heldHere" | "filed">,
	held: readonly HeldTree[],
	session: string | undefined,
): Promise<HeldTree[]> {
	const worktrees = held.filter(
		(one) =>
			!one.identity.shareable &&
			one.arrived === undefined &&
			!ranForAnother(one, session),
	);
	const ours = await broker.heldHere(worktrees);
	return worktrees.filter(
		(one) =>
			(ours.has(one.path) || rowsOf(one).some(names(session))) &&
			!carriedThere(broker, one.path),
	);
}

/** A holder's row as a record may write it, believed of nothing unread. */
type Row = { ran?: unknown; session?: unknown };

/** The rows of a tree's record, ignoring anything that is no row. */
function rowsOf(tree: HeldTree): Row[] {
	const owners: unknown = tree.owners;
	if (!Array.isArray(owners)) return [];
	return owners.filter((row) => typeof row === "object" && row !== null);
}

/**
 * Whether a row names `session`: as the conversation a plain pi ran,
 * or as a host's conversation, which its row names outright. No row
 * names a session that can't be said.
 */
function names(session: string | undefined): (row: Row) => boolean {
	return (row) =>
		session !== undefined && (row.ran === session || row.session === session);
}

/**
 * Whether a tree's record says which conversation its plain pi rows
 * ran, and names `session` on none of its rows. A record that says of
 * no row what it ran is judged by its process alone, as before.
 */
function ranForAnother(tree: HeldTree, session: string | undefined): boolean {
	if (session === undefined) return false;
	const rows = rowsOf(tree);
	return (
		rows.some((row) => typeof row.ran === "string") &&
		!rows.some(names(session))
	);
}

/** Who a tree another holder claims was cut by, as far as this tool knows. */
export const CLAIMED_PROVIDER = "claimed";

/**
 * A tree something else holds, such as a quest, found by a path inside
 * it. This tool did not cut it and keeps no record of it, but its
 * reads, commits and pushes work in it the same, so a tree a quest cut
 * does not have to be driven with raw git. It is never released from
 * here: the holder owns that.
 *
 * Its path is the checkout git runs in, which need not be the claim
 * itself: `quest tree-add` cuts a heavy tree as a folder holding its
 * checkout in `src/`, and git run in the folder answered "not a git
 * repository" to every branch and commit (seen 2026-10-14 and again on
 * 2026-10-25).
 *
 * The claims' first answer is each holder's last read, which on a host
 * can predate a tree another process just cut; only when that holds no
 * claim on a path that is there does it ask again for the holders'
 * fresh answers and wait on them, until `signal` stops it. A path that
 * isn't there is no tree, however fresh the claims.
 */
export async function claimedTree(
	pi: ExtensionAPI,
	name: string,
	signal?: AbortSignal,
): Promise<HeldTree | undefined> {
	const expanded = writtenOut(name);
	if (!isAbsolute(expanded)) return undefined;
	const asked = resolved(expanded);
	const quick: TreeClaims = { paths: [], untilSpent: [] };
	pi.events.emit(WORK_TREE_CLAIMS, quick);
	let holder = holding(quick, asked);
	if (holder === undefined && existsSync(expanded)) {
		const fresh: TreeClaims = { paths: [], untilSpent: [], answering: [] };
		pi.events.emit(WORK_TREE_CLAIMS, fresh);
		await untilStopped(Promise.allSettled(fresh.answering ?? []), signal);
		holder = holding(fresh, asked);
	}
	if (holder === undefined || !existsSync(holder)) return undefined;
	return {
		identity: { key: holder, shareable: false },
		path: checkoutWithin(asked, holder) ?? holder,
		providerId: CLAIMED_PROVIDER,
	};
}

/**
 * A tree a hypha added, as its record files it, at the checkout git
 * runs in: the folder the record names, or the one checkout that
 * folder holds, as {@link claimedTree} finds a claim's. It keeps the
 * record's key and says the hypha cut it, so it is never released
 * from here.
 */
export function addedTree(filed: HeldTree): HeldTree {
	const folder = resolved(filed.path);
	return { ...filed, path: checkoutWithin(folder, folder) ?? filed.path };
}

/** The nearest claim in `claims` holding the resolved path `asked`. */
function holding(claims: TreeClaims, asked: string): string | undefined {
	return [...claims.paths, ...(claims.untilSpent ?? [])]
		.map(resolved)
		.filter((p) => asked === p || asked.startsWith(`${p}${sep}`))
		.sort((a, b) => b.length - a.length)[0];
}

/** `work` once it ends, or `signal`'s reason once that fires first. */
function untilStopped<T>(work: Promise<T>, signal?: AbortSignal): Promise<T> {
	if (!signal) return work;
	// A wait nobody hears ends unheard, rather than end pi.
	work.catch(() => undefined);
	if (signal.aborted) return Promise.reject(signal.reason);
	return new Promise<T>((resolve, reject) => {
		const stop = (): void => reject(signal.reason);
		signal.addEventListener("abort", stop, { once: true });
		work
			.then(resolve, reject)
			.finally(() => signal.removeEventListener("abort", stop));
	});
}

/**
 * The checkout a path inside a claim belongs to, kept inside the claim:
 * the nearest folder from the path up to the claim holding a `.git`,
 * else the claim's one child folder holding one. Nothing when neither
 * settles it, so a claim with several checkouts below it is never
 * guessed at.
 */
function checkoutWithin(asked: string, holder: string): string | undefined {
	for (let dir = asked; ; dir = dirname(dir)) {
		if (existsSync(join(dir, ".git"))) return dir;
		if (dir === holder || !dir.startsWith(`${holder}${sep}`)) break;
	}
	let children: string[];
	try {
		children = readdirSync(holder, { withFileTypes: true })
			.filter((entry) => entry.isDirectory())
			.map((entry) => join(holder, entry.name))
			.filter((child) => existsSync(join(child, ".git")));
	} catch {
		// A claim that can't be listed has no checkout we can name.
		return undefined;
	}
	return children.length === 1 ? children[0] : undefined;
}

/**
 * One path, resolved the way git reports one.
 *
 * Git names a worktree with every symlink resolved and the broker
 * wrote down whatever it was handed, so on macOS the same tree is
 * `/private/var/...` from one and `/var/...` from the other. Compared
 * raw, a tree somebody is holding right now reads as abandoned, and
 * that is the one wrong answer here that costs work.
 */
export function resolved(path: string): string {
	try {
		return realpathSync(path);
	} catch {
		// Gone from disk, which is not this verb's problem: the broker's
		// memory already drops what it cannot find, and a path git just
		// named cannot be missing. Either way the unresolved path is
		// still the best name for it.
		return path;
	}
}
