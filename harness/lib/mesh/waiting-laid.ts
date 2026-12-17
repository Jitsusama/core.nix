/**
 * The mark that an item waiting on the person is laid at their side,
 * and the mark that this machine was ever sent the word that says so.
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
 * The other mark is the machine's: a file in the folder of what
 * waits, there once any session on this machine has taken a
 * well-formed `laid`, whatever it named. It tells a machine whose
 * person's daemon says the word, where an unmarked item is only not
 * confirmed yet, from one that daemon has never reached, where no
 * word will ever come and a session has to ask them by its own road.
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

import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { access } from "node:fs/promises";
import { join } from "node:path";
import { isOwnEndRow } from "./remains.ts";
import type { Steer } from "./steer.ts";
import { TO_DO_WANT } from "./steer-laid.ts";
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
 * The machine's mark, in the `folder` of what waits: named with a dot
 * and no `.json`, so no reader of the folder takes it for a hypha's
 * file.
 */
function laidWordFile(folder: string): string {
	return join(folder, ".laid-word-heard");
}

/** Whether any session on this machine was ever sent the word `laid`. */
export function laidWordHeard(folder: string): boolean {
	return existsSync(laidWordFile(folder));
}

/** {@link laidWordHeard}, read off the thread. */
async function laidWordHeardOff(folder: string): Promise<boolean> {
	return access(laidWordFile(folder)).then(
		() => true,
		() => false,
	);
}

/**
 * Keep that this machine was sent the word `laid`, at `now`. It is
 * written once and never taken away: a machine the person's daemon
 * has reached stays one it reaches.
 */
function keepLaidWordHeard(folder: string, now = new Date()): void {
	if (laidWordHeard(folder)) return;
	mkdirSync(folder, { recursive: true });
	writeFileSync(laidWordFile(folder), `${now.toISOString()}\n`);
}

/**
 * Take the machine's word that the item `word` names is laid at the
 * person's side: whether it marked an item of this session's. Any
 * well-formed word marks this machine as sent it, whether or not its
 * key still names an item here.
 */
export function takeLaid(
	waiting: LaidWaiting,
	word: Pick<Steer, "want" | "raised">,
	now = new Date(),
): boolean {
	const { want, raised } = word;
	if (want === undefined || raised === undefined) return false;
	try {
		keepLaidWordHeard(waiting.folder, now);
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
 * machine never sent the word `laid`, before its session is told.
 *
 * This bounds a wait on a named thing, the word `laid` for the row,
 * and is no schedule: nothing is done every two minutes, and a row
 * marked inside them is told nothing. It is long enough for a
 * presence to cross a link and a daemon's word to come back.
 *
 * The telling is for one case alone: a machine the person's to-do
 * daemon has never said the word to, where no word will come for any
 * row, the row can't be drawn at their side, and nothing else wakes a
 * session at rest to say so. Once this machine is sent the word the
 * telling is silent for every session on it, and an unmarked row past
 * its two minutes is only not confirmed yet, which its session reads
 * at its next call and is woken for by nothing.
 *
 * What ends this branch for good: every machine of the person's whose
 * to-do daemon reads worker machines' presences says the word, which
 * the keeper of that daemon says once it is so. `unlaidToTell`, its
 * caller in extensions/mesh-workflow/peer/waits.ts, `unlaidTold`, the
 * item's `unlaidTold` and this bound's row in data/clocks/ are deleted
 * then, with the machine's mark if nothing else reads it.
 *
 * Known wrong until then: a machine never yet sent the word, whose
 * person's machine sleeps past the two minutes, tells its session
 * once, and the ask that session writes may stand beside the row once
 * their machine wakes and lays it. The first `laid` this machine
 * hears ends that for every later row.
 */
export const UNLAID_AFTER_MS = 2 * 60_000;

/**
 * The row for the person's say this session wrote that it is to be
 * told stands unmarked, at `now` in milliseconds, or nothing: only on
 * a worker machine (`far`) that was never sent the word, for a row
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
	if (await laidWordHeardOff(waiting.folder)) return undefined;
	const { said } = due;
	const item = { quest, id: due.id, session: owner.session };
	const tell = () => markUnlaidTold(waiting.folder, item, said, new Date(now));
	const first = waiting.locked ? waiting.locked(quest, tell) : tell();
	return first ? due : undefined;
}

/** What a session is told of the row `id` it wrote that stands unmarked. */
export function unlaidTold(id: string): string {
	return `Not confirmed at the person's side: the row ${id} this session wrote for their say is not marked laid, and their machine's to-do daemon has never said the word \`laid\` to this machine, so nothing here can tell whether they can read it. Put it to them by this session's own road, once: end this reply on a \`Needs you:\` line (\`Blocked:\` while they are away) saying what is undelivered and what ending now would leave undone, offering that this session carry on or stay resting, and saying plainly that a word typed in this session can't end it. Where this session already wrote that line, it stands word for word: write no other. Nothing ends, and the row stands for their own answer.`;
}
