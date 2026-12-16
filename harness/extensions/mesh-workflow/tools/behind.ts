/**
 * Whether a person is behind this session, as mesh_groups says it of
 * its own peer.
 *
 * A session asked who it works for had nothing of the harness's to
 * read: it reasoned from its node's list of sessions or from how it
 * was started, and said no person where the harness, asked the same
 * of a review to post in their name, says there is one. This says
 * the harness's own answer (lib/internal/session/person-behind.ts)
 * and what it rests on: a line of theirs in the session's log, or
 * its node's word of who asked its start. It opens a line of its own
 * with its own heading, as each part of the listing does, since what
 * stands above it is partly peers' words.
 *
 * A machine's name, a cell's address and a program's name are a
 * node's words, each held to a name's shape where it is read
 * (lib/mesh/started-own.ts).
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import {
	type Behind,
	personBehind,
} from "../../../lib/internal/session/person-behind.ts";
import { behindStart } from "../../../lib/mesh/started-own.ts";

/** What the answer is worth, said after each yes. */
const WORTH =
	" This is the harness's reading, one thing it judges an act in their name by: no proof of who asked, and no word of what they asked for.";

/** How long the node gets to answer the one ask a listing makes. */
const NODE_WITHIN_MS = 3_000;

/**
 * Ask the node at `socket` once who is behind this process's start. A
 * start its node says is still going is given no time here: the reads
 * a session makes as it begins wait one out, and a hold its node
 * keeps no line of says the same for good (lib/mesh/started-own.ts),
 * which would cost every listing three seconds and some fifteen asks.
 */
const askedOnce = (socket: string) => behindStart(socket, NODE_WITHIN_MS, 1, 0);

/**
 * How the line names the `surface` a node proved asked a start: a
 * program of theirs by its word, and the command by its own name,
 * since it is no program they hold as they hold a launcher.
 */
function askedBy(surface: string | undefined): string {
	if (surface === undefined) return "";
	if (surface === "command") return ", by the mycelium sprout command";
	return `, from their ${surface}`;
}

/** The line mesh_groups says of who is `behind` its session. */
function behindText(behind: Behind | undefined): string {
	if (behind === undefined) {
		return "\nPerson behind: none, as the harness reads it now. It finds no line of theirs in this session's log and no word of its node that they asked its start, or it runs for another session, or its node says its start has no person. A node not asked, or one that gave no answer, reads the same, and a later call may read otherwise.";
	}
	if (behind.by === "line") {
		return `\nPerson behind: yes. This session's log, or the one it rolled from, holds a line of theirs.${WORTH}`;
	}
	const node = `The node of ${behind.from}`;
	if (behind.cell !== undefined) {
		return `\nPerson behind: yes, by one start alone. ${node} says the cell ${behind.cell} said they were behind it as it asked this session's start. That word goes no further: a session this one starts is not theirs by it.${WORTH}`;
	}
	return `\nPerson behind: yes. ${node} says they asked this session's start${askedBy(behind.surface)}.${WORTH}`;
}

/**
 * The line for `session`, read as the call is made; nothing where the
 * call brings no session to read.
 */
export async function behindSaid(
	session: Pick<ExtensionContext, "sessionManager"> | undefined,
): Promise<string> {
	if (session === undefined) return "";
	return behindText(
		await personBehind(session, {
			branch: session.sessionManager.getEntries(),
			ask: askedOnce,
		}),
	);
}
