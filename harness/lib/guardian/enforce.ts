/**
 * Fail-closed enforcement for guardable commands.
 *
 * When a guardian detects its target but the command is in a shape
 * the model cannot fully parse (command substitution, a subshell, a
 * brace group, control flow), the gate must block rather than let
 * the command through unreviewed. Detection stays broad; this is the
 * check that turns an unparseable guardable command into a reissue.
 *
 * The refusal says which guard holds the command and what of it, so
 * whoever wrote a long line knows which part to take out of it: a
 * refusal that named neither was met by sessions whose line held a
 * loop that only waited on a file beside one `gh` that only read.
 */

import { tokenize } from "../command/tokenize.ts";
import type { GuardianBlock } from "./types.ts";

/** Which guard refuses a shape, and what it holds on the command. */
export interface UnreadBy {
	/** The guard, as the policy names it. */
	readonly guard?: string;
	/** What it holds, in words that end the sentence naming the guard. */
	readonly holds?: string;
}

/** The sentence naming the guard, and the short way on it gives. */
function said(by: UnreadBy): { who: string; way: string } {
	const guard = by.guard ? `The ${by.guard} guard` : "A guard";
	if (by.holds === undefined) {
		return {
			who: ` ${guard} is the one that holds something on it.`,
			way: "",
		};
	}
	return {
		who: ` ${guard} holds ${by.holds}.`,
		way: " What the guard holds, given a call of its own, leaves the rest to run as it is written.",
	};
}

/**
 * Block a command whose shape is outside the supported grammar,
 * with a reason that asks for a simpler form and names the guard
 * refusing it when `by` says which, asked only of a shape that is
 * refused. Returns undefined (allow) for a supported shape. `within`
 * is what the command's substitutions hold, where the guard reads
 * them: each is held to the same grammar, so a group or a loop inside
 * a quoted word is refused as it is outside one.
 */
export function blockIfUnsupported(
	command: string,
	by?: () => UnreadBy,
	within: readonly string[] = [],
): GuardianBlock | undefined {
	const line = [command, ...within]
		.map((text) => tokenize(text))
		.find((read) => !read.supported);
	if (!line) return undefined;
	const { who, way } = by ? said(by()) : { who: "", way: "" };
	return {
		block: true,
		reason: `This command is in a shape the gate cannot fully review (${line.unsupportedReason}), and it is refused so that nothing a guard here holds runs unread inside it.${who} Reissue it in a simple form, without command substitution, a subshell, a brace group or control flow, so it can be reviewed.${way}`,
	};
}
