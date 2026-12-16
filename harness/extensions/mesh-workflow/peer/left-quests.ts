/**
 * The machine's turn at the quests no session is left on: asking
 * their changes' hosts how each stands and keeping the landing of one
 * found on trunk that nobody said (lib/mesh/looks/left-quests.ts says
 * why, and what bounds it).
 *
 * It runs from the looks clock of whichever session takes the turn,
 * in code alone: it reads the hosts and writes the record and the
 * machine's landings, and says nothing on that session's bus or in
 * its conversation, since the merge is no work of its quest's.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import {
	dropNote,
	noteOf,
} from "../../../lib/internal/session/queued-notes.ts";
import { keepLanding, landingKept } from "../../../lib/mesh/landing-history.ts";
import {
	keepLeftAsked,
	keptOfLeft,
	LEFT_QUESTS_A_TURN,
	leftQuests,
	takeLeftTurn,
} from "../../../lib/mesh/looks/left-quests.ts";
import { ownChangesBeside } from "../../../lib/mesh/looks/own-changes.ts";
import { ownChanges } from "../../../lib/mesh/looks/own-landed.ts";
import {
	judge,
	keepJudged,
	type Landed,
	refOf,
	toJudge,
	wentByFault,
} from "../../../lib/mesh/looks/untold.ts";
import type { Presence } from "../../../lib/mesh/presence.ts";
import type { MeshState } from "./mesh.ts";
import {
	askAboutOwnChanges,
	hostedLabelOf,
	type OwnAsk,
} from "./own-landed.ts";

/** What a turn reads of a session heard on the mesh. */
export type Heard = Pick<Presence, "session" | "quest" | "ended" | "state">;

/** One turn at the machine's left quests. */
export interface LeftTurn {
	readonly pi: Pick<ExtensionAPI, "exec">;
	/** Where the records of what each quest proposed are kept. */
	readonly dir: string;
	/** Where the machine's landings are kept. */
	readonly history: string;
	/** The session whose clock takes the turn. */
	readonly session: string;
	/** Every session heard on the mesh, on this machine and the others. */
	readonly heard: () => Promise<readonly Heard[]>;
	readonly now?: number;
	/** This machine's name; the node's record of it, unless a test says. */
	readonly machine?: string;
	/** How a quest's hosts are asked; the quest's own ask, unless a test says. */
	readonly asking?: (ask: OwnAsk) => Promise<void>;
	/** What a change's host calls it; the review providers, unless a test says. */
	readonly labelOf?: (url: string) => string | undefined;
}

/** Who is there, as a turn needs it: the quests with a session, and the sessions. */
interface There {
	readonly quests: ReadonlySet<string>;
	readonly sessions: ReadonlySet<string>;
}

/**
 * Who is heard on the mesh, or nothing where the listing doesn't hold
 * the session that asks: a listing that misses its own reader can't
 * be trusted to say a quest has nobody left.
 */
async function there(turn: LeftTurn): Promise<There | undefined> {
	const all = (await turn.heard()).filter((one) => one.ended === undefined);
	if (!all.some((one) => one.session === turn.session)) return undefined;
	return {
		// A parked session reads nothing until it is woken, so its quest
		// has nobody reading for it.
		quests: new Set(
			all
				.filter((one) => one.state !== "parked")
				.flatMap((one) => one.quest ?? []),
		),
		sessions: new Set(all.map((one) => one.session)),
	};
}

/**
 * Judge one change of a left quest found on trunk, and keep its
 * landing where nobody said it: with the line a session that ended
 * kept of it, whose note then goes, or as merged with no session
 * left. A merge found past its day is kept as judged old, and said
 * nowhere.
 */
async function judgeLeft(
	turn: LeftTurn,
	quest: string,
	change: Landed,
	sessions: ReadonlySet<string>,
	now: number,
): Promise<void> {
	const label = (turn.labelOf ?? hostedLabelOf)(change.url);
	const note = label === undefined ? undefined : noteOf(label, sessions);
	const verdict = judge(
		change,
		{
			said: await landingKept(turn.history, change.url, refOf(change, label)),
			byFault: wentByFault(change.file),
			...(label === undefined ? {} : { label }),
			...(note === undefined ? {} : { note }),
		},
		now,
	);
	if ("leave" in verdict) return;
	// Kept before the landing is, and by one session alone, so a
	// landing is never kept twice; one lost between the two is not said.
	if (!keepJudged(change.file, verdict.judged, now, true)) return;
	if (verdict.landing === undefined) return;
	if (verdict.judged === "kept" && note !== undefined) {
		dropNote(note.file, note.note.change.label);
	}
	// It landed when it merged, not when it was found.
	await keepLanding(
		turn.history,
		keptOfLeft(verdict.landing, change.stands.mergedAt ?? now, {
			quest,
			machine: turn.machine ?? thisMachine(),
		}),
		now,
	);
}

/**
 * Take the machine's turn at its left quests, where it is due and
 * this session's to take: ask the hosts of the few asked longest ago,
 * then judge what every one of them has on trunk.
 */
export async function takeLeftQuests(turn: LeftTurn): Promise<void> {
	const now = turn.now ?? Date.now();
	try {
		if (!takeLeftTurn(turn.dir, now)) return;
		const who = await there(turn);
		if (who === undefined) return;
		const left = leftQuests(turn.dir, who.quests, now);
		const asking = turn.asking ?? askAboutOwnChanges;
		for (const { quest } of left.slice(0, LEFT_QUESTS_A_TURN)) {
			keepLeftAsked(turn.dir, quest, now);
			await asking({
				pi: turn.pi,
				dir: turn.dir,
				quest,
				session: turn.session,
				now,
				whoeversTurn: true,
			});
		}
		for (const { quest } of left) {
			for (const change of toJudge(ownChanges(turn.dir, quest), now)) {
				await judgeLeft(turn, quest, change, who.sessions, now);
			}
		}
	} catch {
		// The record, the listing or the history unreadable now: the next
		// turn reads them again.
	}
}

/** How often, at most, the sessions of one host look whether a turn is due. */
const LOOK_EVERY_MS = 60_000;

/**
 * This host's place in the turns: whether a turn of its runs, and
 * when it next looks. A host runs every conversation's clock in one
 * process, so they share it, and a host of twenty looks once a minute
 * rather than twenty times.
 */
const HOST = { taking: false, looksAt: 0 };

/** Forget this host's place in the turns, between tests. */
export function forgetLeftTurns(): void {
	HOST.taking = false;
	HOST.looksAt = 0;
}

/**
 * Look whether the machine's turn at its left quests is due, from a
 * session's looks clock, where this machine keeps what its quests
 * proposed. A turn still running when the next look is due is left
 * to finish.
 */
export function takeLeftQuestsFrom(
	m: Pick<MeshState, "pi" | "paths" | "presences">,
	session: string,
	taking: (turn: LeftTurn) => Promise<void> = takeLeftQuests,
	now: number = Date.now(),
): void {
	if (!m.paths.looks) return;
	if (HOST.taking || now < HOST.looksAt) return;
	HOST.taking = true;
	HOST.looksAt = now + LOOK_EVERY_MS;
	void taking({
		pi: m.pi,
		dir: ownChangesBeside(m.paths.looks),
		history: m.paths.mesh,
		session,
		heard: () => m.presences.listed(),
		now,
	})
		.catch(() => {
			// A turn keeps its own failures; one thrown past it is the next's.
		})
		.then(() => {
			HOST.taking = false;
		});
}
