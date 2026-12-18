/**
 * Whether what `pi-carry lays` lays late on this machine is said to
 * the machine the session left, and whether a laying before it left
 * that word unsaid.
 *
 * A late laying writes the arrival's record anew and, on a room, says
 * the same home by the node's outbox (scratch-late.ts, parent-late.ts,
 * scratch-taken.ts): a room's record rides nowhere, and the machine
 * left lets go of what it kept by that word alone. A room was known
 * by the worker socket its node names to what it starts
 * (../away/room.ts), which the session's own pi bears. The room's
 * node asks the same laying as the last part of a scratch lands, and
 * it names the socket to that run only where its sessions run as its
 * own account: on a room that runs them as another, the run names
 * none. On 18 December two scratches that crossed in parts were laid
 * so: each record said when, each word home still said the scratch
 * wasn't laid, and the machine each session left kept its copy with
 * nothing to tell it to let go.
 *
 * So a laying says home wherever the session's arrival did: where the
 * word that arrival put in its hypha's outbox stands
 * (arrival-home.ts), whoever runs the laying and whatever its
 * environment names. An arrival puts that word there only on a room,
 * and no carry takes a handover folder along with a scratch
 * (scratch-goes.ts). A word that is there and can't be looked at is
 * taken as standing: the word home then fails aloud and stays owed,
 * where taking it for none would drop it with nothing said.
 *
 * And a laying that said nothing home is mended by the next asking:
 * a record that names a late laying its arrival's own word doesn't,
 * `scratchLate` or `parentLaid`, is owed home as one that bears the
 * mark is ({@link owesHome}). The records of 18 December read so, as
 * does each a room writes while its harness is from before this, and
 * the session's pi asks for them as a run begins.
 *
 * What it doesn't do: say home for an arrival whose own word never
 * reached the outbox, asked by a run that names no socket either,
 * and no later asking says it then, since the record bears no mark
 * and no word stands to hold it against; ask again by itself where
 * the node's one asking couldn't say the word home, which waits for
 * the session's next run or a hand; or tell the arrival's word from
 * a file a command put in its place, since the outbox lies in a
 * hypha's scratch, where a fenced command can write. What such a
 * command gains is a word under its own hypha's outbox, which it
 * could write itself, written by a program outside its fence, on a
 * machine a person sits at too, with the gap between the look at the
 * outbox and the write that an arrival's record already has.
 */

import { lstatSync } from "node:fs";
import { dirname, join } from "node:path";
import { type Arrived, newestArrival } from "./arrival-from.ts";
import { arrivalHomeOf, wordHome } from "./arrival-home.ts";
import { isMissing } from "./beside-record.ts";

/**
 * Whether the word of `session`'s arrival stands in the outbox under
 * `scratch`: a plain file, in an outbox and a handover that are
 * folders themselves, so no link below the scratch is followed to
 * it, as none is to write it. One that is there and can't be looked
 * at stands.
 */
function wordStands(scratch: string, session: string): boolean {
	try {
		const word = arrivalHomeOf(scratch, session);
		const outbox = dirname(word);
		return (
			lstatSync(dirname(outbox)).isDirectory() &&
			lstatSync(outbox).isDirectory() &&
			lstatSync(word).isFile()
		);
	} catch (error) {
		return !isMissing(error);
	}
}

/**
 * Whether a late laying for `session` says home what it laid: on a
 * `room`, always; elsewhere, where the word of its newest arrival
 * under `workspaces` stands in that hypha's outbox
 * ({@link wordStands}). Never where no arrival of the session is
 * recorded here, or `session` is none or no plain name.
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
	return wordStands(join(workspaces, newest.under), session);
}

/** The times a late laying writes in a record that its word home says too. */
const LAID_LATE = ["scratchLate", "parentLaid"];

/**
 * Whether a word home is owed of `session`'s arrival `newest` under
 * `workspaces`: where its record bears the mark of one, or names a
 * late laying, by its time, that the arrival's own word in the
 * outbox doesn't. That word is one that stands
 * ({@link wordStands}), came whole and is stamped as the record is:
 * a word of another arrival, as one under way since, is owed
 * nothing by this record, and where none stands nothing says a room.
 */
export function owesHome(
	newest: Arrived,
	workspaces: string,
	session: string,
): boolean {
	const { record } = newest;
	if (record.scratchOwed === true) return true;
	const late = LAID_LATE.filter((name) => typeof record[name] === "string");
	if (record.whole !== true || late.length === 0) return false;
	const scratch = join(workspaces, newest.under);
	if (!wordStands(scratch, session)) return false;
	const word = wordHome(scratch, session);
	if (word?.whole !== true || word.at !== record.at) return false;
	return late.some((name) => word[name] !== record[name]);
}
