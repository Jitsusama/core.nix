/**
 * The declarations a session's requests leave out, kept as its head
 * first left them out, so a restart onto code that hides other names
 * doesn't move the tools its provider cached.
 *
 * A tool may hide a declaration: it stays callable and is never listed
 * (pi's `prepareLoadout`). pi leaves a hidden name out of every
 * request, the first system message's tools included, and those tools
 * lead the request. So a name the code starts hiding leaves the middle
 * of the list a running session already sent, and one it stops hiding
 * comes back into it; either way each tool after it moves, the
 * provider finds no cached prefix, and the session's next call writes
 * its whole context again. On 16 December 2026 the old name of the
 * hypha tool was hidden so, 13th or 14th of 51 to 69 tools, and on one
 * cloud machine 40 of the 40 first calls after that restart missed
 * their cache, 33 of them reading nothing, at a list price of $150.23.
 *
 * The names are a session's from when it first runs this: its start
 * reads the last set its log keeps, and a log that keeps none is given
 * the code's own. A later restart, onto code that hides more or fewer,
 * answers with what the log keeps, so a running session's head stays
 * as it was sent and the change reaches the sessions begun after it.
 *
 * Two calls are not kept. A session whose log holds no set, restarted
 * onto code that hides other names than the code it last ran: its log
 * can't say what its head left out, so it takes the code's own and
 * writes its context once. And a fork cut from before the set was
 * written, which pi copies without it: a session begun on this code
 * writes its set ahead of its first message, so only a session older
 * than this, forked from a message before its first restart onto it,
 * is such a one.
 *
 * A session keeps its set for as long as it runs, past the hour its
 * cache is kept, so a name the code stops hiding stays out of an old
 * session's requests until the session ends. Nothing here moves the
 * set at a point where the head is written anew anyway.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";

/** The session entry that keeps the names a session's head left out. */
export const HIDDEN_ENTRY = "head-hidden";

/** What that entry holds: the names, and the tool that hides them. */
interface HiddenKept {
	readonly owner: string;
	readonly names: readonly string[];
}

/** A session's log, as far as its start reads it for what it kept. */
interface Logged {
	readonly sessionManager: { getEntries(): readonly unknown[] };
}

/**
 * The names `owner` hides from the session `pi` runs, asked at each
 * loadout: what the session's log keeps, or `names`, the code's own,
 * which a session keeping none is given as it starts. Before any
 * session starts they are the code's, and nothing is kept.
 */
export function hiddenAtHead(
	pi: Pick<ExtensionAPI, "on" | "appendEntry">,
	owner: string,
	names: readonly string[],
): () => string[] {
	let kept: readonly string[] = names;
	pi.on("session_start", (_event, ctx: Logged) => {
		const before = lastKept(ctx.sessionManager.getEntries(), owner);
		kept = before ?? names;
		if (before === undefined) {
			const keeping: HiddenKept = { owner, names: [...names] };
			try {
				pi.appendEntry(HIDDEN_ENTRY, keeping);
			} catch {
				// A log that takes no entry keeps no set: the session runs on the
				// code's names, as one did before this, and its start goes on.
			}
		}
	});
	return () => [...kept];
}

/** The last set of names `entries` keep for `owner`, where one is whole. */
function lastKept(
	entries: readonly unknown[],
	owner: string,
): readonly string[] | undefined {
	for (let at = entries.length - 1; at >= 0; at--) {
		const names = keptBy(entries[at], owner);
		if (names !== undefined) return names;
	}
	return undefined;
}

/** The names `entry` keeps for `owner`, when it is such an entry. */
function keptBy(entry: unknown, owner: string): readonly string[] | undefined {
	if (typeof entry !== "object" || entry === null) return undefined;
	const { type, customType, data } = entry as Record<string, unknown>;
	if (type !== "custom" || customType !== HIDDEN_ENTRY) return undefined;
	if (typeof data !== "object" || data === null) return undefined;
	const { owner: by, names } = data as Record<string, unknown>;
	if (by !== owner || !Array.isArray(names)) return undefined;
	return names.every((name) => typeof name === "string") ? names : undefined;
}
