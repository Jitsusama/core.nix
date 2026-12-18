/**
 * Where a session's refusal of an ordered carry is written for its
 * node to read: its quest's handover for this machine, beside the done
 * file a carry that went would have left there.
 */

import { readFile } from "node:fs/promises";
import { handoverOf } from "../../../lib/internal/carry/handover.ts";
import { writeRefused } from "../../../lib/internal/carry/ordered.ts";
import { thisMachineOff } from "../../../lib/internal/machine/machine.ts";
import { questLoadedIn } from "../../../lib/internal/quest/sessions/loaded.ts";
import { questWorkspacesRoot } from "../../../lib/internal/quest/workspace/workspace-root.ts";
import { machineRecordUnread } from "../../../lib/mesh/steer-who.ts";

/**
 * Writes `session`'s refusal into its quest's handover for this
 * machine, beside the done file, where mycelium looks whoever chose the
 * carry: the folder is named as the done file's is, by this machine's
 * name, never by a `node@` name, so no carry's refusal lands in another
 * machine's folder. Throws when no quest is loaded, since then there is no
 * handover to write it in. It is stamped `at`, as its carry's steer was
 * put, so one written late, after its carry was given up on, reads as
 * older than any carry that began since; it is asked for, never
 * defaulted, so no caller can leave it out. The machine's name is read
 * off the thread, and while its record is there but can't be read it
 * throws, writing nothing: its node reads its folder by that record's
 * name, which the hostname may not be, and a stalled read must not
 * hold the session.
 */
export async function refuseInHandover(
	session: string,
	why: string,
	at: Date,
): Promise<void> {
	const quest = await questLoadedIn(session);
	if (quest === undefined) {
		throw new Error(
			"this session extends no hypha, so its refusal has no handover to go in",
		);
	}
	let here: string;
	try {
		here = await thisMachineOff((path) => readFile(path, "utf8"));
	} catch (error) {
		// Said as the record and its file, never a bare code the person
		// can't place.
		throw new Error(machineRecordUnread(error));
	}
	writeRefused(handoverOf(questWorkspacesRoot(), quest, here), {
		session,
		why,
		at,
	});
}
