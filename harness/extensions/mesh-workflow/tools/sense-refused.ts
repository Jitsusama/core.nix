/**
 * A want its node refuses for now (mesh_sense): kept standing, and its
 * cell told once when the node takes it.
 *
 * A node takes a sense only where its machine's table of senses opens
 * the unit to a cell fenced as the asker is. Until 18 December 2026 a
 * want it refused was lowered at its answer, and its cell told to ask
 * the network to open the table and to read the thing itself
 * meanwhile. Once the table was opened nothing asked again: the cell
 * polled for ever, or never learned. The person, 18 December 2026,
 * wants every source "easily connected to any cell that needs it".
 *
 * The node judges every sense a presence holds again at each
 * gathering: as a presence changes, as its table's file is rewritten,
 * as the machine that made it opens a unit, and as it starts. A
 * refusal that stands keeps its record's number, and a want taken
 * after one is a new record. So a refusal the node says can pass
 * (`shut` on its record) leaves the want in the presence, among the
 * 64 a cell may hold, and the node's own next record of it is the
 * cell's word: nothing here asks again.
 *
 * What the cell keeps is which wants it was told stand refused, so
 * the same refusal at a new number, as a node that started again or
 * names another nearest row writes it, is no word, and the first
 * record that says the want taken is, whether or not it tells of the
 * unit yet. A refusal the node doesn't say can pass is lowered at the
 * want as before: the line as said can never be taken, or the node is
 * from before it said which can.
 *
 * The need for whoever keeps the table is told once a unit and not
 * once a refusal, a read or a want said anew: which units it was told
 * for is kept with the wants, carried with a wait and written in the
 * session's log (sense-carried.ts), so a start again tells none twice.
 */

import {
	isSenseId,
	SENSES_MOST,
	unitRefusal,
} from "../../../lib/mesh/sense.ts";
import type { Sensed, ShownWant } from "../../../lib/mesh/sensed.ts";
import { CHANGE_UNITS } from "./sense-judged.ts";
import {
	needOnce,
	needTold,
	refusedWayOn,
	standsRefused,
} from "./sense-words.ts";

/** What a cell keeps of the wants its node refuses for now. */
export interface Refusals {
	/** The ids of the wants it was told stand refused. */
	readonly stands: readonly string[];
	/** The units it was told to say a need for, each told once. */
	readonly needed: readonly string[];
}

/** What holds a cell's refusals, and writes them where they outlast it. */
export interface Refusing {
	refused?: Refusals;
	/** Keeps what is held now where it outlasts the process. */
	keep?: () => void;
}

/** Whether the node refuses `record`'s want only as things stand. */
export const refusedForNow = (record: Sensed): boolean =>
	record.state === "refused" && record.shut === true;

/** Whether `record`'s want can change no more: ended, or refused for good. */
export const settled = (record: Sensed): boolean =>
	record.state !== "taken" && !refusedForNow(record);

/**
 * `records` as a cell keeping `kept` reads them: each the node has
 * taken that the cell was told stands refused is marked as opened, so
 * what is shown of it says so.
 */
export function asRead(
	kept: Refusals | undefined,
	records: readonly Sensed[],
): Sensed[] {
	const stands = new Set(kept?.stands);
	return records.map((one) =>
		one.state === "taken" && stands.has(one.want)
			? { ...one, opened: true as const }
			: one,
	);
}

/**
 * What of `records`, read as {@link asRead} marks them, is word to a
 * cell that kept `kept`, and what it keeps from here. `word` is what
 * of them is word by their numbers and what their units hold. A
 * refusal for now of a want already told as refused is none of it,
 * and a want taken after such a refusal is, whatever it tells. A want
 * not among `held`, those the conversation holds, where that is
 * known and every record was read, stands refused no longer.
 */
export function readRefusals(
	kept: Refusals | undefined,
	records: readonly Sensed[],
	word: readonly Sensed[],
	held?: ReadonlySet<string>,
): { readonly word: Sensed[]; readonly refused: Refusals } {
	const before = new Set(kept?.stands);
	const stands = new Set(before);
	const told: Sensed[] = [];
	for (const one of records) {
		if (refusedForNow(one)) {
			stands.add(one.want);
			if (!before.has(one.want) && word.includes(one)) told.push(one);
			continue;
		}
		stands.delete(one.want);
		if (one.opened === true || word.includes(one)) told.push(one);
	}
	const still = [...stands].filter((id) => held?.has(id) !== false);
	return {
		word: told,
		refused: {
			stands: still.slice(-SENSES_MOST),
			needed: kept?.needed ?? [],
		},
	};
}

/** `kept` with nothing more of the want `id`, which its cell lowered. */
export function withoutRefused(
	kept: Refusals | undefined,
	id: string,
): Refusals | undefined {
	return kept && { ...kept, stands: kept.stands.filter((one) => one !== id) };
}

/** What `kept` holds, as a wait or the log writes it down; nothing where it holds none. */
export function refusalsOf(kept: Refusals | undefined): {
	readonly refused?: Refusals;
} {
	return kept !== undefined && kept.stands.length + kept.needed.length > 0
		? { refused: { stands: [...kept.stands], needed: [...kept.needed] } }
		: {};
}

/** The strings among what `value` lists that `reads` takes, a cell's most of them. */
function listed(value: unknown, reads: (one: string) => boolean): string[] {
	return (Array.isArray(value) ? value : [])
		.filter((one): one is string => typeof one === "string" && reads(one))
		.slice(0, SENSES_MOST);
}

/**
 * What a carried wait or the log says a cell kept of its refusals,
 * read as distrustfully as anything written down; nothing where it
 * says none.
 */
export function refusalsIn(value: unknown): Refusals | undefined {
	if (typeof value !== "object" || value === null) return undefined;
	const { stands, needed } = value as Record<string, unknown>;
	return {
		stands: listed(stands, isSenseId),
		needed: listed(needed, (unit) => unitRefusal(unit) === undefined),
	};
}

/**
 * The way on after what is said of `records`, those of `wants`, and
 * nothing where the node refused none: of each unit refused for now,
 * the need to send for it where that was never told, which `cell`
 * then keeps as told, and that none is sent again where it was; of a
 * refusal the node doesn't say can pass, where a unit is opened.
 */
export function refusedWay(
	cell: Refusing,
	wants: readonly ShownWant[],
	records: readonly Sensed[],
	before = "\n\n",
): string {
	const unitOf = (record: Sensed) =>
		wants.find((want) => want.id === record.want)?.said.split(" ")[0];
	const units = new Set(
		records.filter(refusedForNow).flatMap((one) => unitOf(one) ?? []),
	);
	const needed = cell.refused?.needed ?? [];
	const fresh = [...units].filter((unit) => !needed.includes(unit));
	const told = [...units].filter((unit) => needed.includes(unit));
	if (fresh.length > 0) {
		cell.refused = {
			stands: cell.refused?.stands ?? [],
			needed: [...needed, ...fresh].slice(-SENSES_MOST),
		};
		cell.keep?.();
	}
	const said = [
		fresh.length > 0 ? needOnce(fresh) : "",
		told.length > 0 ? needTold(told) : "",
		refusedWayOn(records.filter(settled), ""),
	].filter((one) => one !== "");
	return said.length > 0 ? `${before}${said.join(before)}` : "";
}

/**
 * What a want says where `record`, its node's word on it, refuses it
 * for now: the want `made` stands, which `cell` then keeps, and its
 * way on. Nothing where the refusal can't pass or the node ended the
 * want, which is then lowered ({@link notTaken}).
 */
export function refusedStands(
	cell: Refusing,
	made: ShownWant,
	record: Sensed,
): string | undefined {
	if (!refusedForNow(record)) return undefined;
	const stands = new Set(cell.refused?.stands).add(made.id);
	cell.refused = {
		stands: [...stands].slice(-SENSES_MOST),
		needed: cell.refused?.needed ?? [],
	};
	const way = refusedWay(cell, [made], [record], " ");
	cell.keep?.();
	const why = record.why ? `: ${record.why}` : "";
	return `${standsRefused(made.id, made.said, why)}${changeUnits(made)}${way}`;
}

/** How a change's unit is spelt, after what is said of a want of one. */
const changeUnits = (made: ShownWant) =>
	made.said.startsWith("changes/") ? ` ${CHANGE_UNITS}` : "";

/**
 * What a want says where `record`, its node's word on it, refuses it
 * for good or has ended it: said at the want, which is lowered, since
 * it is told nothing more and would only count against what the cell
 * may hold.
 */
export function notTaken(made: ShownWant, record: Sensed): string {
	const why = record.why ? `: ${record.why}` : "";
	return record.state === "refused"
		? `Not taken: the node refused ${made.said}${why}. Nothing is wanted of it now.${changeUnits(made)}${refusedWayOn([record], " ")}`
		: `Not taken: the node has ended ${made.said}${why}, so it says no more of it. Nothing is wanted of it now.`;
}
