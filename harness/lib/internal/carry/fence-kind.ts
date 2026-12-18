/**
 * The fence kinds a done file may name (fence.ts says what each is
 * and how a session is started under one).
 *
 * Apart from fence.ts because every reader of a done file asks this,
 * and fence.ts reads a session's `PI_SANDBOX` through the sandbox
 * itself: 115 files that a process packing one tree (tree-hand.ts)
 * compiled at each start to learn three words.
 */

import type { FenceKind } from "../../mesh/presence.ts";

/** Every kind a done file may name. */
const FENCE_KINDS: readonly FenceKind[] = ["none", "fence", "strict"];

/** Whether a done file's field names a fence kind. */
export function isFenceKind(value: unknown): value is FenceKind {
	return FENCE_KINDS.some((kind) => kind === value);
}
