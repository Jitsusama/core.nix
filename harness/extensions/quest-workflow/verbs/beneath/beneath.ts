/**
 * What `show` reads beneath a hypha, named as the hypha, a slash and
 * what is read there: a document's id, `attachments` for the list of
 * what the hypha attaches, or one of those by the name the list gives.
 *
 * The form was made for a hypha another machine keeps (../far/far.ts),
 * and a hypha this machine keeps was refused it, with the folder its
 * files are in. A session can't tell beforehand which machine keeps a
 * hypha, so the form it was told to use for one failed for the other:
 * 5 refusals in 4 sessions on one machine in a day (LEP5Y2's need,
 * pain-eef193275d). Here the same call is answered from this
 * machine's own files, in the words the other answer has, asking no
 * node. A document is read as `show` with its id alone reads it,
 * where it is the hypha's; an attachment is said whole where it is
 * short and outlined as a document is where it is long
 * (lib/internal/quest/documents/attached-here.ts).
 */

import { join } from "node:path";
import { isTag, tagOf } from "../../../../lib/core/quest/said.ts";
import { isId } from "../../../../lib/internal/quest/creation/id.ts";
import {
	discoverQuests,
	type QuestEntry,
} from "../../../../lib/internal/quest/discovery/discovery.ts";
import {
	attachedHere,
	attachmentHere,
	LOOKED_MOST,
} from "../../../../lib/internal/quest/documents/attached-here.ts";
import {
	ATTACHMENTS,
	type AttachedFile,
	attachedName,
} from "../../../../lib/internal/quest/documents/far-attached.ts";
import { isQuestId } from "../../../../lib/mesh/hyphae.ts";
import { count } from "../../../../lib/ui/count.ts";
import { displayPath } from "../../../../lib/ui/path.ts";
import type { QuestState } from "../../state.ts";
import { addressOf } from "../address.ts";
import { read, readText } from "../document.ts";
import { subdirForDocumentId } from "../queries.ts";
import {
	ok,
	type QuestResult,
	type QuestToolParams,
	refuse,
} from "../shared.ts";

/** The longest attachment said whole, in bytes; a longer one is outlined. */
const WHOLE_MOST = 24_000;

/** What `show` reads beneath a hypha. */
export const READ_BENEATH = `a document by its id, \`${ATTACHMENTS}\` for the list of what it attaches, or one of those by the name the list gives`;

/**
 * The hypha `given` names and what it names beneath it, where it is
 * written as the one, a slash and the other. None for anything else.
 */
export function beneath(
	given: string,
): { readonly hypha: string; readonly below: string } | undefined {
	const at = given.indexOf("/");
	const hypha = given.slice(0, Math.max(at, 0));
	const below = given.slice(at + 1);
	return below && (isTag(hypha) || isQuestId(hypha))
		? { hypha, below }
		: undefined;
}

/**
 * The hypha this machine's files hold that `hypha` names: the one of
 * that id, or else the one whose id ends in its tag, as a tag standing
 * alone is read. None where no folder here is it, or two end in the tag.
 */
function heldAs(state: QuestState, hypha: string): QuestEntry | undefined {
	const { quests } = discoverQuests(state.questsRoot).index;
	const exact = quests.get(hypha);
	if (exact) return exact;
	const tag = tagOf(hypha);
	// A record renamed is kept under both its ids: its folder is one hypha.
	const ending = new Map(
		[...quests.values()]
			.filter((one) => tagOf(one.doc.frontMatter.id) === tag)
			.map((one) => [one.dir, one]),
	);
	const [only] = ending.values();
	return ending.size === 1 ? only : undefined;
}

/**
 * The hypha this machine's files hold and what `given` names beneath
 * it, where `given` is written as a hypha, a slash and something
 * beneath. None where it is written otherwise or names no hypha held
 * here, which a node may be asked for.
 */
export function heldBeneath(
	state: QuestState,
	given: string | undefined,
): { readonly entry: QuestEntry; readonly below: string } | undefined {
	const cut = beneath(given?.trim() ?? "");
	const entry = cut === undefined ? undefined : heldAs(state, cut.hypha);
	return cut !== undefined && entry ? { entry, below: cut.below } : undefined;
}

/** The files a hypha attaches, as their list is said. */
interface ListSaid {
	readonly id: string;
	/** Where the hypha is kept, as the list's first line says it. */
	readonly kept: string;
	/** The files named, each shown by the hypha's id and its name. */
	readonly files: readonly AttachedFile[];
	/** How many more it attaches than are named. */
	readonly unnamed: number;
	/** What is said after the count of those unnamed, where any are. */
	readonly unnamedRead?: string;
	/** What is said last, where the folder holds more than was looked at. */
	readonly past?: string;
}

/** The list of what a hypha attaches, a line a file with its size. */
export function attachedList(list: ListSaid): string {
	const { id, kept, files, unnamed, unnamedRead, past } = list;
	return [
		`${id} attaches ${count(files.length + unnamed, "file")}, ${kept}, with their sizes in bytes:`,
		...files.map(
			(one) =>
				`- ${one.name} (${one.bytes.toLocaleString("en-CA")}): show it with id ${id}/${one.name}`,
		),
		...(unnamed > 0
			? [`- and ${unnamed} more, not named here${unnamedRead ?? "."}`]
			: []),
		...(past === undefined ? [] : [past]),
	].join("\n");
}

/** One attachment's text in hand, and what its answer carries. */
interface AttachmentSaid {
	readonly id: string;
	readonly name: string;
	/** Where it is kept, as its answer says it. */
	readonly kept: string;
	readonly text: string;
	readonly details: Record<string, unknown>;
}

/**
 * One attachment of a hypha: whole where it is short and `params`
 * names no part of it, and else as a document is read, by its
 * outline, a section, an item or the lines holding words.
 */
export function attachmentSaid(
	{ id, name, kept, text, details }: AttachmentSaid,
	params: QuestToolParams,
): QuestResult {
	const part = Boolean(params.title?.trim() || params.query?.trim());
	const bytes = Buffer.byteLength(text);
	if (!part && bytes <= WHOLE_MOST) {
		return ok(
			[
				`${name} of ${id}, ${bytes.toLocaleString("en-CA")} bytes, ${kept}:`,
				"",
				text,
			].join("\n"),
			{ ...details, document: name, text },
		);
	}
	const outlined = readText(
		{ name: `${id}/${name}`, where: kept, text, readOnly: true, hypha: id },
		params,
	);
	return outlined.ok
		? ok(outlined.message, { ...outlined.details, ...details })
		: outlined;
}

/**
 * What `show` comes to for a call naming something beneath a hypha
 * this machine's files hold, read from those files: a document of the
 * hypha, the list of what it attaches, or one attachment. Nothing
 * where the call names no such hypha so, which is answered as any
 * other id is.
 */
export function showBeneath(
	state: QuestState,
	params: QuestToolParams,
): QuestResult | undefined {
	const held = heldBeneath(state, params.id);
	if (!held) return undefined;
	const { entry, below } = held;
	const id = entry.doc.frontMatter.id;
	const lists = `\`show\` with id ${id}/${ATTACHMENTS} lists what it attaches`;
	if (isId(below) && subdirForDocumentId(below)) {
		const found = addressOf(state, below, { focused: false });
		return "refusal" in found || found.questId !== id
			? refuse(
					`${id} is kept on this machine and holds no document ${below}. \`show\` with id ${id} lists its documents.`,
				)
			: read(state, { ...params, id: below });
	}
	const name = attachedName(below);
	if (name === undefined) {
		return refuse(
			`${id} is kept on this machine and holds nothing read as ${below}. Beneath a hypha, \`show\` reads ${READ_BENEATH}.`,
		);
	}
	const details = { hypha: id, readOnly: true };
	if (name === ATTACHMENTS) {
		const folder = join(entry.dir, ATTACHMENTS);
		const { files, unnamed, past } = attachedHere(entry.dir);
		return ok(
			attachedList({
				id,
				kept: `kept on this machine under ${displayPath(folder)}`,
				files,
				unnamed,
				unnamedRead: ": read them as files under that folder.",
				...(past
					? {
							past: `- and what lies past the ${LOOKED_MOST.toLocaleString("en-CA")} entries looked at, not counted.`,
						}
					: {}),
			}),
			{ ...details, attached: files, folder },
		);
	}
	const path = join(entry.dir, name);
	const one = attachmentHere(entry.dir, name);
	if ("none" in one) {
		return refuse(
			`${id} is kept on this machine and attaches no file ${name}, or one reached only through a link. ${lists}.`,
		);
	}
	if ("unsaid" in one) {
		const why = one.unsaid === "long" ? "too long to say here" : "no text";
		return refuse(
			`${name} of ${id} is ${one.bytes.toLocaleString("en-CA")} bytes and ${why}: read it as a file at ${displayPath(path)}.`,
		);
	}
	return attachmentSaid(
		{
			id,
			name,
			kept: `kept on this machine at ${displayPath(path)}`,
			text: one.text,
			details: { ...details, path },
		},
		params,
	);
}
