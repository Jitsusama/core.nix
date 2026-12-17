/**
 * The mark that an item waiting on the person is laid at their side,
 * and the one telling of a row that stands without it.
 *
 * On a worker machine no launcher reads the folder an item is written
 * in: the person's own machine reads it from the session's presence
 * and its to-do daemon lays it on their list, then says the word
 * `laid` for it (steer-laid.ts). The word names one saying of the
 * item, and the mark is that saying's number kept on the item itself,
 * in its hypha's file: an item is laid at their side exactly while
 * its mark is the number it was last said under. Said again, it has a
 * later number and is unconfirmed until the word for that saying, and
 * a settled item takes its mark with it.
 *
 * A row a session's own end wrote that stands unmarked two minutes
 * on is told to that session once, which then asks them by its own
 * road ({@link unlaidToTell}): the same bound on every worker
 * machine, whether or not the word ever came for another row there,
 * so no hold rests seen by nobody.
 *
 * A session takes the word by {@link takeLaid}. It starts no turn and
 * writes no line a session reads: what reads the mark is the
 * session's own next call, mesh_end on its own address
 * (extensions/mesh-workflow/tools/end-own.ts) or mesh_wait said again
 * (extensions/mesh-workflow/wait.ts). It is taken by what an answer
 * to a to-do is held to (`answerToDo` there): an item still this
 * session's, of the hypha it has loaded, last said under the number
 * the word names. Anything else marks no item and is said nowhere,
 * since nothing of the person's is lost by it.
 */

import { isOwnEndRow } from "./remains.ts";
import type { Steer } from "./steer.ts";
import { TO_DO_WANT } from "./steer-laid.ts";
import { YES_ASKED } from "./typed-say.ts";
import {
	addWaiting,
	type WaitingItem,
	waitingOf,
	waitingOff,
} from "./waiting.ts";

/**
 * Where a session keeps what waits on its person and whose it is
 * there, as far as the marks read it: the `Waiting` of
 * extensions/mesh-workflow/wait.ts is one.
 */
export interface LaidWaiting {
	/** The folder of every hypha's file. */
	readonly folder: string;
	/** The hypha this session has loaded, if any. */
	quest(): string | undefined;
	/** This session, as an item it raises names it. */
	owner?(): { readonly session: string } | undefined;
	/** Run a change to a hypha's file under that hypha's lock. */
	locked?<T>(quest: string, change: () => T): T;
}

/** Whether `item` is laid at the person's side as it was last said. */
export function isLaid(item: Pick<WaitingItem, "said" | "laid">): boolean {
	return item.laid !== undefined && item.laid === item.said;
}

/**
 * Whether the session that wrote `item` was told, at the bound, that
 * it stands unmarked as it was last said, and so wrote its ask.
 */
export function unlaidAsked(
	item: Pick<WaitingItem, "said" | "laid" | "unlaidTold">,
): boolean {
	return (
		!isLaid(item) &&
		item.unlaidTold !== undefined &&
		item.unlaidTold === item.said
	);
}

/**
 * Mark `session`'s item `id` of `quest` laid for the saying `raised`,
 * where that is the number it was last said under; whether it is so
 * marked. An item that is another session's, that no longer waits or
 * that was said again since is left as it is. The caller holds the
 * hypha's lock.
 */
function markLaid(
	folder: string,
	item: {
		readonly quest: string;
		readonly id: string;
		readonly session: string;
	},
	raised: number,
	now = new Date(),
): boolean {
	const was = waitingOf(folder, item.quest).find(
		(one) => one.id === item.id && one.owner?.session === item.session,
	);
	if (!was || was.said !== raised) return false;
	if (was.laid !== raised) addWaiting(folder, { ...was, laid: raised }, now);
	return true;
}

/**
 * Keep on `session`'s item `id` of `quest` that its session was told
 * it stands unmarked, for the saying `said`; whether this call kept
 * it, so the telling is made once for a row and its saying. The
 * caller holds the hypha's lock.
 */
function markUnlaidTold(
	folder: string,
	item: {
		readonly quest: string;
		readonly id: string;
		readonly session: string;
	},
	said: number,
	now = new Date(),
): boolean {
	const was = waitingOf(folder, item.quest).find(
		(one) => one.id === item.id && one.owner?.session === item.session,
	);
	if (!was || was.said !== said || was.unlaidTold === said) return false;
	addWaiting(folder, { ...was, unlaidTold: said }, now);
	return true;
}

/**
 * Whether `one` is the machine's word that an item stands at the
 * person's side, which is then taken here and goes no further: it
 * marks the item, where this session has a hypha to keep one for,
 * starts no turn and says nothing, in the window or anywhere.
 */
export function laidTaken(
	waiting: LaidWaiting | undefined,
	one: Steer,
): boolean {
	if (one.act !== "laid") return false;
	if (waiting) takeLaid(waiting, one);
	return true;
}

/**
 * Take the machine's word that the item `word` names is laid at the
 * person's side: whether it marked an item of this session's.
 */
export function takeLaid(
	waiting: LaidWaiting,
	word: Pick<Steer, "want" | "raised">,
	now = new Date(),
): boolean {
	const { want, raised } = word;
	if (want === undefined || raised === undefined) return false;
	try {
		const quest = waiting.quest();
		const owner = waiting.owner?.();
		const opens = `${TO_DO_WANT}${quest}:`;
		if (!quest || !owner || !want.startsWith(opens)) return false;
		const item = {
			quest,
			id: want.slice(opens.length),
			session: owner.session,
		};
		const change = () => markLaid(waiting.folder, item, raised, now);
		return waiting.locked ? waiting.locked(quest, change) : change();
	} catch {
		// A lock not had in time or a disk that refused: the item stays
		// unmarked, which a session reads as not confirmed and never as
		// laid, and the word is said to nobody.
		return false;
	}
}

/**
 * How long a row for the person's say may stand unmarked, on a worker
 * machine, before its session is told.
 *
 * This bounds a wait on a named thing, the word `laid` for the row,
 * and is no schedule: nothing is done every two minutes, and a row
 * marked inside them is told nothing. It is long enough for a
 * presence to cross a link and a daemon's word to come back.
 *
 * The bound is the same wherever the word has not come for that
 * saying, whether or not this machine was ever sent it for another
 * row: a row the word never comes for would else rest unconfirmed
 * with its session at rest, a hold seen by nobody. Nothing wakes a
 * session at rest to say so but this telling. A word that comes
 * after it tells the session nothing and takes no ask back.
 *
 * Known wrong: a row whose word comes later than the two minutes, as
 * where the person's machine sleeps past them or its to-do daemon
 * does not say the word yet, has its session ask once, and that ask
 * stands beside the row once their machine lays it. That it shows
 * once is for the launcher to keep, by drawing no such row of a
 * session while an ask of that session stands on their list; until
 * it does, both show.
 */
export const UNLAID_AFTER_MS = 2 * 60_000;

/**
 * The row for the person's say this session wrote that it is to be
 * told stands unmarked, at `now` in milliseconds, or nothing: only on
 * a worker machine (`far`), for a row
 * its own end laid ({@link isOwnEndRow}), unmarked for the saying it
 * was last written under two minutes or more ago, and once for that
 * saying, which is kept on the row as this answers. An item mesh_wait
 * wrote is told of at no bound: its answer said as it was written
 * that nothing confirms it.
 */
export async function unlaidToTell(
	waiting: LaidWaiting,
	far: boolean,
	now: number = Date.now(),
): Promise<WaitingItem | undefined> {
	const quest = waiting.quest();
	const owner = waiting.owner?.();
	if (!far || !quest || !owner) return undefined;
	const due = (await waitingOff(waiting.folder, quest)).find(
		(one) =>
			isOwnEndRow(one.id) &&
			one.owner?.session === owner.session &&
			!isLaid(one) &&
			one.said !== undefined &&
			one.unlaidTold !== one.said &&
			now - one.said >= UNLAID_AFTER_MS,
	);
	if (due?.said === undefined) return undefined;
	const { said } = due;
	const item = { quest, id: due.id, session: owner.session };
	const tell = () => markUnlaidTold(waiting.folder, item, said, new Date(now));
	const first = waiting.locked ? waiting.locked(quest, tell) : tell();
	return first ? due : undefined;
}

/**
 * What a session is told of the row `id` it wrote that stands
 * unmarked. Where the person's plain yes is awaited from the end of
 * the run this telling begins (`yes`, lib/mesh/typed-say.ts), the
 * ask it writes is one question, whether it may end, and offers
 * nothing else a yes could be read of; elsewhere it offers that the
 * session carry on or stay resting, and no yes typed in its window.
 */
export function unlaidTold(id: string, yes = false): string {
	const asks = yes
		? `and asking ${YES_ASKED}`
		: "and offering that this session carry on or stay resting; it says nothing of a yes typed here.";
	return `Not confirmed at the person's side two minutes on: their machine's to-do daemon has not said the word \`laid\` for the row ${id} this session wrote for their say, so nothing here can tell whether they can read it. Put it to them by this session's own road, once: end this reply on a \`Needs you:\` line (\`Blocked:\` while they are away) saying what is undelivered and what ending now would leave undone, ${asks} Where this session already wrote that line, it stands word for word: write no other. Nothing ends, and the row stands for their own answer.`;
}
