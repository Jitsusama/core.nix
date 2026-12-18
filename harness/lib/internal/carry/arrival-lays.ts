/**
 * What an arrival lays beside its session before the session starts:
 * the READMEs of the quests above its own, and what of its quest's
 * scratch came with it. Neither fails the arrival: a session without
 * its lead's rules, or without its labs and notes, still starts, and
 * each that wasn't laid is told to whoever asked, as are the trees
 * its carry left where they stood (trees-left.ts).
 */

import { basename, join } from "node:path";
import { isQuest } from "../quest/workspace/above.ts";
import { aboveIn, layAbove } from "./above.ts";
import { archiveStands, holdsNoFile, nowhereIn } from "./archive-stands.ts";
import { carryOf } from "./arrival-holds.ts";
import type { Arriving } from "./arrive.ts";
import { absentSaid } from "./crossing.ts";
import type { Handover } from "./handover.ts";
import { messageOf } from "./message.ts";
import { aheadPlaced } from "./scratch-ahead-placed.ts";
import { saidOf } from "./scratch-goes.ts";
import { archiveNamedIn, noneToLay, withPacked } from "./scratch-laid.ts";
import { partsArrived } from "./scratch-late-parts.ts";
import { partsNamedIn } from "./scratch-parts.ts";
import { partsBeside } from "./scratch-parts-laid.ts";
import { partsTakenBefore } from "./scratch-parts-taken.ts";
import { takenBefore } from "./scratch-taken.ts";
import { layCrossed } from "./scratch-unzipped.ts";
import { treesLeftIn } from "./trees-left.ts";

/**
 * Lays what `handover` brought beside its session: the READMEs above
 * its quest, and the scratch, which is laid only for the session
 * `asked` to arrive, since a done file lies where a fenced command
 * can write one and names whatever session it likes. The trees it
 * says its carry left are told for that session alone too.
 */
export function layBeside(
	arriving: Arriving,
	handover: Handover,
	asked: boolean,
): void {
	aboveLaid(arriving, handover);
	if (!asked) return;
	scratchLaid(arriving, handover);
	const left = treesLeftIn(handover);
	if (left !== undefined) arriving.treesLeft?.(left, basename(arriving.from));
}

/**
 * Lays the archive `handover` names as its scratch into the quest's
 * scratch here, unzipped first where it crossed gzipped
 * (scratch-unzipped.ts), telling what was laid and what stayed, here
 * and where it was packed. A done file that says its scratch held
 * nothing is told as none to lay; one that says it went in parts
 * has them laid from where the node brings them, the folder of the
 * machine it left under `bulk` in the scratch
 * (scratch-parts-laid.ts), taken up where an earlier arrival of
 * the same carry left the laying, where every one has landed, and
 * is told they follow where one hasn't (scratch-late-parts.ts);
 * parts it names beside an archive are
 * told as not laid, beside whatever the archive brought; one that
 * says nothing of a
 * scratch, as an older harness's and a resting session's do, or
 * says one in another shape, is told nothing of. The
 * arrival waited for the archive while its session's file and its
 * trees' were still to come and a short while after, then came on
 * without it (crossing.ts), so one that isn't beside it by now is
 * told as not laid, with the size its done file gives it; so is one
 * under whose name a file of another size stands, which is left as
 * it lies, and one that holds nothing by its done file is told as
 * none to lay where it isn't there (archive-stands.ts). It waits
 * for no part: the node of the machine it left sends them once the
 * session has started here. One an earlier arrival of the same
 * carry laid whole, taken away since (scratch-taken.ts), is told as
 * that arrival's record says it was laid, and what the record says
 * of the taking is carried on to the one written now. One whose
 * done file says it follows a pass sent ahead is placed from the
 * folder those passes stand in (scratch-ahead-placed.ts), with
 * what its carry brought of the changes since.
 */
function scratchLaid(arriving: Arriving, handover: Handover): void {
	const name = archiveNamedIn(handover);
	const parts = partsNamedIn(handover);
	const { scratch } = arriving;
	const now = arriving.clock.now();
	const machine = basename(arriving.from);
	const { session } = handover;
	const carry = carryOf(handover.at);
	const before = takenBefore(handover, arriving.from);
	if (before !== undefined) {
		arriving.archiveTaken?.(before.taken);
		arriving.scratchLaid?.(withPacked(before.laid, handover), machine);
		return;
	}
	const stands =
		name === undefined
			? undefined
			: archiveStands(handover, arriving.from, name);
	const other = typeof stands === "object" ? stands.other : undefined;
	// A file of another size under its name is no archive of this
	// carry's: it is laid as one that isn't there, and left as it lies.
	const archive =
		name === undefined
			? undefined
			: stands === "stands"
				? join(arriving.from, name)
				: nowhereIn(arriving.from, name);
	const absent =
		name === undefined ? undefined : absentSaid(handover, name, other);
	const came = { handover, scratch, from: machine, now, archive, absent };
	const none = stands !== "stands" && holdsNoFile(handover);
	const laid =
		aheadPlaced(came) ??
		(archive === undefined
			? (partsArrived(parts, { machine, scratch, now, session, carry }) ??
				noneToLay(handover))
			: none
				? { laid: true, files: 0, bytes: 0, ...saidOf([]) }
				: layCrossed({
						archive,
						scratch,
						now,
						...(absent === undefined ? {} : { absent }),
						unlaid: partsBeside(parts),
					}));
	if (laid === undefined) return;
	// Parts an earlier arrival of this carry laid and took are said as
	// taken still: this record is written over that one.
	const taken =
		typeof parts === "object" && archive === undefined
			? partsTakenBefore(handover, arriving.from, parts)
			: undefined;
	if (taken !== undefined && laid.laid) arriving.partsTaken?.(taken);
	arriving.scratchLaid?.(withPacked(laid, handover), basename(arriving.from));
}

/**
 * Lays the READMEs of the quests above the carried one, as the done
 * file names them, beside the scratches its own lies in (above.ts),
 * so the session wakes inside its lead's orchestration. None is laid
 * where the arrival names no place for them, as off a room, or where
 * the done file names another quest than the one whose scratch it
 * arrived in: one quest's handover never sets another's rules. A done
 * file that says none, as an older harness's, leaves what an earlier
 * carry laid, and is told as that: a pi runs the harness it was
 * started with, so one started before carries took these along still
 * writes such a file, and the session it carried arrives outside its
 * lead's orchestration. Trees no session held are asked to arrive
 * under their quest's own id, which no done file chooses: none is
 * laid, taken away or said for them, whatever their done file names.
 * A session's done file sets them for its quest whether or not the
 * session's own file came, since every session of the quest here
 * reads them, and why one wasn't laid is told either way: whoever
 * asked decides whom it reaches, a pi that starts or a record alone.
 * Each that isn't laid is then told to whoever
 * asked and fails nothing: a session without its lead's rules still
 * starts. What is told reaches the session as the machine's words, so
 * another quest a done file names is said only where it is a quest's
 * id: its parser holds the name to plain characters, at any length.
 */
function aboveLaid(arriving: Arriving, handover: Handover): void {
	const { aboveInto } = arriving;
	const arrivedFor = basename(arriving.scratch);
	if (aboveInto === undefined || arriving.session === arrivedFor) return;
	const left = arriving.aboveLeft;
	if (handover.above === undefined) {
		// Every session's carry says which it took, none among them, since
		// they were taken along: only a done file from before says nothing.
		left?.(
			`Its done file names no README of the hyphae above ${arrivedFor}, as a harness from before carries took them along writes one: a pi runs the harness it was started or last reloaded with, whatever was laid on its machine since. So none was laid; a carry of it from a machine that holds them, by a pi started or reloaded since, brings them.`,
		);
		return;
	}
	if (handover.quest !== arrivedFor) {
		const named = isQuest(handover.quest)
			? handover.quest
			: "another hypha, by a name that is no hypha's id and so isn't said here";
		left?.(
			`Its done file names ${named}, not ${arrivedFor} it arrived for, so the READMEs of the hyphae above it weren't laid.`,
		);
		return;
	}
	try {
		const above = aboveIn(handover.above);
		if (above !== undefined) layAbove(aboveInto, arrivedFor, above);
	} catch (error) {
		left?.(
			`The READMEs of the hyphae above ${arrivedFor} weren't laid: ${messageOf(error)}`,
		);
	}
}
