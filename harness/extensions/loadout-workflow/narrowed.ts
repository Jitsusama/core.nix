/**
 * A search that names a tool loads that tool alone.
 *
 * pi's `tool_search` ranks every undeclared tool against the words of
 * a query and loads as many as its limit, and a session that wants one
 * tool names it, adds a few words of what it does and asks for two or
 * three: "jobs list background commands stop" brought `jobs`, and with
 * it `subagent` and `spend`, which share its words. On 16 December, in
 * 61 sessions of one cloud room, 326 tools were loaded by a search
 * whose words named a tool. 106 were the tool named; the other 220
 * came with it, 199 of them never called, and their declarations, 5,819
 * characters a turn across those sessions, were read until a
 * compaction put them down.
 *
 * Where a query holds the whole name of a tool that loads on demand,
 * the session is asking for that tool: what else the search loaded is
 * declared no more, before any model call reads it, and the result
 * names it so one search more brings it. A query that names no tool is
 * a search for one and is left as pi ran it.
 *
 * A name that is one plain word (`jobs`, `spend`, `ask`) is also a
 * word a search for something else may hold, as "ask other models about
 * a change" does, so it names its tool only as the query's first word,
 * where every search that meant one put it. A name with an underscore
 * names its tool wherever it stands.
 */

import type { LoadableTool } from "./loadable.ts";

/** What a search that named tools comes to. */
export interface NarrowedSearch {
	/** The named tools the session did not hold before the search. */
	readonly loaded: readonly LoadableTool[];
	/** The named tools it held already. */
	readonly held: readonly string[];
	/** What the search loaded beside them, to be declared no more. */
	readonly left: readonly string[];
}

/** The words of a query in order, a tool's name being one word. */
function wordsOf(query: string): string[] {
	return query.split(/[^A-Za-z0-9_]+/).filter((word) => word !== "");
}

/** The tools among `deferred` that a query's words name. */
function namedBy(
	query: string,
	deferred: readonly LoadableTool[],
): LoadableTool[] {
	const words = wordsOf(query);
	const anywhere = new Set(words);
	return deferred.filter((tool) =>
		tool.name.includes("_") ? anywhere.has(tool.name) : words[0] === tool.name,
	);
}

/**
 * What a search for `query` that loaded `found` comes to, among the
 * tools that load on demand and with `active` as the search left it.
 * Nothing when the query names none of them. A named tool the search's
 * limit left out is loaded with the rest. A tool in `wanted`, which
 * another search of the same turn named, is not left: searches of one
 * turn can end in either order, and the one that named it has said it
 * is loaded.
 */
export function narrowed(
	query: string,
	found: readonly string[],
	deferred: readonly LoadableTool[],
	active: ReadonlySet<string>,
	wanted: ReadonlySet<string> = new Set(),
): NarrowedSearch | undefined {
	const named = namedBy(query, deferred);
	if (named.length === 0) return undefined;
	const names = new Set([...named.map((tool) => tool.name), ...wanted]);
	const came = new Set(found);
	return {
		loaded: named.filter(
			(tool) => came.has(tool.name) || !active.has(tool.name),
		),
		held: named
			.filter((tool) => !came.has(tool.name) && active.has(tool.name))
			.map((tool) => tool.name),
		left: found.filter((name) => !names.has(name)),
	};
}

/** Whether a narrowed search differs from what pi's own did and said. */
export function changes(search: NarrowedSearch, found: readonly string[]) {
	return (
		search.left.length > 0 ||
		search.held.length > 0 ||
		search.loaded.some((tool) => !found.includes(tool.name))
	);
}

/** The first line of a tool's description, as pi's own result gives it. */
function firstLine(tool: LoadableTool): string {
	return tool.description.trim().split(/\r?\n/)[0] ?? "";
}

/** What the session reads in place of pi's result. */
export function narrowedSaid(search: NarrowedSearch): string {
	const { loaded, held, left } = search;
	const lines: string[] = [];
	if (loaded.length > 0) {
		lines.push(
			loaded.length === 1
				? "Loaded 1 tool, the one the search named. It is available from your next call:"
				: `Loaded ${loaded.length} tools, the ones the search named. They are available from your next call:`,
			...loaded.map((tool) => `- ${tool.name}: ${firstLine(tool)}`),
		);
		if (held.length > 0) {
			lines.push(`Loaded already, so call it as it is: ${held.join(", ")}.`);
		}
	} else {
		lines.push(
			`Nothing loaded: ${held.join(", ")} is loaded already, so call it as it is.`,
		);
	}
	if (left.length > 0) {
		lines.push(
			`Matched too and not loaded: ${left.join(", ")}. A search that names a tool loads it alone.`,
		);
	}
	return lines.join("\n");
}
