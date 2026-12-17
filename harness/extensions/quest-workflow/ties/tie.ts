/**
 * `tie` and `untie`: the ties a hypha keeps to other hyphae, and the
 * web around one read from both ends.
 *
 * `tie` given a `ref` writes ties on the hypha `id` names (else the one
 * this session extends), each as `cause:ID`, and `untie` takes them
 * off. `tie` with no `ref` reads the web around that hypha: the one it
 * branched from, the ties it keeps, and the ties every other hypha
 * here keeps to it, which no reader of its own README would find.
 */

import { saidId, tagOf } from "../../../lib/core/quest/said.ts";
import { commaList } from "../../../lib/core/quest/verbs/shared.ts";
import {
	discoverQuests,
	type QuestIndex,
} from "../../../lib/internal/quest/discovery/discovery.ts";
import { appendJourneyByPath } from "../../../lib/internal/quest/documents/append-journey.ts";
import { mutateQuestFrontMatter } from "../../../lib/internal/quest/fields/mutate.ts";
import {
	saidTie,
	saidTieBack,
	TIE_CAUSES,
	TIES,
	type Tie,
	type TieCause,
	tieCause,
	tiesFrom,
	withoutTie,
	withTie,
} from "../../../lib/internal/quest/fields/ties.ts";
import type { QuestFrontMatter } from "../../../lib/quest/types.ts";
import type { QuestState } from "../state.ts";
import { addressOf } from "../verbs/address.ts";
import {
	ok,
	type QuestResult,
	type QuestToolParams,
	refuse,
} from "../verbs/shared.ts";

/** How a tie is asked for, as a refusal says it. */
const USAGE = `Name each tie in \`ref\` as \`cause:ID\`, the cause one of ${TIE_CAUSES} and the ID a hypha's tag or long id (\`nourishes:F0BKO3\`); separate several with commas.`;

/** A tie as asked: its cause and the hypha it names, by its record's id. */
type Asked = Pick<Tie, "cause" | "to">;

/** The ties a hypha's front matter keeps. */
export function tiesOf(fm: Pick<QuestFrontMatter, "_extra">): Tie[] {
	return tiesFrom(fm._extra?.[TIES]);
}

/**
 * A hypha's own ties on one line, as `show` says them under where it
 * stands, or nothing where it keeps none.
 */
export function tiesSaid(
	fm: Pick<QuestFrontMatter, "_extra">,
): string | undefined {
	const ties = tiesOf(fm);
	if (ties.length === 0) return undefined;
	return ties.map((tie) => saidTie(tie, saidId(tie.to))).join(", ");
}

/** Tie the hypha `id` names to the ones `ref` names, or read its web. */
export function tie(state: QuestState, params: QuestToolParams): QuestResult {
	if (!params.ref?.trim()) return web(state, params);
	return change(state, params, "tie");
}

/** Take the ties `ref` names off the hypha `id` names. */
export function untie(state: QuestState, params: QuestToolParams): QuestResult {
	if (!params.ref?.trim()) return refuse(`Nothing changed. ${USAGE}`);
	return change(state, params, "untie");
}

/** The hypha a tie verb acts on, or why there is none. */
function hyphaNamed(
	state: QuestState,
	params: QuestToolParams,
): { questId: string; questDir: string } | { refusal: string } {
	const target = addressOf(state, params.id, { focused: false });
	if ("refusal" in target) return target;
	if (target.documentId) {
		return {
			refusal: `${target.documentId} is a document; a tie joins hyphae. Name its hypha, ${target.questId}, instead.`,
		};
	}
	return target;
}

/**
 * The ties `ref` asks for, each naming a hypha this machine holds a
 * record of by that record's id, or why one can't be read. A tie to a
 * hypha nothing here knows would be a name no reader could follow.
 */
function asked(
	ref: string | undefined,
	index: QuestIndex,
	own: string,
): Asked[] | { refusal: string } {
	const ties: Asked[] = [];
	for (const token of commaList(ref)) {
		const at = token.indexOf(":");
		const cause = at > 0 ? tieCause(token.slice(0, at)) : undefined;
		if (!cause) {
			return {
				refusal: `Nothing changed: "${token}" names no cause. ${USAGE}`,
			};
		}
		const to = recordId(token.slice(at + 1).trim(), index);
		if (!to) {
			return {
				refusal: `Nothing changed: "${token}" names no hypha this machine holds a record of. ${USAGE}`,
			};
		}
		if (to === own) {
			return {
				refusal: `Nothing changed: ${saidId(own)} is the hypha itself, and a hypha ties to another.`,
			};
		}
		ties.push({ cause, to });
	}
	return ties.length > 0 ? ties : { refusal: `Nothing changed. ${USAGE}` };
}

/** The id of the record `said` names, by its long id or its tag alone. */
function recordId(said: string, index: QuestIndex): string | undefined {
	if (index.quests.has(said)) return said;
	const tag = tagOf(said);
	if (!tag) return undefined;
	return [...index.quests.keys()].find((id) => tagOf(id) === tag);
}

/** Write or take off the ties `ref` names, journalling each change. */
function change(
	state: QuestState,
	params: QuestToolParams,
	how: "tie" | "untie",
): QuestResult {
	const target = hyphaNamed(state, params);
	if ("refusal" in target) return refuse(target.refusal);
	const { index } = discoverQuests(state.questsRoot);
	const ties = asked(params.ref, index, target.questId);
	if ("refusal" in ties) return refuse(ties.refusal);
	const since = new Date().toISOString();
	const changed: Asked[] = [];
	const result = mutateQuestFrontMatter(target.questDir, (fm) => {
		let listed: unknown = fm._extra?.[TIES];
		for (const one of ties) {
			const next =
				how === "tie"
					? withTie(listed, { ...one, since })
					: withoutTie(listed, one);
			if (!next) continue;
			listed = next;
			changed.push(one);
		}
		if (changed.length === 0) return undefined;
		const { [TIES]: _was, ...rest } = fm._extra ?? {};
		const kept = Array.isArray(listed) && listed.length > 0;
		const extra = kept ? { ...rest, [TIES]: listed } : rest;
		return { ...fm, _extra: Object.keys(extra).length > 0 ? extra : undefined };
	});
	if (!result.ok) return refuse(result.guidance);
	const own = saidId(target.questId);
	const said = (list: readonly Asked[]) =>
		list.map((one) => saidTie(one, saidId(one.to))).join(", ");
	if (changed.length === 0) {
		return ok(
			how === "tie"
				? `${own} already ${said(ties)}.`
				: `${own} kept no tie that ${said(ties)}.`,
			{ ties: [], changed: false },
		);
	}
	appendJourneyByPath(
		target.questDir,
		how === "tie"
			? `Tied: it ${said(changed)}.`
			: `Untied: it no longer ${said(changed)}.`,
	);
	return ok(
		how === "tie"
			? `${own} now ${said(changed)}. Each hypha named is told nothing of it and owes nothing by it; \`tie\` with its id reads the tie from its end.`
			: `${own} no longer ${said(changed)}.`,
		{ ties: changed, changed: true },
	);
}

/** The causes in the order a web lists them. */
const ORDER: readonly TieCause[] = ["fuses", "nourishes", "draws"];

/**
 * The web around the hypha `id` names: what it branched from, the ties
 * it keeps and the ties kept to it, read from every record here.
 */
function web(state: QuestState, params: QuestToolParams): QuestResult {
	const target = hyphaNamed(state, params);
	if ("refusal" in target) return refuse(target.refusal);
	const { index } = discoverQuests(state.questsRoot);
	const own = index.quests.get(target.questId)?.doc.frontMatter;
	if (!own) return refuse(`Could not read ${target.questId}'s README.`);
	const out = byCause(tiesOf(own)).map((one) => saidTie(one, saidId(one.to)));
	const back: string[] = [];
	for (const [id, entry] of index.quests) {
		if (id === target.questId) continue;
		const toIt = tiesOf(entry.doc.frontMatter).filter(
			(one) => one.to === target.questId,
		);
		for (const one of byCause(toIt)) back.push(saidTieBack(one, saidId(id)));
	}
	const leading = own.parent ? [`branched from ${saidId(own.parent)}`] : [];
	const lines = [...leading, ...out, ...back];
	const name = saidId(target.questId);
	if (lines.length === 0) {
		return ok(
			`${name} is tied to no hypha, and none here ties to it. ${USAGE}`,
			{ ties: [], readOnly: true },
		);
	}
	return ok(`${name}'s ties:\n${lines.map((line) => `  ${line}`).join("\n")}`, {
		ties: lines,
		readOnly: true,
	});
}

/** `ties` in the order a web lists causes, each cause's as written. */
function byCause(ties: readonly Tie[]): Tie[] {
	return ORDER.flatMap((cause) => ties.filter((one) => one.cause === cause));
}
