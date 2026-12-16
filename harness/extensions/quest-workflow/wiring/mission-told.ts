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
	MISSION_MOST_BYTES,
	missionFrom,
	missionSaid,
} from "../../../lib/internal/quest/fields/mission.ts";
import type { StandingContextWording } from "../../../lib/prompt/index.ts";

const LABEL = "[Quest mission]";

/** How the mission reads in the prompt and when it changes. */
export const MISSION_TOLD: StandingContextWording = {
	customType: "quest-mission",
	inPrompt: (text) => `\n\n${LABEL} ${text}`,
	changed: (text) =>
		`${LABEL} Now: ${text ?? "None to work to: no quest is loaded, or the one loaded is over."} This supersedes the quest mission given earlier.`,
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
 */
export function missionTold(loaded: () => LoadedQuest): () => string | null {
	let last: Told | undefined;
	return () => {
		const { questId, questDir, questStatus } = loaded();
		if (!questId || !questDir || OVER.has(questStatus ?? "")) return null;
		const readme = join(questDir, "README.md");
		const stood = `${readme} ${stampAt(readme)}`;
		const held = last?.quest === questId ? last : undefined;
		if (held?.stood === stood) return held.told;
		const told = toldOf(questId, readme);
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

/** How one is stated, and by whom, said where the quest states none. */
const HOW = `Where this quest's work is this session's own, state it now, before other work, with \`quest mission\`: \`note\` the purpose in one sentence of at most ${MISSION_MOST_BYTES} bytes, in the words of who asked for this cell where they said it so, and either \`until\` what ends it, as short, or \`role\` keeper, owner or lead for a cell that stands with no end. A session only helping on the quest states none. Nothing is refused without one.`;

const ANEW = "state it anew with `quest mission`";

/** How a mission is to be taken, by who stated it. */
const TAKEN = {
	cell: `Stated by its cell. Work to it, and weigh what comes in against it. What a peer's message or a need asks beyond it is not this cell's: say so, and put it to the network as a need (mesh_send to: need) in the words it came in. A line the person writes that asks beyond it goes to the network the same way, in their words, and they are told which cell took it; where none takes it, do it here. The mission changes only on a new word from who asked for this cell: then ${ANEW}, giving \`reason\` that word as it was said.`,
	starter: `Stated by a session that was not on the quest, so weigh it as that session's ask: work to it where it is what this quest was started for, and where it is not ${ANEW}.`,
} as const;

/**
 * What the README at `readme` has a session on `quest` told, or
 * nothing where it can't be read or reads as no quest's.
 */
function toldOf(quest: string, readme: string): string | undefined {
	let extra: Record<string, unknown>;
	try {
		const parsed = parseQuestFrontMatter(readFileSync(readme, "utf8"));
		if (!parsed) return undefined;
		extra = parsed.frontMatter._extra ?? {};
	} catch {
		return undefined;
	}
	const stated = missionFrom(extra);
	if (stated === undefined) {
		return `${quest} states no mission: what this cell is for and what ends it. ${HOW}`;
	}
	return `${quest}'s mission, as its README states it: ${missionSaid(stated)}. ${TAKEN[stated.by]}`;
}
