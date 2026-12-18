/**
 * Other live pi sessions on the quest this one is loading.
 *
 * Two tabs on one quest write the same README, the same plan and the
 * same trees, and neither knows about the other: one tab's stage
 * change, Journey line or commit lands under the other's feet. `extend`
 * and `inoculate` refuse to put a second live session on one
 * (sessions/one-at-the-tip.ts); a session that comes onto one another way,
 * as a start that restores its quest does, is told who else is on it.
 *
 * Only a session whose recorded process still runs counts. Recency
 * and terminal panes are left out on purpose: a stale record named as
 * a live peer would teach people to ignore the notice.
 */

import { hostname } from "node:os";
import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { hosted } from "../../lib/core/session/host.ts";
import { ambientSession } from "../../lib/core/session/identity.ts";
import {
	currentProcessIdentity,
	localProcessDeps,
	type ProbeProcessDeps,
	probeProcess,
} from "../../lib/internal/quest/sessions/process-liveness.ts";
import type { QuestSession } from "../../lib/quest/index.ts";
import { findQuestEntry } from "./lifecycle.ts";
import { saySecondLive } from "./sessions/hypha-state.ts";
import type { QuestState } from "./state.ts";

/** The customType of the message naming a quest's peers. */
const PEERS_MESSAGE = "quest-workflow-peers";

/**
 * On startup, tell the model and the person who else is on the quest
 * this session resumed onto. Call before the session attaches. A reload
 * finds the same notice already in the session and says nothing.
 */
export function sayPeersOnStartup(
	state: QuestState,
	pi: ExtensionAPI,
	ctx: ExtensionContext,
): void {
	if (!state.questId) return;
	const sessions =
		findQuestEntry(state, state.questId)?.doc.frontMatter.sessions ?? [];
	const peers = livePeers(
		sessions,
		selfIdentity(ctx.sessionManager.getSessionId()),
	);
	const said = peersSaid(state.questId, peers);
	if (!said) return;
	const already = ctx.sessionManager
		.getEntries()
		.some(
			(e) =>
				e.type === "custom_message" &&
				e.customType === PEERS_MESSAGE &&
				e.content === said,
		);
	if (already) return;
	countSecondLive(state.questId, sessions, peers);
	pi.sendMessage({ customType: PEERS_MESSAGE, content: said, display: false });
	if (ctx.hasUI) ctx.ui.notify(said, "warning");
}

/**
 * Count into the machine's own pains, once a day a quest and waited on
 * by nothing, that a session loading `questId` found `peers` alive on
 * it (sessions/hypha-state.ts). One of `sessions` attached by hand is
 * meant, so a quest whose only live peers are such counts for nothing.
 */
export function countSecondLive(
	questId: string,
	sessions: readonly QuestSession[],
	peers: readonly Peer[],
): void {
	const meant = new Set(
		sessions.filter((one) => one.deliberate).map((one) => one.id),
	);
	if (peers.some((peer) => !meant.has(peer.id))) void saySecondLive(questId);
}

/** A session attached to the quest whose process is running elsewhere. */
export interface Peer {
	id: string;
	cwd?: string;
	pid: number;
}

/**
 * The sessions on a quest whose process is alive and is not this one.
 * A session with this process's pid is this tab, whichever session it
 * is now running; the same session id under another live process is a
 * peer, since that is the same conversation open twice.
 */
export function livePeers(
	sessions: readonly QuestSession[],
	self: { pid: number; hostId: string; session?: string } = selfIdentity(),
	deps: ProbeProcessDeps = localProcessDeps(),
): Peer[] {
	const peers: Peer[] = [];
	for (const session of sessions) {
		const proc = session.process;
		if (session.status === "detached" || !proc) continue;
		if (isThisTab(session, self)) continue;
		if (probeProcess(proc, deps) !== "matching") continue;
		peers.push({
			id: session.id,
			...(session.cwd ? { cwd: session.cwd } : {}),
			pid: proc.pid,
		});
	}
	return peers;
}

/**
 * Whether `session`'s record names this very process, and in a host
 * this conversation of it: this tab, whichever session it runs now.
 */
export function isThisTab(
	session: Pick<QuestSession, "process">,
	self: { pid: number; hostId: string; session?: string } = selfIdentity(),
): boolean {
	const proc = session.process;
	return (
		proc !== undefined &&
		proc.pid === self.pid &&
		proc.hostId === self.hostId &&
		(!proc.hosted || proc.hosted.session === self.session)
	);
}

function selfIdentity(session = ambientSession()): {
	pid: number;
	hostId: string;
	session?: string;
} {
	const identity = currentProcessIdentity(session);
	return {
		pid: identity?.pid ?? 0,
		hostId: identity?.hostId ?? hostname(),
		...(hosted() && session ? { session } : {}),
	};
}

/** One sentence naming the peers on a quest, or nothing when there are none. */
export function peersSaid(
	questId: string,
	peers: readonly Peer[],
): string | undefined {
	if (peers.length === 0) return undefined;
	// A session's id and folder are its README entry's, which can say
	// anything, so each is quoted as a JSON string, never framing of its own.
	const said = (text: string) => JSON.stringify(text);
	const named = peers
		.map(
			(p) =>
				`session ${said(p.id)}${p.cwd ? ` in ${said(p.cwd)}` : ""} (pid ${p.pid})`,
		)
		.join(", ");
	const who =
		peers.length === 1
			? "Another live pi session is"
			: `${peers.length} other live pi sessions are`;
	return `${who} on ${questId}: ${named}. Its writes to this hypha's README, plans and trees can land under yours; coordinate, or work in one of them.`;
}
