/**
 * Which live cell claims a line the person said into the void, as a
 * program can check it, with no model reading his words.
 *
 * A line of prose is not routed by its words. On 16 December 2026 the
 * 17 lines he had said through the void that month were replayed
 * through need routing (lib/mesh/need-route.ts) over the 271 cells the
 * node listed: twelve found a cell and none of the twelve was one whose
 * mission the line touched, nine going to one cell by a word that stood
 * in a link. So a line goes to a live cell only on a claim: the cell's
 * address said in his words, or a quest's own word that what he links
 * or attaches is its work (an alias naming the pull request, the tree,
 * the page or the thread, or the file sitting in its folder). A window
 * he happened to say it over is no claim, nor a title sharing words,
 * nor a session that once wrote of it: those are guesses a reader
 * weighs, and a line nothing claims starts a cell of its own instead
 * (lib/internal/void-line/door.ts).
 *
 * A claim counts only where the node lists a cell by that address, so
 * a quest whose session has gone takes nothing.
 */

import {
	type Candidate,
	placeLine,
	questAddress,
	readLine,
	type Sources,
} from "../void-owner.ts";

/** The live cell that claims a line, and by what. */
export interface Claim {
	readonly address: string;
	/** What the cell is for: its quest's title, or the node's for one he named. */
	readonly title: string;
	/** How it claims the line, said after "why you:". */
	readonly how: string;
}

/** What finding a claim reads besides what placing a line does. */
export interface ClaimSources extends Sources {
	/**
	 * What the cell the node lists at `address` is for, by its title, or
	 * nothing where it lists none there.
	 */
	readonly listed: (address: string) => string | undefined;
}

/** The claim found, if any, and what was looked at. */
export interface Claimed {
	readonly claim?: Claim;
	readonly tried: readonly string[];
	/**
	 * Where nothing claims the line, the live cells found near it by a
	 * guess no program can check, best first: for the cell started for
	 * the line to weigh against his words, never to route by.
	 */
	readonly near?: readonly Claim[];
}

/** The most cells said to be near a line nothing claims. */
const MOST_NEAR = 3;

/**
 * An address as he would write one: six capitals and digits standing
 * alone. Most such runs are no address, so one counts only where the
 * node lists a cell by it.
 */
const ADDRESS_SAID = /(?<![\p{L}\p{N}])[A-Z0-9]{6}(?![\p{L}\p{N}])/gu;

/** A link in his words, to what ends it in prose. */
const LINK = /https?:\/\/[^\s<>"'»)]+/gu;

/** What prose ends a link with that is no part of it. */
const LINK_END = /[.,;:!?]+$/u;

/** A Slack message's link: its workspace, channel and stamp. */
const SLACK_LINK =
	/^https?:\/\/([\w-]+)\.slack\.com\/archives\/([A-Z0-9]+)\/(p\d+)/u;

/** The alias types a quest claims a Slack thread or message by. */
const SLACK_ALIASES = new Set(["slack-thread", "slack-message"]);

/**
 * The live cell that claims `line`, his words with their `Attached:`
 * rows: the first of an address he names, what he attached and each
 * link in his words, in that order, whose claimant the node lists.
 * A claim by what he points at is a quest's own word, which a session
 * may write: where more than one live cell claims the same thing the
 * same way, none is taken at its word, and each is handed on as near.
 */
export function claimOf(line: string, sources: ClaimSources): Claimed {
	const said = readLine(line);
	const tried: string[] = [];
	/** The live cells among `candidates`, each once, no relay among them. */
	const live = (
		candidates: readonly Pick<Candidate, "address" | "title" | "how">[],
	): Claim[] => {
		const found = new Map<string, Claim>();
		for (const candidate of candidates) {
			if (sources.relays.has(candidate.address)) continue;
			if (found.has(candidate.address)) continue;
			const title = sources.listed(candidate.address);
			if (title === undefined) {
				tried.push(
					`${candidate.address} ${candidate.how}, but the node lists no cell there`,
				);
				continue;
			}
			found.set(candidate.address, {
				address: candidate.address,
				title:
					candidate.title === candidate.address && title !== ""
						? title
						: candidate.title,
				how: candidate.how,
			});
		}
		return [...found.values()];
	};
	const [named] = live(
		[...new Set(said.words.match(ADDRESS_SAID) ?? [])]
			.filter((address) => sources.listed(address) !== undefined)
			.map((address) => ({
				address,
				title: address,
				how: "is named in his words",
			})),
	);
	if (named) return { claim: named, tried };
	const links = [...new Set(said.words.match(LINK) ?? [])].map((link) =>
		link.replace(LINK_END, ""),
	);
	// What he attached is read as it was sent; a link in his words is
	// read as a tab would be, so one rule says what claims a page.
	const lines = [
		line,
		...links.map((link) => `\n\nAttached:\n- tab: a link he said · ${link}`),
	];
	const near = new Map<string, Claim>();
	for (const [at, each] of lines.entries()) {
		const placed = placeLine(each, sources);
		const claims = live([
			...placed.candidates.filter((candidate) => candidate.claim),
			...(at === 0 ? [] : bySlack(links[at - 1] ?? "", sources)),
		]);
		const [claim] = claims;
		const rivals = claims.filter((one) => one.how === claim?.how);
		if (claim && rivals.length === 1) return { claim, tried };
		if (claim) {
			const each = rivals.map((one) => one.address).join(" and ");
			tried.push(`${each} each ${claim.how}, so neither is taken at its word`);
			for (const one of rivals) near.set(one.address, one);
		}
		tried.push(...placed.tried);
		for (const guess of placed.candidates) {
			if (guess.claim || near.has(guess.address)) continue;
			if (sources.listed(guess.address) === undefined) continue;
			near.set(guess.address, {
				address: guess.address,
				title: guess.title,
				how: guess.how,
			});
		}
	}
	return {
		tried: [...new Set(tried)],
		near: [...near.values()].slice(0, MOST_NEAR),
	};
}

/** The quests holding a Slack link as an alias: its thread or its message. */
function bySlack(link: string, sources: Sources): Candidate[] {
	const slack = SLACK_LINK.exec(link);
	if (!slack) return [];
	const [, workspace = "", channel = "", stamp = ""] = slack;
	const value = `${workspace}/${channel}/${stamp}`;
	return sources.quests
		.filter((quest) =>
			quest.aliases.some(
				(alias) => SLACK_ALIASES.has(alias.type) && alias.value === value,
			),
		)
		.map((quest) => ({
			address: questAddress(quest.id),
			title: quest.title,
			how: "holds the Slack thread he linked as an alias",
			claim: true as const,
		}));
}
