/**
 * The presence a carry's landing says for a session it parks with no
 * pi started: the one the session last said, as its log keeps it
 * (lib/mesh/worker-presences.ts's `mesh-presence-kept`), made this
 * machine's.
 *
 * A session's presence is its own word, and no pi runs here to say
 * one, so the landing says the last one the session said, to this
 * machine's node, which judges it as it judges a pi's and builds
 * nothing from a done file. It is read from the log as it was placed
 * here: the newest entry that keeps one, only where no start marked it
 * taken since, it names this session, and it was kept on the machine
 * the session came from. A log that keeps none so says none, and the
 * session lands awake, where its own pi says its presence.
 *
 * So a session lands parked one move at a time: a landing writes no
 * entry of its own into the log, which is the session's to write, and
 * the newest it keeps is then of the machine before. Moved again
 * before a pi of its own ran here, it lands awake on the next.
 *
 * What it says of the machine it left would be false here, so that is
 * left out ({@link LEFT_BEHIND}): who ran it and where it showed, its
 * carry, what its process held, and that it ended. It says it is
 * parked, at this moment, in the folder it landed in. Its node lays
 * its wake, owner and machine itself. The fence it said stands as it
 * said it, never looser. A pause it was under is said as one it
 * parked with, so no question wakes it here that wouldn't have there.
 * Everything else is the session's own and
 * travels as said: its addresses, groups and stops, what it works on
 * and waits on its person for.
 *
 * The entry is looked for from the log's end, where a session leaves
 * it as its runtime ends, and no further back than
 * {@link KEPT_WITHIN}: a log can be hundreds of megabytes, and a
 * landing is counted in seconds.
 */

import { closeSync, fstatSync, openSync, readSync } from "node:fs";
import { presenceFrom } from "../../mesh/presence.ts";
import { PRESENCE_KEPT } from "../../mesh/worker-presences.ts";
import { isRecord } from "../record.ts";

/** How far back from a log's end its kept presence is looked for, in bytes. */
export const KEPT_WITHIN = 16 * 1024 * 1024;

/** How much of a log is read at a time, from its end. */
const CHUNK = 256 * 1024;

/**
 * What a presence says of the machine and the process it was said on,
 * which the landing leaves out: its node says the first four itself.
 */
const LEFT_BEHIND = new Set([
	"owner",
	"machine",
	"wake",
	"boot",
	"unreachableSince",
	"heldAs",
	"startedByAs",
	"relayedFrom",
	"ended",
	"hosted",
	"terminal",
	"workspace",
	"screen",
	"ownWindow",
	"moving",
	"moveOff",
	"carry",
	"carryLeaves",
	"carryFailedSteps",
	"refusesCarry",
	"refusesRooms",
	"load",
	"code",
	"leases",
	"waits",
]);

/** A presence as it is said to a node: its fields by name. */
export type SaidPresence = Readonly<Record<string, unknown>>;

/**
 * The newest line among the last {@link KEPT_WITHIN} bytes of the file
 * at `log` that `holds` says is the one looked for, read from the end;
 * nothing where none is, or the file can't be read.
 */
function newestLine(
	log: string,
	holds: (line: string) => boolean,
): string | undefined {
	let fd: number;
	try {
		fd = openSync(log, "r");
	} catch {
		// No log to open keeps nothing.
		return undefined;
	}
	try {
		const size = fstatSync(fd).size;
		const least = Math.max(0, size - KEPT_WITHIN);
		let end = size;
		// The start of a line whose rest was read, kept for its earlier part.
		let after = Buffer.alloc(0);
		while (end > least) {
			const start = Math.max(least, end - CHUNK);
			const read = Buffer.alloc(end - start);
			readSync(fd, read, 0, read.length, start);
			const held = Buffer.concat([read, after]);
			// A line is whole only from the first line's end on, but at the
			// file's own start: what lies before may be a line's later part.
			const first = start === 0 ? 0 : held.indexOf(0x0a) + 1;
			if (first > 0 || start === 0) {
				const lines = held.subarray(first).toString("utf8").split("\n");
				for (let at = lines.length - 1; at >= 0; at -= 1) {
					const line = lines[at] ?? "";
					if (holds(line)) return line;
				}
				after = held.subarray(0, first);
			} else {
				after = held;
			}
			end = start;
		}
		return undefined;
	} catch {
		// A log that went or can't be read keeps nothing.
		return undefined;
	} finally {
		closeSync(fd);
	}
}

/** `line` as a log's entry that keeps a presence or marks one taken, or nothing. */
function keptEntry(line: string): Record<string, unknown> | undefined {
	if (!line.includes(PRESENCE_KEPT)) return undefined;
	let entry: unknown;
	try {
		entry = JSON.parse(line);
	} catch {
		// A line cut short is no entry.
		return undefined;
	}
	return isRecord(entry) &&
		entry.type === "custom" &&
		entry.customType === PRESENCE_KEPT
		? entry
		: undefined;
}

/**
 * The presence the log at `log` keeps as `session`'s last, kept on the
 * machine `from`; nothing where its newest such entry keeps none, as
 * one a start marked taken, names another session or was kept on
 * another machine, or where the log holds no such entry near its end.
 */
export function keptPresenceIn(
	log: string,
	session: string,
	from: string,
): SaidPresence | undefined {
	const line = newestLine(log, (one) => keptEntry(one) !== undefined);
	const data = line === undefined ? undefined : keptEntry(line)?.data;
	if (!isRecord(data) || data.machine !== from) return undefined;
	const kept = presenceFrom(data.presence);
	return kept?.session === session ? { ...kept } : undefined;
}

/**
 * `kept`, a session's last presence, as its landing says it here:
 * parked, said at `now`, in the folder `cwd`, with nothing of the
 * machine it left ({@link LEFT_BEHIND}), and paused as it parked where
 * it was paused, by its state or as it parked there.
 */
export function presenceLanded(
	kept: SaidPresence,
	at: { readonly cwd: string; readonly now: number },
): SaidPresence {
	const own = Object.entries(kept).filter(([name]) => !LEFT_BEHIND.has(name));
	return {
		...Object.fromEntries(own),
		state: "parked",
		// A pause said as its state would go with the state.
		...(kept.state === "paused" || kept.paused === true
			? { paused: true }
			: {}),
		busy: false,
		cwd: at.cwd,
		at: new Date(at.now).toISOString(),
	};
}
