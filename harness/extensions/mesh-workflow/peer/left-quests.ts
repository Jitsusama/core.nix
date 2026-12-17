/**
 * The machine's turn at the quests no session is left on: asking
 * their changes' hosts how each stands and keeping the landing of one
 * found on trunk that nobody said (lib/mesh/looks/left-quests.ts says
 * why, what bounds it and what it can't tell).
 *
 * It runs from the looks clock of whichever session takes the turn,
 * in code alone: it reads the hosts and writes the record and the
 * machine's landings, and says nothing on that session's bus or in
 * its conversation, since the merge is no work of its quest's.
 *
 * The same turn then concludes each hypha nobody is on whose merges
 * have reached the person's machines (delivery-closes.ts), so a
 * session need not stay to conclude by hand once an update lands.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import {
	dropNote,
	noteOf,
} from "../../../lib/internal/session/queued-notes.ts";
import { loadedQuest } from "../../../lib/mesh/address.ts";
import { machinesRunAt } from "../../../lib/mesh/code-run.ts";
import { MACHINE_SENDER } from "../../../lib/mesh/crossing.ts";
import { keepLanding, landingKept } from "../../../lib/mesh/landing-history.ts";
import { census } from "../../../lib/mesh/liveness.ts";
import { cameBy } from "../../../lib/mesh/looks/carried.ts";
import {
	keepLeftAsked,
	keptOfLeft,
	LEFT_QUESTS_A_TURN,
	LEFT_TURN_MS,
	type LeftQuest,
	leftDue,
	leftQuests,
	leftTurnDue,
	takeLeftTurn,
} from "../../../lib/mesh/looks/left-quests.ts";
import { ownChangesBeside } from "../../../lib/mesh/looks/own-changes.ts";
import { changesKeptHere } from "../../../lib/mesh/looks/own-landed.ts";
import { trunkHeldDir } from "../../../lib/mesh/looks/trunk-held.ts";
import {
	judge,
	keepJudged,
	type Landed,
	refOf,
	toJudge,
	wentByFault,
} from "../../../lib/mesh/looks/untold.ts";
import { senderIdentity } from "../../../lib/mesh/message.ts";
import type { Presence } from "../../../lib/mesh/presence.ts";
import { waitingFolder } from "../../../lib/mesh/waiting.ts";
import { closeDelivered, type DeliveryPass } from "./delivery-closes.ts";
import type { MeshState } from "./mesh.ts";
import {
	askAboutOwnChanges,
	hostedLabelOf,
	type OwnAsk,
} from "./own-landed.ts";

/** How long one ask of a change's host may take in the delivery pass. */
const HOST_PATIENCE_MS = 15_000;

/** What a turn reads of a session that is there. */
export type Heard = Pick<Presence, "session" | "ended" | "state"> &
	Partial<Pick<Presence, "quest" | "owns">>;

/** One turn at the machine's left quests. */
export interface LeftTurn {
	readonly pi: Pick<ExtensionAPI, "exec">;
	/** Where the records of what each quest proposed are kept. */
	readonly dir: string;
	/** Where the machine's landings are kept. */
	readonly history: string;
	/** The session whose clock takes the turn. */
	readonly session: string;
	/** Every session that is there, on this machine and the others. */
	readonly heard: () => Promise<readonly Heard[]>;
	/** The quest a session of this machine has loaded, as its own record says. */
	readonly questHere?: (session: string) => string | undefined;
	readonly now?: number;
	/** This machine's name; the node's record of it, unless a test says. */
	readonly machine?: string;
	/** How a quest's hosts are asked; the quest's own ask, unless a test says. */
	readonly asking?: (ask: OwnAsk) => Promise<void>;
	/** What a change's host calls it; the review providers, unless a test says. */
	readonly labelOf?: (url: string) => string | undefined;
	/**
	 * What concluding the hyphae whose merges are delivered reads and
	 * asks; left out, none is concluded.
	 */
	readonly delivery?: DeliveryPass;
}

/** What a turn that was taken did. */
export interface LeftTook {
	/** The quests whose hosts it asked. */
	readonly asked: readonly string[];
	/** Whether any host said how a change stands. */
	readonly answered: boolean;
	/** The hyphae it concluded as delivered; left out where it held none. */
	readonly concluded?: readonly string[];
}

/** Who is there, as a turn needs it: the quests with a session, and the sessions. */
interface There {
	readonly quests: ReadonlySet<string>;
	readonly sessions: ReadonlySet<string>;
	/**
	 * The hyphae a session is on, a parked one among them: a session
	 * that rests still holds its hypha, so none of these is concluded
	 * for it.
	 */
	readonly on: ReadonlySet<string>;
	/** Every session heard, a parked one among them. */
	readonly alive: ReadonlySet<string>;
}

/** A quest's id, as a presence's list of what it owns holds one. */
const QUEST = /^(?:QEST|HYPH)-\d{8}-[A-Z0-9]+$/;

/**
 * The quests a session is on: the one its presence names, any it
 * owns, which an older presence says in place of naming one, and the
 * one its own record on this machine names, which stands where its
 * presence couldn't read the quest's folder.
 */
function questsOf(one: Heard, turn: LeftTurn): string[] {
	const here = turn.questHere?.(one.session);
	return [
		...(one.quest ? [one.quest] : []),
		...(one.owns ?? []).filter((owned) => QUEST.test(owned)),
		...(here ? [here] : []),
	];
}

/**
 * Who is there, or nothing where the listing doesn't hold the session
 * that asks: a listing that misses its own reader can't be trusted to
 * say a quest has nobody. A parked session reads nothing and says
 * nothing until it is woken, so it counts as nobody, for its quest
 * and for a note it kept of queueing a change.
 */
async function there(turn: LeftTurn): Promise<There | undefined> {
	const alive = (await turn.heard()).filter((one) => one.ended === undefined);
	const all = alive.filter((one) => one.state !== "parked");
	if (!all.some((one) => one.session === turn.session)) return undefined;
	return {
		quests: new Set(all.flatMap((one) => questsOf(one, turn))),
		sessions: new Set(all.map((one) => one.session)),
		on: new Set(alive.flatMap((one) => questsOf(one, turn))),
		alive: new Set(alive.map((one) => one.session)),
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
			...cameBy(change.file),
			...(label === undefined ? {} : { label }),
			...(note === undefined ? {} : { note }),
		},
		now,
	);
	if ("leave" in verdict) return;
	if (verdict.landing !== undefined) {
		// The landing before the judgement: it is kept by its change and
		// commit, so one written twice is one landing, where a judgement
		// kept first would lose for good a landing that then failed to
		// write. It landed when it merged, not when it was found.
		await keepLanding(
			turn.history,
			keptOfLeft(verdict.landing, change.stands.mergedAt ?? now, {
				quest,
				machine: turn.machine ?? thisMachine(),
			}),
			now,
		);
	}
	if (!keepJudged(change.file, verdict.judged, now, true)) return;
	if (verdict.judged === "kept" && note !== undefined) {
		dropNote(note.file, note.note.change.label);
	}
}

/**
 * Ask the hosts of the few quests asked longest ago that have a
 * change due: answers which were asked. One whose record can't be
 * written now is passed over, and the next still asked.
 */
async function askLeft(
	turn: LeftTurn,
	left: readonly LeftQuest[],
	now: number,
): Promise<string[]> {
	const asking = turn.asking ?? askAboutOwnChanges;
	const asked: string[] = [];
	for (const { quest, changes } of left) {
		if (asked.length === LEFT_QUESTS_A_TURN) break;
		if (!leftDue(changes, now)) continue;
		try {
			keepLeftAsked(turn.dir, quest, now);
			asked.push(quest);
			await asking({
				pi: turn.pi,
				dir: turn.dir,
				quest,
				session: turn.session,
				now,
				whoeversTurn: true,
			});
		} catch {
			// Its record unwritable now: the next quest is still asked.
		}
	}
	return asked;
}

/**
 * Take the machine's turn at its left quests, where it is due and
 * this session can say who is there: ask the hosts of the few asked
 * longest ago, then judge what every one of them has on trunk.
 * Answers what it did, or nothing where it took no turn.
 */
export async function takeLeftQuests(
	turn: LeftTurn,
): Promise<LeftTook | undefined> {
	const now = turn.now ?? Date.now();
	try {
		// Who is there is read before the turn is taken, so a session that
		// can't say spends no turn of the machine's.
		if (!leftTurnDue(turn.dir, now)) return undefined;
		const who = await there(turn);
		if (who === undefined || !takeLeftTurn(turn.dir, now)) return undefined;
		const left = leftQuests(turn.dir, who.quests, now);
		const asked = await askLeft(turn, left, now);
		// Read again, since the asks took a while: a quest a session came
		// to meanwhile is that session's to judge.
		const still = (await there(turn)) ?? who;
		let answered = false;
		for (const one of left) {
			if (still.quests.has(one.quest)) continue;
			try {
				const changes = asked.includes(one.quest)
					? changesKeptHere(turn.dir, one.quest)
					: one.changes;
				answered ||= changes.some((change) => change.stands?.readAt === now);
				for (const change of toJudge(changes, now)) {
					await judgeLeft(turn, one.quest, change, still.sessions, now);
				}
			} catch {
				// Its record or the history unreadable now: judged next turn.
			}
		}
		if (turn.delivery === undefined) return { asked, answered };
		const concluded = await closeDelivered(
			turn.delivery,
			turn.dir,
			async () => {
				const heard = await there(turn);
				return heard && { hyphae: heard.on, sessions: heard.alive };
			},
			now,
		).catch(() => []);
		return { asked, answered, concluded };
	} catch {
		// The record or the listing unreadable now: the next turn reads
		// them again.
		return undefined;
	}
}

/**
 * What a turn's delivery pass reads and asks on this machine: its
 * hyphae, the node's word of each machine's build with the code its
 * living sessions run, the changes' host
 * through `gh`, and a line from the machine to a cell's address.
 */
function deliveryFrom(
	m: Pick<MeshState, "pi" | "paths" | "transport">,
): DeliveryPass {
	return {
		questsRoot: m.paths.quests,
		waiting: m.paths.waiting ?? waitingFolder(),
		trunkHeld: trunkHeldDir(),
		built: () => machinesRunAt(),
		gh: async (args) =>
			(await m.pi.exec("gh", [...args], { timeout: HOST_PATIENCE_MS })).stdout,
		tell: (to, text) => {
			m.transport.send({
				from: MACHINE_SENDER,
				to: [to],
				intent: "fyi",
				text,
				...senderIdentity(),
			});
		},
	};
}

/**
 * How long a session whose turn got no answer from any host leaves
 * the turn to the others. The session whose clock first finds a turn
 * due tends to be the one that took the last, so one that can't
 * reach the hosts would otherwise hold the net off for the machine.
 */
export const SITS_OUT_MS = 2 * LEFT_TURN_MS;

/**
 * Until when the sessions this copy of the module serves sit out.
 * It is kept here and not with a session because it says only that
 * this process's last turn reached no host, which is as true for the
 * next session it serves.
 */
const SAT_OUT = { until: 0 };

/** Forget that a turn here reached no host, between tests. */
export function forgetLeftTurns(): void {
	SAT_OUT.until = 0;
}

/**
 * Look whether the machine's turn at its left quests is due, from a
 * session's looks clock, where this machine keeps what its quests
 * proposed, and take it. A turn still running at the next look holds
 * the machine's mark, so that look takes none.
 */
export function takeLeftQuestsFrom(
	m: Pick<MeshState, "pi" | "paths" | "presences" | "transport">,
	session: string,
	taking: (turn: LeftTurn) => Promise<LeftTook | undefined> = takeLeftQuests,
	now: number = Date.now(),
): void {
	if (!m.paths.looks || now < SAT_OUT.until) return;
	void taking({
		pi: m.pi,
		dir: ownChangesBeside(m.paths.looks),
		history: m.paths.mesh,
		session,
		// Asked of the machine, so a session that died without ending
		// doesn't keep its quest read as having somebody.
		heard: async () => (await census(await m.presences.listed())).present,
		questHere: (one) => loadedQuest(one, m.paths.sessions),
		now,
		...(m.paths.quests ? { delivery: deliveryFrom(m) } : {}),
	})
		.then((took) => {
			if (took && took.asked.length > 0 && !took.answered) {
				SAT_OUT.until = now + SITS_OUT_MS;
			}
		})
		.catch(() => {
			// A turn keeps its own failures; one thrown past it is the next's.
		});
}
