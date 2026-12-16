/**
 * The footer a presence holds: the parts of its session's one line
 * along the bottom, each with the rank it gives way by, so a window
 * that frames the session draws the one line itself
 * (lib/internal/session/footer.ts says why).
 *
 * A reader of another program takes this shape as a whole and drops a
 * footer that strays from it, so what is said here never strays: a
 * part that can't be said rightly is left out, and a side holds no
 * more parts than the shape allows, those that would give way first
 * left out first. A part is a session's own words, an extension's
 * status among them, so each is held to one line of bounded length
 * with its credentials out of sight, as a strip's line is
 * (presence-strip.ts).
 *
 * A presence crosses a link whole and any process can write one, so
 * what reads a footer weighs a bounded count of bounded parts: more
 * parts than a side could ever need are not looked at, and a part
 * far longer than any line is left out before its words are walked.
 *
 * A part may say a tone, a third key. A reader built before tones
 * takes that for a stray and drops the whole footer, so whoever says
 * a footer to a presence says its tones only once its own node was
 * read to hold them (footer-tone.ts); this shape passes on what it is
 * given, and a tone it doesn't know is left out, the part kept.
 */

import { isRecord } from "../internal/record.ts";
import { scrubSecrets } from "../internal/secrets/secrets.ts";
import {
	isTone,
	type SaidFooter,
	type SaidPart,
	type SaidTone,
} from "../internal/session/footer.ts";
import { oneLine } from "./one-line.ts";

/** The most characters of a part a presence holds, the mark of a cut among them. */
export const FOOTER_PART_CHARS = 80;

/** The most parts a side holds. */
export const FOOTER_SIDE_PARTS = 12;

/**
 * The most parts of a side read at all, from its start: some may be
 * left out for what they say, so more than a side holds are read,
 * and no more than this however many a file lists.
 */
export const FOOTER_PARTS_READ = FOOTER_SIDE_PARTS * 4;

/**
 * The longest part read at all, in a string's own units. One longer
 * is left out, not cut: a credential's pattern walks a longer text
 * again from every start, and a cut made before the scrub could
 * leave half of one where the scrub no longer knows it.
 */
export const FOOTER_READ_CHARS = FOOTER_PART_CHARS * 8;

/** The greatest rank a part may say. */
export const FOOTER_RANK_MOST = 255;

/** What stands at the end of a part that was cut. */
const CUT = "...";

/**
 * A lone half of a surrogate pair, as a text cut through a pair
 * holds one: no character, and written to a presence it is an
 * escape that a reader holding text to whole characters refuses,
 * the presence with it.
 */
const LONE_HALF = /\p{Cs}/gu;

/** One part as a presence holds it. */
export interface FooterPart {
	readonly text: string;
	/** A whole number from 0 to {@link FOOTER_RANK_MOST}; the greatest gives way first. */
	readonly rank: number;
	/** The tone it is said in; no key at all for a quiet part. */
	readonly tone?: SaidTone;
}

/** The footer as a presence holds it. */
export interface Footer {
	/** Whether its pi draws the line itself, so no other should. */
	readonly drawn: boolean;
	readonly left: readonly FooterPart[];
	readonly right: readonly FooterPart[];
}

/** What a presence says of its session's footer. */
export interface SaysFooter {
	/**
	 * Its footer: the parts of its one line along the bottom, each
	 * with the rank it gives way by, and whether its pi draws the line
	 * itself, for a window that frames the session to draw the one
	 * line. Missing from a session whose pi says none, one from before
	 * this among them, and from one that ended.
	 */
	readonly footer?: Footer;
}

/**
 * A part's words on one line, its secrets out of sight, cut to what
 * a presence holds; "" for one too long to be read at all.
 */
function held(text: string): string {
	if (text.length > FOOTER_READ_CHARS) return "";
	const whole = text.replace(LONE_HALF, "");
	const each = [...oneLine(scrubSecrets(whole).text)];
	return each.length > FOOTER_PART_CHARS
		? `${each.slice(0, FOOTER_PART_CHARS - CUT.length).join("")}${CUT}`
		: each.join("");
}

/** Whether `rank` is one a part may say. */
function isRank(rank: unknown): rank is number {
	return (
		typeof rank === "number" &&
		Number.isInteger(rank) &&
		rank >= 0 &&
		rank <= FOOTER_RANK_MOST
	);
}

/**
 * A side's parts as a presence holds them, in the order said: each
 * with words and a rank that read, and no more than a side holds,
 * those that give way first left out, the later first among alike.
 */
function side(parts: readonly unknown[]): FooterPart[] {
	const read: FooterPart[] = [];
	for (const part of parts.slice(0, FOOTER_PARTS_READ)) {
		if (!isRecord(part) || typeof part.text !== "string") continue;
		if (!isRank(part.rank)) continue;
		const text = held(part.text);
		if (text === "") continue;
		read.push({
			text,
			rank: part.rank,
			...(isTone(part.tone) ? { tone: part.tone } : {}),
		});
	}
	if (read.length <= FOOTER_SIDE_PARTS) return read;
	const kept = new Set(
		read
			.map((part, at) => ({ rank: part.rank, at }))
			.sort((a, b) => a.rank - b.rank || a.at - b.at)
			.slice(0, FOOTER_SIDE_PARTS)
			.map(({ at }) => at),
	);
	return read.filter((_, at) => kept.has(at));
}

/** The footer a presence says for `said`. */
export function footerToSay(said: SaidFooter): Footer {
	return {
		drawn: said.drawn,
		left: side(said.left satisfies readonly SaidPart[]),
		right: side(said.right),
	};
}

/** The footer a presence read from disk says, held to its shape, or none. */
export function footerSaid(value: unknown): SaysFooter {
	if (!isRecord(value) || typeof value.drawn !== "boolean") return {};
	if (!(Array.isArray(value.left) && Array.isArray(value.right))) return {};
	return {
		footer: {
			drawn: value.drawn,
			left: side(value.left),
			right: side(value.right),
		},
	};
}
