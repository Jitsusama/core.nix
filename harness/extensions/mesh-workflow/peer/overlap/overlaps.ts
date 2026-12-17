/**
 * A session told of the other live sessions on its quest, by its own
 * harness, as a standing note (lib/mesh/overlap.ts).
 *
 * Who is on the quest is read again before each run, so a session
 * learns of one that joined at its next prompt and never by a turn of
 * its own: the one that joins is in a run already, and it is the one
 * that writes to the others. The note stands while the session has not
 * said what it holds, and again where what it said clashes with
 * another's; said once, it is silent however many come and go.
 *
 * The first time a session is told of another, that is a line of the
 * quest's record, so a measure reads when the overlap was found and
 * that the cell's own harness found it.
 */

import { join } from "node:path";
import { othersOnQuest } from "../../../../lib/mesh/on-quest.ts";
import {
	ABOUT_QUEST,
	keepOverlap,
	MOST_WITH,
	overlapSaid,
	overlapsOf,
	questStanding,
	untoldOf,
} from "../../../../lib/mesh/overlap.ts";
import type { StandingContextWording } from "../../../../lib/prompt/standing.ts";
import type { MeshState } from "../mesh.ts";

/** How the note reads in the prompt and as a change. */
export const OVERLAP_STANDS: StandingContextWording = {
	customType: "mesh-overlap",
	inPrompt: (text) => `\n\n[Overlap] ${text}`,
	changed: (text) =>
		`[Overlap] Now: ${text ?? "nothing this session shares with another session on its hypha is unsettled as it stands."} This supersedes what was said of overlaps earlier.`,
};

/** What a session's reading of its quest's overlap gives the wiring. */
export interface Overlaps {
	/** Read who is on the quest and what was said, before a run. */
	refresh(): Promise<void>;
	/** What the session is told now, or nothing. */
	said(): string | null;
}

/** This session's reading of the overlap on its quest. */
export function createOverlaps(
	m: Pick<MeshState, "peer" | "paths" | "presences">,
): Overlaps {
	let said: string | null = null;
	return {
		async refresh() {
			const peer = m.peer;
			const quest = peer?.quest;
			if (peer === undefined || quest === undefined || !m.paths.quests) {
				said = null;
				return;
			}
			try {
				const others = await othersOnQuest(
					{ session: peer.session, quest },
					await m.presences.listed(),
				);
				if (others.length === 0) {
					said = null;
					return;
				}
				const questDir = join(m.paths.quests, quest);
				const lines = overlapsOf(questDir);
				const standing = questStanding(
					{ session: peer.session, addresses: peer.addresses },
					others,
					lines,
				);
				said = overlapSaid(quest, standing);
				const untold =
					standing.own === undefined
						? untoldOf(peer.session, others, lines)
						: [];
				if (said !== null && untold.length > 0) {
					keepOverlap(questDir, {
						kind: "told",
						at: new Date().toISOString(),
						quest,
						cell: peer.signature,
						session: peer.session,
						about: ABOUT_QUEST,
						with: untold
							.slice(0, MOST_WITH)
							.flatMap((one) => one.addresses[0] ?? []),
					});
				}
			} catch {
				// Presences or the record unreadable now: what was said
				// stands, and the next run reads again.
			}
		},
		said: () => said,
	};
}
