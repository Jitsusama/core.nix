/**
 * Hearing that a change of this session's quest landed, said by
 * whoever merged it, on any machine.
 *
 * A merge nobody said is told to the person as one that told them
 * nothing (lib/mesh/looks/untold.ts). A machine knew a merge was said
 * only from its own landings, or from the trailer a merge commit of
 * the tool's carries, so a squash or a rebase the tool made on
 * another machine, which leaves no such commit, read here as untold:
 * a false line to the person, on a merge that did tell them. Every
 * landing a tool says is told to its repository's network on every
 * machine (landing-notes.ts), so that note is the word: a session
 * that hears it for a change its quest's record keeps writes the
 * change as said, before the net judges it.
 *
 * It writes the change's judgement alone, never the machine's
 * landings, so a note forged in the form hides one line and says
 * nothing landed. One stat a note: the record is asked of the one
 * change the note names, under the hearing session's quest, which is
 * the folder the net reads. The quest is the one the peer has in
 * hand, and read from the session's record, as the net reads it,
 * only where the peer names none: a machine not yet brought the
 * quest's own folder.
 */

import { stat } from "node:fs/promises";
import { messageOf } from "../../../lib/internal/carry/message.ts";
import { loadedQuest } from "../../../lib/mesh/address.ts";
import {
	ownChangesBeside,
	proposedFileOf,
} from "../../../lib/mesh/looks/own-changes.ts";
import { keepJudged } from "../../../lib/mesh/looks/untold.ts";
import type { Message } from "../../../lib/mesh/message.ts";
import { landingNoted } from "../landing-notes.ts";
import type { MeshState } from "./mesh.ts";

/**
 * The customType of the log entry for a landing heard that couldn't
 * be kept as said, and why: the net may then say it untold.
 */
export const LANDING_UNKEPT = "mesh-landing-heard-unkept";

/** What of a peer hearing a landing reads. */
type Hearer = Pick<MeshState, "pi" | "paths" | "peer">;

/** The sessions that said a failure, by their pi, so each says it once. */
const SAID_FAILED = new WeakSet<object>();

/**
 * Keep the change `message` says landed as said, where it is a
 * landing's note and the record of this session's quest keeps that
 * change: true where this call wrote it. Nothing for any other
 * message, a session on no quest, or a change the quest never
 * proposed here; false too where another session wrote it first.
 */
export async function keepLandingHeard(
	m: Hearer,
	message: Message,
	now = Date.now(),
): Promise<boolean> {
	if (!m.peer || !m.paths.looks) return false;
	const noted = landingNoted(message);
	if (!noted) return false;
	const quest = m.peer.quest ?? loadedQuest(m.peer.session, m.paths.sessions);
	if (!quest) return false;
	const file = proposedFileOf(
		ownChangesBeside(m.paths.looks),
		quest,
		noted.url,
	);
	if (!file) return false;
	try {
		await stat(file);
	} catch (error) {
		// No such change in this quest's record: the note is another's news.
		if (error instanceof Error && "code" in error && error.code === "ENOENT") {
			return false;
		}
		throw error;
	}
	return keepJudged(file, "said", now);
}

/**
 * {@link keepLandingHeard}, off the turn that heard `message`: never
 * waited on and never thrown from, since a message is routed whatever
 * a record says. A failure is said once a session, in its log.
 */
export function hearLanding(m: Hearer, message: Message): void {
	void keepLandingHeard(m, message).catch((error: unknown) => {
		if (SAID_FAILED.has(m.pi)) return;
		SAID_FAILED.add(m.pi);
		m.pi.appendEntry(LANDING_UNKEPT, {
			id: message.id,
			why: messageOf(error),
		});
	});
}
