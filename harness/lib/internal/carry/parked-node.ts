/**
 * What a parked landing asks of its machine's node, over the worker
 * socket (parked-lands.ts says when and why): the record of the hold
 * it runs in, the session's presence, what a wake starts that hold
 * with, and the hold's park.
 *
 * The presence is said on a connection that stays open until this
 * process ends, as a pi's does: the node counts a session while the
 * connection that said it holds, and keeps its presence past the
 * close only once the hold it ran in is parked. Where the landing
 * doesn't park after all, that connection is closed (`absent`), so
 * the pi started in its place says the session's presence as the only
 * one that does. Each other ask opens a
 * connection of its own, as the node takes them (lib/internal/reload/
 * laid.ts), and all come from this one process, which the node finds
 * the hold by.
 *
 * The park is the ask a parking session's own makes of its node
 * (`ParkOwn`, lib/mesh/own-hold.ts), with the instant a timed wake
 * travelled with where one did. Nothing else is tried where it is
 * refused: a park with no time would rest the session past the
 * instant it named.
 */

import type { Socket } from "node:net";
import { replyFrom } from "../../mesh/worker-said.ts";
import {
	askHeld,
	nameAgain,
	nodeSaid,
	parkOwn,
	takeBackAgain,
} from "../reload/laid.ts";
import type { NodeAnswer, NodeAsks } from "./parked-lands.ts";
import type { SaidPresence } from "./parked-presence.ts";

/** How long the node gets to take a presence before it is given up. */
const PRESENT_WITHIN_MS = 10_000;

/** The most of the node's answer to a presence read: a longer one is none. */
const MOST_ANSWER = 64 * 1024;

/**
 * Says `presence` to the node at `socket` on a connection left open,
 * answering once the node has taken or refused it, or why it never
 * answered. A connection that fails later says nothing more: the
 * process is on its way out by then. `held` is given the connection
 * as it opens, for a caller that may close it. The asking itself is
 * the one every ask of a hold's node goes by (`nodeSaid`).
 */
export function present(
	socket: string,
	presence: SaidPresence,
	withinMs: number = PRESENT_WITHIN_MS,
	held: (connection: Socket) => void = () => {},
): Promise<NodeAnswer> {
	return nodeSaid<NodeAnswer>(
		socket,
		{ Presence: { presence } },
		withinMs,
		replyFrom,
		MOST_ANSWER,
		held,
	);
}

/** The asks of the node at `socket`, made by this process. */
export function nodeAsksAt(socket: string): NodeAsks {
	const saying: Socket[] = [];
	return {
		held: () => askHeld(socket),
		present: (presence) =>
			present(socket, presence, PRESENT_WITHIN_MS, (connection) =>
				saying.push(connection),
			),
		absent: () => {
			for (const connection of saying.splice(0)) connection.destroy();
		},
		name: (command) => nameAgain(socket, command),
		unname: () => takeBackAgain(socket),
		park: (wakesAt) => parkOwn(socket, wakesAt),
	};
}
