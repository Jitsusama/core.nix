/**
 * Asks a machine to put on the one disk a folder lies on everything
 * written to that disk so far, and answers once it has.
 *
 * A scratch in parts is laid from the only copy of what each part
 * holds (scratch-parts-laid.ts), so what a part laid must be on the
 * disk before the part goes. Flushing each file as it is laid makes
 * the disk commit once a file: a part of 20,000 files and 137 MiB
 * laid on an ext4 disk took 22 to 25 seconds that way and 1.5
 * seconds with one sync after it, measured four times each. One
 * sync of the disk after a part commits the same bytes once.
 *
 * It is the system's `sync -f`, which Linux alone gives: node has no
 * call for it, and elsewhere `sync` takes no folder and answers
 * before the disk holds anything. So no way is answered off Linux,
 * and a sync that isn't there or fails answers false; a laying then
 * flushes each file as it did (scratch-parts-laid.ts). Why it failed
 * is kept nowhere: nothing a laying says has a place for it, and the
 * flush a file that follows says its own failure. It has no clock:
 * what it waits on is the disk writing what the laying wrote, which
 * a flush a file waits on too.
 *
 * What it is sure of is less than a flush a file in four places. It
 * syncs the one filesystem the folder lies on, so a file laid under
 * another mounted inside the scratch isn't covered. It is as sure as
 * that filesystem's own sync: one a program serves (FUSE) may answer
 * before its disk holds anything, and a kernel before 5.8 answers
 * clean after a write that failed. It waits on everything written to
 * that disk by anyone, which wasn't measured beside heavy writing.
 * And it goes by the folder's path, so a link put where the folder
 * stood since the laying looked syncs another disk. Each costs a
 * laying its sureness only where the power then fails, and whoever
 * can mount there or put that link can take the laid files away
 * outright.
 */

import { execFileSync } from "node:child_process";

/** Syncs the disk `folder` lies on; whether it holds all written to it. */
export type Synced = (folder: string) => boolean;

/** Runs a command to its end, throwing where it can't or it fails. */
type Runs = (command: string, words: readonly string[]) => unknown;

/**
 * The system's own way: nothing handed it, and nothing it says kept.
 * `sync` is found by the path this program runs under, as its git and
 * tar are.
 */
const ran: Runs = (command, words) =>
	execFileSync(command, [...words], { stdio: "ignore" });

/**
 * How this machine syncs one disk whole, or nothing where its system
 * has no way to.
 */
export function diskSynced(
	platform: NodeJS.Platform = process.platform,
	run: Runs = ran,
): Synced | undefined {
	if (platform !== "linux") return undefined;
	return (folder) => {
		try {
			run("sync", ["-f", "--", folder]);
			return true;
		} catch {
			return false;
		}
	};
}
