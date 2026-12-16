/**
 * A peer's asks of its person, taken back as its session ends for
 * good by its own choice (lib/mesh/asks-ended.ts): each is settled
 * while the peer still stands, so the presence before its end and the
 * one that says it ended both say no want, and its hypha's Journey
 * keeps one line of what was asked. An end a signal made, or one its
 * record can't tell from that, leaves every ask as it stood.
 */

import { join } from "node:path";
import { hosted } from "../../../lib/core/session/index.ts";
import { appendJourneyByPath } from "../../../lib/internal/quest/documents/append-journey.ts";
import { quitAsker } from "../../../lib/internal/session/quit-asker.ts";
import { loadedQuest } from "../../../lib/mesh/address.ts";
import { asksEndedLine, endWasChosen } from "../../../lib/mesh/asks-ended.ts";
import type { Peer } from "../../../lib/mesh/peer.ts";
import type { MeshState } from "./mesh.ts";

/**
 * Take back what `peer` asks its person, as its session ends for
 * good, where who asked its quit and its record say it chose that
 * end; `carried` says a carry held the session as its close landed.
 * Only the acts it holds for their word go (`peer.asks`). The emptied
 * presence is written before anything says the session ended, so a reader that only lists presences sees it once
 * without its asks. A session on no hypha, or one whose Journey can't
 * be written, still takes them back: an ask nothing can answer is
 * worse kept than unrecorded, and its log holds what it asked.
 */
export function endAsks(m: MeshState, peer: Peer, carried: boolean): void {
	const asks = peer.asks;
	if (asks.length === 0) return;
	const chosen = endWasChosen({
		session: peer.session,
		sessions: m.paths.sessions,
		asker: quitAsker(),
		hosted: hosted() !== undefined,
		carried,
	});
	if (!chosen) return;
	for (const { kind } of asks) {
		m.wanting.delete(kind);
		peer.settle(kind);
	}
	m.presences.settle();
	const line = asksEndedLine(peer.signature, asks);
	const hypha = loadedQuest(peer.session, m.paths.sessions);
	if (line === undefined || hypha === undefined) return;
	try {
		appendJourneyByPath(join(m.paths.quests, hypha), line);
	} catch {
		// Only the line is lost: the asks are taken back all the same.
	}
}
