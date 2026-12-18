/**
 * Cutting a tree no record answers for, with its record written first.
 *
 * The broker's cut, kept apart from its custody: the record is written
 * before the provider is asked, marked as being cut at the path the
 * provider says the tree will stand at, and made whole once it answers.
 * A cut can take minutes, and a session killed inside one used to leave
 * a tree no record named, which nothing could list, release or sweep.
 */

import { existsSync } from "node:fs";
import { ownerNow } from "../process/index.ts";
import type { AskCount } from "./asks.ts";
import { type CutSaid, isBeingCut, standsBy } from "./being-cut.ts";
import type { HeldTree, TreeCallOptions, TreeProvider } from "./broker.ts";
import { endTwinsRemoval, type GoingWait } from "./going.ts";
import { TreeGoing, TreeHalfGone, type TreeMemory } from "./memory.ts";
import { type TreeRequest, treeIdentity } from "./tree.ts";

/** What a record's write says once its provider answered for the tree. */
export const WHOLE: { cut: CutSaid } = { cut: "whole" };

/** What a cut needs of the broker making it. */
export interface CutBy {
	memory: TreeMemory | undefined;
	/** The providers loaded now, to finish a twin's removal through. */
	roster: () => readonly TreeProvider[];
	/** The broker's own list, which a cut tree joins. */
	trees: HeldTree[];
	count: AskCount;
	/** Every tree held, as the broker lists them. */
	everything: () => readonly HeldTree[];
	/** How long a removal of a twin at the tree's path is waited for. */
	wait: GoingWait;
}

/** A record written ahead of its cut. */
interface Begun {
	readonly held: HeldTree;
	/** Whether something stood at its path before the cut began. */
	readonly stood: boolean;
}

/**
 * Write `request`'s tree down as being cut, where `by` says where it
 * will stand, and answer what was written. Nothing is written where it
 * can't say, or while a sweep removes a twin at that path: the twin's
 * record names what stands there, and the cut's own write, once the
 * provider answers, waits that removal out as it always did.
 */
async function beginCut(
	by: TreeProvider,
	request: TreeRequest,
	memory: TreeMemory | undefined,
): Promise<Begun | undefined> {
	if (memory === undefined) return undefined;
	let path: string | undefined;
	try {
		path = by.willStandAt?.(request);
	} catch {
		// Its cut says why better than where it can't say it will stand.
		return undefined;
	}
	if (path === undefined) return undefined;
	const held: HeldTree = {
		identity: treeIdentity(request),
		path,
		providerId: by.id,
	};
	const stood = existsSync(path);
	const cutter = await ownerNow();
	const cut: CutSaid = {
		at: Date.now(),
		...(cutter === undefined ? {} : { by: cutter }),
	};
	try {
		await memory.rememberHeldByUs(held, undefined, { cut });
	} catch (error) {
		if (error instanceof TreeGoing || error instanceof TreeHalfGone) {
			return undefined;
		}
		throw error;
	}
	return { held, stood };
}

/**
 * Take back the record written ahead of a cut that made no tree of its
 * own: this session's share of it only, while another session joined
 * it, unless a twin under another key names the path, whose holders
 * the record ahead was written with and whose record names what
 * stands. One whose cut left something standing that didn't before
 * stays, marked and held by its cutter, so what the cut left is named.
 */
async function endCutUnmade(
	begun: Begun | undefined,
	memory: TreeMemory | undefined,
	madeAt?: string,
): Promise<void> {
	if (begun === undefined || memory === undefined) return;
	const { held, stood } = begun;
	if (madeAt === held.path) return;
	if (madeAt === undefined && !stood && existsSync(held.path)) return;
	const twinned = memory
		.recall()
		.some(
			(one) => one.path === held.path && one.identity.key !== held.identity.key,
		);
	if (!twinned && (await memory.otherHolders(held.path)).length > 0) {
		await memory.forgetUsAsHolder(held.path);
		return;
	}
	// Its own record alone, by its key: a twin's at the path stays.
	await memory.whileUnusedSince(
		held.path,
		Number.POSITIVE_INFINITY,
		async () => true,
		held.identity.key,
	);
}

/**
 * Cut a tree for `request` through `by`, which the broker chose, and
 * hold it: written down before the cut where `by` says where it will
 * stand, and made whole once it answers. A cut that throws clears that
 * record unless it left something standing.
 */
export async function cutAfresh(
	by: TreeProvider,
	request: TreeRequest,
	options: TreeCallOptions | undefined,
	at: CutBy,
): Promise<HeldTree> {
	const { memory, trees, count } = at;
	const identity = treeIdentity(request);
	for (;;) {
		const begun = await beginCut(by, request, memory);
		let path: string;
		try {
			({ path } = await by.ensure(request, options));
		} catch (error) {
			await endCutUnmade(begun, memory);
			throw error;
		}
		// Cut somewhere other than it said: the record ahead named nothing.
		await endCutUnmade(begun, memory, path);
		// One handed back where a tree is held under another key stood.
		const stood = at
			.everything()
			.some((tree) => tree.path === path && tree.identity.key !== identity.key);
		const held: HeldTree = { identity, path, providerId: by.id };
		trees.push(held);
		// Awaited, though it costs a `ps` on the way out of every cut.
		// Left running in the background it is a write that may not
		// have happened when the caller gets the tree, and a one-shot
		// session can be gone by then: the record exists precisely so
		// the next session finds the tree, so losing the race loses
		// the tree, which is the fault this whole module was written
		// for. A few milliseconds against cutting a worktree is not a
		// cost worth that.
		try {
			await memory?.rememberHeldByUs(held, undefined, WHOLE);
			count.answered(held.path, !stood);
			return held;
		} catch (error) {
			if (
				memory === undefined ||
				!(error instanceof TreeGoing || error instanceof TreeHalfGone)
			) {
				throw error;
			}
			// The provider handed back a path a twin record under another
			// key names, as one provider files one tree under two, and a sweep
			// marked that twin: the tree isn't this session's while it is
			// removed, so it leaves the list, and the removal is waited
			// out or finished as the broker does for a record of its
			// own, before the tree is cut afresh.
			const mine = trees.indexOf(held);
			if (mine >= 0) trees.splice(mine, 1);
			await endTwinsRemoval(memory, at.roster(), held, error, at.wait, options);
		}
	}
}

/**
 * `found` as its provider's `answer` leaves it: whole, where the
 * provider answered for a tree whose record says it was being cut, as
 * a cut that was killed leaves one, and at the path the provider says.
 */
export function asAnswered(
	found: HeldTree,
	answer: { path: string } | undefined,
): HeldTree {
	if (answer === undefined) return found;
	if (!isBeingCut(found)) {
		return answer.path === found.path ? found : { ...found, path: answer.path };
	}
	const { cutting: _, ...whole } = found;
	return { ...whole, path: answer.path };
}

/**
 * Release `held` through `by`, which cut it, unless its record says it
 * was being cut and `by` says nothing stands: a cut killed before it
 * made anything left a record alone, and a release of nothing would
 * fail for good, as git's does on a folder that isn't there.
 */
export async function releaseCut(
	by: TreeProvider,
	held: HeldTree,
	options: TreeCallOptions | undefined,
): Promise<void> {
	if (
		isBeingCut(held) &&
		!existsSync(held.path) &&
		standsBy(() => [by])(held) === false
	)
		return;
	await by.release(held, options);
}
