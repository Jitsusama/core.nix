/**
 * The forms of pi-carry a program asks to read this machine and
 * change nothing that stays on it: `left`, whether each session here
 * left by a carry (left.ts), `brings`, whether a carry would bring a
 * folder (brings.ts), and `reads` and `packs`, which a session's
 * own carry runs inside that session's fence to read a checkout and
 * make its bundle and patch (fenced-forms.ts). Each answers and exits
 * by itself, so the script asks here once and goes on only where
 * none was asked.
 */

import { bringsAsked } from "./brings.ts";
import { fencedFormAsked } from "./fenced-forms.ts";
import { leftAsked } from "./left.ts";

/** Answers `left`, `brings`, `reads` or `packs` and exits, where `positionals` ask one; else nothing. */
export async function askedToRead(
	positionals: readonly string[],
	values: Readonly<Record<string, string | undefined>>,
): Promise<void> {
	if (positionals[0] === "left") await leftAsked(positionals, values);
	if (positionals[0] === "brings") await bringsAsked(positionals, values);
	await fencedFormAsked(positionals, values);
}
