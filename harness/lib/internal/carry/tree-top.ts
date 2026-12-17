/**
 * The top of a tree an arrival makes in a room's shared trees, laid
 * so another account may stand in it.
 *
 * A start's holder runs as the node's account and must stand in the
 * start's folder before the launcher drops to the session's account
 * (VTE40Q's ruling on QEZTLZ's finding): a top only its owner may
 * enter leaves a session standing in it regrown or brought back after
 * a boot nowhere, and a top an arrival made took whatever the
 * arrival's umask gave it. So the top is laid whole for its owner and
 * for every other account to enter and no more: nothing in it is
 * listed to them. The top is the folder a tree's `src` lies in, or
 * the tree itself where it lies right in the shared trees. A folder
 * that stood before the arrival keeps what it had and gains only the
 * entering it lacked.
 *
 * It is set on the folder held open for the rename, and a tree that
 * is its own top is opened as a folder and never through a link, so
 * no name a fenced command swapped has another folder's mode changed.
 *
 * Nothing else about the tree moves: what lies under the top keeps
 * what it was made with, and a top that can't be set leaves the tree
 * arrived, its line saying what that costs.
 */

import { closeSync, constants, fchmodSync, fstatSync, openSync } from "node:fs";
import { join } from "node:path";
import { type HeldFolder, saidOfHeld } from "./held-folder.ts";

/** A top an arrival made: its owner's whole, and every other account's to enter. */
const TOP = 0o711;

/** What a top that stood gains where it lacks it: entering, for its group and the rest. */
const ENTERING = 0o011;

/** Every bit of a mode that says who may do what, the three set ones with them. */
const MAY = 0o7777;

/**
 * Lays the top of a tree put into the folder held as `into`, which
 * lies at `dir`: that folder, or the tree `tree` in it where the tree
 * is its own top. One this arrival `made` is set whole; one that
 * stood only gains entering. Answers what the tree's line says where
 * it couldn't be.
 */
export function topLaid(
	into: HeldFolder,
	dir: string,
	tree: string | undefined,
	made: boolean,
): string | undefined {
	let file: number | undefined;
	try {
		file =
			tree === undefined
				? openSync(into.at, constants.O_RDONLY | constants.O_DIRECTORY)
				: openSync(
						join(into.at, tree),
						constants.O_RDONLY | constants.O_DIRECTORY | constants.O_NOFOLLOW,
					);
		fchmodSync(file, made ? TOP : (fstatSync(file).mode & MAY) | ENTERING);
		return undefined;
	} catch (error) {
		return `Its top couldn't be laid for another account to enter: ${saidOfHeld(into, dir, error)}. Until it can be entered, the node can't start a session standing in it again after a boot.`;
	} finally {
		if (file !== undefined) closeSync(file);
	}
}
