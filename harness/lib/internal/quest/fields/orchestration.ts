/**
 * Where a hypha sits under the person's steward, and the two marks a
 * README may still bear from before the orchestrator's mark was retired.
 *
 * No hypha's session answers to another's. A hypha marked
 * `orchestrator: true`, or one that names another as `orchestratedBy`,
 * says so only in its own README: the mark is read to clear it
 * ({@link orchestrates}) and the name to take the README it names
 * along with a carry ({@link namedOrchestrator}), and neither places a
 * hypha above another.
 *
 * The person's steward is found by walking up `parent` to the nearest
 * hypha marked `steward: true`, with no address wired anywhere.
 *
 * Only hyphae are read here. The mesh hears of the result through
 * presence and never reads a hypha to route by it.
 */

import type { QuestFrontMatter } from "../../../quest/types.ts";

/** Where a hypha sits under the person's steward. */
export interface Orchestration {
	/**
	 * The nearest hypha above it that is the person's steward, when one
	 * is: who carries what needs the person.
	 */
	readonly steward?: string;
	/**
	 * The hypha itself, when it is the person's steward: its session ends
	 * the person's path, talking with the person rather than through
	 * anyone, so no steward above it carries it.
	 */
	readonly stewards?: string;
}

/** How far up a hypha's parents are followed, against a loop. */
const MOST_PARENTS = 8;

/**
 * Whether a hypha still bears the orchestrator's mark. Read from
 * `_extra` too, since a README last written by a parser that does not
 * know the field keeps it there.
 */
export function orchestrates(fm: QuestFrontMatter): boolean {
	return fm.orchestrator === true || fm._extra?.orchestrator === true;
}

/**
 * Whether a hypha is the person's steward. Only the parsed field counts:
 * a steward written by hand that can't be read is kept in `_extra` for
 * config to name, and makes no steward.
 */
export function stewards(fm: QuestFrontMatter): boolean {
	return fm.steward === true;
}

/** The hypha a README names as `orchestratedBy`, where it names one. */
export function namedOrchestrator(fm: QuestFrontMatter): string | undefined {
	const named = fm.orchestratedBy ?? fm._extra?.orchestratedBy;
	return typeof named === "string" && named.trim() !== ""
		? named.trim()
		: undefined;
}

/**
 * Where a hypha sits: the person's steward above it, or that it is
 * one, given a way to read any hypha's front matter. Nothing for one
 * that can't be read.
 */
export function orchestrationOf(
	quest: string,
	read: (quest: string) => QuestFrontMatter | undefined,
): Orchestration {
	const own = read(quest);
	if (!own) return {};
	const self = stewards(own);
	const steward = self ? undefined : stewardAbove(quest, own, read);
	return {
		...(steward ? { steward } : {}),
		...(self ? { stewards: quest } : {}),
	};
}

/**
 * The nearest hypha above this one, up `parent`, that is the person's
 * steward. Never the hypha itself, and never asked of a steward: its
 * own session talks with the person rather than through anyone, so
 * stewards nested do not chain (see `orchestrationOf`).
 */
function stewardAbove(
	quest: string,
	own: QuestFrontMatter,
	read: (quest: string) => QuestFrontMatter | undefined,
): string | undefined {
	const seen = new Set([quest]);
	let at = own;
	while (seen.size <= MOST_PARENTS) {
		const parent = at.parent;
		if (!parent || seen.has(parent)) return undefined;
		const above = read(parent);
		if (!above) return undefined;
		if (stewards(above)) return parent;
		seen.add(parent);
		at = above;
	}
	return undefined;
}
