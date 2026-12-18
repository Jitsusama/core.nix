/**
 * The session that holds a hypha, read by the judge of who is live at
 * its tip (sessions/at-the-tip.ts), the one `extend` and `inoculate`
 * ask: a record that reads live here, or a cell whose presence says the
 * hypha and whose machine or node says it is there, running or parked,
 * on any machine of the realm. A session that ended, a presence that
 * can't be told and the session that asks hold nothing, and neither
 * does a read that fails.
 *
 * The judge reads every presence and asks the machine and its node, so
 * it loads much that the launcher's start otherwise never does.
 * held-start.ts loads this file only for a hypha a session may hold.
 */

import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import {
	deriveLiveness,
	type SessionView,
} from "../../../lib/internal/quest/sessions/session-liveness.ts";
import { MESH_SESSION_ENV } from "../../../lib/mesh/hand.ts";
import type { LivenessAsked } from "../../../lib/mesh/on-quest.ts";
import type { Presence } from "../../../lib/mesh/presence.ts";
import type { QuestSession } from "../../../lib/quest/index.ts";
import { buildSessionSnapshot } from "../liveness.ts";
import { liveAtTip, presentCells } from "../sessions/at-the-tip.ts";
import { presencesHere } from "../sessions/presences-here.ts";
import type { Holder } from "./held-start.ts";

/** What reading a hypha's holder needs, which a test stands in for. */
export interface HolderFacts {
	/** The sessions the hypha's record names, each as it reads here. */
	readonly recorded: (
		hypha: string,
	) => Promise<readonly Pick<SessionView, "id" | "liveness">[]>;
	/** Every presence this machine holds. */
	readonly everyone: () => readonly Presence[];
	/** How the machine and its node are asked who is there. */
	readonly asked?: LivenessAsked;
	/** This machine, as its realm names it. */
	readonly here: string;
	/** The session that asks, where one does: it never holds against itself. */
	readonly self?: string;
}

/**
 * What a line's field may be: one plain word, so the line splits on
 * spaces and no field reads as an option or carries a control
 * character to whatever the launcher hands a session's id or a
 * machine's name to.
 */
const WORD = /^[A-Za-z0-9][A-Za-z0-9._:-]*$/u;

/** `said` where it is one plain word, else the dash a field says for unknown. */
function field(said: string | undefined): string {
	return said !== undefined && WORD.test(said) ? said : "-";
}

/**
 * The session that holds `hypha`, or nothing where none is shown live
 * at its tip. Where several are, as sessions that shared a tip before
 * one was the rule, a running one is named before a parked one, and
 * then the one whose presence has signed longest. A session whose id
 * is no plain word is left out, since no line could name it.
 */
export async function holderOf(
	hypha: string,
	facts: HolderFacts,
): Promise<Holder | undefined> {
	try {
		const all = facts.everyone();
		const [recorded, present] = await Promise.all([
			facts.recorded(hypha),
			presentCells(hypha, () => all, facts.asked),
		]);
		const live = liveAtTip(
			hypha,
			recorded.filter((one) => one.id !== facts.self),
			present.filter((one) => one.session !== facts.self),
		).filter((id) => WORD.test(id));
		const holders = live.map((session) => {
			const said = all.find(
				(one) => one.session === session && one.quest === hypha,
			);
			const holder: Holder = {
				address: field(said?.addresses[0]),
				machine: field(
					said ? (said.relayedFrom ?? said.machine ?? facts.here) : facts.here,
				),
				session,
				state: said?.state === "parked" ? "parked" : "live",
			};
			return { holder, since: said?.signsSince ?? "" };
		});
		const rank = (one: (typeof holders)[number]) =>
			`${one.holder.state === "live" ? 0 : 1} ${one.since === "" ? 1 : 0} ${one.since}`;
		holders.sort((one, other) => rank(one).localeCompare(rank(other)));
		return holders[0]?.holder;
	} catch {
		// A record or presence that can't be read shows nobody holding it.
		return undefined;
	}
}

/**
 * The facts a hypha's holder is read by on this machine, as it is now:
 * `attached`, the sessions its record names here that are still
 * attached, judged as a session judges them (liveness.ts).
 */
export function liveHolderFacts(
	env: Readonly<Record<string, string | undefined>>,
	attached: readonly QuestSession[],
): HolderFacts {
	const self = env[MESH_SESSION_ENV]?.trim();
	return {
		recorded: async () => {
			// A detached session never reads live, so none is probed for none.
			if (attached.length === 0) return [];
			const snapshot = await buildSessionSnapshot(attached);
			return attached.map((one) => deriveLiveness(one, snapshot));
		},
		everyone: presencesHere,
		here: thisMachine(),
		...(self ? { self } : {}),
	};
}
