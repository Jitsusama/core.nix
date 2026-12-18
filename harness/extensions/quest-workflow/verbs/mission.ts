/**
 * State what a quest's cell is for and what ends it, or read it.
 *
 * A cell is its quest, and a quest that says neither can't be told
 * from one that has drifted (Joel, 12 December 2026: «cell purpose is
 * well understood and clear based upon connectedness, value being
 * delivered, and focus on its mission somehow»). So either the cell
 * or whoever started it states both in the quest's README
 * (lib/internal/quest/fields/mission.ts): `note` is the purpose, in
 * one sentence; `until` is what ends it, or `role` is keeper, owner
 * or lead for a cell that stands with no end by design. The session
 * with the quest loaded states it as the cell, any other as its
 * starter, and the newest statement is the one read. With none of the
 * three it reads what is stated and says how to state one. `limit`
 * alone states the stretch of quiet after which its cell is told that
 * nothing flows to it (`stateStretch` below).
 *
 * It asks nothing of a quest that states none and judges no
 * statement. What it refuses is a statement a node could not say
 * whole: a text past the bound, an end both said and standing, a
 * standing that is none of the three.
 *
 * And a cell's own mission, once stated, resists change (Joel, 16
 * December 2026: «when every cell has a particular purpose and that
 * purpose is resistant to change»). Until then a cell was told to
 * state it anew wherever its work had moved past it, so a mission
 * followed the work: 14 of the 44 stated on one machine's mesh had
 * been reworded by their own cells, each on no word but its own. So
 * a cell that changes the mission it stated gives `reason` the new
 * word that changes it, as it was said. With none, nothing is
 * written and the cell is told where work beyond its mission goes:
 * to the network, as a need. What that gives the person: a cell they
 * open is still what they made it for, and each change shows the
 * word that made it. A session that was never on the quest states it
 * freely, being whoever asked, and a cell takes as its own, once, a
 * mission stated from outside.
 *
 * The word is looked for in what came in to the session since it
 * last stated one (lib/internal/session/word-came-in.ts), and the
 * change is written either way, saying which: found, with who said
 * it, or not held by this session's log. Nothing is refused on a
 * word not found, since a word really said can lie where the look
 * doesn't reach (before a log rolled, to the quest's other session,
 * in a second call on one line), and a cell told nobody said what
 * its person said would be held from valid work (Joel, 7 December
 * 2026: «NO BLOCKS UNLESS THEY PROVIDE VALUE»). The daily count
 * reads how many changed on each.
 *
 * One change waits on no word: a mission that holds a name its cell
 * coined (an id, an address, a path, code) said again in words that
 * read cold (lib/internal/quest/fields/mission-cold.ts). The person
 * can't read the first, so holding it would keep what he asked a
 * cell to say; and what it is said into reads cold, so the next
 * change waits on a word like any other.
 *
 * And no statement is kept that holds such a name, a first one or
 * one on a word alike: asked for again only once it was written, 39
 * of the 365 missions live cells stated on 18 December held one. It
 * holds no cell from its work, which goes on with no mission, and
 * the refusal says which half, what kind and the names themselves,
 * and to say each thing. Told only the kind, a cell had to find the
 * word in its own sentence; and one restating on a word that named a
 * cell by address took the refusal as one of that word, so it is
 * told that `reason` keeps the word whole.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { appendJourneyByPath } from "../../../lib/internal/quest/documents/append-journey.ts";
import { parseQuestFrontMatter } from "../../../lib/internal/quest/documents/frontmatter.ts";
import {
	isStanding,
	MISSION_FIELDS,
	MISSION_MOST_BYTES,
	type Mission,
	type MissionEnd,
	missionFrom,
	missionLine,
	missionSaid,
	quoted,
	type Stated,
	withMission,
} from "../../../lib/internal/quest/fields/mission.ts";
import {
	coinedByHalf,
	coinedNames,
	coinedSaid,
	NAMES_IN_REASON,
	namesSaid,
	readsCold,
	SAID_PLAINLY,
} from "../../../lib/internal/quest/fields/mission-cold.ts";
import { mutateQuestFrontMatter } from "../../../lib/internal/quest/fields/mutate.ts";
import { isRecord } from "../../../lib/internal/record.ts";
import { wordCameIn } from "../../../lib/internal/session/word-came-in.ts";
import {
	MOST_STRETCH_HOURS,
	STRETCH_FIELD,
	STRETCH_HOURS,
} from "../../../lib/mesh/own-flow.ts";
import { count } from "../../../lib/ui/count.ts";
import type { QuestState } from "../state.ts";
import { cellsKnown } from "../window-place.ts";
import { type Address, addressOf } from "./address.ts";
import {
	ok,
	type QuestResult,
	type QuestToolParams,
	refuse,
} from "./shared.ts";

/** How one is stated, said wherever none reads. */
const HOW = `To state one: \`note\` what its cell is for, in one sentence of at most ${MISSION_MOST_BYTES} bytes, and either \`until\` what ends it, in a few words, or \`role\` keeper, owner or lead for a cell that stands with no end; ${SAID_PLAINLY}.`;

/**
 * What a create answers the session it puts on the quest it made:
 * that session is the quest's cell, and a cell says what it is for
 * and what ends it before it does anything else. Told only as a
 * standing line a turn later, 22 of the 43 quests made on 16 December
 * stated one and 4 of the 51 made the two days before. The end is
 * asked for «in a few words»: asked for «as short», a cell on 17
 * December gave the word short as what ends it.
 */
export const STATE_IT_FIRST = `It states no mission yet. State it now, before other work: \`hypha mission\` with \`note\` what this cell is for, in one sentence of at most ${MISSION_MOST_BYTES} bytes and in the words of who asked for it where they said it so, and \`until\` what ends it, in a few words, or \`role\` keeper, owner or lead for a cell that stands with no end; ${SAID_PLAINLY}.`;

/** How one that stands is stated anew, said wherever one is read. */
const ANEW = `It changes only on a new word from who asked for its cell: to state it anew, give \`note\`, \`until\` or \`role\` again, what is not given being kept, and as its cell give \`reason\` that word as it was said; ${NAMES_IN_REASON}.`;

/** Where work beyond a mission goes: the way a held change ends on. */
const BEYOND =
	"or put work past it to the network as a need (mesh_send to: need).";

/** The mission fields `extra` holds, by name, as a sentence lists them. */
function lying(extra: Record<string, unknown>): string {
	return new Intl.ListFormat("en-GB", { type: "conjunction" }).format(
		MISSION_FIELDS.filter((field) => field in extra),
	);
}

/** `said` as given, or nothing where it is left out or blank. */
const given = (said: string | undefined) =>
	said === undefined || said.trim() === "" ? undefined : said;

const whoOf = (by: Mission["by"]) =>
	by === "cell" ? "its cell" : "its starter";

/**
 * The session a mission is stated from: its id, its log, where a
 * cell's new word is looked for, and the cells known by address,
 * which are those of its machine's mesh where none are given and
 * are asked only where a mission is stated.
 */
export interface StatedFrom {
	readonly session?: string;
	readonly log: readonly unknown[];
	readonly known?: () => ReadonlySet<string>;
}

/**
 * State or read the mission of the quest `id` names, else the loaded
 * one, from the session `from`.
 */
export function mission(
	state: QuestState,
	params: QuestToolParams,
	from: StatedFrom = { log: [] },
): QuestResult {
	const target = addressOf(state, params.id, { focused: false });
	if ("refusal" in target) return refuse(target.refusal);
	if (target.documentId) {
		return refuse(
			`${target.documentId} is a document; only a hypha states a mission. Name its hypha, ${target.questId}, instead.`,
		);
	}
	const note = given(params.note);
	const until = given(params.until);
	const role = given(params.role);
	const alone = note === undefined && until === undefined && role === undefined;
	// A session's own quest waits unloaded while a slow disk finds it.
	const own = target.loaded || state.pendingQuest?.questId === target.questId;
	const by: Stating = { own, session: from.session };
	const word = wordOf(given(params.reason), from.log);
	if (params.limit !== undefined) {
		return alone
			? stateStretch(target, params.limit, by, word.quote)
			: refuse(
					"State the stretch in a call of its own: `limit` alone, with `reason` where its own cell lengthens it.",
				);
	}
	if (alone) return read(target);
	const known = (from.known ?? cellsKnown)();
	const said = saidOf(note, until, role, {
		known,
		worded: word.quote !== undefined,
	});
	if ("refused" in said) return refuse(said.refused);
	return stateIt(target, said, by, word, known);
}

/** The session that states a mission: whether the quest is the one it has loaded, and its id. */
interface Stating {
	readonly own: boolean;
	readonly session?: string;
}

/** The word a cell says changed its mission, and the log it is looked for in. */
interface Word {
	/** The word on one line as a Journey keeps it, or nothing where none is given. */
	readonly quote?: string;
	readonly log: readonly unknown[];
}

/**
 * `reason` as a Journey keeps it, beside `log`: on one line, cut to
 * the most a node reads. A word past that is cut and never refused,
 * since a cell is told to give it as it was said, and what is kept
 * of it still reads where it was said.
 */
function wordOf(reason: string | undefined, log: readonly unknown[]): Word {
	let rest = reason ?? "";
	for (;;) {
		const kept = missionLine(rest);
		if (!("refused" in kept)) return { quote: kept.line, log };
		// What says nothing is no word; what is too long loses its end.
		if (rest.trim() === "") return { log };
		rest = rest.slice(0, Math.floor(rest.length * 0.9));
	}
}

/**
 * What let a cell change the mission a cell stated: a word it quoted,
 * with who said it where its log holds it, or the mission being said
 * in words that read cold.
 */
type ChangedOn =
	| { readonly on: "word"; readonly from: string | undefined }
	| { readonly on: "cold" };

/**
 * What lets `by` change the mission `before` into `stated`, or
 * nothing where the change waits on a word. Only a cell changing
 * what a cell stated waits; it is let on the word it quotes, or on
 * saying a mission that held a coined name in words that read cold.
 * Any other change is free, and let on neither. `known` are the
 * cells known by address.
 */
function changedOn(
	before: Mission | undefined,
	stated: Stated,
	by: Mission["by"],
	word: Word,
	known: ReadonlySet<string>,
): ChangedOn | "free" | undefined {
	if (before?.by !== "cell" || by !== "cell") return "free";
	if (word.quote !== undefined) {
		return { on: "word", from: wordCameIn(word.log, before.at, word.quote) };
	}
	return !readsCold(before, known) && readsCold(stated, known)
		? { on: "cold" }
		: undefined;
}

/**
 * Why the mission `held` of the quest `id` stands, and what to do
 * instead. Short, and ending on a way: a session in the middle of its
 * work skims a long refusal, and what a word is and where it reads is
 * said in the line a cell is told of its mission (mission-told.ts).
 */
function heldSaid(id: string, held: Mission) {
	return `${id}'s mission, stated at ${held.at}, changes only on a new word from who asked for this cell. Give \`reason\` that word as it was said, ${BEYOND}`;
}

/**
 * Why a cell's restating of the mission `held` as `stated`, with no
 * word, is not yet one in plain words, and what to give; nothing
 * where the mission that stands read cold, so no such restating was
 * asked for. It names one half, the purpose first: a cell asked to
 * say its mission again cold that left a coined name in a half was
 * told only that it lacked a word, and could not tell what was wrong.
 * A half given now is refused before this for what it holds, so the
 * half named here is one the cell left unsaid.
 */
function stillCoinedSaid(
	id: string,
	held: Mission,
	stated: Stated,
	known: ReadonlySet<string>,
): string | undefined {
	if (readsCold(held, known)) return undefined;
	const still = coinedByHalf(stated, known);
	const [kinds, half, giving] =
		still.purpose.length > 0
			? [still.purpose, "its purpose", "note"]
			: [still.end, "what ends it", "until"];
	if (kinds.length === 0) return undefined;
	return `${id}'s mission as given still holds ${coinedSaid(kinds)} in ${half}. Say it plainly with \`${giving}\` and no \`reason\`, or give \`reason\` a new word from who asked for this cell.`;
}

/**
 * What a Journey says of what a cell's change was let on. A word its
 * log holds reads apart from one it doesn't, so whoever reads the
 * Journey, or counts from it, tells a word found from one only said
 * to be.
 */
function onSaid(on: ChangedOn, quote: string | undefined): string {
	if (on.on === "cold") return " Into words that read cold, on no word.";
	const word = quoted(quote ?? "");
	return on.from === undefined
		? ` On a word this session's log does not hold: ${word}.`
		: ` On the word of ${on.from}: ${word}.`;
}

/** What a call says of a mission: either half may be left unsaid. */
interface Said {
	readonly purpose?: string;
	readonly end?: MissionEnd;
}

/**
 * What a half is read against for the names it coined: the cells
 * known by address, and whether the call gives a word beside it.
 */
interface ReadAgainst {
	readonly known: ReadonlySet<string>;
	readonly worded: boolean;
}

/**
 * Why the half `text`, said now, can't be kept for the coined names
 * it holds, `half` opening the sentence and each name said as it is
 * written; nothing where it reads cold. Beside a word, it says the
 * word is not what is refused.
 */
function coinedRefused(
	half: string,
	text: string,
	against: ReadAgainst,
): string | undefined {
	const held = coinedNames(text, against.known);
	if (held.length === 0) return undefined;
	const word = against.worded
		? " Only the word in `reason` keeps its names."
		: "";
	return `${half} can't be kept: it holds ${namesSaid(held)}, which nobody outside this cell can read. Say it again in plain words: what each thing is, not its name.${word}`;
}

/**
 * What `note`, `until` and `role` say, each as a statement keeps it,
 * or why not; `against` is what each is read against for coined names.
 */
function saidOf(
	note: string | undefined,
	until: string | undefined,
	role: string | undefined,
	against: ReadAgainst,
): Said | { readonly refused: string } {
	if (until !== undefined && role !== undefined) {
		return {
			refused:
				"A mission ends by `until` or stands by `role`, never both. Give one.",
		};
	}
	if (role !== undefined && !isStanding(role)) {
		return {
			refused: `\`role\` is keeper, owner or lead; "${role}" is none of them.`,
		};
	}
	const purpose = note === undefined ? undefined : missionLine(note);
	if (purpose !== undefined && "refused" in purpose) {
		// Most that run past the bound hold both halves in the one `note`:
		// the same refusal opened five times in a day on each of four
		// machines, and said nothing of where the other half goes.
		return {
			refused: `The purpose can't be kept: ${purpose.refused}, and give what ends it apart in \`until\`.`,
		};
	}
	const when = until === undefined ? undefined : missionLine(until);
	if (when !== undefined && "refused" in when) {
		return {
			refused: `What ends it can't be kept: ${when.refused}.`,
		};
	}
	const coined =
		(purpose && coinedRefused("The purpose", purpose.line, against)) ||
		(when && coinedRefused("What ends it", when.line, against));
	if (coined) return { refused: coined };
	const end = when
		? { when: when.line }
		: role
			? { standing: role }
			: undefined;
	return {
		...(purpose === undefined ? {} : { purpose: purpose.line }),
		...(end === undefined ? {} : { end }),
	};
}

/**
 * Write `said` as `target`'s mission, a half left unsaid kept from
 * the one that stands, as its cell where the quest is the session's
 * own and as its starter otherwise. The quest is its own where it
 * has it loaded or the quest's record names it as one of its
 * sessions: a cell that put its quest down for one call is its cell
 * still, and would otherwise change its mission as its own starter.
 * A cell's change to its own waits on `word`. `known` are the cells
 * known by address.
 */
function stateIt(
	target: Address,
	said: Said,
	stating: Stating,
	word: Word,
	known: ReadonlySet<string>,
): QuestResult {
	let before: Mission | undefined;
	let held: Mission | undefined;
	let left = "";
	let stated: Stated | undefined;
	let changes: number | undefined;
	let on: ReturnType<typeof changedOn>;
	let by: Mission["by"] = stating.own ? "cell" : "starter";
	const outcome = mutateQuestFrontMatter(target.questDir, (fm) => {
		const { session } = stating;
		if (
			session !== undefined &&
			fm.sessions.some((one) => one.id === session)
		) {
			by = "cell";
		}
		before = missionFrom(fm._extra);
		left = before === undefined ? lying(fm._extra ?? {}) : "";
		const purpose = said.purpose ?? before?.purpose;
		const end = said.end ?? before?.end;
		if (purpose === undefined || end === undefined) return undefined;
		stated = { purpose, end };
		const next = withMission(fm._extra, stated, by, new Date().toISOString());
		if (next === undefined) return undefined;
		// A mission that stands is read for no stretch, so none lies on.
		if ("standing" in end) delete next[STRETCH_FIELD];
		on = changedOn(before, stated, by, word, known);
		if (on === undefined) {
			held = before;
			return undefined;
		}
		// Said cold, it is the mission it was: a session counts what its
		// quest landed from when the mission was stated, and a rewording
		// the harness asked for would otherwise start that count over.
		if (on !== "free" && on.on === "cold" && before !== undefined) {
			next["mission-at"] = before.at;
		}
		changes = Number(next["mission-changes"]);
		return { ...fm, _extra: next };
	});
	if (!outcome.ok) return refuse(outcome.guidance);
	if (stated === undefined) {
		// A session new to the verb gave what ends it as `reason`, five
		// times in a day on one machine, and was told only to give both.
		const give =
			word.quote !== undefined && said.end === undefined
				? ": give `note` what its cell is for, and beside it `until` what ends it or `role` keeper, owner or lead. `reason` is left out, since it is never what ends one."
				: ", so give both: `note` what its cell is for, and `until` what ends it or `role` keeper, owner or lead.";
		return refuse(`${target.questId} states no mission yet${give}`);
	}
	if (held !== undefined) {
		const still =
			word.quote === undefined
				? stillCoinedSaid(target.questId, held, stated, known)
				: undefined;
		return refuse(still ?? heldSaid(target.questId, held));
	}
	if (changes === undefined) {
		return ok(
			`${target.questId} already states that mission; nothing is written.`,
		);
	}
	const now = missionSaid(stated);
	const who = whoOf(by);
	const took =
		left === ""
			? ""
			: ` It takes the place of ${left}, which a hand left and which read as no mission.`;
	// Said only where the change waited on it: a starter's is its own word.
	const onWord =
		on === undefined || on === "free" ? "" : onSaid(on, word.quote);
	const line =
		before === undefined
			? `by ${who}: ${now}.${took}`
			: `anew by ${who}, change ${changes}: ${now}. It read: ${missionSaid(before)}.${onWord}`;
	appendJourneyByPath(target.questDir, `Mission stated ${line}`);
	return ok(
		before === undefined
			? `${target.questId} states its mission, ${line}`
			: `${target.questId} states its mission anew, ${line.slice("anew ".length)}`,
	);
}

/** Whether `hours` is a stretch a mission may state. */
const isStretch = (hours: unknown): hours is number =>
	typeof hours === "number" &&
	Number.isSafeInteger(hours) &&
	hours >= 1 &&
	hours <= MOST_STRETCH_HOURS;

/** The stretch `extra` states in hours, or the day where it states none. */
function stretchStated(extra: unknown): number {
	const stated = isRecord(extra) ? extra[STRETCH_FIELD] : undefined;
	return isStretch(stated) ? stated : STRETCH_HOURS;
}

/** Whether `extra` states a mission that stands, whole or in part. */
function standsIn(extra: unknown): boolean {
	const stated = missionFrom(extra);
	return stated === undefined
		? isRecord(extra) && "standing" in extra
		: "standing" in stated.end;
}

/** A stretch as a sentence says it: «2 hours of quiet». */
const quiet = (hours: number) => `${count(hours, "hour")} of quiet`;

/**
 * State `hours` as the stretch of quiet after which the cell of
 * `target` is told that nothing flows to it (lib/mesh/own-flow.ts),
 * which only a hand's edit of the README wrote until 16 December
 * 2026, so every mission ran on the day.
 *
 * Whoever started it states it freely, as it states the mission,
 * and its own cell shortens it freely, since a cell that asks to be
 * told sooner harms nobody. Lengthening its own is the one change
 * that waits on `word`: a cell that could write itself a month of
 * quiet would never be told, which is what the stretch is for. With
 * none it is told to name what it waits on, which holds it whatever
 * its stretch. The word is kept in the Journey and never weighed,
 * as a mission's is. A mission that stands is read for no stretch,
 * so none is kept for one.
 */
function stateStretch(
	target: Address,
	hours: number,
	by: Stating,
	word: string | undefined,
): QuestResult {
	const id = target.questId;
	if (!isStretch(hours)) {
		return refuse(
			`A stretch is whole hours of quiet from 1 to ${MOST_STRETCH_HOURS}, and ${hours} is not.`,
		);
	}
	let before = STRETCH_HOURS;
	let cell = by.own;
	let stands = false;
	let held = false;
	const outcome = mutateQuestFrontMatter(target.questDir, (fm) => {
		const { session } = by;
		cell =
			by.own ||
			(session !== undefined && fm.sessions.some((one) => one.id === session));
		stands = standsIn(fm._extra);
		before = stretchStated(fm._extra);
		held = cell && hours > before && word === undefined;
		if (stands || held || hours === before) return undefined;
		return { ...fm, _extra: { ...fm._extra, [STRETCH_FIELD]: hours } };
	});
	if (!outcome.ok) return refuse(outcome.guidance);
	if (stands) {
		return refuse(
			`${id}'s mission stands with no end, so no stretch of quiet is read for its cell and none is kept.`,
		);
	}
	if (held) {
		return refuse(
			`${id}'s stretch stands at ${count(before, "hour")}. Its own cell lengthens it only with \`reason\`, the word of who asked for it; a cell that waits on something names the wait, which holds it whatever its stretch.`,
		);
	}
	if (hours === before) {
		return ok(`${id} already states that stretch; nothing is written.`);
	}
	const who = whoOf(cell ? "cell" : "starter");
	const read = `It read ${count(before, "hour")}.`;
	const onWord =
		cell && hours > before && word !== undefined
			? ` On the word: ${quoted(word)}.`
			: "";
	appendJourneyByPath(
		target.questDir,
		`Stretch stated by ${who}: ${quiet(hours)}. ${read}${onWord}`,
	);
	return ok(
		`${id} states its stretch, by ${who}: its cell is told that nothing flows to it after ${quiet(hours)}. ${read}`,
	);
}

/** What a reading says of the stretch `extra` sets, or nothing for a mission that stands. */
const stretchRead = (extra: unknown) =>
	standsIn(extra)
		? ""
		: ` Its cell is told that nothing flows to it after ${quiet(stretchStated(extra))}; \`limit\` alone states other hours.`;

/** What `target`'s README states of its mission, and how to state one where it states none. */
function read(target: Address): QuestResult {
	const extra = extraOf(target.questDir);
	if (extra === undefined) {
		return refuse(
			`${target.questId}'s README can't be read as a hypha's, so what it states of a mission can't be said, and one stated now would not be kept. Mend the README first.`,
		);
	}
	const stated = missionFrom(extra);
	if (stated !== undefined) {
		const anew =
			stated.changes === 0
				? "never anew since"
				: `anew ${count(stated.changes, "time")} since the first`;
		return ok(
			`${target.questId}'s mission: ${missionSaid(stated)}. Stated by ${whoOf(stated.by)} at ${stated.at}, ${anew}.${stretchRead(extra)} ${ANEW}`,
		);
	}
	const held = lying(extra);
	if (held === "") return ok(`${target.questId} states no mission. ${HOW}`);
	return ok(
		`${target.questId} states no mission that reads whole: its README holds ${held}, and a mission is its purpose, one end, and who stated it and when, which this verb writes. ${HOW}`,
	);
}

/** The fields beside the known ones in the README of the quest at `questDir`, or nothing where it reads as no quest's. */
function extraOf(questDir: string): Record<string, unknown> | undefined {
	try {
		const readme = readFileSync(join(questDir, "README.md"), "utf8");
		const parsed = parseQuestFrontMatter(readme);
		return parsed ? (parsed.frontMatter._extra ?? {}) : undefined;
	} catch {
		return undefined;
	}
}
