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
 * its changes, and a merge of one after the carry, by a road that
 * tells nothing, is said by the net of each.
 *
 * A done file is whatever the machine that wrote it wrote, and a
 * fenced command can write one, where the record was fed before only
 * by what a host answered `review_offer`. So:
 *
 * - a change is kept only as a pull request's address, on one line of
 *   a bounded length ({@link changeSaid}): anything wider, a
 *   repository's, would refuse every look beneath it. A change a host
 *   spells another way is passed over, and told;
 * - the quest's are kept only under the quest arrived for, only where
 *   the done file says the same, and never one another quest's record
 *   here keeps, which would take that quest's credit for it; the
 *   session's never under a name that reads as a quest's;
 * - each change newly kept is marked as carried, with when it arrived
 *   (../../mesh/looks/carried.ts), never one this machine kept
 *   already, and marked before it is kept, so none is kept that
 *   couldn't be marked. The net says nothing of a marked change unless its host
 *   says it merged after it arrived, and then by its name alone, never
 *   by the title its host gives, unless the account signed in to that
 *   host wrote it in a repository of its own: what merged before the
 *   move was the machine it left's to say, and no done file puts
 *   another's words on the person's list.
 *
 * How a change stands on its host is not carried: it is the host's to
 * say. Each is asked again here, fifty of a quest's in a turn and a
 * turn each five minutes. Until it is, it stands as the quest's other
 * machines said beside the quest's record, the machine left among
 * them (../../mesh/looks/as-left.ts), so a count arrives as it left:
 * the arrival takes what they said in as it keeps the changes, since
 * a session's own pass comes only after its first ask of a host, a
 * turn in which each read as not yet read (17 December 2026). One
 * no machine said of counts as maybe still open, and a count of
 * many such climbs over some minutes. One thing is carried of it,
 * for a host that gives no merge time: when the machine left
 * reckoned a change merged, kept in its mark where it is no later
 * than the arrival, so a landing weeks old is not counted as today's.
 *
 * What a done file can still do, none of it settled here: name a pull
 * request no session of the quest put up, which is then refused as a
 * look of the quest's, counted among its changes, said by its name
 * alone if it merges after the arrival by a road that tells nothing,
 * and read as put up by a tool here, so a tool's merge of it here ends
 * its branch (../../core/work/merged-ending.ts); and give a merge
 * time that moves which day a carried landing counts on.
 *
 * The record on the machine left is not touched: a carry that fails
 * after its done file is written leaves the session there with it.
 */

import { join } from "node:path";
import { carriedOf, keepCarried } from "../../mesh/looks/carried.ts";
import { takeQuestsSaid } from "../../mesh/looks/changes-shared.ts";
import {
	changeKeptIn,
	keepProposed,
	keptProposed,
	namesQuest,
	ownChangesBeside,
	proposedFileOf,
	proposingQuest,
} from "../../mesh/looks/own-changes.ts";
import { ownChanges } from "../../mesh/looks/own-landed.ts";
import { thisMachine } from "../machine/machine.ts";
import { questsDir, stateDir } from "../paths.ts";
import { isRecord } from "../record.ts";
import {
	type ArrivingLooks,
	counted,
	type LookingHandover,
	questArrivedFor,
	reason,
} from "./looks-along.ts";
import { messageOf } from "./message.ts";

/**
 * The most changes a done file names of a quest's record, and of a
 * session's own, and the most an arrival keeps of each. What that
 * gives: every kept change is read each half minute by every session
 * of its quest and asked of its host in turn, fifty a turn, so a
 * bounded count keeps the quest's own from waiting hours behind what
 * a done file named. What it costs: a quest that put up more keeps
 * the rest on the machine left, said in its done file, and its count
 * where it lands is short by them.
 */
export const PROPOSED_ALONG = 500;

/**
 * The most characters of a change's address. What that gives: no done
 * file lays a file of any size in a folder every session of the quest
 * reads each half minute. What it costs: none of a pull request any
 * host names.
 */
const URL_CHARACTERS = 300;

/**
 * A pull request's address and nothing past it: a host, two names,
 * `pull` and a number. Every change the record keeps on either host
 * in use is spelled so.
 */
const PULL = /^https:\/\/[a-z0-9.-]+(?::\d+)?\/[\w.-]+\/[\w.-]+\/pull\/\d+$/i;

/** The most a done file's count of what it left is read as. */
const MOST_COUNTED = 9_999;

/** A change of a quest's record, as a done file names it. */
export interface SaidProposed {
	/** Its address, as the record first spelled it. */
	readonly url: string;
	/** When it merged, as the machine left reckoned, where it had. */
	readonly merged?: number;
}

/** The changes a done file names, of its quest's record and its session's own. */
export interface ProposedCarried {
	readonly quest?: readonly SaidProposed[];
	readonly session?: readonly string[];
	/** How many more its records keep than it names, by the most or their spelling. */
	readonly more?: number;
	/** That its quest's record is there and couldn't be listed. */
	readonly unlisted?: true;
}

/** A done file as it may name the changes its session's quest put up. */
export interface ProposingHandover extends LookingHandover {
	readonly proposed?: unknown;
}

/** This machine's looks folder, which the record is kept beside. */
const looksDir = (): string => stateDir("looks");

/**
 * `said` as a change's address the record keeps here, or nothing: a
 * pull request's, on one line of a bounded length.
 */
function changeSaid(said: unknown): string | undefined {
	if (typeof said !== "string" || said.length > URL_CHARACTERS) {
		return undefined;
	}
	return PULL.test(said) ? said : undefined;
}

/** What a record holds for a carry: what it names, and how many it leaves. */
interface Named<Change> {
	readonly named: Change[];
	readonly more: number;
}

/** The first `most` of `all` that read as a change, and how many are left. */
function namedOf<Change>(
	all: readonly Change[],
	urlOf: (one: Change) => string,
	most: number,
): Named<Change> {
	const named = all
		.filter((one) => changeSaid(urlOf(one)) !== undefined)
		.slice(0, most);
	return { named, more: all.length - named.length };
}

/**
 * The changes `quest`'s record in `dir` keeps, each with when it
 * merged where this machine read it merged; `"unlisted"` where the
 * record is there and can't be listed.
 */
function questSaid(
	dir: string,
	quest: string,
	most: number,
): Named<SaidProposed> | "unlisted" {
	let kept: SaidProposed[];
	try {
		kept = ownChanges(dir, quest).map(({ url, stands }) =>
			stands?.state === "merged"
				? { url, merged: stands.mergedAt ?? stands.readAt }
				: { url },
		);
	} catch {
		// There and unlistable: the done file says so, and the record
		// where it lands stays as it was.
		return "unlisted";
	}
	return namedOf(kept, (one) => one.url, most);
}

/**
 * The changes the record beside `from`, a looks folder, keeps for
 * `quest` and for `session` itself, the first `most` of each that are
 * spelled as a pull request's address, for a carry of `session` to
 * name, with how many more it keeps and whether the quest's couldn't
 * be listed; nothing where there is none of any, so its done file
 * says nothing of them.
 */
export function proposedAlong(
	session: string,
	quest: string | undefined,
	from: string = looksDir(),
	most: number = PROPOSED_ALONG,
): ProposedCarried | undefined {
	const dir = ownChangesBeside(from);
	const ofQuest = quest === undefined ? undefined : questSaid(dir, quest, most);
	const listed = ofQuest === "unlisted" ? undefined : ofQuest;
	const own = namedOf(keptProposed(dir, [session]), (url) => url, most);
	const more = (listed?.more ?? 0) + own.more;
	const said: ProposedCarried = {
		...(listed && listed.named.length > 0 ? { quest: listed.named } : {}),
		...(own.named.length > 0 ? { session: own.named } : {}),
		...(more > 0 ? { more } : {}),
		...(ofQuest === "unlisted" ? { unlisted: true as const } : {}),
	};
	return Object.keys(said).length === 0 ? undefined : said;
}

/**
 * How one change a done file names fared here: kept, read as no
 * change, its quest's where the done file names another quest than
 * the one arrived for, one another quest's record here keeps, its
 * session's where the session reads as a quest, or unwritten.
 */
type Fared =
	| "kept"
	| "unread"
	| "anothers"
	| "elsewhere"
	| "quests"
	| { readonly unwritten: string };

/**
 * Marks `url` as carried at `now` where `owner` in `dir` didn't keep
 * it before, and then keeps it there beside what is kept; answers
 * how it fared. One kept here already counts as kept, and is left as
 * it is spelled here and unmarked.
 */
function keepOne(
	dir: string,
	owner: string,
	now: number,
	url: unknown,
	merged?: unknown,
): Fared {
	const change = changeSaid(url);
	const file = change && proposedFileOf(dir, owner, change);
	if (!change || !file) return "unread";
	// A change this machine kept already is one its own tool put up, or
	// one an earlier arrival marked: neither is marked again. Any other
	// is marked before it is kept, and not kept where it can't be: kept
	// with no mark it would read as one this machine's own tool put up.
	const here = changeKeptIn(file) !== undefined;
	const marked =
		here || keepCarried(file, now, merged) || carriedOf(file) !== undefined;
	if (!marked) return { unwritten: UNMARKED };
	try {
		keepProposed(dir, owner, [change]);
	} catch (error) {
		// The others are still tried; this one is said with what stopped it.
		return { unwritten: messageOf(error) };
	}
	return "kept";
}

/** Why a change whose mark couldn't be written isn't kept. */
const UNMARKED = "the mark of its carry couldn't be written";

/** What becomes of a change that isn't kept where its session lands. */
const STAYS =
	"Each is still kept in the record of the machine it left, and a change it proposes again here is kept here then.";

/** `said` as a count a done file gives of what it left, or none. */
function countSaid(said: unknown): number {
	return typeof said === "number" && Number.isSafeInteger(said) && said > 0
		? Math.min(said, MOST_COUNTED)
		: 0;
}

/** Why what wasn't kept wasn't, each counted. */
function whysOf(fared: readonly Fared[], past: number, most: number): string[] {
	const count = (how: Fared): number =>
		fared.filter((one) => one === how).length;
	const unwritten = fared.flatMap((one) =>
		typeof one === "string" ? [] : [one.unwritten],
	);
	const of = (how: Fared, why: string): string[] =>
		count(how) > 0 ? [`${counted(count(how), "is", "are")} ${why}`] : [];
	return [
		...reason(count("unread"), "read as no pull request's address"),
		...of(
			"anothers",
			"its hypha's, where its done file names another hypha than the one it arrived for",
		),
		...of("elsewhere", "kept here by another hypha"),
		...of(
			"quests",
			"its session's, where its done file names a hypha as the session",
		),
		...reason(unwritten.length, `couldn't be written (${unwritten[0]})`),
		...reason(past, `came after the first ${most}, the most read`),
	];
}

/** Where an arrival's changes are kept, and where this machine holds its quests. */
export interface ArrivingProposed extends ArrivingLooks {
	/** The folder of this machine's quests' records; its own by default. */
	readonly questsAt?: string;
}

/**
 * Takes what the other machines of `quest` said of its changes beside
 * its record here into the record beside `dir`, by a pass's own
 * reading and bounds (../../mesh/looks/changes-shared.ts), so the
 * first count after the arrival reads each as it was left. Nothing of
 * this machine's own is written, nothing is told and nothing thrown:
 * what can't be taken now is taken at the session's first pass.
 */
function takeSaidOf(
	quest: string,
	dir: string,
	arriving: ArrivingProposed,
	now: number,
): void {
	try {
		takeQuestsSaid({
			ownChanges: dir,
			questDir: join(arriving.questsAt ?? questsDir(), quest),
			quest,
			machine: thisMachine(),
			now,
		});
	} catch {
		// Unreadable or unwritable now: taken at the session's first pass.
	}
}

/**
 * Keeps the changes `handover` names in the record beside the looks
 * folder `arriving` names, this machine's where it names none: its
 * quest's under the quest arrived for, and only where the done file
 * says the same quest, and its session's under the session. Its
 * caller has held the done file to the session asked to arrive. Of
 * the first `most` of each, one that reads as no pull request's
 * address is passed over, so is one of the quest's that another
 * quest's record here keeps, and one kept here already is left as it
 * is spelled here. Each newly kept is marked as carried at `now`. One
 * that can't be written keeps none of the others back. What isn't
 * kept, and what the done file says it left, is told once, counted by
 * why; nothing is thrown: the arrival is whole without them. What
 * the quest's other machines said of its changes is then taken in
 * ({@link takeSaidOf}).
 */
export function keepArrivedProposed(
	handover: ProposingHandover,
	arriving: ArrivingProposed,
	most: number = PROPOSED_ALONG,
	now: number = Date.now(),
): void {
	const said = handover.proposed;
	if (!isRecord(said)) return;
	const ofQuest: readonly unknown[] = Array.isArray(said.quest)
		? said.quest
		: [];
	const own: readonly unknown[] = Array.isArray(said.session)
		? said.session
		: [];
	const more = countSaid(said.more);
	const unlisted = said.unlisted === true;
	if (ofQuest.length + own.length === 0 && more === 0 && !unlisted) return;
	const dir = ownChangesBeside(arriving.looksInto ?? looksDir());
	const quest = questArrivedFor(handover, arriving.scratch);
	const questFared = ofQuest.slice(0, most).map((entry): Fared => {
		if (quest === undefined) return "anothers";
		if (!isRecord(entry)) return "unread";
		const change = changeSaid(entry.url);
		const keeper = change && proposingQuest(dir, change);
		if (keeper !== undefined && keeper !== quest) return "elsewhere";
		return keepOne(dir, quest, now, entry.url, entry.merged);
	});
	if (quest !== undefined && ofQuest.length > 0) {
		takeSaidOf(quest, dir, arriving, now);
	}
	const ownFared = own
		.slice(0, most)
		.map(
			(url): Fared =>
				namesQuest(handover.session)
					? "quests"
					: keepOne(dir, handover.session, now, url),
		);
	const keptOf = (fared: readonly Fared[]): number =>
		fared.filter((one) => one === "kept").length;
	const unkept =
		ofQuest.length + own.length - keptOf(questFared) - keptOf(ownFared);
	if (unkept === 0 && more === 0 && !unlisted) return;
	const past =
		Math.max(0, ofQuest.length - most) + Math.max(0, own.length - most);
	const whys = whysOf([...questFared, ...ownFared], past, most);
	arriving.wantsLeft?.(
		[
			`Of the ${counted(ofQuest.length, "change", "changes")} its done file says its hypha put up and the ${own.length} it says session ${handover.session} did, ${keptOf(questFared)} and ${keptOf(ownFared)} are kept here${unkept > 0 ? `; ${counted(unkept, "is", "are")} not: ${whys.join("; ")}` : ""}.`,
			...(more > 0
				? [
						`It says ${counted(more, "more is", "more are")} kept on the machine it left that it doesn't name.`,
					]
				: []),
			...(unlisted
				? [
						"It says its hypha's record couldn't be listed on the machine it left, so it names none of it.",
					]
				: []),
			STAYS,
		].join(" "),
	);
}
