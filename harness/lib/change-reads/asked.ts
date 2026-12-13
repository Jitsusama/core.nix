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

/** A `view` asked for a change's comments, or to open it in a browser. */
const VIEWS_ELSE = /(?:^|\s)(?:--comments|-c|--web|-w)(?=\s|$)/;

/** The fields a `view` is asked for as JSON, where it names them bare. */
const JSON_FIELDS = /(?:^|\s)--json(?:[=\s]\s*([A-Za-z][A-Za-z,]*))?(?=\s|$)/;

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
