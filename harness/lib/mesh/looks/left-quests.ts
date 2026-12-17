/**
 * The net for a quest with no session left, whose changes nobody
 * reads, so a merge of one would never be heard.
 *
 * A quest's changes are read from their hosts by its own sessions
 * (own-landed.ts), and one found on trunk that nobody said landed is
 * said by the session that read it (untold.ts). A quest whose
 * sessions have all ended has nobody to do either, and its changes
 * are the ones that merge late: put up, left for another person's
 * review, and merged days after the session that proposed them went.
 * Sending every such quest's landing through one cell would make that
 * cell the road for all of them (Joel, 22 November: "you cannot be
 * the funnel"), so each machine's sessions take the turn instead, in
 * code alone: no model's turn, and no word laid in the conversation
 * of the session whose host does the asking.
 *
 * What bounds it (Joel: "protect against thundering herds"): one turn
 * a machine each ten minutes, taken by one session alone; a turn asks
 * the hosts of at most five quests' changes, the quest asked longest
 * ago first, each in one query of GitHub for at most fifty changes
 * and a read apiece of at most ten on other hosts. A quest is
 * in the rotation while a change it put up in the last thirty days is
 * not yet merged onto trunk or closed, or one found on trunk is still
 * to be judged; a quest's folder nothing was written in for thirty
 * days isn't opened at all. A quest with nothing due to ask takes
 * none of a turn's five places. Judging asks no host, so every quest
 * in the rotation is judged each turn.
 *
 * Only a quest no session of which is heard on any machine is taken,
 * a parked one counting as none, since a parked session reads
 * nothing. Its landing is kept straight into the machine's history,
 * under no session's name and by the change and the commit it landed
 * as, so a reader that folds two machines' histories by key shows one
 * landing where both read the merge. It is marked as kept with no
 * session left, apart from a merge a session made and told nothing
 * of, and where nobody left a line for it, it says only that and how
 * it is undone.
 *
 * What it can't tell: a session two links away is heard with no word
 * of its quest, so a quest whose only session is there reads as left;
 * and a merge a tool made and said on another machine as a squash or
 * a rebase is in no history here, so it is kept here once more, as
 * merged with no session left.
 */

import {
	readdirSync,
	readFileSync,
	rmSync,
	statSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { landingFrom } from "../../internal/session/landings.ts";
import { writeWhole } from "../../internal/write-whole.ts";
import { type KeptLanding, kept } from "../landing-history.ts";
import { ownerFolder, proposedKey, questsKept } from "./own-changes.ts";
import { changesKeptHere, dueToAsk, type OwnChange } from "./own-landed.ts";
import { awaitsJudging, type SaidLanding } from "./untold.ts";

/** How often, at most, a machine takes a turn at its left quests. */
export const LEFT_TURN_MS = 10 * 60_000;

/** The most quests whose hosts one turn asks. */
export const LEFT_QUESTS_A_TURN = 5;

/** How long past its proposal a change still open keeps its quest asked about. */
export const LEFT_ASKED_FOR_MS = 30 * 24 * 60 * 60_000;

/**
 * The letters of a commit's id said to the person: as many as its
 * host's pages show, which keeps the line within what a landing's
 * line may run to. The landing keeps the id whole beside it.
 */
const COMMIT_SAID = 7;

/** A turn's mark, in the folder of every quest's record, named for its ten minutes. */
const TURN = /^\.left-turn-(\d+)$/;

/** The file, in a quest's folder, that says when the net last asked about it. */
const ASKED = ".left-asked";

/**
 * When the turn `name` marks was taken: what it wrote, else the start
 * of the ten minutes it is named for. A time ahead of `now`, as a
 * clock set back leaves, reads as long ago, so it holds no turn back.
 */
function turnTakenAt(dir: string, name: string, now: number): number {
	let at = Number(TURN.exec(name)?.[1]) * LEFT_TURN_MS;
	try {
		const wrote = Number(readFileSync(join(dir, name), "utf8"));
		if (Number.isFinite(wrote) && wrote > 0) at = wrote;
	} catch {
		// Being written, or gone: its name says its ten minutes.
	}
	return at > now ? 0 : at;
}

/**
 * The marks of the turns taken, as the folder of every quest's record
 * holds them; or nothing where this machine keeps no such folder.
 */
function turnMarks(dir: string): string[] | undefined {
	try {
		return readdirSync(dir).filter((name) => TURN.test(name));
	} catch {
		// No quest here ever put up a change: there is no record to read.
		return undefined;
	}
}

/**
 * Whether this machine's turn at its left quests is due at `now`:
 * none was taken within {@link LEFT_TURN_MS}. It takes nothing, so a
 * session can look before it reads who is there. No turn is due on a
 * machine that keeps no record of any quest's changes, which has no
 * quest to ask about, so its sessions read nothing more each time
 * they look.
 */
export function leftTurnDue(dir: string, now: number): boolean {
	const marks = turnMarks(dir);
	if (marks === undefined) return false;
	return !marks.some(
		(name) => now - turnTakenAt(dir, name, now) < LEFT_TURN_MS,
	);
}

/**
 * Take this machine's turn at its left quests, when it is due
 * ({@link leftTurnDue}): answers whether this session takes it. The
 * mark is made new or not at all, so of the sessions looking in one
 * ten minutes only one takes it; two looking within a second of each
 * other across the boundary of two can both, which costs one turn
 * more.
 */
export function takeLeftTurn(dir: string, now: number): boolean {
	try {
		if (!leftTurnDue(dir, now)) return false;
		const marks = turnMarks(dir) ?? [];
		const mine = `.left-turn-${Math.floor(now / LEFT_TURN_MS)}`;
		writeFileSync(join(dir, mine), `${now}\n`, { flag: "wx" });
		for (const name of marks) {
			if (name !== mine) rmSync(join(dir, name), { force: true });
		}
		return true;
	} catch {
		// Another session took it first, or the folder can't be written
		// now: either way this one takes no turn.
		return false;
	}
}

/** When a file or folder was last written, or never where it can't be read. */
function writtenAt(path: string): number {
	try {
		return statSync(path).mtimeMs;
	} catch {
		// Gone meanwhile: nothing to say of it.
		return 0;
	}
}

/** Whether a change is merged onto trunk or closed, so nothing more is asked of it. */
function settled(change: OwnChange): boolean {
	const { stands } = change;
	if (stands === undefined) return false;
	return (
		stands.state === "closed" ||
		(stands.state === "merged" && stands.onTrunk === true)
	);
}

/**
 * Whether `change` keeps its quest in the rotation at `now`: found on
 * trunk and still to be judged, or put up within the thirty days and
 * neither merged onto trunk nor closed. A change's file is written
 * once, as it is proposed, so its time is when it was put up.
 */
function stillAsked(change: OwnChange, now: number): boolean {
	if (awaitsJudging(change)) return true;
	if (settled(change)) return false;
	return now - writtenAt(change.file) <= LEFT_ASKED_FOR_MS;
}

/** A quest with no session left that the net still asks about. */
export interface LeftQuest {
	readonly quest: string;
	/** When the net last asked its hosts about it, or 0 where it never did. */
	readonly askedAt: number;
	/** Its changes, as read when the rotation was made. */
	readonly changes: readonly OwnChange[];
}

/** Whether any of `changes` is due to be asked of its host at `now`. */
export function leftDue(changes: readonly OwnChange[], now: number): boolean {
	const due = dueToAsk(changes, now);
	return due.pulls.length > 0 || due.elsewhere.length > 0;
}

/** When the net last asked about the quest whose record `folder` keeps. */
function askedAt(folder: string): number {
	try {
		const at = Number(readFileSync(join(folder, ASKED), "utf8"));
		return Number.isFinite(at) ? at : 0;
	} catch {
		// Never asked about, or the mark being replaced: asked first.
		return 0;
	}
}

/** Keep that the net asked about `quest` at `now`, so the others come before it. */
export function keepLeftAsked(dir: string, quest: string, now: number): void {
	writeWhole(join(ownerFolder(dir, quest), ASKED), `${now}\n`);
}

/**
 * The quests in the rotation at `now`, the one asked longest ago
 * first: each keeps a record here, is not among `live` (the quests a
 * session is heard on, on any machine) and has a change still asked
 * about ({@link stillAsked}). A quest whose record can't be read now
 * is passed over, and the others still come.
 */
export function leftQuests(
	dir: string,
	live: ReadonlySet<string>,
	now: number,
): LeftQuest[] {
	return questsKept(dir)
		.filter((quest) => !live.has(quest))
		.flatMap((quest) => {
			const folder = ownerFolder(dir, quest);
			if (now - writtenAt(folder) > LEFT_ASKED_FOR_MS) return [];
			try {
				// This machine's own alone: a change only another machine
				// said is that machine's to say landed.
				const changes = changesKeptHere(dir, quest);
				return changes.some((one) => stillAsked(one, now))
					? [{ quest, askedAt: askedAt(folder), changes }]
					: [];
			} catch {
				// Its record unreadable now: read again next turn.
				return [];
			}
		})
		.sort((a, b) => a.askedAt - b.askedAt || a.quest.localeCompare(b.quest));
}

/**
 * What a landing says to the person where its quest left no session
 * and no line for it. It opens no part on a word that asks him to
 * try something, so the launcher lists it as landed and nothing more,
 * and it names no clock, since the machine that reads it may not be
 * in his zone and the row says when.
 */
export function leftLine(commit: string | undefined): string {
	const what = commit ? commit.slice(0, COMMIT_SAID) : "it";
	return `Merged with no session left to say what it changes for you. What undoes it: any session reverts ${what} at your word.`;
}

/**
 * The landing of a left quest's change as the history keeps it: under
 * no session's name, by the change and the commit it landed as, as
 * the quest's that proposed it. `said` is what the net judged
 * (untold.ts): one with a line a session that ended kept says that
 * line; one said untold, or kept with no line, says {@link leftLine}
 * and is not `untold`, unless it went by the fault road, which a
 * session took.
 */
export function keptOfLeft(
	said: SaidLanding,
	at: number,
	whose: { readonly quest: string; readonly machine: string },
): KeptLanding {
	const { untold, ...plain } = said;
	const line = untold ? "" : (plain.person?.trim() ?? "");
	const telling = said.byFault
		? said
		: { ...plain, person: line || leftLine(said.commit) };
	const landing = landingFrom(telling, at);
	return {
		...kept(landing, { session: "", ...whose }, () => whose.quest),
		key: `${proposedKey(landing.url ?? landing.ref)}@${landing.commit ?? ""}`,
		noSession: true,
	};
}
