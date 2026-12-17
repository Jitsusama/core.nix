/**
 * Resting a conversation the host still holds whose child was given up
 * before it ran there (F167). A start's bounded resume gives a starved
 * child up at its listen or answer time, and a conversation that never
 * parked has no marker naming the host's wake file, so restsParked,
 * which rests only one that parked, declines it and nothing would watch
 * its wake: a message sent to it would wait for a window. This writes
 * the marker a park writes, naming this host's wake file, so a sender
 * finds where to wake it, and then takes it on as restsParked does.
 * One a wake gave up is still watched by the sleeper that woke it, which
 * keeps its refused wake and the calls its park carried: only its
 * marker, which its pi's start may have cleared, is written back.
 *
 * A marker this writes names the boot it is written in, as a park's
 * does (park-marker.ts). A rest writes nothing to a marker known to be
 * this boot's: it watches the wake the marker names, and the marker
 * goes on saying the boot it was made in. So a host rests only on a
 * marker known to be this boot's ({@link restsOn}), and a given-up
 * conversation whose marker's boot is untold has it written again,
 * naming the boot it is rested in: one rested on and then read as
 * another boot's would be a conversation watched by its host and woken
 * by no sender.
 *
 * A marker a fault of the moment keeps from being read, as in a host
 * out of file handles, is unread, and no park that is none: nothing is
 * rested on it and nothing is written over it. Read as no marker, a
 * rest wrote a new one over a park's own, which lost the addresses its
 * pi said and could take another holder's.
 */
import type { RosterEntry } from "../../lib/core/session/roster.ts";
import {
	clearParked,
	clearParkedNaming,
} from "../../lib/internal/session/park.ts";
import {
	type JudgedBy,
	type MarkerSaid,
	markerRead,
	markParked,
	parkedPath,
	parkFolder,
} from "../../lib/internal/session/park-marker.ts";

/** Says a line in the host's log, the first time only. */
const saidOnce = (() => {
	let said = false;
	return (line: string): void => {
		if (said) return;
		said = true;
		process.stderr.write(`${line}\n`);
	};
})();

/** What is said of a marker a fault of the moment kept from being read. */
const UNREAD = "couldn't be read for the moment";

/**
 * Whether a host that starts may rest `sessionId` on its marker in
 * place of resuming it: the marker names `wake`, this host's file for
 * it, and is known to be this boot's, by the boot's token where it
 * names one and by its file's time where it names none. A marker whose
 * boot can't be judged now, as while a Mac's `sysctl` gives no answer,
 * rests nothing: read a moment later as an earlier boot's, it would
 * leave its conversation resting where no sender wakes it, so that
 * start resumes it, as it does every conversation after a boot, and
 * `say` is told why, the host's log once a process unless given. One
 * a fault of the moment keeps from being read through `read` rests
 * nothing either, and `say` is told that.
 */
export function restsOn(
	sessionId: string,
	wake: string,
	folder: string = parkFolder(),
	by?: JudgedBy,
	say: (line: string) => void = saidOnce,
	read: MarkerSaid | undefined = undefined,
): boolean {
	const marker = markerOf(sessionId, folder, by, read);
	if (marker === "unread") {
		say(
			`host: ${sessionId}'s park marker ${UNREAD}, so nothing is rested on it. Said once, though others may follow.`,
		);
		return false;
	}
	if (marker?.marker.wake !== wake) return false;
	if (marker.made === "untold")
		say(
			`host: the boot of ${sessionId}'s park marker can't be judged now, as while this boot's token won't read, so it is resumed rather than rested. Said once, though others may follow.`,
		);
	return marker.made === "this";
}

/**
 * `sessionId`'s marker and the boot it was made in, nothing where no
 * marker reads, or "unread" where a fault of the moment kept its file
 * from being read, which says nothing of whether it is parked.
 */
function markerOf(
	sessionId: string,
	folder: string,
	by: JudgedBy | undefined,
	read: MarkerSaid | undefined,
): ReturnType<typeof markerRead> | "unread" {
	try {
		return markerRead(parkedPath(sessionId, folder), by, read);
	} catch {
		// Only a fault of the moment is thrown (park-marker.ts).
		return "unread";
	}
}

/** Where a given-up conversation is rested, as the engine keeps it. */
export interface GivenUpPlace {
	/** Whether this host runs the conversation now. */
	runs(sessionId: string): boolean;
	/** The wake file this host watches for it. */
	wakeFile(sessionId: string): string;
	/** Whether this host watches its wake already, as a woken one's sleeper does. */
	watches(sessionId: string): boolean;
	/** Take it on resting, as restsParked does once its marker stands. */
	takeOn(entry: RosterEntry): void;
	/** Where park markers are kept; park-workflow's by default. */
	folder?: string;
	/** What tells a marker of an earlier boot: this boot's token and time; the machine's by default. */
	booted?: JudgedBy;
	/** How a marker's file is read; park-marker's own by default. */
	read?: MarkerSaid;
	/** The host process that rests it, named as the parker. */
	readonly pid: number;
}

/**
 * Rest `entry` as parked, answering nothing once it rests: refused,
 * answering why, while this host runs it or a marker from this boot
 * names another holder's wake. Else its marker is written naming this
 * host's wake file and this boot, unless one known to be this boot's
 * names that wake already. A marker from an earlier boot is
 * overwritten, as no holder of that boot still runs. One naming that
 * wake whose boot is untold is written again as it stands, but for
 * its boot: it keeps the addresses its pi said, and names the boot it
 * is rested in, so it can't read later as an earlier boot's. Then it
 * is taken on, unless its wake is watched already, as a woken one's
 * is, which keeps that watch. A take-on that throws removes the marker
 * it wrote, so no sender is sent to a wake nothing watches. Refused
 * too while a fault of the moment keeps its marker from being read:
 * the marker is left as it stands, and the next rest or the host's
 * next start reads it again.
 */
export function restGivenUp(
	entry: RosterEntry,
	place: GivenUpPlace,
): string | undefined {
	const { sessionId } = entry;
	if (place.runs(sessionId)) return "this host runs it now";
	const folder = place.folder ?? parkFolder();
	const wake = place.wakeFile(sessionId);
	const read = markerOf(sessionId, folder, place.booted, place.read);
	if (read === "unread")
		return `its marker ${UNREAD}, so it is left as it stands`;
	const stands = read?.made === "another" ? undefined : read;
	if (stands !== undefined && stands.marker.wake !== wake)
		return `its marker names another holder's wake, ${stands.marker.wake}`;
	const kept = stands?.made === "this";
	if (!kept) {
		const { boot: _untold, ...said } = stands?.marker ?? {
			session: sessionId,
			sessionFile: entry.file,
			cwd: entry.cwd,
			// Its addresses are its own pi's to say, which never ran here.
			addresses: [],
			...(entry.quest ? { quest: entry.quest } : {}),
			parkedAt: new Date().toISOString(),
			pid: place.pid,
			wake,
		};
		const token =
			typeof place.booted === "object" ? place.booted.token : undefined;
		markParked(said, folder, token);
	}
	if (place.watches(sessionId)) return undefined;
	try {
		place.takeOn(entry);
	} catch (error) {
		if (!kept) clearParked(sessionId, folder);
		throw error;
	}
	return undefined;
}

/**
 * Leave `entry`, resting, for the host's next start to resume, as a stop
 * that refused its wake after its child crashed mid-turn asks (F139):
 * the marker from this boot naming this host's wake file is cleared, so
 * that start's restsParked declines it and the start resumes it, as a
 * restart carries other cut-off turns on. Answers why, doing nothing,
 * while this host runs it or the marker names another holder's wake.
 * No marker from this boot leaves nothing to clear.
 */
export function leaveToStart(
	entry: RosterEntry,
	place: Pick<GivenUpPlace, "runs" | "wakeFile" | "folder" | "booted">,
): string | undefined {
	const { sessionId } = entry;
	if (place.runs(sessionId)) return "this host runs it now";
	const folder = place.folder ?? parkFolder();
	// Checked and cleared as one, so another holder's marker written as it
	// is checked stands (F19 on #2423).
	const wake = place.wakeFile(sessionId);
	const other = place.booted
		? clearParkedNaming(sessionId, wake, folder, place.booted)
		: clearParkedNaming(sessionId, wake, folder);
	return other === undefined
		? undefined
		: `its marker names another holder's wake, ${other.wake}`;
}
