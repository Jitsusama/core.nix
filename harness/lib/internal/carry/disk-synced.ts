/**
 * Asks a machine to put on the one disk a folder lies on everything
 * written to that disk so far, and answers once it has.
 *
 * A scratch in parts is laid from the only copy of what each part
 * holds (scratch-parts-laid.ts), so what a part laid must be on the
 * disk before the part goes. Flushing each file as it is laid makes
 * the disk commit once a file: a laying of 200,000 files and 5 GiB
 * was measured on 18 December to spend about 290 seconds in those
 * flushes alone. One sync of the disk after a part commits the same
 * bytes once.
 *
 * It is the system's `sync -f`, which Linux alone gives: node has no
 * call for it, and elsewhere `sync` takes no folder and answers
 * before the disk holds anything. Where it can't be asked, the
 * answer says why and nothing is synced, and a laying flushes each
 * file as it did. It has no clock: what it waits on is the disk
 * writing what the laying wrote, which a flush a file waits on too.
 *
 * It goes by the folder's path, so a link put where the folder stood
 * since the laying looked syncs another disk. That costs a laying
 * its sureness only where the power then fails, and whoever can put
 * that link can take the laid files away outright.
 */

import { execFileSync } from "node:child_process";
import { errnoOf } from "../files/errno.ts";
import { messageOf } from "./message.ts";

/** Runs a command to its end, throwing where it can't or it fails. */
type Runs = (command: string, words: readonly string[]) => unknown;

/** What is said of a system whose `sync` takes no one disk. */
const NOT_HERE = "this system syncs no one disk by itself";

/** The system's own way: nothing handed it, and nothing it says kept. */
const ran: Runs = (command, words) =>
	execFileSync(command, [...words], { stdio: "ignore" });

/**
 * Syncs the disk `folder` lies on whole; answers why it couldn't be,
 * or nothing once that disk holds everything written to it.
 */
export function diskSynced(
	folder: string,
	platform: NodeJS.Platform = process.platform,
	run: Runs = ran,
): string | undefined {
	if (platform !== "linux") return NOT_HERE;
	try {
		run("sync", ["-f", "--", folder]);
		return undefined;
	} catch (error) {
		return errnoOf(error) ?? messageOf(error);
	}
}
