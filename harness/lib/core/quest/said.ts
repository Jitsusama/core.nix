/**
 * The mycelium's words for what the workflow keeps under an older name.
 *
 * Joel, 16 December 2026: "We need to make them fucking nerdy as fuck,
 * and insanely focused on fungal terms, with particular focus on
 * mycelium." So each word here is what a mycelium really does where the
 * workflow does it. A quest is a hypha, one thread of the mycelium; a
 * subquest a ramus, a branch off one; a sidequest an anastomosis, a
 * hypha fused to the one it touched. A hypha germinates from a spore,
 * a cell is inoculated onto it, a cell extends it at its tip and
 * retracts from it, it autolyses once it has landed, regresses from
 * ground that gave nothing and regrows. Its documents are foraged for,
 * colonised and fruited, then sporulate or abort.
 *
 * The tool says these words and takes them, while a record keeps the
 * words it was written with, so every reader of the folders, the
 * launcher and the node among them, goes on unchanged until it reads
 * the new words too. An older word is still taken wherever a new one
 * is, and is never said.
 *
 * A hypha's id is its tag, the six letters and digits its long id ends
 * in: no two hyphae share one, so the tag alone names it, and the long
 * id names it for good.
 */

import { readFileSync } from "node:fs";
import type { QuestKind, QuestPriority } from "../../quest/types.ts";

/**
 * The word said for each word a record keeps, as the package's
 * `data/hypha-said.json` holds them: a hypha's kind, priority and
 * status and a document's stage. They are data and not code so that
 * mycelium, which says a record's words at a terminal as this tool
 * does, keeps the same pairs in a copy of its own, and a check of the
 * repository is red where the two part (KP0L6A, 16 December 2026).
 */
interface SaidWords {
	readonly kind: Readonly<Record<QuestKind, string>>;
	readonly priority: Readonly<Record<QuestPriority, string>>;
	readonly status: Readonly<Record<string, string>>;
	readonly stage: Readonly<Record<string, string>>;
}

const SAID = JSON.parse(
	readFileSync(
		new URL("../../../data/hypha-said.json", import.meta.url),
		"utf8",
	),
) as SaidWords;

/** The tool's name, and the name it had, which a call may still say. */
export const HYPHA_TOOL = "hypha";
export const OLD_TOOL = "quest";

/** Whether `name` is the hypha tool's, as it is called now or was. */
export function isHyphaTool(name: string): boolean {
	return name === HYPHA_TOOL || name === OLD_TOOL;
}

/**
 * Each action the tool says otherwise than the workflow keeps it, by
 * the word said: the action kept, and, for an ending, whether it is a
 * hypha's or a document's, which the kept word left to be worked out.
 */
const SAID_ACTIONS: Readonly<
	Record<string, { kept: string; ends?: "quest" | "document" }>
> = {
	germinate: { kept: "create" },
	inoculate: { kept: "spawn" },
	extend: { kept: "load" },
	retract: { kept: "unload" },
	autolyse: { kept: "conclude", ends: "quest" },
	regress: { kept: "retire", ends: "quest" },
	regrow: { kept: "reopen" },
	forage: { kept: "think" },
	colonise: { kept: "draft" },
	fruit: { kept: "build" },
	sporulate: { kept: "conclude", ends: "document" },
	abort: { kept: "retire", ends: "document" },
	rebranch: { kept: "reparent" },
	feed: { kept: "promote" },
	starve: { kept: "demote" },
};

/**
 * The action the workflow keeps for `said`: its own word for one the
 * tool says otherwise, and `said` itself for every other.
 */
export function keptAction(said: string): string {
	return SAID_ACTIONS[said]?.kept ?? said;
}

/** What `said` ends, a hypha or a document, where its word says which. */
export function endsWhat(said: string): "quest" | "document" | undefined {
	return SAID_ACTIONS[said]?.ends;
}

/**
 * The words the tool offers for the action the workflow keeps as
 * `kept`: the mycelium's in its place, or `kept` itself where it has
 * none.
 */
export function saidActions(kept: string): string[] {
	const said = Object.entries(SAID_ACTIONS)
		.filter(([, action]) => action.kept === kept)
		.map(([word]) => word);
	return said.length > 0 ? said : [kept];
}

/**
 * The word the tool takes for ending a hypha as the workflow keeps it,
 * for a refusal that names the act: `autolyse` for a conclude and
 * `regress` for a retire.
 */
export function saidSeal(kept: "conclude" | "retire"): string {
	const said = Object.entries(SAID_ACTIONS).find(
		([, action]) => action.kept === kept && action.ends === "quest",
	);
	return said?.[0] ?? kept;
}

/** The word an answer gives for each kind a record keeps. */
const KIND_SAID = SAID.kind;

/** The words the tool takes for a kind, as a refusal lists them. */
export const KIND_WORDS = "hypha, ramus or anastomosis";

/** The kind a record keeps for `word`, old or new, or undefined for none. */
export function keptKind(word: string | undefined): QuestKind | undefined {
	return keptFor(KIND_SAID, word);
}

/** The word an answer gives for `kind`. */
export function saidKind(kind: QuestKind): string {
	return KIND_SAID[kind];
}

/** A kind in the mycelium's word with its article: a hypha, an anastomosis. */
export function aKind(kind: QuestKind): string {
	const word = saidKind(kind);
	return `${/^[aeiou]/u.test(word) ? "an" : "a"} ${word}`;
}

/**
 * The word an answer gives for each priority a record keeps: where a
 * hypha stands in the mycelium's growth. Apical is at the growing
 * front; vegetative is growing; primordial is formed and waiting;
 * sclerotial rests as a sclerotium does until conditions return; latent
 * is present and not yet growing.
 */
const PRIORITY_SAID = SAID.priority;

/** The growths a refusal offers, from a hypha's front to its rest. */
export const PRIORITY_WORDS =
	"apical, vegetative, primordial, sclerotial or latent";

/** The priority a record keeps for `word`, old or new, or undefined for none. */
export function keptPriority(
	word: string | undefined,
): QuestPriority | undefined {
	return keptFor(PRIORITY_SAID, word);
}

/** The word an answer gives for `priority`. */
export function saidPriority(priority: QuestPriority): string {
	return PRIORITY_SAID[priority];
}

/** How an answer says the stage a document's record keeps. */
const STAGE_SAID = SAID.stage;

/** The word an answer gives for a document's `stage`. */
export function saidStage(stage: string): string {
	return STAGE_SAID[stage] ?? stage;
}

/** How an answer says the status a hypha's record keeps, where it ended. */
const STATUS_SAID = SAID.status;

/** The word an answer gives for a hypha's `status`. */
export function saidStatus(status: string): string {
	return STATUS_SAID[status] ?? status;
}

/**
 * The status a record keeps for `word`, as kept or as said: a filter
 * takes the word a row showed. A status said as it is kept is itself.
 */
export function keptStatus(word: string): string {
	return keptFor(STATUS_SAID, word) ?? word;
}

/** What a hypha's record keeps of where it stands, as a row says it. */
export interface Standing {
	kind: QuestKind;
	status: string;
	priority: string;
	parent: string | null;
}

/** The growth an answer gives for a `priority` read from a record. */
export function saidGrowth(priority: string): string {
	return (
		(PRIORITY_SAID as Readonly<Record<string, string>>)[priority] ?? priority
	);
}

/**
 * Where a hypha stands, in the words the tool takes back: a session
 * that reads `priority: apical` here can feed or find by that word.
 */
export function saidStanding(at: Standing): string {
	return `kind: ${saidKind(at.kind)}  status: ${saidStatus(at.status)}  priority: ${saidGrowth(at.priority)}  leading: ${at.parent ?? "none"}`;
}

/**
 * The heading a README's section is read under in the mycelium's
 * words, by the words it was written under: what a hypha grows toward
 * is its tropism, and those it lives with are its symbionts. Nothing
 * writes these yet. A README is read under either first, on every
 * machine, so that one written with the new headings later is read by
 * every reader that meets it.
 */
const HEADING_SAID: ReadonlyMap<string, string> = new Map([
	["purpose", "tropism"],
	["cast", "symbionts"],
]);

/**
 * The words a section's heading is kept under, for `words` as kept or
 * as said, in lower case: `tropism` names the section `purpose` does.
 */
export function keptHeading(words: string): string {
	for (const [kept, said] of HEADING_SAID) {
		if (words === said) return kept;
	}
	return words;
}

/** The key of `said` that `word` names, as kept or as said, or undefined. */
function keptFor<Kept extends string>(
	said: Readonly<Record<Kept, string>>,
	word: string | undefined,
): Kept | undefined {
	const asked = word?.trim().toLowerCase();
	if (asked === undefined) return undefined;
	const kept = Object.keys(said) as Kept[];
	return kept.find((key) => key === asked || said[key] === asked);
}

/** A hypha's tag as it stands alone: six capitals and digits. */
const TAG = /^[0-9A-Z]{6}$/u;

/** A hypha's long id, as every record made before the tag stood alone has it. */
const LONG = /^(?:QEST|HYPH)-\d{8}-([0-9A-Z]{6})$/u;

/** Whether `text` is shaped as a hypha's tag standing alone. */
export function isTag(text: string): boolean {
	return TAG.test(text);
}

/** The tag of a hypha's id, long or bare, or undefined for any other text. */
export function tagOf(id: string): string | undefined {
	return LONG.exec(id)?.[1] ?? (isTag(id) ? id : undefined);
}

/** How an answer names a hypha: by its tag, or as given where it has none. */
export function saidId(id: string): string {
	return tagOf(id) ?? id;
}
