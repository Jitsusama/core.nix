/**
 * `tie` and `untie`: the ties a hypha keeps to other hyphae, and the
 * web around one read from both ends.
 *
 * `tie` given a `ref` writes ties on the hypha `id` names (else the one
 * this session extends), each as `cause:ID`, and `untie` takes them
 * off. `tie` with no `ref` reads the web around that hypha: the one it
 * branched from, the ties it keeps, and the ties every other hypha
 * here keeps to it, which no reader of its own README would find.
 *
 * A tie is its keeper's claim, so the hypha it names need not have a
 * record here: named by its whole long id it is written as given, and
 * said as kept and unread here wherever the tie is said. A bare tag
 * still needs a record, since nothing here can say which hypha it is,
 * unless the hypha's own ties already keep one under it, which `untie`
 * then takes off. No node is asked whether any machine holds the id:
 * the ask may wait a minute and three quarters, and its no does not
 * tell a hypha nobody keeps from one this machine may not read.
 */

import { isTag, saidId, tagOf } from "../../../lib/core/quest/said.ts";
import { commaList } from "../../../lib/core/quest/verbs/shared.ts";
import { isHyphaId } from "../../../lib/internal/quest/creation/id.ts";
import {
	discoverQuests,
	type QuestIndex,
} from "../../../lib/internal/quest/discovery/discovery.ts";
import { appendJourneyByPath } from "../../../lib/internal/quest/documents/append-journey.ts";
import { mutateQuestFrontMatter } from "../../../lib/internal/quest/fields/mutate.ts";
import {
	heldAs,
	saidOwnTie,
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

/**
 * A tie as asked: its cause and the hypha it names, by its record's id
 * or, where this machine holds no record of it (`unread`), as given.
 */
type Asked = Pick<Tie, "cause" | "to"> & { readonly unread?: true };

/** The ties a hypha's front matter keeps. */
function tiesOf(fm: Pick<QuestFrontMatter, "_extra">): Tie[] {
	return tiesFrom(fm._extra?.[TIES]);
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
 * The ties `ref` asks for on the hypha `own`, or why one can't be read.
 * Each names a hypha this machine holds a record of by that record's
 * id, or one it holds none of by the whole long id given.
 */
function asked(
	ref: string | undefined,
	index: QuestIndex,
	own: string,
	how: "tie" | "untie",
): Asked[] | { refusal: string } {
	const kept = tiesOf(index.quests.get(own)?.doc.frontMatter ?? {});
	const ties: Asked[] = [];
	for (const token of commaList(ref)) {
		const at = token.indexOf(":");
		const cause = at > 0 ? tieCause(token.slice(0, at)) : undefined;
		if (!cause) {
			return {
				refusal: `Nothing changed: "${token}" names no cause. ${USAGE}`,
			};
		}
		const said = token.slice(at + 1).trim();
		const to = heldAs(said, index.quests);
		if (to === own) {
			return {
				refusal: `Nothing changed: ${saidId(own)} is the hypha itself, and a hypha ties to another.`,
			};
		}
		if (to) {
			ties.push({ cause, to });
			continue;
		}
		const far = farNamed(said, kept, cause, how);
		if (far) {
			ties.push({ cause, to: far, unread: true });
			continue;
		}
		return {
			refusal:
				how === "tie" && isTag(said)
					? `Nothing changed: this machine holds no record of a hypha tagged ${said}, and a tag alone doesn't say which hypha it is. Name it by its whole long id in the tag's place, and the tie is written with no record of it here.`
					: `Nothing changed: "${token}" names no hypha. ${USAGE}`,
		};
	}
	return ties.length > 0 ? ties : { refusal: `Nothing changed. ${USAGE}` };
}

/**
 * The hypha `said` names where this machine holds no record of it: a
 * whole long id as given, which names one hypha wherever it is kept,
 * or, for a tie being taken off, a bare tag as the hypha's own ties of
 * that `cause`, `kept`, name it, else as given, which takes nothing
 * off. Nothing for any other word, or for a bare tag in a tie being
 * written.
 */
function farNamed(
	said: string,
	kept: readonly Tie[],
	cause: TieCause,
	how: "tie" | "untie",
): string | undefined {
	if (isHyphaId(said)) return said;
	if (how === "tie" || !isTag(said)) return undefined;
	const own = kept.find((one) => one.cause === cause && tagOf(one.to) === said);
	return own?.to ?? said;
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
	const ties = asked(params.ref, index, target.questId, how);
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
			? `${own} now ${said(changed)}.${unreadSaid(changed)}`
			: `${own} no longer ${said(changed)}.`,
		{ ties: changed, changed: true },
	);
}

/**
 * What follows the ties just written: that each hypha named owes
 * nothing by one, and, of those this machine holds no record of, that
 * the tie is kept all the same and how it comes off.
 */
function unreadSaid(written: readonly Asked[]): string {
	const owes =
		"Each hypha named is told nothing of it and owes nothing by it; `tie` with its id reads the tie from its end";
	const unread = [
		...new Set(written.filter((one) => one.unread).map((one) => one.to)),
	];
	if (unread.length === 0) return ` ${owes}.`;
	const whose = unread.length === 1 ? "its tie" : "each one's tie";
	return ` This machine holds no record of ${unread.join(" or ")}, so ${whose} is kept as written and unread here; \`untie\` with the same long id takes it off. ${owes} on a machine that holds both records.`;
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
	const out = byCause(tiesOf(own)).map((one) => saidOwnTie(one, index.quests));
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
