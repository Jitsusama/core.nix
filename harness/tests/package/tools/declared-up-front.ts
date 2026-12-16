/**
 * Why each tool a session declares as it starts is worth reading on
 * every turn.
 *
 * A declared tool's whole declaration is read again on every turn of
 * every session, at the cache-read price; a tool registered with
 * `exposure: "deferred"` costs a line in the index of tools that load
 * on demand, and one `tool_search` in the sessions that want it
 * (extensions/loadout-workflow). So a tool most sessions call is
 * cheaper declared, and one they seldom call is cheaper loaded. Nothing
 * held a new tool to that choice: it was declared unless its writer
 * thought to defer it, and by 15 December 2026 the tools one cloud
 * machine's sessions declared and never called had cost 212 dollars to
 * carry in ten days.
 *
 * Each tool this package registers declared says here why, in a line a
 * reader can check. A tool registered declared with no line fails
 * `hosted-loads-add-no-process-listeners.test.ts`, which loads every
 * extension as pi does and so reads what is registered, not what a
 * search of the source finds. Give a new tool `exposure: "deferred"`,
 * or its line here with the count that earns it.
 *
 * Only what registering activates is read. pi's own tools (`read`,
 * `edit`, `write`, `tool_search`) and one a setting turns on
 * (`codemode`) are not this package's to declare, and a tool another
 * package or an MCP server registers is its own: the daily measure's
 * Declared, Called table (scripts/declared-called.ts) prices every one
 * of those a session held and never called.
 */

/**
 * The line each declared tool stands on.
 *
 * A count is the sessions that called the tool, of the 189 that worked
 * on one cloud machine from 4 to 16 December 2026, or of the 134 that
 * held it where it was registered within those days, as
 * scripts/declared-called.sql reads that machine's ledger. Characters
 * are its declaration's. The audit's bar is a quarter of sessions
 * (`DECLARE_SHARE` in extensions/spend-workflow/audit.ts): a tool
 * under it says what keeps it declared all the same, and what would
 * move it.
 */
export const WHY_DECLARED: Readonly<Record<string, string>> = {
	ask: "0 of 189, at 1,605 characters: under the bar. It asks the person at a session and refuses where there is none, as in most a cell starts on a cloud machine, so the count says nothing of a session a person is at. It stays until its registration follows whether a person is there.",
	away: "6 of 189, at 1,159 characters: under the bar. It has to be at hand the moment the person says they are leaving, and the rules that go with its declaration say how every run ends. It stays until its registration follows whether a person is there.",
	bash: "186 of 189.",
	hypha: "133 of the 134 that held it.",
	memory_recall: "50 of 189, at 466 characters: just over the bar.",
	memory_retain:
		"43 of 189, at 612 characters: just under the bar. It stays beside memory_recall until a trial shows a session still keeps what it learns with it loaded on demand.",
	mesh_groups: "135 of 189.",
	mesh_read: "138 of 189.",
	mesh_recall: "61 of the 134 that held it.",
	mesh_send: "184 of 189.",
	result_query: "64 of 189.",
	review_offer: "142 of 189.",
	review_see: "111 of 189.",
	session_recall: "83 of 189.",
	show_person:
		"22 of 189, at 4,983 characters: under the bar, and the dearest such. It is for a session a person is at. It stays until its registration follows whether a person is there.",
	standing: "175 of 189.",
	web_read:
		"14 of 189, at 312 characters: under the bar. Loading it on demand would save about 230 characters a turn; it stays until a trial shows a session still reads the web with it loaded so.",
	web_search:
		"12 of 189, at 382 characters: under the bar. Loading it on demand would save about 300 characters a turn; it stays until a trial shows a session still searches the web with it loaded so.",
	work: "161 of 189.",
};

/** What {@link WHY_DECLARED} fails to say of the tools a session declares. */
export interface Unexplained {
	/** Declared as a session starts, with no line saying why. */
	readonly unsaid: readonly string[];
	/** Lines for tools no session declares as it starts any more. */
	readonly gone: readonly string[];
}

/** Hold the tools a session declares as it starts against their lines. */
export function unexplained(
	declared: readonly string[],
	why: Readonly<Record<string, string>> = WHY_DECLARED,
): Unexplained {
	const said = new Set(
		Object.entries(why)
			.filter(([, line]) => line.trim() !== "")
			.map(([name]) => name),
	);
	const held = new Set(declared);
	return {
		unsaid: declared.filter((name) => !said.has(name)),
		gone: Object.keys(why).filter((name) => !held.has(name)),
	};
}
