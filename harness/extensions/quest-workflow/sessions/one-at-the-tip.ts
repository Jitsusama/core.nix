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
 * Only a session shown live counts: one its record reads live here
 * (session-liveness.ts), or a cell present on the mesh, on any
 * machine, whose presence says it extends the hypha. The lanes that
 * pained him stood on machines beside their lead's, where a record's
 * process can't be probed and only presence says who is there. A
 * record nothing can probe, and a presence absent, ended or
 * unreadable, never lock a hypha. Sessions already sharing a tip are
 * left as they are: nothing here moves, ends or renames one.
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
import type { Presence } from "../../../lib/mesh/presence.ts";
import { startFromARoom } from "../../../lib/mesh/rooms-road.ts";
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
import { presencesHere } from "../window-place.ts";

/** What each verb did not do, and how its ramus is then taken up. */
const VERBS = {
	extend: {
		held: "this session was not put there too, and it is extended only once that one has ended",
		next: "and extend that",
	},
	inoculate: {
		held: "no session was started on it",
		next: "and inoculate that",
	},
} as const;

/** A cell present on the mesh, as far as a tip is read from it. */
export type PresentCell = Pick<Presence, "session" | "quest">;

/**
 * The cells present on the mesh as this machine holds them; none
 * where they can't be read, which shows nobody live.
 */
export function presentCells(): readonly PresentCell[] {
	try {
		return presencesHere();
	} catch {
		// An unreadable presence shows no cell live, so the hypha is not locked.
		return [];
	}
}

/**
 * What a tip is read by, where a call says other than what this
 * machine reads of itself.
 */
export interface TipRead {
	/** The session the call takes up, by its id, where it has one. */
	readonly taken?: object;
	/** The cells present on the mesh. */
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
 * and otherwise on the ramus to germinate. A record that reads live
 * counts for nothing where its session's own presence says it extends
 * another hypha or none: it retracted, and its record stands as it
 * was. The machine that read them is named first, since another may
 * read them otherwise. A session's id is its record's word or its
 * presence's, so it is quoted.
 */
export function secondAtTip(
	verb: keyof typeof VERBS,
	hypha: string,
	sessions: readonly Pick<SessionView, "id" | "liveness">[],
	read: TipRead = {},
): string | undefined {
	const { taken, road } = read;
	const present = read.present ?? presentCells();
	const here = read.here ?? hostname().split(".")[0] ?? "";
	const left = new Set(
		present.filter((one) => one.quest !== hypha).map((one) => one.session),
	);
	const live = [
		...new Set([
			...sessions
				.filter((one) => one.liveness === "live" && !left.has(one.id))
				.map((one) => one.id),
			...present.filter((one) => one.quest === hypha).map((one) => one.session),
		]),
	];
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
	return `${here} reads ${who} live at ${tag}'s tip, and a hypha has one live session, the one the person takes for its cell: so ${held}. ${way}`;
}

/**
 * Why `inoculate` starts no session on `hypha`, as {@link secondAtTip}
 * says it, read in the `env` the call runs in: a room's refusal ends
 * on the call that starts a cell there.
 */
export function secondStarted(
	hypha: string,
	sessions: readonly Pick<SessionView, "id" | "liveness">[],
	taken: object | undefined,
	env: Readonly<Record<string, string | undefined>>,
): string | undefined {
	const road = startFromARoom(env);
	return secondAtTip("inoculate", hypha, sessions, { taken, road });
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
	present: () => readonly PresentCell[] = presentCells,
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
			{ present: present().filter((one) => one.session !== self) },
		);
		if (refusal !== undefined) return refuse(refusal);
	}
	return load(state, pi, ctx, params);
}
