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
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { appendJourneyByPath } from "../../../lib/internal/quest/documents/append-journey.ts";
import { parseQuestFrontMatter } from "../../../lib/internal/quest/documents/frontmatter.ts";
import {
	isStanding,
	MISSION_FIELDS,
	type Mission,
	type MissionEnd,
	missionFrom,
	missionLine,
	missionSaid,
	type Stated,
	withMission,
} from "../../../lib/internal/quest/fields/mission.ts";
import { mutateQuestFrontMatter } from "../../../lib/internal/quest/fields/mutate.ts";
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
const HOW =
	"To state one: `note` what its cell is for, in one sentence, and either `until` what ends it or `role` keeper, owner or lead for a cell that stands with no end.";

/** How one that stands is stated anew, said wherever one is read. */
const ANEW =
	"To state it anew, give `note`, `until` or `role` again; what is not given is kept.";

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

/** State or read the mission of the quest `id` names, else the loaded one. */
export function mission(
	state: QuestState,
	params: QuestToolParams,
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
	return stateIt(target, said, own ? "cell" : "starter");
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
 * the one that stands, as `by`: its cell where the quest is this
 * session's own, its starter otherwise.
 */
function stateIt(target: Address, said: Said, by: Mission["by"]): QuestResult {
	let before: Mission | undefined;
	let left = "";
	let stated: Stated | undefined;
	let changes: number | undefined;
	const outcome = mutateQuestFrontMatter(target.questDir, (fm) => {
		before = missionFrom(fm._extra);
		left = before === undefined ? lying(fm._extra ?? {}) : "";
		const purpose = said.purpose ?? before?.purpose;
		const end = said.end ?? before?.end;
		if (purpose === undefined || end === undefined) return undefined;
		stated = { purpose, end };
		const next = withMission(fm._extra, stated, by, new Date().toISOString());
		if (next === undefined) return undefined;
		changes = Number(next["mission-changes"]);
		return { ...fm, _extra: next };
	});
	if (!outcome.ok) return refuse(outcome.guidance);
	if (stated === undefined) {
		return refuse(
			`${target.questId} states no mission yet, so give both: \`note\` what its cell is for, and \`until\` what ends it or \`role\` keeper, owner or lead.`,
		);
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
	const line =
		before === undefined
			? `by ${who}: ${now}.${took}`
			: `anew by ${who}, change ${changes}: ${now}. It read: ${missionSaid(before)}.`;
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
