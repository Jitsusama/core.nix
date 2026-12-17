/**
 * What a session points the person at to look at: a pull request, a
 * page, a file, a diff, a terminal. Kept for the launcher's look list,
 * where the person opens each in its place or clears it.
 *
 * Joel, 8 November, of things sessions want him to see: nothing opens by
 * itself, "but we need to make sure they don't time out and don't get
 * confused with other things". So a look is a record of its own, one
 * file each in a folder of its own, apart from notices and Needs You,
 * and nothing here ever takes one away: it stays, through reboots, until
 * the launcher marks it opened or cleared, or deletes it. Each says whose
 * it is, what it is and why he should look.
 *
 * One file a look, so sessions pointing at once never race on a shared
 * file. A look at the same thing from the same session, or another on
 * its quest, replaces the first in its place rather than doubling it: a
 * change's tabs and diffs are the change, a page's fragment is the page,
 * and looks a session sets on one thread fold whatever they open. Titles
 * never fold, since sessions reword them (2RCBOJ, 12 November).
 *
 * A look is read only from the file named for its id. Any session can
 * write a file into the folder, and found by the id a file holds, a
 * second file copying a waiting look's id stood on his list and, being
 * newer, was the look an answer found: a pick only the copy offered was
 * kept in the real look's file. A file named for another look than it
 * holds is no look, and nor is one whose name begins with a dot. That
 * one rule is also what keeps every write of a look inside the folder:
 * a look is written to the file its id names, and only an id that is a
 * plain file's name is ever read. What a session writes over a look's
 * own file is not held here, nor a file under a new id that names
 * another session as its own.
 *
 * Joel, 12 November, of a list that had held 45: "how many of those are
 * actually useful to me as a human?" So a look says whether it asks for
 * something back. One that only shows leaves once he has opened it, and
 * expires a day after it was pointed at, its owner told; one that asks
 * lasts until it is answered, taken back, or its quest ends. Its owner
 * takes it back whether he has opened it or not, and so can any later
 * session on its quest.
 *
 * Joel, 25 November: "my for you list is messy with pi session stuff
 * that by the time i get to it is out of date". So, as WCJQSG ruled: a
 * look that offers no choices and takes none of his words leaves once
 * opened, as one that only shows does; one with choices leaves a day
 * after he opened it, unless its owner points at it again; and every
 * look of a session that has ended leaves with it.
 *
 * Joel, 11 November: "anything that is going to fight for my attention
 * is easy for me to engage with, even if i engage with it later. if it
 * is no longer applicable because i took too long and things have
 * changed, it should disappear." So a look carries its own context in
 * his words, what it is, why and what he's asked, and refuses the
 * agents' own talk (message and quest ids, peer addresses, paths, code);
 * and its session takes it back, or its quest's end does, once it no
 * longer applies.
 *
 * A look that asks for a word back names its choices, so the launcher
 * can answer it where he is (2RCBOJ, 12 November): the launcher steers
 * the pick to the session, which answers the look here and tells its
 * agent. Only sessions write a look's file once it is kept, apart from
 * the launcher marking it opened or cleared.
 */

import { createHash } from "node:crypto";
import { readdirSync, readFileSync } from "node:fs";
import { readdir, readFile } from "node:fs/promises";
import { basename, join } from "node:path";
import { readSettledOff } from "../../internal/files/settled-read.ts";
import type { Stamped } from "../../internal/files/stamped-read.ts";
import type { SaidNoticeKind } from "../../internal/session/notice-kind.ts";
import { type GivenAnswer, isRaising } from "../../internal/session/wants.ts";
import { writeWhole } from "../../internal/write-whole.ts";
import { sessionAddress } from "../address.ts";
import type { LookCopy } from "./copy.ts";
import { CALL_AGAIN, targetCall, targetRefusal } from "./target.ts";

/** The kinds of thing a look opens, each in its own place. */
export const LOOK_KINDS = ["pr", "page", "file", "diff", "terminal"] as const;

/** What a look opens. */
export type LookKind = (typeof LOOK_KINDS)[number];

/**
 * Where a look stands: waiting for the person, done with by them, or
 * resolved without them, since what it pointed at merged or closed.
 */
export type LookState =
	| "waiting"
	| "opened"
	| "cleared"
	| "resolved"
	| "expired";

/** The states in which a look still stands on the person's list. */
const STANDING: readonly LookState[] = ["waiting", "opened"];

/** How long a look that asks nothing back stays on the list. */
export const SHOWING_LASTS_MS = 24 * 60 * 60 * 1000;

/**
 * How long a look with choices stays once the person has opened it,
 * unless its owner points at it again with words true now (WCJQSG for
 * Joel, 25 November: "my for you list is messy with pi session stuff
 * that by the time i get to it is out of date").
 */
export const OPENED_LASTS_MS = 24 * 60 * 60 * 1000;

/**
 * How long a look stands for a session the mesh has never heard of
 * before it counts as ended: a session publishes its presence as it
 * starts, so one with none this long after pointing is not on the mesh.
 */
export const UNHEARD_CELL_MS = 10 * 60 * 1000;

/** An ask that wants nothing back: "Nothing, just to see". */
const ONLY_TO_SEE =
	/^\s*(?:nothing|none|no action|fyi|for your information)\b|\b(?:just|only) (?:to|so you) (?:see|read|know|look)\b/i;

/**
 * An act that wants nothing back: the whole button is Just See, or the
 * like. Read off the act alone, never a first form's ask, where "Just
 * look at it and say" still asks.
 */
const ONLY_TO_SEE_ACT =
	/^(?:just|only) (?:see|read|look)(?: at)?(?: it)?[.!]?$/i;

/** How a look is resolved when the hypha it was for ends. */
const ENDED = "its hypha ended";

/** How `ENDED` was written on a look before the tool was named hypha. */
const OLD_ENDED = "its quest ended";

/** How a look was resolved, in today's words whenever it was written. */
export function saidResolution(how: LookResolution): LookResolution {
	return how === OLD_ENDED ? ENDED : how;
}

/**
 * How a look was resolved without the person: its change merged or
 * closed, or their own account reviewed it on GitHub (github.ts);
 * its session took it back; or the hypha it was for ended. A look
 * resolved while the tool was named quest keeps `OLD_ENDED`, which is
 * read as the same.
 */
export type LookResolution =
	| "merged"
	| "closed"
	| `reviewed by ${string}`
	| "taken back"
	| "replaced"
	| "seen"
	| typeof ENDED
	| typeof OLD_ENDED
	| "its session ended"
	| "its session carried on"
	| "cleared by you"
	| `answered: ${string}`;

/** The most words a look's why may run to: a sentence, read at a glance. */
export const WHY_WORDS = 40;

/** The most words a look's ask may run to. */
export const ASK_WORDS = 30;

/** The most choices a look offers, so its row holds them all. */
export const MOST_CHOICES = 4;

/** The most words a choice runs to: a button's label. */
export const CHOICE_WORDS = 4;

/** The most characters a look's happened runs to: a line, read at a glance. */
export const HAPPENED_CHARACTERS = 100;

/** The most characters a look's matters runs to: two lines. */
export const MATTERS_CHARACTERS = 200;

/** The fewest words a stake says something in: "None." says nothing. */
const STAKE_WORDS = 4;

/** The most words a look's act runs to: what he presses. */
export const ACT_WORDS = 4;

/** One answer a look offers, as the launcher shows it and steers it back. */
export interface LookChoice {
	readonly value: string;
	readonly label: string;
	/** What follows once he picks it, in a sentence. */
	readonly follows?: string;
}

/**
 * What a look wants back, as its second form says it: the choices he
 * picks from, each with what follows, and whether he may answer in his
 * own words.
 */
export interface LookWants {
	readonly choices?: readonly {
		readonly label: string;
		readonly follows: string;
	}[];
	readonly words?: boolean;
}

/** What a look is about: what opens, and what it is called. */
export interface LookAbout {
	readonly kind: LookKind;
	readonly target: string;
	readonly title: string;
}

/** One thing a session points the person at. */
export interface Look {
	readonly v: 1;
	/** Stable for one session's look at one thing. */
	readonly id: string;
	/** When it was pointed at, as an ISO time. */
	readonly at: string;
	/**
	 * Which lay of its thing this look is: twelve hex made where it is
	 * laid anew, and kept as it was where it is laid again in place. Its
	 * want says it, so an answer kept for one look meets no later look
	 * that reads the same. A look laid before looks carried one has none
	 * for as long as it stands: a want whose ask gained one would stand
	 * again as new.
	 */
	readonly lay?: string;
	/** The session pointing, and the address it signs with. */
	readonly session: string;
	readonly address?: string;
	/**
	 * The cell it leads to: its session's own address, which no other
	 * session on its quest shares, so the launcher reads it rather than
	 * searching every session (Y2YBTS and 85PKB2, 20 November). It names
	 * the session as it pointed, and stays so once that session ends: the
	 * launcher's agents daemon is to lead an ended cell to its quest's own
	 * session (its half of G, due 20 November). A look kept before looks
	 * carried one has none.
	 */
	readonly cell?: string;
	/** The quest it has loaded. */
	readonly quest?: string;
	readonly kind: LookKind;
	/**
	 * What opens: a URL for a pull request or a page, an absolute path
	 * for a file, a diff's file or URL, or a session id for a terminal.
	 */
	readonly target: string;
	/** What it is, in a few words. */
	readonly title: string;
	/** Why the person should look, in a sentence. */
	readonly why: string;
	/**
	 * What the person is asked to do, with the choices, or that it is
	 * only to see; none on a look kept before looks carried one.
	 */
	readonly ask?: string;
	/** The answers it offers, for a look that asks for a word back. */
	readonly choices?: readonly LookChoice[];
	/**
	 * The look's second form, kept beside the first so a reader that
	 * knows only the first still shows it (the launcher reads version 1
	 * alone): what happened and why it matters to him, in his words; what
	 * he presses; what it wants back; and what it is about. A look kept
	 * before these has none. Once every reader reads them, `v` turns 2.
	 */
	readonly happened?: string;
	readonly matters?: string;
	readonly act?: string;
	/**
	 * What it wants back. Named apart from `answer`, which holds what he
	 * answered, as every reader of the first form reads it.
	 */
	readonly wants?: LookWants;
	readonly about?: LookAbout;
	/**
	 * Whether it wants something back from the person; a look kept before
	 * looks said counts as asking.
	 */
	readonly asks?: boolean;
	/** When it stops being worth his time, as an ISO time; none, never. */
	readonly expiresAt?: string;
	/** The thread its session set, folding its looks whatever they open. */
	readonly thread?: string;
	/**
	 * Which of the person's kinds of notice its session says it is
	 * (lib/internal/session/notice-kind.ts), named apart from `kind`,
	 * which is what the look opens. Only on a look with no choices: one
	 * with choices needs him by what it is. A look its session marked
	 * nothing on has none, and a reader takes it as might interest him.
	 */
	readonly noticeKind?: SaidNoticeKind;
	/**
	 * Which showing of the look this is: a count from one, one more each
	 * time it is pointed at, since a look pointed at again keeps its id
	 * and its place and nothing else tells the two apart. An answer may
	 * name the showing it read, and is then taken only while this still
	 * says it. A look kept before looks counted has none.
	 */
	readonly raised?: number;
	/** Waiting until the launcher says the person opened or cleared it. */
	readonly state: LookState;
	/**
	 * When it was first seen opened, as an ISO time: stamped by
	 * {@link openLook}, or by the looks clock for one the launcher marked
	 * opened in its file. A look pointed at again stands unopened.
	 */
	readonly openedAt?: string;
	/**
	 * Set where word from away opened it ({@link seeLook}) rather than
	 * the person's own screen, so the record says which a later reader
	 * has before it. A look pointed at again says nothing of it.
	 */
	readonly openedBy?: "word";
	/** How it resolved, and when, once its change merged or closed. */
	readonly how?: LookResolution;
	readonly resolvedAt?: string;
	/** The choice's value the person answered with, and when. */
	readonly answer?: string;
	readonly answeredAt?: string;
	/** Whether the answer is his own words rather than a choice. */
	readonly answeredInWords?: boolean;
	/**
	 * Where the whole of the file it names lies in a quest's record, for
	 * a list read on a machine the file is not on (see copy.ts): kept
	 * once the look's raise has laid it there. A file is whatever was
	 * written to it, so a reader holds this to its shape before using it.
	 */
	readonly copy?: LookCopy;
}

/** What a session says to point the person at something. */
export interface Pointing {
	readonly kind: LookKind;
	readonly target: string;
	readonly title: string;
	readonly why: string;
	readonly ask: string;
	/** The labels of the answers it offers, when it asks for a word back. */
	readonly choices?: readonly string[];
	/** A thread of the session's, such as a question's id, to fold on. */
	readonly thread?: string;
	/**
	 * The second form, which a session says in place of why and ask:
	 * what happened, why it matters to him, what he presses, and what
	 * follows each choice, in the order of `choices`. Given happened, the
	 * look keeps its why and ask as the first form says them, made from
	 * these.
	 */
	readonly happened?: string;
	readonly matters?: string;
	readonly act?: string;
	readonly follows?: readonly string[];
	/** Whether he may answer in his own words. */
	readonly words?: boolean;
	/**
	 * Which of his kinds of notice the session says it is, kept only on
	 * a look with no choices.
	 */
	readonly noticeKind?: SaidNoticeKind;
	/**
	 * What he would notice or what can't be undone, in one sentence, for
	 * a look whose choices say only when or whether to begin: read after
	 * why it matters, in both forms.
	 */
	readonly stake?: string;
}

/**
 * A pointing said in the second form, with its first form made from it:
 * why is what happened then why it matters, and ask is the act, then
 * its choices. Answers it as said when it says no happened.
 */
export function inBothForms(pointing: Pointing): Pointing {
	if (pointing.happened === undefined) return pointing;
	const happened = sentence(pointing.happened);
	const matters = sentence(mattersOf(pointing));
	const labels = (pointing.choices ?? []).map((one) => one.trim());
	const act = (pointing.act ?? "").trim();
	return {
		...pointing,
		why: [happened, matters].join(" ").trim(),
		ask: labels.length > 0 ? `${act}: ${labels.join(", or ")}.` : act,
	};
}

/**
 * Why a pointing matters with its stake after it, where it says one:
 * no reader knows a stake, so each reads it where it reads why the
 * look matters, and the two share that part's bound.
 */
function mattersOf(pointing: Pointing): string {
	const matters = (pointing.matters ?? "").trim();
	const stake = sentence(pointing.stake ?? "");
	return stake === "" ? matters : `${sentence(matters)} ${stake}`;
}

/** `text` trimmed, ending as a sentence ends. */
function sentence(text: string): string {
	const trimmed = text.trim();
	if (trimmed === "" || /[.!?]$/.test(trimmed)) return trimmed;
	return `${trimmed}.`;
}

/** Whose a look is. */
export interface Pointer {
	readonly session: string;
	readonly address?: string;
	readonly quest?: string;
}

/** Whether a value names a look's kind. */
export function isLookKind(value: unknown): value is LookKind {
	return typeof value === "string" && LOOK_KINDS.some((kind) => kind === value);
}

/** The id a new look keeps: its quest's, or else its session's, at what it folds on. */
function lookId(pointer: Pointer, fold: string): string {
	return createHash("sha256")
		.update(`${pointer.quest ?? pointer.session}\0${fold}`)
		.digest("hex")
		.slice(0, 16);
}

/**
 * The lay of a look laid anew at `at`: twelve hex over its kind, its
 * target, the whole of what it asks and the millisecond it was laid,
 * so two looks in the same words at one target name different lays.
 */
function layOf(pointing: Pointing, at: string): string {
	const { kind, target, title, why, ask, choices = [] } = pointing;
	return createHash("sha256")
		.update(JSON.stringify([kind, target, title, why, ask, choices, at]))
		.digest("hex")
		.slice(0, 12);
}

/**
 * What a look at `kind` and `target` folds on: a change's own URL for a
 * look at it or its diff, tabs and fragments aside; a page without its
 * fragment; anything else as it opens.
 */
function foldOf(kind: LookKind, target: string): string {
	const trimmed = target.trim();
	const url = /^https?:\/\//.test(trimmed);
	if (url && (kind === "pr" || kind === "diff"))
		return `change ${changeKey(trimmed)}`;
	if (url && kind === "page")
		return `page ${trimmed.replace(/#.*$/, "").replace(/\/+$/, "")}`;
	return `${kind} ${trimmed}`;
}

/** Whether `look` is `pointer`'s to replace, take back or expire: its session's, or its quest's. */
export function heldBy(look: Look, pointer: Pointer): boolean {
	return (
		look.session === pointer.session ||
		(pointer.quest !== undefined && look.quest === pointer.quest)
	);
}

/** Whether `look` still stands on the person's list. */
function stands(look: Look): boolean {
	return STANDING.includes(look.state);
}

/**
 * Whether the person's answer to `look` still reaches its session: one
 * standing, or one its own session took back as it carried on, since a
 * pick he made in the launcher may land just after the take-back, and
 * his words are worth more than the order they came in.
 */
function answerable(look: Look): boolean {
	return stands(look) || look.how === "its session carried on";
}

/**
 * Whether a pointing wants something back: choices, his own words, or
 * an ask beyond seeing, read off the act when it is said in the second
 * form.
 */
function asksBack(pointing: Pointing): boolean {
	if ((pointing.choices?.length ?? 0) > 0 || pointing.words === true)
		return true;
	return pointing.happened === undefined
		? !ONLY_TO_SEE.test(pointing.ask)
		: !ONLY_TO_SEE_ACT.test((pointing.act ?? "").trim());
}

/** The second form's fields of a look, for one said in it; none else. */
function secondForm(pointing: Pointing): Partial<Look> {
	if (pointing.happened === undefined) return {};
	const labels = (pointing.choices ?? []).map((one) => one.trim());
	const follows = pointing.follows ?? [];
	const wants: LookWants = {
		...(labels.length > 0
			? {
					choices: labels.map((label, at) => ({
						label,
						follows: (follows[at] ?? "").trim(),
					})),
				}
			: {}),
		...(pointing.words === true ? { words: true } : {}),
	};
	return {
		happened: pointing.happened.trim(),
		matters: mattersOf(pointing),
		act: (pointing.act ?? "").trim(),
		...(wants.choices || wants.words ? { wants } : {}),
		about: {
			kind: pointing.kind,
			target: pointing.target.trim(),
			title: pointing.title.trim(),
		},
	};
}

/** Why a pointing can't be kept, or nothing when it can. */
export function refusalOf(said: Pointing): string | undefined {
	if (said.target.trim() === "")
		return `A look needs what it opens. ${targetCall(said.kind)}`;
	const second = said.happened !== undefined;
	if (second && (said.why.trim() !== "" || said.ask.trim() !== ""))
		return "A look said in its second form makes its why and ask from what happened, why it matters and its act; give one form, not both.";
	// Only the second form keeps what it wants back, so the first would
	// stand asking for words it could never take.
	if (!second && said.words === true)
		return "A look takes his own words only when said in its second form: what happened, why it matters and its act.";
	if (second) {
		const refused = secondFormRefusal(said);
		if (refused) return refused;
	}
	const pointing = inBothForms(said);
	if (pointing.title.trim() === "")
		return `A look needs what it is, in a few words. ${CALL_AGAIN} title set to those words.`;
	if (pointing.why.trim() === "") {
		return "A look needs why the person should look, so it isn't mistaken for something else.";
	}
	if (pointing.ask.trim() === "") {
		return "A look needs what the person is asked to do and the choices, or that it is only to see.";
	}
	// The second form's words were read above, by its own limits; its
	// why and ask are made from them, so only the title is read here.
	const talk = agentTalkIn(
		second ? { ...pointing, why: "", ask: "" } : pointing,
	);
	if (talk) return talk;
	const choices = choiceRefusal(pointing.choices ?? []);
	if (choices) return choices;
	// Only as show_person says a look: the ask tool parks a question in
	// the first form by its own options, where Yes and No are his answer.
	if (second && asksOnlyAGo(pointing) && !saysAStake(pointing)) return GO_ASKED;
	const opens = targetRefusal(pointing.kind, pointing.target);
	return opens ? `${opens} ${targetCall(pointing.kind)}` : undefined;
}

/** The words a choice says when or whether to begin in. */
const GO_WORDS: ReadonlySet<string> = new Set(
	`go ahead start begin proceed continue approve ok okay yes no not yet
	hold wait do don't let's run now tonight today tomorrow later soon
	morning afternoon evening night noon midnight am pm minute minutes
	hour hours day days week weeks weekend month monday tuesday wednesday
	thursday friday saturday sunday`.split(/\s+/),
);

/** The words that join those and say nothing alone: On and Off is a switch. */
const JOINING_WORDS: ReadonlySet<string> = new Set(
	"it on off the at a an in and or this next first then for until after to".split(
		" ",
	),
);

/**
 * Whether every choice of `pointing` says only when or whether to
 * begin. Such a look asks his go, and work he asked for needs none
 * (Joel, 13 December 2026, of one that offered Tonight, Sunday
 * Afternoon and Not Yet): the session decides, does it and says what
 * it decided. It is read off the choices alone, so a go asked in
 * other words passes, and a real choice said as Yes and No is sent
 * back to name what each does.
 */
function asksOnlyAGo(pointing: Pointing): boolean {
	const labels = pointing.choices ?? [];
	return labels.length > 0 && labels.every(saysOnlyAGo);
}

/**
 * Whether `label` holds a word for when or whether to begin and, past
 * the words that join them, no other: a figure is no word, so 9 PM is
 * a time and 2 is a count.
 */
function saysOnlyAGo(label: string): boolean {
	const words = label.toLowerCase().match(/[a-z']+/g) ?? [];
	return (
		words.some((word) => GO_WORDS.has(word)) &&
		words.every((word) => GO_WORDS.has(word) || JOINING_WORDS.has(word))
	);
}

function saysAStake(pointing: Pointing): boolean {
	return (pointing.stake ?? "").trim() !== "";
}

/**
 * Whether `pointing` asks his go and is kept for the stake it says:
 * what the tool counts beside the refusals, since a door every look
 * passes by is no rule.
 */
export function goByStake(pointing: Pointing): boolean {
	return asksOnlyAGo(pointing) && saysAStake(pointing);
}

/** What a look that names the agents' own talk is told of writing. */
const PLAIN =
	"Write it for the person, in plain words that say what it means for him.";

/**
 * The parts of a look's first form, which show_person takes none of:
 * a refusal that names one says no call, since no call would write it
 * again. No session says a look in that form through the tool.
 */
const FIRST_FORM_ONLY: ReadonlySet<string> = new Set(["why", "ask"]);

/**
 * Those of a look's `parts`, each under the name show_person takes it
 * by, whose words hold the agents' own talk, and what that talk is;
 * nothing when none does. It answers for one kind of talk, the first
 * read, and names every part that holds it, each once: the names are
 * what the refusal's call says to write again, and a look told of the
 * first alone would meet the same rule for the next.
 */
function talkIn(
	parts: readonly (readonly [string, string])[],
): { readonly parts: readonly string[]; readonly what: string } | undefined {
	for (const [pattern, what] of AGENT_TALK) {
		const held = parts.filter(([, text]) => pattern.test(text));
		if (held.length > 0)
			return { parts: [...new Set(held.map(([part]) => part))], what };
	}
	return undefined;
}

/** `names` as running words: one, one and another, or one, two and three. */
function inWords(names: readonly string[]): string {
	const last = names.at(-1) ?? "";
	return names.length < 2
		? last
		: `${names.slice(0, -1).join(", ")} and ${last}`;
}

/** Why a look whose `parts` hold the agents' own talk is refused, if any does. */
function talkRefusal(
	parts: readonly (readonly [string, string])[],
): string | undefined {
	const talk = talkIn(parts);
	if (!talk) return undefined;
	const rule = `A look names ${talk.what}, which the person can't place. ${PLAIN}`;
	const taken = talk.parts.filter((part) => !FIRST_FORM_ONLY.has(part));
	return taken.length === 0
		? rule
		: `${rule} ${CALL_AGAIN} ${inWords(taken)} written without it.`;
}

/**
 * The agents' own talk in what a look says, which the person can't place
 * when he reaches it later (Joel, 11 November: "it is too hard for me to
 * parse"), or nothing when it reads as written for him.
 */
function agentTalkIn(pointing: Pointing): string | undefined {
	const talk = talkRefusal([
		["title", pointing.title],
		["why", pointing.why],
		["ask", pointing.ask],
	]);
	if (talk) return talk;
	if (PATH.test(`${pointing.why} ${pointing.ask}`)) {
		return `A look's why and ask name no path: what opens is its target. ${PLAIN}`;
	}
	if (wordsIn(pointing.why) > WHY_WORDS)
		return `A look's why is a sentence, at most ${WHY_WORDS} words.`;
	if (wordsIn(pointing.ask) > ASK_WORDS)
		return `A look's ask is at most ${ASK_WORDS} words.`;
	return undefined;
}

/**
 * Why a look said in its second form can't be kept, or nothing when it
 * can: the limits the launcher's For You lays it out by (QGB4ON, 22
 * November), so each reads whole in its place.
 */
function secondFormRefusal(pointing: Pointing): string | undefined {
	const happened = (pointing.happened ?? "").trim();
	const matters = (pointing.matters ?? "").trim();
	const stake = (pointing.stake ?? "").trim();
	const act = (pointing.act ?? "").trim();
	if (happened === "")
		return `A look needs what happened, in a sentence written for him. ${CALL_AGAIN} happened set to that sentence.`;
	if (matters === "")
		return `A look needs why what happened matters to him. ${CALL_AGAIN} matters set to what it changes for him.`;
	if (act === "")
		return `A look needs its act: the words on what he presses, such as Review It. ${CALL_AGAIN} act set to those words, or to Just See where it asks nothing back.`;
	if (happened.length > HAPPENED_CHARACTERS)
		return `A look's happened is at most ${HAPPENED_CHARACTERS} characters; it is ${happened.length}. ${CALL_AGAIN} happened as ${ONE_SENTENCE}, in at most ${HAPPENED_CHARACTERS} characters, and ${THE_REST}.`;
	if (moreThanASentence(happened))
		return `A look's happened is one plain sentence, since its why reads it beside what matters. ${CALL_AGAIN} happened as ${ONE_SENTENCE}, and ${THE_REST}.`;
	if (
		stake !== "" &&
		(moreThanASentence(stake) || wordsIn(stake) < STAKE_WORDS)
	)
		return `A look's stake is one sentence of what he would notice or what can't be undone. ${CALL_AGAIN} stake as ${ONE_SENTENCE}, of at least ${STAKE_WORDS} words.`;
	const whole = mattersOf(pointing).length;
	const both = stake === "" ? "matters" : "matters with its stake";
	if (whole > MATTERS_CHARACTERS)
		return `A look's ${both} is at most ${MATTERS_CHARACTERS} characters; it is ${whole}. ${CALL_AGAIN} ${both} cut to at most ${MATTERS_CHARACTERS} characters.`;
	if (wordsIn(act) > ACT_WORDS || !titleCased(act))
		return `A look's act is a button: at most ${ACT_WORDS} words in Title Case, such as Review It. ${CALL_AGAIN} act so written.`;
	const labels = pointing.choices ?? [];
	if (labels.some((one) => !titleCased(one.trim())))
		return `A look's choices are labels in Title Case, such as Keep It or Roll It Back. ${CALL_AGAIN} choices so written.`;
	const follows = pointing.follows ?? [];
	if (follows.length !== labels.length)
		return `A look says what follows each choice: ${labels.length} choices, ${follows.length} follows. ${CALL_AGAIN} ${followsFor(labels.length)}, in the order of choices.`;
	if (follows.some((one) => one.trim() === "" || moreThanASentence(one)))
		return `A look's follows say in one sentence what happens once he picks that choice. ${CALL_AGAIN} each of follows as ${ONE_SENTENCE}.`;
	const parts: readonly (readonly [string, string])[] = [
		["happened", happened],
		["matters", matters],
		...(stake === "" ? [] : [["stake", stake] as const]),
		["act", act],
		...follows.map((one) => ["follows", one] as const),
	];
	const talk = talkRefusal(parts);
	if (talk) return talk;
	const pathed = parts.filter(([, text]) => PATH.test(text));
	if (pathed.length === 0) return undefined;
	const named = inWords([...new Set(pathed.map(([part]) => part))]);
	return `A look's words name no path: what opens is its target. ${CALL_AGAIN} ${named} written without a path.`;
}

/**
 * What a sentence is held to, as a call says it: the test below reads
 * a stop before a space or a line break as a second sentence, so a
 * call that said only "one sentence" would leave 9 a.m. to be sent
 * again as it was. Every call that asks for a sentence says it, since
 * the rule that reads one comes after the rule the call follows.
 */
const ONE_SENTENCE =
	"one sentence, which has no . ! or ? before a space or a line break";

/** What a look that asks only his go, and says no stake, is told. */
const GO_ASKED = `A look whose every choice says only when or whether to begin asks his go for work he asked for, which needs none (Joel, 13 December 2026: "you don't need my go for shit on the move"). Unless he would notice it or it can't be undone, decide it, do it, and say what you decided. ${CALL_AGAIN} stake as ${ONE_SENTENCE}, of what he would notice or what can't be undone, fitting with matters in ${MATTERS_CHARACTERS} characters, or with choices that each name what it does, such as Keep It and Roll It Back.`;

/**
 * Where a call says what a happened can't hold goes, with what that
 * part runs to: matters is read next, and the rest moved there could
 * take it past its own bound.
 */
const THE_REST = `the rest moved to matters, which runs to at most ${MATTERS_CHARACTERS} characters`;

/**
 * What a call says to send where a look's follows don't count with its
 * `choices`. The count is read before the most a look offers, so past
 * that the call says the cut: follows written for five would be
 * refused next.
 */
function followsFor(choices: number): string {
	return choices > MOST_CHOICES
		? `choices cut to at most ${MOST_CHOICES}, and for each a follows of ${ONE_SENTENCE}`
		: `as many follows as choices, each ${ONE_SENTENCE}`;
}

/** A path in running words: one from the home, or two folders deep. */
const PATH = /(?:^|\s)(?:~\/|\/[\w.-]+\/)/;

/** The short words Title Case leaves small, inside a label. */
const SMALL_WORDS = new Set([
	"a",
	"an",
	"and",
	"as",
	"at",
	"but",
	"by",
	"for",
	"in",
	"nor",
	"of",
	"on",
	"or",
	"per",
	"the",
	"to",
	"via",
]);

/**
 * Whether `label` reads in Title Case: its first word and every word
 * past the short ones begin in a capital or a digit, or are a name
 * spelled with a capital inside, such as macOS or iPhone. A symbol or
 * an emoji is not a word in Title Case.
 */
function titleCased(label: string): boolean {
	const words = label.split(/\s+/).filter((word) => word !== "");
	return words.every(
		(word, at) =>
			/^[\p{Lu}\p{N}]/u.test(word) ||
			/^\p{Ll}+\p{Lu}/u.test(word) ||
			(at > 0 && SMALL_WORDS.has(word)),
	);
}

/** Abbreviations whose full stop ends no sentence. */
const ABBREVIATIONS = /\b(?:e\.g|i\.e|etc|vs|approx|incl)\./gi;

/** Whether `text` runs past one sentence. */
function moreThanASentence(text: string): boolean {
	return /[.!?]\s+\S/.test(text.trim().replace(ABBREVIATIONS, ""));
}

/** Why a look's choices can't be offered, or nothing when they can. */
function choiceRefusal(choices: readonly string[]): string | undefined {
	if (choices.length > MOST_CHOICES)
		return `A look offers at most ${MOST_CHOICES} choices. ${CALL_AGAIN} choices cut to at most ${MOST_CHOICES}, and follows to match.`;
	const labels = choices.map((one) => one.trim());
	if (labels.some((one) => one === ""))
		return `A look's choice needs words. ${CALL_AGAIN} no empty label among choices, and follows to match.`;
	if (new Set(labels.map((one) => one.toLowerCase())).size < labels.length)
		return `A look's choices each say something different. ${CALL_AGAIN} no two of choices alike, and follows to match.`;
	if (labels.some((one) => wordsIn(one) > CHOICE_WORDS))
		return `A look's choice is a label, at most ${CHOICE_WORDS} words. ${CALL_AGAIN} each of choices cut to at most ${CHOICE_WORDS} words.`;
	const talk = talkIn(labels.map((one) => ["choices", one] as const));
	return talk
		? `A look's choice names ${talk.what}, which the person can't place. ${CALL_AGAIN} choices written without it.`
		: undefined;
}

/** What gives the agents' talk away, and what each is called. */
const AGENT_TALK: readonly (readonly [RegExp, string])[] = [
	[/\[[0-9a-f]{8}\]/, "a mesh message's id"],
	[/\b[A-Z]{4}-\d{8}-[A-Z0-9]{6}\b/, "a hypha's or document's id"],
	// Six capitals or digits, as a session signs: WCJQSG, 85PKB2.
	[/\b(?=[A-Z0-9]{0,5}[A-Z])[A-Z0-9]{6}\b/, "a session's address"],
	[/`/, "code"],
];

/** How many words `text` runs to. */
function wordsIn(text: string): number {
	return text.split(/\s+/).filter((word) => word !== "").length;
}

/**
 * Keep a look for the person in `dir`, in the place of the earliest look
 * standing that this session or its quest pointed at the same thing or
 * on the same thread; any other such look resolves as replaced. Answers
 * the look kept.
 */
export function pointAt(
	dir: string,
	said: Pointing,
	pointer: Pointer,
	now: Date = new Date(),
): Look {
	const pointing = inBothForms(said);
	const fold = foldOf(pointing.kind, pointing.target);
	const thread = pointing.thread?.trim() || undefined;
	const folded = looksIn(dir).filter(
		(one) =>
			stands(one) &&
			heldBy(one, pointer) &&
			(foldOf(one.kind, one.target) === fold ||
				(thread !== undefined && one.thread === thread)),
	);
	// Newest first, so the earliest place is the last.
	const place = folded.at(-1);
	for (const one of folded.slice(0, -1))
		markResolvedLook(dir, one, "replaced", now);
	const asks = asksBack(pointing);
	const id = place?.id ?? lookId(pointer, thread ? `thread ${thread}` : fold);
	// Counted on from whatever the file last held, standing or not: an
	// id is its thing's for good, so a look answered and pointed at
	// again would otherwise say the first showing twice.
	const shown = lookNow(dir, id)?.raised ?? 0;
	const at = place?.at ?? now.toISOString();
	// Named only where it is laid anew: in place it keeps what it had, a
	// lay or none, so the want standing for it says the ask it said.
	const lay = place === undefined ? layOf(pointing, at) : place.lay;
	const look: Look = {
		v: 1,
		id,
		at,
		...(lay === undefined ? {} : { lay }),
		session: pointer.session,
		...(pointer.address ? { address: pointer.address } : {}),
		cell: sessionAddress(pointer.session),
		...(pointer.quest ? { quest: pointer.quest } : {}),
		kind: pointing.kind,
		target: pointing.target.trim(),
		title: pointing.title.trim(),
		why: pointing.why.trim(),
		ask: pointing.ask.trim(),
		...(pointing.choices?.length
			? {
					choices: pointing.choices.map((one, at) => {
						const follows = pointing.follows?.[at]?.trim();
						return {
							value: one.trim(),
							label: one.trim(),
							...(follows ? { follows } : {}),
						};
					}),
				}
			: {}),
		...secondForm(pointing),
		asks,
		...(asks
			? {}
			: {
					expiresAt: new Date(now.getTime() + SHOWING_LASTS_MS).toISOString(),
				}),
		...(thread ? { thread } : {}),
		// A look with choices waits on him, which is his fourth kind and
		// never a session's to say, so what it said is left off.
		...(pointing.noticeKind && !pointing.choices?.length
			? { noticeKind: pointing.noticeKind }
			: {}),
		raised: shown + 1,
		state: "waiting",
	};
	writeWhole(
		join(dir, `${look.id}.json`),
		`${JSON.stringify(look, null, 2)}\n`,
	);
	return look;
}

/** Whether a value read from a look's file is a look. */
function isLook(value: unknown): value is Look {
	if (typeof value !== "object" || value === null) return false;
	return (
		"id" in value &&
		typeof value.id === "string" &&
		"at" in value &&
		typeof value.at === "string" &&
		"kind" in value &&
		isLookKind(value.kind) &&
		"target" in value &&
		typeof value.target === "string"
	);
}

/** A change's URL as compared: no trailing slash, fragment or query. */
function urlKey(url: string): string {
	return url
		.trim()
		.replace(/[?#].*$/, "")
		.replace(/\/+$/, "");
}

/** The URL a look at a change opens, read to its change: a PR's tabs are the PR. */
function changeKey(target: string): string {
	return urlKey(target).replace(
		/(\/pull\/\d+)\/(?:files|commits|checks|changes)(?:\/.*)?$/,
		"$1",
	);
}

/**
 * Mark every standing look at the change at `url` resolved, since it
 * merged or closed, so the person isn't asked to look at what no longer
 * needs them (Joel, 8 November). Answers how many it marked. A look the
 * person cleared is left as they left it.
 */
export function resolveLooks(
	dir: string,
	url: string,
	how: LookResolution,
	now: Date = new Date(),
): number {
	const key = changeKey(url);
	if (key === "") return 0;
	const atIt = looksIn(dir).filter(
		(look) =>
			stands(look) &&
			(look.kind === "pr" || look.kind === "diff") &&
			changeKey(look.target) === key,
	);
	return resolveEach(dir, atIt, how, now);
}

/**
 * Take back every standing look of `pointer`'s session or quest at what
 * `kind` and `target` fold on, since it no longer applies, opened or not;
 * answers whether there was one to take back. A look the person cleared
 * is left as they left it.
 */
export function withdrawLook(
	dir: string,
	pointer: Pointer,
	kind: LookKind,
	target: string,
	now: Date = new Date(),
): boolean {
	const taken = looksToWithdraw(dir, pointer, kind, target);
	return resolveEach(dir, taken, "taken back", now) > 0;
}

/** The standing looks {@link withdrawLook} would take back, for a caller that says of each that it went. */
export function looksToWithdraw(
	dir: string,
	pointer: Pointer,
	kind: LookKind,
	target: string,
): Look[] {
	const fold = foldOf(kind, target);
	return looksIn(dir).filter(
		(one) =>
			stands(one) &&
			heldBy(one, pointer) &&
			foldOf(one.kind, one.target) === fold,
	);
}

/**
 * Mark every standing look past its time that `owns` says is this
 * session's to expire, so what no longer needs the person leaves his
 * list: one that only shows a day after it was pointed at, and one with
 * choices a day after he opened it. Answers the looks it expired, for
 * their owner to be told.
 */
export function expireLooks(
	dir: string,
	owns: (look: Look) => boolean,
	now: Date = new Date(),
): Look[] {
	const due = looksIn(dir).filter((one) => isDue(one, owns, now));
	return due
		.map((one) =>
			rewriteLook(dir, one, (still) => ({
				...still,
				state: "expired",
				resolvedAt: now.toISOString(),
			})),
		)
		.filter((one): one is Look => one !== undefined);
}

/**
 * Mark every look the person has opened that he can't answer in place
 * resolved, since opening it was all it could ask: one that asks
 * nothing back, and one that asks in words but offers no choices and
 * takes none of his own, a read like any other (WCJQSG, 25 November).
 * Answers how many it marked.
 */
export function leaveSeenLooks(dir: string, now: Date = new Date()): number {
	return resolveEach(dir, looksIn(dir).filter(isSeen), "seen", now);
}

/**
 * Stamp when it was opened on every look the launcher marked opened in
 * its file without saying when, so a look with choices leaves
 * {@link OPENED_LASTS_MS} after; answers how many it stamped.
 */
export function stampOpenedLooks(dir: string, now: Date = new Date()): number {
	const stamped = looksIn(dir)
		.filter(isUnstamped)
		.map((one) =>
			rewriteLook(dir, one, (still) => ({
				...still,
				openedAt: now.toISOString(),
			})),
		);
	return stamped.filter((one) => one !== undefined).length;
}

/**
 * The sessions whose looks still stand in `looks`, each once, for the
 * looks clock to ask which of them have ended.
 */
export function sessionsHolding(looks: readonly Look[]): string[] {
	return [...new Set(looks.filter(stands).map((look) => look.session))];
}

/**
 * Mark every standing look whose session `ended` says has ended
 * resolved, since nobody is left to hear his answer or to say it no
 * longer applies (WCJQSG, 25 November). Answers how many it marked.
 */
export function resolveLooksOfEndedCells(
	dir: string,
	ended: (look: Look) => boolean,
	now: Date = new Date(),
): number {
	const done = looksIn(dir).filter((look) => stands(look) && ended(look));
	return resolveEach(dir, done, "its session ended", now);
}

/**
 * Take back every standing look `session` itself keeps on `thread`, as
 * it carries on past what the looks asked, opened or not; answers how
 * many it took back. A look another session on its quest replaced on
 * that thread is that session's, and stays.
 */
export function takeBackThread(
	dir: string,
	session: string,
	thread: string,
	now: Date = new Date(),
): number {
	const taken = looksIn(dir).filter(
		(look) =>
			stands(look) && look.session === session && look.thread === thread,
	);
	return resolveEach(dir, taken, "its session carried on", now);
}

/**
 * Mark every standing look for a quest `ended` says has ended resolved,
 * since what a quest asked of the person ends with it. Answers how many
 * it marked.
 */
export function resolveLooksOfQuests(
	dir: string,
	ended: (quest: string) => boolean,
	now: Date = new Date(),
): number {
	const over = looksIn(dir).filter((look) => isOfEnded(look, ended));
	return resolveEach(dir, over, ENDED, now);
}

/** The most of his own words a look keeps as his answer. */
export const ANSWER_CHARACTERS = 1000;

/**
 * Answer the standing look `id` as the person did from the launcher:
 * with the choice whose value `given` names, or with `given`'s own words
 * when the look wants them, kept to {@link ANSWER_CHARACTERS}. It
 * resolves, saying what he answered. Answers the look as answered, or
 * nothing when it is gone, no longer standing, offers no such choice, or
 * wants no words. Words and a pick come apart, as a want's do, so words
 * that read like a choice are never taken for its pick, nor a stale pick
 * for words.
 */
export function answerLook(
	dir: string,
	id: string,
	given: GivenAnswer,
	now: Date = new Date(),
	showing?: number,
): Look | undefined {
	const look = lookNow(dir, id);
	if (!look || !answerable(look)) return undefined;
	if (!showsStill(look, showing)) return undefined;
	const answer = answerOf(look, given, now);
	if (!answer) return undefined;
	const how: LookResolution = `answered: ${answer.label}`;
	return markResolvedLook(dir, look, how, now, answer.kept);
}

/**
 * Keep the person's answer on the look `id`, which had left his list
 * some other way before it came, leaving how it left as it was: what
 * {@link answerLook} takes, held to the same choices and words, and
 * only once, so a pick after the first is kept is no news (council
 * 000004, A); two landing together are {@link stillAsListed}'s race.
 * Answers the look as it now reads, or nothing when it still stands,
 * was answered already, or takes no such answer.
 */
export function answerLateLook(
	dir: string,
	id: string,
	given: GivenAnswer,
	now: Date = new Date(),
	showing?: number,
): Look | undefined {
	const look = lookNow(dir, id);
	if (!look || answerable(look) || look.answeredAt !== undefined) {
		return undefined;
	}
	if (!showsStill(look, showing)) return undefined;
	if (look.how?.startsWith("answered:")) return undefined;
	const answer = answerOf(look, given, now);
	if (!answer) return undefined;
	return rewriteLook(dir, look, (still) => ({ ...still, ...answer.kept }));
}

/**
 * Whether `look`, as the read that takes an answer holds it, still says
 * the `showing` the answer named; an answer naming none is held to none.
 * Asked on that read and no earlier one, so a pointing that lands after
 * the answer's look was listed is not answered by a pick made before it.
 */
function showsStill(look: Look, showing: number | undefined): boolean {
	return showing === undefined || look.raised === showing;
}

/** What a look keeps of an answer it takes, and how it reads, or none. */
function answerOf(
	look: Look,
	given: GivenAnswer,
	now: Date,
):
	| {
			label: string;
			kept: Pick<Look, "answer" | "answeredAt" | "answeredInWords">;
	  }
	| undefined {
	const answeredAt = now.toISOString();
	if ("value" in given) {
		const choice = look.choices?.find((one) => one.value === given.value);
		if (!choice) return undefined;
		return { label: choice.label, kept: { answer: choice.value, answeredAt } };
	}
	// By code point, so the cut never leaves half an emoji that a strict
	// reader of the file refuses.
	const words = Array.from(given.other.trim())
		.slice(0, ANSWER_CHARACTERS)
		.join("");
	if (look.wants?.words !== true || words === "") return undefined;
	return {
		label: words,
		kept: { answer: words, answeredAt, answeredInWords: true },
	};
}

/**
 * Every look still standing on the person's list in `dir`, newest first,
 * read off the thread as {@link looksListed} reads them.
 */
export async function standingLooksListed(dir: string): Promise<Look[]> {
	return (await looksListed(dir)).filter(stands);
}

/**
 * Clear the standing look `id` as the person did, as the launcher
 * clears one: it leaves his list, saying he cleared it. Answers the look
 * as cleared, or nothing when it is gone or no longer stands.
 */
export function clearLook(
	dir: string,
	id: string,
	now: Date = new Date(),
): Look | undefined {
	const look = lookNow(dir, id);
	if (!look || !stands(look)) return undefined;
	const cleared: Look = {
		...look,
		state: "cleared",
		how: "cleared by you",
		resolvedAt: now.toISOString(),
	};
	writeLook(dir, cleared);
	return cleared;
}

/**
 * Mark the waiting look `id` opened, as the launcher marks one the person
 * opens there, so one that asks nothing back can leave. Answers the look
 * as it stands now, or nothing when it is gone or no longer stands.
 */
export function openLook(
	dir: string,
	id: string,
	now: Date = new Date(),
): Look | undefined {
	const look = lookNow(dir, id);
	if (!look || !stands(look)) return undefined;
	if (look.state === "opened") return look;
	const opened: Look = {
		...look,
		state: "opened",
		openedAt: now.toISOString(),
	};
	writeLook(dir, opened);
	return opened;
}

/**
 * Keep on `look`'s record where the whole of its file lies, while its
 * file still holds it as read (see {@link rewriteLook}): answers the
 * look so written, or nothing when he opened, answered or cleared it
 * meanwhile, or it was pointed at again.
 */
export function keepLookCopy(
	dir: string,
	look: Look,
	copy: LookCopy,
): Look | undefined {
	return rewriteLook(dir, look, (still) => ({ ...still, copy }));
}

/**
 * Mark the standing look `id` opened on word that the person saw it,
 * where it asks nothing back: what {@link openLook} does for the
 * launcher that lists it, for a reader of his list with no hand on
 * the look's file. Held to the showing the word names; one that
 * names none opens the look as it stands, since what carries the
 * word may pass no showing on (until 13 December such a word opened
 * only a look that said none, and every look he saw through such a
 * carrier stood on). The cost is a caller's to weigh: a look pointed
 * at again since he read it is opened with its new words unread, so
 * a caller that knows the showing names it. Written
 * over the read its checks were made on, while the file still holds
 * that ({@link rewriteLook}). Answers the look as it stands now, or
 * nothing when it is gone, no longer stands, was shown again since,
 * or wants a pick or his words, which seeing it does not give.
 */
export function seeLook(
	dir: string,
	id: string,
	now: Date = new Date(),
	showing?: number,
): Look | undefined {
	const look = lookNow(dir, id);
	if (!look || !stands(look) || !showsStill(look, showing)) return undefined;
	if ((look.choices?.length ?? 0) > 0 || look.wants?.words === true) {
		return undefined;
	}
	if (look.state === "opened") return look;
	return rewriteLook(dir, look, (still) => ({
		...still,
		state: "opened",
		openedAt: now.toISOString(),
		openedBy: "word",
	}));
}

/**
 * Write `look` back resolved, `how`, with what else it now says, while
 * its file still holds it as read (see {@link rewriteLook}); answers it
 * so written, or nothing when it had changed.
 */
function markResolvedLook(
	dir: string,
	look: Look,
	how: LookResolution,
	now: Date,
	also: Partial<Pick<Look, "answer" | "answeredAt" | "answeredInWords">> = {},
): Look | undefined {
	return rewriteLook(dir, look, (still) => ({
		...still,
		...also,
		state: "resolved",
		how,
		resolvedAt: now.toISOString(),
	}));
}

/**
 * Resolve each of `looks`, `how`, that its file still holds as read;
 * answers how many were.
 */
function resolveEach(
	dir: string,
	looks: readonly Look[],
	how: LookResolution,
	now: Date,
): number {
	return looks.filter(
		(one) => markResolvedLook(dir, one, how, now) !== undefined,
	).length;
}

/**
 * Write `change` of `look` over its file, read again at once, only while
 * the file still holds it as `look` was read: a clock reads the list off
 * the thread and writes after, and the launcher or another session may
 * have opened, answered or cleared it meanwhile, which a write from the
 * old read would undo. A late answer kept meanwhile counts too, which
 * narrows the race of two picks after a look left (council 000014 of
 * #2645, A); see {@link stillAsListed}. Answers what it wrote, or nothing.
 */
function rewriteLook(
	dir: string,
	look: Look,
	change: (still: Look) => Look,
): Look | undefined {
	const still = lookNow(dir, look.id);
	if (still === undefined || !stillAsListed(still, look)) return undefined;
	const changed = change(still);
	writeLook(dir, changed);
	return changed;
}

/**
 * Whether `still`, a look as its file holds it now, is the look `listed`
 * was read as: not opened, resolved, answered or shown again since. Two
 * late picks
 * racing from two sessions of a quest both pass answerLateLook's own
 * check, and this re-read refuses the second once the first is on
 * disk. The read and the write aren't one step, so two picks landing
 * between them can still both be kept: it narrows the race, no more.
 */
export function stillAsListed(still: Look, listed: Look): boolean {
	return (
		still.state === listed.state &&
		still.raised === listed.raised &&
		still.openedAt === listed.openedAt &&
		still.resolvedAt === listed.resolvedAt &&
		still.answeredAt === listed.answeredAt
	);
}

/**
 * Look `id` as its file in `dir` holds it now, or nothing: read from
 * the file named for it and no other, since any session can write a
 * file there, and one holding another look's id under its own name
 * would otherwise stand for that look. An id that is no file's name
 * names none.
 */
function lookNow(dir: string, id: string): Look | undefined {
	if (!namesAFile(id)) return undefined;
	try {
		return lookFrom(readFileSync(join(dir, `${id}.json`), "utf8"), id);
	} catch {
		// Gone since it was listed: nothing is left to change.
		return undefined;
	}
}

/**
 * Whether a file in the folder can be named for `id`: one that is
 * empty, begins with a dot or holds a path names none. Asked before a
 * read by id, so none is read outside the folder, and of every file
 * read, so the list holds no look a read by its id would refuse.
 */
function namesAFile(id: string): boolean {
	return id !== "" && !id.startsWith(".") && basename(id) === id;
}

/** The id of the look a file named `name`, or lying at that path, is for. */
function idOf(name: string): string {
	return basename(name, ".json");
}

/** Write `look` whole to its file in `dir`. */
function writeLook(dir: string, look: Look): void {
	writeWhole(
		join(dir, `${look.id}.json`),
		`${JSON.stringify(look, null, 2)}\n`,
	);
}

/** Every look kept in `dir`, newest first; none for a folder not there. */
export function looksIn(dir: string): Look[] {
	let names: string[];
	try {
		names = readdirSync(dir).filter((name) => name.endsWith(".json"));
	} catch {
		// No folder yet is no looks yet.
		return [];
	}
	return newestFirst(
		names.map((name) => {
			try {
				return lookFrom(readFileSync(join(dir, name), "utf8"), idOf(name));
			} catch {
				// A file being replaced is read on the next look.
				return undefined;
			}
		}),
	);
}

/**
 * Each folder's look files as a listing off the thread last parsed
 * them, by path, each kept while its file is the one it was read from.
 * Kept for the life of the module, as a mirror's listing is, and not
 * of the process, so a reload that reads a look another way reads
 * each again: one small parse a look, and a folder gone forgets its own.
 */
const listedLooks = new Map<string, Map<string, Stamped<Look>>>();

/**
 * Every look in `dir` as `looksIn` answers them, read off the thread,
 * for the looks clock: a host runs every conversation's on one thread,
 * and a disk that stalls holds them all for as long as a synchronous
 * read waits.
 *
 * Every session's clock lists them each minute, and a look is written
 * a few times in its life, so a file is read only when it is new or
 * has changed since it was last read, as its inode, time and size say
 * (`readSettledOff`): the folder is listed and each file's stat asked,
 * and no more. On 7 December 69 sessions at home read 1,061 look files
 * 1,218 times a second, and none had been written. A file whose read
 * fails is read again at the next listing, as it always was. The looks
 * answered are shared with every later listing, in a host every
 * conversation's, so each is frozen through as it is read: none can
 * change one under the rest.
 */
export async function looksListed(dir: string): Promise<Look[]> {
	let names: string[];
	try {
		names = (await readdir(dir)).filter((name) => name.endsWith(".json"));
	} catch {
		// No folder yet is no looks yet.
		listedLooks.delete(dir);
		return [];
	}
	const kept = listedLooks.get(dir) ?? new Map<string, Stamped<Look>>();
	listedLooks.set(dir, kept);
	const paths = names.map((name) => join(dir, name));
	const read = await Promise.all(
		paths.map((path) =>
			readSettledOff(kept, path, lookRead).catch(() => {
				// A file being replaced is read on the next look.
				return undefined;
			}),
		),
	);
	// A file gone takes its parse with it, so the map holds the folder.
	const listed = new Set(paths);
	for (const path of kept.keys()) if (!listed.has(path)) kept.delete(path);
	return newestFirst(read);
}

/** The look the file at `path` holds, read off the thread; it throws when unread. */
async function lookRead(path: string): Promise<Look | undefined> {
	return frozenThrough(lookFrom(await readFile(path, "utf8"), idOf(path)));
}

/** `value` with every part of it frozen, as parsed JSON has no cycles. */
function frozenThrough<T>(value: T): T {
	if (typeof value !== "object" || value === null) return value;
	for (const part of Object.values(value)) frozenThrough(part);
	return Object.freeze(value);
}

/**
 * The look a file's `raw` text holds, or none when it holds none or
 * holds one that isn't `id`, the look its file is named for. A cell
 * that isn't a string is let go, so this package reads the look as one
 * kept before looks named their cell, and writes it back so; until then
 * the file keeps it, so the launcher, which reads the file, is to check
 * its own.
 */
function lookFrom(raw: string, id: string): Look | undefined {
	try {
		const value: unknown = JSON.parse(raw);
		if (!isLook(value) || value.id !== id || !namesAFile(id)) return undefined;
		const counted = showingRead(value);
		if (counted.cell === undefined || typeof counted.cell === "string") {
			return counted;
		}
		const { cell: _unread, ...kept } = counted;
		return kept;
	} catch {
		// Torn as it was replaced: it is read whole on the next look.
		return undefined;
	}
}

/**
 * `look` as read, saying a showing only where its file names a count
 * from one up. Any session can write a file here and an older writer
 * may rewrite one, so what is no count reads as none: counted on as it
 * stood, nought, a part of one or words became a showing no answer
 * could name, or one two showings shared.
 */
function showingRead(look: Look): Look {
	if (look.raised === undefined || isRaising(look.raised)) return look;
	const { raised: _unread, ...kept } = look;
	return kept;
}

/** The looks read, newest first. */
function newestFirst(read: (Look | undefined)[]): Look[] {
	return read
		.filter((look): look is Look => look !== undefined)
		.sort((a, b) => Date.parse(b.at) - Date.parse(a.at));
}

/** Which of the looks clock's steps have something to do. */
export interface LooksDue {
	/** Some look was opened and can't be answered in place: `leaveSeenLooks`. */
	readonly seen: boolean;
	/** Some look was opened with no time said: `stampOpenedLooks`. */
	readonly unstamped: boolean;
	/** Some look `owns` holds is past its time: `expireLooks`. */
	readonly expired: boolean;
	/** Some look's quest has ended: `resolveLooksOfQuests`. */
	readonly ended: boolean;
}

/**
 * Which of the looks clock's steps would find something in `looks`, as
 * each finds it, so a clock that listed them off the thread runs, and
 * reads the folder again for, only a step with something to write.
 */
export function looksDue(
	looks: readonly Look[],
	owns: (look: Look) => boolean,
	ended: (quest: string) => boolean,
	now: Date = new Date(),
): LooksDue {
	return {
		seen: looks.some(isSeen),
		unstamped: looks.some(isUnstamped),
		expired: looks.some((look) => isDue(look, owns, now)),
		ended: looks.some((look) => isOfEnded(look, ended)),
	};
}

/**
 * Whether `look` was opened and can't be answered in place, so it may
 * leave: it offers no choices and takes none of his words.
 */
function isSeen(look: Look): boolean {
	return (
		look.state === "opened" &&
		(look.choices?.length ?? 0) === 0 &&
		look.wants?.words !== true
	);
}

/** Whether `look` was marked opened without saying when. */
function isUnstamped(look: Look): boolean {
	return look.state === "opened" && look.openedAt === undefined;
}

/** Whether `look` stands past its time and is `owns`'s to expire. */
function isDue(look: Look, owns: (look: Look) => boolean, now: Date): boolean {
	return stands(look) && isPast(look, now) && owns(look);
}

/**
 * Whether `look` is past its time: pointed at to show a day ago, or
 * opened a day ago.
 */
function isPast(look: Look, now: Date): boolean {
	const shown = look.expiresAt
		? Date.parse(look.expiresAt)
		: Number.POSITIVE_INFINITY;
	const opened =
		look.state === "opened" && look.openedAt
			? Date.parse(look.openedAt) + OPENED_LASTS_MS
			: Number.POSITIVE_INFINITY;
	return Math.min(shown, opened) <= now.getTime();
}

/** Whether `look` stands for a quest `ended` says has ended. */
function isOfEnded(look: Look, ended: (quest: string) => boolean): boolean {
	return stands(look) && look.quest !== undefined && ended(look.quest);
}
