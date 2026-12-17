/**
 * Sweeping every quest's file of what waits on the person, so Needs You
 * shows only what someone can still hear him do.
 *
 * A session applied the daemon's verdicts and said whether it ran only
 * for its own quest, so a quest no session took up again kept what it
 * raised for good: on 3 December Needs You held an item the daemon had
 * found done a week before, two of quests concluded since, and five
 * whose sessions had long gone without saying so. Once in a while, one
 * session on the machine sweeps them all, as the looks clock asks hosts
 * about looks. A quest it couldn't sweep is named in the mark it leaves,
 * with why, so one whose lock always fails doesn't go unswept unseen.
 *
 * A carry names what its session has waiting, and the machine it
 * lands on keeps each as that session's own
 * (lib/internal/carry/waiting-along.ts). The copy here is left by the
 * carry, which may yet fail, and is taken away by the sweep: once
 * this machine's own records say a carry took its session from here,
 * that session isn't heard here, and a session on another machine
 * says the item later than it was last said here. The one carried
 * says it, or one that took it up where it landed, as the session
 * that follows a rollover does. An arrival that keeps nothing of it,
 * as an older harness's does, says none, and the copy stays. So does
 * one another session here took up once its session left: that
 * session runs here, and the item is then said from both machines
 * until each is settled.
 *
 * That hears nothing between two cloud rooms: each hears the other's
 * sessions only as stubs a home node passes on, which say who a
 * session is and nothing of its to-dos, and a copy stood so for a
 * day and more. So a copy also goes by the done file of its
 * session's carry from here: that file names it, at a saying as late
 * as the copy's, no word says that carry failed, and a presence of
 * the session written since that carry is heard from another
 * machine, for which a stub is enough. One written before it is the
 * session's earlier stay there, which a node that can't be asked
 * leaves among the present. Only an item the session's presence can
 * say where it lands goes so: one of the hypha the carry was for,
 * among the sixteen a presence says (waiting-went.ts). Any other
 * stays here as it stood, since nothing on a machine no launcher
 * reads would put it before the person.
 *
 * This machine can't see that the item stands where it went, and a
 * done file is a file a fenced command can write, so such a copy is
 * moved aside, whole (lib/mesh/waiting-aside.ts), and never deleted.
 * An arrival that kept nothing of it, as an older harness's does,
 * leaves it on no list: its session says it again with mesh_wait, or
 * its items are put back into the hypha's file from the one set
 * aside.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import {
	type WaitingWent,
	waitingWent,
} from "../../../lib/internal/carry/waiting-went.ts";
import { carriedAway } from "../../../lib/internal/carry/went.ts";
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import { stateDir } from "../../../lib/internal/paths.ts";
import { questWorkspacesRoot } from "../../../lib/internal/quest/workspace/workspace-root.ts";
import { isRecord } from "../../../lib/internal/record.ts";
import { writeWhole } from "../../../lib/internal/write-whole.ts";
import type { Census } from "../../../lib/mesh/liveness.ts";
import type { Presence, Presences } from "../../../lib/mesh/presence.ts";
import {
	everyWaitingOff,
	type Owner,
	sweepWaiting,
	sweptItems,
	verdictsFile,
	verdictsOff,
	type WaitingItem,
} from "../../../lib/mesh/waiting.ts";

/** How often the machine's files of what waits are swept, by any one session. */
export const SWEEP_EVERY_MS = 5 * 60_000;

/**
 * How long an item stands for a session the mesh has never heard of
 * before it counts as gone: a session publishes its presence as it
 * starts, so one with none this long after raising it is not on the mesh.
 */
export const UNHEARD_OWNER_MS = 10 * 60_000;

/** The mark of the last sweep, beside the files; a dot keeps the launcher off it. */
const SWEPT = ".swept";

/** A quest a sweep couldn't sweep, and why, as its mark says it. */
interface Unswept {
	readonly quest: string;
	readonly why: string;
}

/** What a sweep asks of the machine. */
export interface WaitsSweep {
	/** The folder of every quest's file. */
	readonly folder: string;
	/** This session, which takes the turn. */
	readonly session: string;
	readonly presences: Pick<Presences, "listed">;
	/** Which listed peers are gone. */
	judge(listed: readonly Presence[]): Promise<Census>;
	/** Whether a quest has concluded or been retired. */
	ended(quest: string): boolean;
	/** Run a change to a quest's file under that quest's lock. */
	locked<T>(quest: string, change: () => T): T;
	/**
	 * Whether this machine's own records say a carry took `session`
	 * from here ({@link carriedFromHere}): a presence heard from another
	 * machine is that machine's word alone, and says it of any session.
	 */
	carried(session: string): boolean;
	/**
	 * What the done file of `session`'s carry from here names of what
	 * it had waiting ({@link wentFromHere}); nothing where this
	 * machine's records say no such carry, or where this is left out.
	 */
	named?(session: string): WaitingWent | undefined;
	/** The folder items set aside are kept in (lib/mesh/waiting-aside.ts). */
	readonly asideInto?: string;
}

/**
 * Where this machine keeps the items a sweep sets aside: the
 * harness's own state, which a fence keeps read-only.
 */
export function setAsideInto(): string {
	return join(stateDir("mesh-workflow"), "waiting-set-aside");
}

/**
 * Whether the carry's records on this machine say at `now` that a
 * carry took `session` from here and none brought it back; not where
 * they can't be read, so its items stand until a sweep that reads them.
 */
export function carriedFromHere(session: string, now: number): boolean {
	try {
		const workspaces = questWorkspacesRoot();
		const here = thisMachine();
		return carriedAway({ workspaces, session, here, now }) !== undefined;
	} catch {
		// Unreadable now: nothing says it left, so nothing of it goes.
		return false;
	}
}

/**
 * What the done file of `session`'s newest carry from this machine
 * names of what it had waiting, and when it was written, at `now`;
 * nothing where it wasn't carried from here, came back, or its
 * records can't be read.
 */
export function wentFromHere(
	session: string,
	now: number,
): WaitingWent | undefined {
	try {
		const workspaces = questWorkspacesRoot();
		return waitingWent({ workspaces, session, here: thisMachine(), now });
	} catch {
		// Unreadable now: nothing says what went, so nothing is set aside.
		return undefined;
	}
}

/**
 * Sweep every quest's file, when it's this session's turn: what an
 * ended quest left goes, the daemon's verdicts apply, an item whose
 * session is gone says so, and one only the person settles waits later
 * while no session runs on its quest. Each file changed is read again
 * and written under its quest's lock; one whose lock or write fails is
 * left for the next sweep and named in this one's mark. Answers how many
 * files changed; none when it isn't this session's turn or nothing could
 * be read.
 */
export async function sweepWaits(
	sweep: WaitsSweep,
	now = Date.now(),
): Promise<number> {
	const every = await everyWaitingOff(sweep.folder);
	if (every.length === 0) return 0;
	if (!takeTurn(sweep.folder, sweep.session, now)) return 0;
	const [verdicts, heard] = await Promise.all([
		verdictsOff(verdictsFile(sweep.folder)),
		sweep.presences.listed(),
	]);
	// An empty listing is a read that found nothing, not every session gone.
	if (heard.length === 0) return 0;
	const { gone, present } = await sweep.judge(heard);
	const ended = new Set(gone.map((one) => one.session));
	const known = new Set(heard.map((one) => one.session));
	const running = new Set(present.flatMap((one) => one.quest ?? []));
	const goneOwner = (owner: Owner, said: string | undefined): boolean =>
		ended.has(owner.session) ||
		(!known.has(owner.session) &&
			said !== undefined &&
			Date.parse(said) <= now - UNHEARD_OWNER_MS);
	const here = new Set(
		present.flatMap((one) => (one.machine === undefined ? [one.session] : [])),
	);
	// When a session on another machine last said it has `one` waiting
	// there; 0 where none does.
	const saidThere = (one: WaitingItem): number =>
		Math.max(
			0,
			...present
				.filter(
					(heard) =>
						heard.machine !== undefined &&
						(heard.toDos ?? []).some(
							(toDo) => toDo.id === one.id && toDo.quest === one.quest,
						),
				)
				.map((heard) => Date.parse(heard.at))
				.filter(Number.isFinite),
		);
	// What this machine's records say of a carry of each session asked
	// of, read once a sweep: a presence is another machine's word alone.
	const left = new Map<string, boolean>();
	const carried = (session: string): boolean => {
		const known = left.get(session) ?? sweep.carried(session);
		left.set(session, known);
		return known;
	};
	const spent = (one: WaitingItem): boolean => {
		const session = one.owner?.session;
		return (
			session !== undefined &&
			!here.has(session) &&
			saidThere(one) > lastSaid(one) &&
			carried(session)
		);
	};
	// Where each session heard from another machine lives, and when
	// that presence was written, the newest where several say it: a
	// stub says the machine as `relayedFrom`, its `machine` being the
	// link it came by.
	const elsewhere = new Map<string, { lives: string; said: number }>();
	for (const one of present) {
		const said = Date.parse(one.at);
		if (one.machine === undefined || !Number.isFinite(said)) continue;
		if (said <= (elsewhere.get(one.session)?.said ?? 0)) continue;
		elsewhere.set(one.session, {
			lives: one.relayedFrom ?? one.machine,
			said,
		});
	}
	const went = new Map<string, WaitingWent | undefined>();
	const aside = (one: WaitingItem): string | undefined => {
		const session = one.owner?.session;
		const there = session === undefined ? undefined : elsewhere.get(session);
		if (session === undefined || there === undefined || here.has(session)) {
			return undefined;
		}
		if (!went.has(session)) went.set(session, sweep.named?.(session));
		const carry = went.get(session);
		// A presence from before the carry is its earlier stay there.
		if (carry === undefined || there.said <= carry.at) return undefined;
		const named = carry.toDos.some(
			(toDo) =>
				toDo.id === one.id &&
				toDo.quest === one.quest &&
				toDo.said >= (one.said ?? 0),
		);
		return named
			? `its session was carried from here at ${new Date(carry.at).toISOString()}, and is heard living on ${there.lives}`
			: undefined;
	};
	let changed = 0;
	const unswept: Unswept[] = [];
	for (const { quest, items } of every) {
		const judge = {
			ended: sweep.ended(quest),
			gone: goneOwner,
			carried: running.has(quest),
			spent,
			aside,
			...(sweep.asideInto === undefined ? {} : { asideInto: sweep.asideInto }),
		};
		// Read whole first, so a file nothing changes is never locked.
		if (!sweptItems(quest, items, verdicts, judge).changed) continue;
		try {
			const wrote = sweep.locked(quest, () =>
				sweepWaiting(sweep.folder, quest, verdicts, judge, new Date(now)),
			);
			if (wrote) changed += 1;
		} catch (error) {
			// One quest's lock or write failing leaves it for the next
			// sweep, and stops none of the others (council 000016, D).
			unswept.push({
				quest,
				why: error instanceof Error ? error.message : String(error),
			});
		}
	}
	markSwept(sweep.folder, sweep.session, now, unswept);
	return changed;
}

/** When `one` was last said here, in epoch ms; 0 where it says none. */
const lastSaid = (one: WaitingItem): number =>
	Math.max(
		0,
		...[one.checkedAt, one.raisedAt]
			.map((at) => Date.parse(at ?? ""))
			.filter(Number.isFinite),
	);

/**
 * Take the turn to sweep, unless another session took it within
 * {@link SWEEP_EVERY_MS}. The mark taking it keeps what the last sweep
 * couldn't sweep, so a sweep that stops before it tries any quest (no
 * peers heard, a read refused) reads as no sweep at all, not a clean one.
 */
function takeTurn(folder: string, session: string, now: number): boolean {
	const mark = join(folder, SWEPT);
	let kept: Unswept[] = [];
	try {
		const read: unknown = JSON.parse(readFileSync(mark, "utf8"));
		const at = isRecord(read) ? read.at : undefined;
		if (typeof at === "number" && now - at < SWEEP_EVERY_MS && at <= now) {
			return false;
		}
		kept = unsweptIn(isRecord(read) ? read.unswept : undefined);
	} catch {
		// Never swept, or a mark being replaced: this session may sweep.
	}
	markSwept(folder, session, now, kept);
	return true;
}

/** The quests a mark names as unswept, each with a reason. */
function unsweptIn(listed: unknown): Unswept[] {
	if (!Array.isArray(listed)) return [];
	return listed.flatMap((one: unknown) =>
		isRecord(one) &&
		typeof one.quest === "string" &&
		typeof one.why === "string"
			? [{ quest: one.quest, why: one.why }]
			: [],
	);
}

/** Mark a sweep by `session` at `now`, naming what it couldn't sweep. */
function markSwept(
	folder: string,
	session: string,
	now: number,
	unswept: readonly Unswept[] = [],
): void {
	const mark = {
		at: now,
		session,
		...(unswept.length > 0 ? { unswept } : {}),
	};
	writeWhole(join(folder, SWEPT), `${JSON.stringify(mark)}\n`);
}
