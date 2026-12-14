/**
 * Whether a command that looks at one change asks for what a watch
 * tells: its checks, its state and its place in a merge queue.
 *
 * GitHub's `gh pr` and the tools of other hosts made after it take
 * the same two verbs and the same flags, so a host's forms ask here
 * rather than each keeping the list. A `view` asked for a change's
 * comments, for the browser or for fields that hold none of its state
 * is a session reading something else.
 */

/**
 * What ends a word of a command, as a pattern's lookahead: a blank,
 * the command's end, a redirect, or the bracket or backtick closing
 * a substitution. A flag or a repository's name is whole only before
 * one.
 */
export const ENDS_A_WORD = String.raw`(?=[\s;&|)<>\`]|$)`;

/**
 * What ends a change's number, as a pattern's lookahead: what ends a
 * word, but for a redirect, since digits hard against one are the
 * shell's descriptor, as the 2 of `2>&1`. So digits the shell joins
 * to more, as a branch's `12-mend`, are no number either.
 */
export const ENDS_A_NUMBER = String.raw`(?=[\s;&|)\`]|$)`;

/**
 * Where a program's name starts, as a pattern's lookbehind: not
 * inside a longer name, so `fake-gh` is not `gh` and `./gh` is.
 */
export const STARTS_A_PROGRAM = String.raw`(?<![\w.-])`;

/** A `view` asked for a change's comments, or to open it in a browser. */
const VIEWS_ELSE = new RegExp(
	String.raw`(?:^|\s)(?:--comments|-c|--web|-w)${ENDS_A_WORD}`,
);

/** The fields a `view` is asked for as JSON, where it names them bare. */
const JSON_FIELDS = new RegExp(
	String.raw`(?:^|\s)--json(?:[=\s]\s*([A-Za-z][A-Za-z,]*))?${ENDS_A_WORD}`,
);

/** The JSON fields of a change that say what a watch tells. */
const STATE_FIELDS: ReadonlySet<string> = new Set([
	"state",
	"statusCheckRollup",
	"mergeStateStatus",
	"mergeable",
	"mergedAt",
	"merged",
	"closed",
	"closedAt",
]);

/**
 * Whether `verb` with the `rest` of its command reads what a watch
 * tells. `checks` always does. A `view` does unless it asks for
 * comments, a browser, or JSON fields that name none of a change's
 * state; fields this can't read, quoted ones among them, count.
 */
export function readsChangeState(verb: string, rest: string): boolean {
	if (verb === "checks") return true;
	if (VIEWS_ELSE.test(rest)) return false;
	const fields = JSON_FIELDS.exec(rest)?.[1];
	if (fields === undefined) return true;
	return fields.split(",").some((field) => STATE_FIELDS.has(field));
}
