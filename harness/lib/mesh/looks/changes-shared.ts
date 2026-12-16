/**
 * A quest's changes, shared between the machines its sessions ran on:
 * this machine's own said beside the quest's record, and what the
 * others said there taken in beside this machine's record.
 *
 * Each machine keeps what its own tools proposed for a quest and how
 * each change stands (own-changes.ts, own-landed.ts), and that record
 * is the machine's own state. So a quest's row on the machine its
 * person reads it on said what its sessions elsewhere spent and
 * nothing of what they merged. A pass here does two things for one
 * quest. It writes what this machine keeps to the machine's own file
 * beside the quest's record (`lib/internal/carry/shared-changes.ts`),
 * which rides to the quest's other machines. And it reads the other
 * machines' files there, keeping each change they name, and how they
 * last read it to stand, in a record beside this machine's own
 * (`saidElsewhereBeside`), which every reader of a quest's changes
 * lays over its own (`ownChanges`).
 *
 * What another machine said is kept as this machine keeps its own, a
 * file a change and its standing beside it, so a change another
 * machine last read open is asked of its host again from here on the
 * clock its own are, and what the host says replaces what the machine
 * said. A standing is taken only where it was read later than the one
 * kept, and never over one that settled the change.
 *
 * It stays another machine's word. Nothing of it is written into this
 * machine's own record, so this machine says no landing and refuses no
 * look for a change only another machine proposed, and writes none of
 * it into its own file beside the record, which would send it round
 * again as its own.
 *
 * Known thin: a machine that is gone wrote no file, so what its
 * sessions proposed is read nowhere, and a file says only what its
 * machine kept when it last wrote it. A machine says that it kept no
 * change its sessions proposed only where something there counted
 * their calls of the proposing tool, as the missions' gathering does
 * (`extensions/spend-workflow/missions-input.ts`); a sweep can't, so a
 * file from one may say nothing was proposed where a change went
 * unkept.
 */

import {
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	statSync,
} from "node:fs";
import { dirname, join } from "node:path";
import {
	keepSharedChanges,
	type SharedChange,
	type SharedChanges,
	type SharedChangesView,
	saysWhole,
	sharedChangesFrom,
} from "../../internal/carry/shared-changes.ts";
import { seatSessionsPath } from "../../internal/quest/sessions/seat-sessions.ts";
import { writeWhole } from "../../internal/write-whole.ts";
import {
	keepProposed,
	proposedFileOf,
	proposedKey,
	saidElsewhereBeside,
} from "./own-changes.ts";
import {
	changesKeptHere,
	keepStands,
	type OwnChange,
	type Stands,
} from "./own-landed.ts";

/** The most quests one sweep of a machine's record says beside their records. */
const MOST_SWEPT = 2000;

/** An owner's folder that is a quest's, rather than a session's. */
const QUEST_FOLDER = /^QEST-\d{8}-[A-Z0-9]+$/;

/** One pass over a quest's changes. */
export interface SharePass {
	/** Where this machine keeps what each quest proposed (own-changes.ts). */
	readonly ownChanges: string;
	/** The quest's folder, where this machine holds the quest. */
	readonly questDir: string;
	readonly quest: string;
	/** This machine, as its file is named. */
	readonly machine: string;
	readonly now: number;
	/** That the quest's sessions ran here, so this machine says even that it keeps none. */
	readonly ran: boolean;
	/** Whether its sessions called the proposing tool with no change kept, where known. */
	readonly unkept?: boolean;
}

/** No other machine's word of a quest. */
const NOBODY: ReadonlySet<string> = new Set();

/** Whether what lies at `path` is a folder. */
function isFolder(path: string): boolean {
	try {
		return statSync(path).isDirectory();
	} catch {
		// Gone, or unreadable: not a quest this machine holds.
		return false;
	}
}

/** Whether `said` is taken in place of `kept`: read later, and `kept` not settled. */
function takes(said: Stands, kept: Stands | undefined): boolean {
	if (kept === undefined) return true;
	if (kept.state === "merged" && kept.onTrunk === true) return false;
	return said.readAt > kept.readAt;
}

/**
 * Keep what `file` says its machine proposed for `quest`, and how each
 * change stood there, in `dir`, beside what is kept there already.
 */
function takeIn(
	dir: string,
	quest: string,
	kept: ReadonlyMap<string, OwnChange>,
	file: SharedChanges,
): void {
	const fresh = file.changes.filter((one) => !kept.has(proposedKey(one.url)));
	if (fresh.length > 0) {
		keepProposed(
			dir,
			quest,
			fresh.map((one) => one.url),
		);
	}
	for (const one of file.changes) {
		takeStanding(dir, quest, kept, one);
	}
}

/** Keep how `one` stood where its machine read it, where that is later than what is kept. */
function takeStanding(
	dir: string,
	quest: string,
	kept: ReadonlyMap<string, OwnChange>,
	one: SharedChange,
): void {
	if (one.stands === undefined) return;
	const before = kept.get(proposedKey(one.url));
	if (before !== undefined && !takes(one.stands, before.stands)) return;
	const at = before?.file ?? proposedFileOf(dir, quest, one.url);
	if (at === undefined) return;
	try {
		keepStands({ file: at }, one.stands);
	} catch {
		// Unwritable now: taken at the next pass.
	}
}

/** Take every machine's file of `view` into the record beside this machine's own. */
function takeSaid(pass: SharePass, view: SharedChangesView): void {
	if (view.from.length === 0) return;
	const dir = saidElsewhereBeside(pass.ownChanges);
	let kept: Map<string, OwnChange>;
	try {
		kept = new Map(
			changesKeptHere(dir, pass.quest).map((one) => [
				proposedKey(one.url),
				one,
			]),
		);
	} catch {
		// There and unreadable: nothing is written over it blind.
		return;
	}
	for (const file of view.from) {
		try {
			takeIn(dir, pass.quest, kept, file);
		} catch {
			// One machine's word unkept now: taken at the next pass.
		}
	}
}

/**
 * One pass over a quest's changes: this machine's own written beside
 * the quest's record where they differ from what its file says, and
 * the other machines' files there taken in. Answers the machines whose
 * file says the whole of what their sessions proposed: none where this
 * machine doesn't hold the quest. A record that can't be written or
 * read is left for the next pass, since a pass is made again on a
 * clock.
 */
export function shareQuestChanges(pass: SharePass): ReadonlySet<string> {
	if (!isFolder(pass.questDir)) return NOBODY;
	try {
		keepSharedChanges({
			questDir: pass.questDir,
			quest: pass.quest,
			machine: pass.machine,
			changes: changesKeptHere(pass.ownChanges, pass.quest),
			ran: pass.ran,
			now: pass.now,
			...(pass.unkept === undefined ? {} : { unkept: pass.unkept }),
		});
	} catch {
		// Unwritable or unreadable now: written at the next pass.
	}
	const view = sharedChangesFrom(
		pass.questDir,
		pass.quest,
		pass.machine,
		pass.now,
	);
	takeSaid(pass, view);
	return new Set(view.from.filter(saysWhole).map((one) => one.machine));
}

/** The file that says which UTC day a machine's record was last swept. */
function sweptFile(ownChanges: string): string {
	return `${ownChanges}.swept`;
}

/** A moment's UTC day, as a sweep's mark keeps it. */
function dayOf(now: number): string {
	return new Date(now).toISOString().slice(0, 10);
}

/** The quests among the folders of `dir`, or none where it can't be listed. */
function questsIn(dir: string): string[] {
	try {
		return readdirSync(dir).filter((name) => QUEST_FOLDER.test(name));
	} catch {
		// Not there yet, or unreadable: no quest is known by it.
		return [];
	}
}

/**
 * Every quest this machine has something to say of: each it keeps a
 * record of what it proposed for, and each whose sessions it keeps
 * beside the quest's README, as a cloud machine does
 * (`lib/internal/quest/sessions/seat-sessions.ts`), so a quest whose
 * sessions here proposed nothing has that said too.
 */
function questsToSay(sweep: Sweep): string[] {
	const ran = questsIn(sweep.quests).filter((quest) =>
		existsSync(seatSessionsPath(join(sweep.quests, quest), sweep.machine)),
	);
	return [...new Set([...questsIn(sweep.ownChanges), ...ran])].sort();
}

/** A sweep of everything a machine keeps. */
export interface Sweep {
	/** Where this machine keeps what each quest proposed. */
	readonly ownChanges: string;
	/** The folder of this machine's quests, a folder a quest. */
	readonly quests: string;
	readonly machine: string;
	readonly now: number;
}

/**
 * Once a UTC day a machine, make a pass over every quest this machine
 * keeps changes for or keeps sessions of, so what it kept before its
 * harness wrote any file, and what a quest with no session left here
 * proposed, is said beside its quest's record too. Answers how many
 * quests it passed over; none
 * where the day's sweep was already made, by this session or another.
 * The day is marked before the sweep, so two sessions starting at once
 * make one between them at the most times, and a sweep cut short is
 * made again the next day.
 */
export function shareEveryQuests(sweep: Sweep): number {
	const mark = sweptFile(sweep.ownChanges);
	const day = dayOf(sweep.now);
	try {
		if (readFileSync(mark, "utf8").trim() === day) return 0;
	} catch {
		// Never swept, or the mark unreadable: swept now.
	}
	const quests = questsToSay(sweep).slice(0, MOST_SWEPT);
	if (quests.length === 0) return 0;
	try {
		mkdirSync(dirname(mark), { recursive: true });
		writeWhole(mark, `${day}\n`);
	} catch {
		// The day can't be marked, so every session would sweep: none does.
		return 0;
	}
	for (const quest of quests) {
		shareQuestChanges({
			ownChanges: sweep.ownChanges,
			questDir: join(sweep.quests, quest),
			quest,
			machine: sweep.machine,
			now: sweep.now,
			ran: true,
		});
	}
	return quests.length;
}
