/**
 * The record of the changes a quest's sessions put up, carried with a
 * session of the quest.
 *
 * `review_offer` keeps each change a session proposes in a file of its
 * machine's state, under its quest and under the session itself
 * (../../mesh/looks/own-changes.ts). That record is what refuses a
 * look at a session's own change, what a session's count of its
 * quest's landings is read from, and what the net that says a merge
 * nobody said walks (../../mesh/looks/untold.ts). A carry places the
 * same session on another machine, where the record holds none of
 * them: its quest read as having landed nothing, its count began
 * again, and a look at its own change was refused only as far as its
 * log still said it had proposed it. So its done file names each
 * change its quest's record keeps and each the session keeps under its
 * own name, and arriving keeps each beside what the record here
 * holds, before its log is placed.
 *
 * The quest's whole record goes, not the session's part of it: a
 * count that fell by what its earlier sessions proposed would be as
 * false as one that began again. What that costs: where another
 * session of the quest stays on the machine left, both machines keep
 * its changes, and a merge of one by a road that tells nothing is
 * said by the net of each.
 *
 * How the net left a landing goes beside its change, with when: the
 * first read of a change's host here finds it merged, and a landing
 * said on the machine left would be said again as one nobody said. It
 * is written only where none stands here, as the net writes one, so a
 * judgement made here is never replaced. How a change stands on its
 * host is not carried: it is the host's to say, each is asked again
 * here within the minute a session of the quest runs, and a done file
 * that said it would put words of its own on the person's list.
 *
 * A done file is whatever the machine that wrote it wrote, and a
 * fenced command can write one. So each change is held to what the
 * record itself keeps, a URL that names one change, on one line of a
 * bounded length, and the quest's are kept only under the quest
 * arrived for and only where the done file says the same. What a done
 * file can still do: name a change no session of the quest put up,
 * which is then refused as a look of the quest's, counted with its
 * landings and, merged within the day by a road that tells nothing,
 * said as a merge nobody said; and name a landing as said, which the
 * net then never says. Neither is settled here.
 *
 * The record on the machine left is not touched: a carry that fails
 * after its done file is written leaves the session there with it.
 */

import {
	changeKeptIn,
	keepProposed,
	keptProposed,
	namesChange,
	ownChangesBeside,
	proposedFileOf,
	proposedFiles,
	proposedKey,
} from "../../mesh/looks/own-changes.ts";
import {
	isJudged,
	type Judged,
	judgedOf,
	keepJudged,
} from "../../mesh/looks/untold.ts";
import { stateDir } from "../paths.ts";
import { isRecord } from "../record.ts";
import {
	type ArrivingLooks,
	counted,
	type LookingHandover,
	questArrivedFor,
	reason,
	UNDRAWN,
} from "./looks-along.ts";
import { messageOf } from "./message.ts";

/**
 * The most changes a done file names of a quest's record, and of a
 * session's own, and the most an arrival keeps of each. What that
 * gives: a done file costs its reader a bounded count of files to
 * write. What it costs: a quest that put up more keeps the rest on
 * the machine left, and its count where it lands is short by them.
 */
export const PROPOSED_ALONG = 2_000;

/**
 * The most characters of a change's URL. What that gives: no done
 * file lays a file of any size in a folder every session of the quest
 * reads each half minute. What it costs: none of a change any host
 * names.
 */
const URL_CHARACTERS = 2_000;

/** How a landing was left by the net, and when. */
interface Told {
	readonly how: Judged;
	readonly at: number;
}

/** A change of a quest's record, as a done file names it. */
export interface SaidProposed {
	/** Its URL, as the record first spelled it. */
	readonly url: string;
	/** How the net left its landing, where it has judged it. */
	readonly told?: Told;
}

/** The changes a done file names, of its quest's record and its session's own. */
export interface ProposedCarried {
	readonly quest?: readonly SaidProposed[];
	readonly session?: readonly string[];
}

/** A done file as it may name the changes its session's quest put up. */
export interface ProposingHandover extends LookingHandover {
	readonly proposed?: unknown;
}

/** This machine's looks folder, which the record is kept beside. */
const looksDir = (): string => stateDir("looks");

/** The changes `quest`'s record in `dir` keeps, each with how it was left. */
function questSaid(dir: string, quest: string): SaidProposed[] {
	let files: string[];
	try {
		files = proposedFiles(dir, quest);
	} catch {
		// There and unlistable: the done file says nothing of them, and
		// the record here stays as it was.
		return [];
	}
	return files.flatMap((file): SaidProposed[] => {
		const url = changeKeptIn(file);
		if (url === undefined) return [];
		const told = judgedOf(file);
		return [told === undefined ? { url } : { url, told }];
	});
}

/**
 * The changes the record beside `from`, a looks folder, keeps for
 * `quest` and for `session` itself, the first `most` of each, for a
 * carry of `session` to name; nothing where it keeps none, so its
 * done file says nothing of them.
 */
export function proposedAlong(
	session: string,
	quest: string | undefined,
	from: string = looksDir(),
	most: number = PROPOSED_ALONG,
): ProposedCarried | undefined {
	const dir = ownChangesBeside(from);
	const ofQuest =
		quest === undefined ? [] : questSaid(dir, quest).slice(0, most);
	const own = keptProposed(dir, [session]).slice(0, most);
	if (ofQuest.length === 0 && own.length === 0) return undefined;
	return {
		...(ofQuest.length > 0 ? { quest: ofQuest } : {}),
		...(own.length > 0 ? { session: own } : {}),
	};
}

/**
 * `said` as a change's URL the record would keep, or nothing: one
 * line of a bounded length that names one change.
 */
function changeSaid(said: unknown): string | undefined {
	if (typeof said !== "string" || said.length > URL_CHARACTERS) {
		return undefined;
	}
	const url = said.trim();
	if (/\s/.test(url) || UNDRAWN.test(url)) return undefined;
	return namesChange(proposedKey(url)) ? url : undefined;
}

/** `said` as how a landing was left and when, or nothing. */
function toldSaid(said: unknown): Told | undefined {
	if (!isRecord(said) || !isJudged(said.how)) return undefined;
	const { at } = said;
	return typeof at === "number" && Number.isSafeInteger(at) && at >= 0
		? { how: said.how, at }
		: undefined;
}

/** How one change a done file names fared here: kept, or why it wasn't. */
type Fared = "kept" | "unread" | "anothers" | { readonly unwritten: string };

/**
 * Keeps `url` under `owner` in `dir`, beside what is kept there, and
 * how its landing was left where `told` reads as that and none stands
 * here; answers how it fared. One kept here already counts as kept.
 */
function keepOne(
	dir: string,
	owner: string,
	url: unknown,
	told?: unknown,
): Fared {
	const change = changeSaid(url);
	if (change === undefined) return "unread";
	try {
		keepProposed(dir, owner, [change]);
	} catch (error) {
		// The others are still tried; this one is said with what stopped it.
		return { unwritten: messageOf(error) };
	}
	const left = toldSaid(told);
	const file = left && proposedFileOf(dir, owner, change);
	// Written only where none stands, and a failure says no landing twice.
	if (left && file) keepJudged(file, left.how, left.at);
	return "kept";
}

/** What becomes of a change that isn't kept where its session lands. */
const STAYS =
	"Each is still kept in the record of the machine it left, and a change it proposes again here is kept here then.";

/**
 * Keeps the changes `handover` names in the record beside the looks
 * folder `arriving` names, this machine's where it names none: its
 * quest's under the quest arrived for, and only where the done file
 * says the same quest, and its session's under the session. Its
 * caller has held the done file to the session asked to arrive. Of
 * the first `most` of each, one that reads as no change is passed
 * over, one kept here already is left as it is spelled here, and a
 * landing judged here keeps the judgement made here. One that can't
 * be written keeps none of the others back. What isn't kept is told
 * once, counted by why; nothing is thrown: the arrival is whole
 * without them.
 */
export function keepArrivedProposed(
	handover: ProposingHandover,
	arriving: ArrivingLooks,
	most: number = PROPOSED_ALONG,
): void {
	const said = handover.proposed;
	if (!isRecord(said)) return;
	const ofQuest: readonly unknown[] = Array.isArray(said.quest)
		? said.quest
		: [];
	const own: readonly unknown[] = Array.isArray(said.session)
		? said.session
		: [];
	const named = ofQuest.length + own.length;
	if (named === 0) return;
	const dir = ownChangesBeside(arriving.looksInto ?? looksDir());
	const quest = questArrivedFor(handover, arriving.scratch);
	const fared: Fared[] = [
		...ofQuest.slice(0, most).map((entry): Fared => {
			if (quest === undefined) return "anothers";
			return isRecord(entry)
				? keepOne(dir, quest, entry.url, entry.told)
				: "unread";
		}),
		...own.slice(0, most).map((url) => keepOne(dir, handover.session, url)),
	];
	const count = (how: Fared): number =>
		fared.filter((one) => one === how).length;
	const kept = count("kept");
	if (kept === named) return;
	const unwritten = fared.flatMap((one) =>
		typeof one === "string" ? [] : [one.unwritten],
	);
	const anothers = count("anothers");
	const whys = [
		...reason(count("unread"), "read as no change"),
		...(anothers > 0
			? [
					`${counted(anothers, "is", "are")} its quest's, where its done file names another quest than the one it arrived for`,
				]
			: []),
		...reason(unwritten.length, `couldn't be written (${unwritten[0]})`),
		...reason(
			Math.max(0, ofQuest.length - most) + Math.max(0, own.length - most),
			`came after the first ${most}, the most read`,
		),
	];
	arriving.wantsLeft?.(
		`Of the ${counted(named, "change", "changes")} its done file says session ${handover.session} and its quest put up, ${counted(kept, "is", "are")} kept here and ${counted(named - kept, "is", "are")} not: ${whys.join("; ")}. ${STAYS}`,
	);
}
