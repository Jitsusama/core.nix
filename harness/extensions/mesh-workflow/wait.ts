/**
 * mesh_wait: say what this session's quest has waiting on its person,
 * and say when it no longer waits.
 *
 * One call in place of each quest writing its file by hand with a
 * shell script: it keeps the item where the launcher's Needs You reads
 * it (lib/mesh/waiting.ts). The file is the record and outlives the
 * session. It is not said in presence as a want: the session carries
 * on while he does it, so it is still free to answer its peers, and a
 * want there was a second notice of what Needs You already showed.
 *
 * Every item says how it will be known done, so it clears itself: the
 * desktop's daemon runs its check or hears its signal and says so in
 * its verdicts, which this side applies as the session starts and as
 * each run ends. Until the daemon has written any, the session judges
 * its own checks (peer/own-checks.ts) and nothing hears a signal, so
 * the answer says the owner moves such an item on itself: on 31
 * October QGB4ON's item waiting on a switch stayed not ready past that
 * switch, read as a fault in how commits compare. On a machine made
 * to run sessions, where no daemon ever will, the session hears a
 * switch to a commit itself (peer/own-signals.ts).
 */

import { existsSync } from "node:fs";
import { NO_RAISING } from "../../lib/internal/session/wants.ts";
import { flowFolder } from "../../lib/mesh/own-flow.ts";
import type { Peer } from "../../lib/mesh/peer.ts";
import { isOwnEndRow, keepSaid } from "../../lib/mesh/remains.ts";
import { type Steer, TO_DO_WANT } from "../../lib/mesh/steer.ts";
import { isFromPerson } from "../../lib/mesh/steer-who.ts";
import {
	addWaiting,
	applyVerdicts,
	claimEnded,
	isKnowing,
	type Knowing,
	markOwner,
	type Owner,
	SETTLED_OPENS,
	settleWaiting,
	type Verdict,
	verdictsFile,
	verdictsIn,
	verdictsOff,
	type WaitingItem,
	waitingKnown,
	waitingOf,
	waitingOff,
	withVerdicts,
} from "../../lib/mesh/waiting.ts";
import { isLaid } from "../../lib/mesh/waiting-laid.ts";
import { judgingOwn, type OwnJudging } from "./peer/own-checks.ts";
import { type HearsSignal, hearsItself } from "./peer/own-signals.ts";
import { firstRaising, type SaidAgain } from "./tools/wait-first-raised.ts";

/** Where what waits on the person is kept, and whose it is here. */
export interface Waiting {
	/** The folder of every quest's file, which the launcher reads. */
	readonly folder: string;
	/** The quest this session has loaded, if any. */
	quest(): string | undefined;
	/** This session's window, by its exact title, if it has one. */
	window(): string | undefined;
	/** This session, as an item it raises names it. */
	owner?(): Owner | undefined;
	/** The fence this session's commands run in, by name, or "" for none. */
	fence?(): string;
	/**
	 * What hears, for this session's own items, a signal no daemon
	 * hears on this machine (peer/own-signals.ts): left out where a
	 * desktop's daemon would, or nothing does.
	 */
	readonly hears?: HearsSignal;
	/**
	 * Run a change to a quest's file under that quest's lock, so two
	 * sessions on one quest never each drop the other's item. Left out,
	 * the change runs as it is.
	 */
	locked?<T>(quest: string, change: () => T): T;
	/**
	 * Told what waits after this session changed it itself, so its own
	 * settling is never told back to it as news (see watchSettling).
	 */
	heard?(items: readonly WaitingItem[]): void;
}

/** What this session raised, watched for something else settling it. */
export interface SettleWatch {
	/** Take what waits now as known, since this session wrote it. */
	heard(items: readonly WaitingItem[]): void;
	/**
	 * What it raised that settled since it last looked, applying the
	 * daemon's verdicts first. The first look only learns what waits.
	 */
	settled(): WaitingItem[];
	/**
	 * What {@link settled} answers, read off the thread, for a host's
	 * clock: it writes, under the quest's lock, only when a verdict
	 * changes something. It answers nothing while another look runs, or
	 * when the quest or what is known moved while it read, so the next
	 * tick looks again.
	 */
	settledOff(): Promise<WaitingItem[]>;
	/** Whether anything it raised still waits. */
	watching(): boolean;
	/** Its own checks, judged where nothing else judges them. */
	readonly own?: OwnJudging;
}

/**
 * Watch this session's own items for the daemon or the person settling
 * them. Verdicts were applied only as a session started or a run ended,
 * so a session that ended its run Blocked on the person never heard he
 * had done it: since 8 November two sat 32.6 and 14.8 hours so (QCXZEB,
 * 9 November). Items another session raised are its own to hear.
 */
export function watchSettling(waiting: Waiting): SettleWatch {
	let known: { quest: string; items: Map<string, WaitingItem> } | undefined;
	// Bumped by each take, so a read off the thread knows it was overtaken.
	let takes = 0;
	let reading = false;
	const take = (quest: string, items: readonly WaitingItem[]) => {
		const owner = waiting.owner?.();
		const mine = owner
			? items.filter((one) => one.owner?.session === owner.session)
			: [];
		known = { quest, items: new Map(mine.map((one) => [one.id, one])) };
		takes += 1;
	};
	const seen = (quest: string, items: readonly WaitingItem[]) => {
		const before = known;
		take(quest, items);
		// Another quest's items left with the quest, not with the person.
		if (!before || before.quest !== quest) return [];
		return [...before.items.values()].filter(
			(one) => !known?.items.has(one.id),
		);
	};
	// What waits, as the daemon's verdicts leave it, and whether they
	// change it, so a tick tells what its own write settles.
	const readOff = async (quest: string) => {
		const items = await waitingOff(waiting.folder, quest);
		if (items.length === 0) return { items, changed: false };
		const verdicts = await verdictsOff(verdictsFile(waiting.folder));
		return withVerdicts(quest, items, verdicts);
	};
	return {
		heard(items) {
			const quest = waiting.quest();
			if (quest) take(quest, items);
		},
		settled() {
			const quest = waiting.quest();
			if (!quest) return [];
			settleFromVerdicts(waiting);
			return seen(quest, waitingOf(waiting.folder, quest));
		},
		async settledOff() {
			const quest = waiting.quest();
			if (!quest || reading) return [];
			reading = true;
			const at = takes;
			try {
				const read = await readOff(quest);
				if (waiting.quest() !== quest || takes !== at) return [];
				// A verdict changes something: written whole, under the lock, and
				// told as it leaves what waits, with no read after to overtake it.
				// Anything else written meanwhile is read at the next tick.
				if (read.changed) settleFromVerdicts(waiting);
				return seen(quest, read.items);
			} finally {
				reading = false;
			}
		},
		watching: () => (known?.items.size ?? 0) > 0,
		own: judgingOwn(waiting),
	};
}

/** What a session is told when what it raised for the person settles. */
export function settledText(items: readonly WaitingItem[]): string {
	const named = items.map((one) => `${one.id} (${one.title})`).join(", ");
	return `${SETTLED_OPENS}${named}. A check or the desktop found ${items.length === 1 ? "it" : "them"} done, or the person cleared ${items.length === 1 ? "it" : "them"}. Carry on with what waited on ${items.length === 1 ? "it" : "them"}.`;
}

/**
 * Apply the daemon's verdicts to this session's quest, as a session
 * starts and as each run ends, settling what is done and marking what
 * is ready.
 */
export function settleFromVerdicts(waiting: Waiting, now = new Date()): void {
	const quest = waiting.quest();
	if (!quest) return;
	if (waitingOf(waiting.folder, quest).length === 0) return;
	const verdicts = verdictsIn(verdictsFile(waiting.folder));
	if (verdicts.size === 0) return;
	const apply = () => applyVerdicts(waiting.folder, quest, verdicts, now);
	if (waiting.locked) waiting.locked(quest, apply);
	else apply();
}

/** What mesh_wait is given. */
export interface WaitParams extends SaidAgain {
	readonly id: string;
	readonly title?: string;
	readonly why?: string;
	readonly minutes?: number;
	readonly when?: string;
	readonly ready?: boolean;
	readonly done?: boolean;
	readonly doneWhen?: unknown;
	readonly readyWhen?: unknown;
	readonly at?: string;
	readonly deadline?: string;
	readonly machine?: string;
	readonly steps?: readonly string[];
}

/** What mesh_wait says, and whether it wrote anything. */
export interface WaitOutcome {
	readonly text: string;
	/**
	 * What it answers instead on a worker machine, where the item is
	 * written and nothing confirms it is at the person's side: where
	 * their steward was told of the item as it stands, and where nobody
	 * was. Neither says it is kept, which is said only of what is
	 * confirmed there.
	 */
	readonly far?: { readonly relayed: string; readonly unreached: string };
	readonly items: readonly WaitingItem[];
	readonly written: boolean;
	/** The item it kept, and whether one of its name waited before it. */
	readonly kept?: { readonly item: WaitingItem; readonly again: boolean };
	/** The item it settled. */
	readonly settled?: WaitingItem;
}

/**
 * Say whether this session still runs for what it raised: ended as it
 * ends, so the launcher doesn't send the person into a session that's
 * gone, and running again as it starts, when it also takes up what its
 * quest has waiting from a session that ended, so the launcher sends
 * the person here. A file that can't be written now is told at the
 * next start or end.
 */
export function markOwnerRunning(waiting: Waiting, running: boolean): void {
	const quest = waiting.quest();
	const owner = waiting.owner?.();
	if (!quest || !owner) return;
	try {
		const change = () => {
			markOwner(waiting.folder, quest, owner.session, !running);
			if (running) claimEnded(waiting.folder, quest, owner);
		};
		if (waiting.locked) waiting.locked(quest, change);
		else change();
	} catch {
		// Said again at this session's next start or end.
	}
}

/**
 * What an item's answer says on a worker machine where its steward was
 * told nothing of it. On 13 December a session heading its own quest
 * on a worker machine laid two that no launcher read and no steward
 * was told of, for six hours, each answered "The launcher shows it in
 * Needs You now".
 */
function unreachedSaid(ready: boolean): string {
	return `The person's steward was told nothing of it as it now stands, and nothing confirms it is at the person's side: ${ready ? "" : "once it is ready, "}lay it with show_person (load it with tool_search) and its choices, in one look with all else that is open, since their list shows one look of a session at a time. Settle this one with done: true.`;
}

/**
 * What an item's answer says on a worker machine where its steward was
 * told of it. The steward's line is a courtesy and confirms nothing: on
 * 17 December two sessions on worker machines were each answered that
 * a row reached the person through their steward, and none stood at
 * the person's side.
 */
const RELAYED =
	"The person's steward was told of it, and nothing confirms it is at the person's side. Settle it with done: true once it no longer waits.";

/**
 * What an item's answer says first on a worker machine where it is
 * said again and its last saying was marked laid at the person's side
 * (lib/mesh/waiting-laid.ts): the mark was that saying's, so this one
 * is unconfirmed until their machine's daemon says the word for it.
 */
const LAID_BEFORE =
	"As it was last said it stood laid at the person's side, by the word of their machine's to-do daemon; said anew, this saying is not confirmed there until that daemon says so again.";

/**
 * What such an item's answer says where its steward was told nothing
 * of it as it now stands. It names no look to lay: the daemon that
 * laid it reads this saying by the same road, and a look beside it
 * would be a second row for one thing.
 */
const LAID_BEFORE_UNREACHED =
	"The person's steward was told nothing of it as it now stands. Settle it with done: true once it no longer waits.";

/** The number `was` was last said under: none where its file has none. */
function sayings(was: WaitingItem | undefined): number {
	const said = was?.said;
	return typeof said === "number" && Number.isSafeInteger(said) && said > 0
		? said
		: 0;
}

/**
 * Say in `peer`'s presence what it has waiting on the person for the
 * quest it has loaded, as the file keeps it now: as it starts, at each
 * tick of its looks' clock and as it changes one itself, so a launcher
 * on another machine lists what a session there raised.
 */
export function sayToDos(
	waiting: Waiting,
	peer: Pick<Peer, "session" | "setToDos">,
): void {
	const quest = waiting.quest();
	const held = quest ? waitingKnown(waiting.folder, quest) : [];
	// A file that can't be read says nothing new: what was said stands.
	if (held === undefined) return;
	// Its own: its presence says those of its loaded quest alone.
	peer.setToDos(held.filter((one) => one.owner?.session === peer.session));
}

/**
 * Why the person's list says an answer no to-do took was lost: true
 * of one said again since, settled, or another's, where the words for
 * an ask that left would say nothing waits.
 */
export const TO_DO_ANSWER_LOST =
	"it no longer waits as it was said when this answer was given, so nothing took it; where it still waits, it is listed as it now reads";

/** Why his list says so of one whose taking failed. */
export const TO_DO_UNWRITTEN =
	"its session couldn't write the answer down, so nothing took it; it still waits";

/** What the window says of an answer no to-do took, and `why`. */
export const toDoGone = (why: string): string =>
	`An answer from outside this window came for something waiting on the person: ${why}.`;

/**
 * Take an answer from away that names a to-do this session's presence
 * said: `done` settles it and `ready` marks it ready, as the desktop's
 * verdict would. Only an item still this session's, of the quest it
 * has loaded and last said under the number the answer names, so an
 * answer to an earlier saying, or to what another holds, changes
 * nothing. A machine's finding is taken only for what the item says a
 * machine can know: what waits on the person's own word is his alone
 * to settle. Answers whether it was taken. The session hears of what
 * settled as it does of a verdict's, at its settle clock's next look.
 *
 * The person's done is taken too for an item whose session ended, by
 * the session that has its hypha loaded now, as a start takes such an
 * item up (claimEnded): their answer was handed to nobody while the
 * session they gave it for was gone, and it is read by the one that
 * holds the hypha next. Only their done, at the saying they answered:
 * a ready, a machine's finding or another saying of it changes
 * nothing, and an item whose session runs stays that session's.
 */
export function answerToDo(
	waiting: Waiting,
	answer: Pick<Steer, "want" | "given" | "raised" | "from">,
	now = new Date(),
): boolean {
	const quest = waiting.quest();
	const owner = waiting.owner?.();
	const opens = `${TO_DO_WANT}${quest}:`;
	const { want, given } = answer;
	const state = given && "value" in given ? given.value : undefined;
	if (!quest || !owner || !want?.startsWith(opens)) return false;
	if (state !== "done" && state !== "ready") return false;
	const id = want.slice(opens.length);
	const change = () => {
		const held = waitingOf(waiting.folder, quest);
		const his = isFromPerson(answer.from);
		const left = (one: WaitingItem) =>
			his && state === "done" && one.owner?.state === "ended";
		const was = held.find(
			(one) =>
				one.id === id && (one.owner?.session === owner.session || left(one)),
		);
		// An item from before sayings were numbered answers to an answer
		// that names none. A number that is none, as the inbox reads one,
		// names no saying of any item.
		if (!was || answer.raised === NO_RAISING) return false;
		if (sayings(was) !== (answer.raised ?? 0)) return false;
		const knowing = state === "done" ? was.doneWhen : was.readyWhen;
		if (!his && (!isKnowing(knowing) || "by" in knowing)) return false;
		const own = was.owner?.session === owner.session;
		// Their word on the row a session's own end laid is their say on
		// that end, kept before the row goes: thrown where it can't be,
		// so their list says the answer was not written and it still waits.
		// A row an ended session's end laid is no say on this session's end.
		const says = own && his && state === "done" && isOwnEndRow(id);
		if (says && !keepSaid(flowFolder(), owner.session, now.toISOString())) {
			throw new Error("the person's say could not be kept");
		}
		// Known to the settle watch before it goes, so the session is told
		// of it at the watch's next look, whoever raised it first.
		// One taken from a session that ended is known as this session's.
		waiting.heard?.(
			own ? held : held.map((one) => (one === was ? { ...one, owner } : one)),
		);
		// Timed by this session's clock, not by one the answer names.
		const verdict: Verdict = { state, at: now.toISOString() };
		const found = new Map([[`${quest}:${id}`, verdict]]);
		applyVerdicts(waiting.folder, quest, found, now);
		return true;
	};
	return waiting.locked ? waiting.locked(quest, change) : change();
}

/**
 * Which to-do of the hypha this session has loaded the person marked
 * done that nothing here holds, by its id, or nothing where the answer
 * is another's, names another hypha or no saying, or its item is held.
 * A session that ended on another machine kept its item there, so the
 * person's done on it comes to the session that loads its hypha next
 * with no item to settle; their done on one this session settled
 * itself as they pressed reads the same. Either is theirs to be read,
 * not lost.
 */
export function unheldAnswer(
	waiting: Waiting,
	answer: Pick<Steer, "want" | "given" | "raised" | "from">,
): string | undefined {
	const quest = waiting.quest();
	const opens = `${TO_DO_WANT}${quest}:`;
	const { want, given } = answer;
	const done = given && "value" in given && given.value === "done";
	if (!quest || !waiting.owner?.() || !want?.startsWith(opens))
		return undefined;
	if (!done || !isFromPerson(answer.from)) return undefined;
	if (answer.raised === NO_RAISING) return undefined;
	const id = want.slice(opens.length);
	const held = waitingOf(waiting.folder, quest).some((one) => one.id === id);
	return id && !held ? id : undefined;
}

/**
 * What a session is told of the person's done on a to-do it doesn't
 * hold. An answer carries the to-do's id and none of its words, so the
 * session is sent to the hypha's record for what waited on it.
 */
export function unheldText(id: string): string {
	return `The person marked done a to-do of this hypha, ${id}, that this session doesn't hold: an earlier session of the hypha raised it and has ended, or this session settled it as they answered. It comes to this session as the one that extends the hypha now. The hypha's record says what waited on it: find that there and carry on with it.`;
}

/**
 * The signals only a daemon on an item's own machine could hear, a
 * sign-in among them: whether anything writes one there can't be told
 * from here.
 */
const HEARD_THERE = /^(?:file:|device:|switch:|signin:)/;

/**
 * Why an item raised on a machine no launcher reads would never clear
 * by the signal it names, or nothing where it would: the person's own
 * machine judges, of a signal, only its own boot, switch and sign-in,
 * and only for an item that names it. A switch to a commit is no such
 * signal where the session `hears` one itself.
 */
function unheardFar(params: WaitParams, hears: boolean): string | undefined {
	const signals = [params.doneWhen, params.readyWhen]
		.flatMap((knowing) =>
			isKnowing(knowing) && "signal" in knowing ? [knowing.signal] : [],
		)
		.filter((signal) => !(hears && hearsItself(signal)));
	const there = signals.find((signal) => HEARD_THERE.test(signal));
	if (there) {
		const itself = hears
			? ' signal: "switch:<commit>", which this session hears itself, or'
			: "";
		return `Nothing was kept: nothing hears ${there} for an item raised on this machine, since no desktop's daemon runs here and the person's own machine judges for such an item only its own boot or plain switch. For a fact of this machine give a check that succeeds once it is so, which this session runs itself; else${itself} signal: "boot" or "switch" with the person's machine named, or by: "person".`;
	}
	if (signals.length > 0 && !params.machine?.trim()) {
		return `Nothing was kept: an item that waits on ${signals[0]} names no machine, and the person's own machine judges a boot or a switch only for an item that names it. Say which with machine, by the name that machine's node gives it (one that names this machine is judged by nothing), or give a check, or by: "person".`;
	}
	return undefined;
}

/**
 * What mesh_wait does with what a session asks of it: as
 * {@link waitOnPerson}, but never under the name of a row a session's
 * own end lays, which only that end lays or takes back.
 */
export function waitAsked(
	waiting: Waiting,
	params: WaitParams,
	far = false,
): WaitOutcome {
	return isOwnEndRow(params.id)
		? refused(
				"Nothing was kept: that name is of the row a session's own end lays for the person's say, which only mesh_end on its own address lays or takes back. Name the item otherwise.",
			)
		: waitOnPerson(waiting, params, far);
}

/**
 * Add, replace or settle one item; `far` on a machine no launcher
 * reads, where a signal nothing would hear for it keeps nothing.
 */
export function waitOnPerson(
	waiting: Waiting,
	params: WaitParams,
	far = false,
	now = new Date(),
): WaitOutcome {
	const quest = waiting.quest();
	if (!quest) {
		return refused(
			"Nothing was kept: what waits on the person is kept under a hypha, and this session extends none. Tell the person in your reply instead.",
		);
	}
	const id = params.id.trim();
	if (id === "")
		return refused("Name the item with `id`, so it can be settled later.");
	const locked = <T>(change: () => T): T =>
		waiting.locked ? waiting.locked(quest, change) : change();
	if (params.done) {
		const settled = locked(() => {
			const held = waitingOf(waiting.folder, quest);
			const was = held.find((one) => one.id === id);
			return was
				? { items: settleWaiting(waiting.folder, quest, id, now), was }
				: { items: held, was };
		});
		if (!settled.was) {
			return {
				text: `Nothing named ${id} waits for ${quest}; nothing changed.`,
				items: settled.items,
				written: false,
			};
		}
		const items = settled.items;
		waiting.heard?.(items);
		return {
			text: `${id} no longer waits on the person. ${remaining(items)}`,
			items,
			written: true,
			settled: settled.was,
		};
	}
	const missing = (["title", "why"] as const).filter(
		(field) => !params[field]?.trim(),
	);
	if (missing.length > 0 || params.minutes === undefined) {
		const all = [
			...missing,
			...(params.minutes === undefined ? ["minutes"] : []),
		];
		return refused(
			`Nothing was kept: an item needs ${all.join(", ")}, so the person can tell what it is, why it is his and how long it takes.`,
		);
	}
	if (!Number.isInteger(params.minutes) || params.minutes < 0) {
		return refused(
			`Nothing was kept: minutes is a whole number of minutes, not ${params.minutes}.`,
		);
	}
	if (!isKnowing(params.doneWhen)) {
		return refused(
			`Nothing was kept: say how it will be known done, so it clears itself, with doneWhen as one of ${KNOWING}.`,
		);
	}
	if (params.readyWhen !== undefined && !isKnowing(params.readyWhen)) {
		return refused(
			`Nothing was kept: readyWhen, when given, is one of ${KNOWING}; leave it out when he can do it now.`,
		);
	}
	const hears = waiting.hears !== undefined;
	const unheard = far ? unheardFar(params, hears) : undefined;
	if (unheard) return refused(unheard);
	const signin = [params.doneWhen, params.readyWhen].find(awaitsSignin);
	if (signin) {
		return refused(
			`Nothing was kept: nothing says ${signin.signal} yet, since the desktop's daemon hears a sign-in only once something writes ~/.local/state/mission/signins/<service>, and nothing does, so the item would never clear. Give a check that succeeds once he is signed in, or by: "person".`,
		);
	}
	const badTime = (["at", "deadline"] as const).find(
		(field) =>
			params[field] !== undefined && Number.isNaN(Date.parse(params[field])),
	);
	if (badTime) {
		return refused(
			`Nothing was kept: ${badTime} is a time, such as 2026-10-31T09:00:00-04:00, not ${params[badTime]}.`,
		);
	}
	const first = firstRaising(params, id, quest, waiting.folder, now);
	if (first !== undefined && "refused" in first) return refused(first.refused);
	const steps = (params.steps ?? []).map((step) => step.trim());
	if (steps.some((step) => step === "")) {
		return refused("Nothing was kept: a step is a few words, never empty.");
	}
	// Joel, 8 November: "I have no clue what to act on or even how." An
	// item opens in a drawer of its own, so it has to say how.
	if (steps.length === 0) {
		return refused(
			"Nothing was kept: give the steps he takes, a few words each, so he can act on it without opening this session.",
		);
	}
	const doneWhen: Knowing = params.doneWhen;
	const readyWhen = isKnowing(params.readyWhen) ? params.readyWhen : undefined;
	const window = waiting.window();
	const machine = params.machine?.trim();
	const owner = waiting.owner?.();
	const fenceNow = waiting.fence?.() ?? "";
	const { before, items, item, wasLaid } = locked(() => {
		const before = waitingOf(waiting.folder, quest);
		const was = before.find((one) => one.id === id);
		const wasLaid = was !== undefined && isLaid(was);
		const item: WaitingItem = {
			id,
			title: (params.title ?? "").trim(),
			why: (params.why ?? "").trim(),
			minutes: params.minutes ?? 0,
			...(params.when?.trim() ? { when: params.when.trim() } : {}),
			window: window ?? null,
			quest,
			ready: params.ready ?? readyWhen === undefined,
			doneWhen,
			...(readyWhen ? { readyWhen } : {}),
			...(params.at ? { at: params.at } : {}),
			...(params.deadline ? { deadline: params.deadline } : {}),
			...(window || machine
				? {
						where: {
							...(machine ? { machine } : {}),
							...(window ? { window } : {}),
						},
					}
				: {}),
			steps,
			...(owner
				? { owner, wrote: { session: owner.session, fence: fenceNow } }
				: {}),
			// Its ask's first raising, where it says again another's item
			// and is new: the person's word on one that stands holds only
			// while its time does, so that one keeps the time it bore.
			raisedAt: was?.raisedAt ?? first?.at ?? now.toISOString(),
			...((first?.of ?? was?.saysAgain)
				? { saysAgain: first?.of ?? was?.saysAgain }
				: {}),
			// Its time, so a settle and a raise again give no number twice.
			said: Math.max(sayings(was) + 1, now.getTime()),
			checkedAt: now.toISOString(),
		};
		const items = addWaiting(waiting.folder, item, now);
		return { before, item, items, wasLaid };
	});
	waiting.heard?.(items);
	const replaced = before.some((one) => one.id === id);
	const waitsFirst = item.ready ? undefined : readyWhen;
	const unjudged = existsSync(verdictsFile(waiting.folder))
		? ""
		: unjudgedOf(waitsFirst, doneWhen, hears);
	// Said where its steward was told nothing too: the session hears it.
	const heard = hears ? heardItselfSaid(waitsFirst, doneWhen) : "";
	// The time kept, which is the item's own where it stood already.
	const since =
		first === undefined
			? ""
			: item.raisedAt === first.at
				? ` ${first.said}`
				: ` It waits since ${item.raisedAt} as before: an item that stands keeps its time, since the person's word on it holds only while that time does. That it says again ${first.of}, first raised at ${first.at}, was kept beside it. Say that time in its why where the person should read it.`;
	const what = `as waiting on the person: ${item.title} (${item.minutes} min).${since}`;
	const head = `${replaced ? "Replaced" : "Kept"} ${id} ${what}`;
	// Written is all that is known of it where no launcher reads the file.
	const wrote = `Wrote ${id}${replaced ? " anew" : ""} on this machine ${what}`;
	return {
		text: `${head} The launcher shows it${item.ready ? " in Needs You now, since it is ready" : " under Later until it is ready"}, and it clears itself once ${saidOf(doneWhen)}. Settle it sooner with done: true.${unjudged}`,
		far: wasLaid
			? {
					relayed: `${wrote} ${LAID_BEFORE} ${RELAYED}${unjudged}`,
					unreached: `${wrote} ${LAID_BEFORE} ${LAID_BEFORE_UNREACHED}${heard}`,
				}
			: {
					relayed: `${wrote} ${RELAYED}${unjudged}`,
					unreached: `${wrote} ${unreachedSaid(item.ready)}${heard}`,
				},
		items,
		written: true,
		kept: { item, again: replaced },
	};
}

/** The forms doneWhen and readyWhen take, as a refusal says them. */
const KNOWING =
	'{check: "<a command that succeeds once it is so, stopped after 90 seconds>"}, {signal: "boot" | "switch" | "switch:<core commit, or past it>" | "device:<name>" | "file:<absolute path>"}, or {by: "person"} where nothing else can tell';

/**
 * Whether a doneWhen or readyWhen waits on a sign-in. The daemon hears
 * one only from a file under ~/.local/state/mission/signins that nothing
 * writes yet (FEH1HE, 9 November), so such an item would never clear.
 * Items already kept with one still read, and wait for the person.
 */
function awaitsSignin(
	knowing: unknown,
): knowing is { readonly signal: string } {
	return (
		isKnowing(knowing) &&
		"signal" in knowing &&
		knowing.signal.startsWith("signin:")
	);
}

/** Whether `knowing` is a signal its item's own session hears. */
const itself = (knowing: Knowing | undefined) =>
	knowing !== undefined && "signal" in knowing && hearsItself(knowing.signal);

/**
 * What an item's answer says of a switch to a commit its own session
 * hears (peer/own-signals.ts), or nothing where it waits on none.
 */
function heardItselfSaid(
	readyWhen: Knowing | undefined,
	doneWhen: Knowing,
): string {
	return itself(readyWhen) || itself(doneWhen)
		? " No desktop's daemon hears a switch here, so this session asks its node what each machine the person works at is built from, and the commit's host whether that build is the commit or past it, while it runs: as it starts, as each run of it ends and on its clock between. An item that names a machine is held to that machine; one that names none is heard once any of them is built so. Once this session has ended nothing hears it: say the item again from the session that takes it up, or settle it with done: true."
		: "";
}

/**
 * What stands in for the desktop's daemon while it judges nothing: the
 * session runs a check itself (peer/own-checks.ts), and a signal, which
 * nothing hears, is the owner's to say: again with ready: true once it
 * is ready, and done: true once it is done. Nothing for what only the
 * person says. A switch to a commit is the session's own to hear
 * where it `hears` one (peer/own-signals.ts), as a check is to run.
 */
function unjudgedOf(
	readyWhen: Knowing | undefined,
	doneWhen: Knowing,
	hears: boolean,
): string {
	const waits = (kind: "check" | "signal", knowing: Knowing | undefined) =>
		knowing !== undefined && kind in knowing && !(hears && itself(knowing));
	const heard = hears ? heardItselfSaid(readyWhen, doneWhen) : "";
	const own =
		waits("check", readyWhen) || waits("check", doneWhen)
			? `${heard} No desktop's daemon judges checks here, so this session runs its own while it runs: as it starts, as each run of it ends and on its clock between. Once it has ended nothing judges them: say the item again from the session that takes it up, or settle it with done: true.`
			: heard;
	const moves = [
		...(waits("signal", readyWhen)
			? ["say it again with ready: true once it is"]
			: []),
		...(waits("signal", doneWhen)
			? ["settle it with done: true once it is done"]
			: []),
	];
	return moves.length === 0
		? own
		: `${own} Nothing hears signals yet, since the desktop's daemon hasn't written its verdicts, so ${moves.join(", and ")}.`;
}

/** How an item will be known done, in a few words. */
function saidOf(knowing: Knowing): string {
	if ("check" in knowing) return `\`${knowing.check}\` succeeds`;
	if ("signal" in knowing) return `the desktop sees ${knowing.signal}`;
	return "the person says it is done";
}

function remaining(items: readonly WaitingItem[]): string {
	return items.length === 0
		? "Nothing else waits on him from this hypha."
		: `Still waiting: ${items.map((one) => one.id).join(", ")}.`;
}

function refused(text: string): WaitOutcome {
	return { text, items: [], written: false };
}
