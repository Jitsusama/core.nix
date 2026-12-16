/**
 * What a session has waiting on its person for its quest, carried
 * with it.
 *
 * `mesh_wait` keeps each item in a file of its machine's state, one
 * file a quest (../../mesh/waiting.ts), and a session's presence says
 * those it owns, which is how a launcher on another machine lists
 * them. A carry places the same session on another machine, where
 * that file isn't: its start there owned nothing and its presence
 * said none, so what it had raised stood only on the machine it left,
 * under a session ended there, where his doing it reached nobody. So
 * its done file names the items it owns, and arriving keeps each in
 * this machine's file for the quest, as the session's own, before its
 * log is placed.
 *
 * A done file names each as a presence says a to-do
 * (../../mesh/presence-to-dos.ts), and arriving reads each as a
 * presence is read: a bounded count of items, every word on one line
 * of bounded length with its credentials out of sight. So no check's
 * command and no path of a file an item waits on is in a done file at
 * all: a fenced command can write one, and the desktop's daemon runs
 * an item's check as the person. A signal is kept only with the
 * machine its item names, since a boot or a switch is judged by the
 * machine named. An item known done or ready in a way that isn't
 * kept arrives as the person's to say, and its session, told before
 * it leaves ({@link checksStaying}), says it again where it lands.
 *
 * The copy on the machine left is not taken away by the carry: one
 * that fails after its done file is written leaves the session there
 * with what it raised. That machine's sweep takes the copy away once
 * it hears the session say the item from another machine
 * (../../../extensions/mesh-workflow/peer/waits-swept.ts).
 */

import type { Look } from "../../mesh/looks/looks.ts";
import type { SaidToDo } from "../../mesh/presence-to-dos.ts";
import { type KeptWant, standingWants } from "../session/kept-wants.ts";
import { keepArrivedWants } from "./arrived-wants.ts";
import {
	type ArrivingLooks,
	keepArrivedLooks,
	type LookingHandover,
	looksAlong,
} from "./looks-along.ts";

/** A done file as it may name what its session has waiting. */
export interface StandingHandover extends LookingHandover {
	readonly waiting?: unknown;
}

/** Where an arrival's waiting items are kept, as arriving has it. */
export interface ArrivingWaiting extends ArrivingLooks {
	/** The folder of every quest's file; this machine's by default. */
	readonly waitingInto?: string;
	/** Where this machine keeps its quests, whose lock a write takes. */
	readonly questsAt?: string;
}

/**
 * What `session` has waiting on its person for `quest`, for its carry
 * to name; nothing yet.
 */
export function waitingAlong(
	_session: string,
	_quest: string | undefined,
	_from?: string,
): readonly SaidToDo[] | undefined {
	return undefined;
}

/**
 * What to tell a session before it leaves of the items in `along`
 * that arrive as the person's to say; nothing yet.
 */
export function checksStaying(
	_along: readonly SaidToDo[] | undefined,
): string | undefined {
	return undefined;
}

/** Keeps the items `handover` names as its session's own; none yet. */
export function keepArrivedWaiting(
	_handover: StandingHandover,
	_arriving: ArrivingWaiting,
	_now?: Date,
): void {
	// Nothing is kept yet.
}

/** Where what a session has standing is read, each given in tests. */
export interface StandsFrom {
	/** Where its kept wants are read; this machine's state by default. */
	readonly wantsFrom?: string;
	/** Its machine's looks folder; this machine's own by default. */
	readonly looksFrom?: string;
	/** Its machine's folder of what waits; this machine's by default. */
	readonly waitingFrom?: string;
}

/**
 * What a session has standing for its person here, as its carry is
 * given it: its done file names each, so the machine it lands on
 * keeps each as its own. One left out, as where none stands or
 * nothing is known of it, leaves where it lands as it was.
 */
export interface StandingCarried {
	/**
	 * What the session waits on its person for, as its kept file holds
	 * it (../session/kept-wants.ts), none where none stands.
	 */
	readonly wants?: readonly KeptWant[] | undefined;
	/** The looks it has standing on its person's list (looks-along.ts). */
	readonly looks?: readonly Look[] | undefined;
	/** What it has waiting on its person for its quest. */
	readonly waiting?: readonly SaidToDo[] | undefined;
}

/** What `session` has standing for its person, for its carry to name. */
export function standsAlong(
	session: string,
	quest: string | undefined,
	from: StandsFrom,
): StandingCarried {
	return {
		wants: standingWants(session, from.wantsFrom),
		looks: looksAlong(session, from.looksFrom),
		waiting: waitingAlong(session, quest, from.waitingFrom),
	};
}

/** What a done file says of `carrying`, each only where it is given. */
export function standingSaid(carrying: StandingCarried): StandingCarried {
	const { wants, looks, waiting } = carrying;
	return {
		...(wants === undefined ? {} : { wants }),
		...(looks === undefined ? {} : { looks }),
		...(waiting === undefined ? {} : { waiting }),
	};
}

/**
 * Keeps what `handover` says its session has standing for its person
 * on this machine: what it waits on, its looks and its waiting items,
 * each as its own keeping says. Its caller has held the done file to
 * the session asked to arrive.
 */
export function keepArrivedStanding(
	handover: StandingHandover,
	arriving: ArrivingWaiting & { readonly wantsInto?: string },
): void {
	keepArrivedWants(handover, arriving.wantsInto, arriving.wantsLeft);
	keepArrivedLooks(handover, arriving);
	keepArrivedWaiting(handover, arriving);
}
