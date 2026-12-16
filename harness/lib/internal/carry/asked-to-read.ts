/**
 * The forms of pi-carry a program asks to read this machine and
 * change nothing on it: `left`, whether each session here left by a
 * carry (left.ts), and `brings`, whether a carry would bring a folder
 * (brings.ts). Each answers and exits by itself, so the script asks
 * here once and goes on only where neither was asked.
 */

import { bringsAsked } from "./brings.ts";
import { leftAsked } from "./left.ts";

/** Answers `left` or `brings` and exits, where `positionals` ask one; else nothing. */
export async function askedToRead(
	positionals: readonly string[],
	values: Readonly<Record<string, string | undefined>>,
): Promise<void> {
	if (positionals[0] === "left") await leftAsked(positionals, values);
	if (positionals[0] === "brings") await bringsAsked(positionals, values);
}
