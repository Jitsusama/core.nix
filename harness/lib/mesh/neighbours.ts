/**
 * The live cells whose work reads closest to a new hypha's, by the
 * words their titles share.
 *
 * Two hyphae after one outcome were found by the person («i think we
 * have two quests working on this same problem btw») or in talk, long
 * after both had built. The cheapest moment to find one is the
 * newcomer's first prompt, before it has built anything, so only the
 * newcomer is told, once, and the older cell hears of it only where
 * the newcomer reads its work and writes to it.
 *
 * It is a guess, and the note says so. A hand run over one machine's
 * 249 hyphae with a live cell (16 December 2026) weighed three ways of
 * reading closeness. Matching each cell's whole line of work named
 * mostly siblings sharing their maker's preamble: 66 of the 92 pairs
 * past the bar, and about 4 of the other 26 were neighbours. Matching
 * titles alone, two rare words shared, with family left out, named 22
 * pairs of which about half were truly neighbouring work. So titles
 * are read, family is left out, and nothing here stands in for a
 * cell's own reading of the other's record.
 *
 * Family is a pair that already knows of each other by how it was
 * made: one's line of work names the other, both name one cell, or
 * both open with the same words, as cells made from one brief do.
 */

import { questAddress } from "./address.ts";
import { wordsOf } from "./need-route.ts";
import { cutWhole, oneLine } from "./one-line.ts";

/** What a line of the record about a neighbouring hypha is about. */
export const ABOUT_OUTCOME = "outcome";

/** The most neighbours a newcomer is told of. */
export const MOST_NEIGHBOURS = 3;

/**
 * How alike two titles read before one is a neighbour: the share of
 * their rare words' weight that both say. Under it the hand run's
 * pairs were chance.
 */
export const NEAR_BAR = 0.25;

/** The fewest rare words two titles share before they are weighed. */
const SHARED_AT_LEAST = 2;

/** The share of titles that may say a word before it is no rare one. */
const RARE_SHARE = 0.05;

/** The most of another cell's title the note says. */
const MOST_TITLE_CHARS = 90;

/** How much of two lines of work reads alike before they are one brief's. */
const SAME_OPENING_CHARS = 50;

/** A cell's or a hypha's name where prose says one. */
const NAME_IN_PROSE = /\b[A-Z0-9]{6}\b/g;

/** The day a hypha's id says it began on. */
const DAY_IN_ID = /-(\d{4})(\d{2})(\d{2})-/;

/** What of a cell's presence is read here. */
export interface Working {
	readonly session: string;
	readonly addresses: readonly string[];
	readonly quest?: string;
	readonly machine?: string;
	readonly ended?: string;
	readonly worksOn: string;
	readonly questInfo?: { readonly title: string };
}

/** One hypha's work, as its live cell says it. */
export interface Work {
	readonly address: string;
	readonly quest: string;
	readonly machine?: string;
	readonly title: string;
	/** Its whole line of work, read only to tell family. */
	readonly says: string;
}

/**
 * A hypha's title: what its record's heading says, or the opening of
 * its line of work up to the first colon, which is where a presence
 * that crossed a link keeps it.
 */
function titleOf(one: Working): string {
	return oneLine(one.questInfo?.title ?? one.worksOn.split(": ")[0] ?? "");
}

/** Each hypha with a live cell, once, as the first such cell says it. */
export function worksOf(everyone: readonly Working[]): Work[] {
	const works = new Map<string, Work>();
	for (const one of everyone) {
		const { quest } = one;
		if (quest === undefined || one.ended !== undefined || works.has(quest)) {
			continue;
		}
		const title = titleOf(one);
		if (title === "") continue;
		works.set(quest, {
			address: one.addresses[0] ?? questAddress(quest),
			quest,
			...(one.machine !== undefined ? { machine: one.machine } : {}),
			title,
			says: one.worksOn,
		});
	}
	return [...works.values()];
}

/** The cells and hyphae a line of work names, of those there are. */
function namedIn(work: Work, known: ReadonlySet<string>): Set<string> {
	const own = questAddress(work.quest);
	return new Set(
		(work.says.match(NAME_IN_PROSE) ?? []).filter(
			(name) => known.has(name) && name !== own && name !== work.address,
		),
	);
}

/** Whether two hyphae already know of each other by how they were made. */
function family(
	one: Work,
	other: Work,
	named: ReadonlyMap<string, ReadonlySet<string>>,
): boolean {
	const mine = named.get(one.quest) ?? new Set<string>();
	const theirs = named.get(other.quest) ?? new Set<string>();
	const names = (work: Work) => [work.address, questAddress(work.quest)];
	return (
		names(other).some((name) => mine.has(name)) ||
		names(one).some((name) => theirs.has(name)) ||
		[...mine].some((name) => theirs.has(name)) ||
		one.says.slice(0, SAME_OPENING_CHARS) ===
			other.says.slice(0, SAME_OPENING_CHARS)
	);
}

/**
 * The hyphae whose titles read closest to `own`'s, nearest first, at
 * most `MOST_NEIGHBOURS`: those sharing two words that few titles say,
 * past `NEAR_BAR`, family left out. `works` is every hypha with a live
 * cell, `own` among them or not.
 */
export function neighboursOf(own: Work, works: readonly Work[]): Work[] {
	const others = works.filter((work) => work.quest !== own.quest);
	const all = [own, ...others];
	const words = new Map(
		all.map((work) => [work.quest, new Set(wordsOf(work.title))]),
	);
	const said = new Map<string, number>();
	for (const each of words.values()) {
		for (const word of each) said.set(word, (said.get(word) ?? 0) + 1);
	}
	const weight = (word: string) =>
		Math.log(all.length / (said.get(word) ?? 1)) ** 2;
	const whole = (quest: string) =>
		Math.sqrt(
			[...(words.get(quest) ?? [])].reduce(
				(sum, word) => sum + weight(word),
				0,
			),
		);
	const rare = Math.max(2, Math.ceil(all.length * RARE_SHARE));
	const known = new Set(
		all.flatMap((work) => [work.address, questAddress(work.quest)]),
	);
	const named = new Map(all.map((work) => [work.quest, namedIn(work, known)]));
	const mine = words.get(own.quest) ?? new Set<string>();
	const near: { work: Work; score: number }[] = [];
	for (const work of others) {
		const shared = [...mine].filter((word) => words.get(work.quest)?.has(word));
		const few = shared.filter((word) => (said.get(word) ?? 0) <= rare);
		if (few.length < SHARED_AT_LEAST) continue;
		const both = shared.reduce((sum, word) => sum + weight(word), 0);
		const score = both / (whole(own.quest) * whole(work.quest) || 1);
		if (score < NEAR_BAR || family(own, work, named)) continue;
		near.push({ work, score });
	}
	return near
		.sort(
			(one, other) =>
				other.score - one.score ||
				one.work.address.localeCompare(other.work.address),
		)
		.slice(0, MOST_NEIGHBOURS)
		.map(({ work }) => work);
}

/** Another cell's title as the note says it: one line, cut, unquoted. */
function titleSaid(title: string): string {
	return cutWhole(oneLine(title).replace(/[«»]/g, ""), MOST_TITLE_CHARS);
}

/**
 * What a newcomer is told of its neighbours, or nothing where it has
 * none. The titles are other cells' words, said inside quotes as data.
 */
export function neighboursSaid(found: readonly Work[]): string | null {
	if (found.length === 0) return null;
	const each = found.map(
		(work) =>
			`${work.address}${work.machine !== undefined ? ` on ${work.machine}` : ""} («${titleSaid(work.title)}»)`,
	);
	const one = found.length === 1;
	return [
		`${one ? "One live cell" : `${found.length} live cells`} on ${one ? "another hypha works" : "other hyphae work"} on what reads closest to this hypha's work, by the words the titles share: ${each.join("; ")}.`,
		"This is a guess from titles alone, right about half the time, and no cell was told of this session.",
		"Before building, read what each holds (mesh_recall, or hypha show with its id).",
		"Where one already holds this hypha's outcome or a part of it, say so to that cell by mesh_send and settle who holds what between you: one holds the whole and the other ends or takes a named part, or each holds a named part of one purpose.",
		"Then say what was agreed with mesh_settle (with, about), which tool_search loads.",
		"Where none does, do nothing.",
	].join(" ");
}

/**
 * Whether a hypha is a newcomer at `now`: its id says it began on this
 * UTC day or the one before. An id that says no day is no newcomer's.
 */
export function beganLately(quest: string, now: number): boolean {
	const day = DAY_IN_ID.exec(quest);
	if (day === null) return false;
	const began = Date.UTC(Number(day[1]), Number(day[2]) - 1, Number(day[3]));
	const today = new Date(now);
	const yesterday = Date.UTC(
		today.getUTCFullYear(),
		today.getUTCMonth(),
		today.getUTCDate() - 1,
	);
	return began >= yesterday && began <= now;
}
