/**
 * What each unit a sense's record tells of holds, as a digest a cell
 * keeps to weigh the next record of its want against: a telling that
 * holds what was read is no word, whatever node wrote it or when.
 */

import { createHash } from "node:crypto";
import type { Sensed, Told } from "./sensed.ts";

/** How many letters of its digest say what a unit holds. */
const HELD_CHARS = 16;

/** What each unit a record tells of holds, by the unit: a digest, never a value. */
export type Held = Readonly<Record<string, string>>;

/** The fields what a want `said` asks word of with `on`; none where it names none. */
function askedOf(said: string | undefined): readonly string[] {
	const on = said?.split(" ").find((term) => term.startsWith("on="));
	return on === undefined ? [] : on.slice("on=".length).split(",");
}

/**
 * What of `told` a want asking of the fields `asked` (every one, where
 * none) holds as left out: nothing where nothing was, nor where only
 * fields it doesn't ask of lost values; else the asked fields that did,
 * or simply that something did, where the want asks of every field or
 * what was left out can't be put to fields.
 */
function leftOutOf(told: Told, asked: readonly string[]): boolean | string[] {
	if (told.cut !== true) return false;
	if (asked.length === 0 || told.cutOf === undefined) return true;
	const named = asked.filter((name) => told.cutOf?.includes(name));
	return named.length > 0 ? named : false;
}

/**
 * What each unit `record` tells of holds, by its latest telling: the
 * fields its want asks word of with `on`, or every field where it
 * names none, and which of them lost values outside the grammar, as a
 * digest. Nothing of the node that wrote it is in it, neither its
 * count nor when it read nor what it named as changed, so a record
 * another node wrote, or the same node at a new count, holds the same
 * where the unit stands as it stood. A check's name is a stranger's
 * text, which is why it is a digest.
 */
export function heldOf(record: Sensed): Held {
	const asked = askedOf(record.said);
	const held: Record<string, string> = {};
	const oldestFirst = [...record.told].sort((a, b) => (a.at < b.at ? -1 : 1));
	for (const told of oldestFirst) {
		const fields = Object.entries(told.fields)
			.filter(([name]) => asked.length === 0 || asked.includes(name))
			.sort(([a], [b]) => (a < b ? -1 : 1));
		held[told.unit] = createHash("sha256")
			.update(JSON.stringify([fields, leftOutOf(told, asked)]))
			.digest("hex")
			.slice(0, HELD_CHARS);
	}
	return held;
}
