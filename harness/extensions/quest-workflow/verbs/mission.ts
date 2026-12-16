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
 * three it reads what is stated and says how to state one.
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
import { readsCold } from "../../../lib/internal/quest/fields/mission-cold.ts";
import { mutateQuestFrontMatter } from "../../../lib/internal/quest/fields/mutate.ts";
import { wordCameIn } from "../../../lib/internal/session/word-came-in.ts";
import { count } from "../../../lib/ui/count.ts";
import type { QuestState } from "../state.ts";
import { type Address, addressOf } from "./address.ts";
import {
	ok,
	type QuestResult,
	type QuestToolParams,
	refuse,
} from "./shared.ts";

/** How one is stated, said wherever none reads. */
const HOW = `To state one: \`note\` what its cell is for, in one sentence of at most ${MISSION_MOST_BYTES} bytes, and either \`until\` what ends it, as short, or \`role\` keeper, owner or lead for a cell that stands with no end.`;

/**
 * What a create answers the session it puts on the quest it made:
 * that session is the quest's cell, and a cell says what it is for
 * and what ends it before it does anything else. Told only as a
 * standing line a turn later, 22 of the 43 quests made on 16 December
 * stated one and 4 of the 51 made the two days before.
 */
export const STATE_IT_FIRST = `It states no mission yet. State it now, before other work: \`quest mission\` with \`note\` what this cell is for, in one sentence of at most ${MISSION_MOST_BYTES} bytes and in the words of who asked for it where they said it so, and \`until\` what ends it, as short, or \`role\` keeper, owner or lead for a cell that stands with no end.`;

/** How one that stands is stated anew, said wherever one is read. */
const ANEW =
	"It changes only on a new word from who asked for its cell: to state it anew, give `note`, `until` or `role` again, what is not given being kept, and as its cell give `reason` that word as it was said.";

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

/** The session a mission is stated from: its id, and its log, where a cell's new word is looked for. */
export interface StatedFrom {
	readonly session?: string;
	readonly log: readonly unknown[];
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
			`${target.documentId} is a document; only a quest states a mission. Name its quest, ${target.questId}, instead.`,
		);
	}
	const note = given(params.note);
	const until = given(params.until);
	const role = given(params.role);
	if (note === undefined && until === undefined && role === undefined) {
		return read(target);
	}
	const said = saidOf(note, until, role);
	if ("refused" in said) return refuse(said.refused);
	// A session's own quest waits unloaded while a slow disk finds it.
	const own = target.loaded || state.pendingQuest?.questId === target.questId;
	return stateIt(
		target,
		said,
		{ own, session: from.session },
		wordOf(given(params.reason), from.log),
	);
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
 * Any other change is free, and let on neither.
 */
function changedOn(
	before: Mission | undefined,
	stated: Stated,
	by: Mission["by"],
	word: Word,
): ChangedOn | "free" | undefined {
	if (before?.by !== "cell" || by !== "cell") return "free";
	if (word.quote !== undefined) {
		return { on: "word", from: wordCameIn(word.log, before.at, word.quote) };
	}
	return !readsCold(before) && readsCold(stated) ? { on: "cold" } : undefined;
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

/** What `note`, `until` and `role` say, each as a statement keeps it, or why not. */
function saidOf(
	note: string | undefined,
	until: string | undefined,
	role: string | undefined,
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
		return {
			refused: `The purpose can't be kept: ${purpose.refused}.`,
		};
	}
	const when = until === undefined ? undefined : missionLine(until);
	if (when !== undefined && "refused" in when) {
		return {
			refused: `What ends it can't be kept: ${when.refused}.`,
		};
	}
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
 * A cell's change to its own waits on `word`.
 */
function stateIt(
	target: Address,
	said: Said,
	stating: Stating,
	word: Word,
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
		on = changedOn(before, stated, by, word);
		if (on === undefined) {
			held = before;
			return undefined;
		}
		changes = Number(next["mission-changes"]);
		return { ...fm, _extra: next };
	});
	if (!outcome.ok) return refuse(outcome.guidance);
	if (stated === undefined) {
		return refuse(
			`${target.questId} states no mission yet, so give both: \`note\` what its cell is for, and \`until\` what ends it or \`role\` keeper, owner or lead.`,
		);
	}
	if (held !== undefined) {
		return refuse(heldSaid(target.questId, held));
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

/** What `target`'s README states of its mission, and how to state one where it states none. */
function read(target: Address): QuestResult {
	const extra = extraOf(target.questDir);
	if (extra === undefined) {
		return refuse(
			`${target.questId}'s README can't be read as a quest's, so what it states of a mission can't be said, and one stated now would not be kept. Mend the README first.`,
		);
	}
	const stated = missionFrom(extra);
	if (stated !== undefined) {
		const anew =
			stated.changes === 0
				? "never anew since"
				: `anew ${count(stated.changes, "time")} since the first`;
		return ok(
			`${target.questId}'s mission: ${missionSaid(stated)}. Stated by ${whoOf(stated.by)} at ${stated.at}, ${anew}. ${ANEW}`,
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
