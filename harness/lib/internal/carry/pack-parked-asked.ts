/**
 * pi-carry's two words for a session moved where it lies parked, and
 * the pack on this machine.
 *
 * `--parked` says the session `--session` names is parked and no pi
 * is started for it: on `pi-carry HYPHA --to MACHINE` its node packs
 * it where it lies (pack-parked.ts). `--hypha` says, of the pack alone, that the hypha's
 * own work goes too, as a carry with no `--parked` takes it: its
 * trees no session holds and its other sessions no pi runs. Both are
 * flags with no value, so a pi-carry from before them refuses each as
 * an option it doesn't know, which tells a node to wake the session
 * and have it carry itself.
 *
 * Each is asked wrongly on any other form, and `--parked` with no
 * session named: a word that changes nothing where it was meant to
 * keep a pi from starting would be read as kept. That holds for an
 * arrival too until one lands a session parked: `pi-carry arrive`
 * refuses `--parked` here, as a pi-carry from before the word does.
 *
 * The pack runs in its session's fence, and a fence counts its
 * processes apart (../process/pid-namespace.ts): from in it, nothing
 * says whether a pi runs another session. The named one is known by
 * its marker of this boot and is never asked after: a holder may
 * keep a parked session's pi standing, stopped, and it is parked all
 * the same. Any other of the hypha whose record names a process
 * counted elsewhere is left where it is, as one a pi runs is, and
 * said, so a pack asked for the hypha's work answers that it isn't
 * whole and the hypha's rest goes by its own run.
 */

import { flowFolder } from "../../mesh/own-flow.ts";
import {
	pendingWarmsDir,
	warmingCarryDir,
	warmingClaimsDir,
} from "../cache/warming-carry.ts";
import { pidNamespaceHere } from "../process/pid-namespace.ts";
import { isId } from "../quest/creation/id.ts";
import type { SessionRecord } from "../quest/sessions/session-registry.ts";
import { isParked, readParked } from "../session/park.ts";
import { SESSION_ID } from "./asked-to-read.ts";
import { fenceKindOf } from "./fence.ts";
import { packParked } from "./pack-parked.ts";
import { runsHere, unseenHere } from "./quest-here.ts";
import type { CarryingRest } from "./rest.ts";

/** What pi-carry was asked with the two words, and what that does on this machine. */
export interface ParkedAsked {
	/** The session that is parked and stays so, where `--parked` was said. */
	readonly parked: string | undefined;
	/** Whether the hypha's own work goes with its pack. */
	readonly hypha: boolean;
	/**
	 * Whether `session` is held parked here, as a carry of the rest
	 * asks of each: not the one named for its pack, which goes as a
	 * session no pi runs does.
	 */
	held(session: string): boolean;
	/**
	 * Whether a pi runs `record`'s session now, as a carry of the rest
	 * asks of each: never the one named for its pack; one this run
	 * can't ask after counts as run, and is said by the pack.
	 */
	runs(record: SessionRecord): boolean;
	/**
	 * Whether a pi may run `record`'s session where this machine can't
	 * see it, as a carry of the rest asks of each: never the one named
	 * for its pack, whose marker says it is parked whatever is seen.
	 */
	mayRunApart(record: SessionRecord): boolean;
	/**
	 * What carries from this machine: the pack of the session named,
	 * read from this machine's own folders in the fence this run lies
	 * in, or `rest` where none was named.
	 */
	packs(rest: Carries): Carries;
}

/** A carry of what rests here, answering whether all of it went. */
type Carries = (carrying: CarryingRest) => Promise<boolean>;

/** The two words as parsed, and the session named with them. */
export interface ParkedWords {
	readonly parked?: boolean | undefined;
	readonly hypha?: boolean | undefined;
	readonly session?: string | undefined;
}

/**
 * Whether this process can ask after the process `record` names:
 * none is named, or it is counted in this process's pid namespace.
 */
function asksAfter(record: SessionRecord): boolean {
	const { process: named } = record;
	return named === undefined || named.pidSpace === pidNamespaceHere();
}

/** `session`'s pack on this machine, or `rest` where it names none. */
function packsHere(
	session: string | undefined,
	hypha: boolean,
	unseen: ReadonlySet<string>,
	rest: Carries,
): Carries {
	if (session === undefined) return rest;
	return (carrying) =>
		packParked({
			...carrying,
			session,
			hypha,
			unseen: [...unseen].sort(),
			marker: readParked(session),
			from: {
				warming: warmingCarryDir(),
				pending: pendingWarmsDir(),
				claims: warmingClaimsDir(),
				flow: flowFolder(),
			},
			fence: fenceKindOf(process.env),
		});
}

/** What the two words ask, once they are known to be asked rightly. */
function askedOf(
	session: string | undefined,
	hypha: boolean,
	apart: Apart,
): ParkedAsked {
	const unseen = new Set<string>();
	return {
		parked: session,
		hypha,
		held: (one) => one !== session && isParked(one),
		runs: (record) => {
			if (session === undefined) return runsHere(record);
			// Parked by its marker of this boot, whatever process stands.
			if (record.sessionId === session) return false;
			if (asksAfter(record)) return runsHere(record);
			unseen.add(record.sessionId);
			return true;
		},
		mayRunApart: (record) => record.sessionId !== session && apart(record),
		packs: (rest) => packsHere(session, hypha, unseen, rest),
	};
}

/** Whether a pi may run a record's session where this machine can't see it. */
type Apart = (record: SessionRecord) => boolean;

const PACKS = "pi-carry <hypha> --to <machine> --session <id> --parked";

/**
 * What `words` ask of the form `positionals` name; `refuse` is
 * given how to ask where they are asked wrongly, and doesn't return.
 * `apart` is this machine's own answer, which a test stands in for.
 */
export function parkedAsked(
	positionals: readonly string[],
	words: ParkedWords,
	refuse: (why: string) => never,
	apart: Apart = (record) => unseenHere(record),
): ParkedAsked {
	const { parked = false, hypha = false, session } = words;
	const form = positionals[0];
	const leaving = form !== undefined && isId(form);
	if (hypha && !(parked && leaving)) {
		return refuse(
			`Only the pack of a parked session takes --hypha: ${PACKS} --hypha.`,
		);
	}
	if (!parked) return askedOf(undefined, false, apart);
	if (!leaving) return refuse(`Only a carry takes --parked: ${PACKS}.`);
	if (session === undefined || !SESSION_ID.test(session)) {
		return refuse("Say which session is parked, with --session.");
	}
	return askedOf(session, hypha, apart);
}
