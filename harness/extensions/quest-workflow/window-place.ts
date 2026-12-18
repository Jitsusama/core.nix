/**
 * Where a hypha's session window goes under niri: beside the window the
 * session itself last had, and the library then tries its asker's.
 *
 * Nothing here names a session above it. Until 16 December a window
 * went to the workspace of a marked hypha's session, that one's first
 * and the rest after it by title (P9R1KI [871f8a4f], KP0L6A [03caeb43]),
 * and the launcher was handed that session's address and a workspace
 * named for it. The launcher places a window by what it is handed, so
 * it is handed only what the harness holds: the session's name here,
 * with its hypha and who asked beside it (spawn-launcher.ts).
 */

import { join } from "node:path";
import { stateDir } from "../../lib/internal/paths.ts";
import type { QuestIndex } from "../../lib/internal/quest/discovery/discovery.ts";
import type { HandedPlace } from "../../lib/internal/quest/reopening/hand-over.ts";
import {
	createPresences,
	type Presence,
	windowTitle,
} from "../../lib/mesh/presence.ts";
import type { WindowPlace } from "../../lib/terminal/index.ts";
import { questSessionName } from "./render.ts";

/** The window titles presence last gave, newest first. */
function titlesOf(presences: readonly Presence[]): string[] {
	return [...presences]
		.sort((a, b) => (b.at ?? "").localeCompare(a.at ?? ""))
		.flatMap((one) => (one.title ? [one.title] : []));
}

/**
 * Where the window of a session on `questId`, in `cwd`, goes: beside
 * the windows `session` itself last had, newest first, and none for a
 * session that is new.
 */
export function windowPlaceFor(
	questId: string,
	cwd: string,
	index: QuestIndex,
	presences: readonly Presence[],
	session?: string,
): WindowPlace {
	const title = windowTitle(handedPlaceFor(questId, index).title, cwd);
	const own = titlesOf(
		presences.filter((one) => session !== undefined && one.session === session),
	);
	return { beside: own, title };
}

/**
 * What the launcher is told of a session on `questId` to place its
 * window: its session name as its window's title will read it.
 */
export function handedPlaceFor(
	questId: string,
	index: QuestIndex,
): HandedPlace {
	const entry = index.quests.get(questId);
	const title = entry ? questSessionName(entry.dir, entry.doc) : undefined;
	return title ? { title } : {};
}

/** What `session`'s presence on this machine says, where it has one. */
export function presenceHere(session: string): Presence | undefined {
	return createPresences(join(stateDir("mesh-workflow"), "presence")).of(
		session,
	);
}

/** Every peer's presence on this machine, as the mesh last wrote it. */
export function presencesHere(): Presence[] {
	return createPresences(join(stateDir("mesh-workflow"), "presence")).all();
}

/**
 * Every address a presence on this machine lists, in capitals, for
 * telling a cell's address from a word. One of capitals alone
 * (`KESTRL`) reads as a word, so a mission is held to name a cell by
 * one only where a cell goes by it. The daily count read the mesh for
 * that and what a cell is told of its mission did not, so on 18
 * December two of the six missions one machine counted as unreadable
 * were never asked for again in plain words.
 */
export function cellsKnown(): ReadonlySet<string> {
	return new Set(
		presencesHere().flatMap((one) =>
			one.addresses.map((address) => address.toUpperCase()),
		),
	);
}
