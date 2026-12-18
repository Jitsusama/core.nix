/**
 * A cell's own overload put as a need (lib/mesh/strain.ts says why):
 * what is put to this peer by address is counted as it is heard, with
 * the hour before the session started once it is put a quarter of the
 * bar, and once the count passes the bar the hour's messages are read
 * once to judge it against the median cell. A peer that stands overloaded
 * puts one need a day about what it works on, past itself, by the
 * road mesh_send's `need` takes (need.ts): to a cell that works on
 * some of it, found from this peer's own ties, or to a cell started
 * beside it where no other cell does and this peer may start one. The
 * cell it reached may turn it away, and it then goes on as any need
 * of this peer's does (need-sent-on.ts), while this peer is still put
 * as much: once its overload has passed the need goes no further
 * ({@link overloadPassed}).
 *
 * Putting it takes no turn of the model and tells the session
 * nothing: the need is its harness's, in its name, in fixed words.
 * While a stop of the person's stands, none is put. Each move is kept
 * as a line of the mesh folder's record of strains, which is what a
 * measure counts, and the line that says a need is being put is kept
 * before anything is asked or sent: a need nothing could keep is not
 * put, and one whose outcome was never kept is not put again.
 */

import { homeOf, NEED } from "../../../lib/mesh/group.ts";
import { type Message, senderIdentity } from "../../../lib/mesh/message.ts";
import { isUnread } from "../../../lib/mesh/message-file.ts";
import { needPutOmni } from "../../../lib/mesh/need-onward.ts";
import { needId, wordsOf } from "../../../lib/mesh/need-route.ts";
import { keptNeedStarts } from "../../../lib/mesh/need-start.ts";
import {
	easedFrom,
	HEARD_WINDOW_MS,
	HOUR_READ_FROM,
	isPutToCell,
	keepStrain,
	needPutInLog,
	notOffered,
	OVERLOADED_FROM,
	overloadedKey,
	overloadSaid,
	putToEach,
	type Sender,
	STOPPED,
	type Stood,
	type StrainLine,
	standsIn,
	standsOverloaded,
	strainsKept,
	strainTime,
	strainWhy,
	type Weighed,
	weighed,
} from "../../../lib/mesh/strain.ts";
import { readEachOff, stampedAt } from "../../../lib/mesh/transport.ts";
import { type Local, peers } from "./local.ts";
import { needRead } from "./need.ts";
import type { NeedStarted } from "./need-start.ts";

/**
 * How long after one judging the next may come: the hour's messages
 * are read whole to judge, and a count that hovers at the bar must not
 * read them at every message heard.
 */
export const JUDGED_AGAIN_MS = 5 * 60_000;

/**
 * How long after a judging the next comes while a peer stands and no
 * need is owed: all that is left to read is whether it eased, and the
 * hour's messages are not read every five minutes for that.
 */
const RESTED_AGAIN_MS = 30 * 60_000;

/** The tries in a day that may put no need before the strain is left. */
const MOST_TRIES = 3;

/** A day, in milliseconds. */
const DAY_MS = 24 * 60 * 60_000;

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
	/**
	 * The session's own log, which goes with it to another machine as
	 * the record of strains does not: read for a need put within the
	 * day, and told each one put.
	 */
	readonly log?: {
		readonly entries: () => readonly unknown[];
		readonly keep: (put: { need: string; at: string }) => void;
	};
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
	// When each message put to this peer was stamped, by its id, within
	// the window.
	const stamps = new Map<string, number>();
	const count = (message: Message): void => {
		stamps.set(message.id, Date.parse(message.at));
	};
	const began = now();
	// Whether the hour before this session started has been counted. A
	// new harness is laid several times an hour and each lay starts the
	// session again, so a count that began at nothing each time would
	// never reach the bar for the very cells put the most.
	let seeded = false;
	// When the next judging may come.
	let next = Number.NEGATIVE_INFINITY;
	let judging = false;
	// Whether the record says this peer stands, once it has been read.
	let stands: boolean | undefined;
	const weigh = (at: Local): void => {
		const moment = now();
		for (const [id, stamp] of stamps) {
			const within =
				stamp > moment - HEARD_WINDOW_MS && stamp <= moment + AHEAD_MS;
			if (!within) stamps.delete(id);
		}
		if (judging || moment < next) return;
		// A session an hour old has heard its whole hour itself.
		if (moment - began >= HEARD_WINDOW_MS) seeded = true;
		if (!seeded && stamps.size >= HOUR_READ_FROM) {
			judging = true;
			void hourRead(at, moment)
				.then((messages) => {
					const own = at.peer.addresses;
					for (const one of messages) if (isPutToCell(one, own)) count(one);
					seeded = true;
				})
				.catch(() => {
					// Uncounted, and read again no sooner than a judging would be.
					next = moment + JUDGED_AGAIN_MS;
				})
				.finally(() => {
					judging = false;
					if (seeded) weigh(at);
				});
			return;
		}
		// The record is read before the first judging, so a peer that stood
		// before it started again is judged for easing whatever its count.
		const due =
			stands === undefined || stands || stamps.size >= OVERLOADED_FROM;
		if (!due) return;
		judging = true;
		let again = false;
		void judge(at, where, moment, stamps.size)
			.then((came) => {
				stands = came.stands;
				// A look at the record alone read no message, and the count may
				// have passed the bar while it was read: weighed again at once.
				if (!came.read) again = true;
				else {
					const rests = came.stands && !came.owed;
					next = moment + (rests ? RESTED_AGAIN_MS : JUDGED_AGAIN_MS);
				}
			})
			.catch(() => {
				// Unjudged, and what failed may fail again: a record or an hour
				// that can't be read is not read at every message heard.
				next = moment + JUDGED_AGAIN_MS;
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
		for (const message of heard) if (isPutToCell(message, own)) count(message);
		weigh(at);
	};
}

/** What a judging came to. */
interface Judged {
	/** Whether this peer stands overloaded by its record now. */
	readonly stands: boolean;
	/** Whether the hour's messages were read for it. */
	readonly read: boolean;
	/** Whether a need is still owed for it, so it is judged again soon. */
	readonly owed: boolean;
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
	// Read under every address this peer answers to: it may have signed
	// with another of them when it stood, and is the same cell still.
	const keys = at.peer.addresses.map(overloadedKey);
	const kept = standsIn(await strainsKept(where.dir, now), keys, now);
	if (kept.since === undefined && counted < OVERLOADED_FROM) {
		return { stands: false, read: false, owed: false };
	}
	const { weight, each } = await heardInTheHour(at, now);
	const { heard, spread, asks, median, by, cells, most } = weight;
	const line: Keep = async (moved, more) => {
		await keepStrain(where.dir, now, {
			at: strainTime(now),
			strain: key,
			moved,
			...more,
		});
		// Kept where the session goes too, once its need is with a cell.
		if (moved === "needed" && more?.need !== undefined) {
			where.log?.keep({ need: more.need, at: strainTime(now) });
		}
	};
	// One need a day, by this machine's record and by the session's own
	// log, which says one it put while it ran on another machine.
	const elsewhere = needPutInLog(where.log?.entries() ?? [], now);
	const owed =
		!kept.needed && elsewhere === undefined && (kept.tried ?? 0) < MOST_TRIES;
	const session = at.peer.session;
	const strain = {
		cell,
		heard,
		median,
		by,
		asks,
		each,
		session,
		most,
	};
	if (kept.since !== undefined && kept.said !== undefined) {
		if (easedFrom(spread)) {
			const seconds = Math.max(0, Math.round((now - kept.since) / 1000));
			await line("eased", { heard, spread, stood: seconds, why: "fell" });
			return { stands: false, read: true, owed: false };
		}
		// Said again on each later UTC day it still stands, so every day's
		// file names what stood in it and the line never ages out of reach.
		if (kept.said < now - (now % DAY_MS)) {
			const since = strainTime(kept.since);
			await line("stands", { heard, spread, asks, median, by, cells, since });
		}
		// A need on a later day, or after a try that put none, is owed
		// only while both bars are met again: between easing and the bar
		// the cell still stands, and its need's words would not be true.
		if (!owed || !standsOverloaded(weight)) {
			return { stands: true, read: true, owed };
		}
		const put = await putNeed(at, where, strain, now, kept, line);
		return { stands: true, read: true, owed: !put };
	}
	if (!standsOverloaded(weight)) {
		return { stands: false, read: true, owed: false };
	}
	await line("stands", { heard, spread, asks, median, by, cells });
	if (!owed) return { stands: true, read: true, owed };
	const put = await putNeed(at, where, strain, now, kept, line);
	return { stands: true, read: true, owed: !put };
}

/**
 * What this peer was put by address in the hour before `now`, where
 * `need` is one its own overload put and that overload has passed, as
 * an easing reads it; nothing where the need is no strain's or the
 * peer is still put as much. Asked as the cell a need reached turns
 * it away: on 16 December 2026 a need two cells had turned away
 * started a cell two hours and twenty-three minutes after it was put,
 * forty minutes after the last of what it named, and that cell found
 * nothing to take up. The line that says it went no further is kept
 * as held, since no cell was asked and it is no try.
 */
export async function overloadPassed(
	at: Local,
	dir: string,
	need: string,
	now: number,
): Promise<number | undefined> {
	const keys = at.peer.addresses.map(overloadedKey);
	const own = (await strainsKept(dir, now)).some(
		(line) =>
			line.moved === "putting" &&
			line.need === need &&
			keys.includes(line.strain),
	);
	if (!own) return undefined;
	const { heard, spread } = (await heardInTheHour(at, now)).weight;
	if (!easedFrom(spread)) return undefined;
	await keepStrain(dir, now, {
		at: strainTime(now),
		strain: overloadedKey(at.peer.signature),
		moved: "unneeded",
		need,
		held: true,
		why: `the cell it reached turned it away after this cell's overload had passed (the last hour's count by address: ${heard}), so it went no further`,
	});
	return heard;
}

/** Why asking a cell for a need started none, in a few words. */
function notStartedWhy(
	came: Exclude<NeedStarted, { went: "started" }>,
): string {
	switch (came.went) {
		case "may-have":
			return `one may have: ${came.reason}`;
		case "begun":
			return "one was asked for these words within the hour";
		case "held":
			return `the starts of this ${came.by === "asker" ? "cell" : "machine"} have reached their number`;
		case "unstarted":
			return came.reason;
	}
}

/** Keeps a line of this peer's strain at the judging's moment. */
type Keep = (
	moved: StrainLine["moved"],
	more: Partial<StrainLine>,
) => Promise<void>;

/**
 * What this peer was put by address in the hour before `now`, each
 * message once whichever of its addresses it names, and what the
 * median of the other live cells was put (`weighed`).
 */
async function heardInTheHour(
	at: Local,
	now: number,
): Promise<{ weight: Weighed; each: ReadonlyMap<string, number> }> {
	const messages = await hourRead(at, now);
	const live = new Set(
		(await peers(at)).present.flatMap((one) => one.addresses),
	);
	return {
		weight: weighed(messages, at.peer.addresses, (address) =>
			live.has(address),
		),
		each: putToEach(messages),
	};
}

/**
 * The messages of the hour before `now` that the mesh still holds at
 * its top. Throws where more of them than {@link MOST_UNREAD_SHARE}
 * could not be read now, so nothing is judged by a partial count.
 */
async function hourRead(at: Local, now: number): Promise<Message[]> {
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
	return messages;
}

/**
 * Puts the need of `strain`, this peer's own overload, keeping the
 * line that says one is being put before anything is asked or sent,
 * then the line that says what became of it: the cell it was sent to,
 * the lane started for it, or why none was put. Answers whether it
 * was put. What holds a need back before the network is asked (a
 * stop, no presence, no work said) is kept once as held and is no
 * try: the need is still owed when what held it is gone. A cell found
 * that is offered no load (`notOffered`) is sent nothing: its need is
 * as one no cell holds, and a cell is asked for beside it where this
 * peer may start one.
 */
async function putNeed(
	at: Local,
	where: StrainAt,
	strain: {
		cell: string;
		heard: number;
		median: number;
		by: number;
		asks: number;
		each: ReadonlyMap<string, number>;
		session: string;
		most: readonly Sender[];
	},
	now: number,
	kept: Stood,
	line: Keep,
): Promise<boolean> {
	const hold = async (why: string): Promise<boolean> => {
		if (kept.held !== why) await line("unneeded", { why, held: true });
		return false;
	};
	if (where.stopStands()) return hold(STOPPED);
	const asker = at.peer.addresses[0];
	const presence = at.presences.of(at.peer.session);
	if (asker === undefined || presence === undefined) {
		return hold("this peer has no presence to ask from");
	}
	// What the node lists a cell by, its hypha's title and the subjects
	// it declares, and what the cell says it is for: a title is given
	// once and a cell's work moves on from it, so a need by the title
	// alone went to cells of work its asker had left. A session on no
	// hypha says only where it runs, and a path's words would route a
	// need, or start a cell, by a folder.
	const about = [
		presence.questInfo?.title ?? "",
		presence.mission?.purpose ?? "",
		...(presence.subjects ?? []),
	]
		.join(" ")
		.trim();
	if (about === "") return hold("this cell says no work to route a need by");
	const need = needId(asker, now);
	// Kept first, and nothing goes where it can't be: the bound of one
	// need a day is this line, so a need is never sent that no line
	// counts, and a cell is never started twice for one that was lost.
	await line("putting", { need });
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
			await line("needed", { need, started: `${held}@${machine}` });
			return true;
		}
		const why = read.refused.content.map((one) => one.text).join(" ");
		await line("unneeded", { need, why: strainWhy(why) });
		return false;
	}
	// The routing waited on the node, and a stop may have been laid
	// meanwhile: it holds what is about to go, as it would have before.
	if (where.stopStands()) {
		await line("unneeded", { need, why: STOPPED, held: true });
		return false;
	}
	const thin = notOffered({
		cell: read.to,
		by: read.need?.by ?? [],
		heard: strain.each.get(read.to) ?? 0,
	});
	if (thin !== undefined) {
		const came = await at.startForNeed?.({
			need,
			asker,
			words: wordsOf(about),
			about,
			text,
			intent: "finding",
			at: now,
			...(read.atRest === undefined ? {} : { atRest: read.atRest }),
		});
		if (came?.went === "started") {
			await line("needed", { need, started: `${came.held}@${came.machine}` });
			return true;
		}
		const none =
			came === undefined
				? "no cell can be started for it here"
				: `no cell was started for it (${notStartedWhy(came)})`;
		await line("unneeded", { need, why: strainWhy(`${thin}, and ${none}`) });
		return false;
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
	await line("needed", { need, took: read.to });
	return true;
}
