/**
 * Which reading through the node a call comes to, once this machine's
 * own files answered it: the verbs that read a hypha another machine
 * keeps (far.ts), and a close or its undo, which asks the machine
 * that keeps one to do it and else says where it is kept
 * (close.ts). The sessions of a hypha this machine holds ask no node:
 * where none is at work here, the cells the mesh shows on it are said
 * after that (cells.ts).
 */

import { workerSocket } from "../../../../lib/mesh/worker-socket.ts";
import { getQuestEntry } from "../../lookup.ts";
import type { QuestState } from "../../state.ts";
import type { QuestResult, QuestToolParams } from "../shared.ts";
import { extending, heldSessions } from "./cells.ts";
import { type Bus, closeFar, fromHere, undoFar } from "./close.ts";
import {
	asksNode,
	type FarPresent,
	loadFar,
	locateFar,
	onMesh,
	readFar,
	showFar,
} from "./far.ts";

/**
 * `here`, this machine's answer to `sessions` of the one hypha
 * `params.id` names, which its files hold: where it says none is at
 * work, the cells `present` shows extending the hypha are said after
 * it, as a session on another machine leaves no log here to be read
 * as at work. A machine that names a worker socket is called a room,
 * whether or not a node is asked anything. It answers `here` for any
 * other answer.
 */
export async function orOnMesh(
	state: QuestState,
	params: QuestToolParams,
	here: Extract<QuestResult, { ok: true }>,
	present: FarPresent = onMesh,
): Promise<QuestResult> {
	const atWork = here.details?.sessions;
	const named = params.id?.trim();
	if (!named || !Array.isArray(atWork) || atWork.length > 0) return here;
	const id = getQuestEntry(state, named)?.doc.frontMatter.id;
	if (id === undefined) return here;
	const place = workerSocket() === undefined ? "machine" : "room";
	return heldSessions(here, extending(await present(), id), place);
}

/**
 * What `here` came to, or, where it was refused for an id this
 * machine's files hold nothing by and the machine has a node to ask,
 * what the node's answer comes to (far.ts), for the verbs that only
 * read. `locate` answers that no hypha owns an id rather than
 * refusing it, so it is asked for then. `sessions` answered for a
 * hypha this machine holds is said the mesh's cells on it where none
 * is at work here ({@link orOnMesh}). A close refused for such an
 * id asks the machine that keeps the hypha to close it, or says where
 * it is kept, and on a machine with no node to ask says that; an undo
 * refused that names such a hypha asks that machine the same way
 * (close.ts). `bus` is pi's, on which a close made there asks the
 * mesh to wake the sessions parked on the hypha.
 */
export async function orOfNode(
	state: QuestState,
	params: QuestToolParams,
	here: QuestResult,
	signal?: AbortSignal,
	bus?: Bus,
): Promise<QuestResult> {
	if (params.action === "locate") {
		return asksNode(state, params.id ?? params.query)
			? locateFar(state, params, here, undefined, signal)
			: here;
	}
	if (params.action === "conclude" || params.action === "retire") {
		return closeFar(state, params, here, signal, fromHere(bus));
	}
	if (params.action === "undo") {
		return asksNode(state, params.id) ? undoFar(params, here, signal) : here;
	}
	if (here.ok) {
		return params.action === "sessions" ? orOnMesh(state, params, here) : here;
	}
	if (!asksNode(state, params.id)) return here;
	switch (params.action) {
		case "load":
			return loadFar(here, params.id);
		case "show":
		case "status":
			return showFar(state, params, here, undefined, signal);
		case "sessions":
		case "expand":
		case "ancestors":
			return readFar(state, params, here, undefined, signal);
		default:
			return here;
	}
}
