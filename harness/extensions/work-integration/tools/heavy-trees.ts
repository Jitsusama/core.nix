/**
 * Asking a heavy tree only by name.
 *
 * Tidy and reclaim ask git for each tree's status, and git reads a
 * tree's whole index to answer. On 12 December 2026 a tidy's asking
 * read 44.7 GiB off a laptop's disk across seventeen trees of a very
 * large repository, up to 10.6 GiB for one status, under its person's
 * hands, by a call that never said which tree it meant. So a tree
 * whose index is heavy is asked only when the call names it among its
 * paths, which costs what a person's own status in that tree costs,
 * and is otherwise kept, saying how to ask it.
 */

import type { Exec } from "../../../lib/core/exec/index.ts";
import {
	HEAVY_INDEX_BYTES,
	indexBytes,
	lightReads,
} from "../../../lib/core/work/sweep-light.ts";
import type { OrphanPlan, Retained } from "../../../lib/core/work/tidy.ts";
import { writtenOut } from "./held.ts";

const MIB = 1024 * 1024;

/** What a survey says of the trees a call's naming bears on. */
export interface HeavySaid {
	/**
	 * The trees kept that an answer must name whatever else it lists:
	 * each passed by unasked, saying how to ask it, and each the call
	 * named that stays all the same, saying why.
	 */
	kept: Retained[];
	/**
	 * Closing words counting the trees passed by, for an answer whose
	 * list may be cut before their lines; none where none was.
	 */
	advice: string[];
}

/** A status exec that passes heavy trees by, and why it passed each. */
export interface ByNameOnly {
	/** The status exec, refusing unrun a heavy tree nobody named. */
	exec: Exec;
	/** Why the tree at `path` wasn't asked, where it was passed by. */
	why(path: string): string | undefined;
	/**
	 * `plan` saying of each tree passed by why it was, in place of a
	 * status that failed, with what an answer says of them as `heavy`.
	 */
	said<Plan extends OrphanPlan>(plan: Plan): Plan & { heavy: HeavySaid };
}

/**
 * `status`, asked of a heavy tree only where `named` holds it, written
 * from home with a tilde or whole. `same` gives a path the one spelling
 * two names of a tree share, and `bytes` a tree's index size, read
 * without git by default.
 *
 * A tree whose index can't be found plainly is kept whoever names it:
 * a link or a pipe where the index should be is no tree a status is
 * safe to run in, and naming it changes nothing about that.
 */
export function heavyByNameOnly(
	status: Exec,
	named: readonly string[],
	same: (path: string) => string,
	bytes: (tree: string) => number | undefined = indexBytes,
): ByNameOnly {
	const asked = new Set(named.map((name) => same(writtenOut(name))));
	const passed = new Map<string, string>();
	// What the refusal below weighs a tree at: a heavy one the call
	// named weighs nothing, so it is asked as a light one is.
	const weighed = (tree: string): number | undefined => {
		const size = bytes(tree);
		if (size === undefined || size <= HEAVY_INDEX_BYTES) return size;
		const at = same(tree);
		if (size === Number.POSITIVE_INFINITY) {
			passed.set(
				at,
				"where its index lies can't be read plainly, so it is kept unasked",
			);
			return size;
		}
		if (asked.has(at)) return 0;
		passed.set(
			at,
			`its index is ${Math.round(size / MIB)} MB, all of which a status reads, so it is asked only by name: work tidy or work reclaim with it among paths asks it`,
		);
		return size;
	};
	return {
		exec: lightReads(status, { bytes: weighed }),
		why: (path) => passed.get(same(path)),
		said: (plan) => {
			const kept: Retained[] = [];
			let unasked = 0;
			const retained = plan.retained.map((tree) => {
				const at = same(tree.path);
				const why = passed.get(at);
				if (why === undefined) {
					if (asked.has(at)) kept.push(tree);
					return tree;
				}
				unasked++;
				const heavy = { path: tree.path, why };
				kept.push(heavy);
				return heavy;
			});
			const advice =
				unasked === 0
					? []
					: [
							"",
							`${unasked} ${unasked === 1 ? "tree with a heavy index wasn't" : "trees with a heavy index weren't"} asked: a status reads a tree's`,
							"whole index off the disk, gigabytes for the largest. work reclaim",
							"with one among paths asks that one, and takes it back if it is spare.",
						];
			return { ...plan, retained, heavy: { kept, advice } };
		},
	};
}
