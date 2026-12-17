/**
 * When an item's ask was first raised, where a session says again an
 * item another session raised.
 *
 * An item said again under its own name keeps the time it was first
 * raised (../wait.ts). One said under a new name, by another session or
 * under another hypha, bore the time of the saying: an ask of the
 * person's first raised weeks before stood as raised that day, and
 * the first asking lived only in its words. Every reader of how long
 * an item has waited reads `raisedAt`, so that is what keeps it: the
 * session names the item it says again, and the new item takes that
 * one's time. Only a new one does: the person's word on an item at
 * their side, done or put off, holds while its time is the one they
 * answered, so an item that stands keeps the time it bore and only
 * what it says again is kept beside it (../wait.ts). Its age then
 * reads later than its ask's first raising until it is settled and
 * raised anew.
 *
 * The time is the named item's own where it waits on a file of this
 * machine, and a time the session says is then refused where it is
 * earlier: a session can't make an ask older than its record. Where
 * the named item waits on no file here, as one raised on another
 * machine or since taken away, the time is the session's word, held
 * only to being a time not yet to come, and said back as that. A
 * time is one written whole, with its zone: a bare number reads as
 * a year, decades back. And a file that is there and can't be read
 * is not one that holds no such item: the session's word would then
 * stand for a time the file holds.
 */

import { Type } from "@sinclair/typebox";
import { isHyphaId } from "../../../lib/internal/quest/creation/id.ts";
import { oneLine } from "../../../lib/mesh/one-line.ts";
import { waitingKnown } from "../../../lib/mesh/waiting.ts";
import { zonedTimeOf } from "../../../lib/mesh/zoned-time.ts";

/** What mesh_wait is given of the item one says again. */
export interface SaidAgain {
	/** The item it says again: its id, or its hypha's id, a colon and its id. */
	readonly saysAgain?: string;
	/** When that item was first raised, where it waits on no file here. */
	readonly firstRaisedAt?: string;
}

/** The two as mesh_wait declares them. */
export const SAID_AGAIN = {
	saysAgain: Type.Optional(
		Type.String({
			description:
				"The item this one says again, where another session raised its ask first: that item's id, or its hypha's id, a colon and its id. This one, where it is new, then waits since that one was first raised; one that stands already keeps its time",
		}),
	),
	firstRaisedAt: Type.Optional(
		Type.String({
			description:
				"When the item saysAgain names was first raised, as an ISO time: only where it waits on no file of this machine, and never earlier than its own",
		}),
	),
};

/** The first raising an item keeps, or why nothing is kept. */
type FirstRaising =
	| {
			/** When the ask was first raised, as an ISO time. */
			readonly at: string;
			/** The item first raised, by its hypha's id, a colon and its id. */
			readonly of: string;
			/** What the session is told of it. */
			readonly said: string;
	  }
	| { readonly refused: string };

/**
 * The first raising the item `id` of `quest` keeps as `asked` says
 * it, read against the files in `folder` at `now`; nothing where it
 * says again no other item.
 */
export function firstRaising(
	asked: SaidAgain,
	id: string,
	quest: string,
	folder: string,
	now: Date,
): FirstRaising | undefined {
	const named = asked.saysAgain?.trim();
	// A time left empty is one not given.
	const claim = asked.firstRaisedAt?.trim() || undefined;
	if (!named) {
		return claim
			? {
					refused:
						"Nothing was kept: firstRaisedAt is the time of the item this one says again, so name that item with saysAgain: its id, or its hypha's id, a colon and its id.",
				}
			: undefined;
	}
	const colon = named.indexOf(":");
	const of = colon < 0 ? quest : named.slice(0, colon);
	const its = colon < 0 ? named : named.slice(colon + 1);
	// A hypha's id names the file its items are read from.
	if (!isHyphaId(of) || its === "" || (of === quest && its === id)) {
		return {
			refused: `Nothing was kept: saysAgain names another item, by its id or by its hypha's id, a colon and its id, not ${oneLine(named)}.`,
		};
	}
	const key = `${of}:${its}`;
	const whole = claim === undefined ? undefined : zonedTimeOf(claim);
	const time = whole === undefined ? undefined : Date.parse(whole);
	if (claim !== undefined && !(time !== undefined && time <= now.getTime())) {
		return {
			refused: `Nothing was kept: firstRaisedAt is a time that has come, such as 2026-10-31T09:00:00-04:00, not ${oneLine(claim ?? "")}.`,
		};
	}
	const held = waitingKnown(folder, of);
	if (held === undefined) {
		return {
			refused: `Nothing was kept: this machine's file of what ${of} has waiting can't be read now, so the time ${key} was first raised isn't known. Say it again.`,
		};
	}
	const own = held.find((one) => one.id === its)?.raisedAt;
	if (own === undefined || Number.isNaN(Date.parse(own))) {
		if (time === undefined) {
			return {
				refused: `Nothing was kept: no item ${key} waits on this machine, so say when it was first raised with firstRaisedAt.`,
			};
		}
		const at = new Date(time).toISOString();
		return {
			at,
			of: key,
			said: `It waits since ${at}, when ${key} was first raised, as this session says: no item of that name waits on this machine to hold it to.`,
		};
	}
	if (time !== undefined && time < Date.parse(own)) {
		return {
			refused: `Nothing was kept: ${key} was first raised at ${own}, and firstRaisedAt says an earlier time, ${oneLine(claim ?? "")}. Leave firstRaisedAt out and its own time is kept.`,
		};
	}
	return {
		at: own,
		of: key,
		said: `It waits since ${own}, when ${key} was first raised.`,
	};
}
