/**
 * The top of a tree an arrival makes in a room's shared trees, laid
 * so another account may stand in it.
 *
 * A start's holder runs as the node's account and must stand in the
 * start's folder before the launcher drops to the session's account
 * (VTE40Q's ruling on QEZTLZ's finding): a top only its owner may
 * enter leaves a session standing in it regrown or brought back after
 * a boot nowhere, and a top an arrival made took whatever the
 * arrival's umask gave it. So a top this arrival made is laid whole
 * for its owner and for every other account to enter and no more
 * (XL4N3E's ruling), keeping the set bits it took from the folder it
 * was made in. The top is the folder a tree's `src` lies in, or the
 * tree itself where it lies right in the shared trees. A folder that
 * stood before the arrival keeps what it had and gains only the
 * entering it lacked; one that can be entered already is not touched,
 * so a folder another account owns is never said shut for a change
 * that was none.
 *
 * It is set on the folder held open for the rename, and a tree that
 * is its own top is opened as a folder and never through a link. A
 * folder is set whole only where it is the very one this arrival
 * made, known by the disk's number for it and the time it was made
 * (stands-as.ts): another folder moved under a tree's name since is
 * left as it is and said, and one put where the made folder stood
 * only gains entering, as any that stood. So no name a fenced command
 * swapped has another folder's mode set.
 *
 * What it doesn't do: open what lies under the top. A tree's `src`
 * and all in it keep the mode the arrival's umask made them with. A
 * room's arrivals run under one that lets other accounts enter and
 * read (022, as read on a room), so there the top was all that shut
 * the tree, and laying it lets every account on the room that names
 * `src` read the tree; under a umask that shuts `src` the node still
 * couldn't stand in it, and nothing here says so. A top that can't be
 * set leaves the tree arrived, its line saying what that costs. On a
 * disk that keeps no time of making a made folder reads as one that
 * stood, and a tree that is its own top as another's: the first
 * gains entering alone, the second is left and said.
 */

import { closeSync, constants, fchmodSync, fstatSync, openSync } from "node:fs";
import { join } from "node:path";
import { type HeldFolder, saidOfHeld } from "./held-folder.ts";
import { openStandsAs } from "./stands-as.ts";

/** A top an arrival made: its owner's whole, and every other account's to enter. */
const TOP = 0o711;

/** What a top that stood gains where it lacks it: entering, for its group and the rest. */
const ENTERING = 0o011;

/** Every bit of a mode that says who may do what, the three set ones with them. */
const MAY = 0o7777;

/** The three set bits, which a made top keeps as the folder it was made in gave them. */
const SET = 0o7000;

/** How a tree's line ends where its top couldn't be laid. */
const COSTS =
	"Until it can be entered, the node can't start a session standing in it again after a boot.";

/**
 * Lays the top of a tree put into the folder held as `into`, which
 * lies at `dir`: that folder, or the tree `tree` in it where the tree
 * is its own top. `made` is what the folder this arrival made stands
 * as (stands-as.ts), or nothing where the top stood before it. The
 * folder opened is set whole where it is that one; a held folder that
 * isn't only gains entering, and a tree that isn't is left. Answers
 * what the tree's line says where the top couldn't be laid.
 */
export function topLaid(
	into: Pick<HeldFolder, "at">,
	dir: string,
	tree: string | undefined,
	made: string | undefined,
): string | undefined {
	const shut = (why: string) =>
		`Its top couldn't be laid for another account to enter: ${why}. ${COSTS}`;
	let file: number | undefined;
	try {
		file =
			tree === undefined
				? openSync(into.at, constants.O_RDONLY | constants.O_DIRECTORY)
				: openSync(
						join(into.at, tree),
						constants.O_RDONLY | constants.O_DIRECTORY | constants.O_NOFOLLOW,
					);
		const its = made !== undefined && openStandsAs(file) === made;
		if (tree !== undefined && !its) {
			return shut(
				"another folder than the one this arrival made stands under its name by now",
			);
		}
		const had = fstatSync(file).mode & MAY;
		const laid = its ? (had & SET) | TOP : had | ENTERING;
		// Asked only where it changes something: a folder another account
		// owns refuses even the mode it has.
		if (laid !== had) fchmodSync(file, laid);
		return undefined;
	} catch (error) {
		return shut(saidOfHeld(into, dir, error));
	} finally {
		if (file !== undefined) closeSync(file);
	}
}
