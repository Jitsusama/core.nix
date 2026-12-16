/**
 * An ask from outside that this session begin again on its own
 * conversation (lib/internal/reload/begin-again.ts), in the mesh's
 * hands: taken from its steer inbox, handed to its seat's follower,
 * and each answer sent to the cell that asked.
 *
 * The follower weighs the ask and says each answer on pi's bus; this
 * sends it. Three answers are this file's own, since no follower is
 * there to give them: that the session has begun again since it was
 * asked, as a parked one has by the time it reads its inbox; that
 * nothing in it can ask its node for a start, as off a room; and, at
 * a start, that it is back, to each asker the process before left
 * for or still held an ask of.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import {
	BEGIN_AGAIN_ENTRY,
	type BeginAgainAsk,
	type BeginAgainSaid,
	beganSince,
	beginAgainNote,
	beginAgainOf,
	beginAgainWords,
	onBeginAgainSaid,
	owedAsksIn,
	processBegan,
} from "../../../lib/internal/reload/begin-again.ts";
import type { Steer } from "../../../lib/mesh/steer.ts";
import { FROM_PERSON, isAddress } from "../../../lib/mesh/steer-who.ts";
import { tellAgainAsker } from "../tells.ts";
import type { MeshState } from "./mesh.ts";

/** An answer and the ask it answers. */
interface Answer {
	readonly ask: BeginAgainAsk;
	readonly said: BeginAgainSaid;
}

/**
 * Answers said before this session is a peer, which a start sends once
 * it is: a follower made by a reload answers what it took up as it is
 * made, and no extension starts before another by rule.
 */
const unsent = new WeakMap<MeshState, Answer[]>();

/** Why a session with no follower stays, and what begins such a one again. */
const NO_SEAT: BeginAgainSaid = {
	is: "stays",
	why: "nothing in it can ask its node to start it again: it is no room's seat, or it follows nothing (it runs off a room, in a host, with no screen, from another pi's command, or with following switched off)",
	mends:
		"What would satisfy it: the ask reaches a room's seat alone; such a session begins again by its person's own restart in its window, or its host's",
};

/** Send `said` to whoever made `ask`, or keep it until this session is a peer. */
function send(m: MeshState, { ask, said }: Answer): void {
	const { peer } = m;
	if (!peer) {
		const kept = unsent.get(m) ?? [];
		kept.push({ ask, said });
		unsent.set(m, kept);
		return;
	}
	const words = beginAgainWords(ask, said);
	const by = ask.by.toUpperCase();
	// The person's own ask is answered where they read: in its window.
	if (!isAddress(by)) {
		if (m.ctx?.hasUI) {
			m.ctx.ui.notify(
				`Asked to begin again: ${words}`,
				said.is === "stays" ? "warning" : "info",
			);
		}
		return;
	}
	const message = tellAgainAsker(
		peer,
		m.transport,
		by,
		words,
		said.is === "stays",
		m.presences.all(),
	);
	if (message) m.seen.add(message.id);
}

/** Write `said` in the session's log and send it. */
function answer(m: MeshState, ask: BeginAgainAsk, said: BeginAgainSaid): void {
	try {
		m.pi.appendEntry(
			BEGIN_AGAIN_ENTRY,
			beginAgainNote(ask, said.is, processBegan(), Date.now()),
		);
	} catch {
		// A stale runtime has no log to write to; the asker is told all the same.
	}
	send(m, { ask, said });
}

/** Hear each answer a seat's follower says, and send it. */
export function hearAgainSaid(m: MeshState): void {
	if (!m.pi.events) return;
	onBeginAgainSaid(m.pi.events, (ask, said) => send(m, { ask, said }));
}

/**
 * Take the `again` steer `one`: answer it here where this pi began
 * after it was asked or nothing follows the session, and else hand it
 * to the seat's follower, which answers it on the bus.
 */
export function takeAgain(m: MeshState, one: Steer): void {
	const ctx = m.ctx;
	if (!ctx) return;
	const ask: BeginAgainAsk = {
		by: one.from ?? FROM_PERSON,
		at: one.at ?? new Date().toISOString(),
	};
	const began = processBegan();
	if (beganSince(ask, began)) {
		answer(m, ask, {
			is: "began",
			session: ctx.sessionManager.getSessionId(),
			folder: ctx.cwd,
			since: new Date(began).toISOString(),
		});
		return;
	}
	const follower = beginAgainOf(ctx);
	if (follower === undefined) answer(m, ask, NO_SEAT);
	else follower.ask(ask);
}

/**
 * At a start, once this session is a peer again: tell each asker an
 * earlier process left for, or still held an ask of, that it is back,
 * with how long it was away where that process said when it left; and
 * send what was said before there was a peer to send it.
 */
export function tellBegunAgain(
	m: MeshState,
	started: ExtensionContext,
	branch: readonly unknown[],
): void {
	const began = processBegan();
	for (const { ask, leftAt } of owedAsksIn(branch, began)) {
		answer(m, ask, {
			is: "began",
			session: started.sessionManager.getSessionId(),
			folder: started.cwd,
			since: new Date(began).toISOString(),
			...(leftAt === undefined ? {} : { awayMs: Date.now() - leftAt }),
		});
	}
	const kept = unsent.get(m) ?? [];
	unsent.delete(m);
	for (const one of kept) send(m, one);
}
