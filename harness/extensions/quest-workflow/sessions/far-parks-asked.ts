/**
 * What a call that seals a hypha says to the sessions parked on it out
 * of a wake file's reach, apart from the call's own steps so that the
 * file of those steps stays one a reader can hold.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { discoverQuests } from "../../../lib/internal/quest/discovery/discovery.ts";
import { appendHarnessLog } from "../../../lib/internal/quest/documents/harness-log.ts";
import { parkedWithQuest } from "../../../lib/internal/session/park.ts";
import {
	askSealedParks,
	sealedParksSaid,
} from "../../../lib/internal/session/sealed-parks.ts";
import type { QuestState } from "../state.ts";
import type { QuestResult, QuestToolParams } from "../verbs/shared.ts";

/**
 * Ask the mesh to wake the sessions parked on the hyphae this call
 * sealed that no wake file here reaches, one parked on a worker
 * machine or on another machine (lib/internal/session/sealed-parks.ts),
 * and say after the call's answer, hypha by hypha, whom it sent the
 * ask and whom it could not, keeping each line in that hypha's log.
 * `before` is what read sealed as the call began: a hypha is asked of
 * only where this call sealed it, so a refusal, a dry run and a call
 * that found it sealed already ask nothing, and nobody is sent an
 * ending's ask again by a call that ended nothing.
 */
export function withFarParksAsked(
	state: QuestState,
	pi: ExtensionAPI,
	params: QuestToolParams,
	ids: readonly string[],
	before: ReadonlyMap<string, string>,
	result: QuestResult,
): QuestResult {
	if (!result.ok) return result;
	const sealed = [...sealedNow(state, ids)].filter(([id]) => !before.has(id));
	if (sealed.length === 0) return result;
	const how = params.action === "conclude" ? "concluded" : "retired";
	const named = sealed.map(([id]) => id);
	const said = pi.events ? askSealedParks(pi.events, named, how) : undefined;
	const lines: string[] = [];
	for (const [id, dir] of sealed) {
		const line = sealedParksSaid(id, said, parkedWithQuest(id));
		if (!line) continue;
		appendHarnessLog(dir, line);
		lines.push(sealed.length > 1 ? `${id}: ${line}` : line);
	}
	if (lines.length === 0) return result;
	return { ...result, message: `${result.message} ${lines.join(" ")}` };
}

/**
 * The hyphae among `ids` that read concluded or retired now, each with
 * its folder. A call ends a document too, which parks no session, and
 * a batch may leave one of its hyphae open: asked of one still open, a
 * session parked on it would be woken to an ending that isn't.
 */
export function sealedNow(
	state: QuestState,
	ids: readonly string[],
): Map<string, string> {
	const { index } = discoverQuests(state.questsRoot);
	const sealed = new Map<string, string>();
	for (const id of ids) {
		const entry = index.quests.get(id);
		const status = entry?.doc.frontMatter.status;
		if (entry && (status === "concluded" || status === "retired"))
			sealed.set(id, entry.dir);
	}
	return sealed;
}
