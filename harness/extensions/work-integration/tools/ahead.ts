/**
 * What a halt says is still ahead of it, under the paths in conflict.
 *
 * A replay halts a commit at a time, and a halt that names only the commit
 * it stopped on reads as the last one. A branch whose later commits change
 * the same file halts again at each, so the halt counts them and names
 * them (core's `work/ahead.ts`): whoever settles it then knows at the
 * first halt how many more to expect, and can settle each in turn or
 * abandon and replay the branch another way, rather than meeting them one
 * by one. It says "may", since whether a commit halts turns on how the one
 * before it was settled.
 */

import type { Ahead } from "../../../lib/core/work/ahead.ts";
import { noun, verb } from "../../../lib/ui/count.ts";

/** How many of the commits ahead are named before the rest are counted. */
const NAMED = 5;

/**
 * Lines saying which commits still to replay change a path in conflict,
 * or none when no commit ahead does.
 */
export function aheadLines(
	ahead: Ahead | undefined,
	conflicted: readonly string[],
): string[] {
	if (ahead === undefined || ahead.again.length === 0) return [];
	const { left, again } = ahead;
	const some = again.length;
	const [only] = conflicted;
	const where =
		conflicted.length === 1 && only !== undefined
			? only
			: "a file in conflict here";
	const which =
		some < left
			? `${some} of the ${left} commits still to replay`
			: left === 1
				? "The one commit still to replay"
				: `All ${left} commits still to replay`;
	const rest = some - NAMED;
	return [
		`   ${which} ${verb(some, "changes", "change")} ${where} too, so ${verb(some, "it", "each")} may halt here again:`,
		...again.slice(0, NAMED).map((one) => `     ${one.commit} ${one.subject}`),
		...(rest > 0 ? [`     and ${rest} ${noun(rest, "other")}`] : []),
	];
}
