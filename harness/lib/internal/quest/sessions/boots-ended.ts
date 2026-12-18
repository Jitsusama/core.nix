/**
 * Which sessions the ends of boots took away, and which of them
 * restore still offers back.
 *
 * A session a boot's end took is offered until it runs again, the
 * person lets it go or its hypha does, whatever boots come between.
 * Until 18 December 2026 only the last boot's were offered, worked
 * out afresh from the records at each reading: a second boot before
 * all were back turned the offer to the short boot between, and what
 * the first had taken was named and never offered again. So what is
 * read of each boot's end is kept ({@link BootsEnded}, in a file
 * `boots-kept.ts` reads and writes), and a boot stays in it for as
 * long as a record still names a session it took.
 *
 * Pure, as the registry is: it shapes what is kept and answers
 * questions of it.
 */

import {
	newestClosedFirst,
	restorable,
	type SessionRecord,
	wasLost,
} from "./session-registry.ts";

/**
 * How long before the last sighting of a boot a session may have been
 * seen last and still count as running when that boot ended. A signal
 * stamps the moment shutdown reached the session; a power-off leaves
 * only the last heartbeat, up to a minute earlier; and a shutdown that
 * stops its services one by one takes a few minutes more.
 */
export const SHUTDOWN_SPREAD_MS = 5 * 60_000;

/** What is kept of one boot that ended. */
export interface BootEnded {
	/**
	 * The latest moment any session of it was seen, as an ISO time.
	 * None where every record of it was running again before it was
	 * first read.
	 */
	readonly end?: string;
	/** The boot that read it as the last before itself. */
	readonly seenFrom?: string;
	/** Set once the person put its offer off: none of it is offered again. */
	readonly letGo?: true;
}

/** The boots whose ends may still hold an offer, by token. */
export interface BootsEnded {
	readonly boots: Readonly<Record<string, BootEnded>>;
	/** The sessions the person forgot, by id: none is offered again. */
	readonly forgotten: readonly string[];
}

/** Nothing kept of any boot. */
export const NO_BOOTS: BootsEnded = { boots: {}, forgotten: [] };

/**
 * What the person said of the offer where it is shown to them: the
 * boot whose offer they put off, and the sessions they forgot.
 */
export interface PersonsWord {
	readonly putOff?: string;
	readonly forgotten?: readonly string[];
}

/** What a reading of the boots is told beside the records. */
export interface BootsSaid {
	/**
	 * The boot this boot already named as the last, where nothing kept
	 * says: the restore file's own, from before boots were kept.
	 */
	readonly named?: string;
	readonly word?: PersonsWord;
}

/** When `boot` ended, in milliseconds, or NaN where nothing says. */
const endOf = (boot: BootEnded | undefined): number =>
	Date.parse(boot?.end ?? "");

/** Whether a record is of a session something took or that slept. */
const takenOrAsleep = (record: SessionRecord): boolean =>
	wasLost(record) ||
	(record.closedAt !== undefined && record.endReason === "parked");

/**
 * The latest moment each boot other than `thisBoot` was seen, by what
 * the records say now: where each session of it closed, and where one
 * since brought back had closed in it.
 */
function endsRead(
	records: readonly SessionRecord[],
	thisBoot: string,
): Map<string, number> {
	const ends = new Map<string, number>();
	const seen = (token: string | undefined, at: string | undefined) => {
		const when = Date.parse(at ?? "");
		if (token === undefined || token === thisBoot || Number.isNaN(when)) return;
		if (when > (ends.get(token) ?? Number.NEGATIVE_INFINITY)) {
			ends.set(token, when);
		}
	};
	for (const record of records) {
		seen(record.process?.bootToken, record.closedAt);
		for (const ending of record.endings ?? []) {
			seen(ending.boot, ending.closedAt);
		}
	}
	return ends;
}

/** `boot` with its end no earlier than `seen`. */
function endingBy(boot: BootEnded, seen: number | undefined): BootEnded {
	const known = endOf(boot);
	if (seen === undefined || seen <= known) return boot;
	return { ...boot, end: new Date(seen).toISOString() };
}

/**
 * What is kept of the boots once `records` are read from `thisBoot`.
 *
 * The last boot before this one is the one already read as that from
 * this boot, else the one `said` names, else the newest other boot a
 * closed record names; it is kept from then on, so once every session
 * it took runs again the offer empties rather than turning to an older
 * boot's. A boot's end only moves later: a session run again takes
 * this boot's token and its old close goes with it, so read afresh a
 * boot would seem to end at a crash hours before, and that crash
 * would be offered. A boot other than the last goes once no record
 * names a session it took.
 *
 * A boot the person put off, where it is no longer the one shown, is
 * let go for good, and each that ended no later with it: what shows
 * the offer keeps one boot put off, the one it showed, and the list it
 * showed held every boot's. While it is still the boot shown it is left
 * to whoever shows it, who hides it and may show it again. A session
 * the person forgot stays forgotten while a record still names it as
 * taken.
 *
 * Without this boot's token nothing can be told apart, and what is
 * kept stays as it is.
 */
export function bootsSeen(
	known: BootsEnded,
	records: readonly SessionRecord[],
	thisBoot: string | undefined,
	said: BootsSaid = {},
): BootsEnded {
	if (thisBoot === undefined) return known;
	const ends = endsRead(records, thisBoot);
	const last =
		Object.keys(known.boots).find(
			(token) => known.boots[token]?.seenFrom === thisBoot,
		) ??
		(said.named !== thisBoot ? said.named : undefined) ??
		[...ends].sort(([, a], [, b]) => b - a)[0]?.[0];
	const taken = records.filter(takenOrAsleep);
	const named = new Set(taken.map((record) => record.process?.bootToken));
	const boots: Record<string, BootEnded> = {};
	for (const [token, boot] of Object.entries(known.boots)) {
		if (token === thisBoot) continue;
		if (token !== last && !named.has(token)) continue;
		boots[token] = endingBy(boot, ends.get(token));
	}
	if (last !== undefined && boots[last] === undefined) {
		boots[last] = endingBy({ seenFrom: thisBoot }, ends.get(last));
	}
	const putOff = said.word?.putOff;
	if (putOff !== undefined && putOff !== last && boots[putOff] !== undefined) {
		const until = endOf(boots[putOff]);
		for (const [token, boot] of Object.entries(boots)) {
			if (token === last) continue;
			if (token === putOff || endOf(boot) <= until) {
				boots[token] = { ...boot, letGo: true };
			}
		}
	}
	const standing = new Set(
		taken
			.filter((record) => boots[record.process?.bootToken ?? ""] !== undefined)
			.map((record) => record.sessionId),
	);
	const forgotten = [
		...new Set([...known.forgotten, ...(said.word?.forgotten ?? [])]),
	]
		.filter((id) => standing.has(id))
		.sort();
	return { boots, forgotten };
}

/**
 * Whether restore still offers `record`'s session back, by what is
 * `kept` of the boots, seen from `thisBoot`: a boot's end took it, or
 * it slept through one, and it has not run since, nor has the person
 * let it or its boot go. A session counts as taken by a boot's end
 * when it last ran in that boot, ended `died` or `signalled` rather
 * than by a quit or a swap, and was seen within
 * {@link SHUTDOWN_SPREAD_MS} of that end; one parked in it counts
 * whenever it parked, since it was asleep rather than gone. Its hypha
 * is not asked here.
 */
export function offeredBack(
	record: SessionRecord,
	thisBoot: string | undefined,
	kept: BootsEnded,
): boolean {
	const token = record.process?.bootToken;
	if (thisBoot === undefined || token === undefined || token === thisBoot) {
		return false;
	}
	const boot = kept.boots[token];
	if (boot === undefined || boot.letGo) return false;
	if (!record.closedAt || kept.forgotten.includes(record.sessionId)) {
		return false;
	}
	if (record.endReason === "parked") return true;
	return (
		wasLost(record) &&
		endOf(boot) - Date.parse(record.closedAt) <= SHUTDOWN_SPREAD_MS
	);
}

/** What restore offers after a boot, and what it only mentions. */
export interface LastBootSessions {
	/** The boot that ended last, when one can be told apart from this one. */
	readonly boot?: string;
	/** Sessions running when a boot ended, most recently seen first. */
	readonly offered: SessionRecord[];
	/** Every other lost session, kept to be named, never offered. */
	readonly older: SessionRecord[];
	/**
	 * Sessions parked in a boot that ended and never started again,
	 * most recently parked first: asleep when it ended, however long
	 * before.
	 */
	readonly parked: SessionRecord[];
}

/** The boot `kept` says ended last before `thisBoot`. */
function lastOf(kept: BootsEnded, thisBoot: string): string | undefined {
	const tokens = Object.keys(kept.boots);
	return (
		tokens.find((token) => kept.boots[token]?.seenFrom === thisBoot) ??
		tokens
			.filter((token) => !Number.isNaN(endOf(kept.boots[token])))
			.sort((a, b) => endOf(kept.boots[b]) - endOf(kept.boots[a]))[0]
	);
}

/**
 * The sessions the ends of boots took that restore still offers: those
 * running when a boot ended, the ones a power-off took away, and those
 * asleep then, and nothing lost before ({@link offeredBack}).
 *
 * Told from the records and what is `kept` of the boots, so it reads
 * the same on any platform; a boot's token alone, as `kept`, is the
 * boot this boot already named as the last, and nothing kept. On 9
 * November a reboot's Reopen Them All left out all eight parked
 * sessions, whose records said they had quit hours before: a parked
 * session counts apart, as `parked`. Without this boot's token nothing
 * can be told apart, and nothing is offered: restore's whole trouble
 * was offering what should not come back.
 *
 * Given `live`, a hypha that is sealed lets go a session an earlier
 * boot lost: it is named among the older, never offered. What the last
 * boot's end took is offered whatever its hypha, as it was running
 * when the machine stopped.
 */
export function lastBootSessions(
	records: readonly SessionRecord[],
	thisBoot: string | undefined,
	kept?: string | BootsEnded,
	live: (questId: string) => boolean = () => true,
): LastBootSessions {
	const lost = restorable(records);
	if (thisBoot === undefined) return { offered: [], older: lost, parked: [] };
	const boots =
		typeof kept === "object"
			? bootsSeen(kept, records, thisBoot)
			: bootsSeen(NO_BOOTS, records, thisBoot, {
					...(kept === undefined ? {} : { named: kept }),
				});
	const boot = lastOf(boots, thisBoot);
	if (boot === undefined) return { offered: [], older: lost, parked: [] };
	const back = (record: SessionRecord) =>
		offeredBack(record, thisBoot, boots) &&
		(record.process?.bootToken === boot ||
			record.quest === undefined ||
			live(record.quest));
	return {
		boot,
		offered: lost.filter(back),
		older: lost.filter((record) => !back(record)),
		parked: records
			.filter(
				(record) =>
					record.endReason === "parked" && offeredBack(record, thisBoot, boots),
			)
			.sort(newestClosedFirst),
	};
}
