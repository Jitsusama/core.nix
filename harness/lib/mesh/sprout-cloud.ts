/**
 * A start its node places, asked of a cloud machine: which starts say
 * the need, and how a mycelium that takes none says so. The tool's
 * start and a need's own both say it here, so neither names no machine
 * and no need, which at a node's own socket begins on the machine its
 * asker sits at.
 */

import type { SproutAnswer, Sprouting } from "./sprout.ts";

/** The need a start its node places says, in the node's word. */
const CLOUD = "cloud";

/**
 * `sprouting` saying it needs a cloud machine, where its node places
 * it, or nothing where it is placed by nothing: a worker's start is
 * pinned to its own machine or the one beside it, and one that names
 * a machine starts there. A node weighs how new a machine's kit is
 * only for work that needs a cloud machine.
 */
export function askedOfACloudMachine(
	sprouting: Sprouting,
): Sprouting | undefined {
	if (sprouting.worker || sprouting.on?.trim()) return undefined;
	return { ...sprouting, needs: [CLOUD] };
}

/** How clap says a program takes no `--need`, as an older mycelium's sprout does. */
const NO_NEED_TAKEN = /unexpected argument '--need/u;

/**
 * Whether `answer` is this machine's mycelium taking no need on a
 * sprout, which it says before it asks any node, so nothing began.
 */
export function tookNoNeed(answer: SproutAnswer): boolean {
	return !(answer.ok || answer.mayLand) && NO_NEED_TAKEN.test(answer.reason);
}
