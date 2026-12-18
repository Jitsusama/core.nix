/**
 * Taking back the steer an arrival gave of a scratch still on its
 * way, once the session is told what a later reading made of it.
 *
 * An arrival waits for no part of a scratch and a minute for its
 * archive, and tells the session what it came on without through
 * its steer inbox (scratch-told.ts). That steer is read when the
 * session's pi next takes its inbox, which is after its first run
 * has begun: and as that run begins the pi lays what has landed and
 * tells the run so (scratch-late.ts). So a session whose part landed
 * a tenth of a second after it arrived read that its scratch was
 * laid, and seconds later that it wasn't and files may be missing
 * (18 December, on both legs of a move and back). The steer was true
 * as it was written, and nothing it says still stands once a later
 * reading is told: what that reading laid, what the session lacks
 * still and what its packing left on the machine it came from are
 * all in the telling.
 *
 * So the pi that tells a late reading takes that steer out of the
 * inbox first, where it still waits there. It is told from every
 * other steer by what only it holds: the machine's pi-carry wrote
 * it, it opens as that steer does and names the command that lays
 * this session's scratch later ({@link awaitsLaying}), and it was
 * written before the reading told of. A steer that says no time is
 * left, since it can't be known to be the older.
 *
 * The reading's time is a record's word in the scratch, which a
 * fenced command can write, and so a command can have this steer
 * taken back unread. The session is then still told of its scratch
 * by the telling this goes with, which says its record is such a
 * file; and no other steer goes, whatever a record says.
 *
 * It reads off the pi's thread, which under a host is every
 * conversation's, and no steer past {@link MOST_OF_A_STEER}: one the
 * arrival writes is far shorter.
 *
 * What it doesn't do: reach a steer the inbox's reader has claimed
 * already, which the session then reads as before; or take back a
 * steer for a reading nothing tells the session of, or for a time
 * that isn't written as a late reading's is.
 */

import { readdir, readFile, rm, stat } from "node:fs/promises";
import { join } from "node:path";
import { sessionAddress } from "../../mesh/address.ts";
import { inboxOf, readyOf } from "../../mesh/steer.ts";
import { FROM_MACHINE } from "../../mesh/steer-who.ts";
import { PI_CARRY } from "./ordered.ts";
import { awaitsLaying } from "./scratch-told.ts";

/** The most of a steer that is read to tell whether it is the arrival's. */
const MOST_OF_A_STEER = 2 ** 20;

/** Whether `raw` is the arrival's steer of `session`'s scratch still on its way, written before `told`. */
function awaitedBefore(raw: string, session: string, told: number): boolean {
	let steer: unknown;
	try {
		steer = JSON.parse(raw);
	} catch {
		// No steer at all: its reader sets it aside.
		return false;
	}
	if (typeof steer !== "object" || steer === null) return false;
	const { text, from, by, at } = steer as Record<string, unknown>;
	if (from !== FROM_MACHINE || by !== PI_CARRY) return false;
	if (typeof text !== "string" || !awaitsLaying(text, session)) return false;
	return typeof at === "string" && Date.parse(at) < told;
}

/**
 * The moment `said` names, where it is written as a late reading's
 * time is (scratch-late.ts), to the millisecond and in no other
 * shape: a telling that an archive was kept says a time after a
 * word, which is no reading's.
 */
function readingAt(said: string): number | undefined {
	const at = Date.parse(said);
	if (Number.isNaN(at) || new Date(at).toISOString() !== said) return undefined;
	return at;
}

/**
 * Takes out of `session`'s steer inbox under `root` each steer its
 * arrival gave of a scratch still on its way before `told`, the time
 * of the later reading the session is told of now, as the note above
 * says them; answers their names. Nothing where the inbox can't be
 * listed or `told` is no such time, and a steer that can't be read,
 * or is gone by the time it is looked at, is passed by.
 */
export async function awaitedSteersBack(
	root: string,
	session: string,
	told: string,
): Promise<string[]> {
	const before = readingAt(told);
	if (before === undefined) return [];
	const inbox = inboxOf(root, sessionAddress(session));
	let names: string[];
	try {
		names = readyOf(await readdir(inbox));
	} catch {
		// No inbox yet, or none that lists: nothing waits there to take back.
		return [];
	}
	const back: string[] = [];
	for (const name of names) {
		const path = join(inbox, name);
		try {
			if ((await stat(path)).size > MOST_OF_A_STEER) continue;
			const raw = await readFile(path, "utf8");
			if (!awaitedBefore(raw, session, before)) continue;
			await rm(path);
			back.push(name);
		} catch {
			// Claimed by its reader meanwhile, or no file: it stays as it is.
		}
	}
	return back;
}
