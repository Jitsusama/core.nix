/**
 * What a session has waiting on its person, carried with it.
 *
 * `mesh_wait` keeps each item in a file of its machine's state, one
 * file a quest (../../mesh/waiting.ts), and a session's presence says
 * those it owns, which is how a launcher on another machine lists
 * them. A carry places the same session on another machine, where
 * that file isn't: its start there owned nothing and its presence
 * said none, so what it had raised stood only on the machine it left,
 * under a session ended there, where his doing it reached nobody. So
 * its done file names the items it owns, and arriving keeps each in
 * this machine's file for the item's hypha, as the session's own,
 * before its log is placed.
 *
 * It names those of every hypha, not the loaded one's alone: a
 * session that put a hypha down, or took up another, still owns what
 * it raised, and one left behind stood under a session ended there.
 * And it names each of them, to {@link WAITING_ALONG}, not the
 * sixteen a presence says: what is past that is told the session
 * before it leaves ({@link waitingStays}).
 *
 * A done file names each as a presence says a to-do
 * (../../mesh/presence-to-dos.ts), and arriving reads each as a
 * presence is read: a bounded count of items, every word on one line
 * of bounded length with its credentials out of sight. So no check's
 * command and no path of a file an item waits on is in a done file at
 * all: a fenced command can write one, and the desktop's daemon runs
 * an item's check as the person. A signal is kept only with the
 * machine its item names: a desk that hears the item said from
 * another machine judges a boot or a switch only where it is the
 * machine named. An item known done or ready in a way that isn't
 * kept arrives as the person's to say. A running session is told so
 * before it leaves ({@link checksStaying}) and says it again where it
 * lands; one carried at rest is told nothing, and its item stays the
 * person's to say.
 *
 * An item that stands where it lands under the same name is left as
 * it stands where another running session holds it, or where it was
 * said as late: the copy there may hold a check a done file doesn't.
 * An item's hypha names the file it is kept in, by its last six
 * letters alone, so one whose hypha reads as no hypha's id is passed
 * over, as is one whose file here stands under another hypha's id:
 * written, it would turn that hypha's whole file into the named
 * one's. Under a hypha other than the one arrived for, which the
 * done file's place doesn't vouch for, nothing that stands as
 * another session's is written over, ended or not; and a done file
 * that is of another hypha than the folder it came in keeps none.
 *
 * An item of the hypha arrived for reads as an ended session's until
 * the session's start here says it runs. One of another hypha is
 * written as a running session's: the start marks only the hypha it
 * loads, so an ended mark there would stand while the session ran,
 * and a session on that hypha would take the item for its own within
 * a minute. Where the session never starts, the sweep here marks it
 * ended once it has gone unheard ten minutes from the arrival.
 *
 * The copy on the machine left is not taken away by the carry: one
 * that fails after its done file is written leaves the session there
 * with what it raised. That machine's sweep takes the copy away once
 * its own records say the session was carried from it and it hears
 * the item said from another machine, or sets aside one of the hypha
 * the carry was for once the carry's done file names it and the
 * session is heard from another machine since (waiting-went.ts,
 * ../../../extensions/mesh-workflow/peer/waits-swept.ts). The copy
 * of an item of another hypha stays there as it stood.
 */

import { existsSync } from "node:fs";
import { join } from "node:path";
import { sessionAddress } from "../../mesh/address.ts";
import type { Look } from "../../mesh/looks/looks.ts";
import {
	type SaidToDo,
	toDosSaid,
	toDosToSay,
} from "../../mesh/presence-to-dos.ts";
import {
	addWaiting,
	everyWaiting,
	type Knowing,
	standsUnder,
	type WaitingItem,
	waitingFolder,
	waitingOf,
} from "../../mesh/waiting.ts";
import { thisMachine } from "../machine/machine.ts";
import { questsDir } from "../paths.ts";
import { isHyphaId } from "../quest/creation/id.ts";
import { withQuestLock } from "../quest/io.ts";
import { type KeptWant, standingWants } from "../session/kept-wants.ts";
import { keepArrivedWants } from "./arrived-wants.ts";
import {
	type ArrivingLooks,
	keepArrivedLooks,
	looksAlong,
	questArrivedFor,
} from "./looks-along.ts";
import { messageOf } from "./message.ts";
import { type ParkedCarried, parkedSaid } from "./parked-along.ts";
import {
	keepArrivedProposed,
	type ProposedCarried,
	type ProposingHandover,
	proposedAlong,
} from "./proposed-along.ts";

/** A done file as it may name what its session has waiting. */
export interface StandingHandover extends ProposingHandover {
	readonly waiting?: unknown;
}

/** Where an arrival's waiting items are kept, as arriving has it. */
export interface ArrivingWaiting extends ArrivingLooks {
	/** The folder of every quest's file; this machine's by default. */
	readonly waitingInto?: string;
	/** Where this machine keeps its quests, whose lock a write takes. */
	readonly questsAt?: string;
	/** The machine arrived on, as the line told names it; this one. */
	readonly machine?: string;
}

/** How an item is known that a done file doesn't keep, as it is said. */
const UNKEPT = ["check", "signal:file"];

/**
 * The most items a done file names and an arrival keeps: more than a
 * session raises, and a bound on what a done file, which a fenced
 * command can write, costs the machine that reads it.
 */
export const WAITING_ALONG = 128;

/**
 * The items in `from` that `session` owns, under whichever hypha it
 * raised each, those of `quest`, the one it has loaded, first, so
 * that among items as ready the loaded hypha's are named first. Each
 * is of the hypha whose file holds it. One a sweep put off for want
 * of a session is ready, which it is again once its session runs.
 */
function ownedIn(
	session: string,
	quest: string | undefined,
	from: string,
): WaitingItem[] {
	const owned = everyWaiting(from).flatMap((file) =>
		file.items
			.filter((one) => one.owner?.session === session)
			.map((one) => ({
				...one,
				quest: file.quest,
				...(one.wasReady ? { ready: true } : {}),
			})),
	);
	return [
		...owned.filter((one) => one.quest === quest),
		...owned.filter((one) => one.quest !== quest),
	];
}

/**
 * What `session` has waiting on its person in `from`, for its carry
 * to name as its presence says each: the ones it owns under every
 * hypha, {@link WAITING_ALONG} at most, those ready before the rest
 * and then those of `quest` first, as a presence orders what it
 * says; nothing where it owns none, so its done file says nothing
 * of them.
 */
export function waitingAlong(
	session: string,
	quest: string | undefined,
	from: string = waitingFolder(),
): readonly SaidToDo[] | undefined {
	const said = toDosToSay(ownedIn(session, quest, from), WAITING_ALONG);
	return said.length > 0 ? said : undefined;
}

/** Whether `how`, as a to-do says it, is kept where `toDo` arrives. */
const keptHow = (how: string | undefined, toDo: SaidToDo): boolean =>
	how === undefined ||
	how === "person" ||
	(!UNKEPT.includes(how) && toDo.machine !== undefined);

/** Whether `toDo` arrives known done, and ready, as it was said. */
const keptWhole = (toDo: SaidToDo): boolean =>
	keptHow(toDo.done, toDo) && keptHow(toDo.readyBy, toDo);

/**
 * What to tell a session before it leaves of the items in `along`
 * that arrive as the person's to say, or nothing where each arrives
 * known as it was. One of another hypha than `quest`, the one the
 * session has loaded, is named with its hypha: mesh_wait keeps an
 * item under the loaded hypha, so said again under another it would
 * be a second ask.
 */
export function checksStaying(
	along: readonly SaidToDo[] | undefined,
	quest?: string,
): string | undefined {
	const staying = (along ?? []).filter((toDo) => !keptWhole(toDo));
	if (staying.length === 0) return undefined;
	const names = staying.map((toDo) =>
		toDo.quest === quest || quest === undefined
			? toDo.id
			: `${toDo.quest}:${toDo.id}`,
	);
	const others = names.some((name) => name.includes(":"));
	return `What this session has waiting on its person goes with it, but how ${staying.length === 1 ? "one item is" : `${staying.length} items are`} known done or ready does not: a check's command, the path of a file and a signal that names no machine stay on this machine, so each arrives as the person's to say. Once this session runs where it lands, say each again with mesh_wait, with how it is known there${others ? ", one named with its hypha only once this session has taken that hypha up" : ""}: ${names.join(", ")}.`;
}

/**
 * What to tell `session` before it leaves of what it has waiting on
 * its person in `from`: how each item that arrives as the person's
 * to say is known ({@link checksStaying}), and how many go with no
 * carry at all, past the most one names or out of shape; nothing
 * where each goes known as it was.
 */
export function waitingStays(
	session: string,
	quest: string | undefined,
	from: string = waitingFolder(),
): string | undefined {
	const owned = ownedIn(session, quest, from);
	const along = toDosToSay(owned, WAITING_ALONG);
	const past = owned.length - along.length;
	const told = [
		checksStaying(along, quest),
		past > 0
			? `Of the ${owned.length} items this session has waiting on its person, ${past} ${past === 1 ? "goes" : "go"} with no carry, which names ${WAITING_ALONG} at most and none that reads as no to-do: ${past === 1 ? "it stays" : "they stay"} on this machine under a session ended here. Settle what is done with mesh_wait before leaving, or say each again where this session lands.`
			: undefined,
	].filter((one) => one !== undefined);
	return told.length > 0 ? told.join(" ") : undefined;
}

/** `how` as an item's file keeps it, the person's where it isn't kept. */
function knowing(how: string | undefined, toDo: SaidToDo): Knowing {
	return how !== undefined && how !== "person" && keptHow(how, toDo)
		? { signal: how.slice("signal:".length) }
		: { by: "person" };
}

/**
 * `toDo` as an item of `quest` that `session`, not yet started, owns,
 * said here at `now`: the time this machine's sweep holds what another
 * machine says of its session against. It reads as an ended session's
 * where `ended`, as under the hypha the session loads as it starts.
 */
function arrivedItem(
	toDo: SaidToDo,
	quest: string,
	session: string,
	now: Date,
	ended: boolean,
): WaitingItem {
	const { when, at, deadline, machine, steps, raisedAt } = toDo;
	return {
		id: toDo.id,
		title: toDo.title,
		why: toDo.why ?? "",
		minutes: toDo.minutes,
		...(when === undefined ? {} : { when }),
		window: null,
		quest,
		ready: toDo.ready,
		doneWhen: knowing(toDo.done, toDo),
		...(toDo.ready || toDo.readyBy === undefined
			? {}
			: { readyWhen: knowing(toDo.readyBy, toDo) }),
		...(at === undefined ? {} : { at }),
		...(deadline === undefined ? {} : { deadline }),
		...(machine === undefined ? {} : { where: { machine } }),
		...(steps === undefined ? {} : { steps }),
		// Ended until its start here says it runs (../../mesh/waiting.ts).
		owner: {
			session,
			address: sessionAddress(session),
			...(ended ? { state: "ended" as const } : {}),
		},
		...(raisedAt === undefined ? {} : { raisedAt }),
		...(toDo.said > 0 ? { said: toDo.said } : {}),
		checkedAt: now.toISOString(),
	};
}

/**
 * Whether `stands`, the item here under the name of `toDo`, which
 * arrives as `session`'s, is left as it stands: another running
 * session's, or one said as late, whose copy here may hold what a
 * done file doesn't. Under a hypha that isn't `arrivedFor`, the one
 * the done file's place vouches for, whatever isn't this session's
 * is left, though its session ended.
 */
const leftStanding = (
	stands: WaitingItem | undefined,
	toDo: SaidToDo,
	session: string,
	arrivedFor: boolean,
): boolean =>
	(stands !== undefined &&
		(arrivedFor
			? stands.owner !== undefined &&
				stands.owner.session !== session &&
				stands.owner.state !== "ended"
			: stands.owner?.session !== session)) ||
	(stands !== undefined && (stands.said ?? 0) >= toDo.said);

/** What an arrival kept of the items its done file names, counted. */
interface Keeping {
	readonly named: number;
	readonly kept: number;
	/** Left as they stood there ({@link leftStanding}). */
	readonly stood: number;
	/** What stopped the keeping, where it stopped. */
	readonly failed?: string;
}

/**
 * The line told of an arrival of `session` on `machine` that kept
 * fewer than its done file named. It is read on the carry's output,
 * which may be another machine's, so it names the machine, and it
 * ends on what mends an item that is said nowhere there.
 */
function unkeptSaid(session: string, machine: string, of: Keeping): string {
	const { named, kept, stood, failed } = of;
	const rest = named - kept - stood;
	return [
		`Of the ${named} its done file says session ${session} has waiting on its person, ${kept} ${kept === 1 ? "is" : "are"} kept on ${machine}${failed === undefined ? "" : ` and the keeping stopped (${failed})`}.`,
		...(stood > 0
			? [
					`${stood} stood there already, said as late or held by another session, and ${stood === 1 ? "stands" : "stand"} as before.`,
				]
			: []),
		...(rest > 0 && failed === undefined
			? [
					`${rest} ${rest === 1 ? "reads" : "read"} as no item of a hypha, ${rest === 1 ? "names" : "name"} a hypha whose file on ${machine} is another hypha's, or ${rest === 1 ? "lies" : "lie"} past the ${WAITING_ALONG} an arrival keeps.`,
				]
			: []),
		...(rest > 0
			? [
					`An item neither kept nor standing there is said by no session on ${machine}. The machine it left keeps its copy, and moves one of the hypha this carry was for off the person's list once it hears this session from another machine, so say each again with mesh_wait.`,
				]
			: []),
	].join(" ");
}

/**
 * Keeps the items `handover` names as its session's own in the
 * waiting folder `arriving` names, this machine's where it names
 * none, each in the file of its own hypha and under that hypha's
 * lock where the hypha is here. Its caller has held the done file to
 * the session asked to arrive. An item whose hypha reads as no
 * hypha's id is passed over, as is one whose file here stands under
 * another hypha's id and one that reads as no to-do, and one that
 * stands here under the same name stays as it is where
 * {@link leftStanding} says so. A hypha whose lock or file fails
 * stops none of the others. What isn't kept is told once, with why;
 * nothing is thrown: the arrival is whole without them.
 */
export function keepArrivedWaiting(
	handover: StandingHandover,
	arriving: ArrivingWaiting,
	now = new Date(),
): void {
	const named = handover.waiting;
	if (!Array.isArray(named) || named.length === 0) return;
	const { session } = handover;
	const arrivedFor = questArrivedFor(handover, arriving.scratch);
	const read = toDosSaid(named, WAITING_ALONG).toDos ?? [];
	const folder = arriving.waitingInto ?? waitingFolder();
	// A file here that says another hypha's id is that hypha's.
	const hyphae = new Set(
		read
			.map((toDo) => toDo.quest)
			.filter(
				(quest) =>
					arrivedFor !== undefined &&
					isHyphaId(quest) &&
					(standsUnder(folder, quest) ?? quest) === quest,
			),
	);
	let kept = 0;
	let stood = 0;
	let failed: string | undefined =
		arrivedFor === undefined
			? "its done file is of another hypha than the folder it came in"
			: undefined;
	for (const quest of hyphae) {
		const dir = join(arriving.questsAt ?? questsDir(), quest);
		const keep = (): void => {
			const here = new Map(
				waitingOf(folder, quest).map((one) => [one.id, one]),
			);
			for (const toDo of read.filter((one) => one.quest === quest)) {
				const stands = here.get(toDo.id);
				const own = quest === arrivedFor;
				if (leftStanding(stands, toDo, session, own)) {
					stood += 1;
					continue;
				}
				addWaiting(folder, arrivedItem(toDo, quest, session, now, own), now);
				kept += 1;
			}
		};
		try {
			if (existsSync(dir)) withQuestLock(dir, keep);
			else keep();
		} catch (error) {
			// Its work and its log still arrive, and so do the other
			// hyphae's items; the line says the first that stopped.
			failed ??= messageOf(error);
		}
	}
	if (kept === named.length) return;
	arriving.wantsLeft?.(
		unkeptSaid(session, arriving.machine ?? thisMachine(), {
			named: named.length,
			kept,
			stood,
			...(failed === undefined ? {} : { failed }),
		}),
	);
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
export interface StandingCarried extends ParkedCarried {
	/**
	 * What the session waits on its person for, as its kept file holds
	 * it (../session/kept-wants.ts), none where none stands.
	 */
	readonly wants?: readonly KeptWant[] | undefined;
	/** The looks it has standing on its person's list (looks-along.ts). */
	readonly looks?: readonly Look[] | undefined;
	/** What it has waiting on its person for its quest. */
	readonly waiting?: readonly SaidToDo[] | undefined;
	/** The changes its quest and it put up (proposed-along.ts). */
	readonly proposed?: ProposedCarried | undefined;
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
		// Kept beside the looks folder, so read from beside the one named.
		proposed: proposedAlong(session, quest, from.looksFrom),
	};
}

/** What a done file says of `carrying`, each only where it is given. */
export function standingSaid(carrying: StandingCarried): StandingCarried {
	const { wants, looks, waiting, proposed } = carrying;
	return {
		...parkedSaid(carrying),
		...(proposed === undefined ? {} : { proposed }),
		...(wants === undefined ? {} : { wants }),
		...(looks === undefined ? {} : { looks }),
		...(waiting === undefined ? {} : { waiting }),
	};
}

/**
 * Keeps what `handover` says its session has standing for its person
 * on this machine: what it waits on, its looks, its waiting items and
 * the changes its quest put up, each as its own keeping says. Its caller has held the done file to
 * the session asked to arrive.
 */
export function keepArrivedStanding(
	handover: StandingHandover,
	arriving: ArrivingWaiting & { readonly wantsInto?: string },
): void {
	keepArrivedWants(handover, arriving.wantsInto, arriving.wantsLeft);
	keepArrivedLooks(handover, arriving);
	keepArrivedWaiting(handover, arriving);
	keepArrivedProposed(handover, arriving);
}
