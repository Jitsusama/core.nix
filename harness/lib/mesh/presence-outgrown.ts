/**
 * The last telling a presence holds: when its session was last told
 * that its work has outgrown one cell, and by which signs
 * (outgrown.ts, lib/internal/session/outgrown-told.ts says why it is
 * here).
 *
 * It is the session's harness's word about itself: data, which grants
 * nothing and asks nothing of whoever reads it. A presence crosses a
 * link whole and any process can write one, so a reader takes it only
 * in this shape: a time as a record's line keeps one, and between one
 * and three of the signs' own names, each once. Anything else is read
 * as no telling.
 */

import { isRecord } from "../internal/record.ts";
import { isKeptTime, isSigns, type Sign } from "./outgrown.ts";

/** A session's last telling, as its presence holds it. */
export interface Outgrown {
	/** When it was told: a UTC ISO time with its seconds and a «Z». */
	readonly toldAt: string;
	/** The signs that held then, each once. */
	readonly signs: readonly Sign[];
}

/**
 * The telling a presence says for one told at `toldAt` by `signs`, or
 * nothing where the time is none a record keeps or no sign is named.
 */
export function outgrownToSay(
	toldAt: unknown,
	signs: unknown,
): Outgrown | undefined {
	if (!isKeptTime(toldAt) || !isSigns(signs)) return undefined;
	const each = [...new Set(signs)];
	if (each.length === 0 || each.length !== signs.length) return undefined;
	return { toldAt, signs: each };
}

/** The telling a presence read from disk says, held to its shape, or none. */
export function outgrownSaid(value: unknown): { outgrown?: Outgrown } {
	if (!isRecord(value)) return {};
	const outgrown = outgrownToSay(value.toldAt, value.signs);
	return outgrown ? { outgrown } : {};
}
