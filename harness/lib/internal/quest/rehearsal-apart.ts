/**
 * A rehearsal takes up and changes only the hyphae it germinated.
 *
 * A session its node says was started as a rehearsal
 * (../session/rehearsal.ts) asks no person: its questions are kept
 * off their lists and what releases something is refused it. So a
 * rehearsal that came to hold real work would lose what that work
 * asks of the person, unanswered. The node sees which hypha a session
 * extends only afterwards, so the refusal is the harness's, and it is
 * made here for every road:
 *
 * - An act of the hypha tool ({@link rehearsalApart}, called once by
 *   the tool's dispatch, which `mesh_sprout`'s ramus goes through
 *   too). Every act not listed as changing nothing is refused where a
 *   hypha it names in `id`, `leading` or a tie's `ref`, or with no
 *   `id` the one the session has loaded, is neither one this session
 *   germinated nor under one. An act added later is refused there
 *   until it is listed, so the rule fails closed. An act that changes
 *   hyphae it does not name is refused whole. A `retract` and an
 *   `untie` from its own hypha stay free, since each only lets go.
 * - A sprout's start ({@link seedRead}): its seed's link is read as
 *   words alone, so the start finds no hypha by it, joins none and
 *   marks none with it, and germinates its own; a later start of that
 *   link's work then finds no rehearsal's hypha holding it.
 * - A hypha the session has loaded all the same ({@link standsApart}):
 *   one its start found by its folder, its log or its record, or one
 *   it took up before its node had said what it is. The workflow puts
 *   it down, as a `retract` does, and tells the session why
 *   ({@link putDownSaid}), so the session reads at no hypha's tip but
 *   its own and another may extend the one it left.
 *
 * What a session germinated is kept in its own log, an entry a hypha
 * ({@link keepGerminated}), by every session and whatever its node
 * says, since a start makes its hypha before a run can ask: a reload
 * and a move to another machine keep it, and nothing a hypha's record
 * says, which any session can write, makes it a rehearsal's own. A
 * hypha a session germinated before it ran this is read as another's.
 *
 * Whether the session is a rehearsal is read from the one reader of
 * it and nowhere else, so once that says it is none, as after a line
 * the person typed in it, nothing here refuses anything.
 */

import { saidActions, saidId, tagOf } from "../../core/quest/said.ts";
import type { QuestToolParams } from "../../core/quest/verbs/shared.ts";
import { isRecord } from "../record.ts";
import { rehearsalHere } from "../session/rehearsal.ts";
import { discoverQuests, type QuestIndex } from "./discovery/discovery.ts";
import { questIdForCwd } from "./discovery/resolve-cwd.ts";
import { type SproutSeed, sproutSeedFrom } from "./sessions/sprout-seed.ts";

/**
 * The log entry that says its session germinated a hypha, written as
 * the hypha is made: its data `{ id }`, the hypha's long id.
 */
export const GERMINATED_ENTRY = "hypha-germinated";

/** The message that tells a rehearsal which hypha it was put down from. */
export const PUT_DOWN_TOLD = "rehearsal-put-down";

/**
 * Keep in a session's `log` that it germinated the hypha `id`. A log
 * that can't be written keeps nothing and costs the germinate nothing:
 * a rehearsal then reads the hypha as another's, which refuses it and
 * loses no work.
 */
export function keepGerminated(
	log: { appendEntry(customType: string, data: unknown): void },
	id: string,
): void {
	try {
		log.appendEntry(GERMINATED_ENTRY, { id });
	} catch {
		// Nothing kept: read as another's, as the comment above says.
	}
}

/** The hyphae the log `entries` says its session germinated, by their tags. */
export function germinatedIn(entries: readonly unknown[]): ReadonlySet<string> {
	const tags = new Set<string>();
	for (const entry of entries) {
		if (!isRecord(entry) || entry.customType !== GERMINATED_ENTRY) continue;
		const id = isRecord(entry.data) ? entry.data.id : undefined;
		if (typeof id === "string") tags.add(tagOf(id) ?? id);
	}
	return tags;
}

/**
 * The seed in `raw` as a sprout's start reads it: as it says
 * (./sessions/sprout-seed.ts), but in a rehearsal its link is held as
 * the last of its words, so the start still says it and finds, joins
 * and marks no hypha by it.
 */
export function seedRead(raw: string | undefined): SproutSeed | undefined {
	const seed = sproutSeedFrom(raw);
	if (!seed?.link || !rehearsalHere()) return seed;
	const { link, ...rest } = seed;
	const words = seed.words ? `${seed.words}\n\n${link}` : link;
	return { ...rest, words };
}

/**
 * Whether the hypha `named` is this session's own, as its log's
 * `germinated` says: one it germinated, or a ramus under one, however
 * far. A hypha this machine holds no record of is its own only where
 * the session germinated it.
 */
function own(
	index: QuestIndex,
	named: string,
	germinated: ReadonlySet<string>,
): boolean {
	const seen = new Set<string>();
	let at: string | null | undefined = named;
	while (at && !seen.has(at)) {
		seen.add(at);
		if (germinated.has(tagOf(at) ?? at)) return true;
		at = index.quests.get(at)?.doc.frontMatter.parent;
	}
	return false;
}

/**
 * Whether a rehearsal must leave the hypha `id` alone: the session is
 * one, and its log `entries` says it neither germinated the hypha nor
 * one it branches from. Never in a session that is no rehearsal.
 */
export function standsApart(
	questsRoot: string,
	id: string,
	entries: readonly unknown[],
): boolean {
	if (!rehearsalHere()) return false;
	const { index } = discoverQuests(questsRoot);
	return !own(index, id, germinatedIn(entries));
}

/**
 * The acts that change no hypha's record: each reads, or changes only
 * what this session has in hand, and a `retract` only lets a hypha go.
 */
const CHANGES_NONE: ReadonlySet<string> = new Set([
	"show",
	"status",
	"list",
	"tree",
	"tree-list",
	"find",
	"who",
	"links",
	"locate",
	"ancestors",
	"sessions",
	"recent",
	"necromass",
	"expand",
	"focus",
	"unfocus",
	"unload",
]);

/** Whether `said` holds words. */
const given = (said: string | undefined): boolean => Boolean(said?.trim());

/** The acts that only read where a call leaves out what they would write. */
const READS_WHERE: Readonly<
	Record<string, (call: QuestToolParams) => boolean>
> = {
	tie: (call) => !given(call.ref),
	budget: (call) => !given(call.ref),
	config: (call) => !given(call.ref),
	lines: (call) => !given(call.query),
	mission: (call) =>
		!(given(call.note) || given(call.until) || given(call.role)),
	"reopen-sessions": (call) => call.force !== true,
};

/**
 * The acts that change hyphae a call does not name: a budget named
 * for every live hypha, a rank kept among siblings, and sessions
 * reopened on whatever hyphae they were on.
 */
const ACROSS: ReadonlySet<string> = new Set([
	"budget-sweep",
	"reopen-sessions",
	"top",
	"bottom",
	"bump",
	"sink",
	"before",
	"after",
	"renumber",
]);

/** The acts whose call with no `id` is no act on the hypha loaded. */
const NOT_THE_LOADED: ReadonlySet<string> = new Set(["create", "load"]);

/** Whether `call` changes nothing: a read, or a dry run of any act. */
function changesNothing(call: QuestToolParams): boolean {
	return (
		call.dryRun === true ||
		CHANGES_NONE.has(call.action) ||
		READS_WHERE[call.action]?.(call) === true
	);
}

/** The names a comma-separated `list` holds. */
const namesIn = (list: string | undefined): string[] =>
	(list ?? "")
		.split(",")
		.map((one) => one.trim())
		.filter((one) => one.length > 0);

/**
 * The hypha `named` names as this machine's records have it: a
 * hypha's own id, by its id or its tag, or the hypha that holds a
 * document of that id; as given where no record here goes by it.
 */
function hyphaNamed(index: QuestIndex, named: string): string {
	const held = index.quests.get(named)?.doc.frontMatter.id;
	if (held) return held;
	const tag = tagOf(named);
	for (const [id, entry] of index.quests) {
		if (tag !== undefined && tagOf(id) === tag) return id;
		if (entry.documents.some((one) => one.doc.frontMatter.id === named)) {
			return id;
		}
	}
	return named;
}

/**
 * Every hypha `call` would take up or change: those its `id` names,
 * the one it leads from, those a tie it writes names, a `load` with no
 * `id` the one whose folder `cwd` is in, and any other act with no
 * `id` the one `loaded`.
 */
function hyphaeOf(
	call: QuestToolParams,
	index: QuestIndex,
	loaded: string | null,
	cwd: string | undefined,
): string[] {
	const ids = namesIn(call.id);
	const leading = given(call.parent) && call.parent?.trim() !== "null";
	const folder = call.cwd ?? cwd;
	const found =
		call.action === "load" && ids.length === 0 && folder
			? questIdForCwd(index, folder)
			: undefined;
	const here =
		ids.length === 0 && !NOT_THE_LOADED.has(call.action) ? loaded : undefined;
	const tied =
		call.action === "tie"
			? namesIn(call.ref).map((one) => one.slice(one.indexOf(":") + 1))
			: [];
	return [
		...ids,
		...(leading ? [call.parent?.trim() ?? ""] : []),
		...tied,
		...(found ? [found] : []),
		...(here ? [here] : []),
	].map((one) => hyphaNamed(index, one.trim()));
}

/** The word the tool takes for `call`'s act. */
function saidAct(call: QuestToolParams): string {
	const words = saidActions(call.action);
	return (call.scope === "document" ? words[1] : undefined) ?? words[0] ?? "";
}

/** Why a rehearsal is held to its own hyphae, as each refusal says it. */
const WHY =
	"this session's node says it was started as a rehearsal, whose asks reach no person, so work it took up could wait on a person who is never asked";

/** The way on each refusal names: a hypha of the session's own. */
const WAY_ON =
	"Germinate a hypha of this session's own for the try (`hypha germinate` with a title and no `leading`): it extends, changes, branches from and ties that one and the rami under it as any session does.";

/** What refuses `act` over the hypha `id`, which is `loaded` or named. */
function apartSaid(act: string, id: string, loaded: boolean): string {
	const tag = saidId(id);
	const down = loaded
		? ` This session extends ${tag} from before its node said so: \`hypha retract\` puts it down.`
		: "";
	return `Nothing changed: \`${act}\` would take up or change ${tag}, a hypha this session did not germinate and no ramus under one it did, and a rehearsal changes none but its own: ${WHY}. ${WAY_ON}${down} \`hypha show\` still reads ${tag}, and what it needs goes as a finding to the cell that extends it, or with none to need (mesh_send to: need, about: what it is about).`;
}

/**
 * What a rehearsal is told once the hypha `id`, which it had loaded
 * and did not germinate, is put down.
 */
export function putDownSaid(id: string): string {
	const tag = saidId(id);
	return `This session's node says it was started as a rehearsal, whose asks reach no person, so work it held could wait on a person who is never asked: ${tag} is put down, a hypha this session did not germinate and no ramus under one it did, so another session may extend it, and nothing else of that hypha changed. ${WAY_ON} \`hypha show\` still reads ${tag}, and what it needs goes as a finding to the cell that extends it, or with none to need (mesh_send to: need, about: what it is about).`;
}

/** What refuses `act`, which changes hyphae its call does not name. */
function acrossSaid(act: string): string {
	return `Nothing changed: \`${act}\` changes hyphae it does not name, and a rehearsal changes none but its own: ${WHY}. ${WAY_ON}`;
}

/**
 * What refuses `call`, an act of the hypha tool in the words the
 * workflow keeps, in a rehearsal; nothing where the session is none,
 * the act changes nothing, or every hypha it would take up or change
 * is the session's own. `at` is the store and the hypha the session
 * has loaded, `entries` its log and `cwd` the folder it stands in.
 */
export function rehearsalApart(
	call: QuestToolParams,
	at: { readonly questsRoot: string; readonly questId: string | null },
	entries: readonly unknown[],
	cwd?: string,
): string | undefined {
	if (!rehearsalHere() || changesNothing(call)) return undefined;
	const act = saidAct(call);
	if (ACROSS.has(call.action)) return acrossSaid(act);
	const { index } = discoverQuests(at.questsRoot);
	const germinated = germinatedIn(entries);
	const other = hyphaeOf(call, index, at.questId, cwd).find(
		(one) => !own(index, one, germinated),
	);
	return other === undefined
		? undefined
		: apartSaid(act, other, other === at.questId);
}
