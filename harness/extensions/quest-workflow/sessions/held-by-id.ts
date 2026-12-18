/**
 * A quest closed by id, from a session that doesn't have it loaded,
 * is held for the person's word as a close by its own session is.
 *
 * On 16 December a session's conclude of the person's hypha was held
 * on a row. The session put the hypha down and concluded it by id,
 * which went by the sweep (../verbs/sweep.ts): that read no asker
 * and no row, so the hypha closed on no word of theirs and the row
 * stood on over it. So each quest a sweep names is read by the one reading a
 * loaded quest's close is, {@link sealHeld}, as if the session had it
 * loaded: the act is held under the same name, so a row raised by
 * either road is answered once and their yes lets either close it,
 * and a close that goes on lowers what the session held of it.
 *
 * An act is held by the session that raised its row. A quest whose
 * close another session holds is not closed from here, and no second
 * row is raised for it: their answer there is the word for it, and
 * where they left it open, it stays open. Only this machine's
 * sessions are read, so a row a session on another machine holds is
 * not seen, and the file of a session that has ended bars the close
 * by id until it is swept, thirty days on at the longest
 * (lib/guardian/wanted.ts): the session is told to extend the quest
 * and close it there, which reads its own rows alone.
 *
 * A line of the person's in the log of the session that closes holds
 * a cell's quest as theirs only where that session is one of the
 * quest's own, as its record lists it: one that put the quest down
 * is, and one that only names it in a list is not. A line of theirs
 * in the log of a session the record does list holds it from either;
 * one of those logs this machine can't read leaves it open with no
 * row (lib/internal/quest/sessions/wrote-in-another.ts). On a worker
 * machine a quest whose record names nobody has no node asked from
 * a session that is none of its own, which speaks only of that
 * session's start: it stays open with no row, unless a line of
 * theirs stands in a session it lists (../verbs/seal-asked.ts).
 *
 * The quest the session has loaded is read before the sweep, with
 * the rest of what its own close reads (../transitions.ts). What
 * closes a hypha on no call of its session's goes by the sweep with
 * no such reading: it has read who asked for its hypha itself
 * (./seeded-hypha-end.ts).
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { unmarked } from "../../../lib/core/quest/verbs/shared.ts";
import { heldElsewhere, heldOnRow } from "../../../lib/guardian/wanted.ts";
import { discoverQuests } from "../../../lib/internal/quest/discovery/discovery.ts";
import { reachesNoPerson } from "../../../lib/internal/session/rehearsal.ts";
import {
	sessionWants,
	type Wants,
	wantsShown,
} from "../../../lib/internal/session/wants.ts";
import { sealActKey } from "../../../lib/mesh/looks/awaited.ts";
import type { QuestState } from "../state.ts";
import {
	changesAskedAtSeal,
	draftsAtRetire,
	sealHeld,
	startAtSeal,
	undeliveredAtSeal,
} from "../verbs/seal-asked.ts";
import { currentSessionId, type QuestToolParams } from "../verbs/shared.ts";
import { KEEP_IT_OPEN } from "./left-close.ts";
import { ringsOnce } from "./one-ring.ts";

/** A quest a sweep leaves open for the person's word, and what its session is told. */
export interface HeldForWord {
	readonly id: string;
	readonly why: string;
	/** Set where the call that read it raised a row for it. */
	readonly raised?: true;
}

/**
 * The quests `params` names to conclude or retire by id that are held
 * for the person's word, each with what its session is told: read one
 * at a time as {@link sealHeld} reads a loaded quest, so one that
 * goes on has what the session held of it lowered. The quest `state`
 * has loaded is left out, as are one already closed that way, one
 * nothing is known of, which the sweep answers for, and every quest
 * of a dry run, which holds and lowers nothing. Their hosts and their
 * machines are asked through `pi` only where a row could be raised,
 * and each one held says whether this call raised its row. The rows
 * the call raises ring them once between them (./one-ring.ts).
 */
export async function heldAtSweep(
	state: QuestState,
	pi: ExtensionAPI,
	session: ExtensionContext,
	action: "conclude" | "retire",
	params: QuestToolParams,
	signal?: AbortSignal,
): Promise<HeldForWord[]> {
	if (params.dryRun === true) return [];
	const ring = ringsOnce(sessionWants());
	try {
		return await heldEach(
			state,
			pi,
			session,
			action,
			params,
			ring.wants,
			signal,
		);
	} finally {
		ring.ends();
	}
}

/** As {@link heldAtSweep}, raising each row on `wants`. */
async function heldEach(
	state: QuestState,
	pi: ExtensionAPI,
	session: ExtensionContext,
	action: "conclude" | "retire",
	params: QuestToolParams,
	wants: Wants,
	signal?: AbortSignal,
): Promise<HeldForWord[]> {
	const { index } = discoverQuests(state.questsRoot);
	const closed = action === "conclude" ? "concluded" : "retired";
	const asks = !reachesNoPerson() && wantsShown();
	const here = currentSessionId(session, undefined);
	const held: HeldForWord[] = [];
	for (const id of new Set((params.id ?? "").split(",").map((t) => t.trim()))) {
		const entry = index.quests.get(id);
		if (!entry || id === state.questId) continue;
		const status = entry.doc.frontMatter.status;
		if (status === closed) continue;
		const title = entry.doc.title ?? null;
		const elsewhere = heldElsewhere(session, [
			sealActKey("conclude", id),
			sealActKey("retire", id),
		]);
		if (elsewhere !== undefined) {
			const named = title === null ? id : `the hypha ${title}`;
			held.push({ id, why: heldThere(elsewhere, named) });
			continue;
		}
		// The quest as a session that had it loaded would hold it, so the
		// one reading says the same of it by either road.
		const loaded: QuestState = {
			...state,
			questId: id,
			questDir: entry.dir,
			questTitle: title,
			questStatus: status,
		};
		const one = { ...params, id };
		const askedAt = asks
			? await changesAskedAtSeal(loaded, pi, action, one, signal)
			: undefined;
		const undelivered = asks
			? await undeliveredAtSeal(loaded, pi, action, one, signal)
			: undefined;
		const onIt = entry.doc.frontMatter.sessions.some(
			(attached) => attached.id === here,
		);
		const start = await startAtSeal(loaded, one, onIt);
		// A retire by id closes its drafts too (../verbs/sweep.ts), so
		// the row that holds it says how many, as its own session's does.
		const closing = asks
			? await draftsAtRetire(loaded, action, one)
			: undefined;
		const key = sealActKey(action, id);
		const stood = heldOnRow(session, key);
		const refused = sealHeld(
			loaded,
			session,
			action,
			one,
			undelivered,
			askedAt,
			start,
			closing,
			onIt,
			wants,
		);
		if (!refused || refused.ok) continue;
		const raised = !stood && heldOnRow(session, key);
		held.push({
			id,
			// Said again by the sweep, under the sweep's own mark for no.
			why: unmarked(refused.guidance),
			...(raised ? { raised: true as const } : {}),
		});
	}
	return held;
}

/** What a session is told of a hypha, said as `named`, whose close another session holds. */
function heldThere(how: "left" | "waits", named: string): string {
	return how === "left"
		? `The person answered "${KEEP_IT_OPEN}" on a row another session raised for a close of ${named}, so it stays open: don't close it from here or ask them another way.`
		: `A close of ${named} waits on a row another session raised for the person's word, so it isn't closed from here and no second row is raised: their answer there closes it or keeps it open. Don't ask them another way. Where that session has ended, extend the hypha and close it there.`;
}
