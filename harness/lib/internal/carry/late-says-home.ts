/**
 * Whether what `pi-carry lays` lays late on this machine is said to
 * the machine the session left.
 *
 * A late laying writes the arrival's record anew and, on a room, says
 * the same home by the node's outbox (scratch-late.ts, parent-late.ts,
 * scratch-taken.ts): a room's record rides nowhere, and the machine
 * left lets go of what it kept by that word alone. A room was known
 * by the worker socket its node names to what it starts
 * (../away/room.ts), which the session's own pi bears. The room's
 * node asks the same laying as the last part of a scratch lands, and
 * on a room whose sessions run as an account of their own that run
 * names no socket. On 18 December two scratches that crossed in parts
 * were laid so: each record said when, each word home still said the
 * scratch wasn't laid, and the machine each session left kept its
 * copy with nothing to tell it to let go.
 *
 * So a laying says home wherever the session's arrival did: where the
 * word that arrival put in its hypha's outbox stands
 * (arrival-home.ts), whoever runs the laying and whatever its
 * environment names. An arrival puts that word there only on a room,
 * and no carry takes a handover folder along with a scratch
 * (scratch-goes.ts), so one stands on no machine a person sits at.
 *
 * What it doesn't do: say home for an arrival whose own word never
 * reached the outbox, asked by a run that names no socket either; or
 * tell the arrival's word from a file a command put in its place,
 * since the outbox lies in a hypha's scratch, where a fenced command
 * can write. What such a command gains is a word under its own
 * hypha's outbox, which it could write itself.
 */

import { lstatSync } from "node:fs";
import { dirname, join } from "node:path";
import { newestArrival } from "./arrival-from.ts";
import { arrivalHomeOf } from "./arrival-home.ts";

/**
 * Whether a late laying for `session` says home what it laid: on a
 * `room`, always; elsewhere, where the word of its newest arrival
 * under `workspaces` stands in that hypha's outbox: a plain file, in
 * an outbox and a handover that are folders themselves, so no link
 * below the scratch is followed to it, as none is to write it. Never
 * where no arrival of the session is recorded here, or `session` is
 * none or no plain name.
 */
export function lateSaysHome(
	workspaces: string,
	session: string | undefined,
	room: boolean,
	now: number = Date.now(),
): boolean {
	if (room) return true;
	if (session === undefined) return false;
	const newest = newestArrival(session, workspaces, now);
	if (newest === undefined) return false;
	try {
		const word = arrivalHomeOf(join(workspaces, newest.under), session);
		const outbox = dirname(word);
		return (
			lstatSync(dirname(outbox)).isDirectory() &&
			lstatSync(outbox).isDirectory() &&
			lstatSync(word).isFile()
		);
	} catch {
		// No word stands there, or none to be looked at: none was said.
		return false;
	}
}
