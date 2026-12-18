/**
 * A session is told its quest's mission, or that the quest states none.
 *
 * A cell is its quest, and what the cell is for and what ends it is
 * stated in the quest's README (../verbs/mission.ts). Nothing put that
 * before the session doing the work, so a cell could state a mission
 * and drift from it, and a quest that states none was never asked
 * for one. This is a standing context (lib/prompt): a session not
 * yet talking starts with it in its prompt, one under way hears it
 * once as a message at its next turn, and a mission stated or stated
 * anew since is said once more.
 *
 * It is never a refusal: a quest that states none loses nothing, and
 * the line says so. Only the session whose own work the quest is is
 * asked to state one, since several may have it loaded. A mission is
 * said as its README states it, and one stated from outside the quest
 * as that session's ask, since any session may state another quest's.
 *
 * A cell's own is said as what it weighs everything that comes in
 * against (Joel, 16 December 2026: «everything that comes in, they
 * evaluate against that»). It used to be told to state its mission
 * anew wherever its work had moved past it, so the mission followed
 * the work; now what lies beyond it goes to the network as a need,
 * and the mission changes only on a new word from who asked for the
 * cell (../verbs/mission.ts). A line of the person's is never left
 * undone for it: where no cell takes the need, it is done here.
 *
 * The line that asks for a mission says how long each half may be.
 * It said no bound, and the tool's parameters said `until` was a
 * date to find by and `role` a Cast's, so on one machine on 16
 * December a new cell's statement was refused 11 times for its
 * length and 14 times for giving a purpose alone.
 *
 * A mission that holds a name its cell coined (a document's id, a
 * cell's address, an id, a path or code) is one the person can't read,
 * and on his laptop on 16 December 61 of the 192 stated were so. The
 * cell is asked to say it again in plain words, since stating one cold
 * waits on no word (../verbs/mission.ts) and nothing else told a cell
 * that its own was not. A cell named by an address of letters alone
 * is told from a word by the cells the mesh knows (window-place.ts),
 * as the count tells it.
 *
 * A cell told how to state its mission anew on a word is told where
 * that word's names go. The word is given as it was said, and it
 * often names a cell by address; told nothing of it, a cell
 * gave its new end in the word's own terms and was refused, four
 * times in four sessions on one machine on 18 December.
 *
 * A mission is said only where the hypha tool stated it
 * (quest/documents/vouched.ts): the records lie where a fenced
 * command can write, and a purpose one wrote was said to the cell as
 * what it works to. One a plain write changed is held: the session is
 * told it is not said, why, and to state it anew from what the cell
 * was asked, never from what the README holds. Who asked is held the
 * same way, since a cell's mission changes on their word.
 *
 * A session on no quest hears nothing, and so does one whose quest is
 * over or whose README can't be read. One already told keeps what it
 * was told while the README can't be read (a hand's edit half saved),
 * and that README is read again at the next turn; once its quest is
 * put down or over it hears that there is none to work to.
 */

import { readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { stampOf } from "../../../lib/internal/files/stamped-read.ts";
import { parseQuestFrontMatter } from "../../../lib/internal/quest/documents/frontmatter.ts";
import {
	type HoldTold,
	heldIn,
	MISSION_PARTS,
	NOT_THE_TOOLS,
	vouchedStamp,
} from "../../../lib/internal/quest/documents/vouched.ts";
import { ASKER } from "../../../lib/internal/quest/fields/asker.ts";
import {
	MISSION_MOST_BYTES,
	missionFrom,
	missionSaid,
	type Stated,
} from "../../../lib/internal/quest/fields/mission.ts";
import {
	coinedByHalf,
	coinedSaid,
	NAMES_IN_REASON,
	SAID_PLAINLY,
} from "../../../lib/internal/quest/fields/mission-cold.ts";
import { FROM_PERSON } from "../../../lib/mesh/address.ts";
import type { StandingContextWording } from "../../../lib/prompt/index.ts";
import { cellsKnown } from "../window-place.ts";

const LABEL = "[Hypha mission]";

/** How the mission reads in the prompt and when it changes. */
export const MISSION_TOLD: StandingContextWording = {
	customType: "quest-mission",
	inPrompt: (text) => `\n\n${LABEL} ${text}`,
	changed: (text) =>
		`${LABEL} Now: ${text ?? "None to work to: this session extends no hypha, or the one loaded is over."} This supersedes the hypha mission given earlier.`,
};

/** The quest a session has loaded, as far as its mission's telling reads it. */
export interface LoadedQuest {
	readonly questId: string | null;
	readonly questDir: string | null;
	readonly questStatus: string | null;
}

/** What was last told of a quest, and the README it was read from. */
interface Told {
	readonly quest: string;
	/** The README's stamp as it was read, or nothing where the read failed. */
	readonly stood: string | undefined;
	readonly told: string | null;
}

/**
 * What a session on `loaded()`'s quest is told of its mission, asked
 * on every turn and read again only when the quest's README changes.
 * `known` are the cells known by address as it is read, and
 * `holdTold` is told each part of the mission held back, to count it.
 */
export function missionTold(
	loaded: () => LoadedQuest,
	known: () => ReadonlySet<string> = cellsKnown,
	holdTold?: HoldTold,
): () => string | null {
	let last: Told | undefined;
	return () => {
		const { questId, questDir, questStatus } = loaded();
		if (!questId || !questDir || OVER.has(questStatus ?? "")) return null;
		const readme = join(questDir, "README.md");
		const stood = `${readme} ${stampAt(readme)} ${vouchedStamp(readme)}`;
		const held = last?.quest === questId ? last : undefined;
		if (held?.stood === stood) return held.told;
		const told = toldOf(questId, readme, known, holdTold);
		// One that can't be read says nothing new: what was told stands,
		// and the next turn reads it again, whatever its stamp.
		last =
			told === undefined
				? { quest: questId, stood: undefined, told: held?.told ?? null }
				: { quest: questId, stood, told };
		return last.told;
	};
}

/** The stamp of the file at `path`, or a word no stamp is where it can't be asked. */
function stampAt(path: string): string {
	try {
		return stampOf(statSync(path));
	} catch {
		return "gone";
	}
}

/** A quest that is over states no mission anew, so its session hears none. */
const OVER: ReadonlySet<string> = new Set(["concluded", "retired"]);

const ONE_SENTENCE = `one sentence of at most ${MISSION_MOST_BYTES} bytes`;

/** How one is stated, and by whom, said where the quest states none. */
const HOW = `Where this hypha's work is this session's own, state it now, before other work, with \`hypha mission\`: \`note\` the purpose in one sentence of at most ${MISSION_MOST_BYTES} bytes, in the words of who asked for this cell where they said it so, and either \`until\` what ends it, in a few words, or \`role\` keeper, owner or lead for a cell that stands with no end; ${SAID_PLAINLY}. A session only helping on the hypha states none. Nothing is refused without one.`;

/**
 * How one that stands is stated anew, with the bound said and which
 * parameter says which half: a session told only the verb wrote both
 * halves into one longer sentence, was refused and wrote it again,
 * five times in five sessions on one machine in a day.
 */
const ANEW = `state it anew with \`hypha mission\`, \`note\` the purpose and \`until\` what ends it, each ${ONE_SENTENCE}`;

/**
 * Who asked for the cell, as its quest's record names them, said after
 * "who asked for this cell": a cell told only that its mission changes
 * on their word could not tell a pivot of its orchestrator's from any
 * peer's ask. Nothing where the record names nobody.
 */
function askerSaidIn(extra: Record<string, unknown>): string {
	const asker = extra[ASKER];
	if (typeof asker !== "string" || asker === "") return "";
	return asker === FROM_PERSON ? ", the person" : `, ${asker}`;
}

/**
 * How a mission is to be taken, by who stated it. A cell's says first
 * what changes it, so a line that changes what the cell is for reads
 * apart from one that asks for other work, which goes to the network.
 */
const TAKEN = {
	cell: (asker: string) =>
		`Stated by its cell. Work to it, and weigh what comes in against it. It changes only on a new word from who asked for this cell${asker}, one that changes what the cell is for or what ends it: then ${ANEW}, giving \`reason\` that word as it was said; ${NAMES_IN_REASON}. Anything else that asks beyond it is other work. A peer's message or need that does is not this cell's: answer so, and put it to the network as a need (mesh_send to: need), saying who it came from. A line the person writes that does goes to the network the same way, in their words, and they are told which cell took it; where none takes it, do it here.`,
	starter: () =>
		`Stated by a session that was not on the hypha, so weigh it as that session's ask: work to it where it is what this hypha was started for, and where it is not ${ANEW}.`,
} as const;

/**
 * What a session is told of a mission that doesn't read cold, or
 * nothing of one that does. It names the kinds held and the half that
 * holds them, with what to give to say that half again: a cell told
 * only that its words are unreadable reworded its purpose, left a
 * name in what ends it, and was refused for want of a word. `known`
 * is asked only for a mission, since most sessions state none.
 */
function coldAsked(stated: Stated, known: () => ReadonlySet<string>): string {
	const held = coinedByHalf(stated, known());
	const purpose =
		held.purpose.length === 0
			? undefined
			: `its purpose holds ${coinedSaid(held.purpose)}`;
	const end =
		held.end.length === 0
			? undefined
			: `what ends it holds ${coinedSaid(held.end)}`;
	if (purpose === undefined && end === undefined) return "";
	const where = [purpose, end].filter((half) => half !== undefined);
	const giving =
		purpose !== undefined && end !== undefined
			? `\`note\` the purpose and \`until\` what ends it, each in ${ONE_SENTENCE}`
			: purpose !== undefined
				? `\`note\` the purpose in ${ONE_SENTENCE}`
				: `\`until\` what ends it in ${ONE_SENTENCE}`;
	return ` As stated ${where.join(" and ")}, which nobody outside this cell can read: state it anew now in plain words that say what each is, giving ${giving}, changing nothing of what the cell is for. That waits on no word, and \`reason\` is left out.`;
}

/**
 * What the README at `readme` has a session on `quest` told, or
 * nothing where it can't be read or reads as no quest's.
 */
function toldOf(
	quest: string,
	readme: string,
	known: () => ReadonlySet<string>,
	holdTold?: HoldTold,
): string | undefined {
	let extra: Record<string, unknown>;
	let held: ReturnType<typeof heldIn>;
	try {
		const text = readFileSync(readme, "utf8");
		const parsed = parseQuestFrontMatter(text);
		if (!parsed) return undefined;
		extra = parsed.frontMatter._extra ?? {};
		held = heldIn(readme, text, holdTold);
	} catch {
		return undefined;
	}
	if (MISSION_PARTS.some((part) => held.includes(part))) {
		return `${quest}'s mission is not said here: what its README states of it ${NOT_THE_TOOLS}. Where this hypha's work is this session's own, ${ANEW}, from what this cell was asked and never from what the README holds now, giving \`reason\` that a write that was not the hypha tool's changed it. A session only helping on the hypha states none.`;
	}
	const stated = missionFrom(extra);
	if (stated === undefined) {
		return `${quest} states no mission: what this cell is for and what ends it. ${HOW}`;
	}
	const askerHeld = held.includes(ASKER);
	const asker = askerHeld ? "" : askerSaidIn(extra);
	return `${quest}'s mission, as its README states it: ${missionSaid(stated)}. ${TAKEN[stated.by](asker)}${coldAsked(stated, known)}${askerHeld ? ASKER_HELD : ""}`;
}

/** What is said where the line naming who asked for the cell is held. */
const ASKER_HELD = ` Who asked for this cell is not said: that line of its README ${NOT_THE_TOOLS}.`;
