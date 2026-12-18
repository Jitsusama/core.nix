/**
 * The parked peers here: what the sessions parked on this machine hear,
 * kept from one message landing to the next.
 *
 * A parked peer's process is gone, so every running session judges each
 * message that lands for the parked peers beside it, and wakes one the
 * message gives a turn (parked.ts's `wakeForCarriedIn`). Judged afresh,
 * that is a listing of the markers and a stat of each parked peer's
 * presence for every file that lands, whoever it is for. So what the
 * parked peers hear is kept, and asked after again only once the folder
 * of markers has changed: a park writes a marker into it and a wake
 * takes one out, and either moves the folder's own times, which one
 * stat a landing tells.
 *
 * It is kept wide and never narrow, since a peer left out is a peer
 * never woken: every session a marker names counts, whatever its
 * presence says of it yet, and where one can't be asked after, nothing
 * is kept and every landing is judged in full, as it was. What is kept
 * only says a landing is nobody's here; whether it wakes a peer is
 * still judged afresh.
 */

import { statSync } from "node:fs";
import { dirname } from "node:path";
import {
	isParked,
	parkedPath,
	parkedSessionsRead,
	parkFolder,
} from "../internal/session/park.ts";
import { hears, homeOf } from "./group.ts";
import type { Presences } from "./presence.ts";

/**
 * How long after the folder of markers last changed what was read of
 * it is kept. A disk stamps a change to the nearest few milliseconds,
 * so a marker written just after a read made within those would leave
 * the folder's times as that read saw them: read so soon, it is read
 * again at the next landing instead.
 */
export const SETTLED_AFTER_MS = 2000;

/** What the sessions parked on this machine hear. */
export interface ParkedHere {
	/**
	 * Whether a peer parked here may hear a message that went to one of
	 * `groups`: so wherever that can't be told.
	 */
	mayHear(groups: readonly string[]): boolean;
	/** Ask after the parked peers afresh at the next landing. */
	forget(): void;
}

/**
 * What the sessions parked on this machine hear, by the markers under
 * `folder` and each one's presence, kept until the markers change.
 */
export function parkedHere(
	presences: Pick<Presences, "of">,
	folder: string = parkFolder(),
	clock: () => number = Date.now,
): ParkedHere {
	const markers = dirname(parkedPath("", folder));
	let kept: { readonly filed: string; readonly heard: readonly string[] };
	let keeps = false;

	/** How the folder of markers is filed, and when it last changed. */
	const filedNow = (): { filed: string; changed: number } | undefined => {
		try {
			const found = statSync(markers, { throwIfNoEntry: false });
			if (found === undefined) return { filed: "", changed: 0 };
			const changed = Math.max(found.mtimeMs, found.ctimeMs);
			return { filed: `${found.ino}:${changed}:${found.size}`, changed };
		} catch {
			return undefined;
		}
	};

	/** Every group a parked peer hears, or nothing where one can't be asked after. */
	const read = (): readonly string[] | undefined => {
		const sessions = parkedSessionsRead(folder);
		if (sessions === undefined) return undefined;
		const heard = new Set<string>();
		for (const session of sessions) {
			const one = presences.of(session);
			if (one === undefined) {
				// A marker of another boot parks nobody; one of this boot
				// whose presence isn't read yet hears what can't be told.
				if (isParked(session, folder)) return undefined;
				continue;
			}
			for (const group of one.groups) heard.add(group);
			for (const address of one.addresses) heard.add(homeOf(address));
		}
		return [...heard];
	};

	const heardNow = (): readonly string[] | undefined => {
		const now = filedNow();
		if (now === undefined) return undefined;
		if (keeps && kept.filed === now.filed) return kept.heard;
		const heard = now.filed === "" ? [] : read();
		keeps = heard !== undefined && clock() - now.changed > SETTLED_AFTER_MS;
		if (heard !== undefined) kept = { filed: now.filed, heard };
		return heard;
	};

	return {
		mayHear(groups) {
			const heard = heardNow();
			if (heard === undefined) return true;
			return heard.length > 0 && groups.some((group) => hears(heard, group));
		},
		forget() {
			keeps = false;
		},
	};
}
