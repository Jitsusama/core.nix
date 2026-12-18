/**
 * A room's wake: the word a cloud machine's watcher (room-wake) lays in
 * a lane's steer inbox for a mesh question or answer sent to it, «A mesh
 * message waits for you: ID from FROM (INTENT)», from the machine, by
 * room-wake. It was laid to wake a lane whose harness passed such a
 * message by as its own, which this harness no longer does
 * (lib/mesh/message.ts fromOwnProcess), so it only points at a message
 * the mesh hands the session itself and keeps until it is read.
 *
 * Handed over as a user's words, it went into pi's queue while a run
 * was under way, and since the watcher looks every few seconds it came
 * mostly after the session had read the message. Sessions were refused
 * their own carry as «messages wait for it» for such words alone, and
 * the carry's end of the run moved them into the editor, where they
 * held every later carry and reload as «text is typed and unsent». So a wake naming a
 * message the session has read is passed by, noted in its log; one
 * naming a message not yet read goes to a run under way as words that
 * ask no turn (no-turn.ts), which pi keeps out of its queue; and an
 * idle session is woken by it as before.
 */

import type { Steer } from "../../../lib/mesh/steer.ts";
import { FROM_MACHINE } from "../../../lib/mesh/steer-who.ts";
import type { MeshState } from "./mesh.ts";

/** The program a room's wake names as its writer. */
export const ROOM_WAKE = "room-wake";

/** The log entry that says a wake named a message the session had read. */
export const WAKE_PASSED = "mesh-wake-passed";

/** The words a room's wake says, naming the message by its id. */
const POINTS_AT = /^A mesh message waits for you: (\S+) from /;

/** The message a room's wake points at, by id, where `one` is one. */
export function wakeNames(
	one: Pick<Steer, "from" | "by" | "act" | "text">,
): string | undefined {
	if (one.from !== FROM_MACHINE || one.by !== ROOM_WAKE) return undefined;
	if (one.act !== undefined) return undefined;
	return POINTS_AT.exec(one.text)?.[1];
}

/**
 * Whether the message `id` reached this session already: taken in this
 * runtime, or below the read marker a start catches up from.
 */
export function readHere(
	m: Pick<MeshState, "seen" | "peer" | "transport">,
	id: string,
): boolean {
	if (m.seen.has(id)) return true;
	const marker = m.peer ? m.transport.lastRead(m.peer.addresses) : undefined;
	return marker !== undefined && id <= marker;
}

/**
 * Take `one` where it is a room's wake that asks no turn: passed by for
 * a message the session has read, or handed by `hand` with no turn into
 * a run under way. Answers whether it was taken; an idle session's wake
 * for a message not yet read is left to start a turn, as it was laid to.
 */
export function tookWake(
	m: Pick<MeshState, "seen" | "peer" | "transport" | "ctx" | "pi">,
	one: Steer,
	inbox: string,
	hand: (one: Steer, inbox: string) => void,
): boolean {
	const id = wakeNames(one);
	if (id === undefined) return false;
	if (readHere(m, id)) {
		try {
			m.pi.appendEntry(WAKE_PASSED, { file: one.file, id });
		} catch {
			// A log that can't be written: passed by all the same.
		}
		return true;
	}
	if (m.ctx?.isIdle?.() ?? true) return false;
	hand(one, inbox);
	return true;
}
