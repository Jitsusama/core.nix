/**
 * What a hypha a cell asked for leaves unticked as it is autolysed,
 * put whole to that cell by its address.
 *
 * On 18 December 2026 three hyphae were sealed in five hours on
 * machines lent for the work, each with lines unticked and each
 * record naming an asker whose cell was up. The seal said the count
 * to the session that sealed and to nobody else, so the lines were
 * nobody's until the cell that keeps the record of open work put
 * them to each asker by hand.
 *
 * So the seal puts them itself, once it has gone on: every unticked
 * box of the README and of each document, in one message to the cell
 * the record names as asker, over the mesh's road for harness code
 * (lib/mesh/address-road.ts). The sealed record keeps that it did, in
 * the README's front matter, which is what a reader of open work goes
 * by: `unticked-put-to` (the asker's address, then each holder's),
 * `unticked-put-as` (the message), `unticked-put-at` and
 * `unticked-count`. A line the cell says another holds, by ending it
 * `(held by ADDRESS)` before it seals, goes to the asker as written,
 * is said in a Journey line of its own, and has its holder named in
 * `unticked-put-to` beside the asker. The word is in the line and not
 * an argument of the call, since every session sends the tool's
 * declaration on every turn and few ever seal with a line held
 * elsewhere (skills/hypha-convention teaches it).
 *
 * Where the lines go nowhere (a session off the mesh, a cell the mesh
 * can't find) the hypha is sealed all the same and no key is written:
 * the Journey and the answer say the lines were put to nobody and
 * why, so a record that says they were put is never wrong. A hypha
 * the person asked for, one whose record names nobody and one with
 * nothing unticked are sealed as they were.
 */

import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import type { EventBus } from "@earendil-works/pi-coding-agent";
import { DOCUMENT_FOLDERS } from "../../../lib/core/internal/quest/record.ts";
import { discoverQuests } from "../../../lib/internal/quest/discovery/discovery.ts";
import {
	outlineOf,
	splitAtBody,
} from "../../../lib/internal/quest/documents/body-edits.ts";
import { askerRead } from "../../../lib/internal/quest/fields/asker.ts";
import { mutateQuestFrontMatter } from "../../../lib/internal/quest/fields/mutate.ts";
import { FROM_PERSON, isAddress } from "../../../lib/mesh/address.ts";
import { findAddressRoad } from "../../../lib/mesh/address-road.ts";
import type { NeedWent } from "../../../lib/mesh/need-road.ts";
import { oneLine } from "../../../lib/mesh/one-line.ts";
import { count, verb } from "../../../lib/ui/count.ts";
import { appendJourneyEntry } from "../lifecycle.ts";
import type { QuestState } from "../state.ts";
import type { QuestResult, QuestToolParams } from "../verbs/shared.ts";

/** One unticked box: the file that holds it, its words whole, and who holds it. */
interface UntickedLine {
	readonly file: string;
	readonly text: string;
	/** The cell its words say holds it, by its address. */
	readonly holder?: string;
}

/**
 * What the whole autolyse of the loaded hypha leaves unticked, and
 * the cell its record says asked for it: no `asker` where it names
 * none by its address, and no line where every box is ticked.
 */
export interface Unticked {
	readonly quest: string;
	readonly questDir: string;
	readonly asker?: string;
	readonly lines: readonly UntickedLine[];
}

/** The front-matter keys a seal that put its lines keeps, for a reader of open work. */
const PUT_KEYS = [
	"unticked-put-to",
	"unticked-put-as",
	"unticked-put-at",
	"unticked-count",
];

/** `extra` with what an earlier seal kept of its put taken off. */
function withoutPut(
	extra: Readonly<Record<string, unknown>> | undefined,
): Record<string, unknown> {
	return Object.fromEntries(
		Object.entries(extra ?? {}).filter(([key]) => !PUT_KEYS.includes(key)),
	);
}

/**
 * Take off the record under `questDir` what an earlier seal kept of
 * its put: a hypha grown again and sealed with nothing put would else
 * read as put, by the seal before.
 */
function forgetPut(questDir: string): void {
	mutateQuestFrontMatter(questDir, (fm) =>
		PUT_KEYS.some((key) => fm._extra?.[key] !== undefined)
			? { ...fm, _extra: withoutPut(fm._extra) }
			: undefined,
	);
}

/**
 * How a line says the cell that holds it, at its end: `(held by
 * ADDRESS)`, the address in capitals as the mesh writes one, so a
 * name or a word of its length is no holder.
 */
const HELD_BY = /\(held by ([A-Z0-9]{6,8})\)\s*$/u;

/** The cell `words` say holds their line, where they name one by its address. */
function holderIn(words: string): string | undefined {
	const address = HELD_BY.exec(words)?.[1];
	return address !== undefined && isAddress(address) ? address : undefined;
}

/**
 * The markdown files of `folder`, by name, in order; none where it
 * can't be listed. Only a file of its own is read: a link may lead
 * out of the hypha's folder.
 */
function documentsIn(folder: string): string[] {
	try {
		return readdirSync(folder, { withFileTypes: true })
			.filter((entry) => entry.isFile() && entry.name.endsWith(".md"))
			.map((entry) => entry.name)
			.sort();
	} catch {
		// A hypha keeps no folder for a kind of document it never wrote.
		return [];
	}
}

/** Every unticked box of the README and the documents under `questDir`. */
function untickedIn(questDir: string): UntickedLine[] {
	const files = [
		"README.md",
		...DOCUMENT_FOLDERS.flatMap((folder) =>
			documentsIn(join(questDir, folder)).map((name) => `${folder}/${name}`),
		),
	];
	return files.flatMap((file) => {
		let text: string;
		try {
			text = readFileSync(join(questDir, file), "utf8");
		} catch {
			// A file that can't be read gives no line to put; the seal's
			// own audit refuses a record that isn't whole.
			return [];
		}
		return outlineOf(splitAtBody(text).body)
			.items.filter((item) => !item.done)
			.map((item) => {
				const holder = holderIn(item.text);
				return { file, text: item.text, ...(holder ? { holder } : {}) };
			});
	});
}

/**
 * What the loaded hypha would leave unticked, as `params` ask to
 * autolyse it whole: its unticked lines and the cell its record names
 * as asker, by its own line or by the cell its work split from; no
 * asker for a hypha the person asked for or whose record names no
 * cell by its address. Nothing for any other call, and for a hypha
 * its record on disk says is sealed already, as by another session.
 */
export function untickedAtSeal(
	state: QuestState,
	action: "conclude" | "retire",
	params: QuestToolParams,
): Unticked | undefined {
	const quest = state.questId;
	const questDir = state.questDir;
	if (
		action !== "conclude" ||
		!quest ||
		!questDir ||
		(params.id ?? "").trim() !== quest ||
		params.scope === "document" ||
		params.dryRun === true ||
		state.questStatus === "concluded"
	) {
		return undefined;
	}
	const { index } = discoverQuests(state.questsRoot);
	if (index.quests.get(quest)?.doc.frontMatter.status === "concluded") {
		return undefined;
	}
	const read = askerRead(index, quest);
	if (
		read === undefined ||
		read.asker === FROM_PERSON ||
		!isAddress(read.asker)
	) {
		return { quest, questDir, lines: [] };
	}
	const asker = read.asker.toUpperCase();
	return { quest, questDir, asker, lines: untickedIn(questDir) };
}

/** The message that puts `unticked` to its asker, each line whole under its file. */
function putText(state: QuestState, unticked: Unticked, asker: string): string {
	const { quest, lines } = unticked;
	const named = state.questTitle ? `«${state.questTitle}» (${quest})` : quest;
	const files = [...new Set(lines.map((line) => line.file))];
	const under = files.map((file) =>
		[
			file,
			...lines
				.filter((line) => line.file === file)
				.map((line) => `- [ ] ${line.text}`),
		].join("\n"),
	);
	return `The hypha ${named} is autolysed with ${count(lines.length, "line")} unticked, and its record names ${asker} as who asked for its work. What is unticked is put to you whole here, under the file that holds it, and is yours to take up, hand on or drop: say which in your own record, since no cell extends a sealed hypha. A line that ends \`(held by ADDRESS)\` is one its cell said that cell holds.\n\n${under.join("\n\n")}`;
}

/** What became of the put: the mesh's answer, or why none was had. */
async function putTo(
	bus: Pick<EventBus, "emit"> | undefined,
	to: string,
	text: string,
): Promise<NeedWent | string> {
	const asked = `${to}, the cell its record says asked for its work`;
	const road = bus === undefined ? undefined : findAddressRoad(bus);
	if (road === undefined) {
		return `this session is off the mesh, so it has no road to ${asked}`;
	}
	const unsent = (said: string) =>
		`the mesh did not send them to ${asked} (${oneLine(said)})`;
	try {
		const went = await road({ to, text });
		if (!went.sent) return unsent(went.said);
		// A message the mesh took for an address no live cell answers to,
		// as an asker's that has ended, is read by nobody.
		return went.reached.length > 0
			? went
			: `the mesh took them for ${asked} and reached no cell by that address`;
	} catch (error) {
		return unsent(error instanceof Error ? error.message : String(error));
	}
}

/**
 * Put what the hypha left `unticked` to its asker, once `sealed` says
 * the seal went on, and keep in its record that it did: the answer
 * `sealed` with what became of the lines said after it. Any other
 * answer, and a seal with nothing to put, is answered as it was. The
 * seal has gone on by now, so nothing here fails the call: what can't
 * be sent or kept is said after the seal's own answer.
 */
export async function untickedPut(
	state: QuestState,
	bus: Pick<EventBus, "emit"> | undefined,
	unticked: Unticked | undefined,
	sealed: QuestResult,
): Promise<QuestResult> {
	if (!sealed.ok || unticked === undefined) return sealed;
	const { questDir, asker, lines } = unticked;
	try {
		if (asker === undefined || lines.length === 0) {
			forgetPut(questDir);
			return sealed;
		}
		return await putAndKept(state, bus, { ...unticked, asker }, sealed);
	} catch (error) {
		const why = oneLine(error instanceof Error ? error.message : String(error));
		return {
			...sealed,
			message: `${sealed.message} Its record could not keep what became of its unticked lines (${why}).${asker === undefined ? "" : ` Read its Journey for whether they went, and say them to ${asker} by its address before this session ends where it does not say they did.`}`,
		};
	}
}

/** {@link untickedPut}, for lines there are and an asker to put them to. */
async function putAndKept(
	state: QuestState,
	bus: Pick<EventBus, "emit"> | undefined,
	unticked: Unticked & { readonly asker: string },
	sealed: Extract<QuestResult, { ok: true }>,
): Promise<QuestResult> {
	const { questDir, asker, lines } = unticked;
	const n = lines.length;
	const its = `Its ${count(n, "unticked line")} ${verb(n, "was", "were")} put`;
	for (const line of lines) {
		if (line.holder === undefined) continue;
		appendJourneyEntry(
			state,
			`Unticked at the seal, held by ${line.holder} as its cell said: «${line.text}».`,
		);
	}
	const went = await putTo(bus, asker, putText(state, unticked, asker));
	if (typeof went === "string") {
		forgetPut(questDir);
		appendJourneyEntry(state, `${its} to nobody at the seal: ${went}.`);
		return {
			...sealed,
			message: `${sealed.message} ${its} to nobody: ${went}. Say them to ${asker} by its address before this session ends.`,
		};
	}
	const as = went.message === undefined ? "" : ` (${went.message})`;
	const holders = lines.flatMap((line) => (line.holder ? [line.holder] : []));
	const kept = mutateQuestFrontMatter(questDir, (fm) => ({
		...fm,
		_extra: {
			...withoutPut(fm._extra),
			"unticked-put-to": [...new Set([asker, ...holders])].join(", "),
			...(went.message === undefined
				? {}
				: { "unticked-put-as": went.message }),
			"unticked-put-at": new Date().toISOString(),
			"unticked-count": n,
		},
	}));
	appendJourneyEntry(state, `${its} whole to ${asker} at the seal${as}.`);
	return {
		...sealed,
		message: `${sealed.message} ${its} whole to ${asker}, the cell its record says asked for its work${as}; ${kept.ok ? "its record keeps that under `unticked-put-to`" : "its README could not be written, so only its Journey keeps that"}.`,
	};
}
