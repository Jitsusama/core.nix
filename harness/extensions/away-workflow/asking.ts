/**
 * Whether a reply asks its person for something, and the line that
 * says what.
 *
 * On 4 December a background conversation had a production deploy
 * ready that wanted only Joel's go. Six replies in thirty-seven
 * minutes put it to him, and he learned of it by asking "where are we
 * at?": "i never knew you had anything ready for me regarding the
 * deploy. why the fuck didn't you try to get my attention?". The one
 * judge was a question mark at the end of the reply's last line, and
 * five of the six ended "say so, and I'll start it", a numbered
 * list's last item, or "Say go and I'll start."
 *
 * So a reply asks when it is marked `Needs you:`, which the model is
 * taught to end on and is read for certain: on a line of its last two
 * paragraphs, so a closing remark under it hides nothing, with what
 * it needs on that line, on the lines under it or in the paragraph
 * after it. A mark that says "nothing" asks nothing, with or without
 * its reason after it, as does one that says "nothing yet" or "nothing
 * more" so, and a quoted one is somebody else's.
 *
 * What makes the ask whole is said under the mark, on lines that each
 * open with a label: "Led to it:", "Options:", "I'd choose:" and
 * "Holds up:". They are lifted from the reply as its parts
 * (lib/internal/session/want-parts.ts) and are no part of its line.
 * A session is taught to put them directly under the mark, and they
 * are read more widely than that, since a mark that can't be found
 * lists its ask nowhere: a paragraph that opens with a label, right
 * after the mark's or after another such, is under the mark still,
 * and a line with no label under one that has it goes on from it, as
 * the options do when they are listed. A labelled line anywhere else
 * is prose.
 *
 * Unmarked, it asks nothing. Until 15 December 2026 a reply that
 * ended on a question asked too, by its last line or the line its
 * closing list of choices stood under, and each rang for its person
 * whether or not anything was stuck until they answered: a session
 * closes on "Shall I go on?" by habit, with work it can reverse still
 * in reach. Joel, 8 December, to a session holding a merge for his
 * word: "fuck, stop blocking on me". So a closing question is read
 * where it is said, in the reply, when he comes to the session, and
 * lists nothing; a question some work of the session's can't go on
 * without goes on the mark, which it is taught to say whole. No
 * phrase is matched and no model is asked for a reply that asks in
 * plain statements either, since both would guess, and a list of
 * what needs someone that cries wolf is read by nobody. Such a reply
 * is reached by the mark, and by what its session knows without
 * reading it (`answered.ts`). A
 * `Done:` or `Waiting:` line still says nothing is left for the
 * person, whatever came before it.
 *
 * What a closing question is stays read here for one thing: to know
 * a question kept on disk from before that day for one a closing
 * question alone raised, which a start then drops (kept-wants.ts).
 * Its last line, or the line its closing list of choices stands
 * under ("Which do you want?", then the two); a question with
 * anything else after it was taken as answered or rhetorical ("Is it
 * live? Yes."), and so were a quoted line, a line that only ends by
 * quoting a question, and a heading over a list.
 */

import { endingOf, lastLineOf } from "../../lib/internal/session/ending.ts";
import type { WantParts } from "../../lib/internal/session/want-parts.ts";

/** Markdown a model dresses a line's start in: a bullet, a number, a heading, emphasis. */
const DRESSING = /^(?:(?:[-*+]|#{1,6}|\d+[.)])\s+)*[*_]*/;

/**
 * The mark a line opens with when its reply needs its person, its
 * two words apart by any space, one that never breaks included.
 */
const NEEDS_YOU = /^needs\s+you[*_]*:[*_]*\s*/i;

/**
 * Characters nobody sees, which change nothing a reply says: a soft
 * hyphen, a zero-width space, a word joiner and a byte-order mark
 * anywhere, and a zero-width joiner or non-joiner between two
 * letters of the mark's own alphabet. Between anything else a joiner
 * makes one picture of two, and stays. A mark with one in it listed
 * its ask nowhere, and one in "you" hid whom a put-off waits on.
 */
const UNSEEN =
	/[\u00ad\u200b\u2060\ufeff]|(?<=[a-z])(?:\u200c|\u200d)+(?=[a-z])/gi;

/**
 * The label a line under the mark opens with when it says a part of
 * the ask, in either case, through the emphasis a model dresses it
 * in, and with the apostrophe typed either way.
 */
const LABEL = /^(led to it|options|i['\u2019]d choose|holds up)[*_]*:[*_]*\s*/i;

/** The part each label says. */
const PART_OF: Readonly<Record<string, keyof WantParts>> = {
	"led to it": "ledTo",
	options: "options",
	"i'd choose": "recommended",
	"holds up": "holdsUp",
};

/** A fenced block of code, whose question marks ask nothing. */
const FENCED = /^(```|~~~)[^\n]*\n[\s\S]*?^\1[^\n]*$/gm;

/** What a mark says when its reply needs nothing: no ask at all. */
const NOTHING =
	/^(?:nothing|none|n\/a|no)(?:\s+(?:yet|more|else|new|now|further|here|at all|for now|right now))*[.!]?$/i;

/** A flat nothing: the word, with at most how flat it is. */
const FLAT =
	/^(?:nothing|none)(?:\s+(?:at all|now|right now|here|needed|from you))*/i;

/**
 * A nothing for now: the word, with how far it reaches or whose it
 * is. It asks nothing in this reply and leaves an earlier ask
 * standing. "Nothing new" is one: of sixty asks read from the week
 * to 15 December 2026, six opened so and went on to list what
 * already stood.
 */
const FOR_NOW =
	/^(?:nothing|none)(?:\s+(?:yet|more|else|new|now|further|here|at all|for now|right now|needed|from you|from me|from this session))*/i;

/**
 * A nothing that says whose it is: its session's own. On 15 December
 * 2026 "nothing from me; the model choice is on your list from its
 * own session." was listed as a question, and rang. It is a nothing
 * for now and never a flat one, since what follows it may be what is
 * wanted of the person all the same.
 */
const ITS_OWN = /\sfrom (?:me|this session)(?:\s|$)/i;

/**
 * What makes the reason after a nothing of its own an ask after all:
 * it opens, or a sentence of it does, by bidding the person ("nothing
 * from me, say go and I'll start").
 */
const BIDS =
	/(?:^|[.;:!?]\s+)(?:say|tell|pick|choose|confirm|approve|decide|answer|reply|let me know)\b/i;

/**
 * What sets a nothing's reason off from it, or ends the line: a mark,
 * or a space where the reason opens on a word that says why or how
 * long ("nothing until the verdict is in").
 */
const SET_OFF =
	/^(?:[.!]?$|[.!,;:]\s+|\s*[-\u2013\u2014]+\s+|\s+\(|\s+(?=(?:until|till|while|pending|before|since|because)\b))/i;

/** A reason set off by a space alone, with no mark. */
const BY_A_SPACE = /^\s+$/;

/** A reason that holds something back, or asks after all. */
const HOLDS_BACK =
	/^(?:but|except|unless|besides|beyond|yet|please|other than|apart from|aside from)\b|\?[)*_]*$/i;

/**
 * A reason that only puts off: its nothing is for now, however flat.
 * After a mark a "while" or a "before" tells what happened, so none
 * of those is one.
 */
const PUTS_OFF = /^(?:until|till|pending|awaiting|waiting (?:on|for))\b/i;

/**
 * A reason that puts off where only a space sets it off. After a mark
 * these words tell what happened ("nothing, while you were out a peer
 * answered it"). A spaced "since" or "because" tells why and puts
 * nothing off, so naming the person asks nothing ("nothing since you
 * answered it"); it is no flat nothing either, since it may say what
 * still stands ("nothing since my question above").
 */
const PUTS_OFF_SPACED = /^(?:until|till|while|pending|before)\b/i;

/**
 * What makes a put-off an ask after all: it names the person, whose
 * act it then waits on ("nothing until you say go").
 */
const NAMES_THE_PERSON = /(?<![a-z])you(?:rs?)?(?![a-z])/i;

/**
 * What makes a put-off an ask after all: it waits on a yes, or says
 * please ("nothing pending approval of the plan"). A yes that is
 * somebody's by name is theirs to give ("the judge's approval"), and
 * "decide" and "confirm" are none, being a council's and a gate's
 * words as often as the person's.
 *
 * Known wrong: the words for a yes are a list, and a put-off on one
 * it lacks is read as no ask. "A decision", "permission" and
 * "allowed" are left off it as "decide" is: a fence allows and a
 * step "needs no permission" far more often than the person is
 * asked for either, and each would ring for nothing. The person's
 * own name reads as the judge's does ("until Joel's approval"),
 * since nothing here knows it from a reviewer's. Each fails quiet:
 * it lists no new ask, and takes back none that stands.
 *
 * Known wrong the other way: a yes named after the word is read as
 * the person's ("the OK from the gate", "approval from the
 * council"), lists an ask and rings for nothing. Such a row is told
 * by its line, which opens "nothing" or "none" and holds the word
 * with "from", "by" or "of" and somebody who is not "you" after it.
 */
const WANTS_A_YES =
	/(?<![a-z]|'s\s)(?:approv\w*|sign(?:s|ed)?[- ]off|go[- ]ahead|green[- ]?li(?:ght\w*|t)|authori[sz]\w*|a yes|(?:an|the) ok(?:ay)?|please)(?![a-z])/i;

/**
 * What makes a put-off or a spaced reason an ask after all: it goes
 * on past its clause, to hold something back or to another sentence
 * ("nothing until the gate ends, but confirm the window"). What it
 * says comes next is no ask ("nothing until the verdict is in, then
 * the merge is mine").
 */
const GOES_ON =
	/[.;:!?]\s+\S|,\s+(?:but|except|unless|besides|beyond|yet|other than|apart from|aside from)\b/i;

/** A question mark that ends a line, with only its emphasis closing after it. */
const ENDS_ASKING = /\?[*_]*$/;

/** A line that is one item of a list. */
const LIST_ITEM = /^(?:[-*+]|\d+[.)])\s+/;

/** A line quoted from elsewhere. */
const QUOTED = /^>/;

/** A line set as a heading: by its marks, or wholly in bold. */
const HEADING = /^(?:#{1,6}\s|\*\*[^*]+\*\*$|__[^_]+__$)/;

/** How many of a reply's last paragraphs its mark is looked for in. */
const MARKED_WITHIN = 2;

/** A reply as it is read: without the characters nobody sees. */
function seen(text: string): string {
	return text.replace(UNSEEN, "");
}

/** A reply's paragraphs as their lines, its fenced code set aside. */
function paragraphs(text: string): string[][] {
	return seen(text)
		.replace(FENCED, "")
		.split(/\n\s*\n/)
		.map((block) =>
			block
				.split("\n")
				.map((line) => line.trim())
				.filter((line) => line !== ""),
		)
		.filter((lines) => lines.length > 0);
}

/** A line without the markdown it opens and closes with. */
function undressed(line: string): string {
	return line
		.replace(DRESSING, "")
		.replace(/[*_]+$/, "")
		.trim();
}

/** Whether a line, dressed or not, opens with a part's label. */
function labelled(line: string): boolean {
	return LABEL.test(undressed(line));
}

/**
 * A reply's paragraphs with each that opens on a part's label joined
 * to the one before it, so the labelled lines under a mark are in the
 * mark's paragraph however many blank lines its session set between
 * them.
 */
function underTheirMarks(all: readonly string[][]): string[][] {
	const joined: string[][] = [];
	for (const lines of all) {
		const before = joined.at(-1);
		if (before !== undefined && labelled(lines[0] ?? "")) before.push(...lines);
		else joined.push([...lines]);
	}
	return joined;
}

/** `next` said after `said` on one line, set off where `said` ends on no mark. */
function goingOn(said: string, next: string): string {
	if (said === "") return next;
	return /[.;:!?,]$/.test(said) ? `${said} ${next}` : `${said}; ${next}`;
}

/**
 * The lines under a mark as what they say: those before the first
 * label, which are plain, and each part its label says, a line with
 * no label under one going on from it.
 */
function lifted(under: readonly string[]): {
	plain: string[];
	parts: WantParts | undefined;
} {
	const plain: string[] = [];
	const parts: { -readonly [name in keyof WantParts]: string } = {};
	let saying: keyof WantParts | undefined;
	for (const line of under) {
		const label = LABEL.exec(line);
		const name =
			PART_OF[label?.[1]?.toLowerCase().replace("\u2019", "'") ?? ""];
		if (label !== null && name !== undefined) {
			saying = name;
			const said = undressed(line.slice(label[0].length));
			if (said !== "") parts[name] = goingOn(parts[name] ?? "", said);
		} else if (saying === undefined) plain.push(line);
		else parts[saying] = goingOn(parts[saying] ?? "", line);
	}
	return { plain, parts: Object.keys(parts).length > 0 ? parts : undefined };
}

/**
 * Whether what a mark says is a flat nothing: `nothing` or `none`,
 * alone or with its reason set off after it ("nothing, a peer
 * answered it."). "Nothing else", "nothing more" and "nothing yet"
 * are none: they say this reply adds no ask, and leave an earlier
 * one standing. Nor is a reason that holds something back ("nothing,
 * but ...") or ends on a question, or one that only puts off
 * ("nothing until the gate ends").
 */
function flatNothing(said: string): boolean {
	return nothingThen(FLAT, said, false);
}

/**
 * Whether what a mark says opens as `nothing` does and goes on only
 * with a reason set off after it that holds nothing back. A reason
 * that only puts off, or that a space alone sets off, counts where
 * `forNow` says a nothing for now does, and one that waits on the
 * person or a yes, or goes on to ask, counts nowhere.
 */
function nothingThen(nothing: RegExp, said: string, forNow: boolean): boolean {
	const opening = nothing.exec(said)?.[0];
	if (opening === undefined) return false;
	const rest = said.slice(opening.length);
	const off = SET_OFF.exec(rest)?.[0];
	if (off === undefined) return false;
	const reason = rest.slice(off.length).trim();
	if (HOLDS_BACK.test(reason)) return false;
	if (ITS_OWN.test(opening) && asksAllTheSame(reason)) return false;
	const spaced = BY_A_SPACE.test(off);
	const putsOff = (spaced ? PUTS_OFF_SPACED : PUTS_OFF).test(reason);
	const theirs = NAMES_THE_PERSON.test(reason) || WANTS_A_YES.test(reason);
	if (putsOff && theirs) return false;
	if ((spaced || putsOff) && GOES_ON.test(reason)) return false;
	return forNow || !(spaced || putsOff);
}

/** Whether the reason after a nothing of its own wants the person. */
function asksAllTheSame(reason: string): boolean {
	return WANTS_A_YES.test(reason) || BIDS.test(reason);
}

/**
 * Whether a reply's last line is the mark saying a flat nothing, as
 * `Needs you: nothing` does: its own word that nothing of it waits on
 * its person, which takes back a question an earlier reply asked.
 * Only the last line counts, as for an ending, so a mark higher up,
 * or one with a closing remark under it, takes nothing back; nor does
 * a quoted one, which is somebody else's.
 */
export function needsNothing(text: string): boolean {
	const bare = undressed(lastLineOf(seen(text)));
	if (!NEEDS_YOU.test(bare)) return false;
	return flatNothing(undressed(bare.replace(NEEDS_YOU, "")));
}

/** What a `Done:` or `Waiting:` line says to take a standing question back. */
const ASKED_NO_LONGER = /\bno longer asked\b/i;

/**
 * Whether a reply says of a question its session asked that it is
 * over: its last line ends the run `Done:` or `Waiting:` and says
 * `no longer asked`. Read where either word alone is no word on the
 * question, as in a reply to a peer, the person away or here
 * (question-stands.ts).
 */
export function saysAskOver(text: string): boolean {
	const ending = endingOf(text);
	const ends = ending === "done" || ending === "waiting";
	return ends && ASKED_NO_LONGER.test(lastLineOf(text));
}

/** What a marked reply asks: its line, and the parts said under it. */
interface Marked {
	readonly said: string;
	readonly parts: WantParts | undefined;
}

/**
 * What a reply says it needs its person for, where a line of its last
 * two paragraphs is marked `Needs you:`: what follows the mark, or,
 * where the mark stands alone, the lines under it, in its paragraph or
 * else the one after. Nothing where no line is marked, or the mark
 * says nothing.
 */
export function needsYouLine(text: string): string | undefined {
	return marked(text)?.said;
}

/**
 * What a reply's `Needs you:` mark asks, with the parts the labelled
 * lines under it say. Where the mark stands alone the lines under it
 * with no label are its line, and all of them where every one has a
 * label, so an ask is never without one.
 */
function marked(text: string): Marked | undefined {
	const all = underTheirMarks(paragraphs(text));
	const first = Math.max(0, all.length - MARKED_WITHIN);
	for (let within = all.length - 1; within >= first; within--) {
		const lines = all[within] ?? [];
		for (let at = lines.length - 1; at >= 0; at--) {
			const bare = undressed(lines[at] ?? "");
			if (!NEEDS_YOU.test(bare)) continue;
			const said = undressed(bare.replace(NEEDS_YOU, ""));
			const rest = lines.slice(at + 1);
			if (said !== "") {
				// A nothing for now with its reason after it asks nothing
				// either: on 10 December "nothing yet. Your go comes once the
				// gate ends." rang for its person as a question, and on 14
				// December "nothing until the verdict is in, ..." did, twice.
				if (NOTHING.test(said) || nothingThen(FOR_NOW, said, true)) {
					return undefined;
				}
				const under = rest.map(undressed).filter((line) => line !== "");
				return { said, parts: lifted(under).parts };
			}
			const under = (rest.length > 0 ? rest : (all[within + 1] ?? []))
				.map(undressed)
				.filter((line) => line !== "");
			if (under.length === 0) return undefined;
			const { plain, parts } = lifted(under);
			return { said: (plain.length > 0 ? plain : under).join("; "), parts };
		}
	}
	return undefined;
}

/**
 * The question a reply ends on: its last line, or the line its closing
 * list of choices stands under, where that ends in a question mark.
 */
function endsOn(text: string): string | undefined {
	const lines = paragraphs(text).flat();
	let at = lines.length - 1;
	// Its choices, when it closes on a list: the question is over them.
	while (
		at > 0 &&
		LIST_ITEM.test(lines[at] ?? "") &&
		!ENDS_ASKING.test(lines[at] ?? "")
	) {
		at--;
	}
	const line = lines[at];
	if (line === undefined || QUOTED.test(line)) return undefined;
	if (!ENDS_ASKING.test(line)) return undefined;
	// A heading over a list is what the list is about, not an ask,
	// numbered or not.
	if (at < lines.length - 1 && HEADING.test(line.replace(LIST_ITEM, ""))) {
		return undefined;
	}
	return line;
}

/**
 * The line of a reply that asks its person something: what its
 * `Needs you:` mark says. Nothing where it is unmarked, whatever
 * question it ends on, or ends `Done:` or `Waiting:`, which say
 * nothing is left for them. A `Blocked:` line is no ask here: it says
 * its own want.
 */
export function askIn(text: string): string | undefined {
	if (endingOf(text) !== undefined) return undefined;
	return needsYouLine(text);
}

/**
 * The parts of the ask a reply makes, as the labelled lines under its
 * mark say them, each as it was written: nothing where it asks
 * nothing ({@link askIn}) or says no part.
 */
export function askPartsIn(text: string): WantParts | undefined {
	if (endingOf(text) !== undefined) return undefined;
	return marked(text)?.parts;
}

/**
 * Whether a reply asked only by the question it ends on: no mark says
 * what it needs, and it says no ending. Such a reply listed its
 * session until 15 December 2026, and lists nothing since.
 */
export function askedOnlyByClosing(text: string): boolean {
	if (endingOf(text) !== undefined) return false;
	return needsYouLine(text) === undefined && endsOn(text) !== undefined;
}
