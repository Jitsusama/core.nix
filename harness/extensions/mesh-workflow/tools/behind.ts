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
 * its node's word of who asked its start, said now or kept in its
 * log from an earlier start; and where it reads nobody,
 * which way: its node said so, was not asked, or has not said. It
 * opens a line of its own
 * with its own heading, as each part of the listing does, since what
 * stands above it is partly peers' words.
 *
 * A machine's name, a cell's address and a program's name are a
 * node's words, each held to a name's shape where it is read
 * (lib/mesh/started-own.ts).
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import {
	type BehindRead,
	noneBehindSaid,
	personBehind,
} from "../../../lib/internal/session/person-behind.ts";

/** What the answer is worth, said after each yes. */
const WORTH =
	" This is the harness's reading, one thing it judges an act in their name by: no proof of who asked, and no word of what they asked for.";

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

/**
 * The line mesh_groups says of who is behind its session, as `read`.
 * A node that has not said is no word that nobody is, so the line
 * says a later call may read otherwise of that alone.
 */
function behindText(read: BehindRead): string {
	const { behind } = read;
	if (behind === undefined) {
		const later =
			read.none.node === "no-answer" ? " A later call may read otherwise." : "";
		return `\nPerson behind: none, as the harness reads it now. ${noneBehindSaid(read.none)}${later}`;
	}
	if (behind.by === "line") {
		return `\nPerson behind: yes. This session's log, or the one it rolled from, holds a line of theirs.${WORTH}`;
	}
	const node = behind.kept
		? `This session's log keeps the word of the node of ${behind.from}, which said`
		: `The node of ${behind.from} says`;
	if (behind.cell !== undefined) {
		return `\nPerson behind: yes, by one start alone. ${node} the cell ${behind.cell} said they were behind it as it asked this session's start. That word goes no further: a session this one starts is not theirs by it.${WORTH}`;
	}
	return `\nPerson behind: yes. ${node} they asked this session's start${askedBy(behind.surface)}.${WORTH}`;
}

/**
 * The line for `session`, read as the call is made, its node asked
 * once (lib/internal/session/person-behind.ts); nothing where the
 * call brings no session to read.
 */
export async function behindSaid(
	session: Pick<ExtensionContext, "sessionManager"> | undefined,
): Promise<string> {
	if (session === undefined) return "";
	return behindText(
		await personBehind(session, {
			branch: session.sessionManager.getEntries(),
		}),
	);
}
