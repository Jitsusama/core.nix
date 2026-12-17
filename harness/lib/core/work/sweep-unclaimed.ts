/**
 * Which aged trees no holder's claim covers, for the idle rules that
 * judge snapshots: git's own and another provider's ask it the same
 * way, so the reading stands once.
 */

import { resolvedPath as resolved } from "./in-use.ts";

/**
 * Those of `aged` no claim covers. A tree at, under or over a claimed
 * path is kept, and `kept` is told how many were, where any was, so a
 * sweep can say how many aged snapshots a claim kept from being judged.
 */
export function unclaimedAmong<T extends { path: string }>(
	aged: readonly T[],
	claims: readonly string[],
	kept?: (count: number) => void,
): T[] {
	const claimed = claims.map(resolved);
	const unclaimed = aged.filter(({ path }) => {
		const inside = (one: string) => one === path || one.startsWith(`${path}/`);
		return !claimed.some((one) => inside(one) || path.startsWith(`${one}/`));
	});
	if (aged.length > unclaimed.length) kept?.(aged.length - unclaimed.length);
	return unclaimed;
}
