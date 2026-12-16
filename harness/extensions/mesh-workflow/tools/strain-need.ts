/**
 * A cell's own overload put as a need (lib/mesh/strain.ts says why):
 * what is put to this peer by address is counted as it is heard, and
 * once the count passes the bar the hour's messages are read once to
 * judge it against the median cell. A peer that newly stands
 * overloaded puts one need a UTC day about what it works on, past
 * itself, by the road mesh_send's `need` takes (need.ts): to a cell
 * that works on some of it, found from this peer's own ties, or to a
 * cell started beside it where no other cell does and this peer may
 * start one. The cell it reached may turn it away, and it then goes
 * on as any need of this peer's does (need-sent-on.ts).
 *
 * Nothing here takes a turn of the model or is told to the session:
 * the need is its harness's, in its name, in fixed words. While a
 * stop of the person's stands, none is put. Each move is kept as a
 * line of the mesh folder's record of strains, which is what a
 * measure counts.
 */

import { homeOf, NEED } from "../../../lib/mesh/group.ts";
import {
	isPutTo,
	type Message,
	senderIdentity,
} from "../../../lib/mesh/message.ts";
import { isUnread } from "../../../lib/mesh/message-file.ts";
import { needPutOmni } from "../../../lib/mesh/need-onward.ts";
import { needId } from "../../../lib/mesh/need-route.ts";
import { keptNeedStarts } from "../../../lib/mesh/need-start.ts";
import {
	easedFrom,
	HEARD_WINDOW_MS,
	heardBy,
	keepStrain,
	medianHeard,
	OVERLOADED_FROM,
	overloadedKey,
	overloadSaid,
	type StrainLine,
	standsIn,
	standsOverloaded,
	strainsKept,
	strainTime,
	strainWhy,
} from "../../../lib/mesh/strain.ts";
import { readEachOff, stampedAt } from "../../../lib/mesh/transport.ts";
import type { Local } from "./local.ts";
import { needRead } from "./need.ts";

/**
 * How long after one judging the next may come: the hour's messages
 * are read whole to judge, and a count that hovers at the bar must not
 * read them at every message heard.
 */
export const JUDGED_AGAIN_MS = 5 * 60_000;

/** The tries after a strain stood that may put no need before it is left. */
const MOST_TRIES = 3;

/** How far ahead of this machine's clock a message's stamp may be and count. */
const AHEAD_MS = 5 * 60_000;

/**
 * The share of the hour's messages that may go unread and the rest
 * still be judged by: past it the count is partial, and a partial
 * count would ease a cell that still stands.
 */
const MOST_UNREAD_SHARE = 0.05;

/** Where a peer's strain is kept, and what holds a need back. */
export interface StrainAt {
	/** The mesh folder, whose `strain/` keeps each move. */
	readonly dir: string;
	/** Whether a stop of the person's stands, or the stops can't be read. */
	readonly stopStands: () => boolean;
	readonly now?: () => number;
}

/**
 * A hearer of this peer's messages that counts what is put to it by
 * address and, past the bar, judges and puts its strain. It answers at
 * once and never throws: the judging runs behind it, one at a time.
 */
export function strainHearer(
	local: () => Local | undefined,
	where: StrainAt,
): (heard: readonly Message[]) => void {
	const now = where.now ?? Date.now;
	// When each message put to this peer was stamped, within the window.
	let stamps: number[] = [];
	let judged = Number.NEGATIVE_INFINITY;
	let judging = false;
	// Whether the record says this peer stands, once it has been read.
	let stands: boolean | undefined;
	const weigh = (at: Local): void => {
		const moment = now();
		stamps = stamps.filter(
			(stamp) => stamp > moment - HEARD_WINDOW_MS && stamp <= moment + AHEAD_MS,
		);
		// The record is read before the first judging, so a peer that stood
		// before it started again is judged for easing though its count
		// here begins at nothing.
		const due =
			stands === undefined || stands || stamps.length >= OVERLOADED_FROM;
		if (!due || judging || moment - judged < JUDGED_AGAIN_MS) return;
		judging = true;
		let again = false;
		void judge(at, where, moment, stamps.length)
			.then((came) => {
				stands = came.stands;
				// A look at the record alone read no message, and the count may
				// have passed the bar while it was read: weighed again at once.
				if (came.read) judged = moment;
				else again = true;
			})
			.catch(() => {
				// Unjudged now: judged again at the next message heard.
			})
			.finally(() => {
				judging = false;
				if (again) weigh(at);
			});
	};
	return (heard) => {
		const at = local();
		if (!at) return;
		const own = at.peer.addresses;
		for (const message of heard) {
			if (!isPutTo(message, own) || own.includes(message.from)) continue;
			stamps.push(Date.parse(message.at));
		}
		weigh(at);
	};
}

/** What a judging came to. */
interface Judged {
	/** Whether this peer stands overloaded by its record now. */
	readonly stands: boolean;
	/** Whether the hour's messages were read for it. */
	readonly read: boolean;
}

/**
 * Judges this peer's strain at `now`: reads its record, and where it
 * stands, or `counted` here is at the bar, reads the hour's messages
 * and keeps what moved, putting its need where one is owed.
 */
async function judge(
	at: Local,
	where: StrainAt,
	now: number,
	counted: number,
): Promise<Judged> {
	const cell = at.peer.signature;
	const key = overloadedKey(cell);
	const kept = standsIn(await strainsKept(where.dir, now), key, now);
	if (kept.since === undefined && counted < OVERLOADED_FROM) {
		return { stands: false, read: false };
	}
	const { heard, median } = await heardInTheHour(at, now);
	const line = (
		moved: StrainLine["moved"],
		more: Partial<StrainLine>,
	): Promise<void> =>
		keepStrain(where.dir, now, {
			at: strainTime(now),
			strain: key,
			moved,
			...more,
		});
	if (kept.since !== undefined) {
		if (easedFrom(heard)) {
			const seconds = Math.max(0, Math.round((now - kept.since) / 1000));
			await line("eased", { heard, stood: seconds, why: "fell" });
			return { stands: false, read: true };
		}
		if (!kept.neededToday && (kept.tried ?? 0) < MOST_TRIES) {
			await line(...(await put(at, where, { cell, heard, median }, now)));
		}
		return { stands: true, read: true };
	}
	if (!standsOverloaded(heard, median)) return { stands: false, read: true };
	await line("stands", { heard, median });
	if (!kept.neededToday) {
		await line(...(await put(at, where, { cell, heard, median }, now)));
	}
	return { stands: true, read: true };
}

/**
 * What this peer was put by address in the hour before `now`, each
 * message once whichever of its addresses it names, and what the
 * median of the other cells was put, read from the messages the mesh
 * still holds at its top. Throws where more of them than
 * {@link MOST_UNREAD_SHARE} could not be read now, so nothing is
 * judged by a partial count.
 */
async function heardInTheHour(
	at: Local,
	now: number,
): Promise<{ heard: number; median: number }> {
	const ids = (await at.transport.listIds()).filter((id) => {
		const stamp = stampedAt(id);
		return (
			stamp !== undefined &&
			stamp > now - HEARD_WINDOW_MS &&
			stamp <= now + AHEAD_MS
		);
	});
	const read = await readEachOff(
		{ readOff: (id: string) => at.transport.readOffNow(id) },
		ids,
	);
	const messages = read.filter(
		(one): one is Message => one !== undefined && !isUnread(one),
	);
	const unread = read.filter((one) => one !== undefined && isUnread(one));
	if (unread.length > read.length * MOST_UNREAD_SHARE) {
		throw new Error(
			`${unread.length} of the hour's ${read.length} messages could not be read now`,
		);
	}
	const own = at.peer.addresses;
	const heard = messages.filter(
		(one) => isPutTo(one, own) && !own.includes(one.from),
	).length;
	const by = heardBy(messages);
	for (const address of own) by.delete(address);
	return { heard, median: medianHeard(by) };
}

/** A line of the record, as {@link judge} keeps it. */
type Kept = [StrainLine["moved"], Partial<StrainLine>];

/**
 * Puts the need of `strain`, this peer's own overload, and answers the
 * line that says what became of it: the cell it was sent to, the lane
 * started for it, or why none was put.
 */
async function put(
	at: Local,
	where: StrainAt,
	strain: { cell: string; heard: number; median: number },
	now: number,
): Promise<Kept> {
	if (where.stopStands()) {
		return ["unneeded", { why: "a stop of the person's stands" }];
	}
	const asker = at.peer.addresses[0];
	const presence = at.presences.of(at.peer.session);
	if (asker === undefined || presence === undefined) {
		return ["unneeded", { why: "this peer has no presence to ask from" }];
	}
	// What the node lists a cell by: its quest's title and the subjects
	// it declares, or where it runs when it is on no quest.
	const about = [
		presence.questInfo?.title ?? presence.worksOn,
		...(presence.subjects ?? []),
	].join(" ");
	const need = needId(asker, now);
	const text = overloadSaid(strain);
	const read = await needRead(
		at,
		{ to: NEED, intent: "finding", text, about },
		now,
		{ need, passed: [asker] },
	);
	if ("refused" in read) {
		// A cell started for it is kept where every start is, by its need.
		const begun = (await keptNeedStarts(where.dir, now))
			.filter((one) => one.need === need)
			.at(-1);
		if (begun?.started !== undefined) {
			const { held, machine } = begun.started;
			return ["needed", { need, started: `${held}@${machine}` }];
		}
		const why = read.refused.content.map((one) => one.text).join(" ");
		return ["unneeded", { need, why: strainWhy(why) }];
	}
	const sent = at.transport.send({
		from: at.peer.signature,
		to: [homeOf(read.to)],
		intent: "finding",
		text,
		...senderIdentity(),
		...(read.need ? { omni: needPutOmni(read.need) } : {}),
	});
	at.sent(sent);
	return ["needed", { need, took: read.to }];
}
