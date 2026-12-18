/**
 * The sparse checkout a carried tree stood in, carried with it so the
 * tree it arrives as stands in the same one.
 *
 * A heavy checkout's trees check out only the zones their work needs; checked out
 * whole on the other machine, such a tree would write every file a heavy checkout
 * has. So carrying away reads the patterns `git sparse-checkout list`
 * gives, and whether they are cone patterns, and arriving sets them on
 * the tree it cloned before checking out its branch. A tree that was
 * already there keeps the sparse checkout it has.
 *
 * A tree set to cones arrives with a sparse index, whatever index it
 * left with: git then keeps each folder the cones leave out as one
 * entry, where a full index names every file under it and is written
 * whole at the checkout. On a repository of 3.5 million files that
 * index was 650 MB and its checkout 19.5 s of every arrival, against
 * 0.4 MB and 0.3 s (17 December 2026). The done file isn't asked which
 * index the tree left with, so a tree an older harness carried gains
 * too. Patterns that are no cones keep a full index, since git keeps
 * no folder closed for them.
 *
 * One tree set to cones keeps the full index all the same: one that
 * brings a file, never added or changed, in a folder its cones leave
 * out. That folder then stands in the tree while its index keeps it
 * closed, which pi's git and a carry onward refuse the tree for
 * (sandbox/index-gitlinks.ts), where with every file named they read
 * it. So once its changes are laid its index is opened again
 * ({@link openWhereStood}), at the old cost.
 */

import { gitlinksOf, listed } from "../sandbox/index-gitlinks.ts";

/** A sparse checkout's patterns, and whether git reads them as cones. */
export interface Sparse {
	readonly cone: boolean;
	readonly patterns: readonly string[];
}

/** git in one tree, answering what it said or nothing when it failed. */
type Ask = (...args: string[]) => Promise<string | undefined>;

/** Why a sparse tree's checkout can't be carried. */
export interface Unsparse {
	readonly why: string;
}

/**
 * The sparse checkout the tree `ask` reads stands in; nothing when it
 * stands whole; or why its sparse checkout can't be carried. A sparse
 * tree carried as whole would check out all of a heavy checkout there, so one
 * whose patterns can't be read is refused rather than carried whole.
 */
export async function sparseOf(
	ask: Ask,
): Promise<Sparse | Unsparse | undefined> {
	if ((await ask("config", "--get", "core.sparseCheckout")) !== "true") {
		return undefined;
	}
	const listed = await ask("sparse-checkout", "list");
	if (listed === undefined) {
		return {
			why: "Its sparse checkout can't be read, and whole it would check out everything there.",
		};
	}
	const patterns = listed
		.split("\n")
		.map((line) => line.trim())
		.filter((line) => line !== "");
	if (patterns.length === 0 || !patterns.every(isPattern)) {
		return {
			why: "Its sparse checkout has patterns that can't be carried, and whole it would check out everything there.",
		};
	}
	const cone =
		(await ask("config", "--get", "core.sparseCheckoutCone")) === "true";
	return { cone, patterns };
}

/** git run in one tree, answering how it ended. */
type Run = (...args: string[]) => Promise<{ code: number; stderr: string }>;

/** Sets the tree `run` works in to `sparse`; answers why not, or nothing. */
export async function standSparse(
	run: Run,
	sparse: Sparse,
): Promise<string | undefined> {
	const set = await run(
		"sparse-checkout",
		"set",
		...(sparse.cone ? ["--cone", "--sparse-index"] : ["--no-cone"]),
		...sparse.patterns,
	);
	return set.code === 0
		? undefined
		: `git couldn't set its sparse checkout: ${set.stderr.trim()}`;
}

/**
 * Has the tree at `top`, stood in cones by this arrival and given its
 * changes, name every file in its index again where a folder that
 * index keeps closed stands in the tree; answers why not, or nothing
 * where none stands or each is named. An index that can't be listed is
 * left as it is, for whoever reads the tree next to say.
 */
export async function openWhereStood(
	run: Run,
	ask: Ask,
	top: string,
): Promise<string | undefined> {
	const gitDir = await ask("rev-parse", "--absolute-git-dir");
	if (gitDir === undefined) return undefined;
	const kept = gitlinksOf(top, gitDir, ["-C", top], listed, Date.now());
	if (kept === undefined || !("shut" in kept)) return undefined;
	const opened = await run("sparse-checkout", "reapply", "--no-sparse-index");
	return opened.code === 0
		? undefined
		: `Its index keeps ${kept.shut} closed, which its changes wrote in, and git couldn't open it: ${opened.stderr.trim()}`;
}

/** A sparse checkout as a done file may carry it, every field checked. */
export function isSparse(value: unknown): value is Sparse {
	if (typeof value !== "object" || value === null) return false;
	const sparse = value as Record<string, unknown>;
	return (
		typeof sparse.cone === "boolean" &&
		Array.isArray(sparse.patterns) &&
		sparse.patterns.length > 0 &&
		sparse.patterns.every(isPattern)
	);
}

/** A pattern no command could read as a flag, on a line of its own. */
function isPattern(value: unknown): value is string {
	return (
		typeof value === "string" &&
		value !== "" &&
		!value.startsWith("-") &&
		!/[\n\r\0]/.test(value)
	);
}
