/**
 * What a recall hears of the records other machines keep: this
 * machine's node is asked which quests' records say the need's words
 * (lib/mesh/chemosense.ts), and what it names of a machine other than
 * its own is said as the asker reads it and as the day's count keeps
 * it.
 *
 * No document crosses a machine for it: each machine's node reads its
 * own records and answers a passage a quest. The asking node's own
 * machine is the one this session reads as files, so its rows are
 * passed by, and the session's own read stays this machine's answer.
 * Another machine's rows are its cells' notes, quoted as any passage
 * is.
 */

import {
	type ChemosenseMachine,
	type ChemosenseRow,
	chemosenseWords,
} from "../../../lib/mesh/chemosense.ts";
import { cutWhole, oneLine, plainQuotes } from "../../../lib/mesh/one-line.ts";
import type { RecallNode } from "../../../lib/mesh/recall-kept.ts";
import { count } from "../../../lib/ui/count.ts";
import type { Local } from "./local.ts";

/** How much of a quest's title and of a machine's why is said. */
const TITLE_CHARS = 160;
const WHY_CHARS = 160;

/** How much of a passage is said, as a record read here says its own. */
const PASSAGE_CHARS = 480;

/**
 * Another cell's words as a quote that ends where it is seen to: on
 * one line, cut to `most` characters, every mark a reader may take for
 * the closing one made plain, so a note can't close its own quote and
 * go on in the tool's voice.
 */
export function quoted(text: string, most: number): string {
	return `«${cutWhole(plainQuotes(oneLine(text)), most)}»`;
}

/** A record another machine keeps, as that machine's node named it. */
export interface FarRow {
	readonly machine: string;
	readonly row: ChemosenseRow;
}

/** What asking this machine's node came to. */
export interface Far {
	/** The other machines' rows, in the order their machines answered. */
	readonly rows: readonly FarRow[];
	/** What became of the ask, as a sentence for the asker. */
	readonly said: string;
	/** The same for the day's count. */
	readonly node: RecallNode;
}

/** Why no other machine's records were read, as a sentence. */
function noneRead(why: string): string {
	return `No other machine's records were read: ${why}.`;
}

/** One machine other than the node's own, as a clause. */
function machineSaid(one: ChemosenseMachine): string {
	if ("silent" in one) {
		return `${one.machine}'s node said nothing (${quoted(one.silent, WHY_CHARS)})`;
	}
	const { rows, more, quests } = one.said;
	const beyond = more > 0 ? `, and ${more} more there say it` : "";
	const read = count(quests, "hypha", "hyphae");
	return `${one.machine}'s node read ${read} there and names ${rows.length}${beyond}`;
}

/**
 * Asks this machine's node which quests' records say a need's `words`,
 * at most `most` rows a machine, inside `waitMs`. Nothing where no node
 * is asked: this session has none to ask, none answers, or the need
 * holds no word one takes.
 */
export async function farOf(
	at: Pick<Local, "chemosense">,
	words: readonly string[],
	most: number,
	waitMs: number,
): Promise<Far | undefined> {
	const asked = chemosenseWords(words);
	if (at.chemosense === undefined || asked.length === 0) return undefined;
	const began = Date.now();
	const answer = await at.chemosense(asked, most, waitMs).catch(() => ({
		unanswered: "its node could not be asked",
	}));
	const ms = Date.now() - began;
	const none = (why: RecallNode["none"], said: string): Far => ({
		rows: [],
		said: noneRead(said),
		node: { ms, asked: 0, silent: 0, ...(why ? { none: why } : {}) },
	});
	if ("none" in answer) return undefined;
	if ("older" in answer) {
		return none(
			"older",
			"this machine's node is from before it could be asked",
		);
	}
	if ("refused" in answer) {
		return none(
			"refused",
			`its node refused, saying ${quoted(answer.refused, WHY_CHARS)}`,
		);
	}
	if ("unanswered" in answer) return none("unanswered", answer.unanswered);
	// The first machine is the node's own, which this session reads itself.
	const others = answer.machines.slice(1);
	if (others.length === 0) return none(undefined, "its node asks none");
	return {
		rows: others.flatMap((one) =>
			"said" in one
				? one.said.rows.map((row) => ({ machine: one.machine, row }))
				: [],
		),
		said: `Its node asked ${count(others.length, "other machine")} in ${ms} ms: ${others.map(machineSaid).join("; ")}.`,
		node: {
			ms,
			asked: others.length,
			silent: others.filter((one) => "silent" in one).length,
		},
	};
}

/**
 * The rows of `far` to name beside the records read here: one a quest,
 * none a quest `here` names already, and `most` at the most.
 */
export function farRows(
	far: Far | undefined,
	here: ReadonlySet<string>,
	most: number,
): FarRow[] {
	const named = new Set(here);
	const rows: FarRow[] = [];
	for (const one of far?.rows ?? []) {
		if (named.has(one.row.quest)) continue;
		named.add(one.row.quest);
		rows.push(one);
	}
	return rows.slice(0, most);
}

/** One record another machine keeps, as the asker reads it. */
export function farRowSaid(far: FarRow, rank: number, who: string): string {
	const { quest: id, title, document, passage } = far.row;
	const titled = title === undefined ? "" : ` ${quoted(title, TITLE_CHARS)}`;
	return [
		`${rank}. ${id}${titled} is kept on ${far.machine}, whose node names it. ${who}`,
		`   - ${document}: ${quoted(passage, PASSAGE_CHARS)}`,
	].join("\n");
}
