/**
 * One live session at a hypha's tip: `extend` and `inoculate` refuse to
 * put a second there, and say how a piece of its work is started.
 *
 * A cell's purpose is its hypha's, and the person reads a hypha's title
 * and mission as its one session's. On 18 December 2026 a session
 * split its hypha's work into seven lanes and told each to extend the
 * lead's hypha, as every session was then told to: seven live sessions
 * stood at one tip under one title, and the person typed five lines to
 * a lane, taking it for the lead. A piece of a hypha's work is a ramus
 * of its own under it, with its own id, title and mission. From a
 * room, where `inoculate` starts nothing and a ramus made there is not
 * on the machine its session would stand on, the piece is a cell of
 * its own by mesh_sprout, which makes its own hypha (rooms-road.ts).
 *
 * A handover is no second session. A carry arrives as the session it
 * carried, and a session is never counted against itself; a regrow
 * carries on a session that ended; and one that ended is not live.
 * Only a session shown live counts, as at-the-tip.ts judges it: one
 * its record reads live here (session-liveness.ts), or a cell whose
 * presence says it extends the hypha and whose machine or node says
 * it is there, running or parked (lib/mesh/on-quest.ts). The lanes
 * that pained him stood on machines
 * beside their lead's, where a record's process can't be probed and
 * only presence says who is there. A presence outlives its session,
 * so one that says it ended, one whose process is gone and one that
 * can't be told count for nothing, as a record nothing can probe
 * does: none of them locks a hypha. Sessions already sharing a tip
 * are left as they are: nothing here moves, ends or renames one.
 *
 * A session that retracts holds the tip no longer (at-the-tip.ts says
 * how), so a handover is a retract and then the start. A cell on
 * another machine is read by the presence last brought from there,
 * which may be behind its retract or its end: the refusal then names
 * that machine and says to ask again, since nothing here can tell.
 */

import { hostname } from "node:os";
import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { saidId } from "../../../lib/core/quest/said.ts";
import {
	deriveLiveness,
	type SessionView,
} from "../../../lib/internal/quest/sessions/session-liveness.ts";
import { MACHINE, startFromARoom } from "../../../lib/mesh/rooms-road.ts";
import { buildSessionSnapshot } from "../liveness.ts";
import { getQuestEntry } from "../lookup.ts";
import { isThisTab } from "../peers.ts";
import type { QuestState } from "../state.ts";
import { load, questIdFromCwd } from "../verbs/lifecycle.ts";
import {
	currentSessionId,
	type QuestResult,
	type QuestToolParams,
	refuse,
} from "../verbs/shared.ts";
import { isThisMachine } from "../verbs/spawn-held.ts";
import { liveAtTip, type PresentCell, presentCells } from "./at-the-tip.ts";

/** What each verb did not do, and how its ramus is then taken up. */
const VERBS = {
	extend: {
		held: "this session was not put there too, and it is extended only once that one has ended or retracted from it",
		next: "and extend that",
	},
	inoculate: {
		held: "no session was started on it, and one is started only once that one has ended or retracted from it",
		next: "and inoculate that",
	},
} as const;

/**
 * What a tip is read by, where a call says other than what this
 * machine reads of itself.
 */
export interface TipRead {
	/** The session the call takes up, by its id, where it has one. */
	readonly taken?: object;
	/** The cells the tip is read from (at-the-tip.ts's presentCells); none read as none. */
	readonly present?: readonly PresentCell[];
	/** This machine's name. */
	readonly here?: string;
	/** The call that starts a cell from a room, where this machine is one. */
	readonly road?: string;
}

/**
 * Why `verb` puts no session at `hypha`'s tip, or nothing where it
 * may: none of `sessions` reads live and no cell present extends the
 * hypha, or the session the call takes up is one that does, so no
 * second one starts. A refused `inoculate` ends on the room's `road`
 * where there is one, since a ramus can't be inoculated from a room,
 * and otherwise on the ramus to germinate. Who is live is
 * at-the-tip.ts's to say (liveAtTip). The machine that read them is
 * named first, since another may read them otherwise. A session's id
 * is its record's word or its presence's, so it is quoted. Where one
 * of them is a cell on another machine, the refusal says which and
 * that asking again reads what has arrived from there since.
 */
export function secondAtTip(
	verb: keyof typeof VERBS,
	hypha: string,
	sessions: readonly Pick<SessionView, "id" | "liveness">[],
	read: TipRead = {},
): string | undefined {
	const { taken, road, present = [] } = read;
	const here = read.here ?? hostname().split(".")[0] ?? "";
	const live = liveAtTip(hypha, sessions, present);
	const [first] = live;
	if (first === undefined) return undefined;
	const reached = taken !== undefined && "id" in taken ? taken.id : undefined;
	if (live.some((one) => one === reached)) return undefined;
	const tag = saidId(hypha);
	const who =
		live.length === 1
			? `session ${JSON.stringify(first)}`
			: `${live.length} sessions`;
	const { held, next } = VERBS[verb];
	const way =
		verb === "inoculate" && road !== undefined
			? road
			: `For a piece of ${tag}'s work, germinate a ramus, \`hypha germinate\` with kind ramus, leading ${tag} and a title naming the piece, ${next}.`;
	return `${here} reads ${who} live at ${tag}'s tip, and a hypha has one live session, the one the person takes for its cell: so ${held}. ${readFromAway(here, hypha, live, present)}${way}`;
}

/**
 * What a refusal says of the `live` sessions that are cells on another
 * machine, or nothing where none is: `here` reads each by the presence
 * its node last brought, so one that has ended or retracted since still
 * reads live, and asking again is what tells. A name no sentence may
 * carry is said as another machine.
 */
function readFromAway(
	here: string,
	hypha: string,
	live: readonly string[],
	present: readonly PresentCell[],
): string {
	const away = present
		.filter((one) => one.quest === hypha && live.includes(one.session))
		.flatMap((one) => (one.machine === undefined ? [] : [one.machine]))
		.map((name) => (MACHINE.test(name) ? name : "another machine"));
	if (away.length === 0) return "";
	const where = [...new Set(away)].join(" and ");
	return `${here} reads what is on ${where} by the presence last brought from there: where a session there has ended or retracted since, ask again. `;
}

/** Whether a spawn's `command` starts pi, and so a session. */
function startsPi(command: string): boolean {
	return command.split(/\s+/u).some((word) => /(?:^|\/)pi$/u.test(word));
}

/**
 * Why `inoculate` starts no session on `hypha`, as {@link secondAtTip}
 * says it, read in the `env` the call runs in: a room's refusal ends
 * on the call that starts a cell there, with the machine `asked` for.
 * A command that starts no pi starts no session and is refused
 * nothing. The session the call would reopen (`resumable`) is taken
 * up only where the call lands here and runs no command of its own:
 * naming another machine, or needs the node places by, starts a
 * fresh session and reaches nobody.
 */
export async function secondStarted(
	hypha: string,
	sessions: readonly Pick<SessionView, "id" | "liveness">[],
	resumable: object | undefined,
	env: Readonly<Record<string, string | undefined>>,
	asked: Pick<QuestToolParams, "command" | "machine" | "needs">,
	present: typeof presentCells = presentCells,
): Promise<string | undefined> {
	const command = asked.command?.trim();
	if (command && !startsPi(command)) return undefined;
	const named = asked.machine?.trim();
	const away = named && !isThisMachine(named) ? named : undefined;
	const reaches = !command && !away && asked.needs === undefined;
	return secondAtTip("inoculate", hypha, sessions, {
		...(reaches && resumable ? { taken: resumable } : {}),
		...roadFrom(env, away),
		present: await present(hypha),
	});
}

/** The room's road as {@link TipRead} takes it, where this is a room. */
function roadFrom(
	env: Readonly<Record<string, string | undefined>>,
	machine: string | undefined,
): Pick<TipRead, "road"> {
	const road = startFromARoom(env, machine);
	return road === undefined ? {} : { road };
}

/**
 * `extend`: load a hypha as `load` does, unless a session other than
 * this one is shown live at its tip, by its record or among the cells
 * `present`. The hypha this session extends already is loaded again as
 * before.
 */
export async function extend(
	state: QuestState,
	pi: ExtensionAPI,
	ctx: ExtensionContext,
	params: QuestToolParams,
	present: typeof presentCells = presentCells,
): Promise<QuestResult> {
	const cwd = params.cwd ?? ctx.cwd;
	const target = params.id ?? (cwd ? questIdFromCwd(state, cwd) : undefined);
	const fm = target ? getQuestEntry(state, target)?.doc.frontMatter : undefined;
	if (fm !== undefined && fm.id !== state.questId) {
		const self = currentSessionId(ctx, undefined);
		const others = fm.sessions.filter(
			(one) => one.id !== self && !isThisTab(one),
		);
		const snapshot = await buildSessionSnapshot(others);
		const refusal = secondAtTip(
			"extend",
			fm.id,
			others.map((one) => deriveLiveness(one, snapshot)),
			{
				present: (await present(fm.id)).filter((one) => one.session !== self),
			},
		);
		if (refusal !== undefined) return refuse(refusal);
	}
	return load(state, pi, ctx, params);
}
